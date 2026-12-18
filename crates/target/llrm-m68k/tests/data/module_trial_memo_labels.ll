; ModuleID = 'tests/run/c/arg_registers_abi.c'
source_filename = "tests/run/c/arg_registers_abi.c"
target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-f80:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

%struct.pair = type { i32, i32 }
%struct.wide = type { [5 x i32] }

@through = dso_local global ptr @ext3, align 2
@through_static = dso_local global ptr @taken, align 2
@__const.main.p = private unnamed_addr constant %struct.pair { i32 40, i32 50 }, align 2
@__const.main.w = private unnamed_addr constant %struct.wide { [5 x i32] [i32 1, i32 2, i32 3, i32 4, i32 5] }, align 2

; Function Attrs: nounwind optsize
define dso_local i32 @ext3(i32 noundef %0, i32 noundef %1, i32 noundef %2) #0 {
  %4 = alloca i32, align 2
  %5 = alloca i32, align 2
  %6 = alloca i32, align 2
  store i32 %0, ptr %4, align 2, !tbaa !8
  store i32 %1, ptr %5, align 2, !tbaa !8
  store i32 %2, ptr %6, align 2, !tbaa !8
  %7 = load i32, ptr %4, align 2, !tbaa !8
  %8 = mul nsw i32 %7, 100
  %9 = load i32, ptr %5, align 2, !tbaa !8
  %10 = mul nsw i32 %9, 10
  %11 = add nsw i32 %8, %10
  %12 = load i32, ptr %6, align 2, !tbaa !8
  %13 = add nsw i32 %11, %12
  ret i32 %13
}

; Function Attrs: nounwind optsize
define internal i32 @taken(i32 noundef %0, i32 noundef %1, i32 noundef %2) #0 {
  %4 = alloca i32, align 2
  %5 = alloca i32, align 2
  %6 = alloca i32, align 2
  store i32 %0, ptr %4, align 2, !tbaa !8
  store i32 %1, ptr %5, align 2, !tbaa !8
  store i32 %2, ptr %6, align 2, !tbaa !8
  %7 = load i32, ptr %4, align 2, !tbaa !8
  %8 = mul nsw i32 %7, 7
  %9 = load i32, ptr %5, align 2, !tbaa !8
  %10 = mul nsw i32 %9, 5
  %11 = add nsw i32 %8, %10
  %12 = load i32, ptr %6, align 2, !tbaa !8
  %13 = mul nsw i32 %12, 3
  %14 = add nsw i32 %11, %13
  ret i32 %14
}

; Function Attrs: nounwind optsize
define dso_local i32 @main() #0 {
  %1 = alloca i32, align 2
  %2 = alloca i32, align 2
  %3 = alloca i32, align 2
  %4 = alloca %struct.pair, align 2
  %5 = alloca %struct.wide, align 2
  store i32 0, ptr %1, align 2
  store i32 12345, ptr %2, align 2, !tbaa !8
  store i32 678, ptr %3, align 2, !tbaa !8
  %6 = call i32 @f5(i32 noundef 1, i32 noundef 2, i16 noundef signext 3, i8 noundef signext 4, i32 noundef 5) #4
  call void @report(i32 noundef %6) #4
  %7 = load i32, ptr %2, align 2, !tbaa !8
  %8 = load i32, ptr %3, align 2, !tbaa !8
  %9 = call i32 @f5(i32 noundef %7, i32 noundef %8, i16 noundef signext -3, i8 noundef signext -4, i32 noundef 100000) #4
  call void @report(i32 noundef %9) #4
  %10 = call i32 @f6(i32 noundef 1, i32 noundef 2, i32 noundef 3, i32 noundef 4, i32 noundef 5, i32 noundef 6) #4
  call void @report(i32 noundef %10) #4
  %11 = load i32, ptr %2, align 2, !tbaa !8
  %12 = load i32, ptr %3, align 2, !tbaa !8
  %13 = call i32 @f6(i32 noundef %11, i32 noundef %12, i32 noundef 1000, i32 noundef 2000, i32 noundef 3000, i32 noundef 4000) #4
  call void @report(i32 noundef %13) #4
  %14 = call i32 @f7(i32 noundef 1000, i16 noundef signext 2, i32 noundef 30000, i16 noundef signext 4, i32 noundef 500000, i16 noundef signext 6, i32 noundef 70) #4
  call void @report(i32 noundef %14) #4
  %15 = call i32 @ext3(i32 noundef 1, i32 noundef 2, i32 noundef 3) #4
  call void @report(i32 noundef %15) #4
  %16 = load volatile ptr, ptr @through, align 2, !tbaa !10
  %17 = call i32 %16(i32 noundef 4, i32 noundef 5, i32 noundef 6) #4
  call void @report(i32 noundef %17) #4
  %18 = load volatile ptr, ptr @through_static, align 2, !tbaa !10
  %19 = call i32 %18(i32 noundef 7, i32 noundef 8, i32 noundef 9) #4
  call void @report(i32 noundef %19) #4
  %20 = call i32 @deep(i32 noundef 5, i32 noundef 1, i32 noundef 2, i32 noundef 3, i32 noundef 4, i32 noundef 5) #4
  call void @report(i32 noundef %20) #4
  call void @llvm.memcpy.p0.p0.i32(ptr align 2 %4, ptr align 2 @__const.main.p, i32 8, i1 false)
  call void @llvm.memcpy.p0.p0.i32(ptr align 2 %5, ptr align 2 @__const.main.w, i32 20, i1 false)
  %21 = call i32 @by_pair(ptr noundef byval(%struct.pair) align 2 %4, i32 noundef 6, i32 noundef 7) #4
  call void @report(i32 noundef %21) #4
  %22 = call i32 @by_wide(i32 noundef 100, ptr noundef byval(%struct.wide) align 2 %5, i32 noundef 200) #4
  call void @report(i32 noundef %22) #4
  %23 = call i32 (i16, ...) @sum_va(i16 noundef signext 5, i32 noundef 10, i32 noundef 20, i32 noundef 30, i32 noundef 40, i32 noundef 50) #4
  call void @report(i32 noundef %23) #4
  %24 = call i32 (i16, ...) @sum_va(i16 noundef signext 2, i32 noundef 1000000, i32 noundef 3) #4
  call void @report(i32 noundef %24) #4
  %25 = load i32, ptr %2, align 2, !tbaa !8
  %26 = load i32, ptr %3, align 2, !tbaa !8
  %27 = call i32 @keeps(i32 noundef %25, i32 noundef %26) #4
  call void @report(i32 noundef %27) #4
  ret i32 0
}

; Function Attrs: optsize
declare void @report(i32 noundef) #1

; Function Attrs: nounwind optsize
define internal i32 @f5(i32 noundef %0, i32 noundef %1, i16 noundef signext %2, i8 noundef signext %3, i32 noundef %4) #0 {
  %6 = alloca i32, align 2
  %7 = alloca i32, align 2
  %8 = alloca i16, align 2
  %9 = alloca i8, align 1
  %10 = alloca i32, align 2
  store i32 %0, ptr %6, align 2, !tbaa !8
  store i32 %1, ptr %7, align 2, !tbaa !8
  store i16 %2, ptr %8, align 2, !tbaa !12
  store i8 %3, ptr %9, align 1, !tbaa !14
  store i32 %4, ptr %10, align 2, !tbaa !8
  %11 = load i32, ptr %6, align 2, !tbaa !8
  %12 = mul nsw i32 %11, 3
  %13 = load i32, ptr %7, align 2, !tbaa !8
  %14 = mul nsw i32 %13, 5
  %15 = add nsw i32 %12, %14
  %16 = load i16, ptr %8, align 2, !tbaa !12
  %17 = sext i16 %16 to i32
  %18 = mul nsw i32 %17, 7
  %19 = add nsw i32 %15, %18
  %20 = load i8, ptr %9, align 1, !tbaa !14
  %21 = sext i8 %20 to i32
  %22 = mul nsw i32 %21, 11
  %23 = add nsw i32 %19, %22
  %24 = load i32, ptr %10, align 2, !tbaa !8
  %25 = mul nsw i32 %24, 13
  %26 = add nsw i32 %23, %25
  ret i32 %26
}

; Function Attrs: nounwind optsize
define internal i32 @f6(i32 noundef %0, i32 noundef %1, i32 noundef %2, i32 noundef %3, i32 noundef %4, i32 noundef %5) #0 {
  %7 = alloca i32, align 2
  %8 = alloca i32, align 2
  %9 = alloca i32, align 2
  %10 = alloca i32, align 2
  %11 = alloca i32, align 2
  %12 = alloca i32, align 2
  store i32 %0, ptr %7, align 2, !tbaa !8
  store i32 %1, ptr %8, align 2, !tbaa !8
  store i32 %2, ptr %9, align 2, !tbaa !8
  store i32 %3, ptr %10, align 2, !tbaa !8
  store i32 %4, ptr %11, align 2, !tbaa !8
  store i32 %5, ptr %12, align 2, !tbaa !8
  %13 = load i32, ptr %7, align 2, !tbaa !8
  %14 = load i32, ptr %8, align 2, !tbaa !8
  %15 = mul nsw i32 %14, 2
  %16 = add nsw i32 %13, %15
  %17 = load i32, ptr %9, align 2, !tbaa !8
  %18 = mul nsw i32 %17, 3
  %19 = add nsw i32 %16, %18
  %20 = load i32, ptr %10, align 2, !tbaa !8
  %21 = mul nsw i32 %20, 4
  %22 = add nsw i32 %19, %21
  %23 = load i32, ptr %11, align 2, !tbaa !8
  %24 = mul nsw i32 %23, 5
  %25 = add nsw i32 %22, %24
  %26 = load i32, ptr %12, align 2, !tbaa !8
  %27 = mul nsw i32 %26, 6
  %28 = add nsw i32 %25, %27
  ret i32 %28
}

; Function Attrs: nounwind optsize
define internal i32 @f7(i32 noundef %0, i16 noundef signext %1, i32 noundef %2, i16 noundef signext %3, i32 noundef %4, i16 noundef signext %5, i32 noundef %6) #0 {
  %8 = alloca i32, align 2
  %9 = alloca i16, align 2
  %10 = alloca i32, align 2
  %11 = alloca i16, align 2
  %12 = alloca i32, align 2
  %13 = alloca i16, align 2
  %14 = alloca i32, align 2
  store i32 %0, ptr %8, align 2, !tbaa !8
  store i16 %1, ptr %9, align 2, !tbaa !12
  store i32 %2, ptr %10, align 2, !tbaa !8
  store i16 %3, ptr %11, align 2, !tbaa !12
  store i32 %4, ptr %12, align 2, !tbaa !8
  store i16 %5, ptr %13, align 2, !tbaa !12
  store i32 %6, ptr %14, align 2, !tbaa !8
  %15 = load i32, ptr %8, align 2, !tbaa !8
  %16 = load i16, ptr %9, align 2, !tbaa !12
  %17 = sext i16 %16 to i32
  %18 = sub nsw i32 %15, %17
  %19 = load i32, ptr %10, align 2, !tbaa !8
  %20 = add nsw i32 %18, %19
  %21 = load i16, ptr %11, align 2, !tbaa !12
  %22 = sext i16 %21 to i32
  %23 = sub nsw i32 %20, %22
  %24 = load i32, ptr %12, align 2, !tbaa !8
  %25 = add nsw i32 %23, %24
  %26 = load i16, ptr %13, align 2, !tbaa !12
  %27 = sext i16 %26 to i32
  %28 = sub nsw i32 %25, %27
  %29 = load i32, ptr %14, align 2, !tbaa !8
  %30 = add nsw i32 %28, %29
  ret i32 %30
}

; Function Attrs: nounwind optsize
define internal i32 @deep(i32 noundef %0, i32 noundef %1, i32 noundef %2, i32 noundef %3, i32 noundef %4, i32 noundef %5) #0 {
  %7 = alloca i32, align 2
  %8 = alloca i32, align 2
  %9 = alloca i32, align 2
  %10 = alloca i32, align 2
  %11 = alloca i32, align 2
  %12 = alloca i32, align 2
  %13 = alloca i32, align 2
  store i32 %0, ptr %8, align 2, !tbaa !8
  store i32 %1, ptr %9, align 2, !tbaa !8
  store i32 %2, ptr %10, align 2, !tbaa !8
  store i32 %3, ptr %11, align 2, !tbaa !8
  store i32 %4, ptr %12, align 2, !tbaa !8
  store i32 %5, ptr %13, align 2, !tbaa !8
  %14 = load i32, ptr %8, align 2, !tbaa !8
  %15 = icmp eq i32 %14, 0
  br i1 %15, label %16, label %26

16:                                               ; preds = %6
  %17 = load i32, ptr %9, align 2, !tbaa !8
  %18 = load i32, ptr %10, align 2, !tbaa !8
  %19 = add nsw i32 %17, %18
  %20 = load i32, ptr %11, align 2, !tbaa !8
  %21 = add nsw i32 %19, %20
  %22 = load i32, ptr %12, align 2, !tbaa !8
  %23 = add nsw i32 %21, %22
  %24 = load i32, ptr %13, align 2, !tbaa !8
  %25 = add nsw i32 %23, %24
  store i32 %25, ptr %7, align 2
  br label %39

26:                                               ; preds = %6
  %27 = load i32, ptr %8, align 2, !tbaa !8
  %28 = sub nsw i32 %27, 1
  %29 = load i32, ptr %10, align 2, !tbaa !8
  %30 = load i32, ptr %11, align 2, !tbaa !8
  %31 = load i32, ptr %12, align 2, !tbaa !8
  %32 = load i32, ptr %13, align 2, !tbaa !8
  %33 = load i32, ptr %9, align 2, !tbaa !8
  %34 = load i32, ptr %8, align 2, !tbaa !8
  %35 = add nsw i32 %33, %34
  %36 = call i32 @deep(i32 noundef %28, i32 noundef %29, i32 noundef %30, i32 noundef %31, i32 noundef %32, i32 noundef %35) #4
  %37 = load i32, ptr %8, align 2, !tbaa !8
  %38 = add nsw i32 %36, %37
  store i32 %38, ptr %7, align 2
  br label %39

39:                                               ; preds = %26, %16
  %40 = load i32, ptr %7, align 2
  ret i32 %40
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i32(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i32, i1 immarg) #2

; Function Attrs: nounwind optsize
define internal i32 @by_pair(ptr noundef byval(%struct.pair) align 2 %0, i32 noundef %1, i32 noundef %2) #0 {
  %4 = alloca i32, align 2
  %5 = alloca i32, align 2
  store i32 %1, ptr %4, align 2, !tbaa !8
  store i32 %2, ptr %5, align 2, !tbaa !8
  %6 = getelementptr inbounds nuw %struct.pair, ptr %0, i32 0, i32 0
  %7 = load i32, ptr %6, align 2, !tbaa !15
  %8 = mul nsw i32 %7, 3
  %9 = getelementptr inbounds nuw %struct.pair, ptr %0, i32 0, i32 1
  %10 = load i32, ptr %9, align 2, !tbaa !17
  %11 = mul nsw i32 %10, 5
  %12 = add nsw i32 %8, %11
  %13 = load i32, ptr %4, align 2, !tbaa !8
  %14 = mul nsw i32 %13, 7
  %15 = add nsw i32 %12, %14
  %16 = load i32, ptr %5, align 2, !tbaa !8
  %17 = mul nsw i32 %16, 11
  %18 = add nsw i32 %15, %17
  ret i32 %18
}

; Function Attrs: nounwind optsize
define internal i32 @by_wide(i32 noundef %0, ptr noundef byval(%struct.wide) align 2 %1, i32 noundef %2) #0 {
  %4 = alloca i32, align 2
  %5 = alloca i32, align 2
  store i32 %0, ptr %4, align 2, !tbaa !8
  store i32 %2, ptr %5, align 2, !tbaa !8
  %6 = load i32, ptr %4, align 2, !tbaa !8
  %7 = getelementptr inbounds nuw %struct.wide, ptr %1, i32 0, i32 0
  %8 = getelementptr inbounds [5 x i32], ptr %7, i32 0, i32 0
  %9 = load i32, ptr %8, align 2, !tbaa !8
  %10 = add nsw i32 %6, %9
  %11 = getelementptr inbounds nuw %struct.wide, ptr %1, i32 0, i32 0
  %12 = getelementptr inbounds [5 x i32], ptr %11, i32 0, i32 1
  %13 = load i32, ptr %12, align 2, !tbaa !8
  %14 = mul nsw i32 %13, 2
  %15 = add nsw i32 %10, %14
  %16 = getelementptr inbounds nuw %struct.wide, ptr %1, i32 0, i32 0
  %17 = getelementptr inbounds [5 x i32], ptr %16, i32 0, i32 2
  %18 = load i32, ptr %17, align 2, !tbaa !8
  %19 = mul nsw i32 %18, 3
  %20 = add nsw i32 %15, %19
  %21 = getelementptr inbounds nuw %struct.wide, ptr %1, i32 0, i32 0
  %22 = getelementptr inbounds [5 x i32], ptr %21, i32 0, i32 3
  %23 = load i32, ptr %22, align 2, !tbaa !8
  %24 = mul nsw i32 %23, 4
  %25 = add nsw i32 %20, %24
  %26 = getelementptr inbounds nuw %struct.wide, ptr %1, i32 0, i32 0
  %27 = getelementptr inbounds [5 x i32], ptr %26, i32 0, i32 4
  %28 = load i32, ptr %27, align 2, !tbaa !8
  %29 = mul nsw i32 %28, 5
  %30 = add nsw i32 %25, %29
  %31 = load i32, ptr %5, align 2, !tbaa !8
  %32 = add nsw i32 %30, %31
  ret i32 %32
}

; Function Attrs: nounwind optsize
define internal i32 @sum_va(i16 noundef signext %0, ...) #0 {
  %2 = alloca i16, align 2
  %3 = alloca ptr, align 2
  %4 = alloca i32, align 2
  %5 = alloca i16, align 2
  %6 = alloca i32, align 2
  store i16 %0, ptr %2, align 2, !tbaa !12
  store i32 0, ptr %4, align 2, !tbaa !8
  call void @llvm.va_start.p0(ptr %3)
  store i16 0, ptr %5, align 2, !tbaa !12
  br label %7

7:                                                ; preds = %22, %1
  %8 = load i16, ptr %5, align 2, !tbaa !12
  %9 = sext i16 %8 to i32
  %10 = load i16, ptr %2, align 2, !tbaa !12
  %11 = sext i16 %10 to i32
  %12 = icmp slt i32 %9, %11
  br i1 %12, label %13, label %25

13:                                               ; preds = %7
  %14 = va_arg ptr %3, i32
  store i32 %14, ptr %6, align 2
  %15 = load i32, ptr %6, align 2, !tbaa !8
  %16 = load i16, ptr %5, align 2, !tbaa !12
  %17 = sext i16 %16 to i32
  %18 = add nsw i32 %17, 1
  %19 = mul nsw i32 %15, %18
  %20 = load i32, ptr %4, align 2, !tbaa !8
  %21 = add nsw i32 %20, %19
  store i32 %21, ptr %4, align 2, !tbaa !8
  br label %22

22:                                               ; preds = %13
  %23 = load i16, ptr %5, align 2, !tbaa !12
  %24 = add i16 %23, 1
  store i16 %24, ptr %5, align 2, !tbaa !12
  br label %7, !llvm.loop !18

25:                                               ; preds = %7
  call void @llvm.va_end.p0(ptr %3)
  %26 = load i32, ptr %4, align 2, !tbaa !8
  ret i32 %26
}

; Function Attrs: nounwind optsize
define internal i32 @keeps(i32 noundef %0, i32 noundef %1) #0 {
  %3 = alloca i32, align 2
  %4 = alloca i32, align 2
  %5 = alloca i32, align 2
  %6 = alloca i32, align 2
  %7 = alloca i32, align 2
  %8 = alloca i32, align 2
  store i32 %0, ptr %3, align 2, !tbaa !8
  store i32 %1, ptr %4, align 2, !tbaa !8
  %9 = load i32, ptr %3, align 2, !tbaa !8
  %10 = mul nsw i32 %9, 3
  store i32 %10, ptr %5, align 2, !tbaa !8
  %11 = load i32, ptr %4, align 2, !tbaa !8
  %12 = mul nsw i32 %11, 5
  store i32 %12, ptr %6, align 2, !tbaa !8
  %13 = load i32, ptr %3, align 2, !tbaa !8
  %14 = load i32, ptr %4, align 2, !tbaa !8
  %15 = xor i32 %13, %14
  store i32 %15, ptr %7, align 2, !tbaa !8
  %16 = load i32, ptr %3, align 2, !tbaa !8
  %17 = load i32, ptr %4, align 2, !tbaa !8
  %18 = load i32, ptr %5, align 2, !tbaa !8
  %19 = load i32, ptr %6, align 2, !tbaa !8
  %20 = load i32, ptr %7, align 2, !tbaa !8
  %21 = load i32, ptr %3, align 2, !tbaa !8
  %22 = load i32, ptr %4, align 2, !tbaa !8
  %23 = add nsw i32 %21, %22
  %24 = call i32 @f6(i32 noundef %16, i32 noundef %17, i32 noundef %18, i32 noundef %19, i32 noundef %20, i32 noundef %23) #4
  store i32 %24, ptr %8, align 2, !tbaa !8
  %25 = load i32, ptr %5, align 2, !tbaa !8
  %26 = load i32, ptr %6, align 2, !tbaa !8
  %27 = add nsw i32 %25, %26
  %28 = load i32, ptr %7, align 2, !tbaa !8
  %29 = add nsw i32 %27, %28
  %30 = load i32, ptr %8, align 2, !tbaa !8
  %31 = add nsw i32 %29, %30
  %32 = load i32, ptr %7, align 2, !tbaa !8
  %33 = load i32, ptr %6, align 2, !tbaa !8
  %34 = load i32, ptr %5, align 2, !tbaa !8
  %35 = call i32 @f5(i32 noundef %32, i32 noundef %33, i16 noundef signext 3, i8 noundef signext 4, i32 noundef %34) #4
  %36 = add nsw i32 %31, %35
  ret i32 %36
}

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_start.p0(ptr) #3

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_end.p0(ptr) #3

attributes #0 = { nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68000" }
attributes #1 = { optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68000" }
attributes #2 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #3 = { nocallback nofree nosync nounwind willreturn }
attributes #4 = { optsize }

!llvm.module.flags = !{!0, !1}
!llvm.ident = !{!2}
!llvm.errno.tbaa = !{!3}

!0 = !{i32 8, !"PIC Level", i32 2}
!1 = !{i32 7, !"PIE Level", i32 2}
!2 = !{!"clang version 24.0.0git (/tmp/tmp.0BjDFlVxSs/clang 0a5317cedaa0ec24e1f4e206ef2e1a0e4103d738)"}
!3 = !{!4, !5, i64 0}
!4 = !{!"__libc_errno", !5, i64 0}
!5 = !{!"int", !6, i64 0}
!6 = !{!"omnipotent char", !7, i64 0}
!7 = !{!"Simple C/C++ TBAA"}
!8 = !{!9, !9, i64 0}
!9 = !{!"long", !6, i64 0}
!10 = !{!11, !11, i64 0}
!11 = !{!"any pointer", !6, i64 0}
!12 = !{!13, !13, i64 0}
!13 = !{!"short", !6, i64 0}
!14 = !{!6, !6, i64 0}
!15 = !{!16, !9, i64 0}
!16 = !{!"pair", !9, i64 0, !9, i64 4}
!17 = !{!16, !9, i64 4}
!18 = distinct !{!18, !19}
!19 = !{!"llvm.loop.mustprogress"}
