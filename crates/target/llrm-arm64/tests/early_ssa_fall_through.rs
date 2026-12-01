//! A block that ran into the next one (no jump: the selector leaves none
//! there) kept its place when early tail duplication bypassed the one-jump
//! block it ran into, so the way back from LIR laid it before another block:
//! the loop's last block fell off the end of the function, and QB's compiler
//! (`comp_try`, arm64 -O1) rejected `for` in 13 of the 14 bench programs.
//! The way back now jumps to a fall-through successor that is no longer next.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

const IR: &str = r#"target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

define void @run(ptr %0, i8 %1) {
  br label %3

3:
  store i8 0, ptr null, align 1
  br label %4

4:
  store i8 0, ptr %0, align 1
  switch i8 %1, label %7 [
    i8 1, label %5
    i8 0, label %6
  ]

5:
  br label %8

6:
  br label %8

7:
  store i32 0, ptr null, align 4
  br label %8

8:
  %cond = phi i1 [ false, %5 ], [ true, %6 ], [ false, %7 ]
  br i1 %cond, label %9, label %4, !llvm.loop !0

9:
  br label %3, !llvm.loop !2
}

!0 = distinct !{!0, !1}
!1 = !{!"llvm.loop.unroll.disable"}
!2 = distinct !{!2, !1}
"#;

#[test]
fn a_block_whose_fall_through_moved_jumps_to_it() {
    let asm = driver::assembly(IR, Platform::Linux, Level::O1).expect("lowers");
    let last = asm
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('.') && !line.ends_with(':'))
        .last();
    // Every path through a function that never returns loops: its last
    // instruction is a jump, never a conditional branch that falls out.
    assert!(
        last.is_some_and(|line| line.starts_with("b ") || line.starts_with("b\t")),
        "the code falls off the end:\n{asm}"
    );
}
