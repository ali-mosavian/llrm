//! A one-slot frame at -Os on m32 is released with a `pop` of a dead register
//! where callee-saved registers are restored (DEVIATE SLOT-POP-OS), 2 B under
//! the pin's `add esp, 4`.
//! This file: 114 B with the `pop`, 116 with the `add`. Needs `LLRM_LLC`.

#[path = "common/code_bytes.rs"]
mod code_bytes;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_one_slot_frame_at_os_is_released_by_the_shorter_pop() {
    let llc = tools::llc();
    let dir = scratch::dir("slot-release");
    let object = dir.join("a.o");
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", llc)
        .args(["-march=i486", "-mabi=sysv", "-Os", "-w", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/m32_os_slot_release.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let bytes = code_bytes::code_bytes(&object);
    assert!(bytes <= 114, ".text is {bytes} B (a `pop`: 114, an `add`: 116)");
}
