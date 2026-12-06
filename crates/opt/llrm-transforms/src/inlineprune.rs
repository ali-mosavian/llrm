//! The tail of `CloneAndPruneIntoFromInst`
//! ([CloneFunction.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/CloneFunction.cpp#L708)):
//! the copy of a callee that the call's constants leave dead is not handed to
//! the Simplify list whole.
//!
//! # How it works
//! Over the blocks the copies of one `expanded_all` stand in, in the pin's
//! order: every instruction a constant makes simple is replaced by what it
//! equals (`simplifyInstruction`), a conditional branch or switch on a
//! constant becomes a branch (`ConstantFoldTerminator`), the copy's blocks the
//! entry no longer reaches are deleted, and a block its predecessor alone
//! branches to joins it. The pin runs this once, after a clone that already
//! folded constants block by block; the copy here is made whole, so the steps
//! repeat until nothing changes.
//!
//! # Example
//! `@pick(i1 %w, i32 %v)` is `%w ? %v + 1 : %v * 3`; called with `true`, the
//! copy is one `add`, not a diamond and a phi.
//!
//! # Deviations
//! - DEVIATE INLINE-PRUNE-LATE midend 2026-12-31: the pin prunes while it
//!   clones, so a call in an arm the constants kill is never copied or priced;
//!   the inliner's plan names a nested call by its place in the callee and
//!   counts its size and frame, so the copy is made whole and pruned after. A
//!   call of a pruned arm was inlined into it and goes with it. Exit: the plan
//!   prunes the callee as it walks it.
//!
//! # Provides
//! [`pruned`].

use std::collections::BTreeSet;

use llrm_mir::context::Context;
use llrm_mir::datalayout::DataLayout;
use llrm_mir::memory::Callees;
use llrm_mir::module::{BlockId, Function, InstId, Operand};
use llrm_mir::opcode::Opcode;

use crate::local::merge_block_into_predecessor;
use crate::simplifycfg::{dead_blocks_deleted, terminator_folded};

/// Rounds at most: a folded terminator frees a phi, which folds the next
/// condition, as the pin's block-by-block clone does in one walk.
const ROUNDS: usize = 8;

/// The blocks that hold an instruction of `made`, the copies, pruned. Whether
/// anything changed.
pub(crate) fn pruned(
    context: &Context,
    layout: &DataLayout,
    function: &mut Function,
    made: &[InstId],
) -> bool {
    let region: BTreeSet<BlockId> = made.iter().filter_map(|&inst| function.parent(inst)).collect();
    let callees = Callees::default();
    let mut any = false;
    for _ in 0..ROUNDS {
        let placed = |function: &Function| -> Vec<BlockId> {
            region.iter().copied().filter(|&block| function.is_placed(block)).collect()
        };
        let mut changed = false;
        for block in placed(function) {
            changed |= simplified(context, layout, function, block);
        }
        for block in placed(function) {
            changed |= terminator_folded(context, &callees, function, block, false);
        }
        changed |= unreached_deleted(context, function, &region);
        for block in placed(function) {
            changed |= merge_block_into_predecessor(context, function, block, false);
        }
        any |= changed;
        if !changed {
            break;
        }
    }
    any
}

/// The blocks of `region` the entry does not reach, deleted
/// (`DeleteDeadBlocks`).
fn unreached_deleted(
    context: &Context,
    function: &mut Function,
    region: &BTreeSet<BlockId>,
) -> bool {
    let Some(entry) = function.entry() else { return false };
    let mut reached = BTreeSet::from([entry]);
    let mut pending = vec![entry];
    while let Some(block) = pending.pop() {
        for successor in function.successors(block) {
            if reached.insert(successor) {
                pending.push(successor);
            }
        }
    }
    let dead: Vec<BlockId> =
        region.iter().copied().filter(|&block| function.is_placed(block) && !reached.contains(&block)).collect();
    dead_blocks_deleted(context, function, &dead);
    !dead.is_empty()
}

/// Each instruction of `block` that equals another value, replaced by it and
/// deleted.
fn simplified(
    context: &Context,
    layout: &DataLayout,
    function: &mut Function,
    block: BlockId,
) -> bool {
    let mut changed = false;
    for inst in function.iter_block(block).collect::<Vec<InstId>>() {
        let Some(result) = function.instruction(inst).result else { continue };
        if matches!(function.instruction(inst).opcode, Opcode::Alloca { .. }) {
            continue;
        }
        if let Some(folded) = llrm_mir::simplify::simplify_instruction(context, layout, function, inst)
            && folded != Operand::Value(result)
        {
            function.replace_all_uses_with(result, folded);
            function.erase(inst).expect("its uses were replaced");
            changed = true;
        }
    }
    changed
}
