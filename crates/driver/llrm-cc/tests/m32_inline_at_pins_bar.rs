//! m32 -O2 and -O3 inline at the pin's bars (225, 250) with no byte rate: QB's
//! `strg_alloc` (cost 135) stayed a call under a bar of 125 and the speed byte
//! rate, 1.03M calls in strings.bas (446.2M clk against clang's 436.4M).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn listing(level: &str) -> String {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/strg_alloc.c");
    let out = scratch::dir(&format!("pinbar-{level}")).join("out.s");
    let result = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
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
