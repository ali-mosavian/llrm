//! x86-64: a local's lifetime begins at its first use, not at its start
//! marker (the pin's `-stackcoloring-lifetime-start-on-first-use`). Two locals
//! whose markers overlapped kept a slot each: a 136-byte frame where the pin's
//! `clang -O2 -S` reserves 72, and QuickrBasic's `impt_scan` 136 against 104.
//! Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn locals_used_one_after_the_other_share_a_slot() {
    let llc = tools::llc();
    let dir = scratch::dir("first-use-slots");
    let asm = dir.join("a.s");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O2", "-w", "-S", "-o"])
        .arg(&asm)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/first_use_slots.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    // one 64-byte slot: the reservation is under the two of them
    let reserved: u32 =
        text.lines().filter_map(|line| line.trim().strip_prefix("sub rsp, ")?.parse::<u32>().ok()).sum();
    assert!((64..128).contains(&reserved), "{reserved}:\n{text}");
}
