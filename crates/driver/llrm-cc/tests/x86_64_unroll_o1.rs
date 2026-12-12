//! x86-64 -O1 takes `-funroll-loops` (DEVIATE UNROLL-O1) at the pin's unroll
//! thresholds: a two-trip double loop that folds is unrolled
//! (float_in_place_update.c: 145 B, gcc 28). The never-grows rule and its
//! trial were retired 2026-12-12 (-O1 is judged by instructions). Needs
//! `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn compile(
    source: &str,
    mode: &str,
) -> std::path::PathBuf {
    let llc = tools::llc();
    let dir = scratch::dir(&format!("unroll-o1-{source}"));
    let asm = dir.join("a.out");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O1", "-w", mode, "-o"])
        .arg(&asm)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c").join(source))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    asm
}

fn assembly(source: &str) -> String {
    std::fs::read_to_string(compile(source, "-S")).unwrap()
}

#[test]
fn a_two_trip_double_loop_that_folds_is_unrolled_at_x86_64_o1() {
    let text = assembly("unroll_trial_os.c");
    assert!(!text.contains("divsd"), "the loop stayed rolled:\n{text}");
}
