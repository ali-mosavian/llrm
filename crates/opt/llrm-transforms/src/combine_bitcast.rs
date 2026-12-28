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
//! `optimizeBitCastFromPhi` (:3237): a web of phis between `A -> B` casts and
//! `B -> A` casts (and single-use loads) is retyped to `A`.
//!
//! `foldBitCastSelect` (:3163): a bitcast of a one-use select is a select in
//! the cast's type where that drops a bitcast or casts a constant.
//!
//! `foldCopySignIdioms` (:3407): `bitcast (or (and (bitcast X), signmask), Y)`
//! with `Y` known not negative is `copysign (bitcast Y), X`.
//!
//! `foldBitCastBitwiseLogic` (:3089): the pin restricts it to vectors; a
//! bitcast of a one-use vector `and`, `or` or `xor` is the operation in the
//! cast's type where that drops a bitcast.
//!
//! Not translated: the lane steps before `optimizeBitCastFromPhi`
//! (`optimizeVectorResizeWithIntegerBitCasts`,
//! `optimizeIntegerToVectorInsertions`, the one-element and `insertelement`
//! folds, the shuffle folds) and `canonicalizeBitCastExtElt`.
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
use llrm_mir::opcode::{AtomicKind, BinaryOp, CastOp, Flags, Opcode};
use llrm_mir::types::{Type, TypeId};
use llrm_mir::valuetracking::known::is_known_non_negative;
use llrm_mir::valuetracking::pattern;

use crate::combine::{Combiner, Visit};
use crate::combine_shared::query;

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
    // Handle the A->B->A cast, and there is an intervening PHI node.
    if let Some(phi) = c.definition(src).filter(|&def| c.function.instruction(def).opcode == Opcode::Phi)
        && let Some(found) = optimize_bit_cast_from_phi(c, inst, phi)
    {
        return found;
    }
    if let Some(found) = fold_bit_cast_bitwise_logic(c, inst) {
        return found;
    }
    if let Some(found) = fold_bit_cast_select(c, inst) {
        return found;
    }
    if let Some(found) = fold_copy_sign_idioms(c, inst) {
        return Visit::Replace(found);
    }
    // `return commonCastTransforms(CI)`: a cast of a cast, of a select, of a
    // phi.
    crate::combine_casts::common_cast_transforms(c, inst).unwrap_or(Visit::None)
}

/// `isa<StoreInst>`: a store, atomic or not.
fn is_store(
    c: &Combiner,
    inst: InstId,
) -> bool {
    match &c.function.instruction(inst).opcode {
        Opcode::Store { .. } => true,
        Opcode::Atomic(info) => info.kind == AtomicKind::Store,
        _ => false,
    }
}

/// `isa<BitCastInst>` of a value, with the type it casts from and to.
fn bitcast_of(
    c: &Combiner,
    v: Operand,
) -> Option<(TypeId, TypeId)> {
    let def = c.definition(v)?;
    let instruction = c.function.instruction(def);
    (instruction.opcode == Opcode::Cast(CastOp::BitCast)).then(|| (c.type_of(instruction.operands[0]), instruction.ty))
}

// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/InstCombine/InstCombineCasts.cpp#L3237
/// `optimizeBitCastFromPhi`: `A -> B` casts, a web of phis and `B -> A`
/// casts become phis of type `A`.
///
/// A load that cannot be read back as `A` from memory (`is_memory_castable`: a
/// padded `x86_fp80` as `i80`) stops the fold.
fn optimize_bit_cast_from_phi(
    c: &mut Combiner,
    cast: InstId,
    phi: InstId,
) -> Option<Visit> {
    let cast_value = c.function.instruction(cast).result?;
    // BitCast used by Store can be handled in InstCombineLoadStoreAlloca.cpp.
    if c.function.users(cast_value).iter().all(|one| is_store(c, one.user)) {
        return None;
    }
    let src_ty = c.type_of(c.function.instruction(cast).operands[0]); // Type B
    let dest_ty = c.function.instruction(cast).ty; // Type A

    // Find all of the A->B casts and PHI nodes. PHIs can be cyclic, so
    // `old_phis` tracks the known ones before a new one is queued.
    let mut work = vec![phi];
    let mut old_phis = vec![phi];
    while let Some(old) = work.pop() {
        for incoming in c.function.instruction(old).operands.chunks(2).map(|pair| pair[0]) {
            if matches!(incoming, Operand::Constant(_)) {
                continue;
            }
            if let Some(load) =
                c.definition(incoming).filter(|&def| matches!(c.function.instruction(def).opcode, Opcode::Load { .. }))
            {
                // If there is a sequence of loads, each loaded value the
                // address of the next, the bitcast is necessary: give up.
                let addr = c.function.instruction(load).operands[0];
                let addr_is_load = c
                    .definition(addr)
                    .is_some_and(|def| matches!(c.function.instruction(def).opcode, Opcode::Load { .. }));
                if addr == Operand::Value(cast_value) || addr_is_load {
                    return None;
                }
                let loaded = c.function.instruction(load).ty;
                let simple = matches!(
                    c.function.instruction(load).opcode,
                    Opcode::Load { volatile: false, .. }
                );
                // If a load has more than one use, changing the type of the
                // loaded value may create another bitcast.
                if c.has_one_use(incoming)
                    && simple
                    && c.env.layout.is_memory_castable(&c.context.types, loaded, dest_ty)
                {
                    continue;
                }
                return None;
            }
            if let Some(node) = c.definition(incoming).filter(|&def| c.function.instruction(def).opcode == Opcode::Phi)
            {
                if !old_phis.contains(&node) {
                    old_phis.push(node);
                    work.push(node);
                }
                continue;
            }
            // We can't handle other instructions: only a B->A cast of A.
            if bitcast_of(c, incoming) != Some((dest_ty, src_ty)) {
                return None;
            }
        }
    }

    // Check that each user of each old PHI node is something that we can
    // rewrite, so that all of the old PHI nodes can be cleaned up afterwards.
    for &old in &old_phis {
        let value = c.function.instruction(old).result?;
        for one in c.function.users(value).iter() {
            let user = c.function.instruction(one.user);
            if let Opcode::Store { volatile, .. } = user.opcode {
                if volatile || user.operands[0] != Operand::Value(value) {
                    return None;
                }
            } else if is_store(c, one.user) {
                return None;
            } else if user.opcode == Opcode::Cast(CastOp::BitCast) {
                // Verify it's a B->A cast.
                if user.ty != dest_ty || c.type_of(user.operands[0]) != src_ty {
                    return None;
                }
            } else if user.opcode == Opcode::Phi {
                // As long as the user is another old PHI node, the web has no
                // users outside itself, so it will be dead.
                if !old_phis.contains(&one.user) {
                    return None;
                }
            } else {
                return None;
            }
        }
    }
    // A constant must fold to type A.
    for &old in &old_phis {
        for incoming in c.function.instruction(old).operands.chunks(2).map(|pair| pair[0]) {
            if matches!(incoming, Operand::Constant(_)) && bit_cast_constant(c, incoming, dest_ty).is_none() {
                return None;
            }
        }
    }

    // For each old PHI node, create a corresponding new PHI node with a type A.
    let mut new_phis: Vec<InstId> = Vec::new();
    for &old in &old_phis {
        new_phis.push(c.insert_before(old, Opcode::Phi, dest_ty, Vec::new(), Flags::default()));
    }
    let new_of = |old: InstId, old_phis: &[InstId], new_phis: &[InstId]| {
        let at = old_phis.iter().position(|&one| one == old).expect("an old phi");
        new_phis[at]
    };

    // Fill in the operands of new PHI nodes.
    for (at, &old) in old_phis.iter().enumerate() {
        let mut operands = Vec::new();
        let incoming: Vec<Operand> = c.function.instruction(old).operands.clone();
        for pair in incoming.chunks(2) {
            let (value, block) = (pair[0], pair[1]);
            let new_value = if matches!(value, Operand::Constant(_)) {
                bit_cast_constant(c, value, dest_ty).expect("checked")
            } else if let Some(load) =
                c.definition(value).filter(|&def| matches!(c.function.instruction(def).opcode, Opcode::Load { .. }))
            {
                // Explicitly perform load combine to make sure no opposing
                // transform can remove the bitcast in the meantime.
                let new_load = c.combine_load_to_new_type(load, dest_ty);
                // The old load and its use in the old phi, which itself
                // becomes dead once the whole transform finishes.
                let poison = c.poison(c.function.instruction(load).ty);
                c.replace_inst_with(load, poison);
                c.erase(load);
                new_load
            } else if let Some(def) =
                c.definition(value).filter(|&def| c.function.instruction(def).opcode == Opcode::Cast(CastOp::BitCast))
            {
                c.function.instruction(def).operands[0]
            } else {
                let previous = c.definition(value).expect("a phi");
                Operand::Value(c.function.instruction(new_of(previous, &old_phis, &new_phis)).result.expect("a phi"))
            };
            operands.push(new_value);
            operands.push(block);
        }
        c.function.set_operands(new_phis[at], operands);
    }

    // Replace the users of each old PHI: a store stores a cast of the new PHI,
    // a B->A cast is the new PHI.
    let mut result = None;
    for (at, &old) in old_phis.iter().enumerate() {
        let new_phi = Operand::Value(c.function.instruction(new_phis[at]).result.expect("a phi"));
        let value = c.function.instruction(old).result.expect("a phi");
        let users: Vec<InstId> = c.function.users(value).iter().map(|one| one.user).collect();
        for user in users {
            if matches!(c.function.instruction(user).opcode, Opcode::Store { .. }) {
                let casted = c.create_cast(user, CastOp::BitCast, new_phi, src_ty, Flags::default());
                crate::combine_shared::replace_operand(c, user, 0, casted);
                c.worklist.push(user);
            } else if c.function.instruction(user).opcode == Opcode::Cast(CastOp::BitCast) {
                if user == cast {
                    result = Some(new_phi);
                } else {
                    c.replace_inst_with(user, new_phi);
                }
            }
        }
    }
    result.map(Visit::Replace)
}

/// `ConstantExpr::getBitCast(C, ty)`.
fn bit_cast_constant(
    c: &Combiner,
    v: Operand,
    ty: TypeId,
) -> Option<Operand> {
    let Operand::Constant(x) = v else { return None };
    llrm_mir::constantfolding::constant_fold_cast_operand(c.context, c.env.layout, CastOp::BitCast, x, ty)
        .map(Operand::Constant)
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

/// `m_OneUse(m_BitCast(m_Value(X)))`: `X`.
fn one_use_bitcast(
    c: &Combiner,
    v: Operand,
) -> Option<Operand> {
    if !c.has_one_use(v) {
        return None;
    }
    let def = c.definition(v)?;
    let instruction = c.function.instruction(def);
    let [x] = instruction.operands[..] else { return None };
    (instruction.opcode == Opcode::Cast(CastOp::BitCast)).then_some(x)
}

/// `m_OneUse(m_BitCast(m_SpecificType(ty, X)))` with `!isa<Constant>(X)`: `X`.
fn one_use_bitcast_from(
    c: &Combiner,
    v: Operand,
    ty: TypeId,
) -> Option<Operand> {
    one_use_bitcast(c, v).filter(|&x| c.type_of(x) == ty && !matches!(x, Operand::Constant(_)))
}

// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/InstCombine/InstCombineCasts.cpp#L3089
/// `foldBitCastBitwiseLogic`: the type of a vector bitwise operation changed
/// where that removes a bitcast.
fn fold_bit_cast_bitwise_logic(
    c: &mut Combiner,
    inst: InstId,
) -> Option<Visit> {
    let dest_ty = c.function.instruction(inst).ty;
    let source = c.function.instruction(inst).operands[0];
    if !c.has_one_use(source) {
        return None;
    }
    let operation = c.definition(source)?;
    let Opcode::Binary(op @ (BinaryOp::And | BinaryOp::Or | BinaryOp::Xor)) = c.function.instruction(operation).opcode
    else {
        return None;
    };
    // This transform is restricted to vector types to avoid backend problems
    // caused by creating potentially illegal operations.
    let [lhs, rhs] = c.function.instruction(operation).operands[..] else { return None };
    if lanes(c, dest_ty).is_none() || lanes(c, c.type_of(source)).is_none() {
        return None;
    }
    let scalar = |c: &Combiner, ty: TypeId| match c.context.types.get(ty) {
        Type::Vector { element, .. } => *element,
        _ => ty,
    };
    let is_fp = |c: &Combiner, ty: TypeId| matches!(c.context.types.get(scalar(c, ty)), Type::Float(_));
    let is_int = |c: &Combiner, ty: TypeId| matches!(c.context.types.get(scalar(c, ty)), Type::Int(_));
    if is_fp(c, dest_ty) {
        // bitcast(logic(bitcast(X), bitcast(Y))) -> bitcast'(logic(bitcast'(X),
        // Y))
        let (x, y) = (one_use_bitcast(c, lhs)?, one_use_bitcast(c, rhs)?);
        let (x_ty, y_ty) = (c.type_of(x), c.type_of(y));
        if is_fp(c, x_ty) && is_int(c, y_ty) {
            let casted = c.create_cast(inst, CastOp::BitCast, lhs, y_ty, Flags::default());
            let new = c.create_binop(inst, op, casted, y, Flags::default());
            return Some(Visit::Replace(c.create_bit_or_pointer_cast(inst, new, dest_ty)));
        }
        if is_int(c, x_ty) && is_fp(c, y_ty) {
            let casted = c.create_cast(inst, CastOp::BitCast, rhs, x_ty, Flags::default());
            let new = c.create_binop(inst, op, casted, x, Flags::default());
            return Some(Visit::Replace(c.create_bit_or_pointer_cast(inst, new, dest_ty)));
        }
        return None;
    }
    if !is_int(c, dest_ty) {
        return None;
    }
    if let Some(x) = one_use_bitcast_from(c, lhs, dest_ty) {
        // bitcast(logic(bitcast(X), Y)) --> logic'(X, bitcast(Y))
        let casted = c.create_cast(inst, CastOp::BitCast, rhs, dest_ty, Flags::default());
        return Some(c.replace_with_new(inst, Opcode::Binary(op), dest_ty, vec![x, casted], Flags::default()));
    }
    if let Some(x) = one_use_bitcast_from(c, rhs, dest_ty) {
        // bitcast(logic(Y, bitcast(X))) --> logic'(bitcast(Y), X)
        let casted = c.create_cast(inst, CastOp::BitCast, lhs, dest_ty, Flags::default());
        return Some(c.replace_with_new(inst, Opcode::Binary(op), dest_ty, vec![casted, x], Flags::default()));
    }
    // Canonicalize vector bitcasts to come before vector bitwise logic with a
    // constant. This eases recognition of special constants for later ops.
    if matches!(rhs, Operand::Constant(_)) {
        // bitcast (logic X, C) --> logic (bitcast X, C')
        let casted = c.create_cast(inst, CastOp::BitCast, lhs, dest_ty, Flags::default());
        let casted_constant = c.create_cast(inst, CastOp::BitCast, rhs, dest_ty, Flags::default());
        return Some(c.replace_with_new(
            inst,
            Opcode::Binary(op),
            dest_ty,
            vec![casted, casted_constant],
            Flags::default(),
        ));
    }
    None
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

/// `m_ElementWiseBitCast(m_Value(X))`: `v` is a bitcast that keeps the lane
/// count, and `X` its operand.
fn element_wise_bitcast_source(
    c: &Combiner,
    q: &llrm_mir::valuetracking::Query,
    v: Operand,
) -> Option<Operand> {
    let (_, instruction, x) = pattern::cast(q, v, CastOp::BitCast)?;
    (lanes(c, c.type_of(x)) == lanes(c, instruction.ty)).then_some(x)
}

// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/InstCombine/InstCombineCasts.cpp#L3407
/// `foldCopySignIdioms`: `bitcast (or (and (bitcast X), signmask), Y)` with `Y`
/// not negative is `copysign (bitcast Y), X`.
fn fold_copy_sign_idioms(
    c: &mut Combiner,
    inst: InstId,
) -> Option<Operand> {
    let float_ty = c.function.instruction(inst).ty;
    let scalar = match c.context.types.get(float_ty) {
        Type::Vector { element, .. } => *element,
        _ => float_ty,
    };
    if !matches!(c.context.types.get(scalar), Type::Float(_)) {
        return None;
    }
    let source = c.function.instruction(inst).operands[0];
    // `m_ElementWiseBitCast`.
    if lanes(c, c.type_of(source)) != lanes(c, float_ty) {
        return None;
    }
    let (x, y) = {
        let q = query(c, Some(inst));
        // `m_c_Or(m_And(m_ElementWiseBitCast(m_Value(X)), m_SignMask()),
        // m_Value(Y))`.
        let (_, _, a, b) = pattern::binary(&q, source, BinaryOp::Or)?;
        let sign_of = |v: Operand| {
            let (_, _, bits, mask) = pattern::binary(&q, v, BinaryOp::And)?;
            if !pattern::sign_mask(&q, mask) {
                return None;
            }
            element_wise_bitcast_source(c, &q, bits)
        };
        let (x, y) = match sign_of(a) {
            Some(x) => (x, b),
            None => (sign_of(b)?, a),
        };
        if c.type_of(x) != float_ty || !is_known_non_negative(&q, y, 0) {
            return None;
        }
        (x, y)
    };
    let magnitude = c.create_cast(inst, CastOp::BitCast, y, float_ty, Flags::default());
    let name = format!("llvm.copysign.{}", llrm_mir::intrinsics::mangle(&c.context.types, float_ty));
    Some(c.create_intrinsic_named(inst, &name, float_ty, &[magnitude, x]))
}

#[cfg(test)]
#[path = "combine_bitcast_tests.rs"]
mod tests;
