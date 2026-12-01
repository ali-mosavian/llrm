//! A value that crosses calls takes a callee-saved register when one is free:
//! AArch64's CSR cost is 5 against an entry of 2^14 (`getCSRCost`), so only a
//! cold path is split instead. Charged the scaled first-use cost (0.3 of the
//! entry), greedy split QB `exec_loop`'s pc around every call at -O1; the pc
//! then moved between two registers and lost its pre-indexed `ldrb`.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

#[test]
fn the_pc_across_calls_keeps_one_callee_saved_register_and_its_pre_indexed_loads() {
    let asm =
        driver::assembly(include_str!("data/exec_loop_pc_csr_o1.ll"), Platform::Linux, Level::O1).expect("lowers");
    let pre_indexed =
        asm.lines().filter(|line| line.trim_start().starts_with("ldrb") && line.trim_end().ends_with("]!")).count();
    assert!(pre_indexed >= 3, "{pre_indexed} pre-indexed ldrb:\n{asm}");
}
