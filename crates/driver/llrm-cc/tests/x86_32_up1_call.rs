//! The pin unrolls a loop under its threshold without analysing it; its
//! analysis gives up at a call only for a larger one. With UP1-CALL dropped
//! (#11144) the priced unroll analysed this 11-trip loop of three calls, gave
//! up at the call and kept it rolled: 100 B where the pin copies it. The pin:
//! `clang-d1106deb71cc --target=i386-linux-gnu -march=i486 -O2 -c
//! tests/c/up1_call_table_loop.c`, .text 451 B (35 calls). Needs `LLRM_LLC`.

#[path = "common/code_bytes.rs"]
mod code_bytes;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_small_loop_of_calls_is_unrolled_as_the_pins_threshold_says_at_m32_o2() {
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
    assert!(bytes >= 300, "the 11-trip loop of calls stayed rolled: {bytes} B (the pin's clang: 451 B)");
}
