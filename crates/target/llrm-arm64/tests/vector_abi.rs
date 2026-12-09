//! Vectors in arguments and results as `CC_AArch64_AAPCS` places them: a
//! 64-bit one in `d0`..`d7`, a 128-bit one in `q0`..`q7`, then 8 or 16 bytes of
//! stack. The parent refused every one ("a value that is no integer"). The IR
//! is pin clang's `-O1` of `data/vector_abi.c`; gcc's half is
//! `data/vector_abi_main.c`, which calls ours and is called by ours.

#[path = "support/abi_run.rs"]
mod abi_run;

#[test]
fn vectors_are_passed_and_returned_as_aapcs_places_them() {
    abi_run::run_module(include_str!("data/vector_abi.ll"), include_str!("data/vector_abi_main.c"));
}
