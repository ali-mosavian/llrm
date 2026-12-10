//! `COPY $xzr` is a copy from a physical register, and `biasPhysReg` schedules
//! it first. The scheduler overwrote the model's answer with the pinned values
//! alone, so the zero fell behind the address: `stft_single` -O2 ran 0.8% more
//! instructions and `jpeg_fixed` -Os 3.5% more.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

#[test]
fn a_loop_counters_zero_comes_before_the_address() {
    let source = r#"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"
@g = internal global [256 x i8] zeroinitializer
declare i32 @llvm.bitreverse.i32(i32)
define ptr @f() {
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %next, %loop ]
  %t = trunc i64 %i to i32
  %r = call i32 @llvm.bitreverse.i32(i32 %t)
  %s = lshr i32 %r, 24
  %b = trunc i32 %s to i8
  %p = getelementptr inbounds [256 x i8], ptr @g, i64 0, i64 %i
  store i8 %b, ptr %p, align 1
  %next = add nuw nsw i64 %i, 1
  %done = icmp eq i64 %next, 256
  br i1 %done, label %out, label %loop
out:
  ret ptr @g
}
"#;
    let asm = driver::assembly(source, Platform::Linux, Level::O2).unwrap();
    let at =
        |what: &str| asm.lines().position(|line| line.contains(what)).unwrap_or_else(|| panic!("no {what}: {asm}"));
    assert!(at("xzr, xzr") < at("adrp"), "{asm}");
}
