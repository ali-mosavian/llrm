use super::super::legalize_dag::{DagLegalizer, shrunk_f80};
use super::super::x86_lowering::{X86Lowering, x86isd};
use super::*;

fn legalized(
    bits: u128,
    vt: EVT,
) -> (SelectionDAG, SDValue) {
    let tli = TargetLowering::x86_32(Features::default(), MVT::I32);
    let mut dag = dag();
    let constant = dag.get_constant_fp(bits, vt);
    dag.set_root(constant);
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
    let root = dag.get_root();
    (dag, root)
}

/// 8 shadow functions stopped at "ConstantFP: convert node to libcall". The
/// x87 makes 0.0 and 1.0 (and their negatives) with `fldz`/`fld1`: those
/// constants stay.
#[test]
fn zero_and_one_stay_as_constants() {
    for bits in [0u128, 0x3FF0_0000_0000_0000, 0xBFF0_0000_0000_0000, 1u128 << 63] {
        let (dag, root) = legalized(bits, EVT::Simple(MVT::F64));
        assert_eq!(dag.opcode(root), ISD::ConstantFP, "{bits:#x}");
    }
}

/// Any other constant is loaded from the constant pool through the target's
/// `Wrapper`; one a float holds exactly is a float load extended to a double.
#[test]
fn other_constants_are_loaded_from_the_pool() {
    let (dag, root) = legalized(2.5f64.to_bits().into(), EVT::Simple(MVT::F64));
    assert_eq!((dag.opcode(root), dag.value_type(root)), (ISD::Load, EVT::Simple(MVT::F64)));
    let NodeData::Mem(info) = dag.node(root).data else { panic!("a load") };
    assert_eq!(info.mem_vt, EVT::Simple(MVT::F32), "2.5 fits a float: the pool holds the float");
    // a plain f64 load of the 4-byte entry read 8 bytes: wc_mixed passed 3.0 as
    // a garbage double (want 234, got 224)
    assert!(info.ext.is_some(), "the float entry is read by an extending load");
    let address = dag.operand(root, 1);
    assert_eq!(dag.opcode(address), x86isd::WRAPPER);
    assert_eq!(dag.opcode(dag.operand(address, 0)), ISD::TargetConstantPool);
    assert_eq!(dag.constant_pool, vec![(u128::from(2.5f32.to_bits()), EVT::Simple(MVT::F32))]);

    let (dag, root) = legalized(0.1f64.to_bits().into(), EVT::Simple(MVT::F64));
    let NodeData::Mem(info) = dag.node(root).data else { panic!("a load") };
    assert_eq!(info.mem_vt, EVT::Simple(MVT::F64), "0.1 is not a float");
    assert_eq!(dag.constant_pool, vec![(0.1f64.to_bits().into(), EVT::Simple(MVT::F64))]);
}

/// Equal constants share one pool entry.
#[test]
fn equal_constants_share_a_pool_entry() {
    let tli = TargetLowering::x86_32(Features::default(), MVT::I32);
    let mut dag = dag();
    let a = dag.get_constant_fp(0.1f64.to_bits().into(), EVT::Simple(MVT::F64));
    let b = dag.get_constant_fp(3.0f32.to_bits().into(), EVT::Simple(MVT::F32));
    let c = dag.get_constant_fp(0.1f64.to_bits().into(), EVT::Simple(MVT::F64));
    let sum = dag.get_node(ISD::FAdd, EVT::Simple(MVT::F64), &[a, c]);
    let ext = dag.get_node(ISD::FpExtend, EVT::Simple(MVT::F64), &[b]);
    let both = dag.get_node(ISD::FAdd, EVT::Simple(MVT::F64), &[sum, ext]);
    dag.set_root(both);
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
    assert_eq!(dag.constant_pool.len(), 2, "0.1 once, 3.0f once");
}

/// A target that sets `ConstantFP` to `Legal` (wasm's `f64.const` takes any
/// bits) had 2.5 sent to the constant pool like x86's, and its matcher never
/// saw a constant.
#[test]
fn a_target_that_takes_every_float_constant_keeps_it() {
    let root_after = |action: Action| {
        let mut tli = TargetLowering::x86_32(Features::default(), MVT::I32);
        tli.set_operation_action(ISD::ConstantFP, MVT::F64, action);
        let mut graph = dag();
        let constant = graph.get_constant_fp(2.5f64.to_bits().into(), EVT::Simple(MVT::F64));
        graph.set_root(constant);
        DagLegalizer::new(
            &mut graph,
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
        graph.opcode(graph.get_root())
    };
    assert_eq!(root_after(Action::Expand), ISD::Load, "Expand: the pool");
    assert_eq!(root_after(Action::Legal), ISD::ConstantFP, "Legal: kept");
}

/// An `f80` with `2^exp` as value: the explicit integer bit, no fraction.
fn f80_power_of_two(exp: i32) -> u128 {
    (u128::from((16383 + exp) as u16) << 64) | 1 << 63
}

/// `shrunk_f80` took only normal values, so a subnormal `f64` or `f32` held
/// as an `f80` stayed a 10-byte pool entry where the pin's `APFloat::convert`
/// finds it exact.
#[test]
fn an_f80_subnormal_of_a_narrow_type_is_a_narrow_pool_entry() {
    for (exp, vt) in [(-1074, MVT::F64), (-149, MVT::F32)] {
        let (dag, root) = legalized(f80_power_of_two(exp), EVT::Simple(MVT::F80));
        let NodeData::Mem(info) = dag.node(root).data else { panic!("a load: {}", dag.dump()) };
        assert_eq!(info.mem_vt, EVT::Simple(vt), "2^{exp}");
        assert_eq!(dag.constant_pool, vec![(1, EVT::Simple(vt))], "2^{exp}");
    }
    // 2^-1075 is below the smallest `f64` subnormal.
    let (dag, _) = legalized(f80_power_of_two(-1075), EVT::Simple(MVT::F80));
    assert_eq!(dag.constant_pool[0].1, EVT::Simple(MVT::F80));
}

/// A zero, an infinity and a quiet NaN convert exactly; a signaling NaN and a
/// value that loses bits do not.
#[test]
fn shrunk_f80_follows_the_exact_conversions() {
    let negative = 1u128 << 79;
    assert_eq!(shrunk_f80(0), Some((MVT::F32, 0)));
    assert_eq!(shrunk_f80(negative), Some((MVT::F32, 0x8000_0000)));
    let infinity = (0x7fffu128 << 64) | 1 << 63;
    assert_eq!(shrunk_f80(infinity), Some((MVT::F32, 0x7f80_0000)));
    assert_eq!(shrunk_f80(infinity | negative), Some((MVT::F32, 0xff80_0000)));
    let quiet_nan = infinity | 1 << 62;
    assert_eq!(shrunk_f80(quiet_nan), Some((MVT::F32, 0x7fc0_0000)));
    assert_eq!(shrunk_f80(infinity | 1), None, "a signaling NaN stays");
    assert_eq!(shrunk_f80(quiet_nan | 1), None, "the payload does not fit");
    assert_eq!(shrunk_f80(1), None, "an f80 subnormal is below both");
    assert_eq!(shrunk_f80(f80_power_of_two(-1074) | 1), None, "a bit below the subnormal grid");
    assert_eq!(shrunk_f80(f80_power_of_two(1024)), None, "above the f64 range");
    assert_eq!(shrunk_f80(f80_power_of_two(-1022)), Some((MVT::F64, 1 << 52)));
    assert_eq!(shrunk_f80(f80_power_of_two(-126)), Some((MVT::F32, 1 << 23)));
}
