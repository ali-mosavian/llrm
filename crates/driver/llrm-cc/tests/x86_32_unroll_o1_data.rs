//! m32 dropped UNROLL-O1-TRIAL: it compiled an unrolling module twice and put
//! the unroll back for its bytes, at up to 35% more instructions where -O1 is
//! judged by them. The constant-string scan it kept rolled (about 150 B) is
//! unrolled now. Needs `LLRM_LLC`.

#[path = "common/code_bytes.rs"]
mod code_bytes;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn no_second_compile_puts_a_constant_string_scan_back_at_m32_o1() {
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
    assert!(bytes > 1000, "code and data are {bytes} B: put back to the rolled scans");
}
