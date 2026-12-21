//! An x87 add of 1.0 is `fadd dword ptr [K]` at m16 -O2, as at m32 and in
//! gcc: the fold saves `fld1` (4 clocks on a 486) for 4 bytes of pool data.
//! m16 alone counted pool data as strict at -O2 and kept `fld1; faddp`
//! (recfloat, 1000 trips). -Os keeps `fld1`: there bytes decide.

mod common;

use std::process::Command;

const BODY: &str = "define void @f(ptr %p) {\n  %x = load float, ptr %p\n  %m = fmul float %x, %x\n  %y = fadd float %m, 1.0\n  store float %y, ptr %p\n  ret void\n}\n";

fn asm(level: &str) -> String {
    let layout = common::datalayout("x86-m16");
    let layout = if layout.ends_with("-ni:2:3") { layout } else { format!("{layout}-ni:2:3") };
    let directory = tempfile::tempdir().unwrap();
    let input = directory.path().join("f.ll");
    std::fs::write(&input, format!("target datalayout = \"{layout}\"\n{BODY}")).unwrap();
    let done =
        Command::new(env!("CARGO_BIN_EXE_llrm-llc")).args([level, "-S", "-o", "-"]).arg(&input).output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8_lossy(&done.stdout).into_owned()
}

#[test]
fn an_add_of_one_reads_the_constant_from_memory_at_o2() {
    let text = asm("-O2");
    assert!(!text.contains("fld1"), "{text}");
    assert!(text.contains("fadd dword ptr"), "{text}");
}

#[test]
fn an_add_of_one_keeps_fld1_at_os() {
    let text = asm("-Os");
    assert!(text.contains("fld1"), "{text}");
}
