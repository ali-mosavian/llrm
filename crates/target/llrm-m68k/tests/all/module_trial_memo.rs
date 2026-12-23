//! A module trial lowers the functions of two builds of the module to price
//! them, and a function it lowered is the function the output prints. Taken
//! from the compile's memo (`llrm_codegen::backend::reuse`) it is lowered once:
//! `byval_struct` -Os 68000 lowered 4 times for 3 functions,
//! `int64_divmod_edges` 15 for 6.

use llrm_m68k::driver::{Level, assembly, cpu_of};

const MODULE: &str = include_str!("../data/module_trial_memo.ll");

#[test]
fn a_function_lowered_for_a_trial_is_not_lowered_again_for_the_output() {
    let before = llrm_m68k::driver::lowerings();
    let taken = assembly(MODULE, cpu_of("68000").unwrap(), Level::Os).expect("compiles");
    let lowered = llrm_m68k::driver::lowerings() - before;
    let before = llrm_m68k::driver::lowerings();
    let fresh = llrm_codegen::backend::reuse::without(|| assembly(MODULE, cpu_of("68000").unwrap(), Level::Os))
        .expect("compiles");
    let all = llrm_m68k::driver::lowerings() - before;
    assert_eq!(taken, fresh, "a lowering taken from the memo changed the output");
    assert!(lowered < all, "{lowered} lowerings with the memo, {all} without: nothing was taken");
}

/// A function's `.LBB` labels are numbered by its place in the module, which
/// a trial's other side can change: a lowering taken from there printed
/// `.LBB5_1` where the module's own was `.LBB3_1` (`arg_registers_abi` -Os).
#[test]
fn a_taken_lowering_keeps_the_labels_of_its_place_in_the_module() {
    let module = include_str!("../data/module_trial_memo_labels.ll");
    let cpu = cpu_of("68000").unwrap();
    let taken = assembly(module, cpu, Level::Os).expect("compiles");
    let fresh = llrm_codegen::backend::reuse::without(|| assembly(module, cpu, Level::Os)).expect("compiles");
    assert_eq!(taken, fresh, "a lowering taken from the memo changed the output");
}

/// The module's choice of runtime calls is asked again for both sides of each
/// module trial, and it built every function with a 64-bit shift, multiply or
/// count anew each time: 7% of the instructions of a 68000 -Os compile of 125
/// C modules. A function no trial changes is built for the choice once.
#[test]
fn pricing_a_runtime_call_builds_an_unchanged_function_once_however_many_trials_ask() {
    const SHIFT: &str =
        "define i64 @shifted(i64 %x, i64 %n) nounwind optsize {\n  %r = shl i64 %x, %n\n  ret i64 %r\n}\n";
    let builds = |ir: &str| {
        let before = llrm_m68k::compile::runs().builds;
        assembly(ir, cpu_of("68000").unwrap(), Level::Os).expect("compiles");
        llrm_m68k::compile::runs().builds - before
    };
    let (body, metadata) = MODULE.split_at(MODULE.find("\nattributes ").expect("attributes"));
    let layout = MODULE.lines().find(|line| line.starts_with("target datalayout")).expect("a layout");
    let alone = builds(&format!("{layout}\n{SHIFT}"));
    let beside = builds(&format!("{body}\n{SHIFT}{metadata}")) - builds(MODULE);
    assert_eq!(beside, alone, "the shift is built {beside} times beside a module trial, {alone} alone");
}
