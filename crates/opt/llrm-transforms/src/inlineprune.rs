//! `CloneAndPruneFunctionInto`
//! ([CloneFunction.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/CloneFunction.cpp#L77)):
//! the callee as a call's constants leave it, so that what they kill is
//! neither copied nor priced nor planned.
//!
//! # How it works
//! `specialized` takes the callee with each parameter that the call passes a
//! constant replaced by it, then, as the pin's clone does block by block:
//! every instruction a constant makes simple is replaced by what it equals
//! (`simplifyInstruction`), a conditional branch or switch on a constant
//! becomes a branch (`ConstantFoldTerminator`), the blocks the entry no longer
//! reaches are deleted, and a block its predecessor alone branches to joins
//! it. The pin does this in one walk of the blocks the entry reaches, a
//! folded condition deciding which successor is cloned; here the steps repeat
//! until nothing changes. The inliner's plan walks this body, so a nested call
//! in a killed arm is not planned, and `splice` copies it whole.
//!
//! # Example
//! `@pick(i1 %w, i32 %v)` is `%w ? %v + 1 : %v * 3`; called with `true`, the
//! body that is copied is one `add`, not a diamond and a phi.
//!
//! # Deviations
//! - The pin simplifies with the call's operands as they are, an instruction of
//!   the caller included; here only an operand that is a constant is known, so
//!   a branch decided by the caller's own computation (`x == x`) stays to the
//!   Simplify list after the splice.
//!
//! # Provides
//! [`specialized`].

use std::collections::BTreeSet;

use llrm_mir::context::Context;
use llrm_mir::datalayout::DataLayout;
use llrm_mir::memory::Callees;
use llrm_mir::module::{BlockId, Function, InstId, Operand};
use llrm_mir::opcode::Opcode;

use crate::local::merge_block_into_predecessor;
use crate::simplifycfg::{dead_blocks_deleted, terminator_folded};

/// Rounds at most: a folded terminator frees a phi, which folds the next
/// condition, as the pin's walk does in order.
const ROUNDS: usize = 8;

/// `callee` with the constants among the call's `operands` (the arguments, then
/// the callee) in the place of its parameters, and what they decide pruned;
/// none if no argument is a constant or nothing is decided by them.
pub(crate) fn specialized(
    context: &Context,
    layout: &DataLayout,
    callee: &Function,
    operands: &[Operand],
) -> Option<Function> {
    let arguments = operands.split_last().map_or(&[][..], |(_, arguments)| arguments);
    let constants: Vec<_> = callee
        .parameters()
        .iter()
        .zip(arguments)
        .filter(|(_, argument)| matches!(argument, Operand::Constant(_)))
        .collect();
    if constants.is_empty() {
        return None;
    }
    let mut body = callee.clone();
    for (&parameter, &argument) in constants {
        body.replace_value(parameter, argument);
    }
    let callees = Callees::default();
    let mut any = false;
    for _ in 0..ROUNDS {
        let mut changed = false;
        for block in body.layout().to_vec() {
            changed |= simplified(context, layout, &mut body, block);
        }
        for block in body.layout().to_vec() {
            changed |= terminator_folded(context, &callees, &mut body, block, false);
        }
        changed |= unreached_deleted(context, &mut body);
        for block in body.layout().to_vec() {
            changed |= body.is_placed(block) && merge_block_into_predecessor(context, &mut body, block, false);
        }
        any |= changed;
        if !changed {
            break;
        }
    }
    any.then_some(body)
}

/// The blocks the entry does not reach, deleted (`DeleteDeadBlocks`).
fn unreached_deleted(
    context: &Context,
    function: &mut Function,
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
    let dead: Vec<BlockId> = function.layout().iter().copied().filter(|block| !reached.contains(block)).collect();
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
    if !function.is_placed(block) {
        return false;
    }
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
