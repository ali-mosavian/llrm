//! The unroll trial prices the runtime routines a text links. Needs `llrm-cc`
//! built (`LLRM_CC`).

use std::process::Command;

mod common;
use common::pipeline::llrm_cc;

/// `tail_calls` at -Os: `framed`'s rolled loop calls `__mulsi3_fast_byte`. The
/// trial counted the loop's code but not the routine, so the unrolled constants
/// (kept at -6 B) lost to the rolled loop (+10 B) once the add-from-memory
/// forms shrank it; linked, the rolled program was 89 B and 37% clocks worse.
/// The module of fewer bytes wins (-Os: bytes decide, ruling of 2026-11-28):
/// with the outliner pricing bytes alone (2026-12-12) the rolled loop's one
/// call is the smaller (object CODE 982 B, against 1,068 B for the unrolled
/// four calls).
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
    assert_eq!(calls, 3, "{calls} multiply calls: the rolled loop's one and the two outside it\n{text}");
}

/// copy_runs -Os: each of the trials' four compiles priced the clocks of the
/// whole module, with and without the multiply expansion, though the bytes
/// decided every time (1,356 B against 1,340): 27.5G instructions of debug
/// compile, 22.3G with the clocks priced only on a tie in bytes.
#[test]
fn the_multiply_expansion_prices_clocks_only_on_a_tie_in_bytes() {
    let said = trial_log("copy_runs.c", "6502-sim65");
    let clocks = said.lines().filter(|l| l.starts_with("trial mul call: clocks priced")).count();
    assert_eq!(clocks, 0, "{clocks} clock pricings where the bytes decide:\n{said}");
}

/// word_compare_branches 65c02 -Os: the expansion was kept on the functions'
/// own estimate, which counts `__mulsi3` as the routine freed; the routine
/// linked is `__mulsi3_fast` (90 B), and the module grew from 633 to 725 B.
#[test]
fn the_multiply_expansion_at_size_is_decided_on_the_module_with_its_routines() {
    let said = trial_log("word_compare_branches.c", "65c02-cc65");
    let text = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("mul-pricing-65c02-cc65-word_compare_branches.c/out.s"),
    )
    .unwrap();
    assert!(text.contains("jsr __mulsi3_fast"), "the multiplies were expanded, the larger module:\n{said}");
}

/// The `LLRM_DEBUG_TRIAL` log of `file` (`tests/run/c`) at -Os on `target`.
fn trial_log(
    file: &str,
    target: &str,
) -> String {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/run/c").join(file);
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mul-pricing-{target}-{file}"));
    std::fs::create_dir_all(&dir).unwrap();
    let made = Command::new(llrm_cc())
        .current_dir(&dir)
        .env("LLRM_DEBUG_TRIAL", "1")
        .arg(format!("--target={target}"))
        .args(["-Os", "-S", "-w", "-o"])
        .arg(dir.join("out.s"))
        .arg(&src)
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    String::from_utf8_lossy(&made.stderr).into_owned()
}
