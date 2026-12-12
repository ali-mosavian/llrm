//! PINLESS-INLINE-LOOPSITE: a small self-recursive helper called from a loop
//! is copied into the loop at -O3, as gcc does and the pin (which refuses a
//! recursive callee) does not. QB `cons_putc` in `cons_putdesc`: football
//! +6.4% instructions against gcc, six corpus games +4.6..8.1%. Not at -O2 or
//! -Os. Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

/// The size of `puts_n` built at `level`.
fn loop_bytes(level: &str) -> u64 {
    let dir = scratch::dir(&format!("x86-64-loop-site{level}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let object = dir.join("a.o");
    let mut cc = tools::cc("x86_64-linux");
    cc.env("LLRM_LLC", tools::llc());
    let run = cc
        .args([level, "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/x86_64_recursive_callee_in_loop.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let symbols = Command::new("nm").args(["-S", "--defined-only"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&symbols.stdout).into_owned();
    let line = text.lines().find(|line| line.ends_with(" puts_n")).expect("puts_n is in the object");
    u64::from_str_radix(line.split_whitespace().nth(1).unwrap(), 16).unwrap()
}

#[test]
fn a_small_recursive_helper_called_in_a_loop_is_copied_into_it_at_o3() {
    let bytes = loop_bytes("-O3");
    assert!(bytes >= 150, "the loop kept the call: {bytes} B (the copy is 251 B, the call 56 B)");
}

/// -O2 measured: no gain (54 programs 1.0001), +1,488 B of text.
#[test]
fn it_is_not_copied_at_o2_or_os() {
    for level in ["-O2", "-Os"] {
        let bytes = loop_bytes(level);
        assert!(bytes < 120, "{level} copied a recursive helper into a loop: {bytes} B");
    }
}
