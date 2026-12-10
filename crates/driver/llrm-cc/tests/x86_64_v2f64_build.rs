//! A `<2 x double>` built from two scalars went through the stack (two `movsd`
//! stores and a 16-byte load): `BUILD_VECTOR` of `v2f64` was expanded. The pin
//! joins the lanes in registers (`movlhps`/`unpcklpd`, `movhpd` from memory).
//! Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn two_doubles_are_joined_in_registers_not_through_the_stack() {
    let llc = tools::llc();
    let dir = scratch::dir("v2f64-build");
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O2", "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/v2f64_build.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn", "-M", "intel"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout);
    assert!(!text.contains("[rsp"), "{text}");
    assert!(text.matches("unpcklpd").count() + text.matches("movlhps").count() >= 2, "{text}");
}

/// gdraw.c `sine_cosine`: SLP pairs the sine and cosine series as `<2 x
/// double>`; the lanes were inserted one by one and the squared splat built,
/// all through the stack (`insertelement`/`BUILD_VECTOR` of `v2f64` expanded):
/// 9 `[rsp` accesses, 643 B at -O3.
#[test]
fn a_paired_double_series_has_no_stack_traffic() {
    let llc = tools::llc();
    let dir = scratch::dir("v2f64-taylor");
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O3", "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/v2f64_taylor_pair.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn", "-M", "intel"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout);
    assert!(!text.contains("[rsp"), "{text}");
}
