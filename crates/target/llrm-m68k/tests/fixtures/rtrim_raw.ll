target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

@mem_base = external global ptr
declare i32 @strg_sub(ptr, i32, i16 zeroext, i16 zeroext)

define dso_local void @func_rtrim(ptr noundef %0)  {
  %2 = getelementptr inbounds nuw i8, ptr %0, i32 8
  %3 = load ptr, ptr %2, align 2
  %4 = load i32, ptr %3, align 2
  %5 = load ptr, ptr @mem_base, align 2
  %6 = getelementptr inbounds nuw i8, ptr %5, i32 %4
  %7 = load i16, ptr %6, align 1
  %8 = icmp eq i16 %7, 0
  br i1 %8, label %23, label %9

9:                                                ; preds = %1
  %10 = getelementptr inbounds nuw i8, ptr %6, i32 2
  %11 = load i32, ptr %10, align 1
  %12 = getelementptr i8, ptr %5, i32 %11
  br label %13

13:                                               ; preds = %9, %20
  %14 = phi i16 [ %7, %9 ], [ %21, %20 ]
  %15 = zext i16 %14 to i32
  %16 = getelementptr i8, ptr %12, i32 %15
  %17 = getelementptr i8, ptr %16, i32 -1
  %18 = load i8, ptr %17, align 1
  %19 = icmp eq i8 %18, 32
  br i1 %19, label %20, label %23

20:                                               ; preds = %13
  %21 = add i16 %14, -1
  %22 = icmp eq i16 %21, 0
  br i1 %22, label %23, label %13

23:                                               ; preds = %13, %20, %1
  %24 = phi i16 [ 0, %1 ], [ %14, %13 ], [ 0, %20 ]
  %25 = getelementptr inbounds nuw i8, ptr %0, i32 47846
  %26 = getelementptr inbounds nuw i8, ptr %3, i32 8
  store ptr %26, ptr %2, align 2
  %27 = load i32, ptr %3, align 2
  %28 = tail call i32 @strg_sub(ptr noundef nonnull %25, i32 noundef %27, i16 noundef zeroext 0, i16 noundef zeroext %24)
  %29 = load ptr, ptr %2, align 2
  %30 = getelementptr inbounds i8, ptr %29, i32 -8
  store ptr %30, ptr %2, align 2
  store i32 %28, ptr %30, align 2
  ret void
}
