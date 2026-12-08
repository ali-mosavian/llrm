//! x86-64: a local's lifetime begins at its first use, not at its start
//! marker (the pin's `-stackcoloring-lifetime-start-on-first-use`). Two locals
//! whose markers overlapped kept a slot each: a 136-byte frame where the pin's
//! `clang -O2 -S` reserves 72, and QuickrBasic's `impt_scan` 136 against 104.
//! Started again at every access, `outer[0]++` was a load, `inc` and store.
//! Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn function<'a>(
    listing: &'a str,
    name: &str,
) -> Vec<&'a str> {
    let start = listing.lines().position(|line| line.trim() == format!("{name} proc near")).expect("the function");
    listing.lines().skip(start).take_while(|line| line.trim() != format!("{name} endp")).map(str::trim).collect()
}

/// One 64-byte slot: the reservation is under the two locals.
fn one_slot(body: &[&str]) -> bool {
    let reserved: u32 = body.iter().filter_map(|line| line.strip_prefix("sub rsp, ")?.parse::<u32>().ok()).sum();
    (64..128).contains(&reserved)
}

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
    assert!(one_slot(&function(&text, "f")), "{text}");
    let count = function(&text, "count");
    assert!(one_slot(&count), "{text}");
    assert!(count.iter().any(|line| line.starts_with("inc qword ptr [rsp")), "{text}");
}
