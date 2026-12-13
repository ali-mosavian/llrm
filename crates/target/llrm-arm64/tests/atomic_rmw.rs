//! `atomicrmw nand`, `min`, `max`, `umin` and `umax` were refused ("the DAG
//! path does not take"), and a byte or halfword `cmpxchg` died in type
//! legalization ("promote result"): `tests/run/c/atomic_rmw_loop.c` failed. min
//! and max are the LSE instructions, nand a compare-exchange loop.

use std::path::PathBuf;
use std::process::Command;

fn llc(
    level: &str,
    extra: &[&str],
    ir: &std::path::Path,
    out: &std::path::Path,
) -> std::process::Output {
    let llc = PathBuf::from(env!("CARGO_BIN_EXE_llrm-arm64-llc"));
    Command::new(llc).arg(level).args(extra).arg("-o").arg(out).arg(ir).output().unwrap()
}

fn single(
    op: &str,
    ty: &str,
) -> String {
    format!(
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\ntarget triple = \"aarch64-unknown-linux-gnu\"\ndefine {ty} @f(ptr %p, {ty} %v) {{\n  %o = atomicrmw {op} ptr %p, {ty} %v seq_cst\n  ret {ty} %o\n}}\n"
    )
}

fn asm_has(
    op: &str,
    ty: &str,
    wanted: &str,
) {
    let directory = tempfile::tempdir().unwrap();
    let ir = directory.path().join("t.ll");
    std::fs::write(&ir, single(op, ty)).unwrap();
    let asm = directory.path().join("t.s");
    let said = llc("-O1", &["-S"], &ir, &asm);
    assert!(said.status.success(), "{op} {ty}: {}", String::from_utf8_lossy(&said.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    assert!(text.contains(wanted), "{op} {ty} has no {wanted}:\n{text}");
}

/// The program's exit status is the number of the first case that failed.
fn runs_clean(
    ir_text: &str,
    what: &str,
) {
    for tool in ["aarch64-linux-gnu-gcc", "qemu-aarch64"] {
        assert!(
            Command::new(tool).arg("--version").output().is_ok_and(|said| said.status.success()),
            "environment fault: {tool} is missing"
        );
    }
    for level in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
        let directory = tempfile::tempdir().unwrap();
        let ir = directory.path().join("t.ll");
        std::fs::write(&ir, ir_text).unwrap();
        let object = directory.path().join("t.o");
        let said = llc(level, &[], &ir, &object);
        assert!(said.status.success(), "{level}: {}", String::from_utf8_lossy(&said.stderr));
        let elf = directory.path().join("t.elf");
        let said =
            Command::new("aarch64-linux-gnu-gcc").arg("-static").arg(&object).arg("-o").arg(&elf).output().unwrap();
        assert!(said.status.success(), "{level}: {}", String::from_utf8_lossy(&said.stderr));
        let ran = Command::new("qemu-aarch64").arg(&elf).status().unwrap();
        assert!(ran.success(), "{level}: {what}: case {:?} gave a wrong old value or cell", ran.code());
    }
}

#[test]
fn min_and_max_are_the_lse_instructions() {
    for (op, ty, wanted) in [
        ("max", "i32", "ldsmaxal"),
        ("min", "i64", "ldsminal"),
        ("umax", "i16", "ldumaxalh"),
        ("umin", "i8", "lduminalb"),
    ] {
        asm_has(op, ty, wanted);
    }
}

#[test]
fn min_and_max_of_every_width_and_sign_agree_with_the_pin_under_qemu() {
    runs_clean(include_str!("data/atomic_minmax.ll"), "min/max");
}

#[test]
fn nand_is_a_compare_exchange_loop() {
    asm_has("nand", "i32", "casal");
    asm_has("nand", "i8", "casalb");
}

#[test]
fn nand_of_every_width_agrees_with_the_pin_under_qemu() {
    runs_clean(include_str!("data/atomic_nand.ll"), "nand");
}

/// A byte `cmpxchg` died with `Unsupported { op: AtomicCmpSwapWithSuccess,
/// what: "promote result" }`: the old value of a 8 or 16 bit compare-exchange
/// has no wider form.
#[test]
fn a_byte_and_a_halfword_compare_exchange_return_their_old_value_under_qemu() {
    runs_clean(include_str!("data/cmpxchg_narrow.ll"), "cmpxchg");
}
