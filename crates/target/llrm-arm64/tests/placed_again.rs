//! The tail merge after block placement folded the block an overflow check fell
//! into onto its twin, the blocks were not placed again, and the guard ended
//! `b.vc a; b b` (QuickrBasic int_index -O1, +0.8% instructions over the pin).
//! The pin places them again (MachineBlockPlacement.cpp L3633-L3650).

use std::process::Command;

#[test]
fn a_guard_falls_into_one_of_its_ways_after_a_tail_merge() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("t.s");
    let said = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-O1", "--no-opt", "-S", "-o"])
        .arg(&output)
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/placed_again.ll"))
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    let asm = std::fs::read_to_string(&output).unwrap();
    let lines: Vec<&str> =
        asm.lines().filter(|line| line.starts_with('\t') && !line.starts_with("\t.")).map(str::trim).collect();
    let guards = lines.iter().filter(|line| line.starts_with("b.v")).count();
    assert!(guards >= 2, "premise: the adds check for overflow:\n{asm}");
    let two = lines.windows(2).filter(|run| run[0].starts_with("b.v") && run[1].starts_with("b ")).count();
    assert_eq!(two, 0, "a guard that falls into neither way:\n{asm}");
}
