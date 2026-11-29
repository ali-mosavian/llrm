//! The emitter defines a phi's constant in the register its copy names
//! (`InstrEmitter::CreateVirtualRegisters`), as the pin's `ConstantsOut` gives
//! each edge's constant a register of its own, so MachineSink can move it onto
//! the edge. Done for every value it defined an exported register in place of
//! a local one, and the prepass hoists and shares an address only through its
//! local definition: the pages of `got` were made again in the loops
//! (memfuncs_runtime arm64 O2 +504 instructions, 13 `adrp` here against 11).

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

const IR: &str = r#"target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"
@want = external global [70100 x i8]
@got = external global [70100 x i8]
define i32 @main(ptr %0) {
  br label %2
2:                                                ; preds = %16, %1
  %3 = load i64, ptr %0, align 8
  br label %4
4:                                                ; preds = %13, %2
  %.014 = phi i32 [ 0, %2 ], [ %14, %13 ]
  %5 = icmp slt i32 %.014, 2
  br i1 %5, label %6, label %15
6:                                                ; preds = %8, %4
  %.016 = phi i64 [ %12, %8 ], [ 0, %4 ]
  %7 = icmp ult i64 %.016, 2
  br i1 %7, label %8, label %13
8:                                                ; preds = %6
  call void @pattern()
  %.not = icmp eq i32 %.014, 0
  %9 = or i64 %.016, 8
  %10 = select i1 %.not, i64 0, i64 %9
  %11 = getelementptr i8, ptr @want, i64 %10
  call void @reference_move(ptr %11, ptr @want, i64 %3)
  %12 = add i64 %.016, 1
  br label %6
13:                                               ; preds = %6
  %14 = add i32 %.014, 1
  br label %4
15:                                               ; preds = %4
  call void @pattern()
  br label %16
16:                                               ; preds = %20, %15
  %.1 = phi i64 [ 0, %15 ], [ %21, %20 ]
  %17 = icmp ult i64 %.1, 4
  br i1 %17, label %18, label %2
18:                                               ; preds = %18, %16
  %.0 = phi i64 [ 0, %16 ], [ 1, %18 ]
  %19 = icmp ult i64 %.0, %3
  br i1 %19, label %18, label %20
20:                                               ; preds = %18
  call void @pattern()
  %21 = add i64 %.1, 1
  br label %16
}
define void @pattern() {
  br label %1
1:                                                ; preds = %3, %0
  %.0 = phi i64 [ 0, %0 ], [ %7, %3 ]
  %2 = icmp ult i64 %.0, 70100
  br i1 %2, label %3, label %8
3:                                                ; preds = %1
  %4 = trunc i64 %.0 to i8
  %5 = mul i8 %4, 13
  %6 = getelementptr i8, ptr @got, i64 %.0
  store i8 %5, ptr %6, align 1
  %7 = add i64 %.0, 1
  br label %1
8:                                                ; preds = %1
  ret void
}
define void @reference_move(ptr %0, ptr %1, i64 %2) {
  store i64 0, ptr null, align 8
  br label %4
4:                                                ; preds = %5, %3
  %.0 = phi i64 [ %2, %3 ], [ %6, %5 ]
  %.not = icmp eq i64 %.0, 0
  br i1 %.not, label %10, label %5
5:                                                ; preds = %4
  %6 = add i64 %.0, -1
  %7 = getelementptr i8, ptr %1, i64 %6
  %8 = load i8, ptr %7, align 1
  %9 = getelementptr i8, ptr %0, i64 %6
  store i8 %8, ptr %9, align 1
  br label %4
10:                                               ; preds = %4
  ret void
}
uselistorder ptr @pattern, { 2, 1, 0 }
"#;

#[test]
fn an_address_copied_to_another_block_keeps_its_page_hoisted() {
    let asm = driver::assembly(IR, Platform::Linux, Level::O2).expect("lowers");
    let pages = asm.lines().filter(|line| line.trim_start().starts_with("adrp")).count();
    assert!(pages <= 11, "{pages} adrp:\n{asm}");
}
