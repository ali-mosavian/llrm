//! A value that a load made and nothing else reads is read from memory where it
//! is pushed or added: `mov r, [m]; push r` is `push [m]`, and `v2 := add v0,
//! v1` with `v1` such a load is `v2 := add v0, [m]`, whichever operand of a
//! commutative operation the load is. Translated from
//! [X86CallFrameOptimization.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86CallFrameOptimization.cpp)
//! (`canFoldIntoRegPush`, and the `PUSH32rmm` branch of `adjustCallSequence`).
//!
//! # How it works
//! A `push` whose one source is a value qualifies when:
//!
//! - the value is read once in the body (`hasOneNonDBGUse`);
//! - its definition is the nearest earlier one in the block, a plain `mov` of a
//!   memory cell of the value's width (a 2- or 4-byte cell: `push word ptr`,
//!   `push dword ptr`), not volatile, with no clobbers, requirements or group,
//!   and not a spill reload;
//! - nothing between the load and the push is volatile, a call, a barrier or an
//!   escape, or may write the cell (`isLoadFoldBarrier`: the pin's check is the
//!   same walk, from the load to the call frame setup);
//! - the cell is not addressed through the stack pointer, whose value the
//!   earlier pushes of the sequence move.
//!
//! The push then reads the cell and the load is deleted. The pin does this when
//! it turns the stores of a reserved call frame into pushes, which
//! `callframe.rs` does here (DEVIATE CF1). The pin skips it where
//! `slowTwoMemOps` holds; the i486 and the 8086 do not set it.
//!
//! DEVIATE CF2 (no number): a volatile load is not folded. The pin's
//! [`canFoldIntoRegPush`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86CallFrameOptimization.cpp#L603)
//! asks only `isLoadFoldBarrier`, so it pushes `loc[0]` before it loads
//! `loc[5]`: volatile loads reordered, a pin miscompile
//! (`os_locals_between_pushes`, +18 B on `probe` -Os). Exit: none, program
//! order beats bytes.
//!
//! DEVIATE CF1 (owner x86-m32, exit 2027-03-13, review 2027-01-14, measured
//! 2026-12-20 by ablation, `-mstack-alignment=16` against the DOS default over
//! vsgcc m32, ours only, 114-116 programs a level: the pin's alignment is +537
//! to +979 B and +0.2 to +0.8% instructions a level (the ELF row, already at
//! 16, is identical in both arms: 0 B, 0 instructions); QB m32 is unchanged,
//! its target states 16): the pin's i386 linux
//! triple has a 16-byte stack alignment, so `isProfitable` keeps one 4-byte
//! argument a store into the reserved frame (`movl %edi,(%esp)`). `x86_32-wat`
//! keeps a slot's alignment (`CalleeFacts::stack_alignment`: the target's only
//! where it needs aligned calls), so the same translated pass pushes it, as the
//! pin's would at that alignment
//! (`one_push_is_not_worth_the_adjustments_but_two_are`). The m32 frame facts
//! (`stack_alignment`, `aligned_calls`) are the default convention's
//! (watcall32), also for `-mabi=sysv` code: sat_builtins -O1/-O2
//! +7/+28 B against pin_clang (one byte a `report` call). Steps: (a) read
//! the facts per function convention: tried 2026-11-08 and disproved (one
//! accessor holds two facts, the call alignment, 16 at sysv32, and the
//! double-tuning alignment, 8; reading the first for the second pads sysv
//! `f()` of `the cf1 handoff note's al.c` to `sub esp,60`, pin 44); (b) FO-1
//! wiring card, with the split of the two facts, 11-12; (c) wiring PR 11-17;
//! (d) rerun of the aligned-calls experiment 11-19 (turned on without FO-1:
//! cells above the best compiler 40/68/69/25 -> 98/128/124/113 at
//! O1/O2/O3/Os, evidence: the cf1 handoff notes).
//!
//! # Example
//! `f(p->a, p->b, p->c)`, before (after `FloatFold`):
//!
//! ```lir
//! g: 9 instructions
//!   block 0x0000
//!     0x0001  v2 := mov [v1 + 8]
//!     0x0002  push v2
//!     0x0003  v3 := mov [v1 + 4]
//!     0x0004  push v3
//!     0x0005  v4 := mov [v1]
//!     0x0006  push v4
//! ```
//!
//! After:
//!
//! ```lir
//! g: 6 instructions
//!   block 0x0000
//!     0x0002  push [v1 + 8]
//!     0x0004  push [v1 + 4]
//!     0x0006  push [v1]
//! ```
//!
//! # Runs
//! Twice. As `LoadFold` first of the machine phases, after selection: the pin's
//! DAG selection folds a once-read load into `ADD32rm` before MachineCombiner
//! runs, and a load folded after it let the combiner rebuild a chain as a tree.
//! As `PushFold`, a machine phase after `floatfold`, before the register
//! classes are decided,
//! once per function, at every -O level but -O0 (the pin's pass is
//! `-no-x86-call-frame-opt`-switchable only, and runs at -O0 too; ours does not
//! at -O0, where nothing improves after selection).
//!
//! # Needs
//! [`crate::backend::storedhomes`] for the may-write test.
//!
//! # See also
//! [`crate::backend::floatfold`], the same fold for x87 arithmetic.

use std::sync::Arc;

use llrm_lir::Held;
use llrm_lir::registers::RegId;

use crate::backend::storedhomes::may_write;
use crate::model::ir::{Loc, Operation};
use crate::model::lir::{Insn, LirBody};
use crate::model::passes::LIRTransform;
use crate::support::hash::HashMap;

pub struct PushFold;

impl LIRTransform for PushFold {
    fn class_name(&self) -> &'static str {
        "PushFold"
    }

    fn name(&self) -> &str {
        "pushfold"
    }

    fn transform(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, String> {
        Ok(folded(&body))
    }
}

/// The same fold at selection, ahead of the passes that read the shape of the
/// code: the pin's DAG selection folds a once-read load into `ADD32rm` before
/// MachineCombiner runs, and a load left a register there let the combiner
/// rebuild a chain of adds as a tree.
pub struct LoadFold;

impl LIRTransform for LoadFold {
    fn class_name(&self) -> &'static str {
        "LoadFold"
    }

    fn name(&self) -> &str {
        "loadfold"
    }

    fn transform(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, String> {
        Ok(folded(&body))
    }
}

/// `body` with each push of a once-read load pushed from the load's cell.
pub fn folded(body: &LirBody) -> LirBody {
    // Reads of each value: instructions' register uses (an address's registers
    // included) and phi operands.
    let mut reads: HashMap<u32, usize> = HashMap::default();
    for block in &body.blocks {
        for one in block.insns.iter() {
            let mut seen: Vec<u32> = one.uses.clone();
            seen.sort_unstable();
            seen.dedup();
            for used in seen {
                *reads.entry(used).or_default() += 1;
            }
        }
        for phi in block.phis.iter() {
            for &(_, value) in &phi.incoming {
                *reads.entry(value).or_default() += 1;
            }
        }
    }
    let mut blocks = Vec::new();
    let mut changed = false;
    for block in &body.blocks {
        let mut insns: Vec<Option<Arc<Insn>>> = block.insns.iter().cloned().map(Some).collect();
        let mut made = Made::default();
        for at in 0..insns.len() {
            let consumer = insns[at].clone().expect("only a load before it is taken");
            let found = candidate(&insns, &consumer, at, &made, &reads);
            // What it defines, the fold leaves as it is.
            made.note(at, &consumer);
            let Some((home, value)) = found else { continue };
            let load = insns[home].clone().expect("a load not taken yet");
            let Some(cell) = load.what.as_ref().and_then(|what| match what.sources.as_slice() {
                [Loc::Mem(cell)] => Some(cell.clone()),
                _ => None,
            }) else {
                continue;
            };
            let mut what = consumer.what.clone().expect("a consumer");
            what.sources = match what.sources.as_slice() {
                // A push reads the cell; a commutative two-operand operation
                // keeps its other operand first, as the memory form of the
                // instruction has it.
                [Loc::Held(_)] => vec![Loc::Mem(cell)],
                [first, second] => {
                    let other = if matches!(second, Loc::Held(h) if h.value == value) { first } else { second };
                    vec![other.clone(), Loc::Mem(cell)]
                }
                _ => continue,
            };
            let mut fused = (*consumer).clone();
            fused.what = Some(what);
            fused.uses =
                consumer.uses.iter().copied().filter(|one| *one != value).chain(load.uses.iter().copied()).collect();
            fused.uses.dedup();
            fused.widths = consumer
                .widths
                .iter()
                .chain(&load.widths)
                .copied()
                .filter(|(one, _)| *one != value)
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect();
            insns[at] = Some(Arc::new(fused));
            insns[home] = None;
            changed = true;
        }
        blocks.push(block.with_insns(insns.into_iter().flatten().collect()));
    }
    if changed { body.with_blocks(blocks) } else { body.clone() }
}

#[cfg(test)]
thread_local! {
    /// How many instructions the fold went back over for a load.
    static LOOKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Where a block, read up to some instruction, last defines each value.
#[derive(Default)]
struct Made(HashMap<u32, usize>);

impl Made {
    /// `one`, at `at`, is read.
    fn note(
        &mut self,
        at: usize,
        one: &Insn,
    ) {
        for dest in one.what.iter().flat_map(|what| &what.dests) {
            if let Loc::Held(held) = dest {
                self.0.insert(held.value, at);
            }
        }
    }

    fn of(
        &self,
        held: &Held,
    ) -> Option<usize> {
        self.0.get(&held.value).copied()
    }
}

/// The load `push`, a push of one value at `at`, may take its cell from: its
/// position and the value. A load already taken is `None` in `insns`.
fn candidate(
    insns: &[Option<Arc<Insn>>],
    push: &Insn,
    at: usize,
    made: &Made,
    reads: &HashMap<u32, usize>,
) -> Option<(usize, u32)> {
    let what = push.what.as_ref()?;
    // The value a push or a two-operand operation reads from a load: the push's
    // only source, the second of `add`/`sub`/`and`/`or`/`xor` or the first of a
    // commutative one.
    let held = match (what.op, what.sources.as_slice()) {
        (Operation::Push, [Loc::Held(held)]) if what.dests.is_empty() => *held,
        (Operation::Binary, [Loc::Held(first), Loc::Held(second)]) if what.dests.len() == 1 => {
            let name = what.name.as_deref().unwrap_or_default();
            let commutative = matches!(name, "add" | "and" | "or" | "xor");
            let loaded = |held: &Held| reads.get(&held.value) == Some(&1) && made.of(held).is_some();
            let Loc::Held(dest) = &what.dests[0] else { return None };
            if !matches!(name, "add" | "sub" | "and" | "or" | "xor")
                || first.value == second.value
                || dest.width != first.width
                || dest.width != second.width
            {
                return None;
            }
            // The other operand must die here (made in this block, read only
            // here): one that lives on, a loop's invariant, is
            // copied for the two-address form, and the pin unfolds the load in
            // its two-address pass (`mov t,[m]; add t,r` over `mov
            // t,r; add t,[m]`: x_transpose +7.6% clocks).
            let from_memory = |held: &Held| {
                made.of(held)
                    .and_then(|home| insns[home].as_ref())
                    .is_some_and(
                        |one| one.what
                            .as_ref()
                            .is_some_and(
                                |made| made.op == Operation::Move && matches!(made.sources.as_slice(), [Loc::Mem(_)]),
                            ),
                    )
            };
            if loaded(second) && from_memory(second) && loaded(first) {
                *second
            } else if commutative && loaded(first) && from_memory(first) && loaded(second) {
                *first
            } else {
                return None;
            }
        }
        _ => return None,
    };
    let plain = push.clobbers.is_empty()
        && push.requires.is_empty()
        && push.delivers.is_empty()
        && push.group.is_none()
        && !push.volatile
        && push.call.is_none();
    if !plain || !matches!(held.width, 2 | 4) || reads.get(&held.value) != Some(&1) {
        return None;
    }
    let home = made.of(&held)?;
    let load = insns[home].as_ref()?;
    let read = load.what.as_ref()?;
    let [Loc::Held(defined)] = read.dests.as_slice() else { return None };
    let [Loc::Mem(cell)] = read.sources.as_slice() else { return None };
    if read.op != Operation::Move
        || defined.width != held.width
        || cell.width != held.width
        || cell.through == RegId::SP
        || cell.index_through == RegId::SP
        || load.volatile
        || !load.clobbers.is_empty()
        || !load.requires.is_empty()
        || !load.delivers.is_empty()
        || load.group.is_some()
        || load.spill_reload
        || load.spill_store
        || load.frame_adjust
        || load.call.is_some()
    {
        return None;
    }
    let blocked = insns[home + 1..at]
        .iter()
        .flatten()
        .inspect(|_| {
            #[cfg(test)]
            LOOKED.with(|count| count.set(count.get() + 1));
        })
        .any(|between| {
            between.volatile
                || between.call.is_some()
                || may_write(between, cell, false)
                || between
                    .what
                    .as_ref()
                    .is_none_or(|w| matches!(w.op, Operation::Call | Operation::Barrier | Operation::Escape))
        });
    (!blocked).then_some((home, held.value))
}

#[cfg(test)]
#[path = "pushfold_tests.rs"]
mod tests;
