//! x86-32 -Os: a local function called once, from a cold arm, is inlined: gcc's
//! `-finline-functions-called-once`. The pin drops the `LastCallToStatic`
//! bonus at a cold site, so `big` stayed a function (QuickrBasic `xstmt`:
//! 804 bytes, control.c 7813 against gcc's 6948). Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_function_called_once_from_a_cold_arm_is_inlined_at_size() {
    let llc = tools::llc();
    let dir = scratch::dir("last-call-cold");
    let asm = dir.join("a.s");
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", llc)
        .args(["-march=i486", "-Os", "-w", "-S", "-o"])
        .arg(&asm)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/last_call_cold.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    assert!(!text.contains("big proc"), "{text}");
}
