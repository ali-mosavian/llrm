target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
; b[i] = c[i] > 0 ? a[i] * 3 + 1 : a[i] * 3 - 1, the product written in both arms
; (nsw in one), and d[i] the same truncate of a[i] written in both
define void @f(ptr noalias %a, ptr noalias %b, ptr noalias %c, ptr noalias %d) {
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %next, %join ]
  %pa = getelementptr inbounds i32, ptr %a, i64 %i
  %x = load i32, ptr %pa, align 4
  %pc = getelementptr inbounds i32, ptr %c, i64 %i
  %y = load i32, ptr %pc, align 4
  %pos = icmp sgt i32 %y, 0
  br i1 %pos, label %up, label %down
up:
  %m1 = mul nsw i32 %x, 3
  %r1 = add i32 %m1, 1
  %t1 = trunc i32 %x to i16
  br label %join
down:
  %m2 = mul i32 %x, 3
  %r2 = sub i32 %m2, 1
  %t2 = trunc i32 %x to i16
  br label %join
join:
  %r = phi i32 [ %r1, %up ], [ %r2, %down ]
  %t = phi i16 [ %t1, %up ], [ %t2, %down ]
  %pb = getelementptr inbounds i32, ptr %b, i64 %i
  store i32 %r, ptr %pb, align 4
  %pd = getelementptr inbounds i16, ptr %d, i64 %i
  store i16 %t, ptr %pd, align 2
  %next = add nuw nsw i64 %i, 1
  %done = icmp eq i64 %next, 1000
  br i1 %done, label %exit, label %loop
exit:
  ret void
}
