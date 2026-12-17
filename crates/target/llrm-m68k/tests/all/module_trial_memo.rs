//! A module trial lowers the functions of two builds of the module to price
//! them, and a function it lowered is the function the output prints. Taken
//! from the compile's memo (`llrm_codegen::backend::reuse`) it is lowered once:
//! `byval_struct` -Os 68000 lowered 4 times for 3 functions, `int64_divmod_edges`
//! 15 for 6.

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
