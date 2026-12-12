//! memfuncs_runtime -O2 ran 102,250,895 instructions against the pin's
//! 14,379,394: its byte-compare loop (`got[i] != want[i]` leaves the loop)
//! stayed scalar. arm64 left `Tti::vectorizes_early_exit` off, and -O2's
//! very-cheap vectorizer refused every loop whose trip count is unknown.

use std::process::Command;

const IR: &str = r#"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

@got = external global [70100 x i8]
@want = external global [70100 x i8]

define i64 @same() {
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %next, %latch ]
  %a = getelementptr inbounds i8, ptr @got, i64 %i
  %b = getelementptr inbounds i8, ptr @want, i64 %i
  %x = load i8, ptr %a
  %y = load i8, ptr %b
  %eq = icmp eq i8 %x, %y
  br i1 %eq, label %latch, label %differ
latch:
  %next = add nuw nsw i64 %i, 1
  %done = icmp eq i64 %next, 70100
  br i1 %done, label %same, label %loop
differ:
  ret i64 0
same:
  ret i64 1
}
"#;

fn assembly(level: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(&input, IR).unwrap();
    let said = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", level, "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    std::fs::read_to_string(&output).unwrap()
}

#[test]
fn a_compare_loop_with_an_early_exit_runs_in_vectors_at_o2() {
    let asm = assembly("-O2");
    assert!(asm.contains("cmeq"), "the loop stayed scalar:\n{asm}");
}

#[test]
fn a_compare_loop_with_an_early_exit_runs_in_vectors_at_o3() {
    let asm = assembly("-O3");
    assert!(asm.contains("cmeq"), "the loop stayed scalar:\n{asm}");
}
