//! `early_exit() != want` of two 0/1 values is `cmp; setne`, as the pin has it
//! (gcc's `simplify_truth_ops_using_ranges` makes one `xor`). Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

fn listing() -> String {
    let llc = tools::llc();
    let dir = scratch::dir("x86_64-truth-xor");
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-Os", "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/truth_compare_xor.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn", "-M", "intel"]).arg(&object).output().unwrap();
    String::from_utf8_lossy(&dump.stdout)
        .lines()
        .skip_while(|line| !line.contains("<differs_from_expected>:"))
        .skip(1)
        .take_while(|line| line.contains(":\t"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The pin keeps `cmp; setne` for a not-equal of two 0/1 values (gcc makes one
/// `xor`); the marker X64-TRUTH-XOR that made it an `xor` moved no corpus cell
/// and is gone.
#[test]
fn a_not_equal_of_two_truth_values_keeps_the_compare() {
    let text = listing();
    assert!(text.contains("setne"), "the compare is gone:\n{text}");
}
