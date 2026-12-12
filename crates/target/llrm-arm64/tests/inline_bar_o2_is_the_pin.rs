//! The -O2 inline bar is the pin's 225 on every profile.

use llrm_arm64::tti::AArch64;
use llrm_mir::tti::Tti;

/// Bar 160 at -O2 (INLINE-BAR-O2-ARM64) saved 17,144 B of QB text and cost
/// instructions on 13 of 13 bench programs (`localarr` +1.2%): the pin's bar
/// is the one kept.
#[test]
fn no_profile_states_an_inline_bar_at_o2() {
    for cpu in ["generic", "apple-m1"] {
        let tti = AArch64::of_cpu(cpu).unwrap();
        assert_eq!(tti.inline_threshold_at_level(2), None, "{cpu}");
    }
}

const CALLER: &str =
    "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"
target triple = \"aarch64-unknown-linux-gnu\"
define i32 @callee(i32 %a, i32 %b) {
  %x = mul i32 %a, %b
  %y = add i32 %x, %a
  ret i32 %y
}
define i32 @caller(i32 %a, i32 %b) {
  %r = call i32 @callee(i32 %a, i32 %b)
  %s = add i32 %r, %b
  ret i32 %s
}
";

/// The threshold printed carries the pin's single-block bonus of a half: 337
/// for the pin's 225 (it read 240 with a bar of 160).
#[test]
fn the_inliner_judges_a_call_at_o2_against_the_pins_bar() {
    let dir = tempfile::tempdir().unwrap();
    let ir = dir.path().join("c.ll");
    std::fs::write(&ir, CALLER).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .env("LLRM_INLINE_REMARKS", "1")
        .arg("-O2")
        .arg("-o")
        .arg(dir.path().join("o.o"))
        .arg(&ir)
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&out.stderr).into_owned();
    let tail = log.split("threshold=").nth(1).unwrap_or_else(|| panic!("no threshold: {log}"));
    assert_eq!(tail.split(')').next().unwrap().parse::<i64>().unwrap(), 337);
}
