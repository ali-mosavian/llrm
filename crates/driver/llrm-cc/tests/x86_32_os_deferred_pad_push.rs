//! x86-32 -Os: a stack call followed by a register call keeps its pushes.
//! The register call's alignment pad is taken out of the first call's cleanup
//! (`defer_cleanup`), so the pushes cost nothing extra; the call-frame verdict
//! priced the pad as a `sub`/`add` pair and reserved the area instead
//! (QuickrBasic `field_off`: `sub esp, 8`, two `mov [esp+k]`, `add esp, 8`
//! for `push`, `push`, `pop`, `pop`; codegen.c +13 B). Needs `LLRM_LLC`.

use std::path::Path;
use std::process::Command;

#[test]
fn a_register_call_after_a_stack_call_does_not_make_its_pad_a_reserved_area() {
    let llc = std::env::var_os("LLRM_LLC").expect("LLRM_LLC is not set: this test needs it and does not skip");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("os-deferred-pad-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let asm = dir.join("a.s");
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_32-linux")
        .env("LLRM_LLC", llc)
        .args(["-Os", "-w", "-S", "-march=i486", "-mabi=sysv", "-o"])
        .arg(&asm)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/m32_os_deferred_pad_push.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    let start = text.find("field_off proc near").expect("the function");
    let body = &text[start..text[start..].find("field_off endp").expect("its end") + start];
    assert!(!body.contains("sub esp"), "the area is reserved:\n{body}");
    assert!(body.matches("push ").count() >= 3, "the arguments are not pushed:\n{body}");
}
