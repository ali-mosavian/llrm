target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

@a = external global [4096 x i8], align 1
@l = external global [12288 x i8], align 1
@b = external global [4096 x i8], align 1
@c = external global [4096 x i8], align 1

define void @f(i32 %0) {
  %2 = icmp sgt i32 %0, 0
  br i1 %2, label %3, label %5

3:                                                ; preds = %1
  %4 = zext i32 %0 to i64
  br label %6

5:                                                ; preds = %6, %1
  ret void

6:                                                ; preds = %3, %6
  %7 = phi i64 [ 0, %3 ], [ %18, %6 ]
  %8 = getelementptr inbounds nuw i8, ptr @a, i64 %7
  %9 = load i8, ptr %8, align 1
  %10 = mul nuw nsw i64 %7, 3
  %11 = getelementptr inbounds nuw i8, ptr @l, i64 %10
  store i8 %9, ptr %11, align 1
  %12 = getelementptr inbounds nuw i8, ptr @b, i64 %7
  %13 = load i8, ptr %12, align 1
  %14 = getelementptr inbounds nuw i8, ptr %11, i64 1
  store i8 %13, ptr %14, align 1
  %15 = getelementptr inbounds nuw i8, ptr @c, i64 %7
  %16 = load i8, ptr %15, align 1
  %17 = getelementptr inbounds nuw i8, ptr %11, i64 2
  store i8 %16, ptr %17, align 1
  %18 = add nuw nsw i64 %7, 1
  %19 = icmp eq i64 %18, %4
  br i1 %19, label %5, label %6
}



