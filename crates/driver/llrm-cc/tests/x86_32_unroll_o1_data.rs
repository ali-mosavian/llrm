//! m32 -O1 prices a full unroll in bytes against clocks (DEVIATE UNROLL-O1),
//! but the price never saw the data the unroll leads to: a 21-trip scan of a
//! constant string became a chain of compares, then a switch with a jump table
//! in `.data` (QB keymap.c: 2518 B, 1182 B rolled). An unroll that grows the
//! loop waits for the trial, where the finished object decides. Needs
//! `LLRM_LLC`.

#[path = "common/code_bytes.rs"]
mod code_bytes;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_constant_string_scan_is_not_unrolled_into_a_jump_table_at_m32_o1() {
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
    assert!(bytes <= 200, "code and data are {bytes} B; the rolled scans are about 150");
}
