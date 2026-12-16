//! Tail duplication after allocation: a small block that ends in a conditional
//! branch is copied into each predecessor that only jumps to it, inside a loop;
//! a block that only returns is copied into each predecessor that jumps to it.
//!
//! ```text
//!  before                          after
//!  a: ..; bra c                    a: ..; cmp; ble h   (falls to the exit)
//!  b: ..                           b: ..
//!  c: cmp; ble h                   c: cmp; ble h
//!  x: exit                         x: exit
//! ```
//!
//! The copy runs the compare where the `bra` was: a loop trip that took `a`
//! no longer pays a taken branch to reach it. [`crate::placement`] then lays
//! the copies out and fixes their terminators.
//!
//! DEVIATE: the pin does this inside `MachineBlockPlacement`, as chains are
//! built, with frequencies (`isProfitableToTailDup`,
//! `canTailDuplicateUnplacedPreds`, `precomputeTriangleChains`) and
//! `TailDuplicator::shouldTailDuplicate` / `canTailDuplicate` for the copy.
//! Here it is a pass before placement: the block is copied when it has at most
//! `max_size` instructions (`TailDupSize`) and two ways on, the predecessor has
//! no other way, and both lie in one loop (a trip through the copy saves the
//! taken branch); no triangle chains, no profile; m68k keeps
//! the copies only where its priced trial of the function with and without
//! them prefers them. Reason: bsearch at 68040 -O2
//! runs 13 clk behind gcc, which copies the loop's latch compare into both
//! arms. Owner m68k. Exit: 2026-11-28, when the placement host takes over
//! (`llrm-codegen`'s port, `placement/taildup.rs`).
//!
//! # See also
//! `TailDuplicator::shouldTailDuplicate`, `canTailDuplicate`, `tailDuplicate`.

use crate::cfg::Cfg;
use crate::fold::analyze;
use crate::mfunc::{Inst, MFunction, Operand};
use crate::sink::Jump;

/// Copies the small conditional blocks of `function` into the predecessors
/// that jump to them; true when anything was copied.
pub fn tail_duplicate<C, J: Jump>(
    function: &mut MFunction<C>,
    max_size: usize,
) -> bool {
    tail_duplicate_graphs::<C, J>(function, max_size, false)
}

/// [`tail_duplicate`] building the graph for every candidate, the order a copy
/// cannot make stale; a test compares the two.
#[doc(hidden)]
pub fn tail_duplicate_rebuilding<C, J: Jump>(
    function: &mut MFunction<C>,
    max_size: usize,
) -> bool {
    tail_duplicate_graphs::<C, J>(function, max_size, true)
}

fn tail_duplicate_graphs<C, J: Jump>(
    function: &mut MFunction<C>,
    max_size: usize,
    rebuild: bool,
) -> bool {
    let mut changed = false;
    // one graph per function, dropped when a copy changes the edges
    let mut cfg: Option<Cfg> = None;
    let mut tail = 1;
    while tail < function.blocks.len() {
        if rebuild {
            cfg = None;
        }
        if duplicate_into_predecessors::<C, J>(function, tail, max_size, &mut cfg) {
            changed = true;
            cfg = None;
            // nothing reaches the original once every way in was a copy
            if !reached(function, tail) {
                function.blocks.remove(tail);
                continue;
            }
        }
        tail += 1;
    }
    changed
}

/// Copies the small return blocks of `function` into the predecessors that go
/// only there; true when anything was copied. A separate pass from
/// [`tail_duplicate`]: a copy grows the code by the epilogue it expands to,
/// which only the caller can price.
pub fn duplicate_returns<C>(
    function: &mut MFunction<C>,
    max_size: usize,
) -> bool {
    let mut changed = false;
    let mut tail = 1;
    while tail < function.blocks.len() {
        if duplicate_return::<C>(function, tail, max_size) {
            changed = true;
            if !reached(function, tail) {
                function.blocks.remove(tail);
                continue;
            }
        }
        tail += 1;
    }
    changed
}

/// The most instructions a block that ends in a computed jump with successors
/// (a jump table) may have to be copied after allocation: `MaxDuplicateCount`
/// is `tail-dup-size` (2), raised to 10 for such a block when `!PreRegAlloc`
/// (`TailDuplicator::shouldTailDuplicate`, TailDuplicator.cpp#L617 at the pin).
/// The 20 of `tail-dup-indirect-size` is the pre-allocation cap
/// (`HasIndirectbr && PreRegAlloc`, #L608), and the pin leaves a switch's
/// dispatch block alone there (many predecessors and successors with phis,
/// #L626).
pub const POST_ALLOCATION_COMPUTED_JUMP_SIZE: usize = 10;

/// Copies each block that ends in an indirect jump (`is_indirect`) of at most
/// `max_size` instructions into every predecessor that goes only there, so
/// each handler of a jump table ends in a jump of its own: the branch
/// predictor sees one site per handler. In-order runs over the blocks until a
/// run copies nothing, as the pin's pass does (`TailDuplicatePass`'s
/// `while (Duplicator.tailDuplicateBlocks())`, TailDuplication.cpp#L98; one run
/// is `tailDuplicateBlocks`, TailDuplicator.cpp#L274): a copy ends in the jump
/// too, so it is copied into its own predecessors while it fits. True when
/// anything was copied.
pub fn tail_duplicate_computed_jumps<C>(
    function: &mut MFunction<C>,
    max_size: usize,
    is_indirect: &dyn Fn(&Inst) -> bool,
) -> bool {
    let mut changed = false;
    while tail_duplicate_computed_jumps_once(function, max_size, is_indirect) {
        changed = true;
    }
    changed
}

fn tail_duplicate_computed_jumps_once<C>(
    function: &mut MFunction<C>,
    max_size: usize,
    is_indirect: &dyn Fn(&Inst) -> bool,
) -> bool {
    let mut changed = false;
    // the entry block is never the tail (`drop_begin(*MF)`)
    let mut tail = 1;
    while tail < function.blocks.len() {
        if tail_duplicate_computed_jump::<C>(function, tail, max_size, is_indirect) {
            changed = true;
            if !reached(function, tail) {
                function.blocks.remove(tail);
                continue;
            }
        }
        tail += 1;
    }
    changed
}

fn tail_duplicate_computed_jump<C>(
    function: &mut MFunction<C>,
    tail: usize,
    max_size: usize,
    is_indirect: &dyn Fn(&Inst) -> bool,
) -> bool {
    let id = function.blocks[tail].id;
    let body = &function.blocks[tail].insts;
    if !body.last().is_some_and(|last| last.terminator && last.barrier && is_indirect(last))
        || body.len() > max_size
        || body.iter().any(|inst| inst.call || inst.side_effects)
        || body.iter().any(|inst| inst.operands.iter().any(|op| matches!(op, Operand::Block(to) if *to == id)))
    {
        return false;
    }
    let copy: Vec<Inst> = body.clone();
    let mut copied = false;
    for pred in 0..function.blocks.len() {
        if pred == tail {
            continue;
        }
        let Some(from) = analyze(function, pred) else { continue };
        let ends_in_jump = function.blocks[pred].insts.last().is_some_and(|inst| inst.terminator && inst.barrier);
        // a predecessor goes only here: by a jump, or by falling into the block
        let jumps = from.cond.is_none() && from.other.is_none() && from.taken == Some(id) && ends_in_jump;
        let falls = pred + 1 == tail && from.cond.is_none() && from.taken.is_none() && !ends_in_jump;
        if !jumps && !falls {
            continue;
        }
        let block = &mut function.blocks[pred].insts;
        if jumps {
            block.pop();
        }
        block.extend(copy.iter().cloned());
        copied = true;
    }
    copied
}

/// Whether a branch names block `at` or the block before it falls into it, or
/// its address is taken.
fn reached<C>(
    function: &MFunction<C>,
    at: usize,
) -> bool {
    let id = function.blocks[at].id;
    let named = function
        .blocks
        .iter()
        .enumerate()
        .any(
            |(one, block)| one != at
                && block
                    .insts
                    .iter()
                    .any(|inst| inst.operands.iter().any(|op| matches!(op, Operand::Block(to) if *to == id))),
        );
    let falls = at > 0 && !function.blocks[at - 1].insts.last().is_some_and(|inst| inst.barrier);
    named || falls || function.address_symbols.iter().any(|(block, _)| *block == id)
}

/// A block that only returns is copied into each predecessor that ends in a
/// jump to it (`shouldTailDuplicate`: no successors, at most `TailDupSize`
/// instructions, not before allocation), and the jump goes. Two or more ways
/// in, else the copy is the block.
fn duplicate_return<C>(
    function: &mut MFunction<C>,
    tail: usize,
    max_size: usize,
) -> bool {
    let id = function.blocks[tail].id;
    let body = &function.blocks[tail].insts;
    let returns = body
        .last()
        .is_some_and(
            |inst| inst.terminator && inst.barrier && !inst.operands.iter().any(|op| matches!(op, Operand::Block(_))),
        );
    if !returns || body.len() > max_size || body.iter().any(|inst| inst.call || inst.side_effects) {
        return false;
    }
    // a predecessor goes only here: by a jump, or by falling into the block
    let jumps: Vec<(usize, bool)> = (0..function.blocks.len())
        .filter(|&pred| pred != tail)
        .filter_map(|pred| {
            let from = analyze(function, pred)?;
            let ends_in_jump = function.blocks[pred].insts.last().is_some_and(|inst| inst.terminator && inst.barrier);
            if from.cond.is_none() && from.taken == Some(id) && ends_in_jump {
                Some((pred, true))
            } else if pred + 1 == tail && from.cond.is_none() && from.taken.is_none() && !ends_in_jump {
                Some((pred, false))
            } else {
                None
            }
        })
        .collect();
    if jumps.len() < 2 {
        return false;
    }
    let copy: Vec<Inst> = function.blocks[tail].insts.clone();
    for (pred, jump) in jumps {
        let block = &mut function.blocks[pred].insts;
        if jump {
            block.pop();
        }
        block.extend(copy.iter().cloned());
    }
    true
}

fn duplicate_into_predecessors<C, J: Jump>(
    function: &mut MFunction<C>,
    tail: usize,
    max_size: usize,
    cfg: &mut Option<Cfg>,
) -> bool {
    let Some(branches) = analyze(function, tail) else { return false };
    // a block that goes one way is never copied
    if branches.cond.is_none() {
        return false;
    }
    let id = function.blocks[tail].id;
    let body = &function.blocks[tail].insts;
    if body.iter().any(|inst| inst.call || inst.side_effects)
        || branches.taken == Some(id)
        || branches.other == Some(id)
    {
        return false;
    }
    let falls_to = (branches.other.is_none() && tail + 1 < function.blocks.len()).then(|| function.blocks[tail + 1].id);
    if branches.other.is_none() && falls_to.is_none() {
        return false;
    }
    // the jump to the block next in layout is no instruction
    let size = body.len();
    if size > max_size {
        return false;
    }
    let cfg = cfg.get_or_insert_with(|| Cfg::new(function));
    let Some(cycle) = cfg.cycle(tail) else { return false };
    let mut copied = false;
    for pred in 0..function.blocks.len() {
        if pred == tail || cfg.cycle(pred) != Some(cycle) {
            continue;
        }
        let Some(from) = analyze(function, pred) else { continue };
        if from.cond.is_some() || from.other.is_some() || from.taken != Some(id) {
            continue;
        }
        let ends_in_jump = function.blocks[pred].insts.last().is_some_and(|inst| inst.terminator && inst.barrier);
        if !ends_in_jump {
            continue;
        }
        let mut insts: Vec<Inst> = function.blocks[tail].insts.clone();
        if let Some(next) = falls_to {
            insts.push(J::jump(next));
        }
        let block = &mut function.blocks[pred].insts;
        block.pop();
        block.extend(insts);
        copied = true;
    }
    copied
}
