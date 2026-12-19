//! x86-64 -O1 tries the inlines its size bound refused (DEVIATE
//! INL-O1-TRIAL-M64). Without the trial #11145 took a QB module -O1 from 65.5 to
//! 101 KB; here tail_calls.c is 580 B without it and 564 B with it. Needs
//! `LLRM_LLC`.

#[path = "common/code_bytes.rs"]
mod code_bytes;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_call_that_shrinks_the_caller_is_inlined_at_x86_64_o1() {
    let llc = tools::llc();
    let dir = scratch::dir("inline-o1");
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O1", "-w", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/inline_o1_trial.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = code_bytes::code_bytes(&object);
    assert!(text <= 570, ".text is {text} B; 580 without the -O1 trial, 564 with it");
}
