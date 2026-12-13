//! The diagnostic switches that price the -Os trials one at a time
//! (docs/working/testing.md, "Pricing the -Os trials"): each changes the -Os
//! object of a program it acts on, and none changes the same program at -O2.
//! Without one the build is the default's: nothing else sets them. Needs
//! `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

/// The object of tests/run/c/`source` at `level`, `switch` set where given.
fn object(
    source: &str,
    level: &str,
    switch: Option<&str>,
) -> Vec<u8> {
    let dir = scratch::dir(&format!("x86-64-trial-switch-{source}{level}{}", switch.unwrap_or("none")));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("a.o");
    let mut cc = tools::cc("x86_64-linux");
    cc.env("LLRM_LLC", tools::llc());
    if let Some(name) = switch {
        cc.env(name, "1");
    }
    let run = cc
        .args([level, "-w", "-ffreestanding", "-c", "-o"])
        .arg(&out)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/run/c").join(source))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read(out).unwrap()
}

/// QB m64 -Os: with a switch off the trial or pass is not run, so the object is
/// not the default's where it acts (ext-tsp 116 of 126 modules, Unrotate 55,
/// RotateMore 7, size Unroll 2).
fn acts(
    source: &str,
    switch: &str,
) {
    assert_ne!(
        object(source, "-Os", None),
        object(source, "-Os", Some(switch)),
        "{switch} changes nothing on {source}"
    );
    assert_eq!(object(source, "-O2", None), object(source, "-O2", Some(switch)), "{switch} changes {source} at -O2");
}

#[test]
fn ext_tsp_off_changes_the_os_object() {
    acts("computed_goto.c", "LLRM_NO_EXT_TSP");
}

#[test]
fn the_unrotate_trial_off_changes_the_os_object() {
    acts("float_in_memory_loop.c", "LLRM_NO_UNROTATE_TRIAL");
}

#[test]
fn the_rotate_more_trial_off_changes_the_os_object() {
    acts("gapped_insertion_sort_words.c", "LLRM_NO_ROTATE_MORE_TRIAL");
}

#[test]
fn the_size_unroll_trial_off_changes_the_os_object() {
    acts("call_cleanup_keeps_pair.c", "LLRM_NO_SIZE_UNROLL_TRIAL");
}
