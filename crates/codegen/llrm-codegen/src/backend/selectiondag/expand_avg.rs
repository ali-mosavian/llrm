//! `TargetLowering::expandAVG`
//! ([L11450](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp#L11450)):
//! the average of two values without a node for it. Shared by the operation
//! legalizer (a legal width) and the type legalizer (a width it has expanded).

use super::actions::TargetLowering;
use super::dag::{SDValue, SelectionDAG};
use super::isd::ISD;
use super::known_bits::{masked_value_is_zero, num_sign_bits, scalar_bits};
use super::mvt::EVT;

/// `truncate_free` is `isTruncateFree(from, to)`.
pub fn expand_avg(
    dag: &mut SelectionDAG,
    tli: &TargetLowering,
    truncate_free: impl Fn(EVT, EVT) -> bool,
    node: SDValue,
) -> SDValue {
    let op = dag.opcode(node);
    let (lhs, rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    let vt = dag.value_type(node);
    let bits = scalar_bits(vt);
    let floor = matches!(op, ISD::AvgFloorS | ISD::AvgFloorU);
    let signed = matches!(op, ISD::AvgFloorS | ISD::AvgCeilS);
    let shift = if signed { ISD::Sra } else { ISD::Srl };
    let amount_type = tli.types.shift_amount_type(vt);

    // If the operands are already extended, we can add+shift.
    let extended = |value| {
        if signed { num_sign_bits(dag, value) >= 2 } else { masked_value_is_zero(dag, value, 1 << (bits - 1)) }
    };
    if extended(lhs) && extended(rhs) {
        let sum = sum_of(dag, vt, lhs, rhs, floor);
        let one = dag.get_constant(1, amount_type);
        return dag.get_node(shift, vt, &[sum, one]);
    }

    if vt.is_integer() && !vt.is_vector() {
        // For scalars, see if we can efficiently extend/truncate to use
        // add+shift.
        let wide = EVT::integer(2 * bits);
        if tli.types.is_type_legal(wide) && truncate_free(wide, vt) {
            let extend = if signed { ISD::SignExtend } else { ISD::ZeroExtend };
            let (lhs, rhs) = (dag.get_node(extend, wide, &[lhs]), dag.get_node(extend, wide, &[rhs]));
            let sum = sum_of(dag, wide, lhs, rhs, floor);
            // Just use SRL as we will be truncating away the extended sign
            // bits.
            let one = dag.get_constant(1, tli.types.shift_amount_type(wide));
            let average = dag.get_node(ISD::Srl, wide, &[sum, one]);
            return dag.get_node(ISD::Truncate, vt, &[average]);
        }
        // avgflooru(lhs, rhs) -> or(lshr(add(lhs, rhs),1),shl(overflow,
        // typesize-1))
        if op == ISD::AvgFloorU
            && !tli.types.is_type_legal(vt)
            && tli.is_operation_legal_or_custom(ISD::UAddO, tli.types.type_to_expand_to(vt))
        {
            let sum = dag.get_node_multi(ISD::UAddO, &[vt, tli.types.set_cc_result_type(vt)], &[rhs, lhs]);
            let overflow = SDValue { node: sum.node, res: 1 };
            let one = dag.get_constant(1, amount_type);
            let half = dag.get_node(ISD::Srl, vt, &[sum, one]);
            let overflow = dag.get_any_ext_or_trunc(overflow, vt);
            let top = dag.get_constant(u128::from(bits - 1), amount_type);
            let overflow = dag.get_node(ISD::Shl, vt, &[overflow, top]);
            return dag.get_node(ISD::Or, vt, &[half, overflow]);
        }
    }

    // avgceil(lhs, rhs) -> sub(or(lhs,rhs),shr(xor(lhs,rhs),1))
    // avgfloor(lhs, rhs) -> add(and(lhs,rhs),shr(xor(lhs,rhs),1))
    let (lhs, rhs) = (dag.get_node(ISD::Freeze, vt, &[lhs]), dag.get_node(ISD::Freeze, vt, &[rhs]));
    let (join, common) = if floor { (ISD::Add, ISD::And) } else { (ISD::Sub, ISD::Or) };
    let common = dag.get_node(common, vt, &[lhs, rhs]);
    let differ = dag.get_node(ISD::Xor, vt, &[lhs, rhs]);
    // A vector shifts by a vector of the amount.
    let one = dag.get_constant(1, if vt.is_vector() { vt } else { amount_type });
    let half = dag.get_node(shift, vt, &[differ, one]);
    dag.get_node(join, vt, &[common, half])
}

/// The sum an average halves: `lhs + rhs`, and one more to round up.
fn sum_of(
    dag: &mut SelectionDAG,
    vt: EVT,
    lhs: SDValue,
    rhs: SDValue,
    floor: bool,
) -> SDValue {
    let sum = dag.get_node(ISD::Add, vt, &[lhs, rhs]);
    if floor {
        return sum;
    }
    let one = dag.get_constant(1, vt);
    dag.get_node(ISD::Add, vt, &[sum, one])
}
