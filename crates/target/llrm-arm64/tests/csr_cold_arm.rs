//! PINLESS-A64-CSR-COST: a value live across a call on a cold arm no longer
//! takes three callee-saved registers on every call. `put` pushed x19-x21
//! at the pin's cost of 5 (1/3000 of an entry): 17 saves and reloads of
//! registers in the function; at 20000 it pushes x19 only. -Os keeps the pin's.

use std::process::Command;

fn asm(
    level: &str,
    csr_cost: Option<&str>,
) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(&input, include_str!("data/csr_cold_arm.ll")).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"));
    command.args(["-S", level, "-o"]).arg(&output).arg(&input).env_remove("LLRM_ARM64_CSR_COST");
    if let Some(value) = csr_cost {
        command.env("LLRM_ARM64_CSR_COST", value);
    }
    let said = command.output().unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    std::fs::read_to_string(&output).unwrap()
}

/// The callee-saved registers `put` saves: x19..x28 named in its stores.
fn pushed(asm: &str) -> usize {
    let body: Vec<&str> =
        asm.lines().skip_while(|line| !line.starts_with("put:")).take_while(|line| !line.contains(".size")).collect();
    (19..=28).filter(|n| body.iter().any(|line| line.contains("stp") && line.contains(&format!("x{n}")))).count()
}

#[test]
fn a_cold_call_does_not_push_three_registers_at_the_default() {
    assert_eq!(pushed(&asm("-O2", Some("5"))), 3, "premise: the pin's cost pushes x19-x21");
    assert!(pushed(&asm("-O2", None)) <= 1, "the default pushes at most one");
}

#[test]
fn size_keeps_the_pins_cost() {
    assert_eq!(asm("-Os", None), asm("-Os", Some("5")), "-Os does not read the speed cost");
    assert_eq!(pushed(&asm("-Os", None)), pushed(&asm("-Os", Some("5"))));
}
