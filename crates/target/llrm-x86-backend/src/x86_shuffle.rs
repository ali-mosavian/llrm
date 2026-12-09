//! `lowerVECTOR_SHUFFLE` for the 128-bit integer vectors on SSE2: the unpack
//! masks (`lowerShuffleWithUNPCK`, after the widening) and the compaction masks
//! ([L16370][pin]): a shuffle that keeps every 2nd, 4th or 8th lane, which is
//! how a vector of wide lanes is truncated.
//!
//! - `lowerShuffleWithPACK`: the mask is `packus`/`packss` of the inputs when
//!   their high bits are known zero (bytes: always, by the mask below) or all
//!   sign bits, repeated down to the lane width;
//! - `lowerV16I8Shuffle`'s compaction: the dropped bytes cleared by an `and`,
//!   then `packuswb` (twice for a stride of 4, three times for 8); an odd lane
//!   selection is `psrlw 8` first.
//!
//! Words and bytes of one input are permuted by [`super::x86_word_permute`]
//! and the unpacks; of two, by an unpack, a blend or a merge of two permutes
//! (`shuffle_claim`, whose doc states what is left, DEVIATE X86V3).
//!
//! [pin]:
//! https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L11246

use llrm_codegen::backend::selectiondag::dag::{SDValue, SelectionDAG};
use llrm_codegen::backend::selectiondag::isd::ISD;
use llrm_codegen::backend::selectiondag::known_bits::{masked_value_is_zero, num_sign_bits};
use llrm_codegen::backend::selectiondag::mvt::{EVT, MVT};

use super::x86_lowering::{reinterpreted, v128, x86isd};
use super::x86_vshift::{constant_vector, select_by_mask};
use super::x86_word_permute::{Step, word_permute};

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
    /// `shufpd`: a lane of each input, or two of the one.
    Shufpd(Vec<i32>),
    /// `X86ISD::UNPCKL`/`UNPCKH` of the inputs (swapped when `swap`).
    Instruction {
        high: bool,
        swap: bool,
    },
    Widened(EVT, Vec<i32>),
    /// `X86ISD::PSHUFD` of a single input, by the `v4i32` mask.
    Pshufd(Vec<i32>),
    /// `lowerShuffleWithSHUFPS` of the `v4i32` mask: one or two `shufps`.
    Shufps(Vec<i32>),
    /// `lowerShuffleAsElementInsertion` of the float lanes (`movss`,
    /// `movsd`): the base with the other input's lane 0.
    Insert {
        second_base: bool,
    },
    /// The same shuffle with the inputs exchanged.
    Commuted(Vec<i32>),
    /// `lowerShuffleAsPermuteAndUnpack`: each input permuted, then unpacked
    /// by lanes of `scale` of these.
    PermuteThenUnpack {
        within: [Vec<i32>; 2],
        scale: u32,
        high: bool,
    },
    /// `lowerShuffleAsUNPCKAndPermute`: an unpack of the named inputs, then a
    /// permute of the result.
    UnpackThenPermute {
        second: [bool; 2],
        high: bool,
        permute: Vec<i32>,
    },
    /// `lowerShuffleAsBlendAndPermute`: a blend in place, then a permute.
    BlendThenPermute {
        blend: Vec<i32>,
        permute: Vec<i32>,
    },
    /// `lowerShuffleAsBitBlend`: each lane stays in place, from one input or
    /// the other.
    BitBlend,
    /// A permute of the words of one input ([`x86_word_permute`]).
    Words,
    /// A permute of the bytes of one input.
    Bytes(BytePlan),
    /// `lowerShuffleAsDecomposedShuffleMerge`: each input permuted alone,
    /// then the two blended in place or unpacked.
    Merge,
}

/// How `lowerV16I8Shuffle` permutes the bytes of one input.
enum BytePlan {
    /// `lowerShuffleAsBitRotate`: each group of `group` bytes rotated, by two
    /// shifts and an `or`.
    Rotate { group: u32, by: u32 },
    /// `tryToWidenViaDuplication`: words placed, each byte doubled by an
    /// unpack with itself, words placed again.
    Duplicate { before: [i32; 8], high: bool, used: [bool; 2], after: [i32; 8] },
    /// The bytes as words (cleared of their high bytes when all are even,
    /// unpacked with zero otherwise), each half permuted, `packuswb`.
    Pack { even: bool, halves: [[i32; 8]; 2] },
}

/// `matchShuffleAsBitRotate` of bytes: the first group size (2, 4, 8) in which
/// every defined lane is one rotation; a rotation by whole words is left to
/// the word lowering.
fn byte_rotation(mask: &[i32]) -> Option<BytePlan> {
    for group in [2, 4, 8] {
        let by = (1..group).find(|&by| {
            mask.iter()
                .enumerate()
                .all(
                    |(i, &at)| {
                        let (base, within) = (i as i32 / group * group, i as i32 % group);
                        at < 0 || at == base + (within + group - by) % group
                    },
                )
        });
        if let Some(by) = by {
            return (by % 2 == 1).then_some(BytePlan::Rotate { group: group as u32, by: by as u32 });
        }
    }
    None
}

fn byte_duplication(mask: &[i32]) -> Option<BytePlan> {
    if mask.chunks(2).any(|pair| pair[0] >= 0 && pair[1] >= 0 && pair[0] != pair[1]) {
        return None;
    }
    let inputs = |low: bool| {
        let mut inputs: Vec<i32> = mask.iter().copied().filter(|&at| at >= 0 && (at < 8) == low).collect();
        inputs.sort_unstable();
        inputs.dedup();
        inputs
    };
    let (low, high) = (inputs(true), inputs(false));
    let to_low = low.len() >= high.len();
    let (staying, moving) = if to_low { (low, high) } else { (high, low) };
    let (mut before, mut map) = ([-1; 8], [0; 16]);
    for &input in &staying {
        before[(input / 2) as usize] = input / 2;
        map[input as usize] = input;
    }
    let mut word = if to_low { 0 } else { 4 };
    let end = word + 4;
    for &input in &moving {
        if before[word] != input / 2 {
            while word < end && before[word] >= 0 {
                word += 1;
            }
            if word == end {
                return None;
            }
            before[word] = input / 2;
        }
        map[input as usize] = 2 * word as i32 + input % 2;
    }
    let used = [0, 1].map(|odd| mask.iter().skip(odd).step_by(2).any(|&at| at >= 0));
    let mut after = [-1; 8];
    for (i, &at) in mask.iter().enumerate() {
        if at >= 0 {
            after[i / 2] = map[at as usize] - if to_low { 0 } else { 8 };
        }
    }
    Some(BytePlan::Duplicate { before, high: !to_low, used, after })
}

/// The last resort.
fn byte_pack(mask: &[i32]) -> BytePlan {
    let even = mask.iter().all(|&at| at < 0 || at % 2 == 0);
    let mut halves = [[-1; 8]; 2];
    for (i, &at) in mask.iter().enumerate() {
        halves[i / 8][i % 8] = if even && at >= 0 { at / 2 } else { at };
    }
    BytePlan::Pack { even, halves }
}

/// Whether the pack lowerings that follow take `mask`.
fn compacts(
    lanes: usize,
    mask: &[i32],
    single: bool,
) -> bool {
    let even = can_lower_by_dropping_elements(mask, true, single);
    if lanes == 16 { even != 0 || can_lower_by_dropping_elements(mask, false, single) == 1 } else { even == 1 }
}

/// `lowerV16I8Shuffle` of one input, in its order; a compaction is left to
/// [`lower_v16i8_compaction`].
fn byte_plan(mask: &[i32]) -> Option<BytePlan> {
    byte_rotation(mask)
        .or_else(|| byte_duplication(mask))
        .or_else(|| (!compacts(16, mask, true)).then(|| byte_pack(mask)))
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
/// - Two inputs: `canonicalizeShuffleMaskWithCommute`, then each width's list
///   in order: the unpack; for `v4i32` the permute-and-unpack where one
///   `shufps` is not enough, else `shufps`; for words and bytes the bit blend,
///   the permute-and-unpack (words) and the decomposed merge's forms
///   ([`merge`]). The zero extend, shifts, element insertion and bit mask all
///   need a zeroable lane or a scalar.
/// - One input of words or bytes: [`lower_unary_words`], [`byte_plan`].
///
/// DEVIATE X86V3, narrowed: the integer `shufpd`, the byte rotation
/// (`psrldq`/`pslldq`) and the shifts of zeroable lanes are not tried;
/// `isShuffleEquivalent` compares indices only.
fn shuffle_claim(
    vt: EVT,
    mask: &[i32],
) -> Option<Claim> {
    let lanes = mask.len() as i32;
    if vt == EVT::Simple(MVT::V4F32) {
        // The preamble of `lowerVECTOR_SHUFFLE`: paired lanes are one double.
        if let Some(wide) = widen_mask(mask)
            && double_claim(&wide).is_some()
        {
            return Some(Claim::Widened(EVT::Simple(MVT::V2F64), wide));
        }
        return float_claim(mask);
    }
    if vt == EVT::Simple(MVT::V2F64) {
        return double_claim(mask);
    }
    let bits = vt.element().size_in_bits();
    if !matches!(
        vt,
        EVT::Simple(MVT::V16I8 | MVT::V8I16 | MVT::V4I32 | MVT::V2I64)
    ) || mask.iter().all(|&at| at < 0) {
        return None;
    }
    let single = mask.iter().all(|&at| at < lanes);
    if !single && mask.iter().all(|&at| at < 0 || at >= lanes) {
        return None;
    }
    // A wider mask that nothing claims is lowered at this width.
    if bits < 64
        && let Some(wide) = widen_mask(mask)
        && shuffle_claim(v128(bits * 2), &wide).is_some()
    {
        return Some(Claim::Widened(v128(bits * 2), wide));
    }
    if single {
        return match bits {
            64 => {
                let doubled = |at: i32| if at < 0 { [-1, -1] } else { [2 * at, 2 * at + 1] };
                Some(Claim::Pshufd(mask.iter().flat_map(|&at| doubled(at)).collect()))
            }
            32 if mask[1] < 0 && mask[3] < 0 => None,
            32 => Some(Claim::Pshufd(coerced_to_unpack_lanes(mask))),
            16 => Some(Claim::Words),
            _ => byte_plan(mask).map(Claim::Bytes),
        };
    }
    if wants_commute(mask) {
        let commuted = commute_mask(mask);
        return shuffle_claim(vt, &commuted).map(|_| Claim::Commuted(commuted));
    }
    two_input_claim(bits, mask)
}

/// `lowerV4F32Shuffle` on SSE2: one input is `shufps` with itself; two are
/// the `movss` insertion, an unpack, or `lowerShuffleWithSHUFPS`.
fn float_claim(mask: &[i32]) -> Option<Claim> {
    if mask.iter().all(|&at| at < 0) || mask.iter().all(|&at| at < 0 || at >= 4) {
        return None;
    }
    if mask.iter().all(|&at| at < 4) {
        return Some(Claim::Shufps(mask.to_vec()));
    }
    if wants_commute(mask) {
        let commuted = commute_mask(mask);
        return float_claim(&commuted).map(|_| Claim::Commuted(commuted));
    }
    let inserts = mask[0] == 4 && equivalent(&mask[1..], &[1, 2, 3]);
    unpack_claim(mask)
        .or_else(|| inserts.then_some(Claim::Insert { second_base: false }))
        .or_else(|| Some(Claim::Shufps(mask.to_vec())))
}

/// `lowerV2F64Shuffle` on SSE2: one input is `shufpd` with itself; two are
/// the `movsd` insertion either way, an unpack, or `shufpd`.
fn double_claim(mask: &[i32]) -> Option<Claim> {
    if mask.iter().all(|&at| at < 0) || mask.iter().all(|&at| at < 0 || at >= 2) {
        return None;
    }
    if mask.iter().all(|&at| at < 2) {
        return Some(Claim::Shufpd(mask.to_vec()));
    }
    // The first input gives lane 0.
    if mask[0] >= 2 {
        let commuted = commute_mask(mask);
        return double_claim(&commuted).map(|_| Claim::Commuted(commuted));
    }
    match mask {
        [0, 3] => Some(Claim::Insert { second_base: true }),
        _ => unpack_claim(mask).or_else(|| Some(Claim::Shufpd(mask.to_vec()))),
    }
}

/// `lowerShuffleWithUNPCK`: the mask is an unpack of the inputs, either way
/// round.
fn unpack_claim(mask: &[i32]) -> Option<Claim> {
    let (low, high) = (unpack_mask(mask.len(), false), unpack_mask(mask.len(), true));
    [
        (low.clone(), false, false),
        (high.clone(), true, false),
        (commute_mask(&low), false, true),
        (commute_mask(&high), true, true),
    ]
    .into_iter()
    .find(|(expected, _, _)| equivalent(mask, expected))
    .map(|(_, high, swap)| Claim::Instruction { high, swap })
}

/// `isShuffleEquivalent` of indices: an undefined lane matches any.
fn equivalent(
    mask: &[i32],
    expected: &[i32],
) -> bool {
    mask.iter().zip(expected).all(|(&at, &want)| at < 0 || at == want)
}

/// The mask after the commute: the first input has the most lanes.
fn two_input_claim(
    bits: u32,
    mask: &[i32],
) -> Option<Claim> {
    let unpack = unpack_claim(mask);
    if unpack.is_some() {
        return unpack;
    }
    match bits {
        // The integer lowerings end in the float ones, which insert first.
        64 if mask == [0, 3] => Some(Claim::Insert { second_base: true }),
        64 if mask == [2, 1] => Some(Claim::Insert { second_base: false }),
        64 => Some(Claim::Shufps(mask.iter().flat_map(|&at| [2 * at, 2 * at + 1]).collect())),
        32 => {
            let one_input = |pair: &[i32]| pair[0] < 0 || pair[1] < 0 || (pair[0] >= 4) == (pair[1] >= 4);
            let single_shufps = mask.chunks(2).all(one_input);
            let unpacked = if single_shufps { None } else { permute_then_unpack(mask) };
            let inserts = mask[0] == 4 && equivalent(&mask[1..], &[1, 2, 3]);
            unpacked
                .or_else(|| inserts.then_some(Claim::Insert { second_base: false }))
                .or_else(|| Some(Claim::Shufps(mask.to_vec())))
        }
        _ => bit_blend(bits, mask).or_else(|| {
            if compacts(mask.len(), mask, false) {
                return None;
            }
            let unpacked = if bits == 16 { permute_then_unpack(mask) } else { None };
            unpacked.or_else(|| Some(merge(bits, mask)))
        }),
    }
}

/// The inputs' lanes apart, where each stands in the result.
fn split_inputs(mask: &[i32]) -> [Vec<i32>; 2] {
    let lanes = mask.len() as i32;
    [false, true]
        .map(|second| mask.iter().map(|&at| if at >= 0 && (at >= lanes) == second { at % lanes } else { -1 }).collect())
}

fn is_noop(mask: &[i32]) -> bool {
    mask.iter().enumerate().all(|(i, &at)| at < 0 || at == i as i32)
}

fn permute_then_unpack(mask: &[i32]) -> Option<Claim> {
    let lanes = mask.len();
    let from = |upper: bool| mask.iter().filter(|&&at| at >= 0 && (at as usize % lanes >= lanes / 2) == upper).count();
    let (low_inputs, high_inputs) = (from(false), from(true));
    let high = low_inputs < high_inputs;
    let one_half = low_inputs == 0 || high_inputs == 0;
    // By the widest unpack first.
    let mut scale = lanes / 2;
    while scale >= 1 {
        let mut within = [vec![-1; lanes], vec![-1; lanes]];
        let fits = mask.iter().enumerate().all(|(i, &at)| {
            if at < 0 {
                return true;
            }
            let (unit, second) = (i / scale, at as usize >= lanes);
            if (unit % 2 == 1) != second {
                return false;
            }
            within[unit % 2][unit / 2 * scale + i % scale + if high { lanes / 2 } else { 0 }] = at % lanes as i32;
            true
        });
        if fits && !(one_half && !is_noop(&within[0]) && !is_noop(&within[1])) {
            return Some(Claim::PermuteThenUnpack { within, scale: scale as u32, high });
        }
        scale /= 2;
    }
    one_half.then(|| {
        // Unpack first, then place.
        let offset = if low_inputs == 0 { lanes / 2 } else { 0 };
        let permute = mask
            .iter()
            .map(
                |&at| if at < 0 { -1 } else { 2 * (at % lanes as i32 - offset as i32) + i32::from(at >= lanes as i32) },
            )
            .collect();
        Claim::UnpackThenPermute { second: [false, true], high: low_inputs == 0, permute }
    })
}

fn unpack_then_permute(mask: &[i32]) -> Option<Claim> {
    let lanes = mask.len() as i32;
    let half = lanes / 2;
    let mut sources: [Option<bool>; 2] = [None, None];
    let (mut low, mut high) = (true, true);
    for (i, &at) in mask.iter().enumerate() {
        if at < 0 {
            continue;
        }
        let (second, source) = (at >= lanes, &mut sources[i % 2]);
        if source.is_some_and(|source| source != second) {
            return None;
        }
        *source = Some(second);
        low &= at % lanes < half;
        high &= at % lanes >= half;
        if !low && !high {
            return None;
        }
    }
    let permute = mask
        .iter()
        .map(|&at| {
            if at < 0 {
                return -1;
            }
            let position = i32::from(sources[0] != Some(at >= lanes));
            2 * (at % lanes % half) + position
        })
        .collect();
    let second = [sources[0] == Some(true), sources[1] == Some(true)];
    Some(Claim::UnpackThenPermute { second, high: !low, permute })
}

fn blend_then_permute(
    bits: u32,
    mask: &[i32],
    immediate: bool,
) -> Option<Claim> {
    let lanes = mask.len() as i32;
    let (mut blend, mut permute) = (vec![-1; mask.len()], vec![-1; mask.len()]);
    for (i, &at) in mask.iter().enumerate() {
        if at < 0 {
            continue;
        }
        let place = (at % lanes) as usize;
        if blend[place] >= 0 && blend[place] != at {
            return None;
        }
        blend[place] = at;
        permute[i] = at % lanes;
    }
    if immediate && bits == 8 && widen_mask(&blend).is_none() {
        return None;
    }
    Some(Claim::BlendThenPermute { blend, permute })
}

/// `lowerShuffleAsDecomposedShuffleMerge` of words or bytes: its forms that
/// need one permute where both inputs would need their own.
fn merge(
    bits: u32,
    mask: &[i32],
) -> Claim {
    let within = split_inputs(mask);
    if is_noop(&within[0]) || is_noop(&within[1]) {
        return Claim::Merge;
    }
    let lanes = mask.len() as i32;
    // `is128BitUnpackShuffleMask` of one input.
    let unpack_like = |mask: &[i32]| {
        [0, lanes / 2]
            .iter()
            .any(
                |&from| [0, lanes]
                    .iter()
                    .any(
                        |&second| {
                            let expected: Vec<i32> = (0..lanes).map(|i| from + i / 2 + (i % 2) * second).collect();
                            equivalent(mask, &expected)
                        },
                    ),
            )
    };
    let repeats =
        |mask: &[i32]| mask.iter().filter(|&&at| at >= 0).all(|&at| Some(&at) == mask.iter().find(|&&at| at >= 0));
    let first = if unpack_like(&within[0]) || unpack_like(&within[1]) { permute_then_unpack(mask) } else { None };
    first
        .or_else(|| blend_then_permute(bits, mask, true))
        .or_else(|| if repeats(&within[0]) || repeats(&within[1]) { None } else { unpack_then_permute(mask) })
        .or_else(|| blend_then_permute(bits, mask, false))
        .unwrap_or(Claim::Merge)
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
pub(super) fn v4_shuffle_imm(mask: &[i32]) -> i64 {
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
    // `lowerVECTOR_SHUFFLE`'s preamble: an input no lane reads is undef, and
    // the one that is read is the first.
    let reads = [false, true].map(|second| mask.iter().any(|&at| at >= 0 && (at >= lanes) == second));
    if reads == [false, true] {
        let undef = dag.get_undef(vt);
        return lower_claimed_shuffle(dag, vt, v2, undef, &commute_mask(mask));
    }
    let v2 = if reads[1] { v2 } else { dag.get_undef(vt) };
    let single = dag.is_undef(v2);
    if dag.is_undef(v1) {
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
        Claim::Words if single => Some(lower_unary_words(dag, v1, mask)),
        Claim::Bytes(plan) if single => Some(lower_unary_bytes(dag, v1, plan)),
        Claim::Words | Claim::Bytes(_) => None,
        Claim::Merge => Some(lower_merge(dag, vt, v1, v2, mask)),
        Claim::BitBlend => {
            let ones = (1u128 << vt.element().size_in_bits()) - 1;
            let first: Vec<Option<u128>> = mask.iter().map(|&at| Some(if at < lanes { ones } else { 0 })).collect();
            let first = constant_vector(dag, vt, &first);
            Some(select_by_mask(dag, vt, first, v1, v2))
        }
        Claim::Shufps(four) => {
            let floats = EVT::Simple(MVT::V4F32);
            // One input is shuffled with itself.
            let (a, b) = (reinterpreted(dag, floats, v1), reinterpreted(dag, floats, if single { v1 } else { v2 }));
            let shuffled = lower_with_shufps(dag, a, b, &four);
            Some(reinterpreted(dag, vt, shuffled))
        }
        Claim::Commuted(mask) => lower_claimed_shuffle(dag, vt, v2, v1, &mask),
        Claim::Shufpd(two) => {
            let by = u128::from(two[0] == 1) | (u128::from(two[1] >= 0 && two[1] % 2 == 1) << 1);
            let by = dag.get_constant_with(by, EVT::I8, true, false);
            Some(dag.get_node(x86isd::SHUFP, vt, &[v1, if single { v1 } else { v2 }, by]))
        }
        Claim::Insert { second_base } => {
            let (floats, opcode) = if mask.len() == 4 {
                (EVT::Simple(MVT::V4F32), x86isd::MOVSS)
            } else {
                (EVT::Simple(MVT::V2F64), x86isd::MOVSD)
            };
            let (base, inserted) = if second_base { (v2, v1) } else { (v1, v2) };
            let (base, inserted) = (reinterpreted(dag, floats, base), reinterpreted(dag, floats, inserted));
            let moved = dag.get_node(opcode, floats, &[base, inserted]);
            Some(reinterpreted(dag, vt, moved))
        }
        Claim::PermuteThenUnpack { within, scale, high } => {
            let [a, b] = [(v1, &within[0]), (v2, &within[1])].map(|(value, within)| {
                let undef = dag.get_undef(vt);
                dag.get_vector_shuffle(vt, value, undef, within)
            });
            let wide = v128(vt.element().size_in_bits() * scale);
            let (a, b) = (reinterpreted(dag, wide, a), reinterpreted(dag, wide, b));
            let unpacked = dag.get_node(if high { x86isd::UNPCKH } else { x86isd::UNPCKL }, wide, &[a, b]);
            Some(reinterpreted(dag, vt, unpacked))
        }
        Claim::UnpackThenPermute { second, high, permute } => {
            let [a, b] = second.map(|second| if second { v2 } else { v1 });
            let unpacked = dag.get_node(if high { x86isd::UNPCKH } else { x86isd::UNPCKL }, vt, &[a, b]);
            let undef = dag.get_undef(vt);
            Some(dag.get_vector_shuffle(vt, unpacked, undef, &permute))
        }
        Claim::BlendThenPermute { blend, permute } => {
            let blended = dag.get_vector_shuffle(vt, v1, v2, &blend);
            let undef = dag.get_undef(vt);
            Some(dag.get_vector_shuffle(vt, blended, undef, &permute))
        }
    }
}

/// `lowerV8I16Shuffle` of one input: the unpack with itself, the pack, then
/// the general permute.
fn lower_unary_words(
    dag: &mut SelectionDAG,
    v1: SDValue,
    mask: &[i32],
) -> SDValue {
    let words = v128(16);
    for (high, opcode) in [(0, x86isd::UNPCKL), (4, x86isd::UNPCKH)] {
        if mask.iter().enumerate().all(|(i, &at)| at < 0 || at == high + i as i32 / 2) {
            return dag.get_node(opcode, words, &[v1, v1]);
        }
    }
    let second = dag.get_undef(words);
    if let Some(packed) = lower_shuffle_with_pack(dag, words, v1, second, mask) {
        return packed;
    }
    let mut value = v1;
    for step in word_permute(mask.try_into().expect("eight words")) {
        let (opcode, vt, four) = match step {
            Step::Low(four) => (x86isd::PSHUFLW, words, four),
            Step::High(four) => (x86isd::PSHUFHW, words, four),
            Step::Dwords(four) => (x86isd::PSHUFD, v128(32), four),
        };
        let source = reinterpreted(dag, vt, value);
        let imm = dag.get_constant_with(v4_shuffle_imm(&four) as u128, EVT::I8, true, false);
        value = dag.get_node(opcode, vt, &[source, imm]);
    }
    reinterpreted(dag, words, value)
}

fn lower_unary_bytes(
    dag: &mut SelectionDAG,
    v1: SDValue,
    plan: BytePlan,
) -> SDValue {
    let (bytes, words) = (v128(8), v128(16));
    let permuted = |dag: &mut SelectionDAG, value: SDValue, mask: &[i32]| {
        let value = reinterpreted(dag, words, value);
        let second = dag.get_undef(words);
        dag.get_vector_shuffle(words, value, second, mask)
    };
    match plan {
        BytePlan::Rotate { group, by } => {
            let wide = v128(group * 8);
            let source = reinterpreted(dag, wide, v1);
            let mut shifted = |opcode: ISD, amount: u32| {
                let amount = dag.get_constant_with(u128::from(amount), EVT::I8, true, false);
                dag.get_node(opcode, wide, &[source, amount])
            };
            let left = shifted(x86isd::VSHLI, by * 8);
            let right = shifted(x86isd::VSRLI, (group - by) * 8);
            let rotated = dag.get_node(ISD::Or, wide, &[left, right]);
            reinterpreted(dag, bytes, rotated)
        }
        BytePlan::Duplicate { before, high, used, after } => {
            let placed = permuted(dag, v1, &before);
            let placed = reinterpreted(dag, bytes, placed);
            let [even, odd] = used.map(|used| if used { placed } else { dag.get_undef(bytes) });
            let opcode = if high { x86isd::UNPCKH } else { x86isd::UNPCKL };
            let doubled = dag.get_node(opcode, bytes, &[even, odd]);
            let result = permuted(dag, doubled, &after);
            reinterpreted(dag, bytes, result)
        }
        BytePlan::Pack { even, halves } => {
            let sources = if even {
                let clear = constant_vector(dag, words, &[Some(0xff); 8]);
                let source = reinterpreted(dag, words, v1);
                let low = dag.get_node(ISD::And, words, &[source, clear]);
                [low, dag.get_undef(words)]
            } else {
                let zero = constant_vector(dag, bytes, &[Some(0); 16]);
                [x86isd::UNPCKL, x86isd::UNPCKH].map(|opcode| {
                    let unpacked = dag.get_node(opcode, bytes, &[v1, zero]);
                    reinterpreted(dag, words, unpacked)
                })
            };
            // A half of the pack may read both halves of the unpacked input.
            let [low, high] = halves.map(|half| dag.get_vector_shuffle(words, sources[0], sources[1], &half));
            dag.get_node(x86isd::PACKUS, bytes, &[low, high])
        }
    }
}

/// A word or byte mask of two inputs as a permute of each, then a blend of
/// the two in place, or their unpack where their lanes alternate.
fn lower_merge(
    dag: &mut SelectionDAG,
    vt: EVT,
    v1: SDValue,
    v2: SDValue,
    mask: &[i32],
) -> SDValue {
    let lanes = mask.len() as i32;
    let alternating = mask.iter().enumerate().all(|(i, &at)| at < 0 || (at >= lanes) == (i % 2 == 1));
    let mut within = [vec![-1; mask.len()], vec![-1; mask.len()]];
    for (i, &at) in mask.iter().enumerate() {
        if at >= 0 {
            within[usize::from(at >= lanes)][if alternating { i / 2 } else { i }] = at % lanes;
        }
    }
    let [first, second] = [(v1, &within[0]), (v2, &within[1])].map(|(value, within)| {
        let undef = dag.get_undef(vt);
        dag.get_vector_shuffle(vt, value, undef, within)
    });
    if alternating {
        return dag.get_node(x86isd::UNPCKL, vt, &[first, second]);
    }
    // The pin's final blend is a shuffle again: one that widens takes the
    // wider lanes' lowering, any other ends in the bit blend below.
    let blend: Vec<i32> = mask
        .iter()
        .zip(0..)
        .map(|(&at, i)| {
            if at < 0 {
                -1
            } else if at < lanes {
                i
            } else {
                i + lanes
            }
        })
        .collect();
    if widen_mask(&blend).is_some() {
        return dag.get_vector_shuffle(vt, first, second, &blend);
    }
    let ones = (1u128 << vt.element().size_in_bits()) - 1;
    let kept: Vec<Option<u128>> = mask.iter().map(|&at| Some(if at < lanes { ones } else { 0 })).collect();
    let kept = constant_vector(dag, vt, &kept);
    select_by_mask(dag, vt, kept, first, second)
}

/// `lowerShuffleWithSHUFPS`: `shufps` takes its low two lanes from its first
/// operand and its high two from its second.
fn lower_with_shufps(
    dag: &mut SelectionDAG,
    v1: SDValue,
    v2: SDValue,
    mask: &[i32],
) -> SDValue {
    let floats = EVT::Simple(MVT::V4F32);
    let shufps = |dag: &mut SelectionDAG, a: SDValue, b: SDValue, mask: &[i32]| {
        let imm = dag.get_constant_with(v4_shuffle_imm(mask) as u128, EVT::I8, true, false);
        dag.get_node(x86isd::SHUFP, floats, &[a, b, imm])
    };
    let (mut low, mut high) = (v1, v2);
    let mut new = mask.to_vec();
    let from_second = mask.iter().filter(|&&at| at >= 4).count();
    match from_second {
        1 => {
            let second = mask.iter().position(|&at| at >= 4).expect("one");
            let adjacent = second ^ 1;
            if mask[adjacent] < 0 {
                if second < 2 {
                    std::mem::swap(&mut low, &mut high);
                }
                new[second] -= 4;
            } else {
                let blended = shufps(dag, v2, v1, &[mask[second] - 4, 0, mask[adjacent], 0]);
                if second < 2 {
                    (low, high) = (blended, v1);
                } else {
                    high = blended;
                }
                new[adjacent] = 2;
                new[second] = 0;
            }
        }
        2 => {
            if mask[0] < 4 && mask[1] < 4 {
                new[2] -= 4;
                new[3] -= 4;
            } else if mask[2] < 4 && mask[3] < 4 {
                new[0] -= 4;
                new[1] -= 4;
                (low, high) = (v2, v1);
            } else {
                let blend = [
                    if mask[0] < 4 { mask[0] } else { mask[1] },
                    if mask[2] < 4 { mask[2] } else { mask[3] },
                    (if mask[0] >= 4 { mask[0] } else { mask[1] }) - 4,
                    (if mask[2] >= 4 { mask[2] } else { mask[3] }) - 4,
                ];
                let blended = shufps(dag, v1, v2, &blend);
                (low, high) = (blended, blended);
                new = vec![
                    if mask[0] < 4 { 0 } else { 2 },
                    if mask[0] < 4 { 2 } else { 0 },
                    if mask[2] < 4 { 1 } else { 3 },
                    if mask[2] < 4 { 3 } else { 1 },
                ];
            }
        }
        3 => return lower_with_shufps(dag, v2, v1, &commute_mask(mask)),
        _ => {}
    }
    shufps(dag, low, high, &new)
}
