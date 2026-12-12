//! CSR-OS-TRIAL: at -Os the module is built again with a callee-saved
//! register's first use free in the allocator, and the smaller object kept.
//! QB `arena_alloc`: three values live across a cold call were spilled to a
//! stack frame (3 stores, 3 reloads) where the pin's frequency rule saw the
//! spill as cheaper than a push and a pop; gcc keeps them in registers.
//! Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

/// The size of `take` built at `level`, the trial off where `no_trial`.
fn take_bytes(
    level: &str,
    no_trial: bool,
) -> u64 {
    let dir = scratch::dir(&format!("x86-64-csr-trial{level}{no_trial}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let object = dir.join("a.o");
    let mut cc = tools::cc("x86_64-linux");
    cc.env("LLRM_LLC", tools::llc());
    if no_trial {
        cc.env("LLRM_NO_CSR_TRIAL", "1");
    }
    let run = cc
        .args([level, "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/x86_64_os_csr_cold_call.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let symbols = Command::new("nm").args(["-S", "--defined-only"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&symbols.stdout).into_owned();
    let line = text.lines().find(|line| line.ends_with(" take")).expect("take is in the object");
    u64::from_str_radix(line.split_whitespace().nth(1).unwrap(), 16).unwrap()
}

#[test]
fn values_live_across_a_cold_call_take_callee_saved_registers_at_os_where_it_is_smaller() {
    let (kept, trial_off) = (take_bytes("-Os", false), take_bytes("-Os", true));
    assert!(kept + 8 <= trial_off, "pushes are smaller than the spills: trial {kept} B, without it {trial_off} B");
}

/// The trial is a size one: at -O2 the allocator's choice stands.
#[test]
fn the_same_function_is_the_same_at_o2() {
    assert_eq!(take_bytes("-O2", false), take_bytes("-O2", true));
}
