//! The pad to the call alignment lay below the locals at -Os on m32, so the
//! lowest one sat at `[esp+4]`, a disp8 more than `[esp]` on each access:
//! QuickrBasic `fpmath.c` was 651 B, 636 B with the pad above, and the QB
//! tree 512 B smaller. The fixture's `.text` was 55 B, 52 B with the pad
//! above. Needs `LLRM_LLC`.

#[path = "common/code_bytes.rs"]
mod code_bytes;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn the_pad_to_the_call_alignment_at_os_lies_above_the_locals() {
    let llc = tools::llc();
    let dir = scratch::dir("x86-pad-above");
    let object = dir.join("a.o");
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", llc)
        .args(["-march=i486", "-Os", "-fomit-frame-pointer", "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/m32_os_pad_above_locals.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let bytes = code_bytes::code_bytes(&object);
    assert!(bytes <= 53, ".text is {bytes} B (the pad below the locals: 55, above: 52)");
}
