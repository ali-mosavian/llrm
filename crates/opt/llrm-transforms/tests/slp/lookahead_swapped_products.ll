define void @f(ptr noalias %r, ptr noalias %p, ptr noalias %q) {
entry:
  %pa0 = getelementptr inbounds float, ptr %p, i64 0
  %qa0 = getelementptr inbounds float, ptr %q, i64 0
  %ra0 = getelementptr inbounds float, ptr %r, i64 0
  %x0 = load float, ptr %pa0, align 4
  %y0 = load float, ptr %qa0, align 4
  %m0 = fmul float %x0, 3.0
  %n0 = fmul float %y0, 5.0
  %s0 = fadd float %m0, %n0
  store float %s0, ptr %ra0, align 4
  %pa1 = getelementptr inbounds float, ptr %p, i64 1
  %qa1 = getelementptr inbounds float, ptr %q, i64 1
  %ra1 = getelementptr inbounds float, ptr %r, i64 1
  %x1 = load float, ptr %pa1, align 4
  %y1 = load float, ptr %qa1, align 4
  %m1 = fmul float %x1, 3.0
  %n1 = fmul float %y1, 5.0
  %s1 = fadd float %n1, %m1
  store float %s1, ptr %ra1, align 4
  %pa2 = getelementptr inbounds float, ptr %p, i64 2
  %qa2 = getelementptr inbounds float, ptr %q, i64 2
  %ra2 = getelementptr inbounds float, ptr %r, i64 2
  %x2 = load float, ptr %pa2, align 4
  %y2 = load float, ptr %qa2, align 4
  %m2 = fmul float %x2, 3.0
  %n2 = fmul float %y2, 5.0
  %s2 = fadd float %m2, %n2
  store float %s2, ptr %ra2, align 4
  %pa3 = getelementptr inbounds float, ptr %p, i64 3
  %qa3 = getelementptr inbounds float, ptr %q, i64 3
  %ra3 = getelementptr inbounds float, ptr %r, i64 3
  %x3 = load float, ptr %pa3, align 4
  %y3 = load float, ptr %qa3, align 4
  %m3 = fmul float %x3, 3.0
  %n3 = fmul float %y3, 5.0
  %s3 = fadd float %n3, %m3
  store float %s3, ptr %ra3, align 4
  ret void
}
