//! At -Os the pin has one inline threshold (`OptSizeThreshold` 50, no PSI, so
//! no hot-call-site threshold; InlineCost.cpp:2050), so a site's trip count
//! must not buy bytes. arm64 had a hot-site rule (INL-SPEED-OS-ARM64) that
//! inlined `clamp` into the 3-per-pixel loop of jpeg_single `convert` for
//! +24 B; QB arm64 -Os paid +184 B (13 modules) for it. Premise: the pin
//! (d1106deb71cc, x86_64-linux -Os) inlines `clamp` here, so the call that
//! stays is the size guard's refusal, not a speed rule.

use std::process::Command;

#[test]
fn a_hot_site_is_not_inlined_for_clocks_at_os() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("t.s");
    let said = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", "-Os", "-o"])
        .arg(&output)
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/jpeg_single_unopt.ll"))
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    let asm = std::fs::read_to_string(&output).unwrap();
    assert!(asm.contains("convert:") || asm.contains("bench_jpeg_single:"), "premise: lowered");
    let calls = asm.lines().filter(|line| line.trim_start().starts_with("bl") && line.contains("clamp")).count();
    assert_eq!(calls, 3, "clamp is called {calls} times, not 3 (one per channel)");
}
