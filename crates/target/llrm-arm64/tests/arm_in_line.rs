//! A loop's latch ends `b.cc header; b exit`, and the layout comparison charged
//! its `b` every time round, not only on exit: -Os dropped the pin's order and
//! moved the arm before the loop out of line, with a `b` back that ran on the
//! hot path (early_exit_index 312 -> 316 B). The pin keeps the arm in line.

use std::process::Command;

#[test]
fn an_arm_before_a_loop_falls_into_it_at_os() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("t.s");
    let said = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-Os", "--no-opt", "-S", "-o"])
        .arg(&output)
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/arm_in_line.ll"))
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    let asm = std::fs::read_to_string(&output).unwrap();
    let mut after = asm.lines().skip_while(|line| !line.trim_start().starts_with("strb")).skip(1).map(str::trim);
    let next = after.next().expect("premise: the arm stores a byte");
    assert!(!next.starts_with("b "), "the arm jumps back into the loop:\n{asm}");
}
