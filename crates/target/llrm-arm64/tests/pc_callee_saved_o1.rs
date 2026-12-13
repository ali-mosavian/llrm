//! A value that crosses calls takes a callee-saved register when one is free:
//! AArch64's CSR cost is 5 against an entry of 2^14 (`getCSRCost`), so only
//! a cold path is split instead. Charged the scaled first-use cost (0.3 of the
//! entry), greedy split QB `exec_loop`'s pc around every call at -O1; the pc
//! then moved between two registers and lost its pre-indexed `ldrb`.
//!
//! The pin's cost (5) is asserted through the tuning handle; the default
//! (PINLESS-A64-CSR-COST, 20000) splits more and is asserted beside it.

use std::process::Command;

fn assembly(csr_cost: Option<&str>) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(&input, include_str!("data/exec_loop_pc_csr_o1.ll")).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"));
    command.args(["-S", "-O1", "-o"]).arg(&output).arg(&input).env_remove("LLRM_ARM64_CSR_COST");
    if let Some(value) = csr_cost {
        command.env("LLRM_ARM64_CSR_COST", value);
    }
    let said = command.output().unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    std::fs::read_to_string(&output).unwrap()
}

fn pre_indexed(asm: &str) -> usize {
    asm.lines().filter(|line| line.trim_start().starts_with("ldrb") && line.trim_end().ends_with("]!")).count()
}

#[test]
fn the_pc_across_calls_keeps_one_callee_saved_register_and_its_pre_indexed_loads() {
    let asm = assembly(Some("5"));
    assert!(pre_indexed(&asm) >= 3, "{} pre-indexed ldrb:\n{asm}", pre_indexed(&asm));
}

#[test]
fn the_default_cost_splits_the_pc_around_the_calls_and_loses_the_pre_indexed_loads() {
    let asm = assembly(None);
    assert_eq!(pre_indexed(&asm), 0, "the default shape changed:\n{asm}");
}
