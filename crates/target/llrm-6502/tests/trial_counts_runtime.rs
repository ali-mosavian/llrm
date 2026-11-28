//! The unroll trial prices the runtime routines a text links. Needs `llrm-cc`
//! built (`LLRM_CC`).

use std::process::Command;

mod common;
use common::pipeline::llrm_cc;

/// `tail_calls` at -Os: `framed`'s rolled loop calls `__mulsi3_fast_byte`. The
/// trial counted the loop's code but not the routine, so the unrolled constants
/// (kept at -6 B) lost to the rolled loop (+10 B) once the add-from-memory
/// forms shrank it; linked, the rolled program was 89 B and 37% clocks worse.
/// The unrolled loop's four multiplies stay calls of the routine where that is
/// the smaller module (-Os: bytes decide, ruling of 2026-11-28); rolled, it is
/// one call.
#[test]
fn the_unroll_trial_counts_the_routine_a_rolled_loop_calls() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("trial-counts-runtime");
    std::fs::create_dir_all(&dir).unwrap();
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/run/c/tail_calls.c");
    let out = dir.join("tail_calls.s");
    let made = Command::new(llrm_cc())
        .current_dir(&dir)
        .args([
            "--target=6502-sim65",
            "-Os",
            "-fwhole-program",
            "-fno-inline-functions",
            "-fno-inline-functions-called-once",
        ])
        .args(["-S", "-w", "-o"])
        .arg(&out)
        .arg(&src)
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let text = std::fs::read_to_string(out).unwrap();
    let calls = text.lines().filter(|l| l.contains("jsr __mulsi3")).count();
    assert_eq!(calls, 4, "{calls} multiply calls: one is the loop rolled\n{text}");
}

/// copy_runs -Os: each of the trials' four compiles priced the multiply
/// expansion as a whole module, bytes and clocks, though the expansion it
/// rejects (1,356 B against 1,340) has its bytes decide alone and one it
/// takes shrinks the functions already: 27.5G instructions of debug compile,
/// 22.3G once the clocks are priced only on a tie in bytes.
#[test]
fn the_multiply_expansion_prices_clocks_only_on_a_tie_in_bytes() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/run/c/copy_runs.c");
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("mul-pricing-once");
    std::fs::create_dir_all(&dir).unwrap();
    let made = Command::new(llrm_cc())
        .current_dir(&dir)
        .env("LLRM_DEBUG_TRIAL", "1")
        .args(["--target=6502-sim65", "-Os", "-S", "-w", "-o"])
        .arg(dir.join("copy_runs.s"))
        .arg(&src)
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let said = String::from_utf8_lossy(&made.stderr);
    let pricings = said.lines().filter(|l| l.starts_with("trial mul call: functions")).count();
    let clocks = said.lines().filter(|l| l.contains("clocks priced")).count();
    assert!(pricings <= 6 && clocks == 0, "{pricings} module pricings, {clocks} of clocks:\n{said}");
}
