target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"

define void @f(ptr noalias %d, ptr noalias %s, ptr noalias %t, ptr noalias %u, i64 %y0, i64 %y1) {
  %s1 = getelementptr i64, ptr %s, i64 1
  %t1 = getelementptr i64, ptr %t, i64 1
  %u1 = getelementptr i64, ptr %u, i64 1
  %d1 = getelementptr i64, ptr %d, i64 1
  %a0 = load i64, ptr %s, align 8
  %a1 = load i64, ptr %s1, align 8
  %b0 = load i64, ptr %t, align 8
  %b1 = load i64, ptr %t1, align 8
  %c0 = load i64, ptr %u, align 8
  %c1 = load i64, ptr %u1, align 8
  %m0 = mul i64 %a0, %y0
  %m1 = mul i64 %a1, %y1
  %x0 = xor i64 %m0, %b0
  %x1 = xor i64 %m1, %b1
  %p0 = add i64 %x0, %a0
  %p1 = add i64 %x1, %a1
  %q0 = and i64 %p0, %c0
  %q1 = and i64 %p1, %c1
  %r0 = sub i64 %q0, %b0
  %r1 = sub i64 %q1, %b1
  %v0 = or i64 %r0, %c0
  %v1 = or i64 %r1, %c1
  %w0 = xor i64 %v0, %b0
  %w1 = xor i64 %v1, %b1
  %z0 = add i64 %w0, %c0
  %z1 = add i64 %w1, %c1
  store i64 %z0, ptr %d, align 8
  store i64 %z1, ptr %d1, align 8
  ret void
}
