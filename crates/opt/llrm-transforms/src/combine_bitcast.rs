//! InstCombine's `visitBitCast`, from
//! [`InstCombineCasts.cpp`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/InstCombine/InstCombineCasts.cpp#L3426)
//! at d1106deb71cc: its first step, a cast from a type to itself is its
//! operand.
//!
//! The cast-pair table turns `fptrunc (fpext x)` back to `x`'s type into a
//! `bitcast` to the same type, which this step removes (`commonCastTransforms`
//! creates it, the next visit folds it).
//!
//! MIRROR: the order of the steps.
//!
//! `foldBitCastSelect` (:3163): a bitcast of a one-use select is a select in
//! the cast's type where that drops a bitcast or casts a constant.
//!
//! DEVIATE BITCAST-STEPS (owner midend, exit 2027-01-31): the rest of
//! `visitBitCast` before `commonCastTransforms` is not translated:
//! `optimizeBitCastFromPhi`, `foldBitCastBitwiseLogic`, `foldCopySignIdioms`
//! and the vector steps (`canonicalizeBitCastExtElt`, the shuffle and
//! `insertelement` folds).
//!
//! # Example
//! ```text
//! %r = bitcast float %x to float           ; %r is %x
//! %i = bitcast float %x to i32
//! %f = bitcast i32 %i to float              ; %f is %x
//! ```
//!
//! # Used by
//! `combine` (its `visit`, the `BitCast` opcode).

use llrm_mir::module::{InstId, Operand};
use llrm_mir::opcode::{CastOp, Flags, Opcode};
use llrm_mir::types::{Type, TypeId};

use crate::combine::{Combiner, Visit};

/// `visitBitCast`.
pub fn visit_bitcast(
    c: &mut Combiner,
    inst: InstId,
) -> Visit {
    let src = c.function.instruction(inst).operands[0];
    // Get rid of casts from one type to the same type. These are useless and
    // can be replaced by the operand.
    if c.function.instruction(inst).ty == c.type_of(src) {
        return Visit::Replace(src);
    }
    if let Some(found) = fold_bit_cast_select(c, inst) {
        return found;
    }
    // `return commonCastTransforms(CI)`: a cast of a cast, of a select, of a
    // phi.
    crate::combine_casts::common_cast_transforms(c, inst).unwrap_or(Visit::None)
}

/// The lane count of the vector type `ty`.
fn lanes(
    c: &Combiner,
    ty: TypeId,
) -> Option<u32> {
    match c.context.types.get(ty) {
        Type::Vector { count, .. } => Some(*count),
        _ => None,
    }
}

/// `m_OneUse(m_BitCast(m_SpecificType(ty, X)))` with `!isa<Constant>(X)`: `X`.
fn one_use_bitcast_from(
    c: &Combiner,
    v: Operand,
    ty: TypeId,
) -> Option<Operand> {
    if !c.has_one_use(v) {
        return None;
    }
    let def = c.definition(v)?;
    let instruction = c.function.instruction(def);
    let [x] = instruction.operands[..] else { return None };
    (instruction.opcode == Opcode::Cast(CastOp::BitCast) && c.type_of(x) == ty && !matches!(x, Operand::Constant(_)))
        .then_some(x)
}

// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/InstCombine/InstCombineCasts.cpp#L3163
/// `foldBitCastSelect`: the type of a select changed where that removes a
/// bitcast.
fn fold_bit_cast_select(
    c: &mut Combiner,
    inst: InstId,
) -> Option<Visit> {
    let source = c.function.instruction(inst).operands[0];
    if !c.has_one_use(source) {
        return None;
    }
    let (select, [cond, t_val, f_val]) = c.select_of(source)?;
    // A vector select must maintain the same number of elements in its
    // operands.
    let dest_ty = c.function.instruction(inst).ty;
    let dest_lanes = lanes(c, dest_ty);
    if let Some(cond_lanes) = lanes(c, c.type_of(cond))
        && dest_lanes != Some(cond_lanes)
    {
        return None;
    }
    let src_lanes = lanes(c, c.type_of(t_val));
    let is_constant = |v: Operand| matches!(v, Operand::Constant(_));
    if (is_constant(t_val) || is_constant(f_val))
        && (dest_lanes.is_none()
            || matches!(
                (dest_lanes, src_lanes),
                (Some(dest), Some(src)) if dest <= src
            ))
    {
        // Avoid introducing select of vector (or select of vector with more
        // elements) until the backend can undo this transformation.
        let casted_t = c.create_cast(inst, CastOp::BitCast, t_val, dest_ty, Flags::default());
        let casted_f = c.create_cast(inst, CastOp::BitCast, f_val, dest_ty, Flags::default());
        return Some(Visit::Replace(c.select_like(inst, select, [cond, casted_t, casted_f], Flags::default())));
    }
    // This transform is restricted from changing the select between scalars
    // and vectors to avoid backend problems caused by creating potentially
    // illegal operations.
    if dest_lanes.is_some() != src_lanes.is_some() {
        return None;
    }
    if let Some(x) = one_use_bitcast_from(c, t_val, dest_ty) {
        // bitcast(select(Cond, bitcast(X), Y)) --> select'(Cond, X, bitcast(Y))
        let casted = c.create_cast(inst, CastOp::BitCast, f_val, dest_ty, Flags::default());
        return Some(Visit::Replace(c.select_like(inst, select, [cond, x, casted], Flags::default())));
    }
    if let Some(x) = one_use_bitcast_from(c, f_val, dest_ty) {
        // bitcast(select(Cond, Y, bitcast(X))) --> select'(Cond, bitcast(Y), X)
        let casted = c.create_cast(inst, CastOp::BitCast, t_val, dest_ty, Flags::default());
        return Some(Visit::Replace(c.select_like(inst, select, [cond, casted, x], Flags::default())));
    }
    None
}

#[cfg(test)]
#[path = "combine_bitcast_tests.rs"]
mod tests;
