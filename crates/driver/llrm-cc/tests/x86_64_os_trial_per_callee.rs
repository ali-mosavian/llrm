//! SZ2-M64: at -Os the trial of a callee's refused sites runs once for the
//! callee, not once per site. `x86_64_os_trial_sites_one_callee.c` calls an
//! external `g` from 8 sites: a trial per site priced the caller's 8 sites 8
//! more times (64 decisions, a Simplify list over the caller each; QB `sema`
//! -Os floor 1,389 Minstr, 26 trials of one caller). Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn decisions(level: &str) -> usize {
    let dir = scratch::dir(&format!("x86-64-trial-per-callee{level}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut cc = tools::cc("x86_64-linux");
    cc.env("LLRM_LLC", tools::llc()).env("LLRM_DEBUG", "inline");
    let run = cc
        .args([level, "-w", "-ffreestanding", "-c", "-o"])
        .arg(dir.join("a.o"))
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/x86_64_os_trial_sites_one_callee.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    String::from_utf8_lossy(&run.stderr).lines().filter(|line| line.starts_with("inline: run -> g:")).count()
}

#[test]
fn eight_refused_sites_of_one_callee_are_one_trial_at_os() {
    let found = decisions("-Os");
    assert!(found <= 16, "{found} decisions for 8 sites: a trial per site prices the caller again each time (64)");
}
