//! A block ending in a branch to one block and a jump to the shared return
//! (`jne L; jmp ret`) refused the whole wrap: jpeg_single's `getbit` pushed
//! `rax` at its entry and popped it on every call (11 instructions on the hot
//! path, the pin's 10), though the call it guards is on a cold path. The
//! epilogue goes before the jump, so the branch's other path leaves without it.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn test_a_branch_then_a_jump_to_the_return_keeps_the_wrap() {
    let dir = scratch::dir("branchthenjump");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ll/x86_shrink_wrap_branch_then_jump.ll");
    let done =
        Command::new(tools::llc()).args(["-O2", "-S", "-o"]).arg(dir.join("d.s")).arg(&fixture).output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let asm = std::fs::read_to_string(dir.join("d.s")).unwrap();
    let hot = asm.split("getbit proc near").nth(1).and_then(|rest| rest.split("ret").next()).unwrap();
    assert!(!hot.contains("push"), "the frame is set up on the hot path:\n{asm}");
    assert!(asm.contains("push rax"), "the cold path no longer sets up the frame:\n{asm}");
}
