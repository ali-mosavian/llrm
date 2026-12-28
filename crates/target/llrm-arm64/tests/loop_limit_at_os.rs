//! The limit IndVarSimplify gives a counted loop at -Os.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

/// `for (i = 0; i < n; ++i) sum += p[i];`. With one operation to spend at size
/// and `smax(%n, 0)` priced as a compare and a select, the loop kept `i < n`:
/// two more instructions (44 B for 36). It is one `bic`.
#[test]
fn a_loop_counts_down_from_a_limit_clamped_at_zero_at_os() {
    let ir = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
         target triple = \"aarch64-unknown-linux-gnu\"\n\
         define i32 @sum(ptr %p, i32 %n) optsize {\n\
         entry:\n  br label %loop\n\
         loop:\n  %i = phi i32 [ 0, %entry ], [ %next, %body ]\n  %s = phi i32 [ 0, %entry ], [ %t, %body ]\n  \
         %c = icmp slt i32 %i, %n\n  br i1 %c, label %body, label %done\n\
         body:\n  %x = sext i32 %i to i64\n  %at = getelementptr inbounds i16, ptr %p, i64 %x\n  \
         %v = load i16, ptr %at, align 2\n  %w = sext i16 %v to i32\n  %t = add nsw i32 %s, %w\n  \
         %next = add nsw i32 %i, 1\n  br label %loop\n\
         done:\n  ret i32 %s\n}\n";
    let asm = driver::assembly(ir, Platform::Linux, Level::Os).expect("lowers");
    let count = asm.lines().filter(|line| line.starts_with('\t') && !line.starts_with("\t.")).count();
    assert!(asm.contains("bic"), "{asm}");
    assert_eq!(count, 9, "{asm}");
}
