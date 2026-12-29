//! LSR-OFF-TRIAL: at -Os the module is built again without LoopStrengthReduce
//! where it rewrote a loop, and the smaller object kept. QB `dev_text_scroll`
//! (m32): the row address of the fill loop became a pointer carried by the
//! outer loop, +28 B against the loop as written, +16 B now that the row is one
//! `rep stosw`. Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

/// The size of `scroll` built at `level`, the trial off where `no_trial`.
fn scroll_bytes(
    level: &str,
    no_trial: bool,
) -> u64 {
    let dir = scratch::dir(&format!("x86-lsr-off-trial{level}{no_trial}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let object = dir.join("a.o");
    let mut cc = tools::cc("x86_32-linux");
    cc.env("LLRM_LLC", tools::llc());
    if no_trial {
        cc.env("LLRM_NO_LSR_OFF_TRIAL", "1");
    }
    let run = cc
        .args(["-march=i486", level, "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/m32_os_lsr_row_pointer.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let symbols = Command::new("nm").args(["-S", "--defined-only"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&symbols.stdout).into_owned();
    let line = text.lines().find(|line| line.ends_with(" scroll")).expect("scroll is in the object");
    u64::from_str_radix(line.split_whitespace().nth(1).unwrap(), 16).unwrap()
}

#[test]
fn a_row_pointer_lsr_carries_in_the_outer_loop_is_not_kept_at_os_where_it_grows_the_object() {
    let (kept, trial_off) = (scroll_bytes("-Os", false), scroll_bytes("-Os", true));
    assert!(kept + 16 <= trial_off, "the loop as written is 16 B smaller: trial {kept} B, without it {trial_off} B");
}

/// The trial is a size one: at -O2 the pass's choice stands.
#[test]
fn the_same_function_is_the_same_at_o2() {
    assert_eq!(scroll_bytes("-O2", false), scroll_bytes("-O2", true));
}
