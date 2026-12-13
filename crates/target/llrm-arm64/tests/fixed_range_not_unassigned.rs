//! A range fixed to a physical register sits in the register map and in no
//! union; the spiller unassigned it with the registers a dead def read, and
//! `extract` removed another range's segment: the compile died on
//! "Inconsistent LiveInterval" (a split-heavy callee-saved cost of 20000 on
//! a loop with a call; rc 101). The pin's fixed registers are physical, never
//! unassigned.

fn compile(csr_cost: &str) -> std::process::Output {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(&input, include_str!("data/fixed_range_not_unassigned.ll")).unwrap();
    std::process::Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", "-O2", "-o"])
        .arg(&output)
        .arg(&input)
        .env("LLRM_ARM64_CSR_COST", csr_cost)
        .output()
        .unwrap()
}

#[test]
fn a_fixed_range_survives_the_spiller_at_a_high_callee_saved_cost() {
    let pin = compile("5");
    assert!(pin.status.success(), "premise: the pin's cost compiles: {}", String::from_utf8_lossy(&pin.stderr));
    let high = compile("20000");
    assert!(high.status.success(), "{}", String::from_utf8_lossy(&high.stderr));
}
