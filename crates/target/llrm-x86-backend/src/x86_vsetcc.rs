//! `LowerVSETCC` on SSE2 ([L24668][pin]). `v2i64`: `pcmpgtq` (SSE4.2) and
//! `pcmpeqq` (SSE4.1) are missing, so the compare is made of `pcmpgtd` and
//! `pcmpeqd` on the 32-bit halves, `pshufd` to line the halves up, and `pand`,
//! `por`. 8, 16 and 32-bit lanes: `pcmpeq`/`pcmpgt`, an unsigned order by
//! `pminub`/`psubus` where the pin has them, else by flipping the sign bits.
//!
//! [pin]:
//! https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L24668

use llrm_codegen::backend::selectiondag::dag::{SDValue, SelectionDAG};
use llrm_codegen::backend::selectiondag::isd::{CondCode, ISD};
use llrm_codegen::backend::selectiondag::known_bits::{masked_value_is_zero, num_sign_bits};
use llrm_codegen::backend::selectiondag::mvt::EVT;

use super::x86_lowering::{reinterpreted, v128, x86isd};

/// The lanes of `value` picked by `order`, which names four doublewords
/// (`pshufd`).
fn shuffle_dwords(
    dag: &mut SelectionDAG,
    value: SDValue,
    order: [u8; 4],
) -> SDValue {
    let immediate = order.iter().rev().fold(0u128, |all, &lane| all << 2 | u128::from(lane));
    let immediate = dag.get_constant_with(immediate, EVT::I8, true, false);
    dag.get_node(x86isd::PSHUFD, v128(32), &[value, immediate])
}

/// The sign bit of every lane is known zero.
fn sign_bit_is_zero(
    dag: &SelectionDAG,
    value: SDValue,
) -> bool {
    masked_value_is_zero(dag, value, 1 << 63)
}

/// `lhs <cond> rhs` of two `v2i64`, `cond` an integer code.
pub(crate) fn lower_v2i64_setcc(
    dag: &mut SelectionDAG,
    mut lhs: SDValue,
    mut rhs: SDValue,
    mut cond: CondCode,
) -> SDValue {
    let (quads, dwords) = (v128(64), v128(32));
    // A limit constant forms `pcmpgt` and saves the not of `pcmpeq`.
    if cond == CondCode::SetNe && dag.opcode(rhs) == ISD::BuildVector {
        if let Some(value) = dag.const_or_splat(rhs).map(|bits| bits as u64 as i64) {
            if value == i64::MIN || (value == 0 && sign_bit_is_zero(dag, lhs)) {
                cond = CondCode::SetGt;
            } else if value == i64::MAX {
                cond = CondCode::SetLt;
            }
        }
    }
    // Both operands non-negative: an unsigned order is the signed one.
    let flip_signs = cond.is_unsigned_int() && !(sign_bit_is_zero(dag, lhs) && sign_bit_is_zero(dag, rhs));
    let equality = matches!(cond, CondCode::SetEq | CondCode::SetNe);
    let swap = matches!(
        cond,
        CondCode::SetLt | CondCode::SetULt | CondCode::SetGe | CondCode::SetUGe
    );
    let invert = cond == CondCode::SetNe || (cond != CondCode::SetEq && cond.true_when_equal());
    if swap {
        std::mem::swap(&mut lhs, &mut rhs);
    }
    let result = if equality {
        // `pcmpeqd`, both halves of a lane must be equal.
        let (a, b) = (reinterpreted(dag, dwords, lhs), reinterpreted(dag, dwords, rhs));
        let equal = dag.get_node(x86isd::PCMPEQ, dwords, &[a, b]);
        let swapped = shuffle_dwords(dag, equal, [1, 0, 3, 2]);
        dag.get_node(ISD::And, dwords, &[equal, swapped])
    } else {
        greater_than(dag, lhs, rhs, flip_signs, invert)
    };
    let result = if invert { dag.get_not(result, dwords) } else { result };
    reinterpreted(dag, quads, result)
}

/// `lhs > rhs` as `v4i32` lanes in pairs: the sign test of one operand, a
/// compare of the low halves when both are sign extended from 32 bits, or
/// `hi1 > hi2 | (hi1 == hi2 & lo1 > lo2)`.
fn greater_than(
    dag: &mut SelectionDAG,
    mut lhs: SDValue,
    mut rhs: SDValue,
    flip_signs: bool,
    invert: bool,
) -> SDValue {
    let dwords = v128(32);
    let plain = !flip_signs && !invert;
    // The high halves decide: the compare of the odd lanes, twice.
    let by_high = |dag: &mut SelectionDAG, a: SDValue, b: SDValue| {
        let greater = dag.get_node(x86isd::PCMPGT, dwords, &[a, b]);
        shuffle_dwords(dag, greater, [1, 1, 3, 3])
    };
    // `0 > x` and `x > -1` are the sign of `x`.
    if plain && dag.is_build_vector_all(lhs, false) {
        let zero = dag.get_constant(0, dwords);
        let x = reinterpreted(dag, dwords, rhs);
        return by_high(dag, zero, x);
    }
    if plain && dag.is_build_vector_all(rhs, true) {
        let x = reinterpreted(dag, dwords, lhs);
        let ones = dag.get_all_ones_constant(dwords);
        return by_high(dag, x, ones);
    }
    // Both operands fit 32 bits: the compare of the low halves.
    if plain && num_sign_bits(dag, lhs) > 32 && num_sign_bits(dag, rhs) > 32 {
        let (a, b) = (reinterpreted(dag, dwords, lhs), reinterpreted(dag, dwords, rhs));
        let greater = dag.get_node(x86isd::PCMPGT, dwords, &[a, b]);
        return shuffle_dwords(dag, greater, [0, 0, 2, 2]);
    }
    // `pcmpgtd` is signed: an unsigned order flips the sign of the high
    // halves; the low halves are always unsigned, so their sign flips too.
    let sign_bits = if flip_signs { 0x8000_0000_8000_0000 } else { 0x0000_0000_8000_0000 };
    let flip = dag.get_constant(sign_bits, v128(64));
    lhs = dag.get_node(ISD::Xor, v128(64), &[lhs, flip]);
    rhs = dag.get_node(ISD::Xor, v128(64), &[rhs, flip]);
    let (a, b) = (reinterpreted(dag, dwords, lhs), reinterpreted(dag, dwords, rhs));
    let greater = dag.get_node(x86isd::PCMPGT, dwords, &[a, b]);
    let equal = dag.get_node(x86isd::PCMPEQ, dwords, &[a, b]);
    let equal_high = shuffle_dwords(dag, equal, [1, 1, 3, 3]);
    let greater_low = shuffle_dwords(dag, greater, [0, 0, 2, 2]);
    let greater_high = shuffle_dwords(dag, greater, [1, 1, 3, 3]);
    let tie = dag.get_node(ISD::And, dwords, &[equal_high, greater_low]);
    dag.get_node(ISD::Or, dwords, &[tie, greater_high])
}

/// `incDecVectorConstant` (L24581): `value` with every lane one more or less,
/// none wrapping; a lane that is not a constant refuses.
fn inc_dec_vector_constant(
    dag: &mut SelectionDAG,
    value: SDValue,
    increment: bool,
) -> Option<SDValue> {
    let vt = dag.value_type(value);
    let lanes = super::x86_vshift::constant_lanes(dag, value)?;
    let bits = vt.element().size_in_bits();
    let max = if bits == 128 { u128::MAX } else { (1u128 << bits) - 1 };
    let mut moved = Vec::with_capacity(lanes.len());
    for lane in lanes {
        let lane = lane?;
        if (increment && lane == max) || (!increment && lane == 0) {
            return None;
        }
        moved.push(Some(if increment { lane + 1 } else { lane - 1 }));
    }
    Some(super::x86_vshift::constant_vector(dag, vt, &moved))
}

/// `LowerVSETCCWithSUBUS` (L24613): `usubsat` and `pcmpeq` against zero, for
/// the unsigned orders of 8 and 16-bit lanes.
fn setcc_with_subus(
    dag: &mut SelectionDAG,
    mut lhs: SDValue,
    mut rhs: SDValue,
    cond: CondCode,
) -> Option<SDValue> {
    let vt = dag.value_type(lhs);
    if !matches!(vt.element().size_in_bits(), 8 | 16) {
        return None;
    }
    match cond {
        // Against a constant this is a `ule`, which needs no swap, so the
        // constant stays in its register (the pin does it before AVX only; x86
        // here has none).
        CondCode::SetULt => rhs = inc_dec_vector_constant(dag, rhs, false)?,
        // `X > C` is `C+1 >= X`: `usubsat(C+1, X) == 0` and no second constant.
        CondCode::SetUGt => {
            let moved = inc_dec_vector_constant(dag, rhs, true)?;
            rhs = lhs;
            lhs = moved;
        }
        CondCode::SetUGe => std::mem::swap(&mut lhs, &mut rhs),
        CondCode::SetULe => {}
        _ => return None,
    }
    let saturated = dag.get_node(ISD::USubSat, vt, &[lhs, rhs]);
    let zero = dag.get_constant(0, vt.element());
    let zeros = dag.get_splat_build_vector(vt, zero);
    Some(dag.get_node(x86isd::PCMPEQ, vt, &[saturated, zeros]))
}

/// `LowerVSETCC` of the integer lanes SSE2 compares (8, 16, 32 bits) from the
/// limit-constant rule (L25046) on: the `pcmpeq` or `pcmpgt` that holds the
/// order, and whether its lanes mean the opposite (`ne`, `ge`, `le`).
pub(crate) fn lower_small_int_setcc(
    dag: &mut SelectionDAG,
    mut lhs: SDValue,
    mut rhs: SDValue,
    mut cond: CondCode,
) -> Option<(SDValue, bool)> {
    let vt = dag.value_type(lhs);
    let bits = vt.element().size_in_bits();
    if !vt.element().is_integer() || vt.size_in_bits() != 128 || !matches!(bits, 8 | 16 | 32) {
        return None;
    }
    let sign = 1u128 << (bits - 1);
    // A limit constant forms `pcmpgt` and saves the not of `pcmpeq`.
    if cond == CondCode::SetNe && dag.opcode(rhs) == ISD::BuildVector {
        if let Some(value) = dag.const_or_splat(rhs) {
            if value == sign || (value == 0 && masked_value_is_zero(dag, lhs, sign)) {
                cond = CondCode::SetGt;
            } else if value == sign - 1 {
                cond = CondCode::SetLt;
            }
        }
    }
    // Both operands non-negative: an unsigned order is the signed one.
    let flip_signs =
        cond.is_unsigned_int() && !(masked_value_is_zero(dag, lhs, sign) && masked_value_is_zero(dag, rhs, sign));
    // `umin`/`umax` and `pcmpeq` (L24960). Only `v16i8` holds `umin` on SSE2.
    if cond.is_unsigned_int() && (flip_signs || cond.true_when_equal()) && bits == 8 {
        if cond == CondCode::SetUGt {
            if let Some(moved) = inc_dec_vector_constant(dag, rhs, true) {
                (rhs, cond) = (moved, CondCode::SetUGe);
            }
        }
        if cond == CondCode::SetULt {
            if let Some(moved) = inc_dec_vector_constant(dag, rhs, false) {
                (rhs, cond) = (moved, CondCode::SetULe);
            }
        }
        let (op, invert) = match cond {
            CondCode::SetUGt => (ISD::UMin, true),
            CondCode::SetULe => (ISD::UMin, false),
            CondCode::SetULt => (ISD::UMax, true),
            _ => (ISD::UMax, false),
        };
        let extreme = dag.get_node(op, vt, &[lhs, rhs]);
        return Some((dag.get_node(x86isd::PCMPEQ, vt, &[lhs, extreme]), invert));
    }
    if flip_signs {
        if let Some(found) = setcc_with_subus(dag, lhs, rhs, cond) {
            return Some((found, false));
        }
    }
    let swap = matches!(
        cond,
        CondCode::SetLt | CondCode::SetULt | CondCode::SetGe | CondCode::SetUGe
    );
    let invert = cond == CondCode::SetNe || (!matches!(cond, CondCode::SetEq) && cond.true_when_equal());
    if swap {
        std::mem::swap(&mut lhs, &mut rhs);
    }
    if flip_signs {
        let top = dag.get_constant(sign, vt.element());
        let mask = dag.get_splat_build_vector(vt, top);
        lhs = dag.get_node(ISD::Xor, vt, &[lhs, mask]);
        rhs = dag.get_node(ISD::Xor, vt, &[rhs, mask]);
    }
    let op = if matches!(cond, CondCode::SetEq | CondCode::SetNe) { x86isd::PCMPEQ } else { x86isd::PCMPGT };
    Some((dag.get_node(op, vt, &[lhs, rhs]), invert))
}
