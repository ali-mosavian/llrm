use super::super::dag_combiner::{CombineLevel, DagCombiner, NoCombines};
use super::*;
use crate::backend::selectiondag::{MemBase, MemInfo};

const F64: EVT = EVT::Simple(MVT::F64);
const F32: EVT = EVT::Simple(MVT::F32);

fn load(
    dag: &mut SelectionDAG,
    vt: EVT,
    slot: i32,
) -> SDValue {
    let ptr = dag.get_register(EVT::I32, 7);
    let chain = dag.entry_node();
    let info = MemInfo {
        mem_vt: vt,
        align: 1,
        volatile: false,
        base: MemBase::Stack(slot),
        ext: None,
        space: 0,
        ordering: None,
    };
    dag.get_load(vt, chain, ptr, info)
}

fn double(
    dag: &mut SelectionDAG,
    value: f64,
) -> SDValue {
    dag.get_constant_fp(value.to_bits().into(), F64)
}

/// `root` after the generic combiner.
fn combined(
    dag: &mut SelectionDAG,
    root: SDValue,
) -> SDValue {
    dag.set_root(root);
    DagCombiner::new(dag, &mut NoCombines, CombineLevel::BeforeLegalizeTypes).run();
    dag.get_root()
}

fn bits(
    dag: &SelectionDAG,
    value: SDValue,
) -> Option<u128> {
    match dag.node(value).data {
        NodeData::ConstFp { bits } => Some(bits),
        _ => None,
    }
}

/// `visitFADD` and `visitFMUL` did not exist: `x + -0.0` and `x * 1.0` stayed
/// as instructions.
#[test]
fn adding_minus_zero_and_multiplying_by_one_are_the_operand() {
    let mut dag = dag();
    let x = load(&mut dag, F64, 1);
    let minus_zero = double(&mut dag, -0.0);
    let add = dag.get_node(ISD::FAdd, F64, &[x, minus_zero]);
    assert_eq!(combined(&mut dag, add), x);
    let one = double(&mut dag, 1.0);
    let mul = dag.get_node(ISD::FMul, F64, &[x, one]);
    assert_eq!(combined(&mut dag, mul), x);
    // + 0.0 is not x: it turns -0.0 into +0.0 (an `fneg` user is sensitive to
    //   it)
    let zero = double(&mut dag, 0.0);
    let add = dag.get_node(ISD::FAdd, F64, &[x, zero]);
    let user = dag.get_node(ISD::FNeg, F64, &[add]);
    let root = combined(&mut dag, user);
    assert_eq!(dag.operand(root, 0), add);
}

/// Two constants were an instruction on the x87; the single's sum rounds as a
/// single (16777216 + 1 is 16777216).
#[test]
fn constants_fold_in_their_own_precision() {
    let mut dag = dag();
    let (a, b) = (double(&mut dag, 1.5), double(&mut dag, 2.25));
    let sum = dag.get_node(ISD::FAdd, F64, &[a, b]);
    assert_eq!(bits(&dag, sum), Some(3.75f64.to_bits().into()));
    let (big, one) =
        (dag.get_constant_fp(16777216f32.to_bits().into(), F32), dag.get_constant_fp(1f32.to_bits().into(), F32));
    let sum = dag.get_node(ISD::FAdd, F32, &[big, one]);
    assert_eq!(bits(&dag, sum), Some(16777216f32.to_bits().into()));
    // 0.0 / 0.0 is a NaN: left to run
    let zero = double(&mut dag, 0.0);
    let nan = dag.get_node(ISD::FDiv, F64, &[zero, zero]);
    assert_eq!(dag.opcode(nan), ISD::FDiv);
}

/// A constant on the left went to the right, so the matcher sees one shape.
#[test]
fn a_constant_goes_to_the_right_of_fadd_and_fmul() {
    let mut dag = dag();
    let x = load(&mut dag, F64, 1);
    let c = double(&mut dag, 3.0);
    for op in [ISD::FAdd, ISD::FMul] {
        let node = dag.get_node(op, F64, &[c, x]);
        let root = combined(&mut dag, node);
        assert_eq!((dag.opcode(root), dag.operand(root, 0), dag.operand(root, 1)), (op, x, c));
    }
}

/// `x + (-y)` was an `fchs` and an add; it is a subtract, and `x - (-y)` an
/// add.
#[test]
fn an_fneg_operand_turns_add_into_sub_and_sub_into_add() {
    let mut dag = dag();
    let (x, y) = (load(&mut dag, F64, 1), load(&mut dag, F64, 2));
    let neg = dag.get_node(ISD::FNeg, F64, &[y]);
    let add = dag.get_node(ISD::FAdd, F64, &[x, neg]);
    let root = combined(&mut dag, add);
    assert_eq!((dag.opcode(root), dag.operand(root, 0), dag.operand(root, 1)), (ISD::FSub, x, y));
    let sub = dag.get_node(ISD::FSub, F64, &[x, neg]);
    let root = combined(&mut dag, sub);
    assert_eq!((dag.opcode(root), dag.operand(root, 0), dag.operand(root, 1)), (ISD::FAdd, x, y));
    let add = dag.get_node(ISD::FAdd, F64, &[neg, x]);
    let root = combined(&mut dag, add);
    assert_eq!((dag.opcode(root), dag.operand(root, 0), dag.operand(root, 1)), (ISD::FSub, x, y));
}

/// `x * 2.0` was a multiply by a pool constant; it is `x + x`. `x * -1.0` is
/// `-0.0 - x`, which is `-x`.
#[test]
fn a_multiply_by_two_is_an_add_and_by_minus_one_a_negation() {
    let mut dag = dag();
    let x = load(&mut dag, F64, 1);
    let two = double(&mut dag, 2.0);
    let mul = dag.get_node(ISD::FMul, F64, &[x, two]);
    let root = combined(&mut dag, mul);
    assert_eq!((dag.opcode(root), dag.operand(root, 0), dag.operand(root, 1)), (ISD::FAdd, x, x));
    let minus_one = double(&mut dag, -1.0);
    let mul = dag.get_node(ISD::FMul, F64, &[x, minus_one]);
    let root = combined(&mut dag, mul);
    assert_eq!((dag.opcode(root), dag.operand(root, 0)), (ISD::FNeg, x));
}

/// `(-a) * (-b)` is `a * b`.
#[test]
fn two_negated_operands_multiply_as_their_originals() {
    let mut dag = dag();
    let (a, b) = (load(&mut dag, F64, 1), load(&mut dag, F64, 2));
    let (na, nb) = (dag.get_node(ISD::FNeg, F64, &[a]), dag.get_node(ISD::FNeg, F64, &[b]));
    let mul = dag.get_node(ISD::FMul, F64, &[na, nb]);
    let root = combined(&mut dag, mul);
    assert_eq!((dag.opcode(root), dag.operand(root, 0), dag.operand(root, 1)), (ISD::FMul, a, b));
}

/// With `reassoc` and `nsz`, `(x * c) + x` is `x * (c + 1)`.
#[test]
fn a_reassociable_add_of_a_multiple_and_its_base_is_one_multiply() {
    let mut dag = dag();
    let x = load(&mut dag, F64, 1);
    let c = double(&mut dag, 2.5);
    let flags = SDNodeFlags::ALLOW_REASSOC.union(SDNodeFlags::NO_SIGNED_ZEROS);
    let mul = dag.get_node_flags(ISD::FMul, F64, &[x, c], flags);
    let add = dag.get_node_flags(ISD::FAdd, F64, &[mul, x], flags);
    let root = combined(&mut dag, add);
    assert_eq!((dag.opcode(root), dag.operand(root, 0)), (ISD::FMul, x));
    assert_eq!(bits(&dag, dag.operand(root, 1)), Some(3.5f64.to_bits().into()));
    // without the flags the sum rounds twice: it stays
    let mul = dag.get_node(ISD::FMul, F64, &[x, c]);
    let add = dag.get_node(ISD::FAdd, F64, &[mul, x]);
    assert_eq!(combined(&mut dag, add), add);
}

/// `visitFNEG` and `visitFABS` did not exist: `-(2.0)`, `-(-x)` and `abs(-2.0)`
/// stayed as nodes (an x87 `fchs`/`fabs` of a constant load).
#[test]
fn a_negated_constant_or_negation_and_an_abs_of_a_constant_fold() {
    let mut dag = dag();
    let two = double(&mut dag, 2.0);
    let neg = dag.get_node(ISD::FNeg, F64, &[two]);
    let root = combined(&mut dag, neg);
    assert_eq!(bits(&dag, root), Some((-2.0f64).to_bits().into()));
    let x = load(&mut dag, F64, 1);
    let inner = dag.get_node(ISD::FNeg, F64, &[x]);
    let outer = dag.get_node(ISD::FNeg, F64, &[inner]);
    assert_eq!(combined(&mut dag, outer), x);
    let minus_two = double(&mut dag, -2.0);
    let abs = dag.get_node(ISD::FAbs, F64, &[minus_two]);
    let root = combined(&mut dag, abs);
    assert_eq!(bits(&dag, root), Some(2.0f64.to_bits().into()));
}

/// `visitFP_ROUND`, `visitFP_EXTEND` and the int conversions did not exist:
/// `(float)(double)f` stayed a widen and a narrow, and `(double)3` a runtime
/// conversion.
#[test]
fn a_round_of_an_extend_and_conversions_of_constants_fold() {
    let mut dag = dag();
    let f = load(&mut dag, F32, 1);
    let wide = dag.get_node(ISD::FpExtend, F64, &[f]);
    let zero = dag.get_constant_with(0, EVT::I32, true, false);
    let narrow = dag.get_node(ISD::FpRound, F32, &[wide, zero]);
    assert_eq!(combined(&mut dag, narrow), f);
    let c = double(&mut dag, 0.1);
    let round = dag.get_node(ISD::FpRound, F32, &[c, zero]);
    let root = combined(&mut dag, round);
    assert_eq!(bits(&dag, root), Some(u128::from(0.1f32.to_bits())));
    let three = dag.get_constant(3, EVT::I32);
    let conv = dag.get_node(ISD::SIntToFp, F64, &[three]);
    let root = combined(&mut dag, conv);
    assert_eq!(bits(&dag, root), Some(3.0f64.to_bits().into()));
    let x = double(&mut dag, -2.75);
    let conv = dag.get_node(ISD::FpToSInt, EVT::I32, &[x]);
    let root = combined(&mut dag, conv);
    assert_eq!(dag.node(root).data, NodeData::Const { bits: u128::from((-2i32) as u32), opaque: false });
}

/// `visitFDIV` did not exist: `x / 2.0` stayed a divide (x87 `fdiv`) instead of
/// `x * 0.5`; `x / 3.0` is inexact and only folds with `arcp`.
#[test]
fn a_divide_by_a_constant_is_a_multiply_when_the_reciprocal_is_exact_or_arcp() {
    let mut dag = dag();
    let x = load(&mut dag, F64, 1);
    let two = double(&mut dag, 2.0);
    let div = dag.get_node(ISD::FDiv, F64, &[x, two]);
    let root = combined(&mut dag, div);
    assert_eq!((dag.opcode(root), dag.operand(root, 0)), (ISD::FMul, x));
    assert_eq!(bits(&dag, dag.operand(root, 1)), Some(0.5f64.to_bits().into()));
    let three = double(&mut dag, 3.0);
    let div = dag.get_node(ISD::FDiv, F64, &[x, three]);
    let root = combined(&mut dag, div);
    assert_eq!(dag.opcode(root), ISD::FDiv);
    let y = load(&mut dag, F64, 2);
    let div = dag.get_node_flags(ISD::FDiv, F64, &[y, three], SDNodeFlags::ALLOW_RECIPROCAL);
    let root = combined(&mut dag, div);
    assert_eq!(dag.opcode(root), ISD::FMul);
    assert_eq!(bits(&dag, dag.operand(root, 1)), Some((1.0f64 / 3.0).to_bits().into()));
}

const F128: EVT = EVT::Simple(MVT::F128);

/// wasm32 long_double_layout -O2: `x * 2.0` on an `fp128` stayed a `__multf3`
/// call with two constants (10 B), where the pin's `visitFMUL` makes it
/// `__addtf3 x, x`: an `f128` constant did not classify, so 2.0 was not seen.
#[test]
fn an_f128_multiply_by_two_is_an_add_of_the_operand_to_itself() {
    let mut dag = dag();
    let x = load(&mut dag, F128, 1);
    let two = dag.get_constant_fp(fp_value::from_integer(F128, 2).expect("2.0"), F128);
    let mul = dag.get_node(ISD::FMul, F128, &[x, two]);
    let root = combined(&mut dag, mul);
    assert_eq!((dag.opcode(root), dag.operand(root, 0), dag.operand(root, 1)), (ISD::FAdd, x, x));
}

#[test]
fn integers_are_built_as_binary128() {
    assert_eq!(fp_value::from_integer(F128, 0), Some(0));
    assert_eq!(fp_value::from_integer(F128, 1), Some(0x3FFF << 112));
    assert_eq!(fp_value::from_integer(F128, 2), Some(0x4000 << 112));
    assert_eq!(fp_value::from_integer(F128, 7), Some((0x4001 << 112) | (0xC << 108)));
    assert_eq!(fp_value::negate(F128, 0), Some(1 << 127));
}

/// m16 stft_single: `next = c * K1 - s * K2` reached the pool as `fadd (fmul c
/// K1), (fmul s -K2)`, two cells for `K2` and `-K2` (+4 B of data against bcc).
/// A target with positive constants makes it `fsub`; one without keeps the
/// pin's `fadd`.
#[test]
fn a_multiply_by_a_negative_constant_is_a_subtract_of_the_positive_one_where_constants_are_positive() {
    let tli_for = |positive: bool| {
        let mut tli = TargetLowering::x86_16(Features::default(), MVT::I16);
        if !positive {
            tli = TargetLowering::x86_32(Features::default(), MVT::I32);
        }
        tli
    };
    let run = |positive: bool| {
        let tli = tli_for(positive);
        let mut dag = dag();
        let (x, y) = (load(&mut dag, F64, 1), load(&mut dag, F64, 2));
        let k = double(&mut dag, -0.0245);
        let mul = dag.get_node(ISD::FMul, F64, &[y, k]);
        let add = dag.get_node(ISD::FAdd, F64, &[x, mul]);
        dag.set_root(add);
        DagCombiner::new(&mut dag, &mut NoCombines, CombineLevel::BeforeLegalizeTypes).with_tli(&tli).run();
        let root = dag.get_root();
        let opcode = dag.opcode(root);
        let mul = dag.operand(root, 1);
        (opcode, bits(&dag, dag.operand(mul, 1)))
    };
    assert_eq!(run(true), (ISD::FSub, Some(0.0245f64.to_bits().into())));
    assert_eq!(run(false), (ISD::FAdd, Some((-0.0245f64).to_bits().into())));
}

/// `(-1.0 / x) * 0.5` did not compile where constants are positive: taking the
/// sign off one factor was a gain and putting it on the other free, so
/// `(1.0 / x) * -0.5` was one more rewrite away, for ever.
#[test]
fn one_negative_constant_does_not_move_between_the_factors_where_constants_are_positive() {
    let tli = TargetLowering::x86_16(Features::default(), MVT::I16);
    // `(over / x) op by`, combined: its opcode, `over` and `by`.
    let run = |op: ISD, over: f64, by: f64| {
        let mut dag = dag();
        let x = load(&mut dag, F64, 1);
        let (over, by) = (double(&mut dag, over), double(&mut dag, by));
        let quotient = dag.get_node(ISD::FDiv, F64, &[over, x]);
        let root = dag.get_node(op, F64, &[quotient, by]);
        dag.set_root(root);
        let ended =
            DagCombiner::new(&mut dag, &mut NoCombines, CombineLevel::BeforeLegalizeTypes).with_tli(&tli).run_bounded();
        ended.unwrap_or_else(|runaway| panic!("{op:?}: {runaway}"));
        let root = dag.get_root();
        let value = |at: SDValue| bits(&dag, at).map(|bits| f64::from_bits(bits as u64));
        (dag.opcode(root), value(dag.operand(dag.operand(root, 0), 0)), value(dag.operand(root, 1)))
    };
    for op in [ISD::FMul, ISD::FDiv] {
        assert_eq!(run(op, -1.0, 3.0), (op, Some(-1.0), Some(3.0)));
        assert_eq!(run(op, 1.0, -3.0), (op, Some(1.0), Some(-3.0)));
        assert_eq!(run(op, -1.0, -3.0), (op, Some(1.0), Some(3.0)));
    }
}

/// A negation is worth a negative constant: `-x * 0.5` is `x * -0.5`, with
/// constants positive or not.
#[test]
fn a_negated_factor_takes_its_sign_to_the_constant() {
    for tli in
        [TargetLowering::x86_16(Features::default(), MVT::I16), TargetLowering::x86_32(Features::default(), MVT::I32)]
    {
        let mut dag = dag();
        let x = load(&mut dag, F64, 1);
        let (negated, half) = (dag.get_node(ISD::FNeg, F64, &[x]), double(&mut dag, 0.5));
        let mul = dag.get_node(ISD::FMul, F64, &[negated, half]);
        dag.set_root(mul);
        DagCombiner::new(&mut dag, &mut NoCombines, CombineLevel::BeforeLegalizeTypes).with_tli(&tli).run();
        let root = dag.get_root();
        assert_eq!((dag.opcode(root), dag.operand(root, 0)), (ISD::FMul, x));
        assert_eq!(bits(&dag, dag.operand(root, 1)), Some((-0.5f64).to_bits().into()));
    }
}

/// `copysign(x, (double)y)` kept the widening of `y`, a `__extendsfdf2` call
/// where floats are soft (`visitFCOPYSIGN` drops the cast). A cast from
/// `f128` stays: x86 keeps no `f128` sign in an SSE register.
#[test]
fn a_copysign_takes_the_source_of_an_extended_or_rounded_sign_operand() {
    let mut dag = dag();
    let x = arg(&mut dag, F64, 1);
    let y = arg(&mut dag, F32, 2);
    let wide = dag.get_node(ISD::FpExtend, F64, &[y]);
    let copy = dag.get_node(ISD::FCopySign, F64, &[x, wide]);
    let root = combined(&mut dag, copy);
    assert_eq!((dag.opcode(root), dag.operand(root, 0), dag.operand(root, 1)), (ISD::FCopySign, x, y));

    let (a, b) = (arg(&mut dag, F32, 3), load(&mut dag, F64, 4));
    let flag = dag.get_constant_with(0, EVT::I32, true, false);
    let narrow = dag.get_node(ISD::FpRound, F32, &[b, flag]);
    let copy = dag.get_node(ISD::FCopySign, F32, &[a, narrow]);
    let root = combined(&mut dag, copy);
    assert_eq!((dag.opcode(root), dag.operand(root, 0), dag.operand(root, 1)), (ISD::FCopySign, a, b));

    let q = load(&mut dag, F128, 5);
    let from_quad = dag.get_node(ISD::FpRound, F64, &[q, flag]);
    let copy = dag.get_node(ISD::FCopySign, F64, &[x, from_quad]);
    assert_eq!(combined(&mut dag, copy), copy);
}

/// Constant `copysign` stayed a node, mixed types included.
#[test]
fn a_copysign_of_two_constants_folds() {
    let mut dag = dag();
    let two = double(&mut dag, 2.0);
    let minus = dag.get_constant_fp((-1.5f32).to_bits().into(), F32);
    let copy = dag.get_node(ISD::FCopySign, F64, &[two, minus]);
    let root = combined(&mut dag, copy);
    assert_eq!(bits(&dag, root), Some((-2.0f64).to_bits().into()));
}

/// `copysign(fabs x, y << 63 as a float)` is a disjoint `or` of the bits; a
/// magnitude that may be negative is not.
#[test]
fn a_copysign_of_a_sign_mask_onto_a_fabs_is_a_disjoint_or() {
    let mut dag = dag();
    let (x, s) = (arg(&mut dag, F64, 1), arg(&mut dag, EVT::I64, 2));
    let abs = dag.get_node(ISD::FAbs, F64, &[x]);
    let shift = dag.get_constant(63, EVT::I64);
    let shl = dag.get_node(ISD::Shl, EVT::I64, &[s, shift]);
    let mask = dag.get_node(ISD::BitCast, F64, &[shl]);
    let copy = dag.get_node(ISD::FCopySign, F64, &[abs, mask]);
    let root = combined(&mut dag, copy);
    assert_eq!(dag.opcode(root), ISD::BitCast);
    let or = dag.operand(root, 0);
    assert_eq!(dag.opcode(or), ISD::Or);
    assert!(dag.node(or).flags.has(SDNodeFlags::DISJOINT));
    let copy = dag.get_node(ISD::FCopySign, F64, &[x, mask]);
    assert_eq!(combined(&mut dag, copy), copy);
}

/// `fp_round(copysign(x, y))` is `copysign(fp_round x, y)`: the sign operand
/// keeps its own type.
#[test]
fn a_round_of_a_copysign_rounds_the_magnitude_only() {
    let mut dag = dag();
    let (x, y) = (arg(&mut dag, F64, 1), arg(&mut dag, F64, 2));
    let copy = dag.get_node(ISD::FCopySign, F64, &[x, y]);
    let flag = dag.get_constant_with(0, EVT::I32, true, false);
    let round = dag.get_node(ISD::FpRound, F32, &[copy, flag]);
    let root = combined(&mut dag, round);
    assert_eq!((dag.opcode(root), dag.value_type(root), dag.operand(root, 1)), (ISD::FCopySign, F32, y));
    assert_eq!(dag.opcode(dag.operand(root, 0)), ISD::FpRound);
}

/// `bitcast(copysign(2.0, x))` stayed a node that is an x87 or libcall
/// operation; the pin joins the constant's magnitude and `x`'s sign bit.
#[test]
fn an_integer_cast_of_a_copysign_onto_a_constant_is_and_or() {
    let mut dag = dag_with_copysign();
    DagCombiner::new(&mut dag, &mut NoCombines, CombineLevel::BeforeLegalizeTypes).run();
    let root = dag.get_root();
    assert_eq!(dag.opcode(root), ISD::Or);
    let kinds: Vec<_> = (0..2).map(|at| dag.opcode(dag.operand(root, at))).collect();
    assert!(kinds.contains(&ISD::And), "{kinds:?}");
    assert!(!has_copysign(&dag, root));
    // `i64` is not legal at x86_32 once types are legalized: the cast stays.
    let tli = TargetLowering::x86_32(Features::default(), MVT::I32);
    let mut dag = dag_with_copysign();
    DagCombiner::new(&mut dag, &mut NoCombines, CombineLevel::AfterLegalizeTypes).with_tli(&tli).run();
    assert!(has_copysign(&dag, dag.get_root()));
}

fn dag_with_copysign() -> SelectionDAG {
    let mut dag = dag();
    let x = arg(&mut dag, F64, 1);
    let two = double(&mut dag, 2.0);
    let copy = dag.get_node(ISD::FCopySign, F64, &[two, x]);
    let bits = dag.get_node(ISD::BitCast, EVT::I64, &[copy]);
    dag.set_root(bits);
    dag
}

fn has_copysign(
    dag: &SelectionDAG,
    value: SDValue,
) -> bool {
    dag.opcode(value) == ISD::FCopySign
        || (0..dag.node(value).ops.len()).any(|at| has_copysign(dag, dag.operand(value, at)))
}
