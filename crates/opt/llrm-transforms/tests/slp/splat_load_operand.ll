define void @f(ptr noalias %p, ptr noalias %q, ptr noalias %r) {
  %q1 = getelementptr float, ptr %q, i64 1
  %splat = load float, ptr %q, align 4
  %other = load float, ptr %p, align 4
  %a = load float, ptr %q, align 4
  %b = load float, ptr %q1, align 4
  %s0 = fadd float %a, %other
  %s1 = fadd float %b, %splat
  %s2 = fadd float %splat, %b
  %s3 = fadd float %splat, %a
  %r1 = getelementptr float, ptr %r, i64 1
  %r2 = getelementptr float, ptr %r, i64 2
  %r3 = getelementptr float, ptr %r, i64 3
  store float %s0, ptr %r, align 4
  store float %s1, ptr %r1, align 4
  store float %s2, ptr %r2, align 4
  store float %s3, ptr %r3, align 4
  ret void
}
