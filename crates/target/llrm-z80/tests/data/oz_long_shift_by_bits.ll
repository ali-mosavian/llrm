target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
; ModuleID = 'tests/run/c/long_shift_by_bits.c'
source_filename = "tests/run/c/long_shift_by_bits.c"
target triple = "msp430"

@main.v = internal constant [6 x i32] [i32 305419896, i32 -1698898192, i32 -2147483647, i32 -1, i32 1, i32 252641535], align 2
@main.w = internal constant [4 x i64] [i64 1311768467463790320, i64 -9223372036854775807, i64 -1, i64 71777214530522895], align 2

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l1(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 1
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r1(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 1
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l2(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 2
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r2(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 2
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l3(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 3
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r3(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 3
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l4(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 4
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r4(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 4
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l5(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 5
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r5(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 5
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l6(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 6
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r6(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 6
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l7(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 7
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r7(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 7
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l8(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 8
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r8(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 8
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l9(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 9
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r9(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 9
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l10(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 10
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r10(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 10
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l11(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 11
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r11(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 11
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l12(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 12
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r12(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 12
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l13(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 13
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r13(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 13
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l14(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 14
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r14(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 14
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l15(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 15
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r15(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 15
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l16(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 16
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r16(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 16
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l17(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 17
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r17(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 17
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l18(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 18
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r18(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 18
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l19(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 19
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r19(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 19
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l20(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 20
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r20(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 20
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l21(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 21
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r21(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 21
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l22(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 22
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r22(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 22
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l23(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 23
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r23(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 23
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l24(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 24
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r24(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 24
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l25(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 25
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r25(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 25
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l26(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 26
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r26(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 26
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l27(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 27
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r27(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 27
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l28(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 28
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r28(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 28
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l29(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 29
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r29(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 29
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l30(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 30
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r30(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 30
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @l31(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = shl i32 %3, 31
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i32 @r31(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  %3 = load i32, ptr %2, align 2, !tbaa !7
  %4 = lshr i32 %3, 31
  ret i32 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i64 @L1(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = shl i64 %3, 1
  ret i64 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i64 @R1(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = lshr i64 %3, 1
  ret i64 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i64 @L2(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = shl i64 %3, 2
  ret i64 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i64 @R2(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = lshr i64 %3, 2
  ret i64 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i64 @L3(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = shl i64 %3, 3
  ret i64 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i64 @R3(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = lshr i64 %3, 3
  ret i64 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i64 @L4(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = shl i64 %3, 4
  ret i64 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i64 @R4(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = lshr i64 %3, 4
  ret i64 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i64 @L5(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = shl i64 %3, 5
  ret i64 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i64 @R5(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = lshr i64 %3, 5
  ret i64 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i64 @L6(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = shl i64 %3, 6
  ret i64 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i64 @R6(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = lshr i64 %3, 6
  ret i64 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i64 @L7(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = shl i64 %3, 7
  ret i64 %4
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i64 @R7(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = lshr i64 %3, 7
  ret i64 %4
}

; Function Attrs: minsize nounwind optsize
define dso_local i16 @main() #1 {
  %1 = alloca i16, align 2
  %2 = alloca i16, align 2
  %3 = alloca i32, align 2
  %4 = alloca i16, align 2
  %5 = alloca i64, align 2
  store i16 0, ptr %1, align 2
  call void @llvm.lifetime.start.p0(ptr %2) #4
  store i16 0, ptr %2, align 2, !tbaa !11
  br label %6

6:                                                ; preds = %138, %0
  %7 = load i16, ptr %2, align 2, !tbaa !11
  %8 = icmp ult i16 %7, 6
  br i1 %8, label %10, label %9

9:                                                ; preds = %6
  call void @llvm.lifetime.end.p0(ptr %2) #4
  br label %141

10:                                               ; preds = %6
  call void @llvm.lifetime.start.p0(ptr %3) #4
  %11 = load i16, ptr %2, align 2, !tbaa !11
  %12 = getelementptr inbounds nuw [6 x i32], ptr @main.v, i16 0, i16 %11
  %13 = load i32, ptr %12, align 2, !tbaa !7
  store i32 %13, ptr %3, align 2, !tbaa !7
  %14 = load i32, ptr %3, align 2, !tbaa !7
  %15 = call i32 @l1(i32 noundef %14) #5
  call void @report(i32 noundef %15) #5
  %16 = load i32, ptr %3, align 2, !tbaa !7
  %17 = call i32 @r1(i32 noundef %16) #5
  call void @report(i32 noundef %17) #5
  %18 = load i32, ptr %3, align 2, !tbaa !7
  %19 = call i32 @l2(i32 noundef %18) #5
  call void @report(i32 noundef %19) #5
  %20 = load i32, ptr %3, align 2, !tbaa !7
  %21 = call i32 @r2(i32 noundef %20) #5
  call void @report(i32 noundef %21) #5
  %22 = load i32, ptr %3, align 2, !tbaa !7
  %23 = call i32 @l3(i32 noundef %22) #5
  call void @report(i32 noundef %23) #5
  %24 = load i32, ptr %3, align 2, !tbaa !7
  %25 = call i32 @r3(i32 noundef %24) #5
  call void @report(i32 noundef %25) #5
  %26 = load i32, ptr %3, align 2, !tbaa !7
  %27 = call i32 @l4(i32 noundef %26) #5
  call void @report(i32 noundef %27) #5
  %28 = load i32, ptr %3, align 2, !tbaa !7
  %29 = call i32 @r4(i32 noundef %28) #5
  call void @report(i32 noundef %29) #5
  %30 = load i32, ptr %3, align 2, !tbaa !7
  %31 = call i32 @l5(i32 noundef %30) #5
  call void @report(i32 noundef %31) #5
  %32 = load i32, ptr %3, align 2, !tbaa !7
  %33 = call i32 @r5(i32 noundef %32) #5
  call void @report(i32 noundef %33) #5
  %34 = load i32, ptr %3, align 2, !tbaa !7
  %35 = call i32 @l6(i32 noundef %34) #5
  call void @report(i32 noundef %35) #5
  %36 = load i32, ptr %3, align 2, !tbaa !7
  %37 = call i32 @r6(i32 noundef %36) #5
  call void @report(i32 noundef %37) #5
  %38 = load i32, ptr %3, align 2, !tbaa !7
  %39 = call i32 @l7(i32 noundef %38) #5
  call void @report(i32 noundef %39) #5
  %40 = load i32, ptr %3, align 2, !tbaa !7
  %41 = call i32 @r7(i32 noundef %40) #5
  call void @report(i32 noundef %41) #5
  %42 = load i32, ptr %3, align 2, !tbaa !7
  %43 = call i32 @l8(i32 noundef %42) #5
  call void @report(i32 noundef %43) #5
  %44 = load i32, ptr %3, align 2, !tbaa !7
  %45 = call i32 @r8(i32 noundef %44) #5
  call void @report(i32 noundef %45) #5
  %46 = load i32, ptr %3, align 2, !tbaa !7
  %47 = call i32 @l9(i32 noundef %46) #5
  call void @report(i32 noundef %47) #5
  %48 = load i32, ptr %3, align 2, !tbaa !7
  %49 = call i32 @r9(i32 noundef %48) #5
  call void @report(i32 noundef %49) #5
  %50 = load i32, ptr %3, align 2, !tbaa !7
  %51 = call i32 @l10(i32 noundef %50) #5
  call void @report(i32 noundef %51) #5
  %52 = load i32, ptr %3, align 2, !tbaa !7
  %53 = call i32 @r10(i32 noundef %52) #5
  call void @report(i32 noundef %53) #5
  %54 = load i32, ptr %3, align 2, !tbaa !7
  %55 = call i32 @l11(i32 noundef %54) #5
  call void @report(i32 noundef %55) #5
  %56 = load i32, ptr %3, align 2, !tbaa !7
  %57 = call i32 @r11(i32 noundef %56) #5
  call void @report(i32 noundef %57) #5
  %58 = load i32, ptr %3, align 2, !tbaa !7
  %59 = call i32 @l12(i32 noundef %58) #5
  call void @report(i32 noundef %59) #5
  %60 = load i32, ptr %3, align 2, !tbaa !7
  %61 = call i32 @r12(i32 noundef %60) #5
  call void @report(i32 noundef %61) #5
  %62 = load i32, ptr %3, align 2, !tbaa !7
  %63 = call i32 @l13(i32 noundef %62) #5
  call void @report(i32 noundef %63) #5
  %64 = load i32, ptr %3, align 2, !tbaa !7
  %65 = call i32 @r13(i32 noundef %64) #5
  call void @report(i32 noundef %65) #5
  %66 = load i32, ptr %3, align 2, !tbaa !7
  %67 = call i32 @l14(i32 noundef %66) #5
  call void @report(i32 noundef %67) #5
  %68 = load i32, ptr %3, align 2, !tbaa !7
  %69 = call i32 @r14(i32 noundef %68) #5
  call void @report(i32 noundef %69) #5
  %70 = load i32, ptr %3, align 2, !tbaa !7
  %71 = call i32 @l15(i32 noundef %70) #5
  call void @report(i32 noundef %71) #5
  %72 = load i32, ptr %3, align 2, !tbaa !7
  %73 = call i32 @r15(i32 noundef %72) #5
  call void @report(i32 noundef %73) #5
  %74 = load i32, ptr %3, align 2, !tbaa !7
  %75 = call i32 @l16(i32 noundef %74) #5
  call void @report(i32 noundef %75) #5
  %76 = load i32, ptr %3, align 2, !tbaa !7
  %77 = call i32 @r16(i32 noundef %76) #5
  call void @report(i32 noundef %77) #5
  %78 = load i32, ptr %3, align 2, !tbaa !7
  %79 = call i32 @l17(i32 noundef %78) #5
  call void @report(i32 noundef %79) #5
  %80 = load i32, ptr %3, align 2, !tbaa !7
  %81 = call i32 @r17(i32 noundef %80) #5
  call void @report(i32 noundef %81) #5
  %82 = load i32, ptr %3, align 2, !tbaa !7
  %83 = call i32 @l18(i32 noundef %82) #5
  call void @report(i32 noundef %83) #5
  %84 = load i32, ptr %3, align 2, !tbaa !7
  %85 = call i32 @r18(i32 noundef %84) #5
  call void @report(i32 noundef %85) #5
  %86 = load i32, ptr %3, align 2, !tbaa !7
  %87 = call i32 @l19(i32 noundef %86) #5
  call void @report(i32 noundef %87) #5
  %88 = load i32, ptr %3, align 2, !tbaa !7
  %89 = call i32 @r19(i32 noundef %88) #5
  call void @report(i32 noundef %89) #5
  %90 = load i32, ptr %3, align 2, !tbaa !7
  %91 = call i32 @l20(i32 noundef %90) #5
  call void @report(i32 noundef %91) #5
  %92 = load i32, ptr %3, align 2, !tbaa !7
  %93 = call i32 @r20(i32 noundef %92) #5
  call void @report(i32 noundef %93) #5
  %94 = load i32, ptr %3, align 2, !tbaa !7
  %95 = call i32 @l21(i32 noundef %94) #5
  call void @report(i32 noundef %95) #5
  %96 = load i32, ptr %3, align 2, !tbaa !7
  %97 = call i32 @r21(i32 noundef %96) #5
  call void @report(i32 noundef %97) #5
  %98 = load i32, ptr %3, align 2, !tbaa !7
  %99 = call i32 @l22(i32 noundef %98) #5
  call void @report(i32 noundef %99) #5
  %100 = load i32, ptr %3, align 2, !tbaa !7
  %101 = call i32 @r22(i32 noundef %100) #5
  call void @report(i32 noundef %101) #5
  %102 = load i32, ptr %3, align 2, !tbaa !7
  %103 = call i32 @l23(i32 noundef %102) #5
  call void @report(i32 noundef %103) #5
  %104 = load i32, ptr %3, align 2, !tbaa !7
  %105 = call i32 @r23(i32 noundef %104) #5
  call void @report(i32 noundef %105) #5
  %106 = load i32, ptr %3, align 2, !tbaa !7
  %107 = call i32 @l24(i32 noundef %106) #5
  call void @report(i32 noundef %107) #5
  %108 = load i32, ptr %3, align 2, !tbaa !7
  %109 = call i32 @r24(i32 noundef %108) #5
  call void @report(i32 noundef %109) #5
  %110 = load i32, ptr %3, align 2, !tbaa !7
  %111 = call i32 @l25(i32 noundef %110) #5
  call void @report(i32 noundef %111) #5
  %112 = load i32, ptr %3, align 2, !tbaa !7
  %113 = call i32 @r25(i32 noundef %112) #5
  call void @report(i32 noundef %113) #5
  %114 = load i32, ptr %3, align 2, !tbaa !7
  %115 = call i32 @l26(i32 noundef %114) #5
  call void @report(i32 noundef %115) #5
  %116 = load i32, ptr %3, align 2, !tbaa !7
  %117 = call i32 @r26(i32 noundef %116) #5
  call void @report(i32 noundef %117) #5
  %118 = load i32, ptr %3, align 2, !tbaa !7
  %119 = call i32 @l27(i32 noundef %118) #5
  call void @report(i32 noundef %119) #5
  %120 = load i32, ptr %3, align 2, !tbaa !7
  %121 = call i32 @r27(i32 noundef %120) #5
  call void @report(i32 noundef %121) #5
  %122 = load i32, ptr %3, align 2, !tbaa !7
  %123 = call i32 @l28(i32 noundef %122) #5
  call void @report(i32 noundef %123) #5
  %124 = load i32, ptr %3, align 2, !tbaa !7
  %125 = call i32 @r28(i32 noundef %124) #5
  call void @report(i32 noundef %125) #5
  %126 = load i32, ptr %3, align 2, !tbaa !7
  %127 = call i32 @l29(i32 noundef %126) #5
  call void @report(i32 noundef %127) #5
  %128 = load i32, ptr %3, align 2, !tbaa !7
  %129 = call i32 @r29(i32 noundef %128) #5
  call void @report(i32 noundef %129) #5
  %130 = load i32, ptr %3, align 2, !tbaa !7
  %131 = call i32 @l30(i32 noundef %130) #5
  call void @report(i32 noundef %131) #5
  %132 = load i32, ptr %3, align 2, !tbaa !7
  %133 = call i32 @r30(i32 noundef %132) #5
  call void @report(i32 noundef %133) #5
  %134 = load i32, ptr %3, align 2, !tbaa !7
  %135 = call i32 @l31(i32 noundef %134) #5
  call void @report(i32 noundef %135) #5
  %136 = load i32, ptr %3, align 2, !tbaa !7
  %137 = call i32 @r31(i32 noundef %136) #5
  call void @report(i32 noundef %137) #5
  call void @llvm.lifetime.end.p0(ptr %3) #4
  br label %138

138:                                              ; preds = %10
  %139 = load i16, ptr %2, align 2, !tbaa !11
  %140 = add i16 %139, 1
  store i16 %140, ptr %2, align 2, !tbaa !11
  br label %6, !llvm.loop !12

141:                                              ; preds = %9
  call void @llvm.lifetime.start.p0(ptr %4) #4
  store i16 0, ptr %4, align 2, !tbaa !11
  br label %142

142:                                              ; preds = %178, %141
  %143 = load i16, ptr %4, align 2, !tbaa !11
  %144 = icmp ult i16 %143, 4
  br i1 %144, label %146, label %145

145:                                              ; preds = %142
  call void @llvm.lifetime.end.p0(ptr %4) #4
  br label %181

146:                                              ; preds = %142
  call void @llvm.lifetime.start.p0(ptr %5) #4
  %147 = load i16, ptr %4, align 2, !tbaa !11
  %148 = getelementptr inbounds nuw [4 x i64], ptr @main.w, i16 0, i16 %147
  %149 = load i64, ptr %148, align 2, !tbaa !9
  store i64 %149, ptr %5, align 2, !tbaa !9
  %150 = load i64, ptr %5, align 2, !tbaa !9
  %151 = call i64 @L1(i64 noundef %150) #5
  call void @put64(i64 noundef %151) #5
  %152 = load i64, ptr %5, align 2, !tbaa !9
  %153 = call i64 @R1(i64 noundef %152) #5
  call void @put64(i64 noundef %153) #5
  %154 = load i64, ptr %5, align 2, !tbaa !9
  %155 = call i64 @L2(i64 noundef %154) #5
  call void @put64(i64 noundef %155) #5
  %156 = load i64, ptr %5, align 2, !tbaa !9
  %157 = call i64 @R2(i64 noundef %156) #5
  call void @put64(i64 noundef %157) #5
  %158 = load i64, ptr %5, align 2, !tbaa !9
  %159 = call i64 @L3(i64 noundef %158) #5
  call void @put64(i64 noundef %159) #5
  %160 = load i64, ptr %5, align 2, !tbaa !9
  %161 = call i64 @R3(i64 noundef %160) #5
  call void @put64(i64 noundef %161) #5
  %162 = load i64, ptr %5, align 2, !tbaa !9
  %163 = call i64 @L4(i64 noundef %162) #5
  call void @put64(i64 noundef %163) #5
  %164 = load i64, ptr %5, align 2, !tbaa !9
  %165 = call i64 @R4(i64 noundef %164) #5
  call void @put64(i64 noundef %165) #5
  %166 = load i64, ptr %5, align 2, !tbaa !9
  %167 = call i64 @L5(i64 noundef %166) #5
  call void @put64(i64 noundef %167) #5
  %168 = load i64, ptr %5, align 2, !tbaa !9
  %169 = call i64 @R5(i64 noundef %168) #5
  call void @put64(i64 noundef %169) #5
  %170 = load i64, ptr %5, align 2, !tbaa !9
  %171 = call i64 @L6(i64 noundef %170) #5
  call void @put64(i64 noundef %171) #5
  %172 = load i64, ptr %5, align 2, !tbaa !9
  %173 = call i64 @R6(i64 noundef %172) #5
  call void @put64(i64 noundef %173) #5
  %174 = load i64, ptr %5, align 2, !tbaa !9
  %175 = call i64 @L7(i64 noundef %174) #5
  call void @put64(i64 noundef %175) #5
  %176 = load i64, ptr %5, align 2, !tbaa !9
  %177 = call i64 @R7(i64 noundef %176) #5
  call void @put64(i64 noundef %177) #5
  call void @llvm.lifetime.end.p0(ptr %5) #4
  br label %178

178:                                              ; preds = %146
  %179 = load i16, ptr %4, align 2, !tbaa !11
  %180 = add i16 %179, 1
  store i16 %180, ptr %4, align 2, !tbaa !11
  br label %142, !llvm.loop !14

181:                                              ; preds = %145
  ret i16 0
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #2

; Function Attrs: minsize optsize
declare dso_local void @report(i32 noundef) #3

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #2

; Function Attrs: minsize nounwind optsize
define internal void @put64(i64 noundef %0) #1 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !9
  %3 = load i64, ptr %2, align 2, !tbaa !9
  %4 = trunc i64 %3 to i32
  call void @report(i32 noundef %4) #5
  %5 = load i64, ptr %2, align 2, !tbaa !9
  %6 = lshr i64 %5, 32
  %7 = trunc i64 %6 to i32
  call void @report(i32 noundef %7) #5
  ret void
}

attributes #0 = { minsize noinline nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #1 = { minsize nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #2 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #3 = { minsize optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #4 = { nounwind }
attributes #5 = { minsize optsize }

!llvm.module.flags = !{!0}
!llvm.ident = !{!1}
!llvm.errno.tbaa = !{!2}

!0 = !{i32 1, !"wchar_size", i32 2}
!1 = !{!"clang version 24.0.0git (https://github.com/llvm/llvm-project.git d1106deb71cc81016406a1917d0508d2df296266)"}
!2 = !{!3, !4, i64 0}
!3 = !{!"__libc_errno", !4, i64 0}
!4 = !{!"int", !5, i64 0}
!5 = !{!"omnipotent char", !6, i64 0}
!6 = !{!"Simple C/C++ TBAA"}
!7 = !{!8, !8, i64 0}
!8 = !{!"long", !5, i64 0}
!9 = !{!10, !10, i64 0}
!10 = !{!"long long", !5, i64 0}
!11 = !{!4, !4, i64 0}
!12 = distinct !{!12, !13}
!13 = !{!"llvm.loop.mustprogress"}
!14 = distinct !{!14, !13}
