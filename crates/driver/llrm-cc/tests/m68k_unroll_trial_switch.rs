//! `LLRM_NO_UNROLL_TRIAL=1` turns off the m68k unroll trial (UNROLL-OS-TRIAL,
//! UNROLL-O1-TRIAL, UNROLL-NEST-TRIAL), so a survey can say which cells the
//! trial explains. No switch existed: the 12-13 survey could not size the
//! class.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

/// The assembly of tests/run/c/`program` built at -O3 for the 68020, the trial
/// off where `off`.
fn assembly(
    program: &str,
    off: bool,
) -> String {
    let dir = scratch::dir(&format!("m68k-unroll-trial-{program}-{off}"));
    let mut cc = tools::cc("m68k-68020");
    if off {
        cc.env("LLRM_NO_UNROLL_TRIAL", "1");
    }
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/run/c").join(format!("{program}.c"));
    let run =
        cc.args(["-O3", "-fno-inline-functions", "-w", "-S", "-o"]).arg(dir.join("a.s")).arg(source).output().unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(dir.join("a.s")).unwrap()
}

/// `frameless` -O3 68020: the trial kept the unrolled array fill (63 constant
/// stores), the pin keeps the loop.
#[test]
fn the_switch_changes_a_program_the_trial_kept() {
    if !tools::needs("m68k-68020") {
        return;
    }
    assert_ne!(
        assembly("frameless", false),
        assembly("frameless", true),
        "the trial changed nothing: nothing to switch off"
    );
}

#[test]
fn the_switch_leaves_a_program_the_trial_never_touches() {
    if !tools::needs("m68k-68020") {
        return;
    }
    assert_eq!(assembly("call_clobbers_flags", false), assembly("call_clobbers_flags", true));
}
