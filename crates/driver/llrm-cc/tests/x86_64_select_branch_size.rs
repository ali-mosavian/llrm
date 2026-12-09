//! At -Os `c >= 'a' && c <= 'z' ? c - 32 : c` kept a `movzbl` and a `cmov` (47
//! B in the QB `upper` loop, gcc 37 B: a byte `sub` under a `jcc`). A select
//! with an arm only it reads, made on the other value, is a branch; a select
//! the `cmov` makes smaller stays one. Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

fn body(function: &str) -> String {
    let llc = tools::llc();
    let dir = scratch::dir("select-branch-size");
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-Os", "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/select_branch_size.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout).into_owned();
    let marker = format!("<{function}>:");
    text.lines()
        .skip_while(|line| !line.contains(&marker))
        .skip(1)
        .take_while(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn an_arm_on_the_other_value_is_a_branch_not_a_cmov() {
    let text = body("cap");
    assert!(!text.contains("cmov"), "a branch over the `sub`:\n{text}");
    assert!(!text.contains("movz"), "no zero-extension of the byte:\n{text}");
}

#[test]
fn two_plain_values_stay_a_cmov() {
    let text = body("pick");
    assert!(text.contains("cmov"), "the cmov is smaller than a branch:\n{text}");
}

#[test]
fn an_arm_on_neither_value_stays_a_cmov() {
    let text = body("other");
    assert!(text.contains("cmov"), "no copy is saved by a branch:\n{text}");
}
