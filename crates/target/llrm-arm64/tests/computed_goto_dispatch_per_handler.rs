//! An interpreter whose dispatch is also one of its own `indirectbr` targets
//! kept one shared dispatch at -O1: early taildup does not copy a block that is
//! its own successor, so the pc went through a copy and no `ldrb [x, #5]!`
//! formed (QB sng_math 1.159x the best). CodeGenPrepare now splits the
//! `indirectbr` target's edges as the pin, and every handler dispatches itself.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

const IR: &str = r#"target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

@ops = internal constant [4 x ptr] [ptr blockaddress(@run, %next), ptr blockaddress(@run, %two), ptr blockaddress(@run, %three), ptr blockaddress(@run, %done)]

define ptr @run(ptr %start) {
entry:
  br label %next

next:
  %pc = phi ptr [ %start, %entry ], [ %pc5, %next ], [ %pc2, %two ], [ %pc3, %three ]
  %op = load i8, ptr %pc, align 1
  %pc5 = getelementptr i8, ptr %pc, i64 5
  %idx = zext i8 %op to i64
  %slot = getelementptr [4 x ptr], ptr @ops, i64 0, i64 %idx
  %target = load ptr, ptr %slot, align 8
  indirectbr ptr %target, [label %next, label %two, label %three, label %done]

two:
  %pc2 = getelementptr i8, ptr %pc, i64 2
  br label %next

three:
  %pc3 = getelementptr i8, ptr %pc, i64 3
  br label %next

done:
  ret ptr %pc
}
"#;

#[test]
fn each_handler_of_a_self_dispatching_interpreter_dispatches_itself() {
    let asm = driver::assembly(IR, Platform::Linux, Level::O1).expect("lowers");
    let indirect = asm.lines().filter(|line| line.trim_start().starts_with("br x")).count();
    // The pin: entry, `next` and the two handlers each end in their own `br`.
    assert_eq!(indirect, 4, "{asm}");
}
