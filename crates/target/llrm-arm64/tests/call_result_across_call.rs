//! The pin's scheduler takes only a register that is expensive to copy (the
//! flags) as a physical-register dependency (ScheduleDAGSDNodes.cpp:499). A
//! call result held in `q0` until the next call's argument copy was one too,
//! once the call mask listed the vector registers: `fx(fpext a, fpext b)`
//! extended `b` first and spilled `a` (+4 B, +2 instructions in a QB module);
//! the pin extends `a` first.

use std::process::Command;

#[test]
fn a_call_result_in_a_vector_register_does_not_order_the_next_call() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("t.s");
    let said = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", "-Os", "-o"])
        .arg(&output)
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/call_result_across_call.ll"))
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    let asm = std::fs::read_to_string(&output).unwrap();
    let first_call = asm.find("bl __extendsftf2").expect("premise: the first extend call");
    let before = &asm[..first_call];
    assert!(!before.contains("v1.16b"), "`b` is moved into v0 before the first call, so `b` is extended first:\n{asm}");
}
