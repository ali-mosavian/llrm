//! `combineX86ShufflesRecursively` and `combineX86ShuffleChain`: the target
//! shuffles under a shuffle are composed byte by byte into a mask over at most
//! two inputs, and replaced where one instruction (or none) does the same.
//! The lanes a shuffle does not read of a shuffle under it are undefined in
//! that one's own combine.
//!
//! # Example
//!
//! ```text
//! pshuflw $0xee (pshufd $0xec x)               =>  pshufd $0xef x
//! punpcklqdq (punpcklqdq a b) (punpckhqdq a b) =>  a
//! ```
//!
//! DEVIATE X86V3 (owner x86-m64): no zero lane, pack, `or`, shift, splat or
//! constant input is matched.

use llrm_codegen::backend::selectiondag::dag::{SDValue, SelectionDAG};
use llrm_codegen::backend::selectiondag::isd::ISD;
use llrm_codegen::backend::selectiondag::mvt::{EVT, MVT};

use super::x86_lowering::{only_stored, reinterpreted, v128, x86isd};
use super::x86_shuffle::v4_shuffle_imm;

/// Byte `.1` of input `.0` for each byte of the result; none: any.
type Bytes = [Option<(usize, usize)>; 16];

/// `MaxShuffleCombineDepth`.
const MAX_DEPTH: usize = 8;

/// The target shuffles `getTargetShuffleInputs` reads here.
pub(super) fn is_combined(opcode: ISD) -> bool {
    matches!(
        opcode,
        x86isd::PSHUFD
            | x86isd::PSHUFLW
            | x86isd::PSHUFHW
            | x86isd::UNPCKL
            | x86isd::UNPCKH
            | x86isd::SHUFP
            | x86isd::MOVSS
            | x86isd::MOVSD
    )
}

/// `getTargetShuffleInputs`: the inputs of a target shuffle and the bytes of
/// them it moves.
fn decode(
    dag: &SelectionDAG,
    node: SDValue,
) -> Option<(Vec<SDValue>, Bytes)> {
    let opcode = dag.opcode(node);
    if !is_combined(opcode) {
        return None;
    }
    let size = dag.value_type(node).element().size_in_bits() as usize / 8;
    let mut bytes: Bytes = [None; 16];
    // Result lane `to` of `size` bytes is lane `from` of input `input`.
    let mut place = |to: usize, input: usize, from: usize, size: usize| {
        for part in 0..size {
            bytes[to * size + part] = Some((input, from * size + part));
        }
    };
    let first = dag.operand(node, 0);
    let inputs = match opcode {
        x86isd::PSHUFD | x86isd::PSHUFLW | x86isd::PSHUFHW => {
            let order = dag.constant(dag.operand(node, 1))? as usize;
            let (moved, size) = match opcode {
                x86isd::PSHUFD => (0..4, 4),
                x86isd::PSHUFLW => (0..4, 2),
                _ => (4..8, 2),
            };
            for lane in 0..16 / size {
                let from = if moved.contains(&lane) { moved.start + ((order >> (2 * (lane % 4))) & 3) } else { lane };
                place(lane, 0, from, size);
            }
            vec![first]
        }
        x86isd::SHUFP => {
            let order = dag.constant(dag.operand(node, 2))? as usize;
            let lanes = 16 / size;
            // Two bits a lane of four, one of two.
            let width = if size == 4 { 2 } else { 1 };
            for lane in 0..lanes {
                place(lane, lane / (lanes / 2), (order >> (width * lane)) & (lanes - 1), size);
            }
            vec![first, dag.operand(node, 1)]
        }
        x86isd::UNPCKL | x86isd::UNPCKH => {
            let lanes = 16 / size;
            let from = if opcode == x86isd::UNPCKH { lanes / 2 } else { 0 };
            for lane in 0..lanes {
                place(lane, lane % 2, from + lane / 2, size);
            }
            vec![first, dag.operand(node, 1)]
        }
        _ => {
            let size = if opcode == x86isd::MOVSS { 4 } else { 8 };
            for lane in 0..16 / size {
                place(lane, usize::from(lane == 0), lane, size);
            }
            vec![first, dag.operand(node, 1)]
        }
    };
    Some((inputs, bytes))
}

/// `peekThroughBitcasts`.
fn peeled(
    dag: &SelectionDAG,
    mut value: SDValue,
) -> SDValue {
    while dag.opcode(value) == ISD::BitCast {
        value = dag.operand(value, 0);
    }
    value
}

/// `resolveTargetShuffleInputsAndMask`: the inputs the mask reads, each once.
fn resolve(
    dag: &SelectionDAG,
    inputs: &[SDValue],
    bytes: &Bytes,
) -> (Vec<SDValue>, Bytes) {
    let mut used: Vec<SDValue> = Vec::new();
    let mut new: Bytes = [None; 16];
    // In the inputs' order, so the mask's order of them is kept.
    for (index, &input) in inputs.iter().enumerate() {
        if dag.is_undef(peeled(dag, input)) || !bytes.iter().flatten().any(|&(of, _)| of == index) {
            continue;
        }
        let at = used
            .iter()
            .position(|&one| peeled(dag, one) == peeled(dag, input))
            .unwrap_or_else(
                || {
                    used.push(input);
                    used.len() - 1
                },
            );
        for (to, byte) in new.iter_mut().zip(bytes) {
            if let Some((of, from)) = *byte
                && of == index
            {
                *to = Some((at, from));
            }
        }
    }
    (used, new)
}

/// The mask in lanes of `size` bytes, an index past the first input's lanes
/// naming the second's; none if a lane is not moved whole.
fn lanes_of(
    bytes: &Bytes,
    size: usize,
) -> Option<Vec<Option<usize>>> {
    bytes
        .chunks(size)
        .map(|chunk| {
            let mut lane = None;
            for (part, byte) in chunk.iter().enumerate() {
                let Some((input, byte)) = *byte else { continue };
                let from = input * (16 / size) + byte / size;
                if byte % size != part || lane.is_some_and(|lane| lane != from) {
                    return None;
                }
                lane = Some(from);
            }
            Some(lane)
        })
        .collect()
}

/// `canonicalizeShuffleMaskWithCommute`.
fn commutes(mask: &[Option<usize>]) -> bool {
    let size = mask.len();
    // Of one input: its lanes, those in the low half, their positions' sum and
    // the odd positions.
    let key = |second: bool| {
        let of = |lane: &Option<usize>| lane.is_some_and(|lane| (lane >= size) == second);
        let at: Vec<usize> = (0..size).filter(|&at| of(&mask[at])).collect();
        let low = at.iter().filter(|&&at| at < size / 2).count();
        (at.len(), low, at.iter().sum::<usize>(), at.iter().filter(|&&at| at % 2 == 1).count())
    };
    let (one, two) = (key(false), key(true));
    if two.0 != one.0 || two.0 == 0 {
        return two.0 > one.0;
    }
    if two.1 != one.1 {
        return two.1 > one.1;
    }
    if two.2 != one.2 {
        return two.2 < one.2;
    }
    two.3 < one.3
}

/// One instruction: its inputs by index, their type and its immediate.
struct Matched {
    opcode: ISD,
    vt: EVT,
    inputs: Vec<usize>,
    immediate: Option<i64>,
}

fn lane_type(
    size: usize,
    float: bool,
) -> EVT {
    match (float, size) {
        (true, 4) => EVT::Simple(MVT::V4F32),
        (true, 8) => EVT::Simple(MVT::V2F64),
        _ => v128(size as u32 * 8),
    }
}

/// Whether `mask` moves what `want` does; an undefined lane takes anything.
fn moves(
    mask: &[Option<usize>],
    want: impl IntoIterator<Item = usize>,
) -> bool {
    mask.iter().zip(want).all(|(lane, want)| lane.is_none_or(|lane| lane == want))
}

/// `matchUnaryPermuteShuffle`'s 128-bit SSE2 forms, all in the int domain.
fn unary_permute(
    mask: &[Option<usize>],
    size: usize,
) -> Option<Matched> {
    let one = |opcode, vt, order: &[i32]| {
        Some(Matched { opcode, vt, inputs: vec![0], immediate: Some(v4_shuffle_imm(order)) })
    };
    let order = |lanes: &[Option<usize>], first: usize| -> Vec<i32> {
        lanes.iter().map(|lane| lane.map_or(-1, |at| (at - first) as i32)).collect()
    };
    match size {
        4 => one(x86isd::PSHUFD, v128(32), &order(mask, 0)),
        8 => {
            let dwords: Vec<Option<usize>> =
                mask.iter().flat_map(|lane| [lane.map(|at| 2 * at), lane.map(|at| 2 * at + 1)]).collect();
            one(x86isd::PSHUFD, v128(32), &order(&dwords, 0))
        }
        2 => {
            let (low, high) = mask.split_at(4);
            if low.iter().all(|lane| lane.is_none_or(|at| at < 4)) && moves(high, 4..8) {
                return one(x86isd::PSHUFLW, v128(16), &order(low, 0));
            }
            if high.iter().all(|lane| lane.is_none_or(|at| at >= 4)) && moves(low, 0..4) {
                return one(x86isd::PSHUFHW, v128(16), &order(high, 4));
            }
            None
        }
        _ => None,
    }
}

/// `matchBinaryShuffle`: `movsd`, `movss` and the unpacks.
fn binary(
    mask: &[Option<usize>],
    size: usize,
    inputs: usize,
    float: bool,
    allow_float: bool,
) -> Option<Matched> {
    let lanes = mask.len();
    let second = inputs - 1;
    let matched = |opcode, float, inputs| Some(Matched { opcode, vt: lane_type(size, float), inputs, immediate: None });
    if size == 8 && allow_float && moves(mask, [0, 0]) {
        return matched(x86isd::UNPCKL, true, vec![0, 0]);
    }
    if size == 8 && allow_float && moves(mask, [1, 1]) {
        return matched(x86isd::UNPCKH, true, vec![0, 0]);
    }
    if size == 8 && moves(mask, [0, 3]) {
        return matched(x86isd::MOVSD, true, vec![second, 0]);
    }
    if size == 4 && moves(mask, [4, 1, 2, 3]) {
        return matched(x86isd::MOVSS, true, vec![0, second]);
    }
    let unary = inputs == 1;
    let halves = [(x86isd::UNPCKL, 0), (x86isd::UNPCKH, lanes / 2)];
    for (opcode, from) in halves {
        let other = if unary { 0 } else { lanes };
        if moves(mask, (0..lanes).map(|at| from + at / 2 + (at % 2) * other)) {
            return matched(opcode, float, vec![0, second]);
        }
    }
    if !unary {
        for (opcode, from) in halves {
            if moves(mask, (0..lanes).map(|at| from + at / 2 + (1 - at % 2) * lanes)) {
                return matched(opcode, float, vec![second, 0]);
            }
        }
    }
    None
}

/// `matchBinaryPermuteShuffle`: `shufpd` and `shufps`, in the float domain.
fn binary_permute(
    mask: &[Option<usize>],
    size: usize,
    inputs: usize,
) -> Option<Matched> {
    let shuffle = |inputs, immediate| {
        Some(Matched { opcode: x86isd::SHUFP, vt: lane_type(size, true), inputs, immediate: Some(immediate) })
    };
    if size == 8 {
        // Lane 0 of one input, lane 1 of the other, either way round.
        let second = inputs - 1;
        let of = |lane: Option<usize>, input: usize| lane.is_none_or(|at| at / 2 == input);
        let (low, high) =
            [(0, second), (second, 0)].into_iter().find(|&(low, high)| of(mask[0], low) && of(mask[1], high))?;
        let immediate = mask[0].map_or(0, |at| at % 2) | mask[1].map_or(1, |at| at % 2) << 1;
        return shuffle(vec![low, high], immediate as i64);
    }
    if size != 4 {
        return None;
    }
    // Each half of the result reads one input.
    let mut halves = Vec::new();
    for half in mask.chunks(2) {
        let input = half.iter().flatten().next().map_or(0, |at| at / 4);
        if half.iter().flatten().any(|at| at / 4 != input) {
            return None;
        }
        halves.push(input);
    }
    let order: Vec<i32> = mask.iter().map(|lane| lane.map_or(-1, |at| (at % 4) as i32)).collect();
    shuffle(halves, v4_shuffle_imm(&order))
}

/// `combineX86ShuffleChain`'s match of a mask of `size`-byte lanes. `float`:
/// an input is a float vector, or the root is and the chain goes below it.
fn one_instruction(
    mask: &[Option<usize>],
    size: usize,
    inputs: usize,
    float: bool,
    depth: usize,
) -> Option<Matched> {
    let allow_float = float || depth >= 3;
    let allow_int = !float || depth >= 3;
    let float = float && size >= 4;
    (inputs == 1 && allow_int)
        .then(|| unary_permute(mask, size))
        .flatten()
        .or_else(|| binary(mask, size, inputs, float, allow_float))
        .or_else(|| allow_float.then(|| binary_permute(mask, size, inputs)).flatten())
}

/// The replacement of `root`, whose bytes are `bytes` of `inputs`, `depth`
/// shuffles down.
fn chain(
    dag: &mut SelectionDAG,
    root: SDValue,
    mut inputs: Vec<SDValue>,
    mut bytes: Bytes,
    depth: usize,
) -> Option<SDValue> {
    let size = [16, 8, 4, 2, 1].into_iter().find(|&size| lanes_of(&bytes, size).is_some())?;
    let vt = dag.value_type(root);
    // The whole of an input.
    if size == 16 {
        return Some(reinterpreted(dag, vt, inputs[0]));
    }
    let mut mask = lanes_of(&bytes, size)?;
    if inputs.len() == 2 && commutes(&mask) {
        inputs.swap(0, 1);
        bytes = bytes.map(|byte| byte.map(|(input, from)| (1 - input, from)));
        mask = lanes_of(&bytes, size)?;
    }
    // The pin's `FloatDomain` for a chain of two inputs. DEVIATE X86V3-PERM
    // (owner x86-m64, exit 2027-01-31): one float input stays open to
    // `pshufd`, which needs no copy of a live source where the pin's `shufps`
    // does. A half that is only stored needs neither (`movhps`).
    let floating = |t: EVT| t.is_vector() && t.element().is_floating_point();
    let float = (inputs.len() == 2 || (size == 8 && only_stored(dag, root)))
        && (inputs.iter().any(|&input| floating(dag.value_type(peeled(dag, input)))) || (floating(vt) && depth >= 1));
    let found = one_instruction(&mask, size, inputs.len(), float, depth)?;
    // Nothing to do.
    if depth == 0 && dag.opcode(root) == found.opcode {
        return None;
    }
    let mut operands: Vec<SDValue> =
        found.inputs.iter().map(|&input| reinterpreted(dag, found.vt, inputs[input])).collect();
    if let Some(immediate) = found.immediate {
        operands.push(dag.get_constant_with(immediate as u128, EVT::I8, true, false));
    }
    let combined = dag.get_node(found.opcode, found.vt, &operands);
    Some(reinterpreted(dag, vt, combined))
}

/// Input `at` replaced by what it shuffles, then the chain from there.
fn recurse(
    dag: &mut SelectionDAG,
    root: SDValue,
    inputs: &[SDValue],
    bytes: &Bytes,
    at: usize,
    depth: usize,
) -> Option<SDValue> {
    if depth >= MAX_DEPTH {
        return None;
    }
    // `peekThroughOneUseBitcasts`.
    let mut op = inputs[at];
    while dag.opcode(op) == ISD::BitCast && dag.users(op).count() == 1 {
        op = dag.operand(op, 0);
    }
    let (under, moved) = decode(dag, op)?;
    let mut all = inputs.to_vec();
    let mut slots = Vec::new();
    for input in under {
        let found = all.iter().position(|&one| peeled(dag, one) == peeled(dag, input));
        slots.push(found.unwrap_or_else(|| {
            if slots.is_empty() {
                all[at] = input;
                at
            } else {
                all.push(input);
                all.len() - 1
            }
        }));
    }
    let composed = bytes.map(|byte| {
        let (input, from) = byte?;
        if input != at {
            return Some((input, from));
        }
        moved[from].map(|(input, from)| (slots[input], from))
    });
    descend(dag, root, &all, &composed, depth)
}

/// `combineX86ShufflesRecursively` past the expansion: each input in turn, the
/// deepest chain that matches winning, else this one.
fn descend(
    dag: &mut SelectionDAG,
    root: SDValue,
    inputs: &[SDValue],
    bytes: &Bytes,
    depth: usize,
) -> Option<SDValue> {
    let (inputs, bytes) = resolve(dag, inputs, bytes);
    if inputs.is_empty() {
        let vt = dag.value_type(root);
        return Some(dag.get_undef(vt));
    }
    if inputs.len() < MAX_DEPTH - depth {
        for at in 0..inputs.len() {
            if let Some(done) = recurse(dag, root, &inputs, &bytes, at, depth + 1) {
                return Some(done);
            }
        }
    }
    if inputs.len() > 2 {
        return None;
    }
    chain(dag, root, inputs, bytes, depth)
}

/// The replacement of the shuffle `node` and the shuffles under it.
pub(super) fn combine_shuffle_chain(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (inputs, bytes) = decode(dag, node)?;
    if let Some(combined) = descend(dag, node, &inputs, &bytes, 0) {
        return Some(combined);
    }
    // "Simplify source operands based on shuffle mask."
    let operands = simplified_inputs(dag, &inputs, &bytes, 0)?;
    let mut all: Vec<SDValue> = (0..dag.node(node).ops.len()).map(|at| dag.operand(node, at)).collect();
    all[..operands.len()].copy_from_slice(&operands);
    let (opcode, vt) = (dag.opcode(node), dag.value_type(node));
    Some(dag.get_node(opcode, vt, &all))
}

/// The bytes of a value its user reads.
type Demanded = [bool; 16];

/// The inputs of a shuffle moving `bytes`, one of them replaced by a form that
/// keeps only the bytes read of it.
fn simplified_inputs(
    dag: &mut SelectionDAG,
    inputs: &[SDValue],
    bytes: &Bytes,
    depth: usize,
) -> Option<Vec<SDValue>> {
    for (at, &input) in inputs.iter().enumerate() {
        let mut demanded: Demanded = [false; 16];
        for &(of, from) in bytes.iter().flatten() {
            // An operand named twice is read both ways.
            if inputs[of] == input {
                demanded[from] = true;
            }
        }
        if let Some(simpler) = simplify_demanded(dag, input, demanded, depth + 1) {
            let mut new = inputs.to_vec();
            new[at] = simpler;
            return Some(new);
        }
    }
    None
}

/// `SimplifyDemandedVectorEltsForTargetNode` of a shuffle read by one user,
/// which reads `demanded` of it: undefined, one of its inputs, itself over
/// simpler inputs, or the chain combined with the other bytes undefined.
fn simplify_demanded(
    dag: &mut SelectionDAG,
    value: SDValue,
    demanded: Demanded,
    depth: usize,
) -> Option<SDValue> {
    if depth >= MAX_DEPTH || dag.users(value).count() != 1 {
        return None;
    }
    let vt = dag.value_type(value);
    if dag.opcode(value) == ISD::BitCast {
        let under = dag.operand(value, 0);
        let simpler = simplify_demanded(dag, under, demanded, depth)?;
        return Some(reinterpreted(dag, vt, simpler));
    }
    // `SimplifyDemandedVectorElts` of a lane-wise integer operation: a lane
    // read needs the same lane of both operands, all its bytes (the carries).
    if matches!(
        dag.opcode(value),
        ISD::Add | ISD::Sub | ISD::And | ISD::Or | ISD::Xor
    ) && vt.is_vector() {
        let lane_bytes = (vt.element().size_in_bits() / 8) as usize;
        if lane_bytes == 0 || 16 % lane_bytes != 0 {
            return None;
        }
        let mut lanes = demanded;
        for lane in demanded.chunks(lane_bytes).enumerate() {
            if lane.1.iter().any(|&read| read) {
                lanes[lane.0 * lane_bytes..(lane.0 + 1) * lane_bytes].fill(true);
            }
        }
        let mut operands = [dag.operand(value, 0), dag.operand(value, 1)];
        let mut changed = false;
        for operand in &mut operands {
            if let Some(simpler) = simplify_demanded(dag, *operand, lanes, depth + 1) {
                *operand = simpler;
                changed = true;
            }
        }
        return changed.then(|| dag.get_node(dag.opcode(value), vt, &operands));
    }
    let (inputs, mut bytes) = decode(dag, value)?;
    for (byte, read) in bytes.iter_mut().zip(demanded) {
        if !read {
            *byte = None;
        }
    }
    if bytes.iter().all(Option::is_none) {
        return Some(dag.get_undef(vt));
    }
    for (index, &input) in inputs.iter().enumerate() {
        if bytes.iter().enumerate().all(|(at, byte)| byte.is_none_or(|byte| byte == (index, at))) {
            return Some(reinterpreted(dag, vt, input));
        }
    }
    if let Some(operands) = simplified_inputs(dag, &inputs, &bytes, depth) {
        let mut all: Vec<SDValue> = (0..dag.node(value).ops.len()).map(|at| dag.operand(value, at)).collect();
        all[..operands.len()].copy_from_slice(&operands);
        let opcode = dag.opcode(value);
        return Some(dag.get_node(opcode, vt, &all));
    }
    if demanded.iter().all(|&read| read) {
        return None;
    }
    descend(dag, value, &inputs, &bytes, 0).filter(|&combined| combined != value)
}
