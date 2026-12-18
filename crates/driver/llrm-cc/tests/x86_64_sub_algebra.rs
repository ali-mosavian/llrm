//! `a % 7` at x86-64 ended `sub rdi, rax; mov rax, rdi` (12 instructions): the
//! regrouped `a - 7q` is `visitSUB`'s algebraic fold, off on x86 until
//! `sub_algebra` was set for m64. One `add` into the result register ends it
//! (11). Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_remainder_by_seven_ends_in_one_add_into_the_result() {
    let llc = tools::llc();
    let dir = scratch::dir("sub-algebra");
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O2", "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/rem_by_seven.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout).into_owned();
    let body: Vec<_> =
        text.lines().skip_while(|line| !line.contains("<rem7>:")).skip(1).take_while(|line| !line.is_empty()).collect();
    assert_eq!(body.len(), 11, "11 instructions, the last an add into rax:\n{text}");
}
