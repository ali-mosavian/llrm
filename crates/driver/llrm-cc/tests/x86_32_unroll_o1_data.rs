//! UNROLL-O1: at m32 -O1 a loop with early exits is unrolled only where that
//! does not grow it. Two constant-string scans were unrolled into switches and
//! their tables (over 1000 B; QB m32 -O1 6,287 B). Needs `LLRM_LLC`.

#[path = "common/code_bytes.rs"]
mod code_bytes;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_search_loop_stays_rolled_at_m32_o1() {
    let dir = scratch::dir("unroll-o1-string-scan");
    let object = dir.join("a.o");
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-O1", "-w", "-march=i486", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/unroll_o1_string_scan.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let bytes = code_bytes::allocated_bytes(&object);
    assert!(bytes < 400, "code and data are {bytes} B: the early-exit scans were unrolled");
}
