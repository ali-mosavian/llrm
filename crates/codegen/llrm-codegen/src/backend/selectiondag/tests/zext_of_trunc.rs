use super::*;
use crate::backend::selectiondag::{MemBase, MemInfo};

fn byte(dag: &mut SelectionDAG) -> SDValue {
    let ptr = dag.get_register(EVT::I64, 7);
    let chain = dag.entry_node();
    let info = MemInfo {
        mem_vt: EVT::I8,
        align: 1,
        volatile: false,
        base: MemBase::Stack(1),
        ext: None,
        space: 0,
        ordering: None,
    };
    dag.get_load(EVT::I8, chain, ptr, info)
}

fn zext_of_trunc(
    dag: &mut SelectionDAG,
    x: SDValue,
) -> SDValue {
    let narrow = dag.get_node(ISD::Truncate, EVT::I32, &[x]);
    dag.get_node(ISD::ZeroExtend, EVT::I64, &[narrow])
}

/// `zext (trunc x)` of a value known to fit 32 bits kept a `movzx rcx, ecx` in
/// the address of `s + zext(b) * 11` once `MUL_IMM` had known bits: the pin's
/// `getNode` returns the wide value when the truncated bits are known zero.
#[test]
fn zext_of_trunc_of_a_value_with_zero_high_bits_is_the_value() {
    let mut dag = dag();
    let r = dag.get_register(EVT::I64, 5);
    let by = dag.get_constant(40, EVT::I8);
    let x = dag.get_node(ISD::Srl, EVT::I64, &[r, by]);
    assert_eq!(zext_of_trunc(&mut dag, x), x);
}

/// An unknown wide value keeps the pair: it clears bits 32..64.
#[test]
fn zext_of_trunc_of_an_unknown_value_stays() {
    let mut dag = dag();
    let x = dag.get_register(EVT::I64, 5);
    let r = zext_of_trunc(&mut dag, x);
    assert_eq!(dag.opcode(r), ISD::ZeroExtend);
}

/// The pin leaves an `and` source alone: targets read the pair as a
/// `zext_inreg`.
#[test]
fn zext_of_trunc_of_an_and_stays() {
    let mut dag = dag();
    let b = byte(&mut dag);
    let w = dag.get_node(ISD::ZeroExtend, EVT::I64, &[b]);
    let r5 = dag.get_register(EVT::I64, 5);
    let x = dag.get_node(ISD::And, EVT::I64, &[w, r5]);
    assert_eq!(dag.opcode(x), ISD::And);
    let r = zext_of_trunc(&mut dag, x);
    assert_eq!(dag.opcode(r), ISD::ZeroExtend);
}
