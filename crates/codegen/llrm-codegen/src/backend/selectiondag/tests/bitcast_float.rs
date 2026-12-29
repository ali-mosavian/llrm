use super::super::dag_combiner::{CombineLevel, DagCombiner, NoCombines};
use super::super::legalize_dag::DagLegalizer;
use super::super::legalize_types::TypeLegalizer;
use super::super::x86_lowering::X86Lowering;
use super::*;

const F64: EVT = EVT::Simple(MVT::F64);
const F32: EVT = EVT::Simple(MVT::F32);

/// `union { double d; unsigned long w[2]; }` read as `w[0]`: a `bitcast
/// double -> i64` was taken as an integer shift of an x87 register, so the
/// matcher saw `and i32 <fdiv result>, 0xFFFFFF` (sdag-d's repro,
/// float_conversions_loop.c). The bits go through memory: the double stored to
/// a stack slot, the low dword loaded at the slot and the high at +4.
#[test]
fn a_double_read_as_an_i64_goes_through_a_stack_slot() {
    let tli = TargetLowering::x86_32(Features::default(), MVT::I32);
    let mut dag = dag();
    let x = dag.get_register(F64, 5);
    let bits = dag.get_node(ISD::BitCast, EVT::I64, &[x]);
    let low = dag.get_node(ISD::Truncate, EVT::I32, &[bits]);
    dag.set_root(low);
    TypeLegalizer::new(&mut dag, &tli).run().unwrap();
    let low = dag.get_root();
    assert_eq!((dag.opcode(low), dag.value_type(low)), (ISD::Load, EVT::I32));
    let store = SDValue { node: dag.operand(low, 0).node, res: 0 };
    assert_eq!((dag.opcode(store), dag.operand(store, 1)), (ISD::Store, x), "the double is stored whole");
    assert_eq!(dag.operand(low, 1), dag.operand(store, 2), "the low dword is at the slot");
}

/// The high dword is at the slot plus four.
#[test]
fn the_high_dword_of_a_double_is_at_the_slot_plus_four() {
    let tli = TargetLowering::x86_32(Features::default(), MVT::I32);
    let mut dag = dag();
    let x = dag.get_register(F64, 5);
    let bits = dag.get_node(ISD::BitCast, EVT::I64, &[x]);
    let shift = dag.get_constant(32, EVT::I8);
    let top = dag.get_node(ISD::Srl, EVT::I64, &[bits, shift]);
    let high = dag.get_node(ISD::Truncate, EVT::I32, &[top]);
    dag.set_root(high);
    TypeLegalizer::new(&mut dag, &tli).run().unwrap();
    let high = dag.get_root();
    assert_eq!(dag.opcode(high), ISD::Load);
    let address = dag.operand(high, 1);
    assert_eq!((dag.opcode(address), dag.constant(dag.operand(address, 1))), (ISD::Add, Some(4)));
}

/// An `i64` read as a double: the halves are stored and the double loaded.
#[test]
fn an_i64_read_as_a_double_is_stored_in_halves_and_loaded() {
    let tli = TargetLowering::x86_32(Features::default(), MVT::I32);
    let mut dag = dag();
    let (lo, hi) = (dag.get_register(EVT::I32, 5), dag.get_register(EVT::I32, 6));
    let wide = dag.get_node(ISD::BuildPair, EVT::I64, &[lo, hi]);
    let value = dag.get_node(ISD::BitCast, F64, &[wide]);
    dag.set_root(value);
    TypeLegalizer::new(&mut dag, &tli).run().unwrap();
    let load = dag.get_root();
    assert_eq!((dag.opcode(load), dag.value_type(load)), (ISD::Load, F64));
    let stores = dag.operand(load, 0);
    assert_eq!(dag.opcode(stores), ISD::TokenFactor);
    let values: Vec<_> = (0..2).map(|i| dag.operand(dag.operand(stores, i), 1)).collect();
    assert_eq!(values, [lo, hi]);
}

/// `bitcast float -> i32` (no SSE) is a store and a load, not a no-op.
#[test]
fn a_float_read_as_an_i32_goes_through_a_stack_slot() {
    let tli = TargetLowering::x86_32(Features::default(), MVT::I32);
    let mut dag = dag();
    let x = dag.get_register(F32, 5);
    let bits = dag.get_node(ISD::BitCast, EVT::I32, &[x]);
    dag.set_root(bits);
    DagLegalizer::new(
        &mut dag,
        &tli,
        &mut X86Lowering {
            multiply_early_out: None,
            locked_stack_op: Default::default(),
            imul_if_smaller: false,
            for_size: false,
            hot_chains: false,
            share_products: false,
            cmov: false,
            sse2: false,
            min_size: false,
            three_address_adds: false,
            i16_mul_chains: false,
            packs_by_push: false,
            imul_over_chains: false,
            sext_load: false,
            zext_free: false,
            status_word_tests: false,
            profile: None,
        },
    )
    .run()
    .unwrap();
    let load = dag.get_root();
    assert_eq!((dag.opcode(load), dag.value_type(load)), (ISD::Load, EVT::I32));
    let store = SDValue { node: dag.operand(load, 0).node, res: 0 };
    assert_eq!((dag.opcode(store), dag.operand(store, 1)), (ISD::Store, x));
}

/// `bitcast fp (xor (bitcast int x), signmask)` is `fneg x`, for a splat of
/// the mask (an undefined lane allowed) and for `f128`: `foldBitcastedFPLogic`
/// took neither, so the vector `xor` of a bitcast pair and the `i128` one were
/// left as integer logic.
#[test]
fn a_sign_mask_logic_of_a_bitcast_is_an_fp_op_for_splats_and_f128() {
    let combined = |dag: &mut SelectionDAG, root| {
        dag.set_root(root);
        DagCombiner::new(dag, &mut NoCombines, CombineLevel::BeforeLegalizeTypes).run();
        dag.get_root()
    };
    let mut dag = dag();
    let (v4f32, v4i32) = (EVT::Vector(MVT::F32, 4), EVT::Vector(MVT::I32, 4));
    let x = dag.get_register(v4f32, 5);
    let bits = dag.get_node(ISD::BitCast, v4i32, &[x]);
    let sign = dag.get_constant(0x8000_0000, EVT::I32);
    let undef = dag.get_undef(EVT::I32);
    let mask = dag.get_build_vector(v4i32, &[sign, undef, sign, sign]);
    let xor = dag.get_node(ISD::Xor, v4i32, &[bits, mask]);
    let back = dag.get_node(ISD::BitCast, v4f32, &[xor]);
    let root = combined(&mut dag, back);
    assert_eq!((dag.opcode(root), dag.operand(root, 0)), (ISD::FNeg, x), "{}", dag.dump());

    let mut dag = self::dag();
    let f128 = EVT::Simple(MVT::F128);
    let x = dag.get_register(f128, 5);
    let bits = dag.get_node(ISD::BitCast, EVT::Int(128), &[x]);
    let sign = dag.get_constant(1u128 << 127, EVT::Int(128));
    let or = dag.get_node(ISD::Or, EVT::Int(128), &[bits, sign]);
    let back = dag.get_node(ISD::BitCast, f128, &[or]);
    let root = combined(&mut dag, back);
    assert_eq!(dag.opcode(root), ISD::FNeg, "{}", dag.dump());
    assert_eq!(dag.opcode(dag.operand(root, 0)), ISD::FAbs, "{}", dag.dump());
}
