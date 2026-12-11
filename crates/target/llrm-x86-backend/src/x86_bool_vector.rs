//! Boolean vectors (`<N x i1>`) on SSE2, where no register holds them: a cast
//! of one to an integer is a `pmovmskb` of its sign-extended lanes
//! (`combineBitcastvxi1`), and the extension of one cast from an integer is a
//! broadcast of the integer, a mask of each lane's bit and a compare with the
//! mask (`combineToExtendBoolVectorInReg`).
//!
//! [pin]:
//! https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp

use llrm_codegen::backend::selectiondag::dag::{SDValue, SelectionDAG};
use llrm_codegen::backend::selectiondag::dag_combiner::CombineLevel;
use llrm_codegen::backend::selectiondag::isd::{CondCode, ISD};
use llrm_codegen::backend::selectiondag::mvt::{EVT, MVT};

use super::x86_lowering::x86isd;

/// `combineBitcast`'s first case, `(iN bitcast (vNi1 x))` before type
/// legalization: the lanes sign-extended to the width a `movmsk` reads, and
/// its mask. `combineBitcastvxi1` at SSE2 (no AVX, so no `v4i64`/`v8i32`
/// sign-extension of a wide compare).
pub(super) fn combine_bitcast_of_bool_vector(
    dag: &mut SelectionDAG,
    node: SDValue,
    level: CombineLevel,
    sse2: bool,
) -> Option<SDValue> {
    let (vt, source) = (dag.value_type(node), dag.operand(node, 0));
    let source_vt = dag.value_type(source);
    if level != CombineLevel::BeforeLegalizeTypes
        || !sse2
        || !source_vt.is_vector()
        || source_vt.element() != EVT::I1
        || !vt.is_integer()
        || vt.is_vector()
    {
        return None;
    }
    let lanes = source_vt.lanes();
    let wide = match lanes {
        2 => EVT::Simple(MVT::V2I64),
        4 => EVT::Simple(MVT::V4I32),
        8 => EVT::Simple(MVT::V8I16),
        16 => EVT::Simple(MVT::V16I8),
        32 => EVT::Simple(MVT::V32I8),
        _ => return None,
    };
    let mut extended = dag.get_node(ISD::SignExtend, wide, &[source]);
    let mask = match lanes {
        16 => movmsk(dag, extended),
        32 => {
            // `getMOVMSK`: two 128-bit masks, the high one shifted up.
            let (low, high) = split_halves(dag, extended);
            let (low, high) = (movmsk(dag, low), movmsk(dag, high));
            let by = dag.get_constant(16, EVT::I8);
            let high = dag.get_node(ISD::Shl, EVT::I32, &[high, by]);
            dag.get_node(ISD::Or, EVT::I32, &[low, high])
        }
        8 => {
            // `widenSubVector` to 256 bits and the truncate to bytes: the
            // lanes packed, the upper half undefined.
            let undef = dag.get_undef(wide);
            extended = dag.get_node(ISD::ConcatVectors, EVT::Simple(MVT::V16I16), &[extended, undef]);
            let bytes = dag.get_node(ISD::Truncate, EVT::Simple(MVT::V16I8), &[extended]);
            dag.get_node(x86isd::MOVMSK, EVT::I32, &[bytes])
        }
        _ => dag.get_node(x86isd::MOVMSK, EVT::I32, &[extended]),
    };
    let int_vt = EVT::integer(lanes);
    let mask = dag.get_zext_or_trunc(mask, int_vt);
    Some(dag.get_node(ISD::BitCast, vt, &[mask]))
}

fn movmsk(
    dag: &mut SelectionDAG,
    vector: SDValue,
) -> SDValue {
    dag.get_node(x86isd::MOVMSK, EVT::I32, &[vector])
}

/// `SplitVector`: the low and high halves.
fn split_halves(
    dag: &mut SelectionDAG,
    vector: SDValue,
) -> (SDValue, SDValue) {
    let vt = dag.value_type(vector);
    let EVT::Simple(lane) = vt.element() else { panic!("a simple lane") };
    let half = EVT::vector(lane, vt.lanes() / 2);
    let at = EVT::I64;
    let (low, high) = (dag.get_constant(0, at), dag.get_constant(u128::from(vt.lanes() / 2), at));
    (
        dag.get_node(ISD::ExtractSubvector, half, &[vector, low]),
        dag.get_node(ISD::ExtractSubvector, half, &[vector, high]),
    )
}

/// `combineToExtendBoolVectorInReg`: `(ext (vNi1 bitcast (iN x)))` to lanes of
/// 8 to 64 bits, before the operations are legalized, with no AVX-512.
pub(super) fn combine_extend_bool_vector_in_reg(
    dag: &mut SelectionDAG,
    node: SDValue,
    level: CombineLevel,
    sse2: bool,
) -> Option<SDValue> {
    let opcode = dag.opcode(node);
    let (vt, cast) = (dag.value_type(node), dag.operand(node, 0));
    if level > CombineLevel::AfterLegalizeTypes
        || !sse2
        || !vt.is_vector()
        || !matches!(vt.element().size_in_bits(), 8 | 16 | 32 | 64)
        || !vt.element().is_integer()
        || dag.value_type(cast).element() != EVT::I1
        || dag.opcode(cast) != ISD::BitCast
    {
        return None;
    }
    let scalar = dag.operand(cast, 0);
    let scalar_vt = dag.value_type(scalar);
    if !scalar_vt.is_integer() || scalar_vt.is_vector() {
        return None;
    }
    let lane_vt = vt.element();
    let lane_bits = lane_vt.size_in_bits();
    let lanes = vt.lanes();
    assert_eq!(lanes, scalar_vt.size_in_bits(), "a bool vector of the integer's width");
    let vector = if lanes > lane_bits {
        // The integer is split into sub-sections to broadcast: `i16` to
        // `v16i8` is `i16` to `v8i16` to `v16i8` with two sections.
        let scale = lanes / lane_bits;
        let EVT::Simple(scalar_mvt) = scalar_vt else { return None };
        let broadcast = EVT::vector(scalar_mvt, lane_bits);
        let held = dag.get_node(ISD::ScalarToVector, broadcast, &[scalar]);
        let held = dag.get_node(ISD::BitCast, vt, &[held]);
        let mask: Vec<i32> =
            (0..scale).flat_map(|section| std::iter::repeat_n(section as i32, lane_bits as usize)).collect();
        dag.get_vector_shuffle(vt, held, held, &mask)
    } else {
        // Smaller than a lane: any-extended and broadcast to every lane.
        let widened = dag.get_any_ext_or_trunc(scalar, lane_vt);
        dag.get_splat_build_vector(vt, widened)
    };
    let bits: Vec<SDValue> = (0..lanes).map(|lane| dag.get_constant(1u128 << (lane % lane_bits), lane_vt)).collect();
    let bit_mask = dag.get_build_vector(vt, &bits);
    let masked = dag.get_node(ISD::And, vt, &[vector, bit_mask]);
    // Compared with the mask and sign-extended; for a sign extension that is
    // all, otherwise the result is shifted down for a zero extension.
    let compare_vt = EVT::vector(MVT::I1, lanes);
    let equal = dag.get_setcc(compare_vt, masked, bit_mask, CondCode::SetEq);
    let extended = dag.get_sext_or_trunc(equal, vt);
    if opcode == ISD::SignExtend {
        return Some(extended);
    }
    let by = dag.get_constant(u128::from(lane_bits - 1), lane_vt);
    let by = dag.get_splat_build_vector(vt, by);
    Some(dag.get_node(ISD::Srl, vt, &[extended, by]))
}
