//! x86-64: a loop holding `select <16 x i1>, <16 x i8>` was "not computed" to
//! the unroller (`no cost for "select"`, `cannot unroll: loop size not
//! computed`) and kept its branch, where the pin's size test (38 < 300) unrolls
//! the four trips completely: the loop is gone.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

const IR: &str =
    "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
target triple = \"x86_64-unknown-linux-gnu\"
define void @f(ptr noalias %p, ptr noalias %q) {
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %n, %loop ]
  %gq = getelementptr i8, ptr %q, i64 %i
  %gp = getelementptr i8, ptr %p, i64 %i
  %vq = load <16 x i8>, ptr %gq, align 1
  %vp = load <16 x i8>, ptr %gp, align 1
  %c = icmp eq <16 x i8> %vq, splat (i8 5)
  %s = select <16 x i1> %c, <16 x i8> splat (i8 7), <16 x i8> %vp
  store <16 x i8> %s, ptr %gp, align 1
  %n = add nuw nsw i64 %i, 16
  %e = icmp eq i64 %n, 64
  br i1 %e, label %exit, label %loop
exit:
  ret void
}
";

#[test]
fn a_loop_holding_a_byte_vector_select_is_unrolled_completely() {
    let dir = scratch::dir("vector-select-unroll");
    let (source, asm) = (dir.join("f.ll"), dir.join("f.s"));
    std::fs::write(&source, IR).unwrap();
    let run = Command::new(tools::llc()).args(["-O3", "-m64", "-S", "-o"]).arg(&asm).arg(&source).output().unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    let branches = text.lines().filter(|line| line.trim_start().starts_with('j')).count();
    assert_eq!(branches, 0, "the loop kept its branch:\n{text}");
}
