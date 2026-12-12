target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

define i1 @f(i1 %c1, i1 %c2, i1 %c3, i1 %c4, ptr %p) optsize {
  br label %2

1:
  br i1 %c1, label %4, label %3

2:
  br i1 %c2, label %1, label %2

3:
  store volatile i8 0, ptr %p, align 1
  br label %4

4:
  br i1 %c3, label %5, label %6

5:
  br i1 %c4, label %7, label %4

6:
  br label %7

7:
  %8 = phi i32 [ 0, %6 ], [ 1, %5 ]
  %9 = icmp ne i32 %8, 0
  ret i1 %9
}
