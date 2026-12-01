//! `tail call f(); llvm.lifetime.end(local); ret` was no tail call: the pin's
//! `isInTailCallPosition` skips `lifetime.end`, ours stopped at it, so a
//! function that fills a local and returns a call ended `call; pop; ret`
//! where the pin jumps. Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_call_after_a_local_is_filled_is_a_jump() {
    let llc = tools::llc();
    let dir = scratch::dir("tail-after-local");
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O2", "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/tail_after_local.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-dr", "--no-show-raw-insn"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout).into_owned();
    let body: Vec<_> = text
        .lines()
        .skip_while(|line| !line.contains("<local_then_tail>:"))
        .skip(1)
        .take_while(|line| !line.is_empty())
        .collect();
    let last = body.iter().rev().find(|line| line.contains(":\t")).expect("an instruction");
    assert!(last.contains("jmp"), "the last instruction jumps to finish:\n{text}");
    assert!(!body.iter().any(|line| line.contains("ret")), "no return after the call:\n{text}");
}
