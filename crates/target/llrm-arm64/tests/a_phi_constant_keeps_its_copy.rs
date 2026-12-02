//! A phi's integer constant is made in a register of its own and copied into
//! the edge's register, as the pin selects it: `ConstantsOut` gives the edge a
//! register of the widest class (`GPR32all`), the `mov` defines its own class
//! (`GPR32`), so `CreateVirtualRegisters` keeps the copy. The emitter took the
//! edge's register for the constant instead; `MachineSink` then had one cheap
//! instruction for the edge, not two, and left the cold overflow edge of QB
//! `exec_loop` unsplit, its phi copies on the hot path (arm64 QB `sng_math`
//! -O1: +3M executed `ldr`).

use std::process::Command;

const IR: &str =
    "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"
target triple = \"aarch64-unknown-linux-gnu\"
define i1 @f(i1 %a, i1 %b) {
  br i1 %a, label %1, label %2
1:
  ret i1 false
2:
  %3 = load volatile i8, ptr null, align 2
  br i1 %b, label %4, label %5
4:
  ret i1 false
5:
  store i8 0, ptr null, align 8
  ret i1 true
}
";

#[test]
fn a_phi_constant_is_copied_into_the_edge_register() {
    let scratch = tempfile::tempdir().unwrap();
    let source = scratch.path().join("f.ll");
    std::fs::write(&source, IR).unwrap();
    let done = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .env("ISEL_DUMP", "1")
        .args(["-O1", "-o", "/dev/null", source.to_str().unwrap()])
        .output()
        .expect("the driver runs");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let dump = String::from_utf8_lossy(&done.stderr);
    let selected = dump.split("=== ").find(|stage| stage.starts_with("Select ")).expect("a selection dump");
    let constants: Vec<&str> = selected
        .match_indices("Imm { dst: Gpr(")
        .map(|(at, _)| selected[at + 15..].split(')').next().unwrap())
        .collect();
    let phis: Vec<&str> = selected.lines().filter(|line| line.contains("Phi {")).collect();
    assert!(!phis.is_empty(), "no phi:\n{selected}");
    let named_by_phi = |register: &str| phis.iter().any(|phi| phi.contains(&format!("(Gpr(Gpr({register})), \"")));
    assert!(
        !constants.iter().any(|register| named_by_phi(register)),
        "a constant defines a phi's incoming register:\n{selected}"
    );
}
