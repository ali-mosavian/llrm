//! `LowerVSETCC` of `v2i64` lanes on SSE2 ([L24668][pin]): `pcmpgtq` (SSE4.2)
//! and `pcmpeqq` (SSE4.1) are missing, so the compare is made of `pcmpgtd` and
//! `pcmpeqd` on the 32-bit halves, `pshufd` to line the halves up, and `pand`,
//! `por`.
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
