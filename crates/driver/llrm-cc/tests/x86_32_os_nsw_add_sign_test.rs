//! `x >= 0 && y >= 0 && x + y < 0` at -Os on m32 (SD213). With the pin's undef
//! and poison table a load is not defined, so the `freeze` of the `nsw` add
//! stayed and the add became `lea` + `test` (114 B against 113 B; +3 B at m16).
//! DEVIATE SD213-OS takes a load through a defined pointer as defined at -Os:
//! the freeze goes, the add loses its flag and its flags set the sign test.
//! Needs `LLRM_LLC`.

use std::path::Path;
use std::process::Command;

#[test]
fn an_nsw_add_tested_for_sign_is_an_add_not_a_lea_at_os() {
    let llc = std::env::var_os("LLRM_LLC").expect("LLRM_LLC is not set: this test needs it and does not skip");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("x86-nsw-add-sign-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let asm = dir.join("a.s");
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_32-linux")
        .env("LLRM_LLC", llc)
        .args(["-march=i486", "-Os", "-fomit-frame-pointer", "-w", "-ffreestanding", "-S", "-o"])
        .arg(&asm)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/m32_os_nsw_add_sign_test.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    assert!(!text.contains("lea "), "the add became a lea:\n{text}");
}
