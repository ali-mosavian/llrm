//! An object aligned past 16 was refused ("needs stack realignment, not
//! supported yet"), though the pin compiles it: two C files failed. The
//! prologue masks the stack pointer down over the locals; the frame record is
//! the way back, and `x19` addresses the locals where an `alloca` then moves
//! the pointer.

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

fn function<'a>(
    text: &'a str,
    name: &str,
) -> Vec<&'a str> {
    text.lines().skip_while(|line| *line != format!("{name}:")).take_while(|line| !line.contains(".size")).collect()
}

#[test]
fn a_realigned_frame_masks_the_stack_pointer_and_an_alloca_adds_the_base_pointer() {
    let directory = tempfile::tempdir().unwrap();
    let ir = directory.path().join("t.ll");
    std::fs::write(&ir, include_str!("data/realign.ll")).unwrap();
    let asm = directory.path().join("t.s");
    let said = llc("-O1", &["-S"], &ir, &asm);
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    let cells = function(&text, "cells");
    assert!(cells.iter().any(|line| line.trim_start().starts_with("and sp, x9, #0xffffffffffffffe0")), "{text}");
    assert!(cells.iter().any(|line| line.trim_start().starts_with("add sp, x29, #0")), "no way back from x29:\n{text}");
    assert!(!cells.iter().any(|line| line.contains("x19, sp")), "a base pointer without an alloca:\n{text}");
    let with_alloca = function(&text, "with_alloca");
    assert!(with_alloca.iter().any(|line| line.trim_start().starts_with("and sp, x9, #0xffffffffffffffc0")), "{text}");
    assert!(with_alloca.iter().any(|line| line.trim_start().starts_with("add x19, sp, #0")), "{text}");
}

#[test]
fn over_aligned_objects_are_aligned_and_the_callers_arguments_are_read_under_qemu() {
    for tool in ["aarch64-linux-gnu-gcc", "qemu-aarch64"] {
        assert!(
            Command::new(tool).arg("--version").output().is_ok_and(|said| said.status.success()),
            "environment fault: {tool} is missing"
        );
    }
    for level in ["-O0", "-O1", "-O2", "-O3"] {
        let directory = tempfile::tempdir().unwrap();
        let ir = directory.path().join("t.ll");
        std::fs::write(&ir, include_str!("data/realign.ll")).unwrap();
        let object = directory.path().join("t.o");
        let said = llc(level, &[], &ir, &object);
        assert!(said.status.success(), "{level}: {}", String::from_utf8_lossy(&said.stderr));
        let elf = directory.path().join("t.elf");
        let said =
            Command::new("aarch64-linux-gnu-gcc").arg("-static").arg(&object).arg("-o").arg(&elf).output().unwrap();
        assert!(said.status.success(), "{level}: {}", String::from_utf8_lossy(&said.stderr));
        let ran = Command::new("qemu-aarch64").arg(&elf).status().unwrap();
        assert!(
            ran.success(),
            "{level}: a misaligned object or a wrong argument: {ran} (1/2: alloca frame, 3/4: cells, 5/6: stacked)"
        );
    }
}

/// A realigned frame that also reads `x29` (`__builtin_frame_address`): the
/// record the callee's depth 1 reaches is the caller's, and the locals the
/// masked stack pointer addresses are below it.
#[test]
fn a_realigned_frame_keeps_the_frame_address_chain_under_qemu() {
    for tool in ["aarch64-linux-gnu-gcc", "qemu-aarch64"] {
        assert!(
            Command::new(tool).arg("--version").output().is_ok_and(|said| said.status.success()),
            "environment fault: {tool} is missing"
        );
    }
    for level in ["-O0", "-O1", "-O2"] {
        let directory = tempfile::tempdir().unwrap();
        let ir = directory.path().join("t.ll");
        std::fs::write(&ir, include_str!("data/realign_frame_address.ll")).unwrap();
        let object = directory.path().join("t.o");
        let said = llc(level, &[], &ir, &object);
        assert!(said.status.success(), "{level}: {}", String::from_utf8_lossy(&said.stderr));
        let elf = directory.path().join("t.elf");
        let said =
            Command::new("aarch64-linux-gnu-gcc").arg("-static").arg(&object).arg("-o").arg(&elf).output().unwrap();
        assert!(said.status.success(), "{level}: {}", String::from_utf8_lossy(&said.stderr));
        let ran = Command::new("qemu-aarch64").arg(&elf).status().unwrap();
        assert!(ran.success(), "{level}: {ran} (1: depth 1 is not the caller's x29, 2: x29 is below the locals)");
    }
}
