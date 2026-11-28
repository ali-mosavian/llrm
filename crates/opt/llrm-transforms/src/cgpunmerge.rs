//! CodeGenPrepare's `tryUnmergingGEPsAcrossIndirectBr`: a pointer that is
//! live across the edges of an `indirectbr` only to be offset again in the
//! successors is read through the offset pointer that is already live there.
//! [CodeGenPrepare.cpp#L8771](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/CodeGenPrepare.cpp#L8771)
//!
//! # How it works
//! In a block that ends in an `indirectbr`, `%g = gep %p, C` of one constant
//! index, read past the block, keeps `%p` from dying there only if `%p` has
//! readers past the block too. When every such reader is `gep %p, U` of one
//! constant index of the same element and index types, each becomes
//! `gep %g, U - C` and `%p` is no longer live on the edges. Each constant
//! must cost at most a basic instruction to make (`getIntImmCost`).
//!
//! # Runs
//! In `cgpaddr`'s run, before addresses are sunk, for a target that keeps its
//! `indirectbr` (the pin expands the others in `addIRPasses`, before
//! CodeGenPrepare).
//!
//! # Example
//! A computed-goto dispatch: the handlers read the operand after the opcode.
//!
//! ```text
//! d: %n = gep i8, %pc, 4          d: %n = gep i8, %pc, 4
//!    indirectbr ...                  indirectbr ...
//! h: %a = gep i8, %pc, 8      =>  h: %a = gep i8, %n, 4
//! ```

use llrm_analysis::num::Num as BigInt;
use llrm_mir::context::{ConstantKind, Context, signed};
use llrm_mir::module::{BlockId, Function, InstId, Operand, ValueDef, ValueId};
use llrm_mir::opcode::{Flags, Opcode};
use llrm_mir::tti::{Cost, Tti};
use llrm_mir::types::TypeId;

use crate::combine_gep::GepFlags;

/// `gep T, %p, C` of one constant index (`GEPSequentialConstIndexed`): its
/// element type, base, index and the index's width.
struct OneIndex {
    source: TypeId,
    base: Operand,
    index: i128,
    bits: u32,
}

fn one_index(
    context: &Context,
    function: &Function,
    inst: InstId,
) -> Option<OneIndex> {
    let instruction = function.instruction(inst);
    let Opcode::GetElementPtr { source } = instruction.opcode else { return None };
    let [base, Operand::Constant(id)] = instruction.operands[..] else { return None };
    let constant = context.get(id);
    let bits = context.types.int_bits(constant.ty)?;
    let value = match constant.kind {
        ConstantKind::Int(value) => value,
        ConstantKind::Zero => 0,
        _ => return None,
    };
    Some(OneIndex { source, base, index: signed(value, bits), bits })
}

/// `getIntImmCost(.., TCK_SizeAndLatency) > TCC_Basic`; an invalid cost is
/// above every valid one.
fn dear(
    tti: &dyn Tti,
    imm: i128,
    bits: u32,
) -> bool {
    let cost = tti.int_imm_cost(imm, bits);
    !cost.valid || cost.value > Cost::BASIC.value
}

fn result(
    function: &Function,
    inst: InstId,
) -> ValueId {
    function.instruction(inst).result.expect("a gep has a value")
}

/// Whether `value` is read outside `block`.
fn read_outside(
    function: &Function,
    value: ValueId,
    block: BlockId,
) -> bool {
    function.users(value).into_iter().any(|one| function.parent(one.user) != Some(block))
}

/// `tryUnmergingGEPsAcrossIndirectBr` for `gep`, in `block`.
fn unmerged(
    context: &Context,
    tti: &dyn Tti,
    function: &mut Function,
    block: BlockId,
    gep: InstId,
) -> bool {
    let Some(first) = one_index(context, function, gep) else { return false };
    if dear(tti, first.index, first.bits) {
        return false;
    }
    let Operand::Value(base) = first.base else { return false };
    let ValueDef::Instruction(base_inst) = function.value(base).def else { return false };
    if function.parent(base_inst) != Some(block) || !read_outside(function, result(function, gep), block) {
        return false;
    }
    let mut seconds: Vec<(InstId, i128)> = Vec::new();
    for one in function.users(base) {
        if one.user == gep || function.parent(one.user) == Some(block) {
            continue;
        }
        let Some(second) = one_index(context, function, one.user) else { return false };
        if second.base != first.base
            || second.source != first.source
            || second.bits != first.bits
            || dear(tti, second.index, second.bits)
        {
            return false;
        }
        seconds.push((one.user, second.index));
    }
    if seconds.is_empty() || seconds.iter().any(|&(_, index)| dear(tti, index - first.index, first.bits)) {
        return false;
    }
    let gep_flags = GepFlags::of(function.instruction(gep).flags);
    for (second, index) in seconds {
        let offset = index - first.index;
        function.set_operand(second, 0, Operand::Value(result(function, gep)));
        let constant = crate::counting::constant(context, &BigInt::from(offset), first.bits);
        function.set_operand(second, 1, constant);
        let mut flags = GepFlags::of(function.instruction(second).flags).intersect_for_offset_add(gep_flags);
        if offset < 0 {
            flags.nuw = false;
        }
        let mut kept = function.instruction(second).flags;
        for wrap in [Flags::INBOUNDS, Flags::NUSW, Flags::NUW] {
            kept.remove(wrap);
        }
        for wrap in [Flags::INBOUNDS, Flags::NUSW, Flags::NUW] {
            if flags.flags().contains(wrap) {
                kept.insert(wrap);
            }
        }
        function.set_flags(second, kept);
    }
    debug_assert!(!read_outside(function, base, block), "the base is still live on the indirectbr edges");
    true
}

/// `tryUnmergingGEPsAcrossIndirectBr` for each `gep` of a block that ends
/// in an `indirectbr`, in order; whether any was rewritten.
pub fn geps_unmerged(
    context: &Context,
    tti: &dyn Tti,
    function: &mut Function,
) -> bool {
    if tti.expands_indirect_br() {
        return false;
    }
    let geps: Vec<(BlockId, InstId)> = function
        .walk()
        .filter(|&(block, inst)| {
            matches!(
                function.instruction(inst).opcode,
                Opcode::GetElementPtr { .. }
            )
                && function
                    .terminator(block)
                    .is_some_and(|last| function.instruction(last).opcode == Opcode::IndirectBr)
        })
        .collect();
    let mut changed = false;
    for (block, gep) in geps {
        if !function.is_erased(gep) {
            changed |= unmerged(context, tti, function, block, gep);
        }
    }
    changed
}

#[cfg(test)]
#[path = "cgpunmerge_tests.rs"]
mod tests;
