//! `llvm.frameaddress` was refused by name ("intrinsic call"), though the pin
//! compiles it: `__builtin_frame_address` of a leaf stayed unlowered and the
//! file failed. The frame register is read and kept; depth 1 loads through it.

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

#[test]
fn a_frame_address_of_a_leaf_keeps_the_frame_record_and_loads_up_the_chain() {
    let directory = tempfile::tempdir().unwrap();
    let ir = directory.path().join("t.ll");
    std::fs::write(&ir, include_str!("data/frame_address.ll")).unwrap();
    let asm = directory.path().join("t.s");
    let said = llc("-O1", &["-S"], &ir, &asm);
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    let own: Vec<&str> =
        text.lines().skip_while(|line| !line.starts_with("own:")).take_while(|l| !l.contains(".size")).collect();
    assert!(own.iter().any(|line| line.trim_start().starts_with("orr x0, xzr, x29")), "no copy of x29 in own:\n{text}");
    assert!(own.iter().any(|line| line.contains("stp") && line.contains("x29")), "no frame record in own:\n{text}");
    let up: Vec<&str> =
        text.lines().skip_while(|line| !line.starts_with("outer_of:")).take_while(|l| !l.contains(".size")).collect();
    assert!(
        up.iter().any(|line| line.trim_start().starts_with("ldr x0, [x")),
        "no load of the caller's record:\n{text}"
    );
}

#[test]
fn the_caller_frame_of_a_callee_is_the_caller_s_own_frame_under_qemu() {
    for tool in ["aarch64-linux-gnu-gcc", "qemu-aarch64"] {
        assert!(
            Command::new(tool).arg("--version").output().is_ok_and(|said| said.status.success()),
            "environment fault: {tool} is missing"
        );
    }
    for level in ["-O0", "-O1", "-O2"] {
        let directory = tempfile::tempdir().unwrap();
        let ir = directory.path().join("t.ll");
        std::fs::write(&ir, include_str!("data/frame_address.ll")).unwrap();
        let object = directory.path().join("t.o");
        let said = llc(level, &[], &ir, &object);
        assert!(said.status.success(), "{level}: {}", String::from_utf8_lossy(&said.stderr));
        let elf = directory.path().join("t.elf");
        let said =
            Command::new("aarch64-linux-gnu-gcc").arg("-static").arg(&object).arg("-o").arg(&elf).output().unwrap();
        assert!(said.status.success(), "{level}: {}", String::from_utf8_lossy(&said.stderr));
        let ran = Command::new("qemu-aarch64").arg(&elf).status().unwrap();
        assert!(ran.success(), "{level}: depth 1 of the callee is not the caller's depth 0: {ran}");
    }
}
