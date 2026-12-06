target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
; b[i] = a[i] > 0 ? a[i] * 2 : -a[i] (a diamond: both arms run on some trips only)
define void @f(ptr noalias %a, ptr noalias %b) {
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %next, %join ]
  %pa = getelementptr inbounds float, ptr %a, i64 %i
  %x = load float, ptr %pa, align 4
  %pos = fcmp ogt float %x, 0.000000e+00
  br i1 %pos, label %up, label %down
up:
  %twice = fmul float %x, 2.000000e+00
  br label %join
down:
  %neg = fneg float %x
  br label %join
join:
  %r = phi float [ %twice, %up ], [ %neg, %down ]
  %pb = getelementptr inbounds float, ptr %b, i64 %i
  store float %r, ptr %pb, align 4
  %next = add nuw nsw i64 %i, 1
  %done = icmp eq i64 %next, 1024
  br i1 %done, label %exit, label %loop
exit:
  ret void
}
