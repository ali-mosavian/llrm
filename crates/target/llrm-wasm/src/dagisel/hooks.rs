//! `WebAssemblyDAGToDAGISel` as the interpreter's [`Hooks`]: the address
//! patterns the table names by number, fold legality and the node predicates.

use llrm_dagisel::addr::AddrDag;
use llrm_dagisel::addr::find_non_imm_use;
use llrm_dagisel::dag::{Hooks, PatternContext, SDValue};
use llrm_dagisel::generated::ids::mvt;
use llrm_dagisel::matcher::Vt;

use super::addr::{self, ADDR32, ADDR64};
use super::generated::{instrinfo, wasm_wasm32, wasm_wasm64};
use crate::features::Features;

/// The CPUs the tables are generated for; they differ in the address width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cpu {
    Wasm32,
    Wasm64,
}

/// `AtomicOrdering::SequentiallyConsistent`.
const LLVM_SEQ_CST: u8 = 7;

pub struct WasmHooks {
    cpu: Cpu,
    features: Features,
    /// `OptLevel == CodeGenOptLevel::None`: nothing folds.
    opt_none: bool,
}

impl WasmHooks {
    pub fn new(
        cpu: Cpu,
        features: Features,
        opt_none: bool,
    ) -> WasmHooks {
        WasmHooks { cpu, features, opt_none }
    }

    /// The order operand of an atomic of LLVM's ordering number `ordering`:
    /// `getWebAssemblyMemoryOrder` with `relaxed-atomics`, else `seq_cst`.
    pub fn memory_order(
        &self,
        ordering: u8,
    ) -> i64 {
        if self.features.has("relaxed-atomics") && ordering != LLVM_SEQ_CST {
            crate::mir::MEM_ORDER_ACQ_REL
        } else {
            crate::mir::MEM_ORDER_SEQ_CST
        }
    }
}

/// The wasm tables decide the subtarget features of the function when they
/// select it.
impl PatternContext for WasmHooks {
    fn should_opt_for_size(&self) -> bool {
        false
    }
    fn has_min_size(&self) -> bool {
        false
    }
    fn has_frame_pointer(&self) -> bool {
        false
    }
    fn is_legal_to_call_immediate_addr(&self) -> bool {
        false
    }
    fn has_feature(
        &self,
        name: &str,
    ) -> bool {
        let name = match name {
            "Atomics" => "atomics",
            "BulkMemoryOpt" => "bulk-memory-opt",
            "ReferenceTypes" => "reference-types",
            "SignExt" => "sign-ext",
            "NontrappingFPToInt" => "nontrapping-fptoint",
            _ => panic!("the wasm tables name no feature {name}"),
        };
        self.features.has(name)
    }
}

impl<D: AddrDag> Hooks<D> for WasmHooks {
    fn pointer_type(&self) -> Vt {
        match self.cpu {
            Cpu::Wasm32 => mvt::i32,
            Cpu::Wasm64 => mvt::i64,
        }
    }

    fn check_pattern_predicate(
        &self,
        predicate: u16,
    ) -> bool {
        match self.cpu {
            Cpu::Wasm32 => wasm_wasm32::pattern_predicate(self, predicate),
            Cpu::Wasm64 => wasm_wasm64::pattern_predicate(self, predicate),
        }
    }

    fn check_node_predicate(
        &self,
        dag: &D,
        value: SDValue,
        predicate: u16,
    ) -> bool {
        match self.cpu {
            Cpu::Wasm32 => wasm_wasm32::node_predicate(dag, self, value, predicate),
            Cpu::Wasm64 => wasm_wasm64::node_predicate(dag, self, value, predicate),
        }
    }

    /// `SelectAddrOperands32` is pattern 2 and `SelectAddrOperands64` pattern
    /// 3; each pushes the offset, then the base. 0 and 1 are
    /// `SelectAtomicAddrOperands32` and `64`, which push the memory order
    /// after them.
    fn check_complex_pattern(
        &mut self,
        dag: &mut D,
        root: u32,
        _parent: Option<u32>,
        value: SDValue,
        pattern: u8,
        results: &mut Vec<(SDValue, Option<u32>)>,
    ) -> bool {
        let (width, atomic) = match (self.cpu, pattern) {
            (Cpu::Wasm32, 0) => (ADDR32, true),
            (Cpu::Wasm64, 1) => (ADDR64, true),
            (Cpu::Wasm32, 2) => (ADDR32, false),
            (Cpu::Wasm64, 3) => (ADDR64, false),
            _ => panic!("a complex pattern the {:?} table does not name: {pattern}", self.cpu),
        };
        let (offset, base) = addr::select_addr_operands(dag, width, value);
        results.extend([(offset, None), (base, None)]);
        if atomic {
            let ordering = dag.atomic_ordering(root).expect("an atomic address of a node that is not atomic");
            results.push((dag.target_constant(self.memory_order(ordering), mvt::i32), None));
        }
        true
    }

    /// The wasm tables run no node transform.
    fn run_xform(
        &mut self,
        _dag: &mut D,
        _value: SDValue,
        xform: u8,
    ) -> SDValue {
        panic!("the wasm tables have no xform, asked for {xform}")
    }

    fn is_profitable_to_fold(
        &self,
        _dag: &D,
        _value: SDValue,
        _user: u32,
        _root: u32,
    ) -> bool {
        !self.opt_none
    }

    /// `SelectionDAGISel::IsLegalToFold`.
    fn is_legal_to_fold(
        &self,
        dag: &D,
        value: SDValue,
        user: u32,
        root: u32,
    ) -> bool {
        if self.opt_none {
            return false;
        }
        let mut root = root;
        let mut ignore_chains = true;
        while dag.value_type(SDValue::new(root, (dag.num_values(root) - 1) as u8)) == mvt::Glue {
            let Some(glued) = dag.glued_user(root) else { break };
            root = glued;
            ignore_chains = false;
        }
        !find_non_imm_use(dag, root, value.node, user, ignore_chains)
    }

    fn check_and_mask(
        &self,
        _: &D,
        _: SDValue,
        _: i64,
        _: i64,
    ) -> bool {
        false
    }

    fn check_or_mask(
        &self,
        _: &D,
        _: SDValue,
        _: i64,
        _: i64,
    ) -> bool {
        false
    }

    fn may_load_store(
        &self,
        opcode: u16,
    ) -> (bool, bool) {
        instrinfo::memory_flags(opcode)
    }
}
