//! At -Os an inline does not grow the module.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

/// jpeg_fixed -Os: `put32`, a 4-trip store loop, is priced -10 by the pin
/// (below zero, so it counts as shrinking the caller) and `opt -O2` copies it
/// into all six sites. The size guard gave way to that (#9598); the -Os trial
/// (INLINEHINT-GROWTH-TRIAL) now compiles the module with the calls kept and
/// keeps that object where it is smaller: jpeg_fixed 4,020 -> 3,956 B and 0.5%
/// fewer instructions executed (gcc keeps `put32` a function too).
#[test]
fn a_store_loop_the_pin_prices_below_zero_stays_a_call_where_the_object_is_smaller() {
    let asm = driver::assembly(include_str!("data/store_loop_sites.ll"), Platform::Linux, Level::Os).expect("lowers");
    let calls = asm.lines().filter(|line| line.trim().starts_with("bl ") && line.contains("put32")).count();
    assert!(calls >= 5 && asm.lines().any(|line| line == "put32:"), "{calls} calls: {asm}");
}

/// The lines the byte trial logs while jpeg_fixed is compiled at -Os.
fn trials_of_jpeg_fixed() -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let ir = dir.path().join("jpeg_fixed_os.ll");
    std::fs::write(&ir, include_str!("data/jpeg_fixed_os.ll")).unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .env("LLRM_INLINE_REMARKS", "1")
        .arg("-Os")
        .arg("-o")
        .arg(dir.path().join("o.o"))
        .arg(&ir)
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&output.stderr);
    let trials: Vec<String> = log.lines().filter(|line| line.contains("SZ2 trial of")).map(str::to_owned).collect();
    assert!(!trials.is_empty(), "premise: trials run\n{log}");
    trials
}

/// jpeg_fixed -Os: no callee is tried inline in a caller over 300 instructions
/// (the byte trial's bound, the pin's default; arm64 raised it to 20,000 and
/// took jpeg_fixed 3616 -> 3516 B, +52 B of QB -Os for 38% more compile). The
/// test read the limit off `tmul` staying a function, which the module trials
/// decide: it failed when a vectorized pair of divides changed their choice.
#[test]
fn no_callee_is_tried_in_a_caller_over_the_trial_limit_at_os() {
    let size = |line: &String| -> usize {
        let (_, rest) = line.split_once('(').expect("the caller's size");
        rest.split(' ').next().unwrap().parse().expect("a number of instructions")
    };
    let over: Vec<String> = trials_of_jpeg_fixed().into_iter().filter(|line| size(line) > 300).collect();
    assert!(over.is_empty(), "tried in callers over the limit: {over:#?}");
}

/// jpeg_fixed -Os: the SZ2 trial's copy goes through the whole simplifier list
/// as the pin's default says. arm64 ran it through the cleanup list (1.39 G
/// instructions to compile against 2.95 G on a 600-instruction caller), +416 B
/// of QB -Os for +88% compile on that cell; with the caller limit at the
/// default too the pair compiles 27% cheaper than before.
#[test]
fn the_byte_trial_simplifies_its_copy_with_the_whole_list() {
    let trials = trials_of_jpeg_fixed();
    let light: Vec<&String> = trials.iter().filter(|line| line.contains("cleanup list")).collect();
    assert!(light.is_empty(), "trials on the cleanup list: {light:?}");
}

/// qb_refs -Os, callers under the pin's 300-instruction trial limit: a callee
/// the byte trial rejected was tried again in the next round of the same caller
/// (`argnode` twice in `arrayarg` and `fieldarg`), each trial a simplifier run
/// over the caller. One compile only (`LLRM_ARM64_NO_TRIAL`): the -Os trials
/// compile the module again, and each compile tries a callee afresh.
#[test]
fn a_callee_the_trial_rejected_is_not_tried_again_in_the_same_caller_under_300() {
    let dir = tempfile::tempdir().unwrap();
    let ir = dir.path().join("qb_refs_os.ll");
    std::fs::write(&ir, include_str!("data/qb_refs_os.ll")).unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .env("LLRM_INLINE_REMARKS", "1")
        .env("LLRM_ARM64_NO_TRIAL", "1")
        .arg("-Os")
        .arg("-o")
        .arg(dir.path().join("o.o"))
        .arg(&ir)
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&output.stderr);
    let mut rejected = llrm_support::hash::HashSet::default();
    let mut trials = 0;
    for line in log.lines() {
        let Some((caller, rest)) = line.split_once(' ') else { continue };
        if let Some(callee) = line.split_once(" SZ2 trial rejected '").and_then(|(_, rest)| rest.strip_suffix('\'')) {
            rejected.insert((caller.to_owned(), callee.to_owned()));
        } else if let Some((_, callee)) = rest.rsplit_once("call(s) to '").filter(|_| line.contains("SZ2 trial of")) {
            trials += 1;
            let callee = callee.split('\'').next().unwrap();
            assert!(
                !rejected.contains(&(caller.to_owned(), callee.to_owned())),
                "{caller} tried {callee} again:\n{log}"
            );
        }
    }
    assert!(trials > 0, "premise: trials run\n{log}");
}

/// The fixture was compiled with numbered values and a frame pointer kept
/// (`"frame-pointer"="non-leaf"`), not as llrm-cc feeds the backend (named
/// values, `-fomit-frame-pointer`). On that input `sinkUnusedInvariants` made
/// `tmul` inline and
/// `small_helpers_of_a_caller_over_the_trial_limit_stay_calls_at_os`
/// went red, while the same program through llrm-cc kept every call.
#[test]
fn the_jpeg_fixed_fixture_is_the_input_llrm_cc_gives_the_backend() {
    let ir = include_str!("data/jpeg_fixed_os.ll");
    assert!(!ir.contains("\"frame-pointer\"=\"non-leaf"), "a frame pointer kept");
    assert!(ir.contains("%call = call i64 @tmul"), "values are not named");
}
