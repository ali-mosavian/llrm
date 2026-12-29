//! `MatchRotate`: a shift InstCombine merged into an `add`, `mul` or `udiv`
//! is extracted again, and an `or` of two truncations is a truncated rotate.

use super::super::dag_combiner::{CombineLevel, DagCombiner};
use super::super::x86_lowering::X86Lowering;
use super::*;

fn combined(build: impl FnOnce(&mut SelectionDAG, SDValue) -> SDValue) -> (SelectionDAG, SDValue) {
    let mut dag = dag();
    let x = dag.get_register(EVT::I32, 5);
    let root = build(&mut dag, x);
    dag.set_root(root);
    let mut hooks = X86Lowering {
        imul_if_smaller: false,
        for_size: false,
        hot_chains: false,
        share_products: false,
        cmov: true,
        sse2: false,
        min_size: false,
        three_address_adds: false,
        i16_mul_chains: false,
        packs_by_push: false,
        imul_over_chains: false,
        sext_load: false,
        zext_free: false,
        status_word_tests: false,
        multiply_early_out: None,
        locked_stack_op: Default::default(),
        profile: None,
    };
    let tli = TargetLowering::x86_32(Features::default(), MVT::I32);
    DagCombiner::new(&mut dag, &mut hooks, CombineLevel::BeforeLegalizeTypes).with_tli(&tli).run();
    let root = dag.get_root();
    (dag, root)
}

fn constant(
    dag: &mut SelectionDAG,
    value: u128,
) -> SDValue {
    dag.get_constant(value, EVT::I32)
}

/// `(or (mul x, 80), (srl (mul x, 5), 28))` stayed an `or` of a `mul` and a
/// shift: the shift InstCombine folded into the multiply was not pulled out,
/// so no rotate (`rol`) was formed. `(add x, x)` against `(srl x, 31)` and a
/// shift hidden in a shift are the same.
#[test]
fn a_shift_hidden_in_another_operation_is_a_rotate() {
    type Build = fn(&mut SelectionDAG, SDValue) -> SDValue;
    let shapes: [(&str, Build); 3] = [
        ("mul", |dag, x| {
            let (five, scaled, by) = (constant(dag, 5), constant(dag, 80), constant(dag, 28));
            let hidden = dag.get_node(ISD::Mul, EVT::I32, &[x, scaled]);
            let product = dag.get_node(ISD::Mul, EVT::I32, &[x, five]);
            let shifted = dag.get_node(ISD::Srl, EVT::I32, &[product, by]);
            dag.get_node(ISD::Or, EVT::I32, &[hidden, shifted])
        }),
        ("add", |dag, x| {
            let (hidden, by) = (dag.get_node(ISD::Add, EVT::I32, &[x, x]), constant(dag, 31));
            let shifted = dag.get_node(ISD::Srl, EVT::I32, &[x, by]);
            dag.get_node(ISD::Or, EVT::I32, &[hidden, shifted])
        }),
        ("shl", |dag, x| {
            let (six, two, by) = (constant(dag, 6), constant(dag, 2), constant(dag, 28));
            let hidden = dag.get_node(ISD::Shl, EVT::I32, &[x, six]);
            let inner = dag.get_node(ISD::Shl, EVT::I32, &[x, two]);
            let shifted = dag.get_node(ISD::Srl, EVT::I32, &[inner, by]);
            dag.get_node(ISD::Or, EVT::I32, &[hidden, shifted])
        }),
    ];
    for (name, build) in shapes {
        let (dag, root) = combined(build);
        assert_eq!(dag.opcode(root), ISD::Rotl, "{name}: {}", dag.dump());
    }
}

/// `(or (trunc (shl x, 4)), (trunc (srl x, 28)))` stayed two truncations and
/// an `or` when both truncations have other readers (the logic-op hoist over
/// a truncate then does not apply): the pin rotates the wide value and
/// truncates the result.
#[test]
fn an_or_of_truncated_shifts_is_a_truncated_rotate() {
    let (dag, root) = combined(|dag, x| {
        let (four, rest) = (constant(dag, 4), constant(dag, 28));
        let (high, low) = (dag.get_node(ISD::Shl, EVT::I32, &[x, four]), dag.get_node(ISD::Srl, EVT::I32, &[x, rest]));
        let (high, low) =
            (dag.get_node(ISD::Truncate, EVT::I16, &[high]), dag.get_node(ISD::Truncate, EVT::I16, &[low]));
        let (either, other) =
            (dag.get_node(ISD::Or, EVT::I16, &[high, low]), dag.get_node(ISD::Sub, EVT::I16, &[high, low]));
        dag.get_node(ISD::Mul, EVT::I16, &[either, other])
    });
    let rotated = (0..2).map(|at| dag.operand(root, at)).find(|&v| dag.opcode(v) == ISD::Truncate);
    let rotated = rotated.unwrap_or_else(|| panic!("{}", dag.dump()));
    assert_eq!(dag.opcode(dag.operand(rotated, 0)), ISD::Rotl, "{}", dag.dump());
}
