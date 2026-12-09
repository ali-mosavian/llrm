//! Paths that leave a shrink-wrapped frame into the shared early return took
//! the frame and registers back each at its own end (`add rsp; pop; pop;
//! jmp ret`, once per path): QB `decl_sametype` m64 -Os had seven copies and
//! was 105 B over clang, which has one. The pin's `tryToSplitRestore` makes
//! one block they all go through. The fixture is the function reduced from it.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn test_late_exits_into_the_shared_return_share_one_restore() {
    let dir = scratch::dir("splitrestore");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let llc = tools::llc();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ll/x86_shrink_wrap_split_restore.ll");
    let done = Command::new(llc)
        .args(["-Os", "-relocation-model=pic", "-S", "-o"])
        .arg(dir.join("d.s"))
        .arg(&fixture)
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let asm = std::fs::read_to_string(dir.join("d.s")).unwrap();

    // Premise: the frame is wrapped, with at least three exits to take back.
    let exits = asm.lines().filter(|l| l.trim() == "jmp L0_2").count();
    let copies = asm.lines().filter(|l| l.trim() == "pop r14").count();
    assert!(asm.contains("push r14") && copies >= 1, "the fixture is no longer wrapped:\n{asm}");
    assert!(copies <= 2, "{copies} copies of the restore, {exits} exits jumping to the return:\n{asm}");
}

/// One exit fell into the shared return after taking its pieces back and
/// another branched to it: each carried its own `add rsp; pop..; pop rbp` (QB
/// `arry_kill_recs` -Os, 62 duplicate pop runs against the pin's 55). The pin's
/// one split block serves both; the branch goes to the start of the epilogue
/// the other exit falls through.
#[test]
fn test_an_exit_that_falls_in_and_one_that_branches_share_one_restore() {
    let dir = scratch::dir("splitrestore_fall");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ll/x86_shrink_wrap_fall_and_jump_restore.ll");
    let done = Command::new(tools::llc())
        .args(["-Os", "-relocation-model=pic", "-S", "-o"])
        .arg(dir.join("d.s"))
        .arg(&fixture)
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let asm = std::fs::read_to_string(dir.join("d.s")).unwrap();
    let copies = asm.lines().filter(|l| l.trim() == "pop r14").count();
    assert!(asm.contains("push r14"), "the fixture is no longer wrapped:\n{asm}");
    assert_eq!(copies, 1, "{copies} copies of the restore:\n{asm}");
}
