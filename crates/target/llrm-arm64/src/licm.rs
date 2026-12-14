//! Early `MachineLICM` for arm64: what a loop recomputes from values it does
//! not change (a global's page, a constant) is made once before it.
//!
//! # How it works
//! The walk is the shared [`licm_core`] one, over the allocator's
//! [`MFunction`]. The policy is the pin's `IsProfitableToHoist` for a
//! rematerializable instruction (`MOVaddr`, `MOVi32imm`): it always moves, the
//! allocator makes it again where a register is short. A copy between register
//! classes (the `fmov s, w` of a float constant, the pin's cross-class `COPY`)
//! moves with the constant it reads (`IsProfitableToHoist` L1273 reaching
//! `CanCauseHighRegPressure` L1235), unless the values live at once in the loop
//! and the copies already moved fill the class. Any other pure invariant op
//! (a `dup` of a hoisted constant) moves on the same peak test, unless it is
//! cheap as a move. Nothing that reads memory or the flags, has an effect, or
//! touches a physical register moves.
//!
//! DEVIATE ML3 (owner arm64, exit 2027-01-14): the pressure at each block's
//! entry, not the pin's running back trace; a loop with a call counts the
//! values it names against `d8`-`d15`, the registers a call keeps; a block that
//! does not run on every trip keeps its copies, `AvoidSpeculation` L1349
//! without the peak. Recorded measure: O1 instr:u against the tip on `sng_math`
//! (row ML3); re-measure by 2027-01-07, owner arm64.
//!
//! # Example
//! ```text
//!   pre:  b loop                          pre:  adrp x9, _g@PAGE ; b loop
//!   loop: adrp x9, _g@PAGE          =>    loop: ldr w0, [x9, _g@PAGEOFF]
//!         ldr w0, [x9, _g@PAGEOFF]
//! ```
//!
//! # See also
//! `llrm_codegen::backend::licm_core` (the walk), `lir_view` (runs it before
//! allocation).

use std::collections::BTreeSet;

use llrm_codegen::backend::licm_core::{self, Block, Facts, Inst as CoreInst, Policy};
use llrm_spike_mf::mfunc::{Inst, Kind, MFunction, Operand, Reg};
use llrm_support::hash::HashMap;

use crate::lir_view::{Class, FMOV_TO_FPR};

/// Registers a loop can hold values of a class in: `x0`-`x28`, `v0`-`v31`.
const GPR_LIMIT: usize = 29;
const FPR_LIMIT: usize = 32;
/// `d8`-`d15`, the float registers a call keeps.
const FPR_CALLEE_SAVED: usize = 8;

#[derive(Clone)]
struct Wrapped {
    inst: Inst,
    defs: Vec<u32>,
    uses: Vec<u32>,
    /// It names a physical register: the allocator's input, not a value.
    physical: bool,
}

impl Wrapped {
    fn new(inst: Inst) -> Wrapped {
        let (mut defs, mut uses, mut physical) = (Vec::new(), Vec::new(), false);
        for operand in &inst.operands {
            match operand {
                Operand::Def(Reg::Virt(n)) => defs.push(*n),
                Operand::Use(Reg::Virt(n)) => uses.push(*n),
                Operand::Def(Reg::Phys(_)) | Operand::Use(Reg::Phys(_)) => physical = true,
                _ => {}
            }
        }
        Wrapped { inst, defs, uses, physical }
    }
}

impl CoreInst for Wrapped {
    fn defines(&self) -> &[u32] {
        &self.defs
    }

    fn uses(&self) -> &[u32] {
        &self.uses
    }

    fn is_copy(&self) -> bool {
        self.inst.kind == Kind::Copy
    }

    fn is_move(&self) -> bool {
        self.inst.kind == Kind::Copy || self.inst.cheap_as_move
    }

    fn is_meta(&self) -> bool {
        false
    }

    fn is_jump(&self) -> bool {
        self.inst.terminator
    }

    fn is_plain_load(&self) -> bool {
        self.inst.may_load && !self.inst.invariant_load
    }

    fn identical(
        &self,
        other: &Wrapped,
    ) -> bool {
        let blank = |inst: &Inst| -> Vec<Operand> {
            inst.operands
                .iter()
                .map(|operand| match operand {
                    Operand::Def(_) => Operand::Imm(0),
                    other => other.clone(),
                })
                .collect()
        };
        self.inst.kind == other.inst.kind && blank(&self.inst) == blank(&other.inst)
    }

    fn rename_use(
        &mut self,
        from: u32,
        to: u32,
    ) {
        for operand in self.inst.operands.iter_mut() {
            if *operand == Operand::Use(Reg::Virt(from)) {
                *operand = Operand::Use(Reg::Virt(to));
            }
        }
        self.uses.iter_mut().filter(|value| **value == from).for_each(|value| *value = to);
    }
}

struct Arm64<'a> {
    classes: &'a [Class],
    /// Values of each class (general, floating) the loop names, and the copies
    /// this walk has moved out of it.
    named: [usize; 2],
    /// The loop calls: a float it names is kept in `d8`-`d15` or not at all.
    calls: bool,
    /// The values live out of each block.
    live: LiveOut,
    /// The most values of each class live at once in the loop.
    peak: [usize; 2],
    /// The copies this loop has moved out, by class.
    hoisted: [usize; 2],
    /// `Target::licm_large_switch` at the build's level.
    large_switch: Option<usize>,
}

impl Arm64<'_> {
    /// `live` held at one point of the loop.
    fn note(
        &mut self,
        live: &BTreeSet<u32>,
    ) {
        let mut counts = [0, 0];
        for &value in live {
            counts[self.slot(value)] += 1;
        }
        for slot in 0..2 {
            self.peak[slot] = self.peak[slot].max(counts[slot]);
        }
    }

    fn slot(
        &self,
        value: u32,
    ) -> usize {
        usize::from(self.classes.get(value as usize) != Some(&Class::Gpr))
    }
}

impl Policy<Wrapped> for Arm64<'_> {
    fn large_switch(&self) -> Option<usize> {
        self.large_switch
    }

    fn begin(
        &mut self,
        facts: &Facts<'_, Wrapped>,
    ) {
        self.named = [0, 0];
        self.calls = facts.inside_blocks().any(|block| block.insns.iter().any(|one| one.inst.call));
        self.peak = [0, 0];
        self.hoisted = [0, 0];
        for block in facts.inside_blocks() {
            // `EnterScope`: the pin compares a hoist with the pressure at each
            // block's entry (`BackTrace`), not with the peak inside it.
            let mut now: BTreeSet<u32> = self.live.get(block.at);
            for one in block.insns.iter().rev() {
                for value in &one.defs {
                    now.remove(value);
                }
                now.extend(one.uses.iter().copied());
            }
            self.note(&now);
        }
        for &value in facts.named {
            let slot = self.slot(value);
            self.named[slot] += 1;
        }
    }

    fn movable(
        &mut self,
        facts: &Facts<'_, Wrapped>,
        at: i64,
        insns: &[Wrapped],
        index: usize,
    ) -> bool {
        let one = &insns[index];
        let inst = &one.inst;
        // A copy between classes (the pin's `COPY` that becomes `fmov`); one
        // within a class is the coalescer's, and hoisting it moved a loop's
        // constant out of reach of the `mov` that made it (algos -O1, +8 B).
        let across = |one: &Wrapped| one.uses.first().is_some_and(|&from| self.slot(from) != self.slot(one.defs[0]));
        if (inst.kind == Kind::Op(FMOV_TO_FPR) || (inst.kind == Kind::Copy && !one.defs.is_empty() && across(one)))
            && !inst.rematerializable
            && one.defs.len() == 1
            && one.uses.len() == 1
            && !one.physical
            && facts.defs.get(&one.defs[0]) == Some(&1)
            && !facts.copied.contains(&one.defs[0])
            && (facts.every_trip)(at)
        {
            let slot = self.slot(one.defs[0]);
            // A float held across a call lives in `d8`-`d15` or nowhere.
            let limit = if slot == 1 && self.calls { FPR_CALLEE_SAVED } else { [GPR_LIMIT, FPR_LIMIT][slot] };
            // With a call the held float needs `d8`-`d15`: the values the loop
            // names compete for them. Without one, what is live at once does.
            let held = if slot == 1 && self.calls { self.named[slot] } else { self.peak[slot] + self.hoisted[slot] };
            if held + 1 >= limit {
                return false;
            }
            self.named[slot] += 1;
            self.hoisted[slot] += 1;
            return true;
        }
        let pure = !one.physical
            && !one.defs.is_empty()
            && one.defs.iter().all(|value| facts.defs.get(value) == Some(&1))
            && inst.ties.is_empty()
            && !(inst.call
                || inst.terminator
                || inst.barrier
                || (inst.may_load && !inst.invariant_load)
                || inst.may_store
                || inst.side_effects
                || inst.sets_flags
                || inst.reads_flags
                || inst.early_clobber);
        if !pure {
            return false;
        }
        // `isTriviallyReMaterializable` (TargetInstrInfo.h#L183): no virtual
        // register use. `add x, base, #imm` is rematerializable but reads
        // one: it takes the cheap-op rule below, as the pin's does
        // (MachineLICM.cpp#L1245, #L1349).
        if (inst.rematerializable && one.uses.is_empty()) || (inst.may_load && inst.invariant_load) {
            // `CheapInstr && CreatesCopy`: a constant a phi takes would need a
            // copy.
            return !(inst.cheap_as_move && one.defs.iter().any(|value| facts.copied.contains(value)));
        }
        // Any other pure invariant op (`dup` of a hoisted constant): the pin's
        // `IsProfitableToHoist` L1273 reaching `CanCauseHighRegPressure` L1235,
        // with `AvoidSpeculation` L1349 and `HoistCheapInsts` off: a cheap op
        // stays, a copy-making one stays, the rest move while the class has a
        // register to spare.
        // A copy within a class is a phi's: the loop's variable, not a value
        // (the pin's phis are explicit; its COPY rule is the cross-class one
        // above).
        if inst.kind == Kind::Copy
            || inst.cheap_as_move
            || one.defs.iter().any(|value| facts.copied.contains(value))
            || !(facts.every_trip)(at)
        {
            return false;
        }
        let mut weight = [0, 0];
        for &value in &one.defs {
            weight[self.slot(value)] += 1;
        }
        for slot in 0..2 {
            if weight[slot] > 0 && self.peak[slot] + self.hoisted[slot] + weight[slot] >= [GPR_LIMIT, FPR_LIMIT][slot] {
                return false;
            }
        }
        for slot in 0..2 {
            self.hoisted[slot] += weight[slot];
        }
        true
    }
}

/// The blocks a block can go to: its branch targets and, unless it ends in a
/// jump nothing falls out of, the next block.
fn successors<C>(
    function: &MFunction<C>,
    at: usize,
) -> Vec<i64> {
    let block = &function.blocks[at];
    let mut succ: Vec<i64> = block
        .insts
        .iter()
        .flat_map(|inst| inst.operands.iter())
        .filter_map(|operand| match operand {
            Operand::Block(to) => Some(*to as i64),
            _ => None,
        })
        .collect();
    let falls = !block.insts.last().is_some_and(|last| last.barrier);
    if falls && let Some(next) = function.blocks.get(at + 1) {
        succ.push(next.id as i64);
    }
    succ.sort_unstable();
    succ.dedup();
    succ
}

/// The values live out of each block, by the usual backward dataflow: a
/// block's upward-exposed uses and its defs are read once, and the rounds
/// work on bit sets of the values, so a round costs a word per 64 values per
/// edge, not a walk over every instruction (`live_out` was 1.65 G of the 24 G
/// compile of synth.c, 8 calls).
struct LiveOut {
    place: HashMap<i64, usize>,
    /// The values some block reads before it writes them: the only ones that
    /// are ever live out of a block, numbered by their place here.
    global: Vec<u32>,
    out: Vec<Vec<u64>>,
}

impl LiveOut {
    fn of(blocks: &[Block<Wrapped>]) -> LiveOut {
        let place: HashMap<i64, usize> = blocks.iter().enumerate().map(|(number, block)| (block.at, number)).collect();
        // Upward-exposed uses and defs of each block.
        let mut exposed: Vec<BTreeSet<u32>> = Vec::with_capacity(blocks.len());
        let mut killed: Vec<BTreeSet<u32>> = Vec::with_capacity(blocks.len());
        for block in blocks {
            let (mut up, mut down) = (BTreeSet::new(), BTreeSet::new());
            for one in block.insns.iter().rev() {
                for value in &one.defs {
                    up.remove(value);
                    down.insert(*value);
                }
                up.extend(one.uses.iter().copied());
            }
            exposed.push(up);
            killed.push(down);
        }
        let global: Vec<u32> = exposed.iter().flatten().copied().collect::<BTreeSet<u32>>().into_iter().collect();
        let words = global.len().div_ceil(64);
        let bit = |value: &u32| global.binary_search(value).ok();
        let bits_of = |values: &BTreeSet<u32>| {
            let mut bits = vec![0u64; words];
            for index in values.iter().filter_map(bit) {
                bits[index / 64] |= 1 << (index % 64);
            }
            bits
        };
        let exposed: Vec<Vec<u64>> = exposed.iter().map(bits_of).collect();
        let killed: Vec<Vec<u64>> = killed.iter().map(bits_of).collect();
        let mut live_in = vec![vec![0u64; words]; blocks.len()];
        let mut out = vec![vec![0u64; words]; blocks.len()];
        let mut changed = true;
        while changed {
            changed = false;
            for number in (0..blocks.len()).rev() {
                let mut now = vec![0u64; words];
                for to in &blocks[number].succ {
                    if let Some(&next) = place.get(to) {
                        for (word, from) in now.iter_mut().zip(&live_in[next]) {
                            *word |= from;
                        }
                    }
                }
                let before: Vec<u64> =
                    (0..words).map(|word| exposed[number][word] | (now[word] & !killed[number][word])).collect();
                if before != live_in[number] {
                    live_in[number] = before;
                    changed = true;
                }
                out[number] = now;
            }
        }
        LiveOut { place, global, out }
    }

    /// The values live out of the block at `at`.
    fn get(
        &self,
        at: i64,
    ) -> BTreeSet<u32> {
        let Some(&number) = self.place.get(&at) else { return BTreeSet::new() };
        let mut live = BTreeSet::new();
        for (index, &word) in self.out[number].iter().enumerate() {
            let mut bits = word;
            while bits != 0 {
                live.insert(self.global[index * 64 + bits.trailing_zeros() as usize]);
                bits &= bits - 1;
            }
        }
        live
    }
}

/// A preheader on the edge into each loop that
/// [`licm_core::preheaders_to_make`] names (`getOrCreatePreheader`), split by
/// [`crate::mfunc::split_edge`]. An edge out of a jump table or an indirect
/// jump stays: `analyzeBranch` fails there, so `canSplitCriticalEdge` does.
pub fn make_preheaders(
    function: &mut crate::mfunc::MFunc,
    size: bool,
) {
    if function.blocks.is_empty() {
        return;
    }
    let count = function.blocks.len();
    let labels = function.blocks.iter().enumerate().map(|(at, block)| (block.label.as_str(), at)).collect();
    let view: Vec<Block<()>> = function
        .blocks
        .iter()
        .enumerate()
        .map(|(at, block)| Block {
            at: at as i64,
            succ: crate::mfunc::successors_of(block, at, count, &labels).into_iter().map(|to| to as i64).collect(),
            phis: Vec::new(),
            insns: Vec::new(),
        })
        .collect();
    let wanted: Vec<(String, String)> = licm_core::preheaders_to_make(&view, 0, size)
        .into_iter()
        .map(|(from, to)| (function.blocks[from as usize].label.clone(), function.blocks[to as usize].label.clone()))
        .collect();
    for (from, to) in wanted {
        let at = |label: &str| function.blocks.iter().position(|block| block.label == label).expect("a block");
        let (from, to) = (at(&from), at(&to));
        let unsplittable = function.blocks[from]
            .ops
            .iter()
            .any(|op| matches!(
                op,
                crate::mfunc::Op::JumpTable { .. } | crate::mfunc::Op::IndirectJump { .. }
            ));
        if !unsplittable {
            crate::mfunc::split_edge(function, from, to);
        }
    }
}

/// Moves what the loops of `function` recompute to their preheaders; whether
/// anything moved.
pub fn hoist(
    function: &mut MFunction<Class>,
    size: bool,
) -> bool {
    let Some(first) = function.blocks.first() else { return false };
    let blocks: Vec<Block<Wrapped>> = (0..function.blocks.len())
        .map(|at| Block {
            at: function.blocks[at].id as i64,
            succ: successors(function, at),
            phis: Vec::new(),
            insns: function.blocks[at].insts.iter().cloned().map(Wrapped::new).collect(),
        })
        .collect();
    let Some(moved) = licm_core::hoist(
        &blocks,
        first.id as i64,
        &mut Arm64 {
            classes: &function.classes,
            named: [0, 0],
            calls: false,
            live: LiveOut::of(&blocks),
            peak: [0, 0],
            hoisted: [0, 0],
            large_switch: llrm_target::Target::licm_large_switch(&crate::description::Arm64)(size),
        },
    ) else {
        return false;
    };
    for (block, new) in function.blocks.iter_mut().zip(moved) {
        block.insts = new.insns.into_iter().map(|one| one.inst).collect();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(
        dst: u32,
        name: &str,
    ) -> Inst {
        let mut inst = Inst::new(
            Kind::Op("Adr"),
            vec![Operand::Def(Reg::Virt(dst)), Operand::Symbol(name.into(), 0), Operand::Imm(7)],
        );
        inst.rematerializable = true;
        inst
    }

    fn jump(to: u32) -> Inst {
        let mut inst = Inst::new(Kind::Op("Branch"), vec![Operand::Block(to)]);
        inst.terminator = true;
        inst.barrier = true;
        inst
    }

    fn block(
        id: u32,
        insts: Vec<Inst>,
    ) -> llrm_spike_mf::mfunc::Block {
        llrm_spike_mf::mfunc::Block { id, insts, phis: Vec::new() }
    }

    /// Two arms of a loop each made the page of the same global (2 `adrp`
    /// where the pin makes 1, `EliminateCSE`): the page is made once in the
    /// preheader and the arms read it.
    #[test]
    fn equal_pages_made_in_a_loops_arms_are_made_once_in_the_preheader() {
        let mut cond = Inst::new(Kind::Op("BranchCond"), vec![Operand::Block(3)]);
        cond.terminator = true;
        let user = |reg: u32| Inst::new(Kind::Op("Store"), vec![Operand::Use(Reg::Virt(reg))]);
        let mut function = MFunction::<Class>::new("f");
        function.blocks = vec![
            // preheader, falls into 1
            block(0, vec![]),
            // header: to 3 or falls to 2
            block(1, vec![cond]),
            // arm
            block(2, vec![page(10, "g"), user(10), jump(4)]),
            // arm, falls to 4
            block(3, vec![page(11, "g"), user(11)]),
            // latch
            block(4, vec![Inst::new(Kind::Op("BranchCond"), vec![Operand::Block(1)])]),
            // exit
            block(5, vec![]),
        ];
        assert!(hoist(&mut function, false));
        let pages = |at: usize| function.blocks[at].insts.iter().filter(|inst| inst.rematerializable).count();
        assert_eq!((pages(0), pages(2), pages(3)), (1, 0, 0), "{function:?}");
        let made = function.blocks[0].insts[0].operands[0].clone();
        let Operand::Def(made) = made else { panic!("not a def") };
        for arm in [2, 3] {
            assert!(function.blocks[arm].insts.iter().any(|inst| inst.operands == vec![Operand::Use(made)]), "{arm}");
        }
    }

    /// A load of the constant pool in a loop stayed in it (`ldr d17, [x10,
    /// lCPI@PAGEOFF]` every trip) where the pin loads it once before the loop
    /// (`isDereferenceableInvariantLoad`): a load of memory nothing writes
    /// moves with its page; one of other memory does not.
    #[test]
    fn a_load_of_the_constant_pool_moves_out_of_the_loop_and_other_loads_stay() {
        let load = |dst: u32, invariant: bool| {
            let mut inst = Inst::new(
                Kind::Op("Load"),
                vec![Operand::Def(Reg::Virt(dst)), Operand::Use(Reg::Virt(10)), Operand::Imm(3)],
            );
            inst.may_load = true;
            inst.invariant_load = invariant;
            inst
        };
        let mut back = Inst::new(Kind::Op("BranchCond"), vec![Operand::Block(1)]);
        back.terminator = true;
        let mut function = MFunction::<Class>::new("f");
        function.blocks = vec![
            block(0, vec![page(10, "lCPI")]),
            block(1, vec![load(11, true), load(12, false), back]),
            block(2, vec![]),
        ];
        assert!(hoist(&mut function, false));
        let loads = |at: usize| function.blocks[at].insts.iter().filter(|inst| inst.may_load).count();
        assert_eq!((loads(0), loads(1)), (1, 1), "{function:?}");
    }

    /// An `add x, base, #imm` is rematerializable but reads a register, so the
    /// pin does not take it as trivially rematerializable: a cheap op, it
    /// stays in the arm that uses it. Ours hoisted it into a callee-saved
    /// register held across the loop's calls, ahead of values the hot path
    /// reads (a music loop: +4.15% instructions at -O2).
    #[test]
    fn an_add_of_a_register_stays_in_its_arm_while_a_constant_moves() {
        let add = |dst: u32| {
            let mut inst = Inst::new(
                Kind::Op("ADDXri"),
                vec![Operand::Def(Reg::Virt(dst)), Operand::Use(Reg::Virt(10)), Operand::Imm(3617)],
            );
            inst.rematerializable = true;
            inst.cheap_as_move = true;
            inst
        };
        let mut cond = Inst::new(Kind::Op("BranchCond"), vec![Operand::Block(3)]);
        cond.terminator = true;
        let mut back = Inst::new(Kind::Op("BranchCond"), vec![Operand::Block(1)]);
        back.terminator = true;
        let mut function = MFunction::<Class>::new("f");
        function.blocks = vec![
            block(0, vec![page(10, "g")]),
            block(1, vec![cond]),
            block(2, vec![add(11), constant(12), jump(4)]),
            block(3, vec![]),
            block(4, vec![back]),
            block(5, vec![]),
        ];
        hoist(&mut function, false);
        let adds = |at: usize| function.blocks[at].insts.iter().filter(|inst| inst.kind == Kind::Op("ADDXri")).count();
        assert_eq!((adds(0), adds(2)), (0, 1), "{function:?}");
    }

    fn constant(dst: u32) -> Inst {
        let mut inst = Inst::new(Kind::Op("MOVi32imm"), vec![Operand::Def(Reg::Virt(dst)), Operand::Imm(0x3fb3_74bc)]);
        inst.rematerializable = true;
        inst.cheap_as_move = true;
        inst
    }

    /// The `fmov s, w` of a float constant, as the view names it.
    fn copy(
        dst: u32,
        src: u32,
    ) -> Inst {
        Inst::new(Kind::Op(FMOV_TO_FPR), vec![Operand::Def(Reg::Virt(dst)), Operand::Use(Reg::Virt(src))])
    }

    /// A float constant made in the loop (`mov w, #imm` then `fmov s, w`) had
    /// only the `mov` hoisted: the held GPR constant was then split and made
    /// again on each latch (jpeg_single -O1: 3 `mov`/`movk` pairs where the pin
    /// makes 1, `IsProfitableToHoist` hoisting the `COPY` too).
    #[test]
    fn the_copy_of_a_hoisted_constant_into_a_float_register_is_hoisted_with_it() {
        let mut back = Inst::new(Kind::Op("BranchCond"), vec![Operand::Block(1)]);
        back.terminator = true;
        let user = Inst::new(Kind::Op("Store"), vec![Operand::Use(Reg::Virt(1))]);
        let mut function = MFunction::<Class>::new("f");
        function.classes = vec![Class::Gpr, Class::Fpr];
        function.blocks = vec![block(0, vec![]), block(1, vec![constant(0), copy(1, 0), user, back]), block(2, vec![])];
        assert!(hoist(&mut function, false));
        let copies =
            |at: usize| function.blocks[at].insts.iter().filter(|inst| inst.kind == Kind::Op(FMOV_TO_FPR)).count();
        assert_eq!((copies(0), copies(1)), (1, 0), "{function:?}");
    }

    /// A loop that already names every float register keeps the copy: the
    /// held constant would only be spilled (`CanCauseHighRegPressure`).
    #[test]
    fn the_copy_stays_in_a_loop_that_names_every_float_register() {
        let mut back = Inst::new(Kind::Op("BranchCond"), vec![Operand::Block(1)]);
        back.terminator = true;
        let mut function = MFunction::<Class>::new("f");
        let held = FPR_LIMIT as u32;
        function.classes = vec![Class::Fpr; held as usize + 2];
        function.classes[0] = Class::Gpr;
        let target = held + 1;
        let mut body = vec![constant(0), copy(target, 0)];
        // The loop reads `held` float values made before it.
        for value in 1..=held {
            body.push(Inst::new(Kind::Op("Store"), vec![Operand::Use(Reg::Virt(value))]));
        }
        body.push(back);
        function.blocks = vec![block(0, vec![]), block(1, body), block(2, vec![])];
        hoist(&mut function, false);
        let copies =
            |at: usize| function.blocks[at].insts.iter().filter(|inst| inst.kind == Kind::Op(FMOV_TO_FPR)).count();
        assert_eq!((copies(0), copies(1)), (0, 1), "{function:?}");
    }

    /// `dup v.2s, w` of a hoisted constant.
    fn dup(
        dst: u32,
        src: u32,
    ) -> Inst {
        Inst::new(Kind::Op("DUPv2i32gpr"), vec![Operand::Def(Reg::Virt(dst)), Operand::Use(Reg::Virt(src))])
    }

    fn dups(
        function: &MFunction<Class>,
        at: usize,
    ) -> usize {
        function.blocks[at].insts.iter().filter(|inst| inst.kind == Kind::Op("DUPv2i32gpr")).count()
    }

    /// recsum (arm64 -O2): the splat of the division's magic number was made
    /// in the vector loop every trip (32 instructions where the pin's loop has
    /// 31, +249 executed): `IsProfitableToHoist` moves any pure invariant op
    /// while the class has a register to spare, not only a rematerializable
    /// one.
    #[test]
    fn the_splat_of_a_hoisted_constant_is_made_before_the_loop() {
        let mut back = Inst::new(Kind::Op("BranchCond"), vec![Operand::Block(1)]);
        back.terminator = true;
        let user = Inst::new(Kind::Op("Store"), vec![Operand::Use(Reg::Virt(1))]);
        let mut function = MFunction::<Class>::new("f");
        function.classes = vec![Class::Gpr, Class::Quad];
        function.blocks = vec![block(0, vec![]), block(1, vec![constant(0), dup(1, 0), user, back]), block(2, vec![])];
        assert!(hoist(&mut function, false));
        assert_eq!((dups(&function, 0), dups(&function, 1)), (1, 0), "{function:?}");
    }

    /// A loop that already names every vector register keeps the splat
    /// (`CanCauseHighRegPressure`).
    #[test]
    fn the_splat_stays_in_a_loop_that_names_every_vector_register() {
        let mut back = Inst::new(Kind::Op("BranchCond"), vec![Operand::Block(1)]);
        back.terminator = true;
        let mut function = MFunction::<Class>::new("f");
        let held = FPR_LIMIT as u32;
        function.classes = vec![Class::Quad; held as usize + 2];
        function.classes[0] = Class::Gpr;
        let mut body = vec![constant(0), dup(held + 1, 0)];
        for value in 1..=held {
            body.push(Inst::new(Kind::Op("Store"), vec![Operand::Use(Reg::Virt(value))]));
        }
        body.push(back);
        function.blocks = vec![block(0, vec![]), block(1, body), block(2, vec![])];
        hoist(&mut function, false);
        assert_eq!((dups(&function, 0), dups(&function, 1)), (0, 1), "{function:?}");
    }

    /// sfm16_float (arm64 -O2): five splats of constants stayed in the vector
    /// loop, which holds every vector register at once inside but enters with
    /// few: the pin compares a hoist with the pressure at block entry
    /// (`BackTrace`), not the peak inside (6578 -> 6199 executed).
    #[test]
    fn the_splat_is_hoisted_from_a_loop_that_fills_the_registers_only_inside() {
        let mut back = Inst::new(Kind::Op("BranchCond"), vec![Operand::Block(1)]);
        back.terminator = true;
        let mut function = MFunction::<Class>::new("f");
        let held = FPR_LIMIT as u32;
        function.classes = vec![Class::Quad; held as usize + 2];
        function.classes[0] = Class::Gpr;
        let mut body = vec![constant(0), dup(held + 1, 0)];
        for value in 1..=held {
            body.push(Inst::new(Kind::Op("Make"), vec![Operand::Def(Reg::Virt(value))]));
        }
        for value in 1..=held {
            body.push(Inst::new(Kind::Op("Store"), vec![Operand::Use(Reg::Virt(value))]));
        }
        body.push(back);
        function.blocks = vec![block(0, vec![]), block(1, body), block(2, vec![])];
        hoist(&mut function, false);
        assert_eq!((dups(&function, 0), dups(&function, 1)), (1, 0), "{function:?}");
    }

    /// An op that is as cheap as a move stays (`HoistCheapInsts` is off).
    #[test]
    fn a_cheap_invariant_op_stays_in_the_loop() {
        let mut back = Inst::new(Kind::Op("BranchCond"), vec![Operand::Block(1)]);
        back.terminator = true;
        let mut cheap = dup(1, 0);
        cheap.cheap_as_move = true;
        let user = Inst::new(Kind::Op("Store"), vec![Operand::Use(Reg::Virt(1))]);
        let mut function = MFunction::<Class>::new("f");
        function.classes = vec![Class::Gpr, Class::Quad];
        function.blocks = vec![block(0, vec![]), block(1, vec![constant(0), cheap, user, back]), block(2, vec![])];
        hoist(&mut function, false);
        assert_eq!((dups(&function, 0), dups(&function, 1)), (0, 1), "{function:?}");
    }

    /// nbody_single (arm64 -O3) returned 0, not 86016: a copy within a class
    /// (the phi-elimination copy that carries a loop variable) was hoisted as a
    /// pure invariant op, so the loop read the value of the first trip.
    #[test]
    fn a_copy_within_a_class_stays_in_the_loop() {
        let mut back = Inst::new(Kind::Op("BranchCond"), vec![Operand::Block(1)]);
        back.terminator = true;
        let copy_in = Inst::new(Kind::Copy, vec![Operand::Def(Reg::Virt(1)), Operand::Use(Reg::Virt(0))]);
        let user = Inst::new(Kind::Op("Store"), vec![Operand::Use(Reg::Virt(1))]);
        let mut function = MFunction::<Class>::new("f");
        function.classes = vec![Class::Quad, Class::Quad];
        function.blocks = vec![block(0, vec![]), block(1, vec![copy_in, user, back]), block(2, vec![])];
        hoist(&mut function, false);
        let copies = |at: usize| function.blocks[at].insts.iter().filter(|inst| inst.kind == Kind::Copy).count();
        assert_eq!((copies(0), copies(1)), (0, 1), "{function:?}");
    }

    /// The values live out of each block, by walking every instruction each
    /// round (what `LiveOut` replaced): the answer to match and the work to
    /// beat.
    fn walked(blocks: &[Block<Wrapped>]) -> Vec<BTreeSet<u32>> {
        let place: HashMap<i64, usize> = blocks.iter().enumerate().map(|(number, block)| (block.at, number)).collect();
        let mut live_in: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); blocks.len()];
        let mut out: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); blocks.len()];
        let mut changed = true;
        while changed {
            changed = false;
            for number in (0..blocks.len()).rev() {
                let mut now: BTreeSet<u32> = BTreeSet::new();
                for to in &blocks[number].succ {
                    if let Some(&next) = place.get(to) {
                        now.extend(live_in[next].iter().copied());
                    }
                }
                let mut before = now.clone();
                for one in blocks[number].insns.iter().rev() {
                    for value in &one.defs {
                        before.remove(value);
                    }
                    before.extend(one.uses.iter().copied());
                }
                if before != live_in[number] {
                    live_in[number] = before;
                    changed = true;
                }
                out[number] = now;
            }
        }
        out
    }

    /// A chain of `blocks` blocks, a back edge from the last to the first, each
    /// block defining one value and using the one `span` blocks before it.
    fn chain(
        blocks: usize,
        span: usize,
    ) -> Vec<Block<Wrapped>> {
        (0..blocks)
            .map(|at| {
                let mut one = Wrapped::new(Inst::new(Kind::Op("Add"), Vec::new()));
                one.defs = vec![at as u32];
                one.uses = vec![((at + blocks - span) % blocks) as u32];
                Block { at: at as i64, succ: vec![((at + 1) % blocks) as i64], phis: Vec::new(), insns: vec![one] }
            })
            .collect()
    }

    /// `live_out` walked every instruction of the function each round and kept
    /// a tree set per block: 206 M instructions a call on synth.c's `voice`
    /// (8 calls, 1.65 G of the 24 G compile). The sets are the same, at a
    /// fraction of the work.
    #[test]
    fn the_live_out_sets_are_the_walked_ones_for_a_fraction_of_the_work() {
        let blocks = chain(300, 120);
        let (new, fast) = llrm_support::debug::work_of(|| LiveOut::of(&blocks));
        let (old, slow) = llrm_support::debug::work_of(|| walked(&blocks));
        for (number, block) in blocks.iter().enumerate() {
            assert_eq!(new.get(block.at), old[number], "block {number}");
        }
        assert!(old.iter().any(|set| set.len() > 100), "the premise: large live sets");
        assert!(fast * 4 < slow, "{fast} instructions for the bit sets, {slow} for the walk");
    }
}
