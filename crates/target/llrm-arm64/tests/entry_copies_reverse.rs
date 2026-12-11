//! The entry block copies the live-in argument registers last argument first,
//! as the pin's `MachineRegisterInfo::EmitLiveInCopies` does (each copy is
//! built at the block's start, so the registration order is reversed). In
//! forward order a call that shifts its arguments parked two of them in
//! scratch registers (`f(a,b,c,d) = probe(a,"x",b,c,d)`: 8 instructions, 6 now;
//! QB `dbug_eval` and `dbug_exec` +4 B each).

use std::process::Command;

const IR: &str =
    "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"
target triple = \"aarch64-unknown-linux-gnu\"
@s = private constant [2 x i8] c\"x\\00\"
declare void @probe(i64, ptr, i64, i64, i64)
define void @f(i64 %a, i64 %b, i64 %c, i64 %d) optsize {
  tail call void @probe(i64 %a, ptr @s, i64 %b, i64 %c, i64 %d)
  ret void
}
";

fn llc(
    args: &[&str],
    dump: bool,
) -> String {
    let scratch = tempfile::tempdir().unwrap();
    let source = scratch.path().join("f.ll");
    std::fs::write(&source, IR).unwrap();
    let mut run = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"));
    if dump {
        run.env("ISEL_DUMP", "1");
    }
    let done = run.args(args).arg(source.to_str().unwrap()).output().expect("the driver runs");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8_lossy(if dump { &done.stderr } else { &done.stdout }).into_owned()
}

#[test]
fn the_entry_copies_read_the_last_argument_register_first() {
    let dump = llc(&["-Os", "-o", "/dev/null"], true);
    let selected = dump.split("=== ").find(|stage| stage.starts_with("Select ")).expect("a selection dump");
    let reads: Vec<u32> = selected
        .lines()
        .filter(|line| line.contains("Copy {") && line.contains("src: Gpr(Gpr("))
        .filter_map(|line| line.split("src: Gpr(Gpr(").nth(1)?.split(')').next()?.parse().ok())
        .take(4)
        .collect();
    assert_eq!(reads, [3, 2, 1, 0], "entry copies not last argument first:\n{selected}");
}

#[test]
fn a_shifted_tail_call_needs_no_scratch_register() {
    let dump = llc(&["-Os", "-o", "/dev/null"], true);
    let allocated =
        dump.split("=== ").find(|stage| stage.starts_with("RegAlloc ")).expect("a register allocation dump");
    let copies = allocated.lines().filter(|line| line.contains("Copy {")).count();
    assert_eq!(copies, 3, "three shifts x3->x4, x2->x3, x1->x2, no copy through x9 or x10:\n{allocated}");
}
