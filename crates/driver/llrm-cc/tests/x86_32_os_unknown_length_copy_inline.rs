//! x86-32 -Os: pricing an unknown-length fill or copy as a call in the size
//! trial's units shifted its margin, so `sumlong` was copied into `main` of
//! `tests/run/c/idioms.c` and the object grew from 1074 to 1168 B. Only the
//! inline guard prices that call. Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn idioms_keeps_sumlong_out_of_line_at_os() {
    let llc = tools::llc();
    let dir = scratch::dir("os-unknown-length");
    let asm = dir.join("a.s");
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", llc)
        .args(["-Os", "-w", "-S", "-o"])
        .arg(&asm)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/run/c/idioms.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    assert!(text.contains("sumlong proc"), "sumlong was inlined into main:\n{text}");
}
