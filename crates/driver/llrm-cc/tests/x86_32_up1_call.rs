//! UP1-CALL priced an unroll through a call (the pin's analysis gives up on
//! one): long_step_by_one m32 -O2 copied an 11-trip loop of three calls,
//! 434 B against the pin's 100 B, for no fewer instructions. Needs `LLRM_LLC`.

#[path = "common/code_bytes.rs"]
mod code_bytes;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_loop_of_calls_is_not_unrolled_through_them_at_m32_o2() {
    let dir = scratch::dir("up1-call-table-loop");
    let object = dir.join("a.o");
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/up1_call_table_loop.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let bytes = code_bytes::code_bytes(&object);
    assert!(bytes <= 150, "the 11-trip loop of calls was copied: {bytes} B");
}
