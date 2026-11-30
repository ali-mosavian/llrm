//! An x87 compare at m32 -O2 reads the status word with `sahf`, as the pin does.
//! The status-word test (X87-FCMP-AH, dropped 2026-11-30) made `a > b` a
//! `fnstsw ax; test ah, 65; je`: two bytes longer for a clock.

#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

fn compiled() -> String {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("m32sahf-{}", std::process::id()));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("f.c");
    std::fs::write(&source, "int ja(double a, double b) { return a > b; }\n").unwrap();
    let done = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_32-linux")
        .env(
            "LLRM_LLC",
            std::env::var_os("LLRM_LLC").unwrap_or_else(|| target_dir::of(&root).join("release/llrm-llc").into()),
        )
        .args(["-m32", "-O2", "-march=i486", "-mabi=sysv", "-w", "-S", "-o"])
        .arg(dir.join("f.s"))
        .arg(&source)
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    std::fs::read_to_string(dir.join("f.s")).unwrap()
}

#[test]
fn test_an_x87_greater_than_reads_the_status_word_with_sahf_at_o2() {
    let asm = compiled();
    assert!(asm.contains("sahf"), "no sahf:\n{asm}");
    assert!(!asm.contains("test ah"), "the status word was tested:\n{asm}");
}
