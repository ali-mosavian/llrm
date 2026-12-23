//! A value a loop's preheader computes and the loop never reads, moved to the
//! loop's exit: LLVM's `IndVarSimplify::sinkUnusedInvariants`.
//!
//! # How it works
//! For a loop with one preheader and one exit block, the preheader is walked
//! backwards. An instruction that has no side effects, does not read memory
//! and has no user in the preheader or the loop (a phi's use counts at its
//! incoming block) moves before the first non-phi instruction of the exit. The
//! walk is backwards, so a chain of such values moves together.
//!
//! A counter's increment that an inner loop's preheader holds is such a value:
//! only the outer latch reads it, and it moves there instead of living across
//! the inner loop.
//!
//! Sinking trades the result's life across the loop for its operands' lives.
//! Under [`InvariantSink::Guarded`] a chain stays where its operands would
//! start to cross the loop, unless they are fewer than the results that stop.
//!
//! ```text
//!  outer:  %i.next = add %i, 1           outer:  br label %inner
//!          br label %inner         ==>   inner:  ...
//!  inner:  ...                           latch:  %i.next = add %i, 1
//!  latch:  %go = icmp %i.next, %n                %go = icmp %i.next, %n
//! ```
//!
//! # Example
//! From unit test `test_an_increment_only_the_latch_reads_moves_there`.

use std::cell::LazyCell;
use std::collections::BTreeSet;

use llrm_analysis::cfg::{self, Around};
use llrm_analysis::effects::Declarations;
use llrm_analysis::graph::loops::Loop;
use llrm_mir::context::Context;
use llrm_mir::edit::Position;
use llrm_mir::memory::{self, Callees};
use llrm_mir::module::{BlockId, Function, InstId, Operand, ValueDef, ValueId};
use llrm_mir::opcode::Opcode;
use llrm_mir::tti::InvariantSink;

use crate::local::may_have_side_effects;

/// Every loop's unused preheader values sunk; whether any moved. `loops` are
/// the body's, innermost first: a sink moves an instruction between blocks
/// and leaves the blocks and edges as they are.
pub fn sunk(
    context: &Context,
    callees: &Callees,
    declarations: &Declarations,
    function: &mut Function,
    loops: &[Loop],
    policy: InvariantSink,
) -> bool {
    if policy == InvariantSink::Never {
        return false;
    }
    let mut changed = false;
    for loop_ in loops {
        changed |= sunk_from(context, callees, declarations, function, loop_, policy);
    }
    changed
}

fn sunk_from(
    context: &Context,
    callees: &Callees,
    declarations: &Declarations,
    function: &mut Function,
    loop_: &Loop,
    policy: InvariantSink,
) -> bool {
    let exits: BTreeSet<i64> = loop_.exits(function).into_iter().map(|(_, to)| to).collect();
    let (Some(&exit), 1) = (exits.iter().next(), exits.len()) else { return false };
    let Some(preheader) = loop_.preheader(function) else { return false };
    let (preheader, exit) = (cfg::block(preheader), cfg::block(exit));
    let held: Vec<InstId> = function.iter_block(preheader).collect();
    // The candidates, in the order they move: backwards, so a value only
    // candidates read is one too.
    let mut moving: Vec<InstId> = Vec::new();
    // The last is the terminator.
    for &inst in held.iter().rev().skip(1) {
        let opcode = &function.instruction(inst).opcode;
        if *opcode == Opcode::Phi {
            break;
        }
        if matches!(opcode, Opcode::Alloca { .. } | Opcode::LandingPad { .. })
            || memory::of(context, callees, function, inst).reads
            || may_have_side_effects(context, callees, declarations, function, inst)
        {
            continue;
        }
        let Some(result) = function.instruction(inst).result else { continue };
        let used = function
            .users(result)
            .iter()
            .any(
                |one| !moving.contains(&one.user)
                    && read_at(function, one.user, one.index)
                        .is_some_and(|at| at == preheader || loop_.body.contains(&cfg::id(at))),
            );
        if !used {
            moving.push(inst);
        }
    }
    if policy == InvariantSink::Guarded {
        moving = spared(function, loop_, exit, moving);
    }
    let mut changed = false;
    for inst in moving {
        let first = function.iter_block(exit).find(|&one| function.instruction(one).opcode != Opcode::Phi);
        let Some(first) = first else { continue };
        function.move_to(inst, Position::Before(first)).expect("a placed instruction");
        changed = true;
    }
    changed
}

/// The block operand `index` of `user` is read in: a phi's use counts at its
/// incoming block.
fn read_at(
    function: &Function,
    user: InstId,
    index: u32,
) -> Option<BlockId> {
    let read = function.instruction(user);
    match (&read.opcode, read.operands.get(index as usize + 1)) {
        (Opcode::Phi, Some(&Operand::Block(from))) => Some(from),
        _ => function.parent(user),
    }
}

/// The blocks control reaches from `exit` before it computes `value` again: a
/// use in one of them holds `value` across the loop.
fn after(
    function: &Function,
    exit: BlockId,
    value: ValueId,
) -> BTreeSet<i64> {
    let defined = match function.value(value).def {
        ValueDef::Instruction(def) => function.parent(def),
        ValueDef::Argument(_) => None,
    };
    let mut seen = BTreeSet::new();
    let mut work = vec![exit];
    while let Some(block) = work.pop() {
        if Some(block) != defined && seen.insert(cfg::id(block)) {
            work.extend(function.successors(block).iter().copied());
        }
    }
    seen
}

/// `moving` without the chains whose move raises the values live across the
/// loop: a chain is the candidates joined by a def and its use.
fn spared(
    function: &Function,
    loop_: &Loop,
    exit: BlockId,
    moving: Vec<InstId>,
) -> Vec<InstId> {
    let operands = |inst: InstId| {
        function
            .instruction(inst)
            .operands
            .iter()
            .filter_map(
                |operand| match operand {
                    Operand::Value(value) => Some(*value),
                    _ => None,
                },
            )
    };
    let defined_by = |value: ValueId| match function.value(value).def {
        ValueDef::Instruction(def) if moving.contains(&def) => Some(def),
        _ => None,
    };
    // `moving` runs users before defs, so a chain's number flows to its defs.
    let mut chain: Vec<usize> = (0..moving.len()).collect();
    for (at, &inst) in moving.iter().enumerate() {
        for def in operands(inst).filter_map(defined_by) {
            let (other, mine) = (chain[moving.iter().position(|&one| one == def).expect("a candidate")], chain[at]);
            for one in &mut chain {
                if *one == other {
                    *one = mine;
                }
            }
        }
    }
    let raises = |id: usize| {
        let members = || moving.iter().enumerate().filter(|&(at, _)| chain[at] == id).map(|(_, &inst)| inst);
        // Results read after the loop: each crossed it, and no longer does.
        let saved = members()
            .filter_map(|inst| function.instruction(inst).result)
            .filter(|&result| function.users(result).iter().any(|one| !moving.contains(&one.user)))
            .count();
        // Operands that nothing else keeps alive across the loop.
        let added: BTreeSet<u32> = members()
            .flat_map(operands)
            .filter(|&value| defined_by(value).is_none())
            .filter(|&value| {
                let after = LazyCell::new(|| after(function, exit, value));
                !function
                    .users(value)
                    .iter()
                    .any(
                        |one| !moving.contains(&one.user)
                            && read_at(function, one.user, one.index)
                                .is_some_and(|at| loop_.body.contains(&cfg::id(at)) || after.contains(&cfg::id(at))),
                    )
            })
            .map(|value| value.0)
            .collect();
        added.len() >= saved && !added.is_empty()
    };
    moving.iter().enumerate().filter(|&(at, _)| !raises(chain[at])).map(|(_, &inst)| inst).collect()
}

#[cfg(test)]
#[path = "invariantsink_tests.rs"]
pub(crate) mod tests;
