target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

declare void @kill(i32)

define void @f(i32 %n, ptr %t, i32 %et) optsize {
entry:
  %cmp = icmp ult i32 %et, 64
  br i1 %cmp, label %for.end11, label %for.cond

for.cond:
  %k.0 = phi i32 [ %inc10, %for.cond.cleanup5 ], [ 0, %entry ]
  %len = load i32, ptr %t, align 4
  %tobool = icmp ne i32 %len, 0
  %cmp1 = icmp ult i32 %k.0, %n
  %go = select i1 %tobool, i1 %cmp1, i1 false
  br i1 %go, label %for.cond2, label %for.end11

for.cond2:
  %j = phi i64 [ %j1, %for.body6 ], [ 0, %for.cond ]
  %len2 = load i32, ptr %t, align 4
  %wide = zext i32 %len2 to i64
  %cmp4 = icmp ult i64 %j, %wide
  br i1 %cmp4, label %for.body6, label %for.cond.cleanup5

for.cond.cleanup5:
  %inc10 = add nuw i32 %k.0, 1
  br label %for.cond

for.body6:
  %j1 = add nuw nsw i64 %j, 1
  %off = shl nuw nsw i64 %j, 2
  %at = getelementptr i8, ptr %t, i64 %off
  %slot = getelementptr i8, ptr %at, i64 4
  %v = load i32, ptr %slot, align 4
  %add8 = add i32 %v, %k.0
  call void @kill(i32 %add8)
  br label %for.cond2

for.end11:
  ret void
}
