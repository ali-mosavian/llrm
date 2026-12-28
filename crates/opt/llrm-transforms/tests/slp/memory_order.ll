target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"

define double @apart(ptr noalias %p, ptr noalias %q, i64 %n, double %k) {
entry:
  br label %loop

loop:
  %i = phi i64 [ 0, %entry ], [ %next, %loop ]
  %a0 = phi double [ 0.0, %entry ], [ %b0, %loop ]
  %a1 = phi double [ 0.0, %entry ], [ %b1, %loop ]
  %w = shl i64 %i, 1
  %g0 = getelementptr double, ptr %p, i64 %w
  %v0 = load double, ptr %g0, align 8
  %h = getelementptr double, ptr %q, i64 %i
  store double %k, ptr %h, align 8
  %g1 = getelementptr i8, ptr %g0, i64 8
  %v1 = load double, ptr %g1, align 8
  %m0 = fmul double %v0, 2.0
  %m1 = fmul double %v1, 2.0
  %b0 = fadd double %a0, %m0
  %b1 = fadd double %a1, %m1
  %next = add i64 %i, 1
  %done = icmp eq i64 %next, %n
  br i1 %done, label %exit, label %loop

exit:
  %z = fsub double %b0, %b1
  ret double %z
}

define void @before(ptr %p, ptr noalias %r, double %k) {
  %p1 = getelementptr inbounds double, ptr %p, i64 1
  %r1 = getelementptr inbounds double, ptr %r, i64 1
  %v0 = load double, ptr %p, align 8
  store double %k, ptr %p, align 8
  %v1 = load double, ptr %p1, align 8
  %m0 = fmul double %v0, %k
  %m1 = fmul double %v1, %k
  store double %m0, ptr %r, align 8
  store double %m1, ptr %r1, align 8
  ret void
}

define void @after(ptr %p, ptr noalias %r, double %k) {
  %p1 = getelementptr inbounds double, ptr %p, i64 1
  %r1 = getelementptr inbounds double, ptr %r, i64 1
  %v0 = load double, ptr %p, align 8
  store double %k, ptr %p1, align 8
  %v1 = load double, ptr %p1, align 8
  %m0 = fmul double %v0, %k
  %m1 = fmul double %v1, %k
  store double %m0, ptr %r, align 8
  store double %m1, ptr %r1, align 8
  ret void
}

define void @late(ptr %p, ptr noalias %r, double %k) {
  %p1 = getelementptr inbounds double, ptr %p, i64 1
  %r1 = getelementptr inbounds double, ptr %r, i64 1
  %v0 = load double, ptr %p, align 8
  %v1 = load double, ptr %p1, align 8
  %m0 = fmul double %v0, %k
  %m1 = fmul double %v1, %k
  store double %m0, ptr %r, align 8
  %back = load double, ptr %r, align 8
  store double %back, ptr %p, align 8
  store double %m1, ptr %r1, align 8
  ret void
}

define void @across(ptr %p, ptr noalias %r, double %k, i64 %both) {
  %p1 = getelementptr inbounds double, ptr %p, i64 1
  %pb = getelementptr inbounds i8, ptr %p, i64 4
  %r1 = getelementptr inbounds double, ptr %r, i64 1
  %v0 = load double, ptr %p, align 8
  store i64 %both, ptr %pb, align 4
  %v1 = load double, ptr %p1, align 8
  %m0 = fmul double %v0, %k
  %m1 = fmul double %v1, %k
  store double %m0, ptr %r, align 8
  store double %m1, ptr %r1, align 8
  ret void
}

declare void @leaves() memory(none)

define void @call(ptr %p, ptr noalias %r, double %k) {
  %p1 = getelementptr inbounds double, ptr %p, i64 1
  %r1 = getelementptr inbounds double, ptr %r, i64 1
  %v0 = load double, ptr %p, align 8
  call void @leaves()
  %v1 = load double, ptr %p1, align 8
  %m0 = fmul double %v0, %k
  %m1 = fmul double %v1, %k
  store double %m0, ptr %r, align 8
  store double %m1, ptr %r1, align 8
  ret void
}
