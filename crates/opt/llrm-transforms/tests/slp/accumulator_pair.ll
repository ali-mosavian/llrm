define void @f(ptr noalias %p, ptr noalias %q, i64 %n) {
entry:
  br label %loop

loop:
  %i = phi i64 [ 0, %entry ], [ %i.next, %loop ]
  %a0 = phi double [ 0.000000e+00, %entry ], [ %x0, %loop ]
  %a1 = phi double [ 0.000000e+00, %entry ], [ %x1, %loop ]
  %p0 = getelementptr inbounds double, ptr %p, i64 %i
  %i1 = add i64 %i, 1
  %p1 = getelementptr inbounds double, ptr %p, i64 %i1
  %l0 = load double, ptr %p0, align 8
  %l1 = load double, ptr %p1, align 8
  %x0 = fadd double %l0, %a0
  %x1 = fadd double %l1, %a1
  store double %x0, ptr %q, align 8
  %q1 = getelementptr inbounds double, ptr %q, i64 1
  store double %x1, ptr %q1, align 8
  %i.next = add i64 %i, 2
  %done = icmp uge i64 %i.next, %n
  br i1 %done, label %exit, label %loop

exit:
  ret void
}
