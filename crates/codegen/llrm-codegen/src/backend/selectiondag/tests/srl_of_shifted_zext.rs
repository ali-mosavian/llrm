use super::super::dag_combiner::{CombineHooks, CombineLevel, DagCombiner};
use super::*;

/// A target that never commutes a logic op with a shift (`visitShiftByConstant`
/// then leaves `srl (logic ...)` alone).
struct Declines;

impl CombineHooks for Declines {
    fn is_desirable_to_commute_with_shift(
        &self,
        _dag: &SelectionDAG,
        _shift: SDValue,
        _level: CombineLevel,
    ) -> bool {
        false
    }
}

fn count(
    dag: &SelectionDAG,
    v: SDValue,
    op: ISD,
) -> usize {
    usize::from(dag.opcode(v) == op)
        + (0..dag.node(v).ops.len()).map(|i| count(dag, dag.operand(v, i), op)).sum::<usize>()
}

/// `srl (logic x, (shl (zext i16 y), c)), c`, combined on `Declines`.
fn combined(
    logic: ISD,
    c: u128,
) -> (SelectionDAG, SDValue) {
    let mut dag = dag();
    let x = dag.get_register(EVT::I32, 5);
    let y = dag.get_register(EVT::I16, 6);
    let wide = dag.get_node(ISD::ZeroExtend, EVT::I32, &[y]);
    let by = dag.get_constant(c, EVT::I8);
    let shl = dag.get_node(ISD::Shl, EVT::I32, &[wide, by]);
    let both = dag.get_node(logic, EVT::I32, &[x, shl]);
    let root = dag.get_node(ISD::Srl, EVT::I32, &[both, by]);
    dag.set_root(root);
    DagCombiner::new(&mut dag, &mut Declines, CombineLevel::BeforeLegalizeTypes).run();
    let root = dag.get_root();
    (dag, root)
}

/// The high half of `(count << 16) ^ sum` (sieve's return) kept the shift
/// left: the pin's `visitSRL` makes it `xor (srl sum, 16), (zext count)`.
#[test]
fn a_shifted_zext_under_a_logic_op_loses_its_shift() {
    for logic in [ISD::Xor, ISD::Or, ISD::And] {
        let (dag, root) = combined(logic, 16);
        assert_eq!((dag.opcode(root), count(&dag, root, ISD::Shl)), (logic, 0), "{logic:?}");
    }
}

/// A shift past the zero bits the extension adds would move bits of `y` out:
/// the fold needs `c` at most 16 for an i16.
#[test]
fn a_shift_past_the_extension_is_kept() {
    let (dag, root) = combined(ISD::Xor, 17);
    assert_eq!(count(&dag, root, ISD::Shl), 1);
}
