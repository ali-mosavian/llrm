//! LLVM's `MachineCopyPropagation` on arm64: the shared walks
//! ([`llrm_codegen::backend::mcp`]) over a block of [`Op`]s after allocation
//! and over the laid-out [`Lowered`] blocks after tail duplication.
//!
//! # How it works
//! A register is one unit: `x0`-`x30` are units 0-30, `v0`-`v31` units 32-63
//! (a `w` view is its `x` register). Register 31 (`sp`/`xzr`) has no unit and
//! is never renamed into. A copy is a 64-bit `mov` (`orr xd, xzr, xs`, or an
//! `Op::Copy`); an `fmov d` copy is only ever dropped as a repeat. A copy of
//! itself is dropped first, as the pin's `VirtRegRewriter` does.
//!
//! ```text
//!   mov x19, x0        mov x19, x0
//!   mov x0, x19   ->   (gone)
//!
//!   mov x9, x0         (gone: x9 is written before it is read)
//!   ldrb w9, [x9]  ->  ldrb w9, [x0]
//! ```
//!
//! A call writes what IPRA knows its callee writes, else the caller-saved
//! registers; a return reads the returned and callee-saved registers; an
//! indirect branch or a tail call reads every register.
//!
//! # Runs
//! After allocation, before `PostRaSink` (`addOptimizedRegAlloc`); and after
//! tail duplication on the laid-out blocks (`addMachineLateOptimization`).
//!
//! # See also
//! LLVM's `MachineCopyPropagation`
//! ([MachineCopyPropagation.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/CodeGen/MachineCopyPropagation.cpp)).
//!
//! DEVIATE: copies naming `x29` or `x30` are not tracked, nor, after
//! allocation, `x16`/`x17` (the pin tracks all but reserved registers):
//! frame lowering writes `x16`/`x17` behind an `Op`'s back, `x29` is the frame
//! pointer, `x30` the link.

use llrm_codegen::backend::mcp::{self, Copy, Kind, Mask, Operand, Side};
use rustc_hash::FxHashMap as HashMap;

use crate::frame::Lowered;
use crate::mc::inst::{Addr, Gpr, Inst, Logic, Memory, Shift, Target, Vreg, Width};
use crate::mc::visit::{Reg, RegRef, Role};
use crate::mfunc::{Callee, MFunc, Op};

/// Every unit.
const ALL: Mask = (1 << 64) - 1;

/// What a call may read: `x0`-`x8` and `v0`-`v7`.
const ARGUMENTS: Mask = 0x1ff | 0xff << 32;

/// What a call leaves: `x19`-`x28` and the low halves of `v8`-`v15`.
const CALLEE_SAVED: Mask = 0x3ff << 19 | 0xff << 40;

/// What a call may write: `x0`-`x18`, `x30`, `v0`-`v7`, `v16`-`v31`.
const CALLER_SAVED: Mask = 0x7ffff | 1 << 30 | 0xff << 32 | 0xffff << 48;

fn unit(register: Reg) -> Option<usize> {
    match register {
        Reg::Gpr(Gpr(n)) if n < 31 => Some(n as usize),
        Reg::Fpr(Vreg(n)) if n < 32 => Some(32 + n as usize),
        _ => None,
    }
}

fn register_of(unit: usize) -> Reg {
    if unit < 32 { Reg::Gpr(Gpr(unit as u32)) } else { Reg::Fpr(Vreg(unit as u32 - 32)) }
}

/// The units of `registers`; None when one is virtual.
fn mask_of<'a>(registers: impl IntoIterator<Item = &'a Reg>) -> Option<Mask> {
    let mut mask = 0;
    for register in registers {
        if register.is_virtual() {
            return None;
        }
        mask |= unit(*register).map_or(0, |unit| 1 << unit);
    }
    Some(mask)
}

/// What a call to `name` (None: through a register) writes.
fn call_writes(name: Option<&str>) -> Mask {
    let Some(written) = name.and_then(crate::ipra::known) else {
        return CALLER_SAVED;
    };
    let mut mask = 1 << 30;
    for n in 0..32u32 {
        if n < 31 && written.contains(&crate::lir_view::id(crate::lir_view::Class::Gpr, n)) {
            mask |= 1 << n;
        }
        if written.contains(&crate::lir_view::id(crate::lir_view::Class::Fpr, n)) {
            mask |= 1 << (32 + n);
        }
    }
    mask
}

/// The defs and uses of `inst` as units.
fn plain_masks(inst: &Inst) -> Option<(Mask, Mask)> {
    let (defs, uses) = inst.defs_and_uses();
    Some((mask_of(&uses)?, mask_of(&defs)?))
}

/// What `inst` reads and writes; `exits` is what a return reads.
fn inst_masks(
    inst: &Inst,
    exits: Mask,
) -> Option<(Mask, Mask)> {
    match inst {
        Inst::Label(_) | Inst::Word { .. } | Inst::Svc { .. } => None,
        Inst::Branch { link: true, target } => {
            let name = match target {
                Target::Symbol { name, .. } => Some(name.as_str()),
                _ => None,
            };
            Some((ARGUMENTS, call_writes(name)))
        }
        Inst::BranchReg { link: true, rn } => Some((ARGUMENTS | mask_of(&[Reg::Gpr(*rn)])?, call_writes(None))),
        Inst::Branch { link: false, target: Target::Symbol { .. } } | Inst::BranchReg { link: false, .. } => {
            Some((ALL, 0))
        }
        Inst::Ret { rn } => Some((exits | CALLEE_SAVED | mask_of(&[Reg::Gpr(*rn)])?, 0)),
        _ => plain_masks(inst),
    }
}

/// Never rewritten: what names registers it does not list, or must keep them.
fn inst_opaque(inst: &Inst) -> bool {
    matches!(
        inst,
        Inst::Atomic { .. }
            | Inst::Word { .. }
            | Inst::Svc { .. }
            | Inst::Label(_)
            | Inst::Cfi(_)
            | Inst::Mark(_)
            | Inst::Branch { .. }
            | Inst::BranchReg { .. }
            | Inst::Ret { .. }
            | Inst::VectorLoadStructure { .. }
            | Inst::VectorStoreStructure { .. }
    )
}

/// `orr xd, xzr, xs`: a 64-bit copy.
fn inst_copy(inst: &Inst) -> Option<(Reg, Reg)> {
    match inst {
        Inst::LogicShifted {
            op: Logic::Orr,
            invert: false,
            width: Width::X,
            rd,
            rn,
            rm,
            shift: Shift::Lsl,
            amount: 0,
        } if *rn == Gpr::R31 => Some((Reg::Gpr(*rd), Reg::Gpr(*rm))),
        _ => None,
    }
}

/// An encoding the architecture defines: a written-back base is not also
/// moved, and a pair loads two registers.
fn inst_valid(inst: &Inst) -> bool {
    let gpr = |mem: &Memory| match mem {
        Memory::Int { reg, .. } => Some(*reg),
        Memory::Fp { .. } => None,
    };
    let base = |addr: &Addr| match addr {
        Addr::Pre { base, .. } | Addr::Post { base, .. } => Some(*base),
        _ => None,
    };
    match inst {
        Inst::Load { mem, addr, .. } | Inst::Store { mem, addr, .. } => {
            base(addr).is_none_or(|base| gpr(mem) != Some(base))
        }
        Inst::LoadPair { first, second, addr } | Inst::StorePair { first, second, addr } => {
            let pair = matches!(inst, Inst::StorePair { .. }) || first != second;
            pair && base(addr).is_none_or(|base| gpr(first) != Some(base) && gpr(second) != Some(base))
        }
        _ => true,
    }
}

/// An instruction of a block the walks rewrite: an [`Inst`] of a laid-out
/// block, or an [`Op`] after allocation.
trait Item: Clone + PartialEq {
    /// Units never the end of a copy.
    const RESERVED: Mask;

    fn visit(
        &mut self,
        f: &mut dyn FnMut(RegRef<'_>, Role),
    );
    fn masks(
        &self,
        exits: Mask,
    ) -> Option<(Mask, Mask)>;
    /// `(dst, src, repeat_only)`.
    fn copy(&self) -> Option<(Reg, Reg, bool)>;
    fn opaque(&self) -> bool;
    fn valid(&self) -> bool;
    /// An `indirectbr` (`br` that links nothing): the register it reads. Where
    /// its targets are known it reads only that; they carry the rest.
    fn goto_reads(&self) -> Option<Mask> {
        None
    }
}

impl Item for Inst {
    const RESERVED: Mask = 1 << 29 | 1 << 30;

    fn visit(
        &mut self,
        f: &mut dyn FnMut(RegRef<'_>, Role),
    ) {
        Inst::visit(self, f);
    }

    fn masks(
        &self,
        exits: Mask,
    ) -> Option<(Mask, Mask)> {
        inst_masks(self, exits)
    }

    fn copy(&self) -> Option<(Reg, Reg, bool)> {
        inst_copy(self).map(|(dst, src)| (dst, src, false))
    }

    fn opaque(&self) -> bool {
        inst_opaque(self)
    }

    fn valid(&self) -> bool {
        inst_valid(self)
    }

    fn goto_reads(&self) -> Option<Mask> {
        match self {
            Inst::BranchReg { link: false, rn } => mask_of(&[Reg::Gpr(*rn)]),
            _ => None,
        }
    }
}

impl Item for Op {
    const RESERVED: Mask = 1 << 16 | 1 << 17 | 1 << 29 | 1 << 30;

    fn visit(
        &mut self,
        f: &mut dyn FnMut(RegRef<'_>, Role),
    ) {
        Op::visit(self, f);
    }

    fn masks(
        &self,
        exits: Mask,
    ) -> Option<(Mask, Mask)> {
        match self {
            Op::I(inst) => inst_masks(inst, exits),
            Op::Call { callee, uses, defs, .. } => {
                let (name, through) = match callee {
                    Callee::Symbol(name) => (Some(name.as_str()), None),
                    Callee::Register(register) => (None, Some(Reg::Gpr(*register))),
                };
                Some((mask_of(uses.iter().chain(&through))?, mask_of(defs)? | call_writes(name)))
            }
            Op::Return { uses, tail } => {
                let through = match tail {
                    Some(Callee::Register(register)) => Some(Reg::Gpr(*register)),
                    _ => None,
                };
                Some((mask_of(uses.iter().chain(&through))? | CALLEE_SAVED, 0))
            }
            Op::Phi { .. } => None,
            _ => {
                let (defs, uses) = self.defs_and_uses();
                Some((mask_of(&uses)?, mask_of(&defs)?))
            }
        }
    }

    fn copy(&self) -> Option<(Reg, Reg, bool)> {
        match self {
            Op::Copy { dst: dst @ Reg::Gpr(_), src: src @ Reg::Gpr(_) } => Some((*dst, *src, false)),
            Op::Copy { dst: dst @ Reg::Fpr(_), src: src @ Reg::Fpr(_) } => Some((*dst, *src, true)),
            Op::I(inst) => inst.copy(),
            _ => None,
        }
    }

    fn opaque(&self) -> bool {
        match self {
            Op::I(inst) => inst_opaque(inst),
            Op::Copy { .. } | Op::Imm { .. } | Op::FrameAddress { .. } => false,
            _ => true,
        }
    }

    fn valid(&self) -> bool {
        match self {
            Op::I(inst) => inst_valid(inst),
            _ => true,
        }
    }
}

/// One block as [`mcp`] walks it: an erased instruction is None until the
/// walks end.
struct Arm64Block<I> {
    items: Vec<Option<I>>,
    /// What a return reads.
    exits: Mask,
    /// The block ends in an `indirectbr` whose targets are known.
    known_goto: bool,
}

/// What `item` reads and writes; an `indirectbr` with known targets reads its
/// register alone (the pin's `BR` names no other use).
fn item_masks<I: Item>(
    item: &I,
    exits: Mask,
    known_goto: bool,
) -> Option<(Mask, Mask)> {
    match item.goto_reads().filter(|_| known_goto) {
        Some(reads) => Some((reads, 0)),
        None => item.masks(exits),
    }
}

impl<I: Item> mcp::Block for Arm64Block<I> {
    type Insn = I;
    type Live = Mask;
    /// The operand's place in `visit` order.
    type Place = usize;
    type Reg = Reg;

    fn len(&self) -> usize {
        self.items.len()
    }

    fn copy_of(
        &self,
        at: usize,
    ) -> Option<Copy> {
        let (dst, src, repeat_only) = self.items[at].as_ref()?.copy()?;
        let (dst, src) = (unit(dst)?, unit(src)?);
        (dst != src && (1 << dst | 1 << src) & I::RESERVED == 0).then(|| Copy::new(vec![(dst, src)], repeat_only))
    }

    fn masks(
        &self,
        at: usize,
    ) -> Option<(Mask, Mask)> {
        self.items[at].as_ref().map_or(Some((0, 0)), |item| item_masks(item, self.exits, self.known_goto))
    }

    fn opaque(
        &self,
        at: usize,
    ) -> bool {
        self.items[at].as_ref().is_none_or(I::opaque)
    }

    fn insn(
        &self,
        at: usize,
    ) -> Option<I> {
        self.items[at].clone()
    }

    /// The general registers: a vector register is renamed nowhere, as its
    /// views differ in width.
    fn operands(
        &self,
        insn: &I,
    ) -> Vec<Operand<usize, Reg>> {
        let mut out = Vec::new();
        let mut place = 0;
        insn.clone().visit(&mut |register, role| {
            if let RegRef::Gpr(gpr) = register {
                let kind = match role {
                    Role::Use => Kind::Read,
                    Role::Def => Kind::Write,
                    Role::UseDef => Kind::Tied,
                };
                out.push(Operand { place, reg: Reg::Gpr(*gpr), kind });
            }
            place += 1;
        });
        out
    }

    fn units(
        &self,
        reg: Reg,
    ) -> Option<Mask> {
        unit(reg).map(|unit| 1 << unit)
    }

    fn register_for(
        &self,
        mask: Mask,
    ) -> Option<Reg> {
        (mask.count_ones() == 1).then(|| register_of(mask.trailing_zeros() as usize))
    }

    fn renamed(
        &self,
        insn: &I,
        places: &[usize],
        from: Reg,
        to: Reg,
        side: Side,
    ) -> Option<I> {
        let (Reg::Gpr(from), Reg::Gpr(to)) = (from, to) else {
            return None;
        };
        if insn.opaque() || to.0 >= 31 {
            return None;
        }
        let mut out = insn.clone();
        let (mut place, mut clash) = (0, false);
        out.visit(&mut |register, role| {
            if let RegRef::Gpr(gpr) = register {
                if places.contains(&place) && *gpr == from {
                    *gpr = to;
                } else if *gpr == to && role.writes() {
                    clash = true;
                }
            }
            place += 1;
        });
        // `hasOverlappingMultipleDef`: the new definition is written twice.
        if side != Side::Read && clash {
            return None;
        }
        let identity = out.copy().is_some_and(|(dst, src, _)| dst == src);
        (!identity && out.valid()).then_some(out)
    }

    fn put(
        &mut self,
        at: usize,
        insn: I,
    ) {
        self.items[at] = Some(insn);
    }

    fn erase(
        &mut self,
        at: usize,
    ) {
        self.items[at] = None;
    }

    fn live_before(
        &self,
        at: usize,
        live: &Mask,
    ) -> Mask {
        self.masks(at).map_or(ALL, |(reads, writes)| live & !writes | reads)
    }

    fn live_has(
        &self,
        live: &Mask,
        mask: Mask,
    ) -> bool {
        live & mask != 0
    }

    fn live_units(
        &self,
        live: &Mask,
    ) -> Mask {
        *live
    }

    fn live_moved(
        &self,
        live: &Mask,
        from: Mask,
        to: Mask,
    ) -> Mask {
        live & !from | to
    }
}

/// What is live out of each block: `successors` per block, None where they
/// are not known (everything is live then).
fn live_outs<I: Item>(
    blocks: &[Vec<I>],
    successors: &[Option<Vec<usize>>],
    exits: Mask,
    known_gotos: &[bool],
) -> Vec<Mask> {
    let masks: Vec<Vec<Option<(Mask, Mask)>>> = blocks
        .iter()
        .zip(known_gotos)
        .map(|(items, &known)| items.iter().map(|item| item_masks(item, exits, known)).collect())
        .collect();
    let mut live_in = vec![0 as Mask; blocks.len()];
    let out_of = |live_in: &[Mask], at: usize| {
        successors[at].as_ref().map_or(ALL, |next| next.iter().fold(0, |all, &one| all | live_in[one]))
    };
    let mut changed = true;
    while changed {
        changed = false;
        for at in (0..blocks.len()).rev() {
            let now = masks[at]
                .iter()
                .rev()
                .fold(out_of(&live_in, at), |live, one| one.map_or(ALL, |(reads, writes)| live & !writes | reads));
            if now != live_in[at] {
                live_in[at] = now;
                changed = true;
            }
        }
    }
    (0..blocks.len()).map(|at| out_of(&live_in, at)).collect()
}

/// Both walks over one block; the block as rewritten (None: erased), when
/// anything changed.
fn walk<I: Item>(
    items: &[I],
    exits: Mask,
    live_out: Mask,
    known_goto: bool,
) -> Option<Vec<Option<I>>> {
    let mut block = Arm64Block { items: items.iter().cloned().map(Some).collect(), exits, known_goto };
    let copies: Vec<Option<Copy>> = (0..items.len()).map(|at| mcp::Block::copy_of(&block, at)).collect();
    if copies.iter().all(Option::is_none) {
        return None;
    }
    mcp::propagate(&mut block, copies, live_out).then_some(block.items)
}

/// After allocation, on `function`'s blocks.
pub fn run(function: &mut MFunc) {
    for block in &mut function.blocks {
        block.ops.retain(|op| !matches!(op, Op::Copy { dst, src } if dst == src));
    }
    let count = function.blocks.len();
    let labels: HashMap<&str, usize> =
        function.blocks.iter().enumerate().map(|(at, block)| (block.label.as_str(), at)).collect();
    let successors: Vec<Option<Vec<usize>>> = (0..count)
        .map(|at| {
            let block = &function.blocks[at];
            let open = crate::mfunc::falls_through(block) && at + 1 == count;
            (!open).then(|| crate::mfunc::successors_of(block, at, count, &labels))
        })
        .collect();
    let blocks: Vec<Vec<Op>> = function.blocks.iter().map(|block| block.ops.to_vec()).collect();
    let live = live_outs(&blocks, &successors, 0, &vec![false; blocks.len()]);
    for (block, (ops, live_out)) in function.blocks.iter_mut().zip(blocks.iter().zip(live)) {
        let Some(rewritten) = walk(ops, 0, live_out, false) else { continue };
        for (at, item) in rewritten.iter().enumerate() {
            if let Some(op) = item
                && *op != block.ops[at]
            {
                *block.ops.op_mut(at) = op.clone();
            }
        }
        for at in (0..rewritten.len()).rev() {
            if rewritten[at].is_none() {
                block.ops.remove(at);
            }
        }
    }
}

/// After tail duplication, on the laid-out blocks; `exits` are the registers
/// the function returns, `gotos` each `indirectbr` block's targets.
pub fn run_lowered(
    blocks: &mut [Lowered],
    exits: &[Reg],
    gotos: &llrm_support::hash::HashMap<String, Vec<String>>,
) {
    for block in blocks.iter_mut() {
        let keep: Vec<bool> =
            block.insts.iter().map(|inst| inst_copy(inst).is_none_or(|(dst, src)| dst != src)).collect();
        let mut kept = keep.iter();
        block.insts.retain(|_| *kept.next().expect("one flag each"));
        let mut kept = keep.iter();
        block.locs.retain(|_| *kept.next().expect("one flag each"));
    }
    let exits = mask_of(exits).unwrap_or(ALL);
    let labels: HashMap<&str, usize> =
        blocks.iter().enumerate().map(|(at, block)| (block.label.as_str(), at)).collect();
    let successors: Vec<Option<Vec<usize>>> = (0..blocks.len())
        .map(|at| {
            let insts = &blocks[at].insts;
            if let Some(targets) = gotos.get(&blocks[at].label)
                && matches!(insts.last(), Some(Inst::BranchReg { link: false, .. }))
            {
                return targets.iter().map(|label| labels.get(label.as_str()).copied()).collect();
            }
            let mut out = Vec::new();
            for label in insts.iter().filter_map(crate::layout::label_of) {
                out.push(*labels.get(label)?);
            }
            let ends = matches!(
                insts.last(),
                Some(
                    Inst::Branch { link: false, .. }
                        | Inst::Ret { .. }
                        | Inst::BranchReg { link: false, .. }
                        | Inst::Brk { .. }
                )
            );
            if !ends {
                if at + 1 == blocks.len() {
                    return None;
                }
                out.push(at + 1);
            }
            Some(out)
        })
        .collect();
    let insts: Vec<Vec<Inst>> = blocks.iter().map(|block| block.insts.clone()).collect();
    let known: Vec<bool> = blocks
        .iter()
        .map(|block| {
            gotos.contains_key(&block.label) && matches!(block.insts.last(), Some(Inst::BranchReg { link: false, .. }))
        })
        .collect();
    let live = live_outs(&insts, &successors, exits, &known);
    for ((block, (items, live_out)), &known) in blocks.iter_mut().zip(insts.iter().zip(live)).zip(&known) {
        let Some(rewritten) = walk(items, exits, live_out, known) else { continue };
        let locs = std::mem::take(&mut block.locs);
        (block.insts, block.locs) =
            rewritten.into_iter().zip(locs).filter_map(|(inst, loc)| Some((inst?, loc))).unzip();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mc::inst::{AddSub, Gpr, Inst, Shift, Width};
    use crate::mfunc::MBlock;

    fn compare(
        rn: u32,
        rm: u32,
    ) -> Op {
        Op::I(Inst::AddSubShifted {
            op: AddSub { subtract: true, set_flags: true },
            width: Width::W,
            rd: Gpr(31),
            rn: Gpr(rn),
            rm: Gpr(rm),
            shift: Shift::Lsl,
            amount: 0,
        })
    }

    fn run_on(ops: Vec<Op>) -> Vec<Op> {
        let mut function = MFunc::new("f");
        function.blocks.push(MBlock { label: "entry".into(), ops: ops.into() });
        run(&mut function);
        function.blocks[0].ops.iter().cloned().collect()
    }

    /// `mov x20, x2; cmp w1, w20` read the copy: a callee-saved register made
    /// before an early exit, which kept the frame before it too (quicksort
    /// -O2: 119,846 instructions against 117,375).
    #[test]
    fn a_read_of_a_copys_destination_reads_its_source() {
        let copy = Op::Copy { dst: Reg::Gpr(Gpr(20)), src: Reg::Gpr(Gpr(2)) };
        assert_eq!(run_on(vec![copy.clone(), compare(1, 20)]), vec![copy, compare(1, 2)]);
    }

    #[test]
    fn a_read_after_the_source_is_written_keeps_the_destination() {
        let copy = Op::Copy { dst: Reg::Gpr(Gpr(20)), src: Reg::Gpr(Gpr(2)) };
        let ops = vec![copy, compare(2, 2), Op::Imm { dst: Gpr(2), bits: 32, value: 7 }, compare(1, 20)];
        assert_eq!(run_on(ops.clone())[3], compare(1, 20));
    }

    /// `mov x19, x0; mov x0, x19` forwarded is `mov x0, x0`: a copy onto
    /// itself, which stayed (recpow -O1: 72,077 instructions against 70,306).
    #[test]
    fn a_copy_that_forwarding_made_onto_itself_is_dropped() {
        let save = Op::Copy { dst: Reg::Gpr(Gpr(19)), src: Reg::Gpr(Gpr(0)) };
        let back = Op::Copy { dst: Reg::Gpr(Gpr(0)), src: Reg::Gpr(Gpr(19)) };
        assert_eq!(run_on(vec![save.clone(), back]), vec![save]);
    }

    fn mov(
        dst: u32,
        src: u32,
    ) -> Inst {
        Inst::LogicShifted {
            op: Logic::Orr,
            invert: false,
            width: Width::X,
            rd: Gpr(dst),
            rn: Gpr(31),
            rm: Gpr(src),
            shift: Shift::Lsl,
            amount: 0,
        }
    }

    fn add(
        rd: u32,
        rn: u32,
    ) -> Inst {
        Inst::AddSubImm {
            op: AddSub { subtract: false, set_flags: false },
            width: Width::X,
            rd: Gpr(rd),
            rn: Gpr(rn),
            imm12: 1,
            shift12: false,
        }
    }

    fn after(insts: Vec<Inst>) -> Vec<Inst> {
        let locs = vec![None; insts.len()];
        let mut blocks = vec![Lowered { label: "f".into(), insts, locs }];
        run_lowered(&mut blocks, &[], &Default::default());
        blocks.remove(0).insts
    }

    /// A dispatch copied into a handler kept `mov x20, x25 ... mov x25, x20`:
    /// the carried value moved to a second register and straight back
    /// (arm64 QB `exec_loop` -Os: one wasted instruction per dispatched
    /// op).
    #[test]
    fn a_copy_back_onto_the_register_it_was_copied_from_goes() {
        let ret = Inst::Ret { rn: Gpr(30) };
        assert_eq!(after(vec![mov(20, 25), add(9, 23), mov(25, 20), ret.clone()]), vec![mov(20, 25), add(9, 23), ret]);
    }

    /// The dispatch copy of QB's arm64 `exec_loop`: the two carried-value
    /// copies, the table lookup and the `br`. The bounce back is the only
    /// instruction clang does not have (5 instructions, as its copy).
    #[test]
    fn a_dispatch_copy_keeps_its_carried_copies_and_loses_the_bounce_back() {
        let branch = Inst::BranchReg { link: false, rn: Gpr(9) };
        let copy = vec![mov(20, 25), mov(23, 9), add(9, 9), add(9, 26), mov(25, 20), branch.clone()];
        assert_eq!(after(copy), vec![mov(20, 25), mov(23, 9), add(9, 9), add(9, 26), branch]);
    }

    /// A computed goto copied into a handler: `add x9, x22, #1 ... mov x22, x9;
    /// br`. The `br` was taken to read every register, so x9 never died at the
    /// copy and it stayed (QB arm64 `exec_loop` -O1: 83 copies, no
    /// pre-indexed `ldrb`, single +18.5% instructions). Its targets carry
    /// what is live, as the pin's `BR` reads only its register.
    #[test]
    fn a_computed_gotos_copy_back_folds_into_the_producer() {
        let branch = Inst::BranchReg { link: false, rn: Gpr(10) };
        let insts = vec![add(9, 22), add(10, 9), mov(22, 9), branch.clone()];
        let mut blocks = vec![Lowered { label: "f".into(), locs: vec![None; insts.len()], insts }];
        let gotos: llrm_support::hash::HashMap<String, Vec<String>> =
            [("f".to_string(), Vec::new())].into_iter().collect();
        run_lowered(&mut blocks, &[Reg::Gpr(Gpr(0))], &gotos);
        let got = blocks.remove(0).insts;
        assert_eq!(got, vec![add(22, 22), add(10, 22), branch]);
    }

    #[test]
    fn a_read_of_a_copys_destination_reads_its_source_and_a_write_ends_the_copy() {
        assert_eq!(after(vec![mov(20, 25), add(0, 20)]), vec![mov(20, 25), add(0, 25)]);
        assert_eq!(after(vec![mov(20, 25), add(25, 23), add(0, 20)]), vec![mov(20, 25), add(25, 23), add(0, 20)]);
    }
}
