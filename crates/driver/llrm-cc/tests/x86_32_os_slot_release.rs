//! A one-slot frame at -Os on m32 is released with the pin's `add esp` where
//! callee-saved registers are restored (SLOT-ADD made it a `pop` of a dead
//! register and was dropped 2026-12-01). vsgcc `x_gcd`: 116 B with the `pop`,
//! 114 B with the `add`; QB m32 -Os 81 B in 26 modules. Needs `LLRM_LLC`.

#[path = "common/code_bytes.rs"]
mod code_bytes;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_one_slot_frame_at_os_is_released_as_the_pin_does() {
    let llc = tools::llc();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("x86-slot-release-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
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
    assert!(bytes <= 114, ".text is {bytes} B (the pin's `add`: 114, a `pop`: 116)");
}
