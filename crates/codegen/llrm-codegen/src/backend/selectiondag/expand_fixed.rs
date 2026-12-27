//! `TargetLowering::expandFixedPointMul`
//! ([L12704](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp#L12704))
//! and `expandShlSat`
//! ([L12541](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp#L12541)),
//! and `expandCMP`
//! ([L12505](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp#L12505)),
//! for the operation legalizer.
//!
//! The vector forms are not translated; this target has no vector types.

use super::actions::TargetLowering;
use super::dag::{SDValue, SelectionDAG};
use super::isd::{CondCode, ISD};
use super::legalize_dag::Hooks;
use super::mvt::EVT;

fn mask(bits: u32) -> u128 {
    if bits == 128 { u128::MAX } else { (1u128 << bits) - 1 }
}

/// `expandFixedPointMul` for `SMULFIX`, `UMULFIX`, `SMULFIXSAT` and
/// `UMULFIXSAT`.
pub fn expand_fixed_point_mul<H: Hooks>(
    dag: &mut SelectionDAG,
    tli: &TargetLowering,
    hooks: &mut H,
    node: SDValue,
) -> Option<SDValue> {
    let op = dag.opcode(node);
    let (lhs, rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    let vt = dag.value_type(node);
    let scale = dag.constant(dag.operand(node, 2))? as u32;
    let saturating = matches!(op, ISD::SMulFixSat | ISD::UMulFixSat);
    let signed = matches!(op, ISD::SMulFix | ISD::SMulFixSat);
    let bool_vt = tli.types.set_cc_result_type(vt);
    let bits = vt.size_in_bits();
    let (min, max) = (1u128 << (bits - 1), (1u128 << (bits - 1)) - 1);

    if scale == 0 {
        // [us]mul.fix(a, b, 0) -> mul(a, b)
        if !saturating {
            if tli.is_operation_legal_or_custom(ISD::Mul, vt) {
                return Some(dag.get_node(ISD::Mul, vt, &[lhs, rhs]));
            }
        } else if signed && tli.is_operation_legal_or_custom(ISD::SMulO, vt) {
            let product = dag.get_node_multi(ISD::SMulO, &[vt, bool_vt], &[lhs, rhs]);
            let overflow = SDValue { node: product.node, res: 1 };
            let zero = dag.get_constant(0, vt);
            let (sat_min, sat_max) = (dag.get_constant(min, vt), dag.get_constant(max, vt));
            // The inputs' xor: sign bit clear, the product is positive.
            let xor = dag.get_node(ISD::Xor, vt, &[lhs, rhs]);
            let negative = dag.get_setcc(bool_vt, xor, zero, CondCode::SetLt);
            let saturated = dag.get_select(vt, negative, sat_min, sat_max);
            return Some(dag.get_select(vt, overflow, saturated, product));
        } else if !signed && tli.is_operation_legal_or_custom(ISD::UMulO, vt) {
            let product = dag.get_node_multi(ISD::UMulO, &[vt, bool_vt], &[lhs, rhs]);
            let overflow = SDValue { node: product.node, res: 1 };
            let sat_max = dag.get_all_ones_constant(vt);
            return Some(dag.get_select(vt, overflow, sat_max, product));
        }
    }

    // Select `sat` when `a <cc> b`, else `value` (`getSelectCC`).
    let saturating_select = |dag: &mut SelectionDAG, a, b, sat, value, cc| {
        let test = dag.get_setcc(bool_vt, a, b, cc);
        dag.get_select(vt, test, sat, value)
    };

    let (lo_hi, high_only) = if signed { (ISD::SMulLoHi, ISD::MulHS) } else { (ISD::UMulLoHi, ISD::MulHU) };
    let wide = EVT::integer(2 * bits);
    let (lo, hi) = if tli.is_operation_legal_or_custom(lo_hi, vt) {
        let both = dag.get_node_multi(lo_hi, &[vt, vt], &[lhs, rhs]);
        (both, SDValue { node: both.node, res: 1 })
    } else if tli.is_operation_legal_or_custom(high_only, vt) {
        (dag.get_node(ISD::Mul, vt, &[lhs, rhs]), dag.get_node(high_only, vt, &[lhs, rhs]))
    } else if tli.is_operation_legal_or_custom(ISD::Mul, wide)
        || (tli.types.is_type_legal(wide) && tli.libcall_name(ISD::Mul, wide).is_some())
    {
        // A multiplication in a wider type.
        //
        // DEVIATE SIGNED-WIDE-PRODUCT: also where that type is legal and
        // multiplies by a routine. The pin leaves it to `forceExpandWideMUL`,
        // which passes the routine sign words a call of the type's own never
        // takes.
        let extend = if signed { ISD::SignExtend } else { ISD::ZeroExtend };
        let (l, r) = (dag.get_node(extend, wide, &[lhs]), dag.get_node(extend, wide, &[rhs]));
        let product = dag.get_node(ISD::Mul, wide, &[l, r]);
        let lo = dag.get_node(ISD::Truncate, vt, &[product]);
        let by = dag.get_constant(u128::from(bits), EVT::I8);
        let shifted = dag.get_node(ISD::Sra, wide, &[product, by]);
        (lo, dag.get_node(ISD::Truncate, vt, &[shifted]))
    } else {
        force_expand_wide_mul(dag, tli, hooks, signed, lhs, rhs)
    };

    // The scale is the whole width: just the top half, which cannot overflow.
    if scale == bits {
        return Some(hi);
    }

    // Both operands are scaled, so shift the product right by the scale.
    let amount = dag.get_constant(u128::from(scale), EVT::I8);
    let result = dag.get_node(ISD::FShr, vt, &[hi, lo, amount]);
    if !saturating {
        return Some(result);
    }

    if !signed {
        // Overflowed if the upper (width - scale) bits are not all zero:
        // `hi > (1 << scale) - 1`.
        let low_mask = dag.get_constant(mask(scale), vt);
        let sat_max = dag.get_all_ones_constant(vt);
        return Some(saturating_select(dag, hi, low_mask, sat_max, result, CondCode::SetUGt));
    }

    // Overflowed if the upper (width - scale + 1) bits are not all ones or
    // all zeroes.
    let (sat_min, sat_max) = (dag.get_constant(min, vt), dag.get_constant(max, vt));
    if scale == 0 {
        let by = dag.get_constant(u128::from(bits - 1), EVT::I8);
        let sign = dag.get_node(ISD::Sra, vt, &[lo, by]);
        let overflow = dag.get_setcc(bool_vt, hi, sign, CondCode::SetNe);
        // Negative wide product saturates to the minimum, positive to the
        // maximum, but only if it overflowed.
        let zero = dag.get_constant(0, vt);
        let if_overflow = saturating_select(dag, hi, zero, sat_min, sat_max, CondCode::SetLt);
        return Some(dag.get_select(vt, overflow, if_overflow, result));
    }

    // `hi > (1 << (scale - 1)) - 1` saturates to the maximum, and
    // `hi < (-1 << (scale - 1))` to the minimum.
    let low_mask = dag.get_constant(mask(scale - 1), vt);
    let high_mask = dag.get_constant(mask(bits) & !mask(scale - 1), vt);
    let result = saturating_select(dag, hi, low_mask, sat_max, result, CondCode::SetGt);
    Some(saturating_select(dag, hi, high_mask, sat_min, result, CondCode::SetLt))
}

/// `expandShlSat`: the shift, and the saturated value where shifting back
/// does not return the operand.
pub fn expand_shl_sat(
    dag: &mut SelectionDAG,
    tli: &TargetLowering,
    node: SDValue,
) -> SDValue {
    let signed = dag.opcode(node) == ISD::SShlSat;
    let (lhs, rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    let vt = dag.value_type(node);
    let bits = vt.size_in_bits();
    let bool_vt = tli.types.set_cc_result_type(vt);
    // The amount is the node's own: the builder gave it the target's shift
    // type (a byte on x86, the value's width on wasm).
    let amount = rhs;
    let result = dag.get_node(ISD::Shl, vt, &[lhs, amount]);
    let original = dag.get_node(if signed { ISD::Sra } else { ISD::Srl }, vt, &[result, amount]);
    let saturated = if signed {
        let (min, max) = (1u128 << (bits - 1), (1u128 << (bits - 1)) - 1);
        let (sat_min, sat_max) = (dag.get_constant(min, vt), dag.get_constant(max, vt));
        let zero = dag.get_constant(0, vt);
        let negative = dag.get_setcc(bool_vt, lhs, zero, CondCode::SetLt);
        dag.get_select(vt, negative, sat_min, sat_max)
    } else {
        dag.get_all_ones_constant(vt)
    };
    let overflowed = dag.get_setcc(bool_vt, lhs, original, CondCode::SetNe);
    dag.get_select(vt, overflowed, saturated, result)
}

/// `expandCMP` for `SCMP` and `UCMP`: `(lhs > rhs) - (lhs < rhs)` in the
/// boolean type, or two selects when the boolean is one bit wide or its high
/// bits are undefined. (`preferSelectsOverBooleanArithmetic` is false for the
/// targets that reach this.)
pub fn expand_cmp(
    dag: &mut SelectionDAG,
    tli: &TargetLowering,
    node: SDValue,
) -> SDValue {
    use super::dag::BooleanContents;
    let unsigned = dag.opcode(node) == ISD::UCmp;
    let (lhs, rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    let vt = dag.value_type(lhs);
    let result = dag.value_type(node);
    let bool_vt = tli.types.set_cc_result_type(vt);
    let (lt, gt) = if unsigned { (CondCode::SetULt, CondCode::SetUGt) } else { (CondCode::SetLt, CondCode::SetGt) };
    let mut is_lt = dag.get_setcc(bool_vt, lhs, rhs, lt);
    let mut is_gt = dag.get_setcc(bool_vt, lhs, rhs, gt);
    if bool_vt.size_in_bits() == 1 {
        let (one, zero) = (dag.get_constant(1, result), dag.get_constant(0, result));
        let zero_or_one = dag.get_select(result, is_gt, one, zero);
        let minus_one = dag.get_all_ones_constant(result);
        return dag.get_select(result, is_lt, minus_one, zero_or_one);
    }
    if dag.config().boolean_contents == BooleanContents::ZeroOrNegativeOne {
        std::mem::swap(&mut is_gt, &mut is_lt);
    }
    let difference = dag.get_node(ISD::Sub, bool_vt, &[is_gt, is_lt]);
    dag.get_sext_or_trunc(difference, result)
}

/// `forceExpandWideMUL` ([L12637][wide]): the product of two `lhs`-wide values
/// as two `lhs`-wide words, `(low, high)`: the target's routine for the
/// double-width multiply where it names one (`RTLIB::MUL_I64` for an `i32`),
/// else [`force_expand_multiply`]. The routine takes the operands as their
/// halves (the sign word of each for a signed product, else zero) in the data
/// layout's order and returns the halves in the same order.
///
/// A target that names the routine but cannot call it (`make_lib_call_parts`
/// is `None`) gets the inline expansion: the pin has no such target.
///
/// [wide]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp#L12637
pub fn force_expand_wide_mul<H: Hooks>(
    dag: &mut SelectionDAG,
    tli: &TargetLowering,
    hooks: &mut H,
    signed: bool,
    lhs: SDValue,
    rhs: SDValue,
) -> (SDValue, SDValue) {
    let vt = dag.value_type(lhs);
    let bits = vt.size_in_bits();
    let in_order = |hooks: &H, parts: Vec<SDValue>| match parts[..] {
        [first, second] if hooks.little_endian() => Some((first, second)),
        [first, second] => Some((second, first)),
        _ => None,
    };
    // DEVIATE SIGNED-WIDE-PRODUCT (owner z80, exit 2027-03-25): the target's
    // routine for the wide product of two such values (`__mulhisi3`), which the
    // pin has no name for.
    let widening = if signed { ISD::SMulLoHi } else { ISD::UMulLoHi };
    if let Some(name) = tli.libcall_name(widening, vt)
        && let Some(parts) = hooks.make_lib_call_parts(dag, name, &[lhs, rhs], &[vt, vt], signed)
        && let Some(product) = in_order(hooks, parts)
    {
        return product;
    }
    if let Some(name) = tli.libcall_name(ISD::Mul, EVT::integer(2 * bits)) {
        let (hi_lhs, hi_rhs) = if signed {
            let shift = dag.get_constant(u128::from(bits - 1), EVT::I8);
            (dag.get_node(ISD::Sra, vt, &[lhs, shift]), dag.get_node(ISD::Sra, vt, &[rhs, shift]))
        } else {
            (dag.get_constant(0, vt), dag.get_constant(0, vt))
        };
        let little = hooks.little_endian();
        let args = if little { [lhs, hi_lhs, rhs, hi_rhs] } else { [hi_lhs, lhs, hi_rhs, rhs] };
        if let Some(parts) = hooks.make_lib_call_parts(dag, name, &args, &[vt, vt], signed)
            && let Some(product) = in_order(hooks, parts)
        {
            return product;
        }
    }
    force_expand_multiply(dag, signed, lhs, rhs)
}

/// `forceExpandMultiply` ([L12579][pin]) with no high operands: the product of
/// two `lhs`-wide values as two `lhs`-wide words, from Hacker's Delight (the
/// arithmetic right shifts carry the signs for a signed product).
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp#L12579
pub fn force_expand_multiply(
    dag: &mut SelectionDAG,
    signed: bool,
    lhs: SDValue,
    rhs: SDValue,
) -> (SDValue, SDValue) {
    let vt = dag.value_type(lhs);
    let bits = vt.size_in_bits();
    let half = bits / 2;
    let mask = dag.get_constant(mask(half), vt);
    let shift = dag.get_constant(u128::from(half), EVT::I8);
    let (ll, rl) = (dag.get_node(ISD::And, vt, &[lhs, mask]), dag.get_node(ISD::And, vt, &[rhs, mask]));
    let t = dag.get_node(ISD::Mul, vt, &[ll, rl]);
    let tl = dag.get_node(ISD::And, vt, &[t, mask]);
    // Always an unsigned shift.
    let th = dag.get_node(ISD::Srl, vt, &[t, shift]);
    let shift_op = if signed { ISD::Sra } else { ISD::Srl };
    let (lh, rh) = (dag.get_node(shift_op, vt, &[lhs, shift]), dag.get_node(shift_op, vt, &[rhs, shift]));
    let lh_rl = dag.get_node(ISD::Mul, vt, &[lh, rl]);
    let u = dag.get_node(ISD::Add, vt, &[lh_rl, th]);
    let ul = dag.get_node(ISD::And, vt, &[u, mask]);
    let uh = dag.get_node(shift_op, vt, &[u, shift]);
    let ll_rh = dag.get_node(ISD::Mul, vt, &[ll, rh]);
    let v = dag.get_node(ISD::Add, vt, &[ll_rh, ul]);
    let vh = dag.get_node(shift_op, vt, &[v, shift]);
    let v_up = dag.get_node(ISD::Shl, vt, &[v, shift]);
    let lo = dag.get_node(ISD::Add, vt, &[tl, v_up]);
    let lh_rh = dag.get_node(ISD::Mul, vt, &[lh, rh]);
    let carries = dag.get_node(ISD::Add, vt, &[uh, vh]);
    (lo, dag.get_node(ISD::Add, vt, &[lh_rh, carries]))
}
