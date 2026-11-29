//! m32 -O2 and -O3 inline at the pin's bars (225, 250) with no byte rate: QB's
//! `strg_alloc` (cost 135) stayed a call under a bar of 125 and the speed byte
//! rate, 1.03M calls in strings.bas (446.2M clk against clang's 436.4M).

#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

fn listing(level: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/strg_alloc.c");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("pinbar-{level}-{}.s", std::process::id()));
    let result = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_32-linux")
        .env(
            "LLRM_LLC",
            std::env::var_os("LLRM_LLC").unwrap_or_else(|| target_dir::of(&root).join("release/llrm-llc").into()),
        )
        .args([level, "-w", "-S", "-march=i486", "-mabi=sysv", "-o"])
        .arg(&out)
        .arg(&source)
        .output()
        .unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    std::fs::read_to_string(out).unwrap()
}

#[test]
fn test_m32_speed_levels_inline_a_callee_under_the_pins_bar() {
    for level in ["-O2", "-O3"] {
        let text = listing(level);
        assert!(!text.contains("call alloc"), "{level}: `alloc` (cost 135) is still a call");
    }
}
