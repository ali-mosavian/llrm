target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
target triple = "msp430"

@sink = dso_local global ptr null, align 2

; Function Attrs: nounwind
define dso_local signext i16 @whole(i16 noundef signext %0) {
  %2 = alloca i16, align 2
  %3 = alloca [5 x i8], align 1
  %4 = alloca [101 x i8], align 1
  %5 = alloca [3 x i8], align 1
  %6 = alloca i16, align 2
  store i16 %0, ptr %2, align 2
  call void @llvm.lifetime.start.p0(ptr %3)
  call void @llvm.lifetime.start.p0(ptr %4)
  call void @llvm.lifetime.start.p0(ptr %5)
  call void @llvm.lifetime.start.p0(ptr %6)
  %7 = getelementptr inbounds [5 x i8], ptr %3, i16 0, i16 0
  call void @mark(ptr noundef %7, i16 noundef signext 5, i8 noundef signext 7)
  %8 = getelementptr inbounds [3 x i8], ptr %5, i16 0, i16 0
  call void @mark(ptr noundef %8, i16 noundef signext 3, i8 noundef signext 9)
  store i16 0, ptr %6, align 2
  br label %9

9:                                                ; preds = %15, %1
  %10 = load i16, ptr %6, align 2
  %11 = icmp slt i16 %10, 101
  br i1 %11, label %12, label %18

12:                                               ; preds = %9
  %13 = load i16, ptr %6, align 2
  %14 = getelementptr inbounds [101 x i8], ptr %4, i16 0, i16 %13
  store i8 0, ptr %14, align 1
  br label %15

15:                                               ; preds = %12
  %16 = load i16, ptr %6, align 2
  %17 = add nsw i16 %16, 1
  store i16 %17, ptr %6, align 2
  br label %9

18:                                               ; preds = %9
  %19 = load i16, ptr %2, align 2
  %20 = getelementptr inbounds [101 x i8], ptr %4, i16 0, i16 %19
  store i8 1, ptr %20, align 1
  %21 = getelementptr inbounds [101 x i8], ptr %4, i16 0, i16 0
  store volatile ptr %21, ptr @sink, align 2
  %22 = getelementptr inbounds [5 x i8], ptr %3, i16 0, i16 0
  %23 = call signext i16 @sum(ptr noundef %22, i16 noundef signext 5)
  %24 = mul nsw i16 %23, 100
  %25 = getelementptr inbounds [3 x i8], ptr %5, i16 0, i16 0
  %26 = call signext i16 @sum(ptr noundef %25, i16 noundef signext 3)
  %27 = add nsw i16 %24, %26
  %28 = getelementptr inbounds [101 x i8], ptr %4, i16 0, i16 0
  %29 = call signext i16 @sum(ptr noundef %28, i16 noundef signext 101)
  %30 = add nsw i16 %27, %29
  call void @llvm.lifetime.end.p0(ptr %6)
  call void @llvm.lifetime.end.p0(ptr %5)
  call void @llvm.lifetime.end.p0(ptr %4)
  call void @llvm.lifetime.end.p0(ptr %3)
  ret i16 %30
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none))

; Function Attrs: nounwind
define internal void @mark(ptr noundef %0, i16 noundef signext %1, i8 noundef signext %2) {
  %4 = alloca ptr, align 2
  %5 = alloca i16, align 2
  %6 = alloca i8, align 1
  %7 = alloca i16, align 2
  store ptr %0, ptr %4, align 2
  store i16 %1, ptr %5, align 2
  store i8 %2, ptr %6, align 1
  call void @llvm.lifetime.start.p0(ptr %7)
  store i16 0, ptr %7, align 2
  br label %8

8:                                                ; preds = %17, %3
  %9 = load i16, ptr %7, align 2
  %10 = load i16, ptr %5, align 2
  %11 = icmp slt i16 %9, %10
  br i1 %11, label %12, label %20

12:                                               ; preds = %8
  %13 = load i8, ptr %6, align 1
  %14 = load ptr, ptr %4, align 2
  %15 = load i16, ptr %7, align 2
  %16 = getelementptr inbounds i8, ptr %14, i16 %15
  store i8 %13, ptr %16, align 1
  br label %17

17:                                               ; preds = %12
  %18 = load i16, ptr %7, align 2
  %19 = add nsw i16 %18, 1
  store i16 %19, ptr %7, align 2
  br label %8

20:                                               ; preds = %8
  %21 = load ptr, ptr %4, align 2
  store volatile ptr %21, ptr @sink, align 2
  call void @llvm.lifetime.end.p0(ptr %7)
  ret void
}

; Function Attrs: nounwind
define internal signext i16 @sum(ptr noundef %0, i16 noundef signext %1) {
  %3 = alloca ptr, align 2
  %4 = alloca i16, align 2
  %5 = alloca i16, align 2
  %6 = alloca i16, align 2
  store ptr %0, ptr %3, align 2
  store i16 %1, ptr %4, align 2
  call void @llvm.lifetime.start.p0(ptr %5)
  call void @llvm.lifetime.start.p0(ptr %6)
  store i16 0, ptr %6, align 2
  store i16 0, ptr %5, align 2
  br label %7

7:                                                ; preds = %19, %2
  %8 = load i16, ptr %5, align 2
  %9 = load i16, ptr %4, align 2
  %10 = icmp slt i16 %8, %9
  br i1 %10, label %11, label %22

11:                                               ; preds = %7
  %12 = load ptr, ptr %3, align 2
  %13 = load i16, ptr %5, align 2
  %14 = getelementptr inbounds i8, ptr %12, i16 %13
  %15 = load i8, ptr %14, align 1
  %16 = sext i8 %15 to i16
  %17 = load i16, ptr %6, align 2
  %18 = add nsw i16 %17, %16
  store i16 %18, ptr %6, align 2
  br label %19

19:                                               ; preds = %11
  %20 = load i16, ptr %5, align 2
  %21 = add nsw i16 %20, 1
  store i16 %21, ptr %5, align 2
  br label %7

22:                                               ; preds = %7
  %23 = load i16, ptr %6, align 2
  call void @llvm.lifetime.end.p0(ptr %6)
  call void @llvm.lifetime.end.p0(ptr %5)
  ret i16 %23
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none))

; Function Attrs: nounwind
define dso_local signext i16 @from_offset(i16 noundef signext %0) {
  %2 = alloca i16, align 2
  %3 = alloca [7 x i8], align 1
  %4 = alloca [79 x i8], align 1
  %5 = alloca [7 x i8], align 1
  %6 = alloca i16, align 2
  store i16 %0, ptr %2, align 2
  call void @llvm.lifetime.start.p0(ptr %3)
  call void @llvm.lifetime.start.p0(ptr %4)
  call void @llvm.lifetime.start.p0(ptr %5)
  call void @llvm.lifetime.start.p0(ptr %6)
  %7 = getelementptr inbounds [7 x i8], ptr %3, i16 0, i16 0
  call void @mark(ptr noundef %7, i16 noundef signext 7, i8 noundef signext 3)
  %8 = getelementptr inbounds [7 x i8], ptr %5, i16 0, i16 0
  call void @mark(ptr noundef %8, i16 noundef signext 7, i8 noundef signext 5)
  %9 = getelementptr inbounds [79 x i8], ptr %4, i16 0, i16 0
  call void @mark(ptr noundef %9, i16 noundef signext 79, i8 noundef signext 1)
  store i16 8, ptr %6, align 2
  br label %10

10:                                               ; preds = %16, %1
  %11 = load i16, ptr %6, align 2
  %12 = icmp slt i16 %11, 79
  br i1 %12, label %13, label %19

13:                                               ; preds = %10
  %14 = load i16, ptr %6, align 2
  %15 = getelementptr inbounds [79 x i8], ptr %4, i16 0, i16 %14
  store i8 0, ptr %15, align 1
  br label %16

16:                                               ; preds = %13
  %17 = load i16, ptr %6, align 2
  %18 = add nsw i16 %17, 1
  store i16 %18, ptr %6, align 2
  br label %10

19:                                               ; preds = %10
  %20 = load i16, ptr %2, align 2
  %21 = getelementptr inbounds [79 x i8], ptr %4, i16 0, i16 %20
  %22 = load i8, ptr %21, align 1
  %23 = sext i8 %22 to i16
  %24 = add nsw i16 %23, 2
  %25 = trunc i16 %24 to i8
  store i8 %25, ptr %21, align 1
  %26 = getelementptr inbounds [79 x i8], ptr %4, i16 0, i16 0
  store volatile ptr %26, ptr @sink, align 2
  %27 = getelementptr inbounds [7 x i8], ptr %3, i16 0, i16 0
  %28 = call signext i16 @sum(ptr noundef %27, i16 noundef signext 7)
  %29 = mul nsw i16 %28, 100
  %30 = getelementptr inbounds [7 x i8], ptr %5, i16 0, i16 0
  %31 = call signext i16 @sum(ptr noundef %30, i16 noundef signext 7)
  %32 = mul nsw i16 %31, 10
  %33 = add nsw i16 %29, %32
  %34 = getelementptr inbounds [79 x i8], ptr %4, i16 0, i16 0
  %35 = call signext i16 @sum(ptr noundef %34, i16 noundef signext 79)
  %36 = add nsw i16 %33, %35
  call void @llvm.lifetime.end.p0(ptr %6)
  call void @llvm.lifetime.end.p0(ptr %5)
  call void @llvm.lifetime.end.p0(ptr %4)
  call void @llvm.lifetime.end.p0(ptr %3)
  ret i16 %36
}

; Function Attrs: nounwind
define dso_local signext i16 @twice(i16 noundef signext %0) {
  %2 = alloca i16, align 2
  %3 = alloca [3 x i8], align 1
  %4 = alloca [7 x i8], align 1
  %5 = alloca [1 x i8], align 1
  %6 = alloca i16, align 2
  %7 = alloca i16, align 2
  store i16 %0, ptr %2, align 2
  call void @llvm.lifetime.start.p0(ptr %3)
  call void @llvm.lifetime.start.p0(ptr %4)
  call void @llvm.lifetime.start.p0(ptr %5)
  call void @llvm.lifetime.start.p0(ptr %6)
  call void @llvm.lifetime.start.p0(ptr %7)
  store i16 0, ptr %7, align 2
  %8 = getelementptr inbounds [3 x i8], ptr %3, i16 0, i16 0
  call void @mark(ptr noundef %8, i16 noundef signext 3, i8 noundef signext 4)
  %9 = getelementptr inbounds [1 x i8], ptr %5, i16 0, i16 0
  call void @mark(ptr noundef %9, i16 noundef signext 1, i8 noundef signext 6)
  br label %10

10:                                               ; preds = %24, %1
  %11 = load i16, ptr %2, align 2
  %12 = add nsw i16 %11, -1
  store i16 %12, ptr %2, align 2
  %13 = icmp sgt i16 %11, 0
  br i1 %13, label %14, label %33

14:                                               ; preds = %10
  store i16 0, ptr %6, align 2
  br label %15

15:                                               ; preds = %21, %14
  %16 = load i16, ptr %6, align 2
  %17 = icmp slt i16 %16, 7
  br i1 %17, label %18, label %24

18:                                               ; preds = %15
  %19 = load i16, ptr %6, align 2
  %20 = getelementptr inbounds [7 x i8], ptr %4, i16 0, i16 %19
  store i8 0, ptr %20, align 1
  br label %21

21:                                               ; preds = %18
  %22 = load i16, ptr %6, align 2
  %23 = add nsw i16 %22, 1
  store i16 %23, ptr %6, align 2
  br label %15

24:                                               ; preds = %15
  %25 = load i16, ptr %2, align 2
  %26 = srem i16 %25, 7
  %27 = getelementptr inbounds [7 x i8], ptr %4, i16 0, i16 %26
  store i8 1, ptr %27, align 1
  %28 = getelementptr inbounds [7 x i8], ptr %4, i16 0, i16 0
  store volatile ptr %28, ptr @sink, align 2
  %29 = getelementptr inbounds [7 x i8], ptr %4, i16 0, i16 0
  %30 = call signext i16 @sum(ptr noundef %29, i16 noundef signext 7)
  %31 = load i16, ptr %7, align 2
  %32 = add nsw i16 %31, %30
  store i16 %32, ptr %7, align 2
  br label %10

33:                                               ; preds = %10
  %34 = getelementptr inbounds [3 x i8], ptr %3, i16 0, i16 0
  %35 = call signext i16 @sum(ptr noundef %34, i16 noundef signext 3)
  %36 = mul nsw i16 %35, 100
  %37 = getelementptr inbounds [1 x i8], ptr %5, i16 0, i16 0
  %38 = call signext i16 @sum(ptr noundef %37, i16 noundef signext 1)
  %39 = mul nsw i16 %38, 10
  %40 = add nsw i16 %36, %39
  %41 = load i16, ptr %7, align 2
  %42 = add nsw i16 %40, %41
  call void @llvm.lifetime.end.p0(ptr %7)
  call void @llvm.lifetime.end.p0(ptr %6)
  call void @llvm.lifetime.end.p0(ptr %5)
  call void @llvm.lifetime.end.p0(ptr %4)
  call void @llvm.lifetime.end.p0(ptr %3)
  ret i16 %42
}

; Function Attrs: nounwind
define dso_local i16 @main() {
  %1 = alloca i16, align 2
  store i16 0, ptr %1, align 2
  %2 = call signext i16 @whole(i16 noundef signext 0)
  %3 = sext i16 %2 to i32
  call void @report(i32 noundef %3)
  %4 = call signext i16 @whole(i16 noundef signext 100)
  %5 = sext i16 %4 to i32
  call void @report(i32 noundef %5)
  %6 = call signext i16 @from_offset(i16 noundef signext 3)
  %7 = sext i16 %6 to i32
  call void @report(i32 noundef %7)
  %8 = call signext i16 @from_offset(i16 noundef signext 78)
  %9 = sext i16 %8 to i32
  call void @report(i32 noundef %9)
  %10 = call signext i16 @twice(i16 noundef signext 9)
  %11 = sext i16 %10 to i32
  call void @report(i32 noundef %11)
  ret i16 0
}

declare dso_local void @report(i32 noundef)

