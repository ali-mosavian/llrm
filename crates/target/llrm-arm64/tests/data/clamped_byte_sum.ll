target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"
@a = external global [4096 x i8]
@b = external global [4096 x i8]
@l = external global [4096 x i8]
define void @f(i32 %n) {
entry:
  %c = icmp sgt i32 %n, 0
  br i1 %c, label %body.ph, label %exit
body.ph:
  %count = zext i32 %n to i64
  br label %body
body:
  %i = phi i64 [ 0, %body.ph ], [ %next, %body ]
  %pa = getelementptr inbounds i8, ptr @a, i64 %i
  %va = load i8, ptr %pa, align 1
  %wa = zext i8 %va to i32
  %m = mul nuw nsw i32 %wa, 3
  %pb = getelementptr inbounds i8, ptr @b, i64 %i
  %vb = load i8, ptr %pb, align 1
  %wb = zext i8 %vb to i32
  %s = add nuw nsw i32 %m, %wb
  %lt = icmp ult i32 %s, 255
  %cl = select i1 %lt, i32 %s, i32 255
  %t = trunc i32 %cl to i8
  %pl = getelementptr inbounds i8, ptr @l, i64 %i
  store i8 %t, ptr %pl, align 1
  %next = add nuw nsw i64 %i, 1
  %done = icmp eq i64 %next, %count
  br i1 %done, label %exit, label %body
exit:
  ret void
}
