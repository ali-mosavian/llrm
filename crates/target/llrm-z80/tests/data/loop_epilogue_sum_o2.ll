target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
target triple = "msp430"

@data = internal global [200 x i16] zeroinitializer, align 2

; Function Attrs: noinline nounwind
define dso_local i32 @sum64(ptr noundef %0, i16 noundef %1) {
  %3 = alloca ptr, align 2
  %4 = alloca i16, align 2
  %5 = alloca i32, align 2
  %6 = alloca i16, align 2
  store ptr %0, ptr %3, align 2
  store i16 %1, ptr %4, align 2
  call void @llvm.lifetime.start.p0(ptr %5)
  store i32 0, ptr %5, align 2
  call void @llvm.lifetime.start.p0(ptr %6)
  store i16 0, ptr %6, align 2
  br label %7

7:                                                ; preds = %20, %2
  %8 = load i16, ptr %6, align 2
  %9 = load i16, ptr %4, align 2
  %10 = icmp slt i16 %8, %9
  br i1 %10, label %12, label %11

11:                                               ; preds = %7
  call void @llvm.lifetime.end.p0(ptr %6)
  br label %23

12:                                               ; preds = %7
  %13 = load ptr, ptr %3, align 2
  %14 = load i16, ptr %6, align 2
  %15 = getelementptr inbounds i16, ptr %13, i16 %14
  %16 = load i16, ptr %15, align 2
  %17 = sext i16 %16 to i32
  %18 = load i32, ptr %5, align 2
  %19 = add nsw i32 %18, %17
  store i32 %19, ptr %5, align 2
  br label %20

20:                                               ; preds = %12
  %21 = load i16, ptr %6, align 2
  %22 = add nsw i16 %21, 1
  store i16 %22, ptr %6, align 2
  br label %7

23:                                               ; preds = %11
  %24 = load i32, ptr %5, align 2
  call void @llvm.lifetime.end.p0(ptr %5)
  ret i32 %24
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none))

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none))

; Function Attrs: noinline nounwind
define dso_local i16 @sum32(ptr noundef %0, i16 noundef %1) {
  %3 = alloca ptr, align 2
  %4 = alloca i16, align 2
  %5 = alloca i16, align 2
  %6 = alloca i16, align 2
  store ptr %0, ptr %3, align 2
  store i16 %1, ptr %4, align 2
  call void @llvm.lifetime.start.p0(ptr %5)
  store i16 0, ptr %5, align 2
  call void @llvm.lifetime.start.p0(ptr %6)
  store i16 0, ptr %6, align 2
  br label %7

7:                                                ; preds = %19, %2
  %8 = load i16, ptr %6, align 2
  %9 = load i16, ptr %4, align 2
  %10 = icmp slt i16 %8, %9
  br i1 %10, label %12, label %11

11:                                               ; preds = %7
  call void @llvm.lifetime.end.p0(ptr %6)
  br label %22

12:                                               ; preds = %7
  %13 = load ptr, ptr %3, align 2
  %14 = load i16, ptr %6, align 2
  %15 = getelementptr inbounds i16, ptr %13, i16 %14
  %16 = load i16, ptr %15, align 2
  %17 = load i16, ptr %5, align 2
  %18 = add nsw i16 %17, %16
  store i16 %18, ptr %5, align 2
  br label %19

19:                                               ; preds = %12
  %20 = load i16, ptr %6, align 2
  %21 = add nsw i16 %20, 1
  store i16 %21, ptr %6, align 2
  br label %7

22:                                               ; preds = %11
  %23 = load i16, ptr %5, align 2
  call void @llvm.lifetime.end.p0(ptr %5)
  ret i16 %23
}

; Function Attrs: noinline nounwind
define dso_local i32 @sum40(ptr noundef %0) {
  %2 = alloca ptr, align 2
  %3 = alloca i32, align 2
  %4 = alloca i16, align 2
  store ptr %0, ptr %2, align 2
  call void @llvm.lifetime.start.p0(ptr %3)
  store i32 0, ptr %3, align 2
  call void @llvm.lifetime.start.p0(ptr %4)
  store i16 0, ptr %4, align 2
  br label %5

5:                                                ; preds = %17, %1
  %6 = load i16, ptr %4, align 2
  %7 = icmp slt i16 %6, 40
  br i1 %7, label %9, label %8

8:                                                ; preds = %5
  call void @llvm.lifetime.end.p0(ptr %4)
  br label %20

9:                                                ; preds = %5
  %10 = load ptr, ptr %2, align 2
  %11 = load i16, ptr %4, align 2
  %12 = getelementptr inbounds i16, ptr %10, i16 %11
  %13 = load i16, ptr %12, align 2
  %14 = sext i16 %13 to i32
  %15 = load i32, ptr %3, align 2
  %16 = add nsw i32 %15, %14
  store i32 %16, ptr %3, align 2
  br label %17

17:                                               ; preds = %9
  %18 = load i16, ptr %4, align 2
  %19 = add nsw i16 %18, 1
  store i16 %19, ptr %4, align 2
  br label %5

20:                                               ; preds = %8
  %21 = load i32, ptr %3, align 2
  call void @llvm.lifetime.end.p0(ptr %3)
  ret i32 %21
}

; Function Attrs: noinline nounwind
define dso_local i32 @oracle64(ptr noundef %0, i16 noundef %1) {
  %3 = alloca ptr, align 2
  %4 = alloca i16, align 2
  %5 = alloca i32, align 2
  %6 = alloca i16, align 2
  store ptr %0, ptr %3, align 2
  store i16 %1, ptr %4, align 2
  call void @llvm.lifetime.start.p0(ptr %5)
  store volatile i32 0, ptr %5, align 2
  call void @llvm.lifetime.start.p0(ptr %6)
  store volatile i16 0, ptr %6, align 2
  br label %7

7:                                                ; preds = %20, %2
  %8 = load volatile i16, ptr %6, align 2
  %9 = load i16, ptr %4, align 2
  %10 = icmp slt i16 %8, %9
  br i1 %10, label %12, label %11

11:                                               ; preds = %7
  call void @llvm.lifetime.end.p0(ptr %6)
  br label %23

12:                                               ; preds = %7
  %13 = load volatile i32, ptr %5, align 2
  %14 = load ptr, ptr %3, align 2
  %15 = load volatile i16, ptr %6, align 2
  %16 = getelementptr inbounds i16, ptr %14, i16 %15
  %17 = load i16, ptr %16, align 2
  %18 = sext i16 %17 to i32
  %19 = add nsw i32 %13, %18
  store volatile i32 %19, ptr %5, align 2
  br label %20

20:                                               ; preds = %12
  %21 = load volatile i16, ptr %6, align 2
  %22 = add nsw i16 %21, 1
  store volatile i16 %22, ptr %6, align 2
  br label %7

23:                                               ; preds = %11
  %24 = load volatile i32, ptr %5, align 2
  call void @llvm.lifetime.end.p0(ptr %5)
  ret i32 %24
}

; Function Attrs: nounwind
define dso_local i16 @main() {
  %1 = alloca i16, align 2
  %2 = alloca i32, align 2
  %3 = alloca i32, align 2
  %4 = alloca i32, align 2
  %5 = alloca i16, align 2
  %6 = alloca i16, align 2
  %7 = alloca i32, align 2
  store i16 0, ptr %1, align 2
  call void @llvm.lifetime.start.p0(ptr %2)
  store i32 0, ptr %2, align 2
  call void @llvm.lifetime.start.p0(ptr %3)
  store i32 -1, ptr %3, align 2
  call void @llvm.lifetime.start.p0(ptr %4)
  store i32 -1, ptr %4, align 2
  call void @llvm.lifetime.start.p0(ptr %5)
  store i16 0, ptr %5, align 2
  br label %8

8:                                                ; preds = %18, %0
  %9 = load i16, ptr %5, align 2
  %10 = icmp slt i16 %9, 200
  br i1 %10, label %12, label %11

11:                                               ; preds = %8
  call void @llvm.lifetime.end.p0(ptr %5)
  br label %21

12:                                               ; preds = %8
  %13 = load i16, ptr %5, align 2
  %14 = mul nsw i16 %13, 977
  %15 = sub nsw i16 %14, 5000
  %16 = load i16, ptr %5, align 2
  %17 = getelementptr inbounds [200 x i16], ptr @data, i16 0, i16 %16
  store i16 %15, ptr %17, align 2
  br label %18

18:                                               ; preds = %12
  %19 = load i16, ptr %5, align 2
  %20 = add nsw i16 %19, 1
  store i16 %20, ptr %5, align 2
  br label %8

21:                                               ; preds = %11
  call void @llvm.lifetime.start.p0(ptr %6)
  store i16 0, ptr %6, align 2
  br label %22

22:                                               ; preds = %58, %21
  %23 = load i16, ptr %6, align 2
  %24 = icmp sle i16 %23, 150
  br i1 %24, label %26, label %25

25:                                               ; preds = %22
  call void @llvm.lifetime.end.p0(ptr %6)
  br label %61

26:                                               ; preds = %22
  call void @llvm.lifetime.start.p0(ptr %7)
  %27 = load i16, ptr %6, align 2
  %28 = call i32 @oracle64(ptr noundef @data, i16 noundef %27)
  store i32 %28, ptr %7, align 2
  %29 = load i16, ptr %6, align 2
  %30 = call i32 @sum64(ptr noundef @data, i16 noundef %29)
  %31 = load i32, ptr %7, align 2
  %32 = icmp ne i32 %30, %31
  br i1 %32, label %33, label %42

33:                                               ; preds = %26
  %34 = load i32, ptr %2, align 2
  %35 = icmp ne i32 %34, 0
  br i1 %35, label %39, label %36

36:                                               ; preds = %33
  store i32 64, ptr %3, align 2
  %37 = load i16, ptr %6, align 2
  %38 = sext i16 %37 to i32
  store i32 %38, ptr %4, align 2
  br label %39

39:                                               ; preds = %36, %33
  %40 = load i32, ptr %2, align 2
  %41 = add nsw i32 %40, 1
  store i32 %41, ptr %2, align 2
  br label %42

42:                                               ; preds = %39, %26
  %43 = load i16, ptr %6, align 2
  %44 = call i16 @sum32(ptr noundef @data, i16 noundef %43)
  %45 = load i32, ptr %7, align 2
  %46 = trunc i32 %45 to i16
  %47 = icmp ne i16 %44, %46
  br i1 %47, label %48, label %57

48:                                               ; preds = %42
  %49 = load i32, ptr %2, align 2
  %50 = icmp ne i32 %49, 0
  br i1 %50, label %54, label %51

51:                                               ; preds = %48
  store i32 32, ptr %3, align 2
  %52 = load i16, ptr %6, align 2
  %53 = sext i16 %52 to i32
  store i32 %53, ptr %4, align 2
  br label %54

54:                                               ; preds = %51, %48
  %55 = load i32, ptr %2, align 2
  %56 = add nsw i32 %55, 1
  store i32 %56, ptr %2, align 2
  br label %57

57:                                               ; preds = %54, %42
  call void @llvm.lifetime.end.p0(ptr %7)
  br label %58

58:                                               ; preds = %57
  %59 = load i16, ptr %6, align 2
  %60 = add nsw i16 %59, 1
  store i16 %60, ptr %6, align 2
  br label %22

61:                                               ; preds = %25
  %62 = call i32 @sum40(ptr noundef @data)
  %63 = call i32 @oracle64(ptr noundef @data, i16 noundef 40)
  %64 = icmp ne i32 %62, %63
  br i1 %64, label %65, label %72

65:                                               ; preds = %61
  %66 = load i32, ptr %2, align 2
  %67 = icmp ne i32 %66, 0
  br i1 %67, label %69, label %68

68:                                               ; preds = %65
  store i32 40, ptr %3, align 2
  store i32 40, ptr %4, align 2
  br label %69

69:                                               ; preds = %68, %65
  %70 = load i32, ptr %2, align 2
  %71 = add nsw i32 %70, 1
  store i32 %71, ptr %2, align 2
  br label %72

72:                                               ; preds = %69, %61
  %73 = load i32, ptr %2, align 2
  call void @report(i32 noundef %73)
  %74 = load i32, ptr %2, align 2
  %75 = icmp ne i32 %74, 0
  br i1 %75, label %76, label %79

76:                                               ; preds = %72
  %77 = load i32, ptr %3, align 2
  call void @report(i32 noundef %77)
  %78 = load i32, ptr %4, align 2
  call void @report(i32 noundef %78)
  br label %79

79:                                               ; preds = %76, %72
  call void @llvm.lifetime.end.p0(ptr %4)
  call void @llvm.lifetime.end.p0(ptr %3)
  call void @llvm.lifetime.end.p0(ptr %2)
  ret i16 0
}

declare dso_local void @report(i32 noundef)

