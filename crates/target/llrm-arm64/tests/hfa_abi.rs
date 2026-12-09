//! Arrays of one type (clang's homogeneous float, double and vector
//! aggregates, and `[2 x i64]`) take consecutive registers of their class or
//! go whole to the stack, with every register of the class taken
//! (`CC_AArch64_Custom_Block`). Ours split a block that did not fit: its first
//! member in the last register, the rest on the stack, which gcc read
//! differently. The IR is pin clang's `-O1` of `data/hfa_abi.c`; gcc's half is
//! `data/hfa_abi_main.c`.

#[path = "support/abi_run.rs"]
mod abi_run;

#[test]
fn an_array_that_does_not_fit_the_registers_goes_whole_to_the_stack() {
    abi_run::run_module(include_str!("data/hfa_abi.ll"), include_str!("data/hfa_abi_main.c"));
}
