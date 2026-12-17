target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"
declare void @use(i32)
define void @g(ptr %text, ptr %lx) {
entry:
  br label %while.cond
while.cond:
  %in1.0 = phi ptr [ %text, %entry ]
  %b = load i8, ptr %in1.0, align 1
  br label %while.end
while.end:
  br label %if.end13
if.end13:
  %c.0 = phi i8 [ %b, %while.end ]
  br label %lor.lhs.false
lor.lhs.false:
  %d0 = add i8 %c.0, -48
  %t0 = icmp ult i8 %d0, 10
  br i1 %t0, label %a, label %if.else81
a:
  call void @use(i32 1)
  ret void
if.else81:
  %d1 = add i8 %c.0, -97
  %t1 = icmp ult i8 %d1, 26
  %k = select i1 %t1, i8 -97, i8 -65
  %u = add i8 %k, %c.0
  %t2 = icmp ult i8 %u, 26
  br i1 %t2, label %bb1, label %cc1
bb1:
  call void @use(i32 2)
  ret void
cc1:
  call void @use(i32 3)
  ret void
}
