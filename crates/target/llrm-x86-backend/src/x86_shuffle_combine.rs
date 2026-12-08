//! `combineX86ShufflesRecursively` and `combineX86ShuffleChain` for shuffles of
//! one input: the chain of target shuffles under a node is composed byte by
//! byte, and replaced where one instruction (or none) does the same.
//!
//! # Example
//!
//! ```text
//! pshuflw $0xee (pshufd $0xec x)   =>  pshufd $0xef x
//! pshufd $0xe4 x                   =>  x
//! ```
//!
//! DEVIATE X86V3 (owner x86-m64): only one-input chains of `pshufd`,
//! `pshuflw`, `pshufhw` and self-unpacks are composed; no second input, zero
//! lane, `shufps`, pack or shift is.

use llrm_codegen::backend::selectiondag::dag::{SDValue, SelectionDAG};
use llrm_codegen::backend::selectiondag::isd::ISD;
use llrm_codegen::backend::selectiondag::mvt::EVT;

use super::x86_lowering::{reinterpreted, v128, x86isd};

/// The byte of the input each byte of the result is; none: any.
type Bytes = [Option<u8>; 16];

/// `MaxShuffleCombineDepth`.
const MAX_DEPTH: usize = 8;

/// `getTargetShuffleInputs`: the bytes a one-input target shuffle moves, and
/// that input.
fn decode(
    dag: &SelectionDAG,
    node: SDValue,
) -> Option<(Bytes, SDValue)> {
    let opcode = dag.opcode(node);
    let identity: Bytes = std::array::from_fn(|byte| Some(byte as u8));
    let mut bytes = identity;
    // Result lane `to` of `size` bytes is the input's lane `from`.
    let mut place = |to: usize, from: Option<usize>, size: usize| {
        for part in 0..size {
            bytes[to * size + part] = from.map(|from| (from * size + part) as u8);
        }
    };
    match opcode {
        x86isd::PSHUFD | x86isd::PSHUFLW | x86isd::PSHUFHW => {
            let order = dag.constant(dag.operand(node, 1))?;
            let (first, size) = match opcode {
                x86isd::PSHUFD => (0, 4),
                x86isd::PSHUFLW => (0, 2),
                _ => (4, 2),
            };
            for lane in 0..4 {
                place(first + lane, Some(first + (order >> (2 * lane)) as usize % 4), size);
            }
        }
        x86isd::UNPCKL | x86isd::UNPCKH => {
            let (one, two) = (dag.operand(node, 0), dag.operand(node, 1));
            if one != two && !dag.is_undef(two) {
                return None;
            }
            let size = dag.value_type(node).element().size_in_bits() as usize / 8;
            let lanes = 16 / size;
            let from = if opcode == x86isd::UNPCKH { lanes / 2 } else { 0 };
            for lane in 0..lanes {
                let read = lane % 2 == 0 || one == two;
                place(lane, read.then_some(from + lane / 2), size);
            }
        }
        _ => return None,
    }
    Some((bytes, dag.operand(node, 0)))
}

/// The lanes of `size` bytes `bytes` moves, if it moves whole ones.
fn lanes_of(
    bytes: &Bytes,
    size: usize,
) -> Option<Vec<Option<usize>>> {
    bytes
        .chunks(size)
        .map(|chunk| {
            let mut lane = None;
            for (part, byte) in chunk.iter().enumerate() {
                let Some(byte) = byte.map(usize::from) else { continue };
                if byte % size != part || lane.is_some_and(|lane| lane != byte / size) {
                    return None;
                }
                lane = Some(byte / size);
            }
            Some(lane)
        })
        .collect()
}

/// The immediate of four lanes counted from `first`; an undefined one keeps
/// its place.
fn order_of(
    lanes: &[Option<usize>],
    first: usize,
) -> Option<u128> {
    lanes
        .iter()
        .enumerate()
        .try_fold(
            0,
            |order, (at, lane)| {
                let from = lane.map_or(Some(at), |lane| lane.checked_sub(first).filter(|from| *from < 4))?;
                Some(order | (from as u128) << (2 * at))
            },
        )
}

/// One instruction that moves `bytes` of `input`, as an opcode, its type and
/// its immediate (none: a self-unpack).
fn one_instruction(bytes: &Bytes) -> Option<(ISD, EVT, Option<u128>)> {
    if let Some(order) = lanes_of(bytes, 4).and_then(|lanes| order_of(&lanes, 0)) {
        return Some((x86isd::PSHUFD, v128(32), Some(order)));
    }
    if let Some(words) = lanes_of(bytes, 2) {
        let (low, high) = words.split_at(4);
        let kept = |half: &[Option<usize>], first: usize| {
            half.iter().zip(first..).all(|(at, want)| at.is_none_or(|at| at == want))
        };
        if kept(high, 4)
            && let Some(order) = order_of(low, 0)
        {
            return Some((x86isd::PSHUFLW, v128(16), Some(order)));
        }
        if kept(low, 0)
            && let Some(order) = order_of(high, 4)
        {
            return Some((x86isd::PSHUFHW, v128(16), Some(order)));
        }
    }
    [1, 2, 4, 8]
        .into_iter()
        .find_map(
            |size| {
                let lanes = lanes_of(bytes, size)?;
                [(x86isd::UNPCKL, 0), (x86isd::UNPCKH, lanes.len() / 2)].into_iter().find_map(|(opcode, from)| {
                    let fits = lanes.iter().enumerate().all(|(at, lane)| lane.is_none_or(|lane| lane == from + at / 2));
                    fits.then(|| (opcode, v128(size as u32 * 8), None))
                })
            },
        )
}

/// The replacement of the shuffle `node` and the one-use shuffles under it.
pub(super) fn combine_shuffle_chain(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (mut bytes, mut input) = decode(dag, node)?;
    let mut above = node;
    let mut depth = 0;
    // Only the node above reads `value` (a self-unpack reads it twice).
    let owned = |dag: &SelectionDAG, value: SDValue, above: SDValue| dag.users(value).all(|user| user == above.node);
    while depth < MAX_DEPTH {
        let mut under = input;
        while dag.opcode(under) == ISD::BitCast && owned(dag, under, above) {
            above = under;
            under = dag.operand(under, 0);
        }
        if !owned(dag, under, above) {
            break;
        }
        let Some((inner, source)) = decode(dag, under) else { break };
        bytes = bytes.map(|byte| byte.and_then(|byte| inner[usize::from(byte)]));
        (above, input) = (under, source);
        depth += 1;
    }
    let vt = dag.value_type(node);
    if bytes.iter().enumerate().all(|(at, byte)| byte.is_none_or(|byte| usize::from(byte) == at)) {
        return Some(reinterpreted(dag, vt, input));
    }
    if depth == 0 {
        return None;
    }
    let (opcode, of, order) = one_instruction(&bytes)?;
    let source = reinterpreted(dag, of, input);
    let second = match order {
        Some(order) => dag.get_constant_with(order, EVT::I8, true, false),
        None => source,
    };
    let combined = dag.get_node(opcode, of, &[source, second]);
    Some(reinterpreted(dag, vt, combined))
}
