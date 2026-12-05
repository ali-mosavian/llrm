target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"

define void @f(ptr noalias %a, ptr noalias %b, ptr noalias %c, ptr noalias %d) {
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %next, %loop ]
  %pa = getelementptr inbounds i16, ptr %a, i64 %i
  %x = load i16, ptr %pa, align 2
  %pb = getelementptr inbounds i16, ptr %b, i64 %i
  %y = load i16, ptr %pb, align 2
  %r = add nsw i16 %x, %y
  %s = add i16 %x, %y
  %pc = getelementptr inbounds i16, ptr %c, i64 %i
  store i16 %r, ptr %pc, align 2
  %pd = getelementptr inbounds i16, ptr %d, i64 %i
  store i16 %s, ptr %pd, align 2
  %next = add nuw nsw i64 %i, 1
  %done = icmp eq i64 %next, 1920
  br i1 %done, label %exit, label %loop
exit:
  ret void
}
