target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
target triple = "msp430"

; Function Attrs: nounwind
define dso_local i32 @bench_recsum(i16 noundef %0) {
  %2 = alloca i16, align 2
  store i16 %0, ptr %2, align 2
  %3 = load i16, ptr %2, align 2
  %4 = call i32 @sum(i32 noundef 0, i16 noundef %3)
  ret i32 %4
}

; Function Attrs: nounwind
define internal i32 @sum(i32 noundef %0, i16 noundef %1) {
  %3 = alloca i32, align 2
  %4 = alloca i32, align 2
  %5 = alloca i16, align 2
  store i32 %0, ptr %4, align 2
  store i16 %1, ptr %5, align 2
  %6 = load i16, ptr %5, align 2
  %7 = icmp eq i16 %6, 0
  br i1 %7, label %8, label %10

8:                                                ; preds = %2
  %9 = load i32, ptr %4, align 2
  store i32 %9, ptr %3, align 2
  br label %20

10:                                               ; preds = %2
  %11 = load i32, ptr %4, align 2
  %12 = load i16, ptr %5, align 2
  %13 = mul nsw i16 %12, 3
  %14 = srem i16 %13, 11
  %15 = sext i16 %14 to i32
  %16 = add nsw i32 %11, %15
  %17 = load i16, ptr %5, align 2
  %18 = sub nsw i16 %17, 1
  %19 = call i32 @sum(i32 noundef %16, i16 noundef %18)
  store i32 %19, ptr %3, align 2
  br label %20

20:                                               ; preds = %10, %8
  %21 = load i32, ptr %3, align 2
  ret i32 %21
}

; Function Attrs: nounwind
define dso_local i16 @main() {
  %1 = alloca i16, align 2
  store i16 0, ptr %1, align 2
  %2 = call i32 @bench_recsum(i16 noundef 2000)
  call void @report(i32 noundef %2)
  ret i16 0
}

declare dso_local void @report(i32 noundef)

