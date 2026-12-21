//! The call sequence as a DAG, for a caller that has no builder: a library
//! helper the legalizer calls (`i64` division, `fmod`).
//!
//! # How it works
//! [`lib_call`] makes what `LowerCallTo` and X86's `LowerCall` make for a
//! direct call: `callseq_start` on the root, a store per stack argument
//! through `$esp`, a glued `CopyToReg` per register argument, `X86ISD::CALL`
//! with the register operands and mask, `callseq_end`, then a `CopyFromReg`
//! of each result register, each on the chain and glue of the one before.
//! Where each argument goes is the caller's: a [`Place`] per argument, from
//! the helper's register contract or a
//! [`Convention`](crate::backend::isel::Convention).
//!
//! # Example
//! Two `i32` stack arguments and a result in `eax`:
//!
//! ```text
//! t1: ch,glue = callseq_start t0, 8, 0 ; t2 = CopyFromReg t1, $esp
//! store t1, a, t2 ; store t1, b, add t2, 4 ; TokenFactor
//! X86ISD::CALL chain, TargetExternalSymbol'helper', RegisterMask, ...
//! callseq_end ... ; CopyFromReg ..., $eax, glue
//! ```
//!
//! # Runs
//! Called by the type legalizer's libcall expansion (sdag-b); the builder's
//! `lower_call` makes the same nodes.
//!
//! # See also
//! LLVM's `TargetLowering::LowerCallTo`
//! ([SelectionDAGBuilder.cpp:9256](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/CodeGen/SelectionDAG/SelectionDAGBuilder.cpp#L9256)).

use llrm_lir::registers::RegId;

use super::dag::{MemBase, MemInfo, NodeData, SDValue, SelectionDAG};
use super::isd::ISD;
use super::mvt::{EVT, MVT};

/// Where an argument goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// In the stack slot `offset` bytes from `$esp` at the call.
    Stack(i64),
    Register(RegId),
}

/// What a call result is read from.
#[derive(Clone, Copy, Debug)]
pub struct Returned {
    pub reg: RegId,
    pub vt: EVT,
}

/// The target facts a call needs.
pub struct CallEnv<'a> {
    pub arch: &'a dyn llrm_target::Target,
    pub pointer: EVT,
    /// The target's call node.
    pub call: ISD,
}

/// The nodes of the call: the chain after it, and the value read from each
/// result register in order.
pub fn lib_call(
    dag: &mut SelectionDAG,
    env: &CallEnv<'_>,
    root: SDValue,
    callee: SDValue,
    args: &[(SDValue, Place)],
    stack_bytes: u64,
    popped: u64,
    returns: &[Returned],
    clobbers: &[u16],
) -> (SDValue, Vec<SDValue>) {
    let start = dag.get_callseq_start(root, stack_bytes);
    let mut chain = SDValue { node: start.node, res: 0 };
    let mut stores = Vec::new();
    let mut copies: Vec<(RegId, SDValue)> = Vec::new();
    let mut stack_pointer = None;
    for (value, place) in args {
        match *place {
            Place::Stack(offset) => {
                let sp = *stack_pointer.get_or_insert_with(|| {
                    let sp = env.arch.stack_pointer();
                    dag.get_copy_from_phys_reg_plain(chain, sp, env.pointer)
                });
                let offset = dag.get_constant(offset as u128, env.pointer);
                let address = dag.get_node(ISD::Add, env.pointer, &[sp, offset]);
                let vt = dag.value_type(*value);
                let mem = MemInfo {
                    mem_vt: vt,
                    align: 1,
                    volatile: false,
                    base: MemBase::Unknown,
                    ext: None,
                    space: 0,
                    ordering: None,
                };
                stores.push(dag.get_store(chain, *value, address, mem));
            }
            Place::Register(reg) => copies.push((reg, *value)),
        }
    }
    if !stores.is_empty() {
        chain = dag.get_token_factor(&stores);
    }
    let mut glue: Option<SDValue> = None;
    for (reg, value) in &copies {
        let copy = dag.get_copy_to_phys_reg(chain, *reg, *value, glue);
        chain = SDValue { node: copy.node, res: 0 };
        glue = Some(SDValue { node: copy.node, res: 1 });
    }
    let mut ops = vec![chain, callee];
    for (reg, value) in &copies {
        let vt = dag.value_type(*value);
        ops.push(dag.get_phys_register(vt, *reg));
    }
    ops.push(dag.get_register_mask_clobbering(clobbers));
    ops.extend(glue);
    let call = dag.get_node_multi(env.call, &[EVT::OTHER, EVT::GLUE], &ops);
    let end = dag.get_callseq_end(
        SDValue { node: call.node, res: 0 },
        stack_bytes,
        popped,
        SDValue { node: call.node, res: 1 },
    );
    let mut chain = SDValue { node: end.node, res: 0 };
    let mut glue = SDValue { node: end.node, res: 1 };
    let mut results = Vec::new();
    for returned in returns {
        let copy = dag.get_copy_from_phys_reg(chain, returned.reg, returned.vt, glue);
        chain = SDValue { node: copy.node, res: 1 };
        glue = SDValue { node: copy.node, res: 2 };
        results.push(copy);
    }
    (chain, results)
}

/// `makeLibCall` for a C routine: `name` called with `args`, each placed where
/// `convention` (the routine's own, else the target's native one) puts an
/// integer of its width, and a result of type `ret` read from where that
/// convention leaves it (a pair of registers, low first, is a `BuildPair`).
/// `None` where an argument needs several registers.
pub fn c_lib_call(
    dag: &mut SelectionDAG,
    env: &CallEnv<'_>,
    name: &str,
    convention: Option<u32>,
    args: &[SDValue],
    ret: EVT,
) -> Option<SDValue> {
    let values = c_lib_call_parts(dag, env, name, convention, args, ret)?;
    Some(match values[..] {
        [one] => one,
        [low, high] => dag.get_node(ISD::BuildPair, ret, &[low, high]),
        _ => return None,
    })
}

/// `c_lib_call`, the result as the registers it is read from (low first), not
/// joined: for a caller that is itself expanding the wide result.
pub fn c_lib_call_parts(
    dag: &mut SelectionDAG,
    env: &CallEnv<'_>,
    name: &str,
    convention: Option<u32>,
    args: &[SDValue],
    ret: EVT,
) -> Option<Vec<SDValue>> {
    let root = dag.entry_node();
    c_lib_call_on(dag, env, root, name, convention, args, ret).map(|(values, _)| values)
}

/// `c_lib_call_parts` ordered after `chain`: the result parts and the call's
/// out chain (`makeLibCall` of a constrained node's routine). A scalar float
/// argument or result goes where the convention puts a float: a vector
/// register, the stack, or (a result) the x87 stack top.
pub fn c_lib_call_on(
    dag: &mut SelectionDAG,
    env: &CallEnv<'_>,
    root: SDValue,
    name: &str,
    convention: Option<u32>,
    args: &[SDValue],
    ret: EVT,
) -> Option<(Vec<SDValue>, SDValue)> {
    use llrm_target::calling::Place as Where;
    let calling = env.arch.calling();
    let native = convention.and_then(|number| calling.by_number(number)).unwrap_or_else(|| calling.native());
    let slot = env.arch.stack_slot_bytes();
    let is_float = |vt: EVT| matches!(vt, EVT::Simple(MVT::F32 | MVT::F64));
    // x87 and wider floats travel on the x87 stack or in memory: not here.
    if args.iter().map(|&arg| dag.value_type(arg)).chain([ret]).any(|vt| vt.is_floating_point() && !is_float(vt)) {
        return None;
    }
    let kinds: Vec<_> = args
        .iter()
        .map(|&arg| {
            let vt = dag.value_type(arg);
            let bytes = i64::from(vt.size_in_bits() / 8);
            native.kind(
                llrm_mir::target::Argument {
                    bytes,
                    integer: !is_float(vt),
                    pointer: false,
                    floating: is_float(vt),
                    vector: false,
                    memory: false,
                },
                slot,
            )
        })
        .collect();
    let placement = native.place(&kinds);
    let mut places = Vec::new();
    for (&arg, place) in args.iter().zip(&placement.places) {
        match place {
            Where::Stack(offset) => places.push((arg, Place::Stack(*offset))),
            Where::Registers(names) if names.len() == 1 => {
                places.push((arg, Place::Register(env.arch.register_named(&names[0]))))
            }
            Where::Registers(names) if names.len() == 2 => {
                // `getCopyToParts`: the low half, then the high, each in its
                // register.
                let half = EVT::integer(dag.value_type(arg).size_in_bits() / 2);
                let amount = dag.get_constant(u128::from(half.size_in_bits()), EVT::I8);
                let high = dag.get_node(ISD::Srl, dag.value_type(arg), &[arg, amount]);
                let (low, high) =
                    (dag.get_node(ISD::Truncate, half, &[arg]), dag.get_node(ISD::Truncate, half, &[high]));
                places.push((low, Place::Register(env.arch.register_named(&names[0]))));
                places.push((high, Place::Register(env.arch.register_named(&names[1]))));
            }
            Where::Registers(_) => return None,
        }
    }
    let result_bytes = i64::from(ret.size_in_bits() / 8);
    let result: Vec<RegId> = if is_float(ret) {
        let named = native.float_result_register()?;
        vec![crate::backend::isel::vector_float_result(env.arch, named).or(env.arch.x87_stack_top())?]
    } else {
        native.result_registers(result_bytes)?.iter().map(|register| env.arch.register_named(register)).collect()
    };
    let part = match result.len() {
        1 => ret,
        2 => EVT::integer(ret.size_in_bits() / 2),
        _ => return None,
    };
    let returns: Vec<Returned> = result.iter().map(|&reg| Returned { reg, vt: part }).collect();
    let callee = dag.get_target_external_symbol(env.pointer, name);
    let stack = placement.stack_bytes as u64;
    // X86's `LowerCall`: a callee-pop convention's routine removes its stack
    // arguments (`NumBytesForCalleeToPop`).
    let popped = if native.cleanup == llrm_target::calling::Cleanup::Callee { stack } else { 0 };
    let clobbers = super::dagisel_adapter::clobbered_by(env.arch, Some(native));
    let (chain, values) = lib_call(dag, env, root, callee, &places, stack, popped, &returns, &clobbers);
    Some((values, chain))
}

/// `SelectionDAG::getHasPredecessorMaxSteps`.
const MAX_STEPS: usize = 8192;

/// A result's store the routine writes to directly.
#[derive(Clone, Copy)]
pub(crate) struct FoldedStore {
    node: u32,
    address: SDValue,
    info: MemInfo,
}

/// The stores of a node's results the routine writes to directly: by result,
/// and the chain they share.
#[derive(Default)]
pub(crate) struct FoldedStores {
    node: u32,
    stores: Vec<Option<FoldedStore>>,
    chain: Option<SDValue>,
}

/// Where the routine writes a result it returns through a pointer, and the
/// store, if any, that pointer is the destination of.
#[derive(Clone, Copy)]
struct OutputPointer {
    address: SDValue,
    info: MemInfo,
    folded: Option<u32>,
}

/// `TargetLowering::expandMultipleResultFPLibCall`'s frame: a routine that
/// returns one result of a node and writes each other through a pointer
/// argument after the operands.
pub(crate) struct MultipleResultCall {
    /// The operands, then the output pointers: what the routine is called with.
    pub args: Vec<SDValue>,
    /// The chain the call goes on: the folded stores' own, else the entry.
    pub chain: SDValue,
    slots: Vec<Option<OutputPointer>>,
    node: u32,
}

impl SelectionDAG {
    /// The stores of `node`'s results (other than `returned`) the routine can
    /// write to directly, by result, and their common chain
    /// (`expandMultipleResultFPLibCall`'s `ResultStores`, `StoresInChain`).
    pub(crate) fn foldable_result_stores(
        &self,
        node: u32,
        returned: usize,
    ) -> FoldedStores {
        let results = self.node(SDValue { node, res: 0 }).values.len();
        let mut stores: Vec<Option<FoldedStore>> = vec![None; results];
        let mut in_chain: Option<SDValue> = None;
        for user in self.users_of_node_newest_first(node) {
            if self.opcode(SDValue { node: user, res: 0 }) != ISD::Store {
                continue;
            }
            let store = SDValue { node: user, res: 0 };
            let (chain, value, address) = (self.operand(store, 0), self.operand(store, 1), self.operand(store, 2));
            let NodeData::Mem(info) = self.node(store).data else { continue };
            // `isNormalStore`: not truncating.
            if value.node != node || info.mem_vt != self.value_type(value) {
                continue;
            }
            let res = usize::from(value.res);
            if res == returned || !info.is_simple() || info.space != 0 {
                continue;
            }
            if in_chain.is_some_and(|common| common != chain) {
                continue;
            }
            if info.align < self.abi_type_align(self.value_type(value)) {
                continue;
            }
            if !self.can_fold_store_into_lib_call_output_pointers(user, node) {
                continue;
            }
            stores[res] = Some(FoldedStore { node: user, address, info });
            in_chain = Some(chain);
        }
        FoldedStores { node, stores, chain: in_chain }
    }

    /// `canFoldStoreIntoLibCallOutputPointers`: the store's other operands do
    /// not lead back to `fp_node` (a cycle) or into a call sequence the call
    /// would nest in.
    fn can_fold_store_into_lib_call_output_pointers(
        &self,
        store: u32,
        fp_node: u32,
    ) -> bool {
        let mut worklist: Vec<u32> =
            self.node(SDValue { node: store, res: 0 }).ops.iter().map(|op| op.node).filter(|&n| n != fp_node).collect();
        let mut deferred = Vec::new();
        let mut visited = crate::support::hash::HashSet::default();
        while let Some(node) = worklist.pop() {
            if !visited.insert(node) {
                continue;
            }
            if visited.len() >= MAX_STEPS {
                return false;
            }
            let opcode = self.opcode(SDValue { node, res: 0 });
            if node == fp_node || opcode == ISD::CallSeqStart {
                return false;
            }
            if opcode == ISD::CallSeqEnd {
                deferred.push(node);
                continue;
            }
            worklist.extend(self.node(SDValue { node, res: 0 }).ops.iter().map(|op| op.node));
        }
        !self.has_predecessor_helper(fp_node, &mut visited, &mut deferred)
    }

    /// `SDNode::hasPredecessorHelper` without the topological pruning.
    fn has_predecessor_helper(
        &self,
        target: u32,
        visited: &mut crate::support::hash::HashSet<u32>,
        worklist: &mut Vec<u32>,
    ) -> bool {
        if visited.contains(&target) {
            return true;
        }
        while let Some(node) = worklist.pop() {
            let mut found = false;
            for op in &self.node(SDValue { node, res: 0 }).ops {
                if visited.insert(op.node) {
                    worklist.push(op.node);
                }
                found |= op.node == target;
            }
            if found || visited.len() >= MAX_STEPS {
                return true;
            }
        }
        false
    }

    /// The arguments of the call of a node with `operands` and results of
    /// `result_vts`, whose result `returned` is the routine's own. A result
    /// with a folded store is written to that store's address, the others to
    /// a stack slot.
    pub(crate) fn begin_multiple_result_call(
        &mut self,
        operands: &[SDValue],
        result_vts: &[EVT],
        returned: usize,
        folded: &FoldedStores,
    ) -> MultipleResultCall {
        let mut args = operands.to_vec();
        let slots = result_vts
            .iter()
            .enumerate()
            .map(|(at, &vt)| {
                (at != returned).then(|| {
                    let slot = match folded.stores.get(at).copied().flatten() {
                        Some(store) => {
                            OutputPointer { address: store.address, info: store.info, folded: Some(store.node) }
                        }
                        None => {
                            let bytes = vt.size_in_bits().div_ceil(8);
                            let align = bytes.next_power_of_two().min(16);
                            let (address, info) = self.stack_slot(vt, bytes.next_multiple_of(align), align);
                            OutputPointer { address, info, folded: None }
                        }
                    };
                    args.push(slot.address);
                    slot
                })
            })
            .collect();
        MultipleResultCall { args, chain: folded.chain.unwrap_or_else(|| self.entry_node()), slots, node: folded.node }
    }
}

impl MultipleResultCall {
    /// The node's results: the call's `value`, and each other loaded on the
    /// call's out `chain` by `load`. A folded store's users follow the load.
    pub(crate) fn finish(
        &self,
        dag: &mut SelectionDAG,
        value: SDValue,
        chain: SDValue,
        mut load: impl FnMut(&mut SelectionDAG, SDValue, SDValue, MemInfo) -> SDValue,
    ) -> Vec<SDValue> {
        self.slots
            .iter()
            .enumerate()
            .map(|(res, slot)| {
                let Some(slot) = slot else { return value };
                let result = SDValue { node: self.node, res: res as u8 };
                let Some(store) = slot.folded else { return load(dag, chain, slot.address, slot.info) };
                // A result nothing else reads is not loaded: the routine's
                // chain stands for the store (the pin's load is dead, and the
                // combiner drops it).
                if dag.users(result).all(|user| user == store) {
                    dag.replace_all_uses_with(SDValue { node: store, res: 0 }, chain);
                    return dag.get_poison(slot.info.mem_vt);
                }
                let loaded = load(dag, chain, slot.address, slot.info);
                dag.replace_all_uses_with(SDValue { node: store, res: 0 }, SDValue { node: loaded.node, res: 1 });
                loaded
            })
            .collect()
    }
}
