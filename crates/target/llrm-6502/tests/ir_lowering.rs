//! The 6502 states its `TargetLowering` to the shared mid-end.

use llrm_6502::driver::machine;
use llrm_mir::lowering::{CgpStep, Isd, LoadExt};

const ALL: [CgpStep; 8] = [
    CgpStep::Branches,
    CgpStep::SwitchType,
    CgpStep::OverflowMath,
    CgpStep::Compares,
    CgpStep::MaskSinking,
    CgpStep::CastSinking,
    CgpStep::ExtPromotion,
    CgpStep::SplitStores,
];

/// `Mos6502Machine::lowering()` was `None`, so every CodeGenPrepare step that
/// asks `TargetLowering` was dead on the 6502 (the same gap wasm had). It then
/// answered and still ran none, where only two cost anything: the other six
/// left 170 programs as they were.
#[test]
fn every_step_runs_but_the_two_that_cost_bytes() {
    let lowering = machine().lowering().expect("a lowering");
    let off: Vec<_> = ALL.into_iter().filter(|&step| !lowering.runs_cgp_step(step)).collect();
    assert_eq!(off, [CgpStep::OverflowMath, CgpStep::CastSinking]);
}

/// i8 and i16 are the register types, i32 is not; the answers come from the
/// DAG's action table.
#[test]
fn its_answers_are_the_dag_tables() {
    let lowering = machine().lowering().expect("a lowering");
    assert!(lowering.is_type_legal(8) && lowering.is_type_legal(16) && !lowering.is_type_legal(32));
    assert!(lowering.is_operation_legal_or_custom(Isd::Add, 8) && !lowering.is_operation_legal_or_custom(Isd::Add, 32));
    // a sign-extending load is a load and an extension; no instruction reads
    // one
    assert!(!lowering.is_load_ext_legal(LoadExt::Sign, 16, 8));
    assert!(!lowering.is_load_ext_legal(LoadExt::Zero, 16, 8));
}
