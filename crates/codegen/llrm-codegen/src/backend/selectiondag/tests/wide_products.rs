use super::super::legalize_dag::Hooks;
use super::super::legalize_types::TypeLegalizer;
use super::wide_shifts::reachable_opcodes;
use super::*;

/// Records the calls it makes; each returns two registers.
#[derive(Default)]
struct Calls(Vec<(&'static str, usize)>);

impl Hooks for Calls {
    fn lower_operation(
        &mut self,
        _dag: &mut SelectionDAG,
        _node: SDValue,
    ) -> Option<SDValue> {
        None
    }

    fn make_lib_call(
        &mut self,
        dag: &mut SelectionDAG,
        name: &'static str,
        args: &[SDValue],
        ret: EVT,
        _signed: bool,
    ) -> Option<SDValue> {
        self.0.push((name, args.len()));
        let (lo, hi) = (dag.get_register(EVT::I32, 90), dag.get_register(EVT::I32, 91));
        Some(dag.get_node(ISD::BuildPair, ret, &[lo, hi]))
    }
}

/// The multiplies left, and the calls made, for the `i64` product of two
/// `i32` extended by `lhs` and `rhs`, where nothing multiplies to 64 bits but
/// the routine `unsigned`.
fn product(
    lhs: ISD,
    rhs: ISD,
    unsigned: Option<&'static str>,
) -> (usize, Vec<(&'static str, usize)>) {
    let mut tli = TargetLowering::empty(TargetLoweringInfo::x86_32());
    for op in [ISD::UMulLoHi, ISD::SMulLoHi, ISD::MulHU, ISD::MulHS] {
        tli.set_operation_action(op, MVT::I32, Action::Expand);
    }
    if let Some(name) = unsigned {
        tli.set_libcall_name(ISD::UMulLoHi, MVT::I32, name);
    }
    let mut dag = dag();
    let (a, b) = (dag.get_register(EVT::I32, 7), dag.get_register(EVT::I32, 8));
    let (a, b) = (dag.get_node(lhs, EVT::I64, &[a]), dag.get_node(rhs, EVT::I64, &[b]));
    let product = dag.get_node(ISD::Mul, EVT::I64, &[a, b]);
    let low = dag.get_node(ISD::Truncate, EVT::I32, &[product]);
    let half = dag.get_constant(32, EVT::I8);
    let upper = dag.get_node(ISD::Srl, EVT::I64, &[product, half]);
    let high = dag.get_node(ISD::Truncate, EVT::I32, &[upper]);
    let both = dag.get_node(ISD::Add, EVT::I32, &[low, high]);
    dag.set_root(both);
    let mut calls = Calls::default();
    TypeLegalizer::new(&mut dag, &tli).with_hooks(&mut calls).run().unwrap();
    let multiplies = reachable_opcodes(&dag, dag.get_root()).into_iter().filter(|&op| op == ISD::Mul).count();
    (multiplies, calls.0)
}

/// The signed product of two words was the unsigned one of quarters plus a
/// multiply by each operand's sign word: six multiplies, on the z80 536 B of
/// `smul.fix.i32` against 111 B unsigned.
#[test]
fn a_signed_product_is_four_multiplies_as_the_unsigned_one_is() {
    assert_eq!(product(ISD::ZeroExtend, ISD::ZeroExtend, None), (4, vec![]));
    assert_eq!(product(ISD::SignExtend, ISD::SignExtend, None), (4, vec![]));
}

/// With a routine for the unsigned product a signed factor is a mask and a
/// subtract; a target without a signed routine made the product of quarters.
#[test]
fn a_signed_factor_of_a_routines_product_takes_no_multiply() {
    for (lhs, rhs) in
        [(ISD::SignExtend, ISD::SignExtend), (ISD::SignExtend, ISD::ZeroExtend), (ISD::ZeroExtend, ISD::SignExtend)]
    {
        assert_eq!(product(lhs, rhs, Some("__umulsidi3")), (0, vec![("__umulsidi3", 2)]), "{lhs:?} {rhs:?}");
    }
}
