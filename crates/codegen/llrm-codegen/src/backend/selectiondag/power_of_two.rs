//! Whether a value is a power of two (the pin's
//! `SelectionDAG::isKnownToBeAPowerOfTwo`).
//!
//! # How it works
//! [`is_known_to_be_a_power_of_two`] is the pin's switch, not a known-bits
//! query: a constant, `x & -x`, `shl 1, x`, `srl signbit, x`, and the nodes
//! that keep the property (`truncate`, rotates, `bswap`, `bitreverse`, the
//! min and max pairs, `select`, `zero_extend`, a shuffle or an element of a
//! vector whose lanes are). It stops at `MaxRecursionDepth`.
//!
//! # Runs
//! `foldLogicOfSetCCs`, for two single-bit tests of one value.
//!
//! # See also
//! LLVM's
//! [`isKnownToBeAPowerOfTwo`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/SelectionDAG.cpp#L4742).

use super::dag::{SDValue, SelectionDAG};
use super::fold::mask;
use super::isd::ISD;
use super::known_bits::{known_bits_at, scalar_bits};
use super::poison::{Lanes, known_never_zero, shuffle_demanded};

/// `MaxRecursionDepth`.
const MAX_DEPTH: u32 = 6;

/// `isKnownToBeAPowerOfTwo(Val, OrZero)`: every lane of `value`.
pub(super) fn is_known_to_be_a_power_of_two(
    dag: &SelectionDAG,
    value: SDValue,
    or_zero: bool,
) -> bool {
    Lanes::all(dag, value).is_some_and(|lanes| power_of_two(dag, value, lanes, or_zero, 0))
}

/// `isConstOrConstSplat(Op, DemandedElts)`: the one constant the demanded
/// lanes of a build vector hold, or a scalar constant.
fn const_or_splat(
    dag: &SelectionDAG,
    value: SDValue,
    lanes: Lanes,
) -> Option<u128> {
    if dag.opcode(value) != ISD::BuildVector {
        return dag.constant(value);
    }
    let mut found = None;
    for at in (0..dag.node(value).ops.len()).filter(|&at| lanes.has(at as u32)) {
        let lane = dag.constant(dag.operand(value, at))?;
        if found.is_some_and(|first| first != lane) {
            return None;
        }
        found = Some(lane);
    }
    found
}

fn power_of_two(
    dag: &SelectionDAG,
    value: SDValue,
    lanes: Lanes,
    or_zero: bool,
    depth: u32,
) -> bool {
    if depth >= MAX_DEPTH {
        return false;
    }
    let width = scalar_bits(dag.value_type(value));
    let is_power = |constant: u128| {
        let constant = constant & mask(width);
        (or_zero && constant == 0) || constant.is_power_of_two()
    };
    // `matchUnaryPredicate`: a constant, or a build vector of them.
    if let Some(constant) = dag.constant(value) {
        if is_power(constant) {
            return true;
        }
    } else if dag.opcode(value) == ISD::BuildVector
        && (0..dag.node(value).ops.len())
            .all(|at| !lanes.has(at as u32) || dag.constant(dag.operand(value, at)).is_some_and(is_power))
    {
        return true;
    }
    let again =
        |operand: usize, lanes: Lanes| power_of_two(dag, dag.operand(value, operand), lanes, or_zero, depth + 1);
    let non_zero = || or_zero || known_never_zero(dag, value, Some(lanes), depth);
    match dag.opcode(value) {
        ISD::ExtractElement => {
            let vector = dag.operand(value, 0);
            let vector_vt = dag.value_type(vector);
            // "Skip scalable vectors or implicit extensions."
            if vector_vt.element().size_in_bits() != width {
                return false;
            }
            let count = vector_vt.lanes();
            let demanded = match dag.constant(dag.operand(value, 1)) {
                Some(at) if at < u128::from(count) && count <= 128 => Some(Lanes(1 << at)),
                _ => Lanes::of(count),
            };
            demanded.is_some_and(|demanded| power_of_two(dag, vector, demanded, or_zero, depth + 1))
        }
        ISD::And => {
            // `x & -x` is a power of two (zero for zero): "so if we find the
            // pattern return whether we know `x` is non-zero."
            for (x, other) in [(0, 1), (1, 0)] {
                let (x, other) = (dag.operand(value, x), dag.operand(value, other));
                if dag.opcode(other) != ISD::Sub || dag.operand(other, 1) != x {
                    continue;
                }
                let minuend = dag.operand(other, 0);
                let negated = dag.is_null_constant(minuend) || dag.is_build_vector_all(minuend, false);
                let masked = || {
                    let all = mask(width);
                    known_bits_at(dag, minuend, depth + 1).zero & all == all
                };
                if negated || masked() {
                    return or_zero || known_never_zero(dag, x, Some(lanes), depth);
                }
            }
            false
        }
        // "A left-shift of a constant one will have exactly one bit set
        // because shifting the bit off the end is undefined."
        ISD::Shl => const_or_splat(dag, dag.operand(value, 0), lanes) == Some(1) || (non_zero() && again(0, lanes)),
        // "A logical right-shift of a constant sign-bit will have exactly one
        // bit set."
        ISD::Srl => {
            const_or_splat(dag, dag.operand(value, 0), lanes).is_some_and(|c| c & mask(width) == 1 << (width - 1))
                || (non_zero() && again(0, lanes))
        }
        ISD::Truncate => non_zero() && again(0, lanes),
        ISD::Rotl | ISD::Rotr | ISD::BSwap | ISD::BitReverse | ISD::ZeroExtend => again(0, lanes),
        ISD::SMin | ISD::SMax | ISD::UMin | ISD::UMax => again(1, lanes) && again(0, lanes),
        ISD::Select | ISD::VSelect => again(2, lanes) && again(1, lanes),
        ISD::VectorShuffle => {
            let Some((lhs, rhs)) = shuffle_demanded(dag.shuffle_mask(value), lanes) else { return false };
            // "All demanded elements from LHS must be known power of two."
            (lhs.0 == 0 || again(0, lhs)) && (rhs.0 == 0 || again(1, rhs))
        }
        _ => false,
    }
}
