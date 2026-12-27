//! The wasm machine function the post-selection passes work on.
//!
//! DEVIATE W15: a spike-local model inside llrm-wasm, keyed to the generated
//! opcode ids and the pin's operand order (defs first). Reason: the repo has no
//! target-neutral machine function (`llrm-lir` is x86-register-shaped).
//! Exit: the neutral machine function, one post-main task for every target, no
//! later than 2026-11-20.
//!
//! # See also
//! `MachineRegisterInfo`, `WebAssemblyFunctionInfo`
//! (`WebAssemblyMachineFunctionInfo.h`).

use crate::dagisel::generated::ids::opcode as op;
use crate::dagisel::generated::instrinfo::{desc, flag};
use crate::dagisel::post_ids as post;

/// `TargetOpcode::PHI`: `PHI dst, src, block, src, block, ..`, the blocks being
/// the predecessors.
pub const PHI: u16 = u16::MAX;

/// `TargetOpcode::IMPLICIT_DEF`: `IMPLICIT_DEF dst`.
pub const IMPLICIT_DEF: u16 = u16::MAX - 1;

/// `TargetOpcode::EH_LABEL`: `EH_LABEL n`, the temporary label `.Ltmp<n>` at
/// the head of an EH pad; a block starting with one (after its phis) is the
/// pin's `isEHPad`.
pub const EH_LABEL: u16 = u16::MAX - 2;

/// `TargetOpcode::MEMBARRIER`: an empty inline-asm block. No bytes, and no
/// memory access moves across it (`hasSideEffects`); the generated table does
/// not describe it.
pub const MEMBARRIER: u16 = llrm_dagisel::generated::ids::target_opcode::MEMBARRIER;

/// A virtual register, by index.
pub type VReg = u32;

/// The register classes the target has: `I32RegClass` .. `F64RegClass`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValType {
    I32,
    I64,
    F32,
    F64,
}

impl ValType {
    /// `getLocalGetOpcode`.
    pub fn local_get(self) -> u16 {
        self.pick([op::LOCAL_GET_I32, op::LOCAL_GET_I64, op::LOCAL_GET_F32, op::LOCAL_GET_F64])
    }

    /// `getLocalSetOpcode`.
    pub fn local_set(self) -> u16 {
        self.pick([op::LOCAL_SET_I32, op::LOCAL_SET_I64, op::LOCAL_SET_F32, op::LOCAL_SET_F64])
    }

    /// `getLocalTeeOpcode`.
    pub fn local_tee(self) -> u16 {
        self.pick([post::LOCAL_TEE_I32, post::LOCAL_TEE_I64, post::LOCAL_TEE_F32, post::LOCAL_TEE_F64])
    }

    /// `getTeeOpcode`.
    pub fn tee(self) -> u16 {
        self.pick([post::TEE_I32, post::TEE_I64, post::TEE_F32, post::TEE_F64])
    }

    /// `COPY`.
    pub fn copy(self) -> u16 {
        self.pick([post::COPY_I32, post::COPY_I64, post::COPY_F32, post::COPY_F64])
    }

    /// `getDropOpcode`.
    pub fn drop(self) -> u16 {
        self.pick([post::DROP_I32, post::DROP_I64, post::DROP_F32, post::DROP_F64])
    }

    fn pick(
        self,
        ids: [u16; 4],
    ) -> u16 {
        ids[self as usize]
    }
}

/// `WebAssembly::isArgument`.
pub fn is_argument(opcode: u16) -> bool {
    [op::ARGUMENT_i32, op::ARGUMENT_i64, op::ARGUMENT_f32, op::ARGUMENT_f64].contains(&opcode)
}

/// `WebAssembly::isTee`.
pub fn is_tee(opcode: u16) -> bool {
    [post::TEE_I32, post::TEE_I64, post::TEE_F32, post::TEE_F64].contains(&opcode)
}

/// `WebAssembly::isCopy`.
pub fn is_copy(opcode: u16) -> bool {
    [post::COPY_I32, post::COPY_I64, post::COPY_F32, post::COPY_F64].contains(&opcode)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Operand {
    Def(VReg),
    Use(VReg),
    Imm(i64),
    /// A symbol and addend, by index into [`Function::symbols`].
    Sym(u32),
    /// A basic block, by its number in the IR function.
    Block(u32),
    /// A stack object, by frame index, until the frame lowering gives it an
    /// address.
    Frame(i32),
    /// The bits of an `f32` immediate.
    F32(u32),
    /// The bits of an `f64` immediate.
    F64(u64),
}

impl Operand {
    /// An operand that is no register: printed and encoded after the opcode.
    pub fn is_immediate(&self) -> bool {
        !matches!(self, Operand::Def(_) | Operand::Use(_))
    }
}

/// `WASM_MEM_ORDER_SEQ_CST`.
pub const MEM_ORDER_SEQ_CST: i64 = 0;
/// `WASM_MEM_ORDER_ACQ_REL`.
pub const MEM_ORDER_ACQ_REL: i64 = 1;

/// The one `MachineMemOperand` of a load or store: its size and alignment in
/// bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mem {
    pub size: u64,
    pub align: u64,
    /// `!MachineMemOperand::isUnordered()`: volatile, or atomic above
    /// monotonic.
    pub ordered: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inst {
    pub opcode: u16,
    pub operands: Vec<Operand>,
    pub mem: Option<Mem>,
    /// Names a scope marker (`BLOCK`, `LOOP` and their ends) while CFGStackify
    /// works; 0 for any other.
    pub tag: u32,
    /// The source line the instruction came from; 0 for none.
    pub line: u32,
}

impl Inst {
    pub fn new(
        opcode: u16,
        operands: &[Operand],
    ) -> Inst {
        Inst { opcode, operands: operands.to_vec(), mem: None, tag: 0, line: 0 }
    }

    pub fn with_mem(
        mut self,
        mem: Mem,
    ) -> Inst {
        self.mem = Some(mem);
        self
    }

    /// `MI.isTerminator()`.
    pub fn is_terminator(&self) -> bool {
        desc(self.opcode).is_some_and(|desc| desc.has(flag::TERMINATOR))
    }

    /// `MI.isBranch()`.
    pub fn is_branch(&self) -> bool {
        desc(self.opcode).is_some_and(|desc| desc.has(flag::BRANCH))
    }

    /// `MI.isBarrier()`.
    pub fn is_barrier(&self) -> bool {
        desc(self.opcode).is_some_and(|desc| desc.has(flag::BARRIER))
    }

    /// `MI.defs()`.
    pub fn defs(&self) -> impl Iterator<Item = VReg> + '_ {
        self.operands.iter().filter_map(|o| if let Operand::Def(r) = o { Some(*r) } else { None })
    }
}

/// `MRI`'s def and use lists, as counts: valid until instructions are added,
/// removed or moved.
pub struct DefUse {
    def: Vec<Option<(usize, usize)>>,
    defs: Vec<u32>,
    uses: Vec<u32>,
}

impl DefUse {
    /// `MRI.getVRegDef`: the block and index of the first definition.
    pub fn def(
        &self,
        reg: VReg,
    ) -> Option<(usize, usize)> {
        self.def[reg as usize]
    }

    pub fn def_count(
        &self,
        reg: VReg,
    ) -> usize {
        self.defs[reg as usize] as usize
    }

    pub fn use_count(
        &self,
        reg: VReg,
    ) -> usize {
        self.uses[reg as usize] as usize
    }

    /// `MRI.use_empty`: no instruction reads `reg`.
    pub fn use_empty(
        &self,
        reg: VReg,
    ) -> bool {
        self.uses[reg as usize] == 0
    }
}

#[derive(Clone, Debug, Default)]
pub struct Function {
    pub name: String,
    pub params: Vec<ValType>,
    pub results: Vec<ValType>,
    /// `MFI.getLocals()`: the types of the locals after the parameters.
    pub locals: Vec<ValType>,
    pub blocks: Vec<Vec<Inst>>,
    /// The successors of each block, by position, in the terminator's order.
    pub succs: Vec<Vec<usize>>,
    /// `MachineBasicBlock::predecessors()`: the blocks that branch to each
    /// block, in the order the pin's list holds them: the order the edges were
    /// made (`SelectAllBasicBlocks` visits the IR in reverse post-order), a
    /// later edge after the earlier ones. `BranchFolder::OptimizeBlock` takes
    /// the first suitable one. [`Function::sync_preds`] makes the list follow
    /// `succs`; an edge present in both keeps its place.
    pub preds: Vec<Vec<usize>>,
    /// The probability of each edge of `succs` as a numerator over 2^31,
    /// zero when unknown; only until `machine_sink` has read it.
    pub edge_probs: Vec<Vec<u32>>,
    /// The symbol and addend of each [`Operand::Sym`].
    pub symbols: Vec<(String, i64)>,
    /// The (name, parameters, results) of each function the code names: the
    /// signature the object file gives an undefined function.
    /// `.globl`, `.weak` or neither, and the binding in the object.
    pub binding: Binding,
    /// `.hidden`: `WASM_SYMBOL_VISIBILITY_HIDDEN` in the object.
    pub hidden: bool,
    pub callees: Vec<(String, Vec<ValType>, Vec<ValType>)>,
    /// The (name, type) of each wasm global the code names: an import of the
    /// object file.
    pub globals: Vec<(String, ValType)>,
    /// The (name, parameter) of each exception tag the code throws: an import
    /// of the object file.
    pub tags: Vec<(String, ValType)>,
    /// The (parameters, results) each `CALL_INDIRECT` names by its first
    /// immediate.
    pub signatures: Vec<(Vec<ValType>, Vec<ValType>)>,
    /// The (size, alignment) of each stack object, by frame index:
    /// `MachineFrameInfo`.
    pub frame: Vec<(u64, u64)>,
    /// `Function::hasPersonalityFn`.
    pub personality: bool,
    /// The function has `relaxed-atomics`: the assembly names every order.
    pub relaxed_atomics: bool,
    /// `MFI.hasVarSizedObjects()`: the function has a non-static alloca.
    pub has_var_sized: bool,
    /// The largest alignment past the stack's a non-static alloca asks.
    pub var_sized_align: u64,
    /// The callees that never throw (`Function::doesNotThrow`, and the
    /// libcalls `mayThrow` lists).
    pub nothrow: std::sync::Arc<llrm_support::hash::HashSet<String>>,
    /// What each callee does to memory, as `(reads, writes)`: `memory(...)`,
    /// `readnone` and `readonly` of the module's functions.
    pub callee_memory: std::sync::Arc<llrm_support::hash::HashMap<String, (bool, bool)>>,
    /// The register holding the incoming stack pointer (`SP32`), when the
    /// prologue made one.
    pub sp: Option<VReg>,
    /// `-g`: the variables whose home is a stack object.
    pub variables: Vec<Variable>,
    /// `-g`: the (metadata record, argument number) of each variable the IR
    /// says is an argument.
    pub argument_variables: Vec<(u32, u32)>,
    pub(crate) vregs: Vec<ValType>,
    stackified: Vec<bool>,
}

/// A source variable kept in a stack object.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Variable {
    /// Its record in the module's metadata.
    pub record: u32,
    /// The frame index of the object.
    pub frame: i32,
    /// Its offset from the stack pointer once the frame is lowered.
    pub disp: i64,
}

impl Function {
    pub fn new(name: &str) -> Function {
        Function { name: name.to_string(), blocks: vec![Vec::new()], ..Function::default() }
    }

    /// The block numbers of `preds` after blocks were numbered anew:
    /// `new_of(old)` is where block `old` went, `None` if it is gone. A block
    /// made since has no list until [`Function::sync_preds`].
    pub fn remap_preds(
        &mut self,
        new_len: usize,
        new_of: impl Fn(usize) -> Option<usize>,
    ) {
        let mut remapped = vec![Vec::new(); new_len];
        for (old, list) in std::mem::take(&mut self.preds).into_iter().enumerate() {
            if let Some(new) = new_of(old) {
                remapped[new] = list.into_iter().filter_map(&new_of).collect();
            }
        }
        self.preds = remapped;
    }

    /// A new block at `at` with its successors and their edge probabilities
    /// (a numerator over 2^31, 0 unknown), `edge_probs` kept beside `blocks`
    /// unless the passes cleared it. The caller renumbers what names a block.
    pub fn insert_block(
        &mut self,
        at: usize,
        insts: Vec<Inst>,
        succs: Vec<usize>,
        probs: Vec<u32>,
    ) {
        if !self.edge_probs.is_empty() {
            self.edge_probs.insert(at, probs);
        }
        self.blocks.insert(at, insts);
        self.succs.insert(at, succs);
    }

    /// `preds` follows `succs`: an edge gone leaves the list, an edge made
    /// since goes at its end (`addSuccessor` appends), in the order of its
    /// source block; the rest keep their places.
    pub fn sync_preds(&mut self) {
        let blocks = self.blocks.len();
        self.preds.resize_with(blocks, Vec::new);
        let mut wanted: Vec<Vec<usize>> = vec![Vec::new(); blocks];
        for (from, to) in self.succs.iter().enumerate() {
            for &to in to {
                wanted[to].push(from);
            }
        }
        for (list, mut rest) in self.preds.iter_mut().zip(wanted) {
            list.retain(|from| match rest.iter().position(|wanted| wanted == from) {
                Some(at) => {
                    rest.remove(at);
                    true
                }
                None => false,
            });
            list.extend(rest);
        }
    }

    /// The blocks in the order `order` gives (`order[new] = old`):
    /// `MachineFunction::RenumberBlocks` after the layout changed. Block
    /// operands and successors follow.
    pub fn apply_order(
        &mut self,
        order: &[usize],
    ) {
        let mut new_of = vec![usize::MAX; self.blocks.len()];
        for (new, &old) in order.iter().enumerate() {
            new_of[old] = new;
        }
        let mut blocks = std::mem::take(&mut self.blocks).into_iter().map(Some).collect::<Vec<_>>();
        let mut succs = std::mem::take(&mut self.succs).into_iter().map(Some).collect::<Vec<_>>();
        self.blocks = order.iter().map(|&old| blocks[old].take().expect("a block once")).collect();
        self.succs = order
            .iter()
            .map(|&old| succs[old].take().expect("a block once").into_iter().map(|to| new_of[to]).collect())
            .collect();
        self.remap_preds(order.len(), |old| Some(new_of[old]).filter(|&new| new != usize::MAX));
        // An edge's probability stays with its block (a block left out takes
        // its row along; an `edge_probs` the passes cleared stays empty).
        if self.edge_probs.len() == new_of.len() {
            let mut probs = std::mem::take(&mut self.edge_probs).into_iter().map(Some).collect::<Vec<_>>();
            self.edge_probs = order.iter().map(|&old| probs[old].take().expect("a block once")).collect();
        }
        for operand in self.blocks.iter_mut().flatten().flat_map(|inst| inst.operands.iter_mut()) {
            if let Operand::Block(block) = operand {
                if let Some(&new) = new_of.get(*block as usize) {
                    *block = new as u32;
                }
            }
        }
    }

    /// `MachineBasicBlock::isEHPad`: the block starts with an `EH_LABEL`.
    pub fn is_eh_pad(
        &self,
        block: usize,
    ) -> bool {
        self.blocks[block].iter().find(|inst| inst.opcode != PHI).is_some_and(|inst| inst.opcode == EH_LABEL)
    }

    /// The index of `name + offset` in [`Function::symbols`].
    pub fn symbol(
        &mut self,
        name: &str,
        offset: i64,
    ) -> u32 {
        let at = self
            .symbols
            .iter()
            .position(|(n, o)| n == name && *o == offset)
            .unwrap_or_else(
                || {
                    self.symbols.push((name.to_string(), offset));
                    self.symbols.len() - 1
                },
            );
        at as u32
    }

    /// `MRI.createVirtualRegister`.
    pub fn new_vreg(
        &mut self,
        ty: ValType,
    ) -> VReg {
        self.vregs.push(ty);
        self.stackified.push(false);
        (self.vregs.len() - 1) as VReg
    }

    pub fn num_vregs(&self) -> usize {
        self.vregs.len()
    }

    /// `MRI.getRegClass`.
    /// How many virtual registers the function has.
    pub fn vreg_count(&self) -> usize {
        self.vregs.len()
    }

    pub fn vreg_type(
        &self,
        reg: VReg,
    ) -> ValType {
        self.vregs[reg as usize]
    }

    /// `MFI.stackifyVReg`.
    pub fn stackify(
        &mut self,
        reg: VReg,
    ) {
        self.stackified[reg as usize] = true;
    }

    /// `MFI.unstackifyVReg`.
    pub fn unstackify(
        &mut self,
        reg: VReg,
    ) {
        self.stackified[reg as usize] = false;
    }

    /// `MFI.isVRegStackified`.
    pub fn is_stackified(
        &self,
        reg: VReg,
    ) -> bool {
        self.stackified[reg as usize]
    }

    /// The definitions and uses of every register, in one pass over the
    /// function.
    pub fn def_use(&self) -> DefUse {
        let n = self.vregs.len();
        let mut index = DefUse { def: vec![None; n], defs: vec![0; n], uses: vec![0; n] };
        for (b, insts) in self.blocks.iter().enumerate() {
            for (i, inst) in insts.iter().enumerate() {
                for operand in &inst.operands {
                    match *operand {
                        Operand::Def(r) => {
                            index.defs[r as usize] += 1;
                            index.def[r as usize].get_or_insert((b, i));
                        }
                        Operand::Use(r) => index.uses[r as usize] += 1,
                        _ => {}
                    }
                }
            }
        }
        index
    }

    /// `MRI.replaceRegWith`: every use and def of `from` names `to`.
    pub fn replace_reg_with(
        &mut self,
        from: VReg,
        to: VReg,
    ) {
        for operand in self.blocks.iter_mut().flatten().flat_map(|i| i.operands.iter_mut()) {
            match operand {
                Operand::Def(r) | Operand::Use(r) if *r == from => *r = to,
                _ => {}
            }
        }
    }
}

/// How the assembler and the object file bind a symbol
/// (`GlobalValue::isWeakForLinker`, `hasLocalLinkage`): `.globl` and global,
/// `.weak` and weak, internal or private and local.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Binding {
    #[default]
    Global,
    Weak,
    Local,
}

impl Binding {
    /// `weak`, `weak_odr`, `linkonce`, `linkonce_odr`, `common` and
    /// `extern_weak` are weak for the linker.
    pub fn of(linkage: llrm_mir::module::Linkage) -> Binding {
        use llrm_mir::module::Linkage as L;
        match linkage {
            L::Internal | L::Private => Binding::Local,
            L::Weak | L::WeakOdr | L::LinkOnce | L::LinkOnceOdr | L::Common | L::ExternWeak => Binding::Weak,
            L::External | L::AvailableExternally | L::Appending => Binding::Global,
        }
    }
}

#[cfg(test)]
mod preds_tests {
    use super::*;

    fn with_succs(succs: Vec<Vec<usize>>) -> Function {
        Function { blocks: vec![Vec::new(); succs.len()], succs, ..Function::default() }
    }

    /// An edge that stays keeps its place; one gone leaves; one made goes last.
    #[test]
    fn sync_preds_keeps_the_order_of_the_edges_that_stay() {
        let mut f = with_succs(vec![vec![2], vec![2], vec![], vec![]]);
        f.preds = vec![vec![], vec![], vec![1, 0], vec![]];
        f.succs[0] = vec![3];
        f.succs[3] = vec![2];
        f.sync_preds();
        assert_eq!(f.preds, [vec![], vec![], vec![1, 3], vec![0]]);
    }

    /// Without a list (a hand-built function) the order is the block numbers'.
    #[test]
    fn sync_preds_orders_edges_made_since_by_block_number() {
        let mut f = with_succs(vec![vec![2], vec![2], vec![]]);
        f.sync_preds();
        assert_eq!(f.preds[2], [0, 1]);
    }

    /// Blocks numbered anew take their lists along; a gone block leaves its
    /// edges.
    #[test]
    fn apply_order_carries_the_predecessor_lists() {
        let mut f = with_succs(vec![vec![1, 3], vec![3], vec![3], vec![]]);
        f.preds = vec![vec![], vec![0], vec![], vec![2, 1, 0]];
        // Block 2 is gone; 3 and 1 swap places.
        f.apply_order(&[0, 3, 1]);
        assert_eq!(f.preds, [vec![], vec![2, 0], vec![0]]);
    }

    /// A block inserted shifts the numbers after it.
    #[test]
    fn remap_preds_shifts_the_blocks_after_an_insertion() {
        let mut f = with_succs(vec![vec![1], vec![], vec![]]);
        f.preds = vec![vec![], vec![0], vec![1, 0]];
        f.remap_preds(4, |old| Some(if old >= 1 { old + 1 } else { old }));
        assert_eq!(f.preds, [vec![], vec![], vec![0], vec![2, 0]]);
    }
}

#[cfg(test)]
mod apply_order_tests {
    use super::*;

    /// `fix_br_table_defaults` dropped two blocks and left `edge_probs` as it
    /// was: every later block read another block's probabilities, and
    /// `MachineSink` took a 2^31 row (one edge) for a two-way branch, so its
    /// "unlikely edge" test failed and `CONST 1` stayed out of the split edge
    /// (tail_calls -Os, one block and two instructions over the pin).
    #[test]
    fn the_probabilities_of_an_edge_follow_its_block() {
        let mut f = Function::default();
        f.blocks = vec![Vec::new(); 4];
        f.succs = vec![vec![2, 3], vec![3], vec![3], vec![]];
        f.edge_probs = vec![vec![1 << 30, 1 << 30], vec![1 << 31], vec![1 << 31], vec![]];
        // Block 1 is dropped: block 2 and 3 move up.
        f.apply_order(&[0, 2, 3]);
        assert_eq!(f.edge_probs, [vec![1 << 30, 1 << 30], vec![1 << 31], vec![]]);
        assert_eq!(f.succs[0], [1, 2]);
    }
}
