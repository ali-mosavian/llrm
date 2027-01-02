//! Operation legalization: every node's operation is one the target can
//! select (the pin's `SelectionDAGLegalize`).
//!
//! # How it works
//! Types are already legal ([`super::legalize_types`]). The walk visits nodes
//! users first, so a node is seen with its original operands: the nodes
//! reachable from the root in reverse topological order. For each,
//! [`DagLegalizer::legalize_op`] asks the action table. `Legal` keeps the
//! node. `Custom` asks the target ([`Hooks::lower_operation`]); if it
//! declines the node is expanded. `Expand` is `expand_node`, and what that
//! cannot do goes to the library (`convert_node_to_libcall`). `Promote` makes
//! the node in the wider type and truncates the result. Nodes made on the way
//! are legalized by the next pass, until a pass legalizes nothing.
//!
//! # Runs
//! After the type legalizer and before the third combine; not wired in yet.
//! This piece has the driver, `Promote` of the simple integer operations, and
//! no `Expand` or library cases; a node that needs one is refused by name
//! ([`LegalizeError::Unsupported`]) until B1b and B1e.
//!
//! SD41 (structural, no cost): the pin deletes dead nodes (`DeleteNode`,
//! `RemoveDeadNodes`) and listens for it (`DAGNodeDeletedListener`). Our arena
//! DAG deletes no node, so replaced nodes stay and the walk skips a node
//! nothing reads.
//!
//! # See also
//! LLVM's `SelectionDAG::Legalize`
//! ([L6301](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/LegalizeDAG.cpp#L6301)),
//! `LegalizeOp`
//! ([L982](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/LegalizeDAG.cpp#L982)),
//! `PromoteNode`
//! ([L5432](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/LegalizeDAG.cpp#L5432)).

use llrm_mir::hash::HashSet;
use llrm_sdag::lowering::TypeAction;

use super::actions::{Action, TargetLowering};
use super::dag::{MemBase, MemInfo, NodeData, SDNodeFlags, SDValue, SelectionDAG};
use super::isd::{CondCode, ISD};
use super::legalize_types::LegalizeError;
use super::mvt::{EVT, MVT};

/// `FloatSignAsInt`: a float's sign bit as part of an integer.
struct FloatSignAsInt {
    float_vt: EVT,
    int_value: SDValue,
    sign_mask: u128,
    sign_bit: u32,
    /// Set where the float went through memory.
    spill: Option<SignSpill>,
}

/// The stack slot a float's sign byte is read from and written back to.
struct SignSpill {
    chain: SDValue,
    float_ptr: SDValue,
    float_info: MemInfo,
    int_ptr: SDValue,
    int_info: MemInfo,
}

/// The bits of an integer type, as a mask.
fn mask_of(vt: EVT) -> u128 {
    match vt.size_in_bits() {
        128 => u128::MAX,
        bits => (1u128 << bits) - 1,
    }
}

/// What the target supplies (`TLI.LowerOperation`).
pub trait Hooks {
    /// The legal replacement of `node` (its first result), or `None` to have
    /// the node expanded instead.
    fn lower_operation(
        &mut self,
        dag: &mut SelectionDAG,
        node: SDValue,
    ) -> Option<SDValue>;

    /// `TargetLowering::makeLibCall`: a call to the routine `name` with
    /// `args`, whose result is a `ret`; `None` where the target cannot make
    /// one.
    /// `getStackPointerRegisterToSaveRestore` and the frame's stack alignment:
    /// the register `STACKSAVE` reads and `STACKRESTORE` and
    /// `DYNAMIC_STACKALLOC` write; none: the target lowers them itself.
    fn stack_pointer(&self) -> Option<(llrm_lir::registers::RegId, u64)> {
        None
    }

    fn make_lib_call(
        &mut self,
        _dag: &mut SelectionDAG,
        _name: &'static str,
        _args: &[SDValue],
        _ret: EVT,
        _signed: bool,
    ) -> Option<SDValue> {
        None
    }

    /// `makeLibCall` on `chain`: the call is ordered after what `chain` ends
    /// and its out chain is returned with the result (a constrained FP node's
    /// routine must not move across a rounding-mode change). `None` where the
    /// target cannot make one.
    /// Whether a routine `make_lib_call_chained` has no answer for is called
    /// by the target's native C convention (integer and scalar float
    /// arguments in the registers it names).
    fn calls_by_native_convention(&self) -> bool {
        false
    }

    fn make_lib_call_chained(
        &mut self,
        _dag: &mut SelectionDAG,
        _name: &'static str,
        _args: &[SDValue],
        _ret: EVT,
        _signed: bool,
        _chain: SDValue,
    ) -> Option<(SDValue, SDValue)> {
        None
    }

    /// `makeLibCall` after type legalization, for a result too wide for a
    /// register: the routine `name` with `args`, its result the parts `rets`
    /// (the pin's `MERGE_VALUES` operands, in register order); `None` where the
    /// target cannot make one.
    fn make_lib_call_parts(
        &mut self,
        _dag: &mut SelectionDAG,
        _name: &'static str,
        _args: &[SDValue],
        _rets: &[EVT],
        _signed: bool,
    ) -> Option<Vec<SDValue>> {
        None
    }

    /// `TLI.isTruncateFree(from, to)`, as [`CombineHooks`] answers it.
    ///
    /// [`CombineHooks`]: super::dag_combiner::CombineHooks::is_truncate_free
    fn is_truncate_free(
        &self,
        _from: EVT,
        _to: EVT,
    ) -> bool {
        false
    }

    /// `DataLayout::isLittleEndian`: which half of a split argument or result
    /// comes first.
    fn little_endian(&self) -> bool {
        true
    }
}

/// A target with no custom lowering.
pub struct NoHooks;

impl Hooks for NoHooks {
    fn lower_operation(
        &mut self,
        _dag: &mut SelectionDAG,
        _node: SDValue,
    ) -> Option<SDValue> {
        None
    }
}

pub struct DagLegalizer<'a, H: Hooks> {
    dag: &'a mut SelectionDAG,
    tli: &'a TargetLowering,
    hooks: &'a mut H,
    /// The target whose C convention a routine is called by, where its hooks
    /// say so ([`Hooks::calls_by_native_convention`]).
    target: Option<&'a dyn llrm_target::Target>,
    legalized: HashSet<u32>,
    /// The topological sweeps `run` made.
    pub sweeps: u32,
}

impl<'a, H: Hooks> DagLegalizer<'a, H> {
    pub fn new(
        dag: &'a mut SelectionDAG,
        tli: &'a TargetLowering,
        hooks: &'a mut H,
    ) -> DagLegalizer<'a, H> {
        let legalized = HashSet::with_capacity_and_hasher(dag.nodes().len(), Default::default());
        DagLegalizer { dag, tli, hooks, target: None, legalized, sweeps: 0 }
    }

    /// The target a library routine is called through.
    pub fn with_target(
        mut self,
        target: &'a dyn llrm_target::Target,
    ) -> Self {
        self.target = Some(target);
        self
    }

    /// `makeLibCall` of a node with no chain: the target's own way, else the
    /// chained call from the entry node (the pin's `InChain` default).
    fn lib_call(
        &mut self,
        name: &'static str,
        args: &[SDValue],
        ret: EVT,
        signed: bool,
    ) -> Option<SDValue> {
        if let Some(result) = self.hooks.make_lib_call(self.dag, name, args, ret, signed) {
            return Some(result);
        }
        let entry = self.dag.entry_node();
        self.lib_call_chained(name, args, ret, signed, entry).map(|(result, _)| result)
    }

    /// `makeLibCall` on `chain`: the hooks' call, else (where they ask for it)
    /// the routine called by the target's native C convention.
    fn lib_call_chained(
        &mut self,
        name: &'static str,
        args: &[SDValue],
        ret: EVT,
        signed: bool,
        chain: SDValue,
    ) -> Option<(SDValue, SDValue)> {
        if let Some(call) = self.hooks.make_lib_call_chained(self.dag, name, args, ret, signed, chain) {
            return Some(call);
        }
        if !self.hooks.calls_by_native_convention() {
            return None;
        }
        let env = super::libcall::CallEnv {
            arch: self.target?,
            pointer: self.dag.config().pointer,
            call: super::builder::LoweringNodes::installed().call?,
        };
        // The routine as the runtime table spells and calls it, as the type
        // legalizer's `soft_call` does.
        let (symbol, convention) = (self.tli.libcall_symbol(name), self.tli.libcall_convention(name));
        let (values, out) = super::libcall::c_lib_call_on(self.dag, &env, chain, &symbol, convention, args, ret)?;
        Some((*values.first()?, out))
    }

    /// `SelectionDAG::Legalize`.
    pub fn run(&mut self) -> Result<(), LegalizeError> {
        loop {
            let mut any = false;
            let nodes = self.dag.nodes().len();
            self.sweeps += 1;
            for n in self.reverse_topological() {
                if self.is_dead(n) || !self.legalized.insert(n) {
                    continue;
                }
                any = true;
                self.dag.cur_order = self.dag.node(SDValue { node: n, res: 0 }).order;
                self.legalize_op(n)?;
                // `ReplaceAllUsesWith` deletes the node it replaced, and what
                // only it read.
                self.dag.delete_replaced(n);
                self.dag.forget_replaced(n);
            }
            // A sweep that built no node leaves nothing new to legalize.
            if !any || self.dag.nodes().len() == nodes {
                return Ok(());
            }
        }
    }

    /// The nodes reachable from the root, users before their operands.
    fn reverse_topological(&self) -> Vec<u32> {
        let mut order = Vec::new();
        let mut seen = HashSet::with_capacity_and_hasher(self.dag.nodes().len(), Default::default());
        let mut stack = vec![(self.dag.get_root().node, false)];
        while let Some((n, expanded)) = stack.pop() {
            if expanded {
                order.push(n);
                continue;
            }
            if !seen.insert(n) {
                continue;
            }
            stack.push((n, true));
            for op in &self.dag.node(SDValue { node: n, res: 0 }).ops {
                stack.push((op.node, false));
            }
        }
        order.reverse();
        order
    }

    /// A node nothing reads that is not the root.
    fn is_dead(
        &self,
        n: u32,
    ) -> bool {
        if n == self.dag.get_root().node {
            return false;
        }
        let results = self.dag.node(SDValue { node: n, res: 0 }).values.len() as u8;
        !(0..results).any(|res| self.dag.has_users(SDValue { node: n, res }))
    }

    /// The type the action table is asked about for `value`'s node (the
    /// switch at the top of `LegalizeOp`).
    fn action_type(
        &self,
        node: SDValue,
    ) -> EVT {
        match self.dag.opcode(node) {
            ISD::Br | ISD::BrCond | ISD::BrCC | ISD::BrJT | ISD::VAArg => EVT::OTHER,
            ISD::SIntToFp | ISD::UIntToFp | ISD::LRint | ISD::LLRint | ISD::LRound | ISD::LLRound => {
                self.dag.value_type(self.dag.operand(node, 0))
            }
            // The constrained forms are registered by the input type too, and
            // it is operand 1 (operand 0 is the chain).
            ISD::StrictSIntToFp | ISD::StrictUIntToFp | ISD::StrictFSetCC | ISD::StrictFSetCCS => {
                self.dag.value_type(self.dag.operand(node, 1))
            }
            // `VectorLegalizer::LegalizeOp`: a reduction is asked of its
            // vector's type.
            op if op.vec_reduce_base_opcode().is_some() => self.dag.value_type(self.dag.operand(node, 0)),
            ISD::SignExtendInReg => match self.dag.node(self.dag.operand(node, 1)).data {
                NodeData::ValueType(inner) => inner,
                _ => self.dag.value_type(node),
            },
            // `SETCCCARRY` is asked of its operands' type, as `SETCC` is
            // (`LegalizeOp`'s `case ISD::SETCCCARRY`).
            ISD::SetCC | ISD::SetCCCarry | ISD::Store => {
                self.dag.value_type(self.dag.operand(node, if self.dag.opcode(node) == ISD::Store { 1 } else { 0 }))
            }
            _ => self.dag.value_type(node),
        }
    }

    /// `LegalizeOp`'s adjustment of a shift or rotate amount to the target's
    /// shift amount type ([L1298][pin]; X86 has `i8` for scalars):
    /// `getShiftAmountOperand` on the amount, which is operand 1, or
    /// operand 2 of a funnel shift or a double-width shift.
    ///
    /// [pin]:
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/LegalizeDAG.cpp#L1298
    fn fix_shift_amount(
        &mut self,
        n: u32,
    ) -> u32 {
        let at = SDValue { node: n, res: 0 };
        let amount_at = match self.dag.opcode(at) {
            ISD::Shl | ISD::Srl | ISD::Sra | ISD::Rotl | ISD::Rotr => 1,
            ISD::FShl | ISD::FShr | ISD::ShlParts | ISD::SrlParts | ISD::SraParts => 2,
            _ => return n,
        };
        // `getShiftAmountOperand`: a vector shift's amount is a vector of the
        // value's type and stays as it is (it was truncated to a scalar).
        if self.dag.value_type(at).is_vector() {
            return n;
        }
        let amount = self.dag.operand(at, amount_at);
        let want = self.tli.types.shift_amount_type(self.dag.value_type(at));
        if !self.dag.value_type(amount).is_integer() || self.dag.value_type(amount) == want {
            return n;
        }
        let mut ops: Vec<SDValue> = (0..=amount_at).map(|i| self.dag.operand(at, i)).collect();
        ops[amount_at] = self.dag.get_zext_or_trunc(amount, want);
        let new = self.dag.update_node_operands(n, &ops);
        if new != n {
            let results = self.dag.node(at).values.len() as u8;
            for res in 0..results {
                self.replace_node(SDValue { node: n, res }, SDValue { node: new, res });
            }
        }
        new
    }

    /// `LegalizeLoadOps` for an extending load of memory that is not a power
    /// of two wide (`i56`, seven bytes): a zero-extending load of each power of
    /// two it is the sum of, shifted into place and or-ed, sign-extended in
    /// the register for a signed load. The value and the chain it replaces.
    fn expand_odd_ext_load(
        &mut self,
        node: SDValue,
    ) -> Option<(SDValue, SDValue)> {
        if self.dag.opcode(node) != ISD::Load {
            return None;
        }
        let NodeData::Mem(info) = self.dag.node(node).data else { return None };
        let vt = self.dag.value_type(node);
        let pieces = super::legalize_types::odd_memory(info.mem_vt)
            .filter(|_| vt.size_in_bits() > info.mem_vt.size_in_bits())?;
        let (chain, ptr) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
        let mut joined: Option<SDValue> = None;
        let mut chains = Vec::new();
        let mut at = 0u32;
        for piece in pieces {
            let piece_ptr = if at == 0 {
                ptr
            } else {
                let by = self.dag.get_constant(u128::from(at / 8), self.dag.value_type(ptr));
                self.dag.get_node(ISD::Add, self.dag.value_type(ptr), &[ptr, by])
            };
            let piece_info = MemInfo {
                mem_vt: piece,
                align: if at == 0 { info.align } else { info.align.min(at / 8) },
                ext: Some(super::actions::LoadExt::ZExtLoad),
                ..info
            };
            let part = self.dag.get_ext_load(super::actions::LoadExt::ZExtLoad, vt, chain, piece_ptr, piece_info);
            chains.push(SDValue { node: part.node, res: 1 });
            // the pieces lie widest first in memory: the low bits first on a
            // little-endian target, the high bits first on a big-endian one
            let shift =
                if self.dag.config().big_endian { info.mem_vt.size_in_bits() - at - piece.size_in_bits() } else { at };
            let part = if shift == 0 {
                part
            } else {
                let by = self.dag.get_constant(u128::from(shift), EVT::I8);
                self.dag.get_node(ISD::Shl, vt, &[part, by])
            };
            joined = Some(match joined {
                Some(low) => self.dag.get_node(ISD::Or, vt, &[low, part]),
                None => part,
            });
            at += piece.size_in_bits();
        }
        let mut value = joined?;
        if info.ext == Some(super::actions::LoadExt::SExtLoad) {
            let ty = self.dag.get_value_type_node(info.mem_vt);
            value = self.dag.get_node(ISD::SignExtendInReg, vt, &[value, ty]);
        }
        Some((value, self.dag.get_token_factor(&chains)))
    }

    /// `LegalizeLoadOps`, extending loads of memory narrower than its store
    /// size (`i1`): with the action `Promote`, a byte-sized extending load of
    /// the same kind, and for a sign extension the bit sign-extended in the
    /// register. The value and the chain it replaces.
    ///
    /// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/LegalizeDAG.cpp#L483>
    fn promote_sub_byte_ext_load(
        &mut self,
        node: SDValue,
    ) -> Option<(SDValue, SDValue)> {
        if self.dag.opcode(node) != ISD::Load {
            return None;
        }
        let NodeData::Mem(info) = self.dag.node(node).data else { return None };
        let ext = info.ext?;
        let bits = info.mem_vt.size_in_bits();
        if bits == 0 || bits % 8 == 0 || bits > 8 || !info.mem_vt.is_integer() {
            return None;
        }
        // "Some targets pretend to have an `i1` loading operation": only an
        // `i1` the target does not promote is left alone.
        if let (EVT::Simple(wide), EVT::Simple(MVT::I1)) = (self.dag.value_type(node), info.mem_vt)
            && self.tli.load_ext_action(ext, wide, MVT::I1) != Action::Promote
        {
            return None;
        }
        let vt = self.dag.value_type(node);
        let (chain, ptr) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
        let kind = if ext == super::actions::LoadExt::ZExtLoad {
            super::actions::LoadExt::ZExtLoad
        } else {
            super::actions::LoadExt::ExtLoad
        };
        let store_vt = EVT::integer(bits.next_multiple_of(8));
        let narrow = MemInfo { mem_vt: store_vt, ext: None, ..info };
        let byte = if vt == store_vt {
            self.dag.get_load(vt, chain, ptr, narrow)
        } else {
            self.dag.get_ext_load(kind, vt, chain, ptr, narrow)
        };
        let ty = self.dag.get_value_type_node(info.mem_vt);
        let value = if ext == super::actions::LoadExt::SExtLoad {
            self.dag.get_node(ISD::SignExtendInReg, vt, &[byte, ty])
        } else if ext == super::actions::LoadExt::ZExtLoad || vt == store_vt {
            // `ExtType == ISD::ZEXTLOAD || NVT == Result.getValueType()`: all
            // the top bits are zero, which the optimizers are told.
            self.dag.get_node(ISD::AssertZext, vt, &[byte, ty])
        } else {
            byte
        };
        Some((value, SDValue { node: byte.node, res: 1 }))
    }

    /// `scalarizeVectorLoad` of a vector whose elements are not bytes
    /// (`<16 x i1>`), where no register holds the memory type: one load of the
    /// packed integer, each lane its shift and mask, built into the vector. The
    /// value and the chain it replaces.
    ///
    /// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp#L11669>
    fn scalarize_packed_vector_load(
        &mut self,
        node: SDValue,
    ) -> Option<(SDValue, SDValue)> {
        if self.dag.opcode(node) != ISD::Load {
            return None;
        }
        let NodeData::Mem(info) = self.dag.node(node).data else { return None };
        let (src_vt, dst_vt) = (info.mem_vt, self.dag.value_type(node));
        if !src_vt.is_vector() || !dst_vt.is_vector() || self.tli.types.is_type_legal(src_vt) {
            return None;
        }
        let lane = src_vt.element();
        if lane.size_in_bits() % 8 == 0
            || !self.tli.types.is_type_legal(dst_vt.element()) && dst_vt.element() != EVT::I8
        {
            return None;
        }
        let (chain, ptr) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
        let load_bits = src_vt.size_in_bits().next_multiple_of(8);
        let load_vt = EVT::integer(load_bits);
        let packed_vt = EVT::integer(src_vt.size_in_bits());
        // Loaded whole, the top bits unmasked: it makes the code worse.
        let load = self
            .dag
            .get_ext_load(
                super::actions::LoadExt::ExtLoad,
                load_vt,
                chain,
                ptr,
                MemInfo { mem_vt: packed_vt, ext: None, ..info },
            );
        let mask = self.dag.get_constant(super::fold::mask(lane.size_in_bits()), load_vt);
        let lanes: Vec<SDValue> = (0..src_vt.lanes())
            .map(|at| {
                let index = if self.dag.config().big_endian { src_vt.lanes() - 1 - at } else { at };
                let by = self.dag.get_constant(u128::from(index * lane.size_in_bits()), EVT::I8);
                let shifted = self.dag.get_node(ISD::Srl, load_vt, &[load, by]);
                let bits = self.dag.get_node(ISD::And, load_vt, &[shifted, mask]);
                let scalar = self.dag.get_node(ISD::Truncate, lane, &[bits]);
                match info.ext {
                    None => scalar,
                    Some(ext) => {
                        let op = match ext {
                            super::actions::LoadExt::SExtLoad => ISD::SignExtend,
                            super::actions::LoadExt::ZExtLoad => ISD::ZeroExtend,
                            super::actions::LoadExt::ExtLoad => ISD::AnyExtend,
                        };
                        self.dag.get_node(op, dst_vt.element(), &[scalar])
                    }
                }
            })
            .collect();
        let value = self.dag.get_build_vector(dst_vt, &lanes);
        Some((value, SDValue { node: load.node, res: 1 }))
    }

    /// `LegalizeLoadOps`, extending loads: one the target does not have is an
    /// any-extending load and an extension in the register. The value and
    /// the chain it replaces.
    fn expand_ext_load(
        &mut self,
        node: SDValue,
    ) -> Option<(SDValue, SDValue)> {
        if self.dag.opcode(node) != ISD::Load {
            return None;
        }
        let NodeData::Mem(info) = self.dag.node(node).data else { return None };
        let ext = info.ext.filter(|ext| *ext != super::actions::LoadExt::ExtLoad)?;
        let (EVT::Simple(wide), EVT::Simple(mem)) = (self.dag.value_type(node), info.mem_vt) else { return None };
        if self.tli.load_ext_action(ext, wide, mem) != Action::Expand {
            return None;
        }
        let vt = self.dag.value_type(node);
        let (chain, ptr) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
        // A memory type a register holds (`isTypeLegal(SrcVT)`): a plain load
        // and the extension of it.
        if info.mem_vt.is_vector() && self.tli.types.is_type_legal(info.mem_vt) {
            let load = self.dag.get_load(info.mem_vt, chain, ptr, MemInfo { ext: None, ..info });
            let op = if ext == super::actions::LoadExt::SExtLoad { ISD::SignExtend } else { ISD::ZeroExtend };
            let value = self.dag.get_node(op, vt, &[load]);
            return Some((value, SDValue { node: load.node, res: 1 }));
        }
        let any =
            self.dag.get_ext_load(super::actions::LoadExt::ExtLoad, vt, chain, ptr, MemInfo { ext: None, ..info });
        let value = if ext == super::actions::LoadExt::SExtLoad {
            let ty = self.dag.get_value_type_node(info.mem_vt);
            self.dag.get_node(ISD::SignExtendInReg, vt, &[any, ty])
        } else {
            let mask = self.dag.get_constant(super::fold::mask(info.mem_vt.size_in_bits()), vt);
            self.dag.get_node(ISD::And, vt, &[any, mask])
        };
        Some((value, SDValue { node: any.node, res: 1 }))
    }

    /// `LegalizeStoreOps`, a truncating store of memory that is not a whole
    /// number of bytes ("TRUNCSTORE:i1 X -> TRUNCSTORE:i8 (and X, 1)"): a
    /// byte-sized truncating store of the value with its upper bits zero.
    ///
    /// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/LegalizeDAG.cpp#L1260>
    fn promote_sub_byte_trunc_store(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        if self.dag.opcode(node) != ISD::Store {
            return None;
        }
        let NodeData::Mem(info) = self.dag.node(node).data else { return None };
        let (chain, value, ptr) = (self.dag.operand(node, 0), self.dag.operand(node, 1), self.dag.operand(node, 2));
        let vt = self.dag.value_type(value);
        let bits = info.mem_vt.size_in_bits();
        if !info.mem_vt.is_integer() || bits % 8 == 0 || bits >= vt.size_in_bits() {
            return None;
        }
        let mask = self.dag.get_constant(super::fold::mask(bits), vt);
        let value = self.dag.get_node(ISD::And, vt, &[value, mask]);
        let byte = MemInfo { mem_vt: EVT::integer(bits.div_ceil(8) * 8), ..info };
        Some(self.dag.get_store(chain, value, ptr, byte))
    }

    /// `LegalizeStoreOps`, a truncating store the target does not have
    /// (`getTruncStoreAction` is `Expand`): the value truncated to the memory
    /// type, then a plain store of it.
    ///
    /// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/LegalizeDAG.cpp#L1346>
    fn expand_trunc_store(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        if self.dag.opcode(node) != ISD::Store {
            return None;
        }
        let NodeData::Mem(info) = self.dag.node(node).data else { return None };
        let (chain, value, ptr) = (self.dag.operand(node, 0), self.dag.operand(node, 1), self.dag.operand(node, 2));
        let (EVT::Simple(wide), EVT::Simple(mem)) = (self.dag.value_type(value), info.mem_vt) else { return None };
        if info.mem_vt.size_in_bits() >= self.dag.value_type(value).size_in_bits()
            || self.tli.trunc_store_action(wide, mem) != Action::Expand
        {
            return None;
        }
        if info.mem_vt.is_vector() && !self.tli.types.is_type_legal(info.mem_vt) {
            return self.scalarize_vector_store(chain, value, ptr, info);
        }
        let truncated = self.dag.get_node(ISD::Truncate, info.mem_vt, &[value]);
        Some(self.dag.get_store(chain, truncated, ptr, info))
    }

    /// `scalarizeVectorStore`, where no register holds the memory type (the
    /// pin's `VectorLegalizer::ExpandStore`): a truncating store of each lane.
    /// Lanes under a byte are not handled.
    ///
    /// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp#L11757>
    fn scalarize_vector_store(
        &mut self,
        chain: SDValue,
        value: SDValue,
        ptr: SDValue,
        info: MemInfo,
    ) -> Option<SDValue> {
        let lane = info.mem_vt.element();
        let held = self.dag.value_type(value).element();
        let held = if self.tli.types.is_type_legal(held) { held } else { EVT::I32 };
        // Lanes that are not bytes are stored as the integer built of them
        // (`scalarizeVectorStore`: a vector is stored without padding).
        if lane.size_in_bits() % 8 != 0 {
            let int_vt = EVT::integer(info.mem_vt.size_in_bits());
            let int_vt = if self.tli.types.is_type_legal(int_vt) {
                int_vt
            } else {
                EVT::integer(info.mem_vt.size_in_bits().next_multiple_of(8))
            };
            let mut current = self.dag.get_constant(0, int_vt);
            for at in 0..info.mem_vt.lanes() {
                let index = self.dag.get_constant(u128::from(at), EVT::I64);
                let one = self.dag.get_node(ISD::ExtractElement, held, &[value, index]);
                let truncated = self.dag.get_node(ISD::Truncate, lane, &[one]);
                let widened = self.dag.get_node(ISD::ZeroExtend, int_vt, &[truncated]);
                let into = if self.dag.config().big_endian { info.mem_vt.lanes() - 1 - at } else { at };
                let by = self.dag.get_constant(u128::from(into * lane.size_in_bits()), EVT::I8);
                let shifted = self.dag.get_node(ISD::Shl, int_vt, &[widened, by]);
                current = self.dag.get_node(ISD::Or, int_vt, &[current, shifted]);
            }
            return Some(self.dag.get_store(chain, current, ptr, MemInfo { mem_vt: int_vt, ..info }));
        }
        let held = self.dag.value_type(value).element();
        let held = if self.tli.types.is_type_legal(held) { held } else { EVT::I32 };
        let step = lane.size_in_bits() / 8;
        let stores: Vec<SDValue> = (0..info.mem_vt.lanes())
            .map(|at| {
                let index = self.dag.get_constant(u128::from(at), EVT::I64);
                let one = self.dag.get_node(ISD::ExtractElement, held, &[value, index]);
                let offset = at * step;
                let address = self.dag.get_object_ptr_offset(ptr, i64::from(offset));
                // `commonAlignment`
                let align = if offset == 0 { info.align } else { info.align.min(1 << offset.trailing_zeros()) };
                self.dag.get_store(chain, one, address, MemInfo { mem_vt: lane, align, ..info })
            })
            .collect();
        Some(self.dag.get_token_factor(&stores))
    }

    /// `LegalizeLoadOps` and `LegalizeStoreOps` where `getLoadExtAction` or
    /// `getTruncStoreAction` is `Custom`: the target's lowering replaces the
    /// access; where it declines the access is expanded as usual.
    fn custom_extending_access(
        &mut self,
        node: SDValue,
    ) -> bool {
        let NodeData::Mem(info) = self.dag.node(node).data else { return false };
        let custom = match self.dag.opcode(node) {
            ISD::Load => match (info.ext, self.dag.value_type(node), info.mem_vt) {
                (Some(ext), EVT::Simple(wide), EVT::Simple(mem)) => {
                    self.tli.load_ext_action(ext, wide, mem) == Action::Custom
                }
                _ => false,
            },
            ISD::Store => match (self.dag.value_type(self.dag.operand(node, 1)), info.mem_vt) {
                (EVT::Simple(wide), EVT::Simple(mem)) => {
                    self.dag.value_type(self.dag.operand(node, 1)).bits_gt(info.mem_vt)
                        && self.tli.trunc_store_action(wide, mem) == Action::Custom
                }
                _ => false,
            },
            _ => false,
        };
        if !custom {
            return false;
        }
        let Some(result) = self.hooks.lower_operation(self.dag, node) else { return false };
        if result != node {
            let results = self.dag.node(node).values.len() as u8;
            if results > 1 && self.dag.node(result).values.len() == results as usize {
                for res in 0..results {
                    self.replace_node(SDValue { node: node.node, res }, SDValue { node: result.node, res });
                }
            } else {
                self.replace_node(node, result);
            }
        }
        true
    }

    /// `LegalizeOp`.
    fn legalize_op(
        &mut self,
        n: u32,
    ) -> Result<(), LegalizeError> {
        let n = self.fix_shift_amount(n);
        let node = SDValue { node: n, res: 0 };
        if matches!(self.dag.opcode(node), ISD::TargetConstant | ISD::Register) {
            return Ok(());
        }
        if self.dag.opcode(node) == ISD::ConstantFP {
            return self.legalize_constant_fp(node);
        }
        if self.custom_extending_access(node) {
            return Ok(());
        }
        if let Some(store) = self.promote_sub_byte_trunc_store(node).or_else(|| self.expand_trunc_store(node)) {
            self.replace_node(node, store);
            return Ok(());
        }
        if let Some(result) = self
            .expand_odd_ext_load(node)
            .or_else(|| self.scalarize_packed_vector_load(node))
            .or_else(|| self.promote_sub_byte_ext_load(node))
            .or_else(|| self.expand_ext_load(node))
        {
            self.replace_node(node, result.0);
            self.replace_node(SDValue { node: n, res: 1 }, result.1);
            return Ok(());
        }
        let vt = self.action_type(node);
        let mut action = match vt {
            EVT::Simple(_) => self.tli.operation_action(self.dag.opcode(node), vt),
            EVT::Int(_) | EVT::Vector(..) => Action::Expand,
        };
        // `EXTRACT_ELEMENT` lies about being legal: when it claims to be, it is
        // expanded. The same node taking a vector is `EXTRACT_VECTOR_ELT`.
        if self.dag.opcode(node) == ISD::ExtractElement
            && action == Action::Legal
            && !self.dag.value_type(self.dag.operand(node, 0)).is_vector()
        {
            action = Action::Expand;
        }
        // `EXTRACT_VECTOR_ELT` is asked of its vector's type: a target that
        // lowers it by hand says so there.
        if self.dag.opcode(node) == ISD::ExtractElement
            && let source @ EVT::Simple(_) = self.dag.value_type(self.dag.operand(node, 0))
            && source.is_vector()
            && self.tli.operation_action(ISD::ExtractElement, source) == Action::Custom
        {
            action = Action::Custom;
        }
        // `LegalizeOp`'s `CCOperand`: the code of a constrained compare is
        // operand 3, after the chain and the two values; a `SELECT_CC`'s is
        // operand 4, asked of the compared type.
        let cc_operand = match self.dag.opcode(node) {
            ISD::SetCC => Some((2, vt)),
            ISD::StrictFSetCC | ISD::StrictFSetCCS => Some((3, vt)),
            ISD::SelectCC => Some((4, self.dag.value_type(self.dag.operand(node, 0)))),
            _ => None,
        };
        if let Some((cc_operand, compared)) = cc_operand
            && let (EVT::Simple(operand), NodeData::CondCode(cc)) =
                (compared, self.dag.node(self.dag.operand(node, cc_operand)).data)
            && self.tli.cond_code_action(cc, operand) == Action::Expand
        {
            action = Action::Expand;
        }
        if action == Action::Custom {
            if let Some(result) = self.hooks.lower_operation(self.dag, node) {
                if result != node {
                    // A node with several results is replaced result by result
                    // (the node of `MERGE_VALUES` the target returns).
                    let results = self.dag.node(node).values.len() as u8;
                    if results > 1 && self.dag.node(result).values.len() == results as usize {
                        for res in 0..results {
                            self.replace_node(SDValue { node: n, res }, SDValue { node: result.node, res });
                        }
                    } else {
                        self.replace_node(node, result);
                    }
                }
                return Ok(());
            }
            action = Action::Expand;
        }
        match action {
            Action::Legal => Ok(()),
            Action::Promote => self.promote_node(node),
            // DEVIATE CTPOP-LIBCALL-OS: a count the target's hook did not
            // lower is the routine's call in a function tuned for size.
            Action::Expand
                if self.dag.opcode(node) == ISD::CtPop
                    && self.tli.ctpop_libcall()
                    && self.tli.libcall_name(ISD::CtPop, vt).is_some() =>
            {
                self.convert_node_to_libcall(node, vt)
            }
            Action::Expand => match self.expand_node(node) {
                Some(results) => {
                    for (res, new) in results.into_iter().enumerate() {
                        self.replace_node(SDValue { node: node.node, res: res as u8 }, new);
                    }
                    Ok(())
                }
                None => self.convert_node_to_libcall(node, vt),
            },
            Action::LibCall => self.convert_node_to_libcall(node, vt),
            Action::Custom => {
                Err(LegalizeError::Unsupported { op: self.dag.opcode(node), ty: vt, what: "expand node" })
            }
        }
    }

    /// `ConvertNodeToLibcall` for the integer `MUL`, `SDIV`, `UDIV`, `SREM`
    /// and `UREM` (`ExpandIntLibCall`): the target's routine for the type,
    /// called on the entry chain, as the pin does.
    fn convert_node_to_libcall(
        &mut self,
        node: SDValue,
        vt: EVT,
    ) -> Result<(), LegalizeError> {
        let op = self.dag.opcode(node);
        let refused = LegalizeError::Unsupported { op, ty: vt, what: "convert node to libcall" };
        // `ExpandBitCountingLibCall` (CTLZ_ZERO_POISON, CTPOP; DEVIATE BC1 adds
        // CTTZ_ZERO_POISON): the value as is, the routine's `int`
        // result sign-extended or truncated to the node's type.
        if matches!(op, ISD::CtLzZeroPoison | ISD::CtPop | ISD::CtTzZeroPoison) {
            let Some(name) = self.tli.libcall_name(op, vt) else { return Err(refused) };
            let mut arg = self.dag.operand(node, 0);
            // DEVIATE CTPOP-LIBCALL-OS: a target whose `i32` routine is the
            // `i64` one (libgcc on x86-64 has no `__popcountsi2`) counts the
            // zero extension.
            if vt != EVT::I64 && self.tli.libcall_name(op, EVT::I64) == Some(name) {
                arg = self.dag.get_zext_or_trunc(arg, EVT::I64);
            }
            let int = EVT::integer(self.tli.types.int_size());
            let Some(call) = self.lib_call(name, &[arg], int, false) else { return Err(refused) };
            let ret = self.dag.value_type(node);
            let result = self.dag.get_sext_or_trunc(call, ret);
            self.replace_node(node, result);
            return Ok(());
        }
        if matches!(
            op,
            ISD::StrictFAdd
                | ISD::StrictFSub
                | ISD::StrictFMul
                | ISD::StrictFDiv
                | ISD::StrictFRint
                | ISD::StrictFpExtend
                | ISD::StrictFpRound
                | ISD::StrictFpToSInt
                | ISD::StrictFpToUInt
                | ISD::StrictSIntToFp
                | ISD::StrictUIntToFp
        ) {
            return self.convert_strict_node_to_libcall(node, op).ok_or(refused);
        }
        // `ExpandNode`, `TRAP` the target does not have: a call of `abort`
        // on the node's chain.
        if op == ISD::Trap {
            let chain = self.dag.operand(node, 0);
            let (_, out) = self.lib_call_chained("abort", &[], EVT::OTHER, false, chain).ok_or(refused)?;
            self.replace_node(node, out);
            return Ok(());
        }
        // L5954..L5965: the routine returns the first result and writes the
        // second through a pointer.
        if matches!(op, ISD::FFrexp | ISD::FModf) {
            return self.convert_multiple_result_node_to_libcall(node, vt).ok_or(refused);
        }
        // L5011: `__powi?f2` where the target has it, else `pow` of the
        // exponent converted.
        if op == ISD::FPowI {
            let exponent = self.dag.operand(node, 1);
            let Some(name) = self.tli.libcall_name(op, vt) else {
                let converted = self.dag.get_node(ISD::SIntToFp, vt, &[exponent]);
                let result = self.dag.get_node(ISD::FPow, vt, &[self.dag.operand(node, 0), converted]);
                self.replace_node(node, result);
                return Ok(());
            };
            if self.dag.value_type(exponent).size_in_bits() != self.tli.types.int_size() {
                return Err(LegalizeError::Unsupported {
                    op,
                    ty: vt,
                    what: "powi exponent does not match sizeof(int)",
                });
            }
            let args = [self.dag.operand(node, 0), exponent];
            let Some(result) = self.lib_call(name, &args, vt, true) else { return Err(refused) };
            self.replace_node(node, result);
            return Ok(());
        }
        let (signed, arity) = match op {
            // `ExpandFPLibCall`: the exponent is a signed `int`.
            ISD::FLdexp => (true, 2),
            ISD::SDiv | ISD::SRem => (true, 2),
            ISD::UDiv | ISD::URem | ISD::Mul => (false, 2),
            // `ExpandFPLibCall`: every operand, none signed.
            ISD::FAdd | ISD::FSub | ISD::FMul | ISD::FDiv => (false, 2),
            op => match llrm_sdag::actions::libm_operands(op) {
                Some(operands) => (false, operands),
                None => return Err(refused),
            },
        };
        let Some(name) = self.tli.libcall_name(op, vt) else { return Err(refused) };
        let args: Vec<SDValue> = (0..arity).map(|at| self.dag.operand(node, at)).collect();
        // `vt` is the type the action is keyed by: `LRINT` of a float returns
        // an integer.
        let ret = self.dag.value_type(node);
        let Some(result) = self.lib_call(name, &args, ret, signed) else { return Err(refused) };
        self.replace_node(node, result);
        Ok(())
    }

    /// `ConvertNodeToLibcall` for `FFREXP` and `FMODF`
    /// (`expandMultipleResultFPLibCall`): the routine called with the operand
    /// and a stack slot for the second result, which is loaded after the call.
    fn convert_multiple_result_node_to_libcall(
        &mut self,
        node: SDValue,
        vt: EVT,
    ) -> Option<()> {
        let name = self.tli.libcall_name(self.dag.opcode(node), vt)?;
        let operand = self.dag.operand(node, 0);
        let result_vts = self.dag.node(node).values.clone();
        let folded = self.dag.foldable_result_stores(node.node, 0);
        let call = self.dag.begin_multiple_result_call(&[operand], &result_vts, 0, &folded);
        let (value, chain) = self.lib_call_chained(name, &call.args, result_vts[0], false, call.chain)?;
        let results = call.finish(self.dag, value, chain, |dag, chain, address, info| {
            dag.get_load(info.mem_vt, chain, address, info)
        });
        for (res, new) in results.into_iter().enumerate() {
            self.replace_node(SDValue { node: node.node, res: res as u8 }, new);
        }
        Some(())
    }

    /// `ConvertNodeToLibcall` for a constrained FP node (`ExpandFPLibCall`,
    /// the `STRICT_SINT_TO_FP`, `STRICT_FP_TO_SINT`, `STRICT_FP_ROUND` and
    /// `STRICT_FP_EXTEND` cases): the routine is called on the node's own
    /// chain, and the node's chain result is the call's. The conversions
    /// take the narrowest routine the integer type fits, as the pin's loop
    /// over integer types does. `None`: no routine.
    fn convert_strict_node_to_libcall(
        &mut self,
        node: SDValue,
        op: ISD,
    ) -> Option<()> {
        use llrm_sdag::libcalls::{self, Libcall};
        let chain = self.dag.operand(node, 0);
        let source = self.dag.operand(node, 1);
        let (source_vt, ret) = (self.dag.value_type(source), self.dag.value_type(node));
        let (EVT::Simple(from), EVT::Simple(to)) = (source_vt, ret) else { return None };
        let ints = [MVT::I8, MVT::I16, MVT::I32, MVT::I64, MVT::I128];
        // The narrowest integer type of a routine that holds `bits`.
        let routine = |bits: u32, call: &dyn Fn(MVT) -> Libcall| {
            ints.iter().copied().find_map(|int| {
                (EVT::Simple(int).size_in_bits() >= bits).then(|| libcalls::name(call(int)).map(|name| (int, name)))?
            })
        };
        let (value, out_chain) = match op {
            ISD::StrictFAdd | ISD::StrictFSub | ISD::StrictFMul | ISD::StrictFDiv | ISD::StrictFRint => {
                let name = self.tli.libcall_name(op.non_strict()?, ret)?;
                let args: Vec<SDValue> =
                    (1..self.dag.node(node).ops.len()).map(|at| self.dag.operand(node, at)).collect();
                self.lib_call_chained(name, &args, ret, false, chain)?
            }
            ISD::StrictFpExtend => {
                let name = libcalls::name(Libcall::FpExt(from, to))?;
                self.lib_call_chained(name, &[source], ret, false, chain)?
            }
            ISD::StrictFpRound => {
                // A rounding known not to change the value has no routine.
                if self.dag.constant(self.dag.operand(node, 2)) != Some(0) {
                    return None;
                }
                let name = libcalls::name(Libcall::FpRound(from, to))?;
                self.lib_call_chained(name, &[source], ret, false, chain)?
            }
            ISD::StrictFpToSInt | ISD::StrictFpToUInt => {
                let signed = op == ISD::StrictFpToSInt;
                let (int, name) = routine(ret.size_in_bits(), &|int| {
                    if signed { Libcall::FpToSInt(from, int) } else { Libcall::FpToUInt(from, int) }
                })?;
                let (value, out) = self.lib_call_chained(name, &[source], EVT::Simple(int), signed, chain)?;
                let value =
                    if EVT::Simple(int) == ret { value } else { self.dag.get_node(ISD::Truncate, ret, &[value]) };
                (value, out)
            }
            _ => {
                let signed = op == ISD::StrictSIntToFp;
                let (int, name) = routine(source_vt.size_in_bits(), &|int| {
                    if signed { Libcall::SIntToFp(int, to) } else { Libcall::UIntToFp(int, to) }
                })?;
                let wide = EVT::Simple(int);
                let source = if wide == source_vt {
                    source
                } else {
                    self.dag.get_node(if signed { ISD::SignExtend } else { ISD::ZeroExtend }, wide, &[source])
                };
                self.lib_call_chained(name, &[source], ret, signed, chain)?
            }
        };
        self.replace_node(SDValue { node: node.node, res: 0 }, value);
        self.replace_node(SDValue { node: node.node, res: 1 }, out_chain);
        Some(())
    }

    /// `ExpandNode` for `BR_JT`: load the entry at `table + index * size` and
    /// branch to it.
    fn expand_br_jt(
        &mut self,
        node: SDValue,
    ) -> SDValue {
        let (chain, table, index) = (self.dag.operand(node, 0), self.dag.operand(node, 1), self.dag.operand(node, 2));
        let pointer = self.dag.config().pointer;
        // A 64-bit table is position independent: 32-bit offsets from the
        // table (`EK_LabelDifference32`), a pointer's worth of entry otherwise.
        let relative = self.dag.relative_jump_tables();
        let entry = if relative { 4 } else { pointer.size_in_bits() / 8 };
        let index_vt = self.dag.value_type(index);
        let scale = self.dag.get_constant(u128::from(entry.trailing_zeros()), EVT::I8);
        let index = self.dag.get_node(ISD::Shl, index_vt, &[index, scale]);
        let address = self.dag.get_node(ISD::Add, pointer, &[table, index]);
        let info = MemInfo {
            mem_vt: pointer,
            align: entry,
            volatile: false,
            base: MemBase::JumpTable,
            ext: None,
            space: 0,
            ordering: None,
        };
        if relative {
            let info = MemInfo { mem_vt: EVT::I32, ..info };
            let offset = self.dag.get_ext_load(super::actions::LoadExt::SExtLoad, pointer, chain, address, info);
            // `getPICJumpTableRelocBase`: the table itself at 64 bits.
            let target = self.dag.get_node(ISD::Add, pointer, &[offset, table]);
            return self.dag.get_node(ISD::BrInd, EVT::OTHER, &[SDValue { node: offset.node, res: 1 }, target]);
        }
        let target = self.dag.get_load(pointer, chain, address, info);
        self.dag.get_node(ISD::BrInd, EVT::OTHER, &[SDValue { node: target.node, res: 1 }, target])
    }

    /// `VectorLegalizer::ExpandVSELECT`: the mask picks bits with `and`, `or`
    /// and `not`, where the target's vector booleans are all ones or zeros.
    fn expand_vselect(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let (mask, then, other) = (self.dag.operand(node, 0), self.dag.operand(node, 1), self.dag.operand(node, 2));
        let mask_vt = self.dag.value_type(mask);
        let then_vt = self.dag.value_type(then);
        let tli = self.tli;
        let expands = |op: ISD| {
            matches!(
                mask_vt,
                EVT::Simple(mvt) if tli.operation_action(op, EVT::Simple(mvt)) == Action::Expand
            )
        };
        if expands(ISD::And) || expands(ISD::Xor) || expands(ISD::Or) {
            return None;
        }
        // `and`, `or`, `xor` are not safe where booleans are 0 or 1 and the
        // arms are not booleans: the mask needs to be all ones.
        match self.dag.config().boolean_contents_of(then_vt) {
            super::dag::BooleanContents::ZeroOrNegativeOne => {}
            super::dag::BooleanContents::ZeroOrOne if then_vt.element() == EVT::I1 => {}
            _ => return None,
        }
        // The mask and the arms differ in size: the pin unrolls.
        if mask_vt.size_in_bits() != then_vt.size_in_bits() {
            return None;
        }
        let as_mask = |this: &mut Self, value: SDValue| {
            if this.dag.value_type(value) == mask_vt {
                value
            } else {
                this.dag.get_node(ISD::BitCast, mask_vt, &[value])
            }
        };
        let (then, other) = (as_mask(self, then), as_mask(self, other));
        let not_mask = self.dag.get_not(mask, mask_vt);
        let taken = self.dag.get_node(ISD::And, mask_vt, &[then, mask]);
        let kept = self.dag.get_node(ISD::And, mask_vt, &[other, not_mask]);
        let joined = self.dag.get_node(ISD::Or, mask_vt, &[taken, kept]);
        let result_vt = self.dag.value_type(node);
        Some(if result_vt == mask_vt { joined } else { self.dag.get_node(ISD::BitCast, result_vt, &[joined]) })
    }

    /// `VectorLegalizer::ExpandSELECT`: a `select` of vectors on a scalar
    /// condition is the arms masked by the broadcast condition, `and`, `and`
    /// of the complement and `or`.
    fn expand_vector_select(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let (cond, then, other) = (self.dag.operand(node, 0), self.dag.operand(node, 1), self.dag.operand(node, 2));
        let vt = self.dag.value_type(node);
        if self.dag.value_type(cond).is_vector() || !vt.is_vector() {
            return None;
        }
        let tli = self.tli;
        let expands = |op: ISD| tli.operation_action(op, vt) == Action::Expand;
        if expands(ISD::And) || expands(ISD::Xor) || expands(ISD::Or) || expands(ISD::BuildVector) {
            return None;
        }
        let mask_vt = vt.change_vector_element_type_to_integer();
        // The pin legalizes types again after this; here the lane is made in
        // its legal type at once, and the build truncates it.
        let mut bit_vt = mask_vt.element();
        if let (TypeAction::PromoteInteger, legal) = tli.types.type_conversion(bit_vt) {
            bit_vt = legal;
        }
        let ones = self.dag.get_all_ones_constant(bit_vt);
        let zero = self.dag.get_constant(0, bit_vt);
        let lane = self.dag.get_select(bit_vt, cond, ones, zero);
        let mask = self.dag.get_splat_build_vector(mask_vt, lane);
        let as_mask = |this: &mut Self, value: SDValue| {
            if this.dag.value_type(value) == mask_vt {
                value
            } else {
                this.dag.get_node(ISD::BitCast, mask_vt, &[value])
            }
        };
        let (then, other) = (as_mask(self, then), as_mask(self, other));
        let not_mask = self.dag.get_not(mask, mask_vt);
        let taken = self.dag.get_node(ISD::And, mask_vt, &[then, mask]);
        let kept = self.dag.get_node(ISD::And, mask_vt, &[other, not_mask]);
        let joined = self.dag.get_node(ISD::Or, mask_vt, &[taken, kept]);
        Some(if vt == mask_vt { joined } else { self.dag.get_node(ISD::BitCast, vt, &[joined]) })
    }

    /// `getLogicalNOT`: `xor v, 1` (`-1` where booleans are all ones).
    fn get_logical_not(
        &mut self,
        value: SDValue,
    ) -> SDValue {
        let vt = self.dag.value_type(value);
        match self.dag.config().boolean_contents_of(vt) {
            super::dag::BooleanContents::ZeroOrNegativeOne => self.dag.get_not(value, vt),
            _ => {
                let one = self.dag.get_constant(1, vt);
                self.dag.get_node(ISD::Xor, vt, &[value, one])
            }
        }
    }

    /// `ExpandNode` of `SELECT_CC`: with a legal code, `SETCC` and `SELECT`;
    /// else the inverted code with the values swapped, or that with the
    /// operands swapped too. Past those the pin legalizes the code in place
    /// (`LegalizeSetCCCondCode`); here the `SETCC` legalizes its own, which
    /// gives the same compares.
    fn expand_select_cc(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let NodeData::CondCode(cc) = self.dag.node(self.dag.operand(node, 4)).data else { return None };
        let [lhs, rhs, yes, no] = [0, 1, 2, 3].map(|at| self.dag.operand(node, at));
        let (vt, flags) = (self.dag.value_type(node), self.dag.node(node).flags);
        let compared = self.dag.value_type(lhs);
        let EVT::Simple(op_vt) = compared else { return None };
        let tli = self.tli;
        let legal = |cc: CondCode| matches!(
            tli.cond_code_action(cc, op_vt),
            Action::Legal | Action::Custom
        );
        let select_cc = |this: &mut Self, l: SDValue, r: SDValue, y: SDValue, n: SDValue, code: CondCode| {
            let code = this.dag.get_cond_code(code);
            this.dag.get_node_flags(ISD::SelectCC, vt, &[l, r, y, n, code], flags)
        };
        let inverse = if compared.is_floating_point() { cc.inverse_float() } else { cc.inverse_integer() };
        if !legal(cc) && legal(inverse) {
            return Some(select_cc(self, lhs, rhs, no, yes, inverse));
        }
        if !legal(cc) && legal(inverse.swapped_operands()) {
            return Some(select_cc(self, rhs, lhs, no, yes, inverse.swapped_operands()));
        }
        let code = self.dag.get_cond_code(cc);
        let condition =
            self.dag.get_node_flags(ISD::SetCC, self.tli.types.set_cc_result_type(compared), &[lhs, rhs, code], flags);
        Some(self.dag.get_node_flags(ISD::Select, vt, &[condition, yes, no], flags))
    }

    /// `TargetLowering::LegalizeSetCCCondCode` of a `SETCC` whose code the
    /// target expands: the operands swapped, the condition inverted (and
    /// the result negated), or two compares joined by `and` or `or`. The `i1`
    /// case is not translated. A constrained compare (`STRICT_FSETCC(S)`)
    /// keeps its chain: every compare it becomes hangs on the node's input
    /// chain, and the results are the value and the chain (the
    /// `TokenFactor` of the compares' out chains where there are two).
    fn expand_setcc_code(
        &mut self,
        node: SDValue,
    ) -> Option<Vec<SDValue>> {
        let opcode = self.dag.opcode(node);
        let strict = opcode != ISD::SetCC;
        let at = usize::from(strict);
        let NodeData::CondCode(cc) = self.dag.node(self.dag.operand(node, at + 2)).data else { return None };
        let (lhs, rhs, vt) = (self.dag.operand(node, at), self.dag.operand(node, at + 1), self.dag.value_type(node));
        let chain = strict.then(|| self.dag.operand(node, 0));
        let flags = self.dag.node(node).flags;
        let EVT::Simple(op_vt) = self.dag.value_type(lhs) else { return None };
        let tli = self.tli;
        // A code the target lowers by hand (`oeq` and `une` where it reads the
        // status word) is not one a constrained compare can use: the
        // target's lowering of that code is the plain compare's (DEVIATE
        // CFP2), and taking it here would swap an `oeq` for itself without end.
        let legal_or_custom = |cc: CondCode| match tli.cond_code_action(cc, op_vt) {
            Action::Legal => true,
            Action::Custom => !strict,
            _ => false,
        };
        let legal = |cc: CondCode| tli.cond_code_action(cc, op_vt) == Action::Legal;
        let float = self.dag.value_type(lhs).is_floating_point();
        // One compare of the node's kind: the value, and for a constrained
        // one the out chain.
        let compare = |this: &mut Self, l: SDValue, r: SDValue, code: CondCode| -> (SDValue, Option<SDValue>) {
            match chain {
                None => (this.dag.get_setcc(vt, l, r, code), None),
                Some(chain) => {
                    let cc = this.dag.get_cond_code(code);
                    let made = this.dag.intern(opcode, &[vt, EVT::OTHER], &[chain, l, r, cc], flags, NodeData::None);
                    (SDValue { node: made.node, res: 0 }, Some(SDValue { node: made.node, res: 1 }))
                }
            }
        };
        let results = |value: SDValue, out: Option<SDValue>| Some(std::iter::once(value).chain(out).collect());
        // Swapping the operands.
        let swapped = cc.swapped_operands();
        if legal_or_custom(swapped) {
            let (value, out) = compare(self, rhs, lhs, swapped);
            return results(value, out);
        }
        // Inverting the condition, then swapping on top of it.
        let mut inverse = if float { cc.inverse_float() } else { cc.inverse_integer() };
        let mut swap = false;
        if !legal_or_custom(inverse) {
            inverse = inverse.swapped_operands();
            swap = true;
        }
        if legal_or_custom(inverse) {
            let (l, r) = if swap { (rhs, lhs) } else { (lhs, rhs) };
            let (value, out) = compare(self, l, r, inverse);
            let negated = self.get_logical_not(value);
            return results(negated, out);
        }
        if !float {
            // An integer code with no swap or inverse the target takes: x86's
            // `oeq`/`une` are the only ones here.
            return None;
        }
        let unordered = cc as u8 & 0x8 != 0;
        let generic = |cc: CondCode| {
            (
                CondCode::ALL_CODES[((cc as u8 & 0x7) | 0x10) as usize],
                if unordered { CondCode::SetUo } else { CondCode::SetO },
                if unordered { ISD::Or } else { ISD::And },
                false,
            )
        };
        let (cc1, cc2, join, invert) = match cc {
            CondCode::SetUo if legal(CondCode::SetUNe) => (CondCode::SetUNe, CondCode::SetUNe, ISD::Or, false),
            CondCode::SetUo => (CondCode::SetOEq, CondCode::SetOEq, ISD::And, true),
            CondCode::SetO => (CondCode::SetOEq, CondCode::SetOEq, ISD::And, false),
            CondCode::SetONe | CondCode::SetUEq
                if !legal(if unordered { CondCode::SetUo } else { CondCode::SetO })
                    && (legal(CondCode::SetOGt) || legal(CondCode::SetOLt)) =>
            {
                (CondCode::SetOGt, CondCode::SetOLt, ISD::Or, unordered)
            }
            _ => generic(cc),
        };
        let ((first, first_out), (second, second_out)) = if cc != CondCode::SetO && cc != CondCode::SetUo {
            (compare(self, lhs, rhs, cc1), compare(self, lhs, rhs, cc2))
        } else {
            (compare(self, lhs, lhs, cc1), compare(self, rhs, rhs, cc2))
        };
        let joined = self.dag.get_node(join, vt, &[first, second]);
        let value = if invert { self.get_logical_not(joined) } else { joined };
        let out = first_out.zip(second_out).map(|(a, b)| self.dag.get_token_factor(&[a, b]));
        results(value, out)
    }

    /// `ExpandBitCast` of a float to or from an integer of its size, with no
    /// register move between the classes: `EmitStackConvert`, a store to a
    /// stack slot of the source type and a load as the destination type.
    fn expand_bitcast(
        &mut self,
        node: SDValue,
    ) -> SDValue {
        let src = self.dag.operand(node, 0);
        let (from, to) = (self.dag.value_type(src), self.dag.value_type(node));
        let size = from.size_in_bits().div_ceil(8);
        let cell = self.dag.create_stack_temporary(size, 4);
        let pointer = self.dag.config().pointer;
        let slot = self.dag.get_frame_index(pointer, cell);
        let info = MemInfo {
            mem_vt: from,
            align: 4,
            volatile: false,
            base: MemBase::Stack(cell),
            ext: None,
            space: 0,
            ordering: None,
        };
        let entry = self.dag.entry_node();
        let store = self.dag.get_store(entry, src, slot, info);
        self.dag.get_load(to, store, slot, MemInfo { mem_vt: to, ..info })
    }

    /// `TargetLowering::expandIntMINMAX`: a select on a compare, reusing a
    /// `getSignAsIntValue`: the sign bit of float `value` as part of an
    /// integer. An integer of the float's width, where the target has one;
    /// else the float is stored to a stack slot and the byte with the sign bit
    /// loaded.
    /// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/LegalizeDAG.cpp#L1640>
    fn sign_as_int(
        &mut self,
        value: SDValue,
    ) -> FloatSignAsInt {
        let float_vt = self.dag.value_type(value);
        let bits = float_vt.size_in_bits();
        let int_vt = EVT::integer(bits);
        if self.tli.types.is_type_legal(int_vt) {
            return FloatSignAsInt {
                float_vt,
                int_value: self.dag.get_node(ISD::BitCast, int_vt, &[value]),
                sign_mask: 1u128 << (bits - 1),
                sign_bit: bits - 1,
                spill: None,
            };
        }
        // The register type of `i8`.
        let load_ty = match self.tli.types.type_conversion(EVT::I8) {
            (llrm_sdag::lowering::TypeAction::Legal, _) => EVT::I8,
            (_, wider) => wider,
        };
        // DEVIATE FNEG-ALIGN (owner arm64-phi, review 2026-11-20): the slot is
        // aligned to the float's size up to 16, where the pin asks the
        // data layout for both types' preferred alignment.
        let align = (bits / 8).next_power_of_two().clamp(4, 16);
        let cell = self.dag.create_stack_temporary(bits.div_ceil(8), align);
        let pointer = self.dag.config().pointer;
        let float_ptr = self.dag.get_frame_index(pointer, cell);
        let float_info = MemInfo {
            mem_vt: float_vt,
            align,
            volatile: false,
            base: MemBase::Stack(cell),
            ext: None,
            space: 0,
            ordering: None,
        };
        let entry = self.dag.entry_node();
        let chain = self.dag.get_store(entry, value, float_ptr, float_info);
        let (int_ptr, int_align) = if self.dag.config().big_endian {
            (float_ptr, align)
        } else {
            // The byte that holds the sign bit is the last.
            let at = self.dag.get_constant(u128::from(bits / 8 - 1), pointer);
            (self.dag.get_mem_base_plus_offset(float_ptr, at, SDNodeFlags::default()), 1)
        };
        let int_info = MemInfo { mem_vt: EVT::I8, align: int_align, ..float_info };
        let int_value = self.dag.get_ext_load(super::actions::LoadExt::ExtLoad, load_ty, chain, int_ptr, int_info);
        FloatSignAsInt {
            float_vt,
            int_value,
            sign_mask: 1 << 7,
            sign_bit: 7,
            spill: Some(SignSpill { chain, float_ptr, float_info, int_ptr, int_info }),
        }
    }

    /// `modifySignAsInt`: the float whose sign part is `new_int`.
    /// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/LegalizeDAG.cpp#L1692>
    fn modify_sign_as_int(
        &mut self,
        state: &FloatSignAsInt,
        new_int: SDValue,
    ) -> SDValue {
        let Some(spill) = &state.spill else { return self.dag.get_node(ISD::BitCast, state.float_vt, &[new_int]) };
        let chain = self.dag.get_store(spill.chain, new_int, spill.int_ptr, spill.int_info);
        self.dag.get_load(state.float_vt, chain, spill.float_ptr, spill.float_info)
    }

    /// `ExpandFNEG`: the sign bit flipped.
    fn expand_fneg(
        &mut self,
        node: SDValue,
    ) -> SDValue {
        let state = self.sign_as_int(self.dag.operand(node, 0));
        let int_vt = self.dag.value_type(state.int_value);
        let mask = self.dag.get_constant(state.sign_mask, int_vt);
        let flipped = self.dag.get_node(ISD::Xor, int_vt, &[state.int_value, mask]);
        self.modify_sign_as_int(&state, flipped)
    }

    /// `ExpandFABS`: `FCOPYSIGN(x, 0.0)` where that is legal, else the sign bit
    /// cleared.
    fn expand_fabs(
        &mut self,
        node: SDValue,
    ) -> SDValue {
        let value = self.dag.operand(node, 0);
        let float_vt = self.dag.value_type(value);
        if self.tli.is_operation_legal_or_custom(ISD::FCopySign, float_vt) {
            let zero = self.dag.get_constant_fp(0, float_vt);
            return self.dag.get_node(ISD::FCopySign, float_vt, &[value, zero]);
        }
        let state = self.sign_as_int(value);
        let int_vt = self.dag.value_type(state.int_value);
        let keep = self.dag.get_constant(!state.sign_mask & mask_of(int_vt), int_vt);
        let cleared = self.dag.get_node(ISD::And, int_vt, &[state.int_value, keep]);
        self.modify_sign_as_int(&state, cleared)
    }

    /// `ExpandFCOPYSIGN`: the magnitude's bits with the sign operand's sign bit
    /// moved into place.
    fn expand_fcopysign(
        &mut self,
        node: SDValue,
    ) -> SDValue {
        let (magnitude, sign) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
        let sign_state = self.sign_as_int(sign);
        let int_vt = self.dag.value_type(sign_state.int_value);
        let mask = self.dag.get_constant(sign_state.sign_mask, int_vt);
        let mut sign_bit = self.dag.get_node(ISD::And, int_vt, &[sign_state.int_value, mask]);
        let float_vt = self.dag.value_type(magnitude);
        if self.tli.is_operation_legal_or_custom(ISD::FAbs, float_vt)
            && self.tli.is_operation_legal_or_custom(ISD::FNeg, float_vt)
        {
            let abs = self.dag.get_node(ISD::FAbs, float_vt, &[magnitude]);
            let neg = self.dag.get_node(ISD::FNeg, float_vt, &[abs]);
            let zero = self.dag.get_constant(0, int_vt);
            let bool_vt = self.tli.types.set_cc_result_type(int_vt);
            let test = self.dag.get_setcc(bool_vt, sign_bit, zero, CondCode::SetNe);
            return self.dag.get_select(float_vt, test, neg, abs);
        }
        let magnitude_state = self.sign_as_int(magnitude);
        let mag_vt = self.dag.value_type(magnitude_state.int_value);
        let keep = self.dag.get_constant(!magnitude_state.sign_mask & mask_of(mag_vt), mag_vt);
        let cleared = self.dag.get_node(ISD::And, mag_vt, &[magnitude_state.int_value, keep]);
        // The sign bit at the place of the magnitude's.
        let by = i64::from(sign_state.sign_bit) - i64::from(magnitude_state.sign_bit);
        let mut shift_vt = int_vt;
        if int_vt.size_in_bits() < mag_vt.size_in_bits() {
            sign_bit = self.dag.get_node(ISD::ZeroExtend, mag_vt, &[sign_bit]);
            shift_vt = mag_vt;
        }
        if by != 0 {
            let amount = self.dag.get_constant(by.unsigned_abs() as u128, shift_vt);
            let op = if by > 0 { ISD::Srl } else { ISD::Shl };
            sign_bit = self.dag.get_node(op, shift_vt, &[sign_bit, amount]);
        }
        if self.dag.value_type(sign_bit).size_in_bits() > mag_vt.size_in_bits() {
            sign_bit = self.dag.get_node(ISD::Truncate, mag_vt, &[sign_bit]);
        }
        let copied = self.dag.get_node_flags(ISD::Or, mag_vt, &[cleared, sign_bit], SDNodeFlags::DISJOINT);
        self.modify_sign_as_int(&magnitude_state, copied)
    }

    /// compare of the same operands when the DAG has one. (This target has no
    /// `USUBSAT`, so the `usubsat` forms are not taken.)
    fn expand_min_max(
        &mut self,
        node: SDValue,
    ) -> SDValue {
        let op = self.dag.opcode(node);
        let (x, y) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
        let vt = self.dag.value_type(node);
        let alternative = match op {
            ISD::SMax => ISD::UMax,
            ISD::SMin => ISD::UMin,
            ISD::UMax => ISD::SMax,
            _ => ISD::SMin,
        };
        let sign_clear = |dag: &SelectionDAG, v: SDValue| {
            super::known_bits::known_bits(dag, v).zero >> (vt.size_in_bits() - 1) & 1 == 1
        };
        // The sign bit is a scalar's top bit: a vector's is a lane's.
        if !vt.is_vector()
            && self.tli.is_operation_legal(alternative, vt)
            && sign_clear(self.dag, x)
            && sign_clear(self.dag, y)
        {
            return self.dag.get_node(alternative, vt, &[x, y]);
        }
        let bool_vt = self.tli.types.set_cc_result_type(vt);
        let (preferred, other, preferred_swapped, other_swapped) = match op {
            ISD::SMax => (CondCode::SetGt, CondCode::SetGe, CondCode::SetLt, CondCode::SetLe),
            ISD::SMin => (CondCode::SetLt, CondCode::SetLe, CondCode::SetGt, CondCode::SetGe),
            ISD::UMax => (CondCode::SetUGt, CondCode::SetUGe, CondCode::SetULt, CondCode::SetULe),
            _ => (CondCode::SetULt, CondCode::SetULe, CondCode::SetUGt, CondCode::SetUGe),
        };
        for cc in [preferred, other] {
            if self.dag.does_setcc_exist(bool_vt, x, y, cc) {
                let test = self.dag.get_setcc(bool_vt, x, y, cc);
                return self.dag.get_select(vt, test, x, y);
            }
        }
        for cc in [preferred_swapped, other_swapped] {
            if self.dag.does_setcc_exist(bool_vt, x, y, cc) {
                let test = self.dag.get_setcc(bool_vt, x, y, cc);
                return self.dag.get_select(vt, test, y, x);
            }
        }
        let test = self.dag.get_setcc(bool_vt, x, y, preferred);
        self.dag.get_select(vt, test, x, y)
    }

    /// `ExpandNode` of `UINT_TO_FP`: `TargetLowering::expandUINT_TO_FP`'s
    /// non-negative case, then `ExpandLegalINT_TO_FP`'s unsigned `i32`/`i64`
    /// to `f32` and `i64` to `f64`, the algorithm of compiler-rt's
    /// `__floatundisf`. A value with its top bit set is halved with the lost
    /// bit folded into bit 0 (so the one rounding is right), converted
    /// signed and doubled; any other is converted signed as it is. Both
    /// forms are in the DAG and the select picks.
    ///
    /// DEVIATE UITOFP-F64 (exit: the vector DAG nodes land, then x86 takes
    /// `LowerUINT_TO_FP_i64`): the pin expands `i64` to `f64` through
    /// `expandUINT_TO_FP`'s bit-cast algorithm here and x86 through its SSE2
    /// vector sequence first; neither is reachable without vectors, and the
    /// compiler-rt form of `ExpandLegalINT_TO_FP` is gcc's.
    ///
    /// `TargetLowering::expandUINT_TO_FP`:
    /// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp#L10142>
    fn expand_uint_to_fp(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let (src, dst) = (self.dag.operand(node, 0), self.dag.value_type(node));
        let src_vt = self.dag.value_type(src);
        let EVT::Simple(src_mvt) = src_vt else { return None };
        if !matches!(
            self.tli.operation_action(ISD::SIntToFp, src_vt),
            Action::Legal | Action::Custom
        ) {
            return None;
        }
        if self.dag.node(node).flags.0 & SDNodeFlags::NON_NEG.0 != 0 {
            return Some(self.dag.get_node(ISD::SIntToFp, dst, &[src]));
        }
        let single = matches!(src_mvt, MVT::I32 | MVT::I64) && dst == EVT::Simple(MVT::F32);
        if !single && !(src_mvt == MVT::I64 && dst == EVT::Simple(MVT::F64)) {
            return None;
        }
        let bool_vt = self.tli.types.set_cc_result_type(src_vt);
        let zero = self.dag.get_constant(0, src_vt);
        let sign_bit_test = self.dag.get_setcc(bool_vt, src, zero, CondCode::SetLt);
        let one_bit = self.dag.get_constant(1, EVT::I8);
        let shifted = self.dag.get_node(ISD::Srl, src_vt, &[src, one_bit]);
        let one = self.dag.get_constant(1, src_vt);
        let low = self.dag.get_node(ISD::And, src_vt, &[src, one]);
        let halved = self.dag.get_node(ISD::Or, src_vt, &[low, shifted]);
        let sign_cvt = self.dag.get_node(ISD::SIntToFp, dst, &[halved]);
        let slow = self.dag.get_node(ISD::FAdd, dst, &[sign_cvt, sign_cvt]);
        let fast = self.dag.get_node(ISD::SIntToFp, dst, &[src]);
        Some(self.dag.get_select(dst, sign_bit_test, slow, fast))
    }

    /// `ExpandLegalINT_TO_FP` of `STRICT_UINT_TO_FP`
    /// (`TargetLowering::expandUINT_TO_FP` refuses a constrained node, so
    /// the compiler-rt form is the one): unsigned `i32`/`i64` to `f32` and
    /// `i64` to `f64`. The input is halved with the lost bit folded into
    /// bit 0 where its top bit is set, converted by one `STRICT_SINT_TO_FP`
    /// (a spurious exception must not be raised twice) and doubled by a
    /// `STRICT_FADD` that never raises one. `None`: no signed conversion, a
    /// type outside the three, or no strict `fadd`.
    fn expand_strict_uint_to_fp(
        &mut self,
        node: SDValue,
    ) -> Option<Vec<SDValue>> {
        let (chain, src) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
        let (src_vt, dst) = (self.dag.value_type(src), self.dag.value_type(node));
        let EVT::Simple(src_mvt) = src_vt else { return None };
        let single = matches!(src_mvt, MVT::I32 | MVT::I64) && dst == EVT::Simple(MVT::F32);
        if !single && !(src_mvt == MVT::I64 && dst == EVT::Simple(MVT::F64)) {
            return None;
        }
        if !self.tli.is_operation_legal_or_custom(ISD::StrictSIntToFp, src_vt)
            || !self.tli.is_operation_legal_or_custom(ISD::StrictFAdd, dst)
        {
            return None;
        }
        let bool_vt = self.tli.types.set_cc_result_type(src_vt);
        let zero = self.dag.get_constant(0, src_vt);
        let sign_bit_test = self.dag.get_setcc(bool_vt, src, zero, CondCode::SetLt);
        let one_bit = self.dag.get_constant(1, EVT::I8);
        let shifted = self.dag.get_node(ISD::Srl, src_vt, &[src, one_bit]);
        let one = self.dag.get_constant(1, src_vt);
        let low = self.dag.get_node(ISD::And, src_vt, &[src, one]);
        let halved = self.dag.get_node(ISD::Or, src_vt, &[low, shifted]);
        let in_cvt = self.dag.get_select(src_vt, sign_bit_test, halved, src);
        let fast = self.dag.get_node_multi(ISD::StrictSIntToFp, &[dst, EVT::OTHER], &[chain, in_cvt]);
        let (value, after) = (SDValue { node: fast.node, res: 0 }, SDValue { node: fast.node, res: 1 });
        let slow = self.dag.get_node_multi(ISD::StrictFAdd, &[dst, EVT::OTHER], &[after, value, value]);
        let result = self.dag.get_select(dst, sign_bit_test, SDValue { node: slow.node, res: 0 }, value);
        Some(vec![result, SDValue { node: slow.node, res: 1 }])
    }

    /// `TargetLowering::expandFP_TO_UINT` of `STRICT_FP_TO_UINT`: the value
    /// less 2^(n-1) where it reaches it, converted as signed on the chain,
    /// with that bit set again:
    /// `Sel = Src < 2^(n-1); r = fp_to_sint(Src - (Sel ? 0 : 2^(n-1))) ^ (Sel ?
    /// 0 : 2^(n-1))`. The compare is signaling and the subtract and
    /// conversion follow it on the node's chain. `None` where the target
    /// has no strict `fsub` or signed conversion for the types.
    fn expand_strict_fp_to_uint(
        &mut self,
        node: SDValue,
    ) -> Option<Vec<SDValue>> {
        let (chain, src) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
        let (src_vt, dst) = (self.dag.value_type(src), self.dag.value_type(node));
        let EVT::Simple(float) = src_vt else { return None };
        let bits = dst.size_in_bits();
        // 2^(bits-1) in the float's own format.
        let power = u128::from(bits - 1);
        let pattern = match float {
            MVT::F32 if power <= 127 => (127 + power) << 23,
            MVT::F64 if power <= 1023 => (1023 + power) << 52,
            MVT::F80 => ((16383 + power) << 64) | (1 << 63),
            _ => return None,
        };
        let ready = |legalizer: &Self, op: ISD, vt: EVT| legalizer.tli.is_operation_legal_or_custom(op, vt);
        if !ready(self, ISD::StrictFSub, src_vt) || !ready(self, ISD::StrictFpToSInt, dst) {
            return None;
        }
        let limit = self.dag.get_constant_fp(pattern, src_vt);
        let bool_vt = self.tli.types.set_cc_result_type(src_vt);
        let cc = self.dag.get_cond_code(CondCode::SetLt);
        let below = self.dag.get_node_multi(ISD::StrictFSetCCS, &[bool_vt, EVT::OTHER], &[chain, src, limit, cc]);
        let (below, chain) = (SDValue { node: below.node, res: 0 }, SDValue { node: below.node, res: 1 });
        let zero = self.dag.get_constant_fp(0, src_vt);
        let offset = self.dag.get_select(src_vt, below, zero, limit);
        let int_zero = self.dag.get_constant(0, dst);
        let sign = self.dag.get_constant(1u128 << (bits - 1), dst);
        let int_offset = self.dag.get_select(dst, below, int_zero, sign);
        let moved = self.dag.get_node_multi(ISD::StrictFSub, &[src_vt, EVT::OTHER], &[chain, src, offset]);
        let signed = self
            .dag
            .get_node_multi(
                ISD::StrictFpToSInt,
                &[dst, EVT::OTHER],
                &[SDValue { node: moved.node, res: 1 }, SDValue { node: moved.node, res: 0 }],
            );
        let result = self.dag.get_node(ISD::Xor, dst, &[SDValue { node: signed.node, res: 0 }, int_offset]);
        Some(vec![result, SDValue { node: signed.node, res: 1 }])
    }

    /// `ExpandVectorBuildThroughStack`: each defined lane stored to its place
    /// in a 16-byte stack slot, the slot loaded as the vector. The pin's
    /// `LowerBUILD_VECTOR` of an x86 splat is a `movd` and a `pshufd`; this is
    /// the target-independent fallback every lane shape takes.
    fn expand_build_vector_through_stack(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(node);
        let element = vt.element();
        let lane_bytes = element.size_in_bits() / 8;
        let size = vt.size_in_bits() / 8;
        if lane_bytes == 0 || self.dag.config().big_endian {
            return None;
        }
        let cell = self.dag.create_stack_temporary(size, 16);
        let pointer = self.dag.config().pointer;
        let slot = self.dag.get_frame_index(pointer, cell);
        let lane_info = MemInfo {
            mem_vt: element,
            align: lane_bytes.min(16),
            volatile: false,
            base: MemBase::Stack(cell),
            ext: None,
            space: 0,
            ordering: None,
        };
        let entry = self.dag.entry_node();
        let mut stores = Vec::new();
        for (at, lane) in self.dag.node(node).ops.clone().into_iter().enumerate() {
            if self.dag.is_undef(lane) {
                continue;
            }
            let value =
                if self.dag.value_type(lane) == element { lane } else { self.dag.get_sext_or_trunc(lane, element) };
            let to = self.dag.get_object_ptr_offset(slot, (at as u32 * lane_bytes) as i64);
            stores.push(self.dag.get_store(entry, value, to, lane_info));
        }
        let chain = if stores.is_empty() { entry } else { self.dag.get_token_factor(&stores) };
        let info = MemInfo { mem_vt: vt, align: 16, ..lane_info };
        Some(self.dag.get_load(vt, chain, slot, info))
    }

    /// `ExpandINSERT_VECTOR_ELT`: the vector is stored to a stack slot, the
    /// element over its lane, and the slot loaded back as the vector.
    fn expand_insert_vector_elt(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(node);
        let (put, slot, whole) = self.dag.insert_through_stack(node)?;
        let loaded = self.dag.get_load(whole.mem_vt, put, slot, whole);
        Some(if whole.mem_vt == vt { loaded } else { self.dag.get_node(ISD::Truncate, vt, &[loaded]) })
    }

    /// `TargetLowering::expandVecReduce`: the vector is spilled and its lanes
    /// are folded with the reduction's scalar operation, halving the lane
    /// count each step (lane `i` with lane `i + n / 2`), so a sum of four is
    /// `(l0 + l2) + (l1 + l3)` as the pin's shuffle sequence makes it. The pin
    /// moves the halves with shuffles (`ExpandReductions` then `pshufd`); a
    /// stack lane is a load each. Little-endian, a power-of-two lane count.
    fn expand_vec_reduce(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let base = self.dag.opcode(node).vec_reduce_base_opcode()?;
        let vector = self.dag.operand(node, 0);
        let vt = self.dag.value_type(vector);
        let element = vt.element();
        let lane_bytes = element.size_in_bits() / 8;
        let count = vt.lanes();
        if lane_bytes == 0 || !count.is_power_of_two() || self.dag.config().big_endian {
            return None;
        }
        let cell = self.dag.create_stack_temporary(vt.size_in_bits() / 8, 16);
        let pointer = self.dag.config().pointer;
        let slot = self.dag.get_frame_index(pointer, cell);
        let whole = MemInfo {
            mem_vt: vt,
            align: 16,
            volatile: false,
            base: MemBase::Stack(cell),
            ext: None,
            space: 0,
            ordering: None,
        };
        let entry = self.dag.entry_node();
        let spill = self.dag.get_store(entry, vector, slot, whole);
        let lane_info = MemInfo { mem_vt: element, align: lane_bytes.min(16), ..whole };
        let mut lanes: Vec<SDValue> = (0..count)
            .map(|at| {
                let from = self.dag.get_object_ptr_offset(slot, i64::from(at * lane_bytes));
                self.dag.get_load(element, spill, from, lane_info)
            })
            .collect();
        while lanes.len() > 1 {
            let half = lanes.len() / 2;
            lanes = (0..half).map(|at| self.dag.get_node(base, element, &[lanes[at], lanes[at + half]])).collect();
        }
        Some(lanes[0])
    }

    /// `LegalizeDAG::ExpandNode`, `VECTOR_SHUFFLE`: a `build_vector` of the
    /// lanes the mask picks, each an `extract_vector_elt` of the input it
    /// names; an undefined lane stays undefined.
    fn expand_vector_shuffle(
        &mut self,
        node: SDValue,
    ) -> SDValue {
        let vt = self.dag.value_type(node);
        let mut inputs = [self.dag.operand(node, 0), self.dag.operand(node, 1)];
        let (mut mask, mut shuffled, mut lane_vt) = (self.dag.shuffle_mask(node).to_vec(), vt, vt.element());
        // After type legalization a lane is read as the type its own becomes: a
        // wider one is truncated by the `build_vector`; a narrower one makes
        // the shuffle one of more, narrower lanes
        // (LegalizeDAG.cpp:3699-3731).
        if !self.tli.types.is_type_legal(lane_vt) {
            let new = self.tli.types.type_conversion(lane_vt).1;
            if new.size_in_bits() < lane_vt.size_in_bits()
                && let EVT::Simple(narrow) = new
            {
                let factor = (lane_vt.size_in_bits() / new.size_in_bits()) as i32;
                shuffled = EVT::vector(narrow, vt.size_in_bits() / new.size_in_bits());
                inputs = inputs.map(|input| self.dag.get_node(ISD::BitCast, shuffled, &[input]));
                mask = mask
                    .iter()
                    .flat_map(|&pick| (0..factor).map(move |at| if pick < 0 { pick } else { pick * factor + at }))
                    .collect();
            }
            lane_vt = new;
        }
        let lanes = shuffled.lanes() as i32;
        let ops: Vec<SDValue> = mask
            .iter()
            .map(|&pick| {
                if pick < 0 {
                    return self.dag.get_undef(lane_vt);
                }
                let at = self.dag.get_constant((pick % lanes) as u128, EVT::I64);
                self.dag.get_node(ISD::ExtractElement, lane_vt, &[inputs[(pick / lanes) as usize], at])
            })
            .collect();
        let built = self.dag.get_build_vector(shuffled, &ops);
        if shuffled == vt { built } else { self.dag.get_node(ISD::BitCast, vt, &[built]) }
    }

    /// `ExpandBUILD_VECTOR`, constants only: a vector whose lanes are all
    /// constants or undefined is loaded from the constant pool, its lanes laid
    /// out in memory order (an undefined lane is zero). Any other
    /// `BUILD_VECTOR` is left to the target
    /// (`ExpandVectorBuildThroughStack` is not translated).
    fn expand_build_vector(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(node);
        let bits = vt.size_in_bits();
        if !vt.is_vector() || bits > 128 {
            return None;
        }
        let lane_bits = vt.element().size_in_bits();
        let mask = u128::MAX >> (128 - lane_bits);
        let mut image = 0u128;
        for (at, lane) in self.dag.node(node).ops.clone().into_iter().enumerate() {
            if self.dag.is_undef(lane) {
                continue;
            }
            // A float lane is its bits; the operand may be wider than the
            // lane (an implicit truncation).
            let Some(value) = self.dag.constant(lane).or_else(|| self.dag.fp_constant(lane)) else {
                return self.expand_build_vector_through_stack(node);
            };
            image |= (value & mask) << (at as u32 * lane_bits);
        }
        let pointer = self.dag.config().pointer;
        let index = self.dag.get_constant_pool(pointer, image, vt, false);
        let NodeData::PoolIndex(entry, _) = self.dag.node(index).data else {
            unreachable!("a pool node has its entry")
        };
        let info = MemInfo {
            mem_vt: vt,
            align: bits / 8,
            volatile: false,
            base: MemBase::ConstantPool(entry),
            ext: None,
            space: 0,
            ordering: None,
        };
        let chain = self.dag.entry_node();
        let loaded = self.dag.get_load(vt, chain, index, info);
        // The pool is read-only memory: `isDereferenceableInvariantLoad`.
        self.dag.invariant_loads.insert(loaded.node);
        Some(loaded)
    }

    /// `SelectionDAG::UnrollVectorOp` for the lane-wise operations: each lane
    /// of the operands extracted, the scalar operation on each, a
    /// `BUILD_VECTOR` of the results. The pin legalizes types again afterwards;
    /// here a lane whose type is not legal is operated on in the wider one.
    fn unroll_vector_op(
        &mut self,
        node: SDValue,
    ) -> SDValue {
        let vt = self.dag.value_type(node);
        let (op, mut flags) = (self.dag.opcode(node), self.dag.node(node).flags);
        let operands = self.dag.node(node).ops.clone();
        let (element, mut lane_vt) = (vt.element(), vt.element());
        // `PromoteIntegerResult`: how each operand's upper bits must read,
        // `Some(true)` the sign, `Some(false)` zero.
        let extensions: Option<[Option<bool>; 2]> = match op {
            ISD::Add | ISD::Sub | ISD::Mul | ISD::And | ISD::Or | ISD::Xor => Some([None, None]),
            ISD::Shl => Some([None, Some(false)]),
            ISD::Srl | ISD::UDiv | ISD::URem => Some([Some(false), Some(false)]),
            ISD::Sra => Some([Some(true), Some(false)]),
            ISD::SDiv | ISD::SRem => Some([Some(true), Some(true)]),
            _ => None,
        };
        if extensions.is_some() && !self.tli.types.is_type_legal(element) {
            let new = self.tli.types.type_conversion(element).1;
            if new.size_in_bits() > element.size_in_bits() {
                // `nsw`, `nuw` and `exact` speak of the narrow type.
                (lane_vt, flags) = (new, Default::default());
            }
        }
        let lanes: Vec<SDValue> = (0..vt.lanes())
            .map(|lane| {
                let index = self.dag.get_constant(u128::from(lane), EVT::I64);
                let mut scalars: Vec<SDValue> = operands
                    .iter()
                    .map(|operand| self.dag.get_node(ISD::ExtractElement, lane_vt, &[*operand, index]))
                    .collect();
                if lane_vt != element {
                    for (scalar, sign) in scalars.iter_mut().zip(extensions.unwrap_or_default()) {
                        *scalar = match sign {
                            Some(true) => {
                                let ty = self.dag.get_value_type_node(element);
                                self.dag.get_node(ISD::SignExtendInReg, lane_vt, &[*scalar, ty])
                            }
                            Some(false) => {
                                let mask = self.dag.get_constant((1 << element.size_in_bits()) - 1, lane_vt);
                                self.dag.get_node(ISD::And, lane_vt, &[*scalar, mask])
                            }
                            None => *scalar,
                        };
                    }
                }
                self.dag.get_node_flags(op, lane_vt, &scalars, flags)
            })
            .collect();
        self.dag.get_build_vector(vt, &lanes)
    }

    /// `ExpandNode`, for the cases translated: the replacement for each result
    /// of `node`, or `None` if it has to become a library call.
    fn expand_node(
        &mut self,
        node: SDValue,
    ) -> Option<Vec<SDValue>> {
        let op = self.dag.opcode(node);
        let vt = self.dag.value_type(node);
        let ready = |legalizer: &Self, op: ISD| legalizer.tli.is_operation_legal_or_custom(op, vt);
        match op {
            // `VectorLegalizer::Expand`: a lane-wise operation the target has
            // not is done a lane at a time (`UnrollVectorOp`, whose scalar
            // shifts take the target's amount type when they are legalized).
            ISD::Add
            | ISD::Sub
            | ISD::Mul
            | ISD::And
            | ISD::Or
            | ISD::Xor
            | ISD::Shl
            | ISD::Srl
            | ISD::Sra
            | ISD::Rotl
            | ISD::Rotr
            // `ExpandREM` finds no vector divide to make a remainder of, so it
            // unrolls too.
            | ISD::SDiv
            | ISD::UDiv
            | ISD::SRem
            | ISD::URem
            // The counts, the byte swap, the bit reversal and the absolute
            // value of a vector are `VectorLegalizer::Expand`'s: the scalar
            // expansions here read the whole vector as one integer, so each
            // lane is done alone.
            | ISD::CtPop
            | ISD::CtLz
            | ISD::CtLzZeroPoison
            | ISD::CtTz
            | ISD::CtTzZeroPoison
            | ISD::BSwap
            | ISD::BitReverse
            | ISD::Abs
            | ISD::AbsMinPoison
                if vt.is_vector() =>
            {
                Some(vec![self.unroll_vector_op(node)])
            }
            ISD::VSelect => self.expand_vselect(node).map(|selected| vec![selected]),
            ISD::Select if vt.is_vector() => self.expand_vector_select(node).map(|selected| vec![selected]),
            ISD::BuildVector => self.expand_build_vector(node).map(|loaded| vec![loaded]),
            // `ExpandSCALAR_TO_VECTOR`: the scalar stored to lane 0 of a stack
            // slot, the slot loaded as the vector.
            ISD::ScalarToVector if vt.is_vector() => {
                let undef = self.dag.get_undef(vt.element());
                let mut lanes = vec![undef; vt.lanes() as usize];
                lanes[0] = self.dag.operand(node, 0);
                let build = self.dag.get_build_vector(vt, &lanes);
                self.expand_build_vector_through_stack(build).map(|loaded| vec![loaded])
            }
            ISD::VectorShuffle => Some(vec![self.expand_vector_shuffle(node)]),
            ISD::InsertVectorElt => self.expand_insert_vector_elt(node).map(|loaded| vec![loaded]),
            reduction if reduction.vec_reduce_base_opcode().is_some() => {
                self.expand_vec_reduce(node).map(|total| vec![total])
            }
            ISD::SignExtendInReg => {
                // An in-register sign extension of a boolean is a negation of
                // the masked bit; any other width is a shift pair.
                let NodeData::ValueType(inner) = self.dag.node(self.dag.operand(node, 1)).data else { return None };
                let x = self.dag.operand(node, 0);
                // `VTBits` and `ExtVTBits` are of a lane, for a vector.
                let lane = |vt: EVT| if vt.is_vector() { vt.element() } else { vt };
                let (bits, inner_bits) = (lane(vt).size_in_bits(), lane(inner).size_in_bits());
                if inner_bits == 1 {
                    let one = self.dag.get_constant(1, vt);
                    let bit = self.dag.get_node(ISD::And, vt, &[x, one]);
                    return Some(vec![self.dag.get_negative(bit, vt)]);
                }
                // A vector shifts by a vector of the amount.
                let amount_vt = if vt.is_vector() { vt } else { EVT::I8 };
                let by = self.dag.get_constant(u128::from(bits - inner_bits), amount_vt);
                let up = self.dag.get_node(ISD::Shl, vt, &[x, by]);
                Some(vec![self.dag.get_node(ISD::Sra, vt, &[up, by])])
            }
            ISD::AtomicLoadSub => {
                // `ExpandNode`: a subtract is an add of the negation (a
                // sign-extension of the operand from the memory
                // type is dropped first).
                let NodeData::Mem(info) = self.dag.node(node).data else { return None };
                let (chain, ptr, mut rhs) =
                    (self.dag.operand(node, 0), self.dag.operand(node, 1), self.dag.operand(node, 2));
                if self.dag.opcode(rhs) == ISD::SignExtendInReg
                    && matches!(
                        self.dag.node(self.dag.operand(rhs, 1)).data,
                        NodeData::ValueType(inner) if inner == info.mem_vt
                    )
                {
                    rhs = self.dag.operand(rhs, 0);
                }
                let zero = self.dag.get_constant(0, vt);
                let negated = self.dag.get_node(ISD::Sub, vt, &[zero, rhs]);
                let added = self.dag.get_atomic_rmw(ISD::AtomicLoadAdd, chain, ptr, negated, info);
                Some(vec![added, SDValue { node: added.node, res: 1 }])
            }
            ISD::AtomicCmpSwapWithSuccess => {
                // `ExpandNode`: the swap, and the success flag as the old value
                // equal to the expected one.
                let NodeData::Mem(info) = self.dag.node(node).data else { return None };
                let (chain, ptr) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
                let (expected, new) = (self.dag.operand(node, 2), self.dag.operand(node, 3));
                let swap = self.dag.get_atomic_cmp_swap(None, chain, ptr, expected, new, info);
                let flag_vt = self.dag.node(node).values[1];
                let success = self.dag.get_setcc(flag_vt, swap, expected, CondCode::SetEq);
                Some(vec![swap, success, SDValue { node: swap.node, res: 1 }])
            }
            ISD::UDiv | ISD::SDiv => {
                let divrem = if op == ISD::SDiv { ISD::SDivRem } else { ISD::UDivRem };
                if !ready(self, divrem) {
                    return None;
                }
                let (a, b) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
                Some(vec![self.dag.get_node_multi(divrem, &[vt, vt], &[a, b])])
            }
            ISD::URem | ISD::SRem => {
                // `TargetLowering::expandREM`.
                let (divrem, div) = if op == ISD::SRem { (ISD::SDivRem, ISD::SDiv) } else { (ISD::UDivRem, ISD::UDiv) };
                let (a, b) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
                if ready(self, divrem) {
                    let both = self.dag.get_node_multi(divrem, &[vt, vt], &[a, b]);
                    return Some(vec![SDValue { node: both.node, res: 1 }]);
                }
                if ready(self, div) {
                    let quotient = self.dag.get_node(div, vt, &[a, b]);
                    let product = self.dag.get_node(ISD::Mul, vt, &[quotient, b]);
                    return Some(vec![self.dag.get_node(ISD::Sub, vt, &[a, product])]);
                }
                None
            }
            ISD::MulHU | ISD::MulHS => {
                let lohi = if op == ISD::MulHU { ISD::UMulLoHi } else { ISD::SMulLoHi };
                let (a, b) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
                let both = self.dag.get_node_multi(lohi, &[vt, vt], &[a, b]);
                Some(vec![SDValue { node: both.node, res: 1 }])
            }
            ISD::UIntToFp => self.expand_uint_to_fp(node).map(|result| vec![result]),
            ISD::StrictFpToUInt => self.expand_strict_fp_to_uint(node),
            ISD::StrictUIntToFp => self.expand_strict_uint_to_fp(node),
            ISD::BrJT => Some(vec![self.expand_br_jt(node)]),
            ISD::Undef | ISD::Poison => {
                // `ExpandNode`: zero of the type.
                Some(vec![if vt.is_integer() { self.dag.get_constant(0, vt) } else { self.dag.get_constant_fp(0, vt) }])
            }
            ISD::SetCC | ISD::StrictFSetCC | ISD::StrictFSetCCS => self.expand_setcc_code(node),
            ISD::SelectCC => self.expand_select_cc(node).map(|selected| vec![selected]),
            ISD::SMax | ISD::SMin | ISD::UMax | ISD::UMin => Some(vec![self.expand_min_max(node)]),
            ISD::SAddSat | ISD::UAddSat | ISD::SSubSat | ISD::USubSat => {
                Some(vec![super::expand_sat::expand_add_sub_sat(self.dag, self.tli, node)])
            }
            ISD::AvgFloorS | ISD::AvgFloorU | ISD::AvgCeilS | ISD::AvgCeilU => {
                let hooks = &*self.hooks;
                let free = |from, to| hooks.is_truncate_free(from, to);
                Some(vec![super::expand_avg::expand_avg(self.dag, self.tli, free, node)])
            }
            ISD::UAddO | ISD::USubO => Some(super::expand_overflow::expand_uaddsubo(self.dag, self.tli, node)),
            ISD::UAddOCarry | ISD::USubOCarry => {
                Some(super::expand_overflow::expand_uaddsubo_carry(self.dag, self.tli, node))
            }
            ISD::UMulO | ISD::SMulO => {
                Some(super::expand_overflow::expand_mulo(self.dag, self.tli, &mut *self.hooks, node))
            }
            ISD::SAddO | ISD::SSubO => Some(super::expand_overflow::expand_saddsubo(self.dag, self.tli, node)),
            ISD::BuildPair => {
                // `ExpandNode`: `zext lo | (anyext hi << half)` ([L4318][pin]).
                //
                // [pin]:
                // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/LegalizeDAG.cpp#L4318
                let (lo, hi) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
                let low = self.dag.get_node(ISD::ZeroExtend, vt, &[lo]);
                let high = self.dag.get_node(ISD::AnyExtend, vt, &[hi]);
                let half = self.dag.get_constant(u128::from(vt.size_in_bits() / 2), EVT::I8);
                let high = self.dag.get_node(ISD::Shl, vt, &[high, half]);
                // The pair's kind goes on the `or` (DEVIATE PAIR1).
                let kind = self
                    .dag
                    .node(node)
                    .flags
                    .intersect(super::dag::SDNodeFlags::PAIR_FAR.union(super::dag::SDNodeFlags::PAIR_LONG));
                Some(vec![self.dag.get_node_flags(ISD::Or, vt, &[low, high], kind)])
            }
            ISD::BitCast => Some(vec![self.expand_bitcast(node)]),
            ISD::FNeg => Some(vec![self.expand_fneg(node)]),
            ISD::FAbs => Some(vec![self.expand_fabs(node)]),
            ISD::FCopySign => Some(vec![self.expand_fcopysign(node)]),
            // `expandFMINNUM_FMAXNUM`; `None` takes the routine. No target
            // here has `FMINNUM_IEEE` or `FMINIMUM`, the pin's earlier forms.
            ISD::FMinNum | ISD::FMaxNum => select_for_fmin_num_fmax_num(self.dag, node).map(|selected| vec![selected]),
            // `LegalizeDAG.cpp#L3881`.
            ISD::IsFpClass => {
                let op = self.dag.operand(node, 0);
                let test = self.dag.constant(self.dag.operand(node, 1)).unwrap_or(0);
                let result_vt = self.dag.value_type(node);
                Some(vec![super::expand_is_fpclass::expand_is_fp_class(
                    self.dag,
                    self.tli,
                    result_vt,
                    op,
                    llrm_mir::fpclass::FpClassTest(test as u32),
                )])
            }
            ISD::ExtractElement if self.dag.value_type(self.dag.operand(node, 0)).is_vector() => {
                self.dag.extract_through_stack(node).map(|lane| vec![lane])
            }
            ISD::ExtractElement => {
                // 0 is the low half, 1 the high: a truncate, of a shift for the
                // high.
                let (wide, which) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
                let from = self.dag.value_type(wide);
                let low = if self.dag.constant(which) == Some(0) {
                    wide
                } else {
                    let by = self.dag.get_constant(u128::from(from.size_in_bits() / 2), EVT::I8);
                    self.dag.get_node(ISD::Srl, from, &[wide, by])
                };
                Some(vec![self.dag.get_node(ISD::Truncate, vt, &[low])])
            }
            ISD::SMulFix | ISD::UMulFix | ISD::SMulFixSat | ISD::UMulFixSat => {
                super::expand_fixed::expand_fixed_point_mul(self.dag, self.tli, &mut *self.hooks, node)
                    .map(|result| vec![result])
            }
            ISD::FShl | ISD::FShr => Some(vec![super::expand_funnel::expand_funnel_shift(self.dag, self.tli, node)]),
            ISD::Rotl | ISD::Rotr => Some(vec![super::expand_funnel::expand_rotate(self.dag, self.tli, node)]),
            ISD::SShlSat | ISD::UShlSat => Some(vec![super::expand_fixed::expand_shl_sat(self.dag, self.tli, node)]),
            ISD::SCmp | ISD::UCmp => Some(vec![super::expand_fixed::expand_cmp(self.dag, self.tli, node)]),
            ISD::Abs | ISD::AbsMinPoison => Some(vec![self.expand_abs(node)]),
            ISD::Parity => Some(vec![self.expand_parity(node)]),
            ISD::CtPop => self.expand_ctpop(node).map(|result| vec![result]),
            ISD::CtLz | ISD::CtLzZeroPoison => self.expand_ctlz(node).map(|result| vec![result]),
            ISD::CtTz | ISD::CtTzZeroPoison => self.expand_cttz(node).map(|result| vec![result]),
            ISD::BSwap => self.expand_bswap(node).map(|result| vec![result]),
            ISD::BitReverse => expand_bitreverse(self.dag, node).map(|result| vec![result]),
            // `vaend` has nothing to do; `vacopy` is a load of the source list
            // and a store to the destination.
            ISD::VAEnd => Some(vec![self.dag.operand(node, 0)]),
            // `ExpandNode`: a copy from and to the stack pointer register.
            ISD::StackSave if self.hooks.stack_pointer().is_some() => {
                let (sp, _) = self.hooks.stack_pointer().expect("checked");
                let vt = self.dag.value_type(node);
                let chain = self.dag.operand(node, 0);
                let read = self.dag.get_copy_from_phys_reg_plain(chain, sp, vt);
                Some(vec![SDValue { node: read.node, res: 0 }, SDValue { node: read.node, res: 1 }])
            }
            // `ExpandDYNAMIC_STACKALLOC`: the stack pointer lowered by the size
            // and aligned past the frame's alignment, inside a call sequence
            // of no bytes.
            ISD::DynamicStackAlloc if self.hooks.stack_pointer().is_some() => {
                let (sp, stack_align) = self.hooks.stack_pointer().expect("checked");
                let vt = self.dag.value_type(node);
                let (chain, size) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
                let align = self.dag.constant(self.dag.operand(node, 2)).unwrap_or(0) as u64;
                let chain = self.dag.get_callseq_start(chain, 0);
                let chain = SDValue { node: chain.node, res: 0 };
                let read = self.dag.get_copy_from_phys_reg_plain(chain, sp, vt);
                let (current, chain) = (SDValue { node: read.node, res: 0 }, SDValue { node: read.node, res: 1 });
                let mut lowered = self.dag.get_node(ISD::Sub, vt, &[current, size]);
                if align > stack_align {
                    let mask = self
                        .dag
                        .get_constant(
                            (align as i128).wrapping_neg() as u128 & super::fold::mask(vt.size_in_bits()),
                            vt,
                        );
                    lowered = self.dag.get_node(ISD::And, vt, &[lowered, mask]);
                }
                let register = self.dag.get_phys_register(vt, sp);
                let chain = self.dag.get_node(ISD::CopyToReg, EVT::OTHER, &[chain, register, lowered]);
                let glue = self.dag.get_node(ISD::Undef, EVT::GLUE, &[]);
                let end = self.dag.get_callseq_end(chain, 0, 0, glue);
                Some(vec![lowered, SDValue { node: end.node, res: 0 }])
            }
            ISD::StackRestore if self.hooks.stack_pointer().is_some() => {
                let (sp, _) = self.hooks.stack_pointer().expect("checked");
                let (chain, value) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
                let register = self.dag.get_phys_register(self.dag.value_type(value), sp);
                Some(vec![self.dag.get_node(ISD::CopyToReg, EVT::OTHER, &[chain, register, value])])
            }
            // `expandVAArg`: load the list pointer, round it up to the
            // type's ABI alignment when that exceeds the minimum stack
            // argument alignment (`getMinStackArgumentAlignment`), step it by
            // the type's allocation size, store it back and load the value.
            ISD::VAArg => {
                let vt = self.dag.value_type(node);
                let (chain, list) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
                let align = self.dag.constant(self.dag.operand(node, 3)).unwrap_or(1) as u32;
                let pointer = self.dag.config().pointer;
                let info = |mem_vt: EVT, align: u32| MemInfo {
                    mem_vt,
                    align,
                    volatile: false,
                    base: MemBase::Unknown,
                    ext: None,
                    space: 0,
                    ordering: None,
                };
                let list_load = self.dag.get_load(pointer, chain, list, info(pointer, pointer.size_in_bits() / 8));
                let mut at = SDValue { node: list_load.node, res: 0 };
                if align > self.tli.min_stack_argument_alignment() {
                    let add = self.dag.get_constant(u128::from(align - 1), pointer);
                    at = self.dag.get_node(ISD::Add, pointer, &[at, add]);
                    let mask = self.dag.get_constant((-i128::from(align)) as u128, pointer);
                    at = self.dag.get_node(ISD::And, pointer, &[at, mask]);
                }
                // `getTypeAllocSize(VT)`: the legalizer holds no layout, and a
                // power-of-two scalar's allocation size is its store size
                // (no layout here aligns one beyond its size). The operand
                // align is the whole type's, so rounding to it would step a
                // half of an expanded `double` by 8, not 4.
                let bytes = vt.size_in_bits().div_ceil(8);
                let size =
                    if vt.size_in_bits().is_power_of_two() { bytes } else { bytes.next_multiple_of(align.max(1)) };
                let step = self.dag.get_constant(u128::from(size), pointer);
                let next = self.dag.get_node(ISD::Add, pointer, &[at, step]);
                let stored = self
                    .dag
                    .get_store(
                        SDValue { node: list_load.node, res: 1 },
                        next,
                        list,
                        info(pointer, pointer.size_in_bits() / 8),
                    );
                let value = self.dag.get_load(vt, stored, at, info(vt, align.max(1)));
                Some(vec![SDValue { node: value.node, res: 0 }, SDValue { node: value.node, res: 1 }])
            }
            ISD::VACopy => {
                let (chain, dest, src) =
                    (self.dag.operand(node, 0), self.dag.operand(node, 1), self.dag.operand(node, 2));
                let pointer = self.dag.config().pointer;
                let info = MemInfo {
                    mem_vt: pointer,
                    align: pointer.size_in_bits() / 8,
                    volatile: false,
                    base: MemBase::Unknown,
                    ext: None,
                    space: 0,
                    ordering: None,
                };
                let loaded = self.dag.get_load(pointer, chain, src, info);
                Some(vec![self.dag.get_store(SDValue { node: loaded.node, res: 1 }, loaded, dest, info)])
            }
            _ => None,
        }
    }

    /// `TargetLowering::expandABS` ([L11308][pin]) for scalars: `smax(x, 0 -
    /// x)` or `umin` when legal, else `(x ^ s) - s` for `s = x >>s (bits -
    /// 1)`.
    ///
    /// `x` is read twice, so it is frozen first.
    ///
    /// [pin]:
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp#L11308
    fn expand_abs(
        &mut self,
        node: SDValue,
    ) -> SDValue {
        let vt = self.dag.value_type(node);
        let x = self.dag.operand(node, 0);
        // `expandABS` falls back from ABS_MIN_POISON to ABS when it is legal or
        // custom.
        if self.dag.opcode(node) == ISD::AbsMinPoison && self.tli.is_operation_legal_or_custom(ISD::Abs, vt) {
            return self.dag.get_node(ISD::Abs, vt, &[x]);
        }
        if self.tli.is_operation_legal(ISD::Sub, vt) {
            for op in [ISD::SMax, ISD::UMin] {
                if self.tli.is_operation_legal(op, vt) {
                    let zero = self.dag.get_constant(0, vt);
                    let x = self.dag.get_node(ISD::Freeze, vt, &[x]);
                    let neg = self.dag.get_node(ISD::Sub, vt, &[zero, x]);
                    return self.dag.get_node(op, vt, &[x, neg]);
                }
            }
        }
        let x = self.dag.get_node(ISD::Freeze, vt, &[x]);
        let amount = self.dag.get_constant(u128::from(vt.size_in_bits() - 1), EVT::I8);
        let sign = self.dag.get_node(ISD::Sra, vt, &[x, amount]);
        let flipped = self.dag.get_node(ISD::Xor, vt, &[x, sign]);
        self.dag.get_node(ISD::Sub, vt, &[flipped, sign])
    }

    /// `SelectionDAGLegalize::ExpandPARITY` ([L3148][pin]): the population
    /// count's low bit when `CTPOP` is legal or promoted, else the value xored
    /// with itself shifted by half, a quarter, ... down to one bit.
    ///
    /// [pin]:
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/LegalizeDAG.cpp#L3148
    fn expand_parity(
        &mut self,
        node: SDValue,
    ) -> SDValue {
        let vt = self.dag.value_type(node);
        let x = self.dag.operand(node, 0);
        let counted = self.tli.types.is_type_legal(vt)
            && matches!(
                self.tli.operation_action(ISD::CtPop, vt),
                Action::Legal | Action::Promote
            );
        let result = if counted {
            self.dag.get_node(ISD::CtPop, vt, &[x])
        } else {
            let mut result = x;
            for shift in (0..vt.size_in_bits().next_power_of_two().trailing_zeros()).rev() {
                let amount = self.dag.get_constant(1 << shift, EVT::I8);
                let shifted = self.dag.get_node(ISD::Srl, vt, &[result, amount]);
                result = self.dag.get_node(ISD::Xor, vt, &[result, shifted]);
            }
            result
        };
        let one = self.dag.get_constant(1, vt);
        self.dag.get_node(ISD::And, vt, &[result, one])
    }

    /// `TargetLowering::expandCTPOP` ([L10830][pin]), scalar: the parallel
    /// bit count, with the active bits found from known bits.
    ///
    /// [pin]:
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp#L10830
    fn expand_ctpop(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(node);
        let len = vt.size_in_bits();
        let mut op = self.dag.operand(node, 0);
        let known = super::known_bits::known_bits(self.dag, op);
        let width = known.width;
        let leading = (!known.zero & super::fold::mask(width)).leading_zeros() - (128 - width);
        let trailing = known.zero.trailing_ones().min(width);
        let shifted_active = width.saturating_sub(leading + trailing);
        let effective =
            if shifted_active > 0 && shifted_active < len { (shifted_active.div_ceil(8) * 8).min(len) } else { len };
        if len > 128 || len % 8 != 0 {
            return None;
        }
        if effective < len && trailing > 0 {
            let amount = self.dag.get_constant(u128::from(trailing), EVT::I8);
            op = self.dag.get_node(ISD::Srl, vt, &[op, amount]);
        }
        let splat = |byte: u128| (0..len / 8).fold(0u128, |acc, i| acc | (byte << (8 * i)));
        let (mask55, mask33, mask0f) = (
            self.dag.get_constant(splat(0x55), vt),
            self.dag.get_constant(splat(0x33), vt),
            self.dag.get_constant(splat(0x0f), vt),
        );
        let amount = |dag: &mut SelectionDAG, n: u128| dag.get_constant(n, EVT::I8);
        let one = amount(self.dag, 1);
        let half = self.dag.get_node(ISD::Srl, vt, &[op, one]);
        let half = self.dag.get_node(ISD::And, vt, &[half, mask55]);
        op = self.dag.get_node(ISD::Sub, vt, &[op, half]);
        let low = self.dag.get_node(ISD::And, vt, &[op, mask33]);
        let two = amount(self.dag, 2);
        let high = self.dag.get_node(ISD::Srl, vt, &[op, two]);
        let high = self.dag.get_node(ISD::And, vt, &[high, mask33]);
        op = self.dag.get_node(ISD::Add, vt, &[low, high]);
        let four = amount(self.dag, 4);
        let nibbles = self.dag.get_node(ISD::Srl, vt, &[op, four]);
        let sum = self.dag.get_node(ISD::Add, vt, &[op, nibbles]);
        op = self.dag.get_node(ISD::And, vt, &[sum, mask0f]);
        if effective <= 8 {
            return Some(op);
        }
        if effective == 16 {
            let eight = amount(self.dag, 8);
            let upper = self.dag.get_node(ISD::Srl, vt, &[op, eight]);
            let sum = self.dag.get_node(ISD::Add, vt, &[op, upper]);
            let ff = self.dag.get_constant(0xff, vt);
            return Some(self.dag.get_node(ISD::And, vt, &[sum, ff]));
        }
        let wide = if self.tli.is_operation_legal_or_custom(ISD::Mul, vt) {
            let mask01 = self.dag.get_constant(splat(0x01), vt);
            self.dag.get_node(ISD::Mul, vt, &[op, mask01])
        } else {
            let mut v = op;
            let mut shift = 8;
            while shift < effective {
                let amount = amount(self.dag, u128::from(shift));
                let shifted = self.dag.get_node(ISD::Shl, vt, &[v, amount]);
                v = self.dag.get_node(ISD::Add, vt, &[v, shifted]);
                shift *= 2;
            }
            v
        };
        let top = amount(self.dag, u128::from(len - 8));
        Some(self.dag.get_node(ISD::Srl, vt, &[wide, top]))
    }

    /// `TargetLowering::expandCTLZ`
    /// ([L10964][pin]), scalar: the plain count for a zero-poison one, the
    /// zero-poison count with the zero case selected, or the bits smeared down
    /// and counted.
    ///
    /// [pin]:
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp
    fn expand_ctlz(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(node);
        if !vt.is_integer() {
            return None;
        }
        let bits = vt.size_in_bits();
        let mut op = self.dag.operand(node, 0);
        if self.dag.opcode(node) == ISD::CtLzZeroPoison && self.tli.is_operation_legal_or_custom(ISD::CtLz, vt) {
            return Some(self.dag.get_node(ISD::CtLz, vt, &[op]));
        }
        if self.tli.is_operation_legal_or_custom(ISD::CtLzZeroPoison, vt) {
            let count = self.dag.get_node(ISD::CtLzZeroPoison, vt, &[op]);
            let zero = self.dag.get_constant(0, vt);
            let flag_vt = self.tli.types.set_cc_result_type(vt);
            let is_zero = self.dag.get_setcc(flag_vt, op, zero, CondCode::SetEq);
            let width = self.dag.get_constant(u128::from(bits), vt);
            return Some(self.dag.get_select(vt, is_zero, width, count));
        }
        let mut shift = 1;
        while shift < bits {
            let by = self.dag.get_constant(u128::from(shift), EVT::I8);
            let down = self.dag.get_node(ISD::Srl, vt, &[op, by]);
            op = self.dag.get_node(ISD::Or, vt, &[op, down]);
            shift *= 2;
        }
        let flipped = self.dag.get_not(op, vt);
        Some(self.dag.get_node(ISD::CtPop, vt, &[flipped]))
    }

    /// `TargetLowering::expandCTTZ`, scalar: the plain count for a zero-poison
    /// one, the zero-poison count with the zero case selected, `nlz(x & -x) ^
    /// (n - 1)` where only `ctlz` is legal and zero is not a case, else
    /// `popcount(~x & (x - 1))` (or `n - nlz` of it). DEVIATE SD532: the
    /// de Bruijn table lookup (for a target with no `ctpop` and no `ctlz`) is
    /// not translated.
    fn expand_cttz(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(node);
        if !vt.is_integer() {
            return None;
        }
        let bits = vt.size_in_bits();
        let op = self.dag.operand(node, 0);
        let poison = self.dag.opcode(node) == ISD::CtTzZeroPoison;
        if poison && self.tli.is_operation_legal_or_custom(ISD::CtTz, vt) {
            return Some(self.dag.get_node(ISD::CtTz, vt, &[op]));
        }
        if self.tli.is_operation_legal_or_custom(ISD::CtTzZeroPoison, vt) {
            let count = self.dag.get_node(ISD::CtTzZeroPoison, vt, &[op]);
            let zero = self.dag.get_constant(0, vt);
            let flag_vt = self.tli.types.set_cc_result_type(vt);
            let is_zero = self.dag.get_setcc(flag_vt, op, zero, CondCode::SetEq);
            let width = self.dag.get_constant(u128::from(bits), vt);
            return Some(self.dag.get_select(vt, is_zero, width, count));
        }
        let use_ctlz = self.tli.is_operation_legal(ISD::CtLz, vt) && !self.tli.is_operation_legal(ISD::CtPop, vt);
        if use_ctlz && poison {
            let negated = self.dag.get_negative(op, vt);
            let lowest = self.dag.get_node(ISD::And, vt, &[op, negated]);
            let count = self.dag.get_node(ISD::CtLzZeroPoison, vt, &[lowest]);
            let top = self.dag.get_constant(u128::from(bits - 1), vt);
            return Some(self.dag.get_node(ISD::Xor, vt, &[count, top]));
        }
        let flipped = self.dag.get_not(op, vt);
        let one = self.dag.get_constant(1, vt);
        let below = self.dag.get_node(ISD::Sub, vt, &[op, one]);
        let mask = self.dag.get_node(ISD::And, vt, &[flipped, below]);
        if use_ctlz {
            let count = self.dag.get_node(ISD::CtLz, vt, &[mask]);
            let width = self.dag.get_constant(u128::from(bits), vt);
            return Some(self.dag.get_node(ISD::Sub, vt, &[width, count]));
        }
        Some(self.dag.get_node(ISD::CtPop, vt, &[mask]))
    }

    /// `TargetLowering::expandBSWAP`
    /// ([source](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp#L11533)):
    /// `i16` is a rotate by 8, `i32` and `i64` a shift, mask and or of each
    /// byte; `i32` with a legal `ROTR` is the xor form.
    fn expand_bswap(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(node);
        let op = self.dag.operand(node, 0);
        let amount = |this: &mut Self, bits: u64| this.dag.get_constant(u128::from(bits), EVT::I8);
        let mask = |this: &mut Self, bits: u64| this.dag.get_constant(u128::from(bits), vt);
        let binary =
            |this: &mut Self, opcode: ISD, lhs: SDValue, rhs: SDValue| this.dag.get_node(opcode, vt, &[lhs, rhs]);
        match vt {
            EVT::I16 => {
                let by = amount(self, 8);
                Some(binary(self, ISD::Rotl, op, by))
            }
            EVT::I32 if self.tli.is_operation_legal_or_custom(ISD::Rotr, vt) => {
                let by = amount(self, 16);
                let rotr16 = binary(self, ISD::Rotr, op, by);
                let tmp = binary(self, ISD::Xor, op, rotr16);
                let keep = mask(self, 0xFF00_FFFF);
                let tmp = binary(self, ISD::And, tmp, keep);
                let by = amount(self, 8);
                let tmp = binary(self, ISD::Srl, tmp, by);
                let by = amount(self, 8);
                let rotr8 = binary(self, ISD::Rotr, op, by);
                Some(binary(self, ISD::Xor, tmp, rotr8))
            }
            EVT::I32 => {
                let by = amount(self, 24);
                let tmp4 = binary(self, ISD::Shl, op, by);
                let low = mask(self, 0xFF00);
                let tmp3 = binary(self, ISD::And, op, low);
                let by = amount(self, 8);
                let tmp3 = binary(self, ISD::Shl, tmp3, by);
                let by = amount(self, 8);
                let tmp2 = binary(self, ISD::Srl, op, by);
                let low = mask(self, 0xFF00);
                let tmp2 = binary(self, ISD::And, tmp2, low);
                let by = amount(self, 24);
                let tmp1 = binary(self, ISD::Srl, op, by);
                let tmp4 = binary(self, ISD::Or, tmp4, tmp3);
                let tmp2 = binary(self, ISD::Or, tmp2, tmp1);
                Some(binary(self, ISD::Or, tmp4, tmp2))
            }
            EVT::I64 => {
                // Byte `k` from the bottom goes to byte `7 - k`: the outer
                // two by a shift alone, the six inner ones masked first.
                let by = amount(self, 56);
                let mut tmp8 = binary(self, ISD::Shl, op, by);
                let shifted = |this: &mut Self, byte: u32, opcode: ISD, by: u64| {
                    let keep = mask(this, 255u64 << (8 * byte));
                    let lhs = if opcode == ISD::Shl {
                        binary(this, ISD::And, op, keep)
                    } else {
                        let shift = amount(this, by);
                        binary(this, ISD::Srl, op, shift)
                    };
                    if opcode == ISD::Shl {
                        let shift = amount(this, by);
                        binary(this, ISD::Shl, lhs, shift)
                    } else {
                        binary(this, ISD::And, lhs, keep)
                    }
                };
                let tmp7 = shifted(self, 1, ISD::Shl, 40);
                let tmp6 = shifted(self, 2, ISD::Shl, 24);
                let tmp5 = shifted(self, 3, ISD::Shl, 8);
                let tmp4 = shifted(self, 3, ISD::Srl, 8);
                let tmp3 = shifted(self, 2, ISD::Srl, 24);
                let tmp2 = shifted(self, 1, ISD::Srl, 40);
                let by = amount(self, 56);
                let tmp1 = binary(self, ISD::Srl, op, by);
                tmp8 = binary(self, ISD::Or, tmp8, tmp7);
                let tmp6 = binary(self, ISD::Or, tmp6, tmp5);
                let tmp4 = binary(self, ISD::Or, tmp4, tmp3);
                let tmp2 = binary(self, ISD::Or, tmp2, tmp1);
                let tmp8 = binary(self, ISD::Or, tmp8, tmp6);
                let tmp4 = binary(self, ISD::Or, tmp4, tmp2);
                Some(binary(self, ISD::Or, tmp8, tmp4))
            }
            _ => None,
        }
    }

    /// `LegalizeOp` for a float constant: left if the target makes it
    /// (`isFPImmLegal`), else loaded from the constant pool
    /// (`ExpandConstantFP`), through a narrower pool entry when that is exact.
    fn legalize_constant_fp(
        &mut self,
        node: SDValue,
    ) -> Result<(), LegalizeError> {
        let vt = self.dag.value_type(node);
        let NodeData::ConstFp { bits } = self.dag.node(node).data else {
            unreachable!("a float constant has its bits")
        };
        let EVT::Simple(mvt) = vt else { unreachable!("floats are simple types") };
        // A target that sets `ConstantFP` to `Legal` takes every constant
        // (wasm: `f32.const`).
        if self.tli.operation_action(ISD::ConstantFP, vt) == Action::Legal || self.tli.is_fp_imm_legal(mvt, bits) {
            return Ok(());
        }
        // `ShouldShrinkFPConstant` (no SSE2): a double that is exactly a float
        // is stored as one.
        let (pool_vt, pool_bits) = match mvt {
            // Only when the target has a native extending load from the smaller
            // type (`TLI.isLoadLegal(.., EXTLOAD)`); AArch64 expands it.
            MVT::F64
                if self.tli.should_shrink_fp_constant(mvt)
                    && self.tli.load_ext_action(super::actions::LoadExt::ExtLoad, MVT::F64, MVT::F32)
                        == Action::Legal =>
            {
                let value = f64::from_bits(bits as u64);
                let narrow = value as f32;
                if f64::from(narrow).to_bits() == bits as u64 && !value.is_nan() {
                    (EVT::Simple(MVT::F32), u128::from(narrow.to_bits()))
                } else {
                    (vt, bits)
                }
            }
            // `ExpandConstantFP` steps f80, f64, f32 and keeps the narrowest
            // that holds the value exactly.
            MVT::F80 if self.tli.should_shrink_fp_constant(mvt) => match shrunk_f80(bits) {
                Some((narrow, bits)) => (EVT::Simple(narrow), bits),
                None => (vt, bits),
            },
            _ => (vt, bits),
        };
        let pointer = self.dag.config().pointer;
        let index = self.dag.get_constant_pool(pointer, pool_bits, pool_vt, false);
        let align = match pool_vt {
            EVT::Simple(MVT::F128) => 16,
            EVT::Simple(MVT::F64) => 8,
            _ => 4,
        };
        let NodeData::PoolIndex(entry, _) = self.dag.node(index).data else {
            unreachable!("a pool node has its entry")
        };
        let info = MemInfo {
            mem_vt: pool_vt,
            align,
            volatile: false,
            base: MemBase::ConstantPool(entry),
            ext: None,
            space: 0,
            ordering: None,
        };
        let chain = self.dag.entry_node();
        // a narrower entry is read by an extending load (`ExpandConstantFP`'s
        // `getExtLoad`)
        let loaded = if pool_vt == vt {
            self.dag.get_load(vt, chain, index, info)
        } else {
            self.dag.get_ext_load(super::actions::LoadExt::ExtLoad, vt, chain, index, info)
        };
        // The pool is read-only memory (`PseudoSourceValue::isConstant`):
        // `isDereferenceableInvariantLoad`.
        self.dag.invariant_loads.insert(loaded.node);
        self.replace_node(node, loaded);
        Ok(())
    }

    /// `PromoteNode` for a conversion between an integer and a float: the
    /// integer side is widened (sign or zero extended going in, truncated
    /// coming out).
    fn promote_conversion(
        &mut self,
        node: SDValue,
    ) -> Result<(), LegalizeError> {
        let op = self.dag.opcode(node);
        let vt = self.dag.value_type(node);
        if op.is_strict_fp() {
            return self.promote_strict_conversion(node);
        }
        let result = match op {
            ISD::SIntToFp | ISD::UIntToFp => {
                let src = self.dag.operand(node, 0);
                let signed = op == ISD::SIntToFp;
                let (to, signed_wide) = self.int_to_fp_promotion(self.dag.value_type(src), signed, false);
                let widened = self.dag.get_node(if signed { ISD::SignExtend } else { ISD::ZeroExtend }, to, &[src]);
                self.dag.get_node(if signed_wide { ISD::SIntToFp } else { ISD::UIntToFp }, vt, &[widened])
            }
            _ => {
                let EVT::Simple(from) = vt else { unreachable!("promotion applies to simple types") };
                let to: EVT = self.tli.type_to_promote_to(op, from).into();
                let wide = self.dag.get_node(op, to, &[self.dag.operand(node, 0)]);
                self.dag.get_node(ISD::Truncate, vt, &[wide])
            }
        };
        self.replace_node(node, result);
        Ok(())
    }

    /// `PromoteNode` for a constrained conversion: the same node on the
    /// widened integer, chained as the original; its value is truncated back
    /// (or widened going in) and its out chain replaces the original's.
    fn promote_strict_conversion(
        &mut self,
        node: SDValue,
    ) -> Result<(), LegalizeError> {
        let op = self.dag.opcode(node);
        let vt = self.dag.value_type(node);
        let (chain, input) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
        let into_float = matches!(op, ISD::StrictSIntToFp | ISD::StrictUIntToFp);
        let narrow = if into_float { self.dag.value_type(input) } else { vt };
        let EVT::Simple(from) = narrow else { unreachable!("promotion applies to simple types") };
        let (wide, value) = if into_float {
            let signed = op == ISD::StrictSIntToFp;
            let (to, signed_wide) = self.int_to_fp_promotion(narrow, signed, true);
            let extend = if signed { ISD::SignExtend } else { ISD::ZeroExtend };
            let widened = self.dag.get_node(extend, to, &[input]);
            let conversion = if signed_wide { ISD::StrictSIntToFp } else { ISD::StrictUIntToFp };
            (self.dag.get_node_multi(conversion, &[vt, EVT::OTHER], &[chain, widened]), None)
        } else {
            let to: EVT = self.tli.type_to_promote_to(op, from).into();
            let wide = self.dag.get_node_multi(op, &[to, EVT::OTHER], &[chain, input]);
            let narrowed = self.dag.get_node(ISD::Truncate, vt, &[SDValue { node: wide.node, res: 0 }]);
            (wide, Some(narrowed))
        };
        let value = value.unwrap_or(SDValue { node: wide.node, res: 0 });
        self.replace_node(SDValue { node: node.node, res: 0 }, value);
        self.replace_node(SDValue { node: node.node, res: 1 }, SDValue { node: wide.node, res: 1 });
        Ok(())
    }

    /// `PromoteLegalINT_TO_FP`'s type: the first wider integer type with a
    /// legal or custom SINT_TO_FP (a zero-extended unsigned source fits it),
    /// else, for an unsigned source, with a UINT_TO_FP; and whether the
    /// conversion there is the signed one. A u8 is converted as an i16 where
    /// the target has a 16-bit `fild`.
    fn int_to_fp_promotion(
        &self,
        from: EVT,
        signed: bool,
        strict: bool,
    ) -> (EVT, bool) {
        let (sint, uint) =
            if strict { (ISD::StrictSIntToFp, ISD::StrictUIntToFp) } else { (ISD::SIntToFp, ISD::UIntToFp) };
        let mut bits = from.size_in_bits();
        loop {
            bits = if bits == 1 { 8 } else { bits * 2 };
            let wide: EVT = MVT::integer(bits).expect("ran out of possibilities").into();
            if self.tli.is_operation_legal_or_custom(sint, wide) {
                return (wide, true);
            }
            if !signed && self.tli.is_operation_legal_or_custom(uint, wide) {
                return (wide, false);
            }
        }
    }

    /// `ReplaceNode(Old, New)` for a node with one value result.
    fn replace_node(
        &mut self,
        old: SDValue,
        new: SDValue,
    ) {
        self.dag.replace_all_uses_with(old, new);
    }

    /// `PromoteNode`, for the simple integer operations: make the node in the
    /// wider type from any-extended operands and truncate the result.
    fn promote_node(
        &mut self,
        node: SDValue,
    ) -> Result<(), LegalizeError> {
        let op = self.dag.opcode(node);
        if matches!(
            op,
            ISD::SIntToFp
                | ISD::UIntToFp
                | ISD::FpToSInt
                | ISD::FpToUInt
                | ISD::StrictSIntToFp
                | ISD::StrictUIntToFp
                | ISD::StrictFpToSInt
                | ISD::StrictFpToUInt
        ) {
            return self.promote_conversion(node);
        }
        let EVT::Simple(from) = self.dag.value_type(node) else { unreachable!("promotion applies to simple types") };
        let to: EVT = self.tli.type_to_promote_to(op, from).into();
        let result = match op {
            ISD::Add | ISD::Sub | ISD::Mul | ISD::And | ISD::Or | ISD::Xor => {
                let (lhs, rhs) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
                let lhs = self.dag.get_node(ISD::AnyExtend, to, &[lhs]);
                let rhs = self.dag.get_node(ISD::AnyExtend, to, &[rhs]);
                let wide = self.dag.get_node(op, to, &[lhs, rhs]);
                self.dag.get_node(ISD::Truncate, from.into(), &[wide])
            }
            ISD::CtTz | ISD::CtTzZeroPoison | ISD::CtLz | ISD::CtPop => {
                // The argument is any-extended for a trailing count,
                // zero-extended otherwise.
                let src = self.dag.operand(node, 0);
                let wide = self
                    .dag
                    .get_node(
                        if matches!(op, ISD::CtTz | ISD::CtTzZeroPoison) { ISD::AnyExtend } else { ISD::ZeroExtend },
                        to,
                        &[src],
                    );
                let (old_bits, new_bits) = (u128::from(EVT::from(from).size_in_bits()), u128::from(to.size_in_bits()));
                let (wide, new_op) = if op == ISD::CtTz {
                    // Zero counts the original width: set the bit just above
                    // it.
                    let top = self.dag.get_constant(1 << old_bits, to);
                    (self.dag.get_node(ISD::Or, to, &[wide, top]), ISD::CtTzZeroPoison)
                } else {
                    (wide, op)
                };
                let mut count = self.dag.get_node(new_op, to, &[wide]);
                if new_op == ISD::CtLz {
                    let extra = self.dag.get_constant(new_bits - old_bits, to);
                    count = self.dag.get_node(ISD::Sub, to, &[count, extra]);
                }
                self.dag.get_node(ISD::Truncate, from.into(), &[count])
            }
            ISD::CtLzZeroPoison => {
                // Not zero, so shifting the argument to the top keeps the
                // count.
                let src = self.dag.operand(node, 0);
                let wide = self.dag.get_node(ISD::AnyExtend, to, &[src]);
                let shift =
                    self.dag.get_constant(u128::from(to.size_in_bits() - EVT::from(from).size_in_bits()), EVT::I8);
                let top = self.dag.get_node(ISD::Shl, to, &[wide, shift]);
                let count = self.dag.get_node(op, to, &[top]);
                self.dag.get_node(ISD::Truncate, from.into(), &[count])
            }
            // `PromoteNode`, the float functions: in the wider type, rounded
            // back to this one.
            ISD::FSin | ISD::FCos | ISD::FAtan | ISD::FLog | ISD::FLog2 | ISD::FExp | ISD::FExp2 => {
                let src = self.dag.operand(node, 0);
                let wide = self.dag.get_node(ISD::FpExtend, to, &[src]);
                let wide = self.dag.get_node(op, to, &[wide]);
                let pointer = self.dag.config().pointer;
                let exact = self.dag.get_constant_with(0, pointer, true, false);
                self.dag.get_node(ISD::FpRound, from.into(), &[wide, exact])
            }
            _ => return Err(LegalizeError::Unsupported { op, ty: from.into(), what: "promote node" }),
        };
        self.replace_node(node, result);
        Ok(())
    }
}

/// The narrowest of `f32` and `f64` that holds an `f80` exactly, with its bit
/// pattern (`isValueValidForType`): a zero, a subnormal, a normal value whose
/// low mantissa bits are zero, an infinity, or a quiet NaN whose payload fits.
/// A signaling NaN is never shrunk (`ExpandConstantFP`).
pub(super) fn shrunk_f80(bits: u128) -> Option<(MVT, u128)> {
    let sign = (bits >> 79) as u64 & 1;
    let exponent = ((bits >> 64) & 0x7fff) as i64;
    let mantissa = bits as u64;
    // (type, exponent bits, fraction bits)
    for (vt, exponent_bits, fraction_bits) in [(MVT::F32, 8u32, 23u32), (MVT::F64, 11, 52)] {
        if let Some(word) = narrow_f80(sign, exponent, mantissa, exponent_bits, fraction_bits) {
            return Some((vt, u128::from(word)));
        }
    }
    None
}

/// `shrunk_f80` for one target format; `None` when the conversion loses bits.
fn narrow_f80(
    sign: u64,
    exponent: i64,
    mantissa: u64,
    exponent_bits: u32,
    fraction_bits: u32,
) -> Option<u64> {
    let sign_word = sign << (exponent_bits + fraction_bits);
    let all_ones = (1u64 << exponent_bits) - 1;
    let bias = all_ones as i64 >> 1;
    let integer_bit = 1u64 << 63;
    let fraction = mantissa & (integer_bit - 1);
    if exponent == 0 {
        // Only a zero; an `f80` subnormal is far below the narrow formats.
        return (mantissa == 0).then_some(sign_word);
    }
    if mantissa & integer_bit == 0 {
        return None;
    }
    let dropped = 63 - fraction_bits;
    if exponent == 0x7fff {
        let quiet = fraction >> 62 == 1 || fraction == 0;
        return (quiet && fraction & ((1 << dropped) - 1) == 0)
            .then_some(sign_word | all_ones << fraction_bits | fraction >> dropped);
    }
    let unbiased = exponent - 16383;
    if unbiased > bias {
        return None;
    }
    if unbiased >= 1 - bias {
        return (fraction & ((1 << dropped) - 1) == 0)
            .then_some(sign_word | ((unbiased + bias) as u64) << fraction_bits | fraction >> dropped);
    }
    // Subnormal: the mantissa shifted right until the exponent is the minimum.
    let shift = (1 - bias - unbiased) as u64 + u64::from(dropped);
    (shift < 64 && mantissa & ((1 << shift) - 1) == 0).then(|| sign_word | mantissa >> shift)
}

/// `createSelectForFMINNUM_FMAXNUM`: with no NaNs, a `SELECT_CC` of the
/// smaller (larger) operand; else `None`, the routine (`fmin`, `fmax`).
pub(super) fn select_for_fmin_num_fmax_num(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let flags = dag.node(node).flags;
    if vt.is_vector() || !flags.has(SDNodeFlags::NO_NANS) {
        return None;
    }
    let (lhs, rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    let below = if dag.opcode(node) == ISD::FMinNum { CondCode::SetLt } else { CondCode::SetGt };
    let code = dag.get_cond_code(below);
    Some(dag.get_node_flags(ISD::SelectCC, vt, &[lhs, rhs, lhs, rhs, code], flags))
}

/// `TargetLowering::expandBITREVERSE`: a byte swap, then the nibbles, the
/// bit pairs and the bits of each byte swapped. DEVIATE SD218: a width
/// that is not a power of two (the pin's loop of single bits) is not
/// translated; none is legal on the targets here.
pub(super) fn expand_bitreverse(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let bits = vt.size_in_bits();
    if bits < 8 || !bits.is_power_of_two() {
        return None;
    }
    let op = dag.operand(node, 0);
    let splat = |byte: u128| (0..bits / 8).fold(0u128, |acc, i| acc | byte << (8 * i));
    let mut value = if bits > 8 { dag.get_node(ISD::BSwap, vt, &[op]) } else { op };
    for (by, mask) in [(4u128, 0x0F), (2, 0x33), (1, 0x55)] {
        let (by, mask) = (dag.get_constant(by, EVT::I8), dag.get_constant(splat(mask), vt));
        let high = dag.get_node(ISD::Srl, vt, &[value, by]);
        let high = dag.get_node(ISD::And, vt, &[high, mask]);
        let low = dag.get_node(ISD::And, vt, &[value, mask]);
        let low = dag.get_node(ISD::Shl, vt, &[low, by]);
        value = dag.get_node(ISD::Or, vt, &[high, low]);
    }
    Some(value)
}
