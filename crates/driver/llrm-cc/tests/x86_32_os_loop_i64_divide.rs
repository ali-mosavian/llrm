//! x86_32-dos -Os: an `i64` divide in a loop took the speed routine (144 B of
//! inline code against the size routine's 65 B, 2026-11-30): `-Os` is judged
//! by bytes, so the size routine is the answer in a loop too.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn an_i64_divide_in_a_loop_at_size_takes_the_size_routine() {
    let dir = scratch::dir("m32osloopdiv");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let done = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_32-dos")
        .env("LLRM_LLC", tools::llc())
        .args(["-Os", "-w", "-S", "-o"])
        .arg(dir.join("d.s"))
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/m32_os_loop_i64_divide.c"))
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let asm = std::fs::read_to_string(dir.join("d.s")).unwrap();
    let routine: usize =
        asm.lines().filter_map(|line| line.trim().strip_prefix("db ")).map(|bytes| bytes.split(',').count()).sum();
    assert!(routine <= 80, "{routine} B of inline divide routine, the size one is 65:\n{asm}");
}
