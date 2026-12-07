//! `lowerVECTOR_SHUFFLE` for the 128-bit integer vectors on SSE2, the unpack
//! masks of two inputs (`lowerShuffleWithUNPCK`, after the widening) and the
//! compaction masks ([L16370][pin]): a shuffle that keeps every 2nd, 4th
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
use super::x86_vshift::{constant_vector, select_by_mask};

/// `lowerVECTOR_SHUFFLE` of a 128-bit integer vector.
pub(super) fn lower_vector_shuffle(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let (v1, v2) = (dag.operand(node, 0), dag.operand(node, 1));
    let mask = dag.shuffle_mask(node).to_vec();
    if let Some(unpacked) = lower_claimed_shuffle(dag, vt, v1, v2, &mask) {
        return Some(unpacked);
    }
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
    if shuffle_claim(vt, mask).is_some() {
        return true;
    }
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

/// How `lowerVECTOR_SHUFFLE` places a mask of whole lanes: the unpack of two
/// inputs or the `pshufd` of one, or the same shuffle at lanes twice as wide.
enum Claim {
    /// `X86ISD::UNPCKL`/`UNPCKH` of the inputs (swapped when `swap`).
    Instruction {
        high: bool,
        swap: bool,
    },
    Widened(EVT, Vec<i32>),
    /// `X86ISD::PSHUFD` of a single input, by the `v4i32` mask.
    Pshufd(Vec<i32>),
    /// `X86ISD::SHUFP`: the low lanes from one input, the high from the other
    /// (swapped when `swap`), by the `v4i32` mask within each.
    Shufp {
        within: Vec<i32>,
        swap: bool,
    },
    /// `lowerShuffleAsBitBlend`: each lane stays in place, from one input or
    /// the other.
    BitBlend,
}

/// `canWidenShuffleElements`: every pair of lanes is one lane of twice the
/// width. No zero sentinel: the inputs' zero lanes are refused by the caller.
fn widen_mask(mask: &[i32]) -> Option<Vec<i32>> {
    mask.chunks(2)
        .map(|pair| match (pair[0], pair[1]) {
            (-1, -1) => Some(-1),
            (-1, odd) if odd % 2 == 1 => Some(odd / 2),
            (even, -1) if even % 2 == 0 => Some(even / 2),
            (even, next) if even >= 0 && even % 2 == 0 && even + 1 == next => Some(even / 2),
            _ => None,
        })
        .collect()
}

/// `createUnpackShuffleMask` of a 128-bit vector, two inputs.
fn unpack_mask(
    lanes: usize,
    high: bool,
) -> Vec<i32> {
    (0..lanes).map(|i| (i / 2 + if high { lanes / 2 } else { 0 } + (i % 2) * lanes) as i32).collect()
}

/// `ShuffleVectorSDNode::commuteMask`.
fn commute_mask(mask: &[i32]) -> Vec<i32> {
    let lanes = mask.len() as i32;
    mask.iter()
        .map(|&at| {
            if at < 0 {
                at
            } else if at < lanes {
                at + lanes
            } else {
                at - lanes
            }
        })
        .collect()
}

/// `canonicalizeShuffleMaskWithCommute`: more lanes from the first input; on
/// a tie fewer second-input lanes in the low half, then the lower index sum.
fn wants_commute(mask: &[i32]) -> bool {
    let lanes = mask.len() as i32;
    let from_first = mask.iter().filter(|&&at| (0..lanes).contains(&at)).count();
    let from_second = mask.iter().filter(|&&at| at >= lanes).count();
    if from_second != from_first {
        return from_second > from_first;
    }
    let low = &mask[..mask.len() / 2];
    let low_second = low.iter().filter(|&&at| at >= lanes).count();
    let low_first = low.iter().filter(|&&at| (0..lanes).contains(&at)).count();
    if low_second != low_first {
        return low_second > low_first;
    }
    let sum = |second: bool| -> usize {
        mask.iter().enumerate().filter(|&(_, &at)| at >= 0 && (at >= lanes) == second).map(|(i, _)| i).sum()
    };
    sum(true) < sum(false)
}

/// What `lowerVECTOR_SHUFFLE` does with a mask (SSE2): widen it when the lanes
/// pair up; then `lowerV4I32Shuffle` and `lowerV2I64Shuffle`.
///
/// - One input: `PSHUFD`. For `v4i32` the zero or any extend comes first, and a
///   mask that leaves lanes 1 and 3 undef may be one, so it is not claimed.
/// - Two inputs, every lane defined: the zero extend, shifts, element insertion
///   and bit mask all need an undef or zeroable lane, so the mask reaches
///   `lowerShuffleWithUNPCK`.
///
/// - Two inputs, no unpack, halves of one input each: `shufps`.
/// - Words and bytes, two or more lanes of each input in place:
///   `lowerShuffleAsBitBlend` (`pand`, `pandn`, `por`); the earlier matchers
///   need a zeroable lane, a rotation or a single inserted one.
///
/// DEVIATE X86V3, narrowed: any other mask (an undef lane with two inputs
/// outside a blend, a mixed half, `movss`, a single-input word or byte
/// permute beyond the compaction) is not claimed; `isShuffleEquivalent`
/// compares indices only.
fn shuffle_claim(
    vt: EVT,
    mask: &[i32],
) -> Option<Claim> {
    let lanes = mask.len() as i32;
    let bits = vt.element().size_in_bits();
    if !matches!(vt, EVT::Simple(MVT::V16I8 | MVT::V8I16 | MVT::V4I32 | MVT::V2I64))
        || mask.iter().all(|&at| at < 0)
    {
        return None;
    }
    let single = mask.iter().all(|&at| at < lanes);
    if !single && mask.iter().all(|&at| at < 0 || at >= lanes) {
        return None;
    }
    if !single && mask.iter().any(|&at| at < 0) {
        return bit_blend(bits, mask);
    }
    if bits < 64
        && let Some(wide) = widen_mask(mask)
    {
        let wide_vt = v128(bits * 2);
        return shuffle_claim(wide_vt, &wide).map(|_| Claim::Widened(wide_vt, wide));
    }
    if single {
        return match bits {
            64 => {
                let doubled = |at: i32| if at < 0 { [-1, -1] } else { [2 * at, 2 * at + 1] };
                Some(Claim::Pshufd(mask.iter().flat_map(|&at| doubled(at)).collect()))
            }
            32 if mask[1] < 0 && mask[3] < 0 => None,
            32 => Some(Claim::Pshufd(coerced_to_unpack_lanes(mask))),
            _ => None,
        };
    }
    let canonical = wants_commute(mask);
    let mask = if canonical { commute_mask(mask) } else { mask.to_vec() };
    let (low, high) = (unpack_mask(mask.len(), false), unpack_mask(mask.len(), true));
    let unpack = [
        (&low, false, false),
        (&high, true, false),
        (&commute_mask(&low), false, true),
        (&commute_mask(&high), true, true),
    ]
    .into_iter()
    .find(|(expected, _, _)| mask == **expected)
    .map(|(_, high, commuted)| Claim::Instruction { high, swap: canonical ^ commuted });
    // The blend reads the mask as written: its mask is of the first input.
    unpack.or_else(|| single_shufps(&mask, canonical)).or_else(|| bit_blend(bits, &commuted_back(canonical, &mask)))
}

fn commuted_back(
    commuted: bool,
    mask: &[i32],
) -> Vec<i32> {
    if commuted { commute_mask(mask) } else { mask.to_vec() }
}

/// Words or bytes in place with two or more of each input: one lane of an
/// input is an element insertion first.
fn bit_blend(
    bits: u32,
    mask: &[i32],
) -> Option<Claim> {
    let lanes = mask.len() as i32;
    let in_place = mask.iter().enumerate().all(|(i, &at)| at < 0 || at % lanes == i as i32);
    let from = |second: bool| mask.iter().filter(|&&at| at >= 0 && (at >= lanes) == second).count();
    (bits < 32 && in_place && from(false) >= 2 && from(true) >= 2).then_some(Claim::BitBlend)
}

/// `lowerV4I32Shuffle`'s last resort for a mask whose halves each read one
/// input (`isSingleSHUFPSMask`): `lowerShuffleWithSHUFPS`, two lanes of each.
/// `lowerV4F32Shuffle` takes `<4,1,2,3>` as `movss` before it, so a mask with
/// one lane of the second input is not claimed.
fn single_shufps(
    mask: &[i32],
    canonical: bool,
) -> Option<Claim> {
    if mask.len() != 4 {
        return None;
    }
    let from_second = |at: i32| at >= 4;
    if from_second(mask[0]) != from_second(mask[1]) || from_second(mask[2]) != from_second(mask[3]) {
        return None;
    }
    if from_second(mask[0]) == from_second(mask[2]) {
        return None;
    }
    // The low half's input is the first operand.
    let swap = canonical ^ from_second(mask[0]);
    Some(Claim::Shufp { within: mask.iter().map(|&at| at % 4).collect(), swap })
}

/// `lowerV4I32Shuffle`'s single input: a mask that is not one lane repeated
/// but fits `{0,0,1,1}` or `{2,2,3,3}` (an undef lane matches) takes that
/// mask, so the immediate matches an unpack of the input with itself.
fn coerced_to_unpack_lanes(mask: &[i32]) -> Vec<i32> {
    let defined: Vec<i32> = mask.iter().copied().filter(|&at| at >= 0).collect();
    let repeated = defined.iter().all(|&at| at == defined[0]) && mask.len() - defined.len() <= mask.len() / 2;
    if !repeated {
        for expected in [[0, 0, 1, 1], [2, 2, 3, 3]] {
            if mask.iter().zip(expected).all(|(&at, want)| at < 0 || at == want) {
                return expected.to_vec();
            }
        }
    }
    mask.to_vec()
}

/// `getV4X86ShuffleImm`: a mask that reads one lane is that lane splat; an
/// undef lane keeps its own place.
fn v4_shuffle_imm(mask: &[i32]) -> i64 {
    if let Some(&first) = mask.iter().find(|&&at| at >= 0)
        && mask.iter().all(|&at| at < 0 || at == first)
    {
        return i64::from(first * 0x55);
    }
    mask.iter().enumerate().map(|(i, &at)| i64::from(if at < 0 { i as i32 } else { at }) << (2 * i)).sum()
}

/// The claimed shuffle (`shuffle_claim`) as nodes: `lowerShuffleWithUNPCK`,
/// `PSHUFD`, and the widening before them. An input with a zero lane that the
/// mask reads is left to the earlier matchers (insertion, shift, bit mask)
/// the pin has.
fn lower_claimed_shuffle(
    dag: &mut SelectionDAG,
    vt: EVT,
    v1: SDValue,
    v2: SDValue,
    mask: &[i32],
) -> Option<SDValue> {
    let lanes = mask.len() as i32;
    let single = dag.is_undef(v2);
    if dag.is_undef(v1) || (!single && mask.iter().all(|&at| at < lanes)) {
        return None;
    }
    let reads_zero = |dag: &SelectionDAG, value: SDValue, lane: i32| {
        dag.const_or_splat(value) == Some(0)
            || (dag.opcode(value) == ISD::BuildVector && dag.constant(dag.operand(value, lane as usize)) == Some(0))
    };
    if mask.iter().any(|&at| at >= 0 && reads_zero(dag, if at < lanes { v1 } else { v2 }, at % lanes)) {
        return None;
    }
    match shuffle_claim(vt, mask)? {
        Claim::Widened(wide_vt, wide_mask) => {
            let (a, b) = (reinterpreted(dag, wide_vt, v1), reinterpreted(dag, wide_vt, v2));
            let shuffled = dag.get_vector_shuffle(wide_vt, a, b, &wide_mask);
            Some(reinterpreted(dag, vt, shuffled))
        }
        Claim::Instruction { high, swap } => {
            let (a, b) = if swap { (v2, v1) } else { (v1, v2) };
            Some(dag.get_node(if high { x86isd::UNPCKH } else { x86isd::UNPCKL }, vt, &[a, b]))
        }
        Claim::Pshufd(four) if single => {
            let dwords = v128(32);
            let source = reinterpreted(dag, dwords, v1);
            let imm = dag.get_constant_with(v4_shuffle_imm(&four) as u128, EVT::I8, true, false);
            let shuffled = dag.get_node(x86isd::PSHUFD, dwords, &[source, imm]);
            Some(reinterpreted(dag, vt, shuffled))
        }
        Claim::Pshufd(_) => None,
        Claim::BitBlend => {
            let ones = (1u128 << vt.element().size_in_bits()) - 1;
            let first: Vec<Option<u128>> = mask.iter().map(|&at| Some(if at < lanes { ones } else { 0 })).collect();
            let first = constant_vector(dag, vt, &first);
            Some(select_by_mask(dag, vt, first, v1, v2))
        }
        Claim::Shufp { within, swap } => {
            let floats = EVT::Simple(MVT::V4F32);
            let (a, b) = if swap { (v2, v1) } else { (v1, v2) };
            let (a, b) = (reinterpreted(dag, floats, a), reinterpreted(dag, floats, b));
            let imm = dag.get_constant_with(v4_shuffle_imm(&within) as u128, EVT::I8, true, false);
            let shuffled = dag.get_node(x86isd::SHUFP, floats, &[a, b, imm]);
            Some(reinterpreted(dag, vt, shuffled))
        }
    }
}
