//! `lowerVECTOR_SHUFFLE` for the 128-bit integer vectors on SSE2, the
//! compaction masks only ([L16370][pin]): a shuffle that keeps every 2nd, 4th
//! or 8th lane, which is how a vector of wide lanes is truncated.
//!
//! - `lowerShuffleWithPACK`: the mask is `packus`/`packss` of the inputs when
//!   their high bits are known zero (bytes: always, by the mask below) or all
//!   sign bits, repeated down to the lane width;
//! - `lowerV16I8Shuffle`'s compaction: the dropped bytes cleared by an `and`,
//!   then `packuswb` (twice for a stride of 4, three times for 8); an odd lane
//!   selection is `psrlw 8` first.
//!
//! The rest of `lowerVECTOR_SHUFFLE` is DEVIATE X86V3, narrowed: any other
//! mask, a splat, and a mask with one lane used, are not lowered here and stay
//! `Expand` (the lanes go through the stack); the pin's earlier lowerings
//! (shift, rotate, unpack, broadcast, zero-extend) would take some masks of
//! one or two lanes before the pack. `isTargetShuffleEquivalent` compares
//! indices only (no `IsElementEquivalent`).
//!
//! [pin]:
//! https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L11246

use llrm_codegen::backend::selectiondag::dag::{SDValue, SelectionDAG};
use llrm_codegen::backend::selectiondag::isd::ISD;
use llrm_codegen::backend::selectiondag::known_bits::{masked_value_is_zero, num_sign_bits};
use llrm_codegen::backend::selectiondag::mvt::{EVT, MVT};

use super::x86_lowering::{reinterpreted, v128, x86isd};

/// `lowerVECTOR_SHUFFLE` of a `v16i8` or `v8i16`.
pub(super) fn lower_vector_shuffle(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let (v1, v2) = (dag.operand(node, 0), dag.operand(node, 1));
    let mask = dag.shuffle_mask(node).to_vec();
    if !matches!(vt, EVT::Simple(MVT::V16I8 | MVT::V8I16)) || !defines_two_sources(&mask) {
        return None;
    }
    lower_shuffle_with_pack(dag, vt, v1, v2, &mask).or_else(|| {
        if vt == v128(8) {
            lower_v16i8_compaction(dag, v1, v2, &mask)
        } else {
            lower_v8i16_compaction(dag, v1, v2, &mask)
        }
    })
}

/// Whether `lower_vector_shuffle` lowers `mask` of `vt` whatever its inputs
/// are: the shuffles the combiner may form from a `BUILD_VECTOR` without
/// making it dearer (any other goes through the stack as the lanes did).
pub(super) fn lowers_in_registers(
    vt: EVT,
    mask: &[i32],
) -> bool {
    if !matches!(vt, EVT::Simple(MVT::V16I8 | MVT::V8I16)) || !defines_two_sources(mask) {
        return false;
    }
    if vt == v128(16) {
        return can_lower_by_dropping_elements(mask, true, false) == 1;
    }
    let single = mask.iter().all(|&at| at < mask.len() as i32);
    can_lower_by_dropping_elements(mask, true, single) != 0 || can_lower_by_dropping_elements(mask, false, single) == 1
}

/// `lowerV8I16Shuffle`'s compaction of every other word, SSE2 without
/// `pshufb`: each doubleword sign-extended from its low word (`pslld 16`,
/// `psrad 16`), so `packssdw` keeps it.
fn lower_v8i16_compaction(
    dag: &mut SelectionDAG,
    v1: SDValue,
    v2: SDValue,
    mask: &[i32],
) -> Option<SDValue> {
    if can_lower_by_dropping_elements(mask, true, false) != 1 {
        return None;
    }
    let (doublewords, sixteen) = (v128(32), dag.get_constant_with(16, EVT::I8, true, false));
    let extended = |dag: &mut SelectionDAG, value: SDValue| {
        let value = reinterpreted(dag, doublewords, value);
        let left = dag.get_node(x86isd::VSHLI, doublewords, &[value, sixteen]);
        dag.get_node(x86isd::VSRAI, doublewords, &[left, sixteen])
    };
    let a = extended(dag, v1);
    let b = if dag.is_undef(v2) { a } else { extended(dag, v2) };
    Some(dag.get_node(x86isd::PACKSS, v128(16), &[a, b]))
}

/// At least two lanes of different sources: one lane is a broadcast, a move or
/// an insert, which the pin lowers before it looks for a pack.
fn defines_two_sources(mask: &[i32]) -> bool {
    let mut defined = mask.iter().filter(|&&at| at >= 0);
    defined.next().is_some_and(|first| defined.any(|at| at != first))
}

/// `createPackShuffleMask`: the lanes a `NUM_STAGES`-fold pack of two
/// inputs, or of one twice, keeps.
fn create_pack_shuffle_mask(
    vt: EVT,
    unary: bool,
    stages: u32,
) -> Vec<i32> {
    let lanes = vt.lanes();
    let offset = if unary { 0 } else { lanes };
    let mut mask = Vec::new();
    for _ in 0..1u32 << (stages - 1) {
        for second in [0, offset] {
            mask.extend((0..lanes).step_by(1 << stages).map(|lane| (lane + second) as i32));
        }
    }
    mask
}

fn peek_through_bitcasts(
    dag: &SelectionDAG,
    mut value: SDValue,
) -> SDValue {
    while dag.opcode(value) == ISD::BitCast {
        value = dag.operand(value, 0);
    }
    value
}

/// The bits of one lane of a vector, or of a scalar.
fn lane_bits(
    dag: &SelectionDAG,
    value: SDValue,
) -> u32 {
    let vt = dag.value_type(value);
    if vt.is_vector() { vt.element().size_in_bits() } else { vt.size_in_bits() }
}

/// A pack of the lanes (`SRC_BITS` wide) of both inputs: `Some` with the
/// opcode and the inputs, seen through their bitcasts, when `packus` loses no
/// bit (no SSE4.1 here: only for bytes) or `packss` saturates none.
fn match_pack(
    dag: &SelectionDAG,
    n1: SDValue,
    n2: SDValue,
    src_bits: u32,
    dst_bits: u32,
) -> Option<(ISD, SDValue, SDValue)> {
    let (n1, n2) = (peek_through_bitcasts(dag, n1), peek_through_bitcasts(dag, n2));
    let zero = |value: SDValue| dag.const_or_splat(value) == Some(0);
    let ones = |value: SDValue, bits: u32| dag.const_or_splat(value) == Some((1u128 << bits) - 1);
    let fits = |value: SDValue| dag.is_undef(value) || zero(value) || lane_bits(dag, value) == src_bits;
    if !fits(n1) || !fits(n2) {
        return None;
    }
    let packed_bits = src_bits - dst_bits;
    if dst_bits == 8 {
        let high = ((1u128 << src_bits) - 1) ^ ((1u128 << dst_bits) - 1);
        let clear = |value: SDValue| dag.is_undef(value) || zero(value) || masked_value_is_zero(dag, value, high);
        if clear(n1) && clear(n2) {
            return Some((x86isd::PACKUS, n1, n2));
        }
    }
    let signs = |value: SDValue| {
        dag.is_undef(value) || zero(value) || ones(value, src_bits) || num_sign_bits(dag, value) > packed_bits
    };
    (signs(n1) && signs(n2)).then_some((x86isd::PACKSS, n1, n2))
}

/// `matchShuffleWithPACK` then `lowerShuffleWithPACK`: pack down to the lane
/// width in as many steps as the mask drops lanes.
fn lower_shuffle_with_pack(
    dag: &mut SelectionDAG,
    vt: EVT,
    v1: SDValue,
    v2: SDValue,
    mask: &[i32],
) -> Option<SDValue> {
    let elt_bits = vt.element().size_in_bits();
    let max_stages = (64 / elt_bits).ilog2();
    let equivalent = |expected: &[i32]| mask.iter().zip(expected).all(|(&at, &want)| at < 0 || at == want);
    let mut found = None;
    'stages: for stages in 1..=max_stages {
        let src_bits = elt_bits << stages;
        for unary in [false, true] {
            if equivalent(&create_pack_shuffle_mask(vt, unary, stages)) {
                let second = if unary { v1 } else { v2 };
                if let Some((opcode, a, b)) = match_pack(dag, v1, second, src_bits, elt_bits) {
                    found = Some((opcode, a, b, src_bits));
                    break 'stages;
                }
            }
        }
    }
    let (opcode, mut a, mut b, mut current_bits) = found?;
    // Pack to the largest type possible: the bytes of words, the words of
    // doublewords only for `packss` (`packusdw` is SSE4.1).
    let max_pack_bits = if current_bits > 16 && opcode == x86isd::PACKSS { 32 } else { 16 };
    let mut result = None;
    for _ in 0..(current_bits / elt_bits).ilog2() {
        let src_bits = max_pack_bits.min(current_bits);
        let src = v128(src_bits);
        let dst = v128(src_bits / 2);
        let (x, y) = (reinterpreted(dag, src, a), reinterpreted(dag, src, b));
        let packed = dag.get_node(opcode, dst, &[x, y]);
        (a, b) = (packed, packed);
        result = Some(packed);
        current_bits /= 2;
    }
    result.map(|packed| reinterpreted(dag, vt, packed))
}

/// `canLowerByDroppingElements`: `N` when the defined lanes are every
/// `2^N`-th from the even (or odd) one, the least such `N` of 1 to 3, else 0.
fn can_lower_by_dropping_elements(
    mask: &[i32],
    match_even: bool,
    single_input: bool,
) -> u32 {
    let modulus = mask.len() as u64 * if single_input { 1 } else { 2 };
    let offset = u64::from(!match_even);
    let mut viable = [true; 3];
    for (lane, &at) in mask.iter().enumerate() {
        if at < 0 {
            continue;
        }
        let mut any = false;
        for (j, ok) in viable.iter_mut().enumerate() {
            if *ok {
                if (at as u64).wrapping_sub(offset) == (((lane as u64) << (j + 1)) & (modulus - 1)) {
                    any = true;
                } else {
                    *ok = false;
                }
            }
        }
        if !any {
            break;
        }
    }
    viable.iter().position(|&ok| ok).map_or(0, |j| j as u32 + 1)
}

/// `lowerV16I8Shuffle`'s compaction: the bytes kept, by the `and` that clears
/// the others and `packuswb` (SSE2 has no `pshufb`).
fn lower_v16i8_compaction(
    dag: &mut SelectionDAG,
    v1: SDValue,
    v2: SDValue,
    mask: &[i32],
) -> Option<SDValue> {
    let single = dag.is_undef(v2);
    let (bytes, words) = (v128(8), v128(16));
    let even_drops = can_lower_by_dropping_elements(mask, true, single);
    if even_drops != 0 {
        // "First we need to zero all the dropped bytes."
        let clear: Vec<SDValue> = (0..8)
            .map(|word| {
                let keep = word % (1 << (even_drops - 1)) == 0;
                dag.get_constant(if keep { 0xff } else { 0 }, EVT::I16)
            })
            .collect();
        let clear = dag.get_build_vector(words, &clear);
        let masked = |dag: &mut SelectionDAG, value: SDValue| {
            let value = reinterpreted(dag, words, value);
            dag.get_node(ISD::And, words, &[value, clear])
        };
        let a = masked(dag, v1);
        let b = if single { a } else { masked(dag, v2) };
        // "Now pack things back together."
        let mut result = dag.get_node(x86isd::PACKUS, bytes, &[a, b]);
        for _ in 1..even_drops {
            let again = reinterpreted(dag, words, result);
            result = dag.get_node(x86isd::PACKUS, bytes, &[again, again]);
        }
        return Some(result);
    }
    if can_lower_by_dropping_elements(mask, false, single) == 1 {
        let eight = dag.get_constant_with(8, EVT::I8, true, false);
        let shifted = |dag: &mut SelectionDAG, value: SDValue| {
            let value = reinterpreted(dag, words, value);
            dag.get_node(x86isd::VSRLI, words, &[value, eight])
        };
        let a = shifted(dag, v1);
        let b = if single { a } else { shifted(dag, v2) };
        return Some(dag.get_node(x86isd::PACKUS, bytes, &[a, b]));
    }
    None
}
