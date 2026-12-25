target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
define void @f(ptr noalias %d, ptr noalias %t, ptr noalias %w, i16 %y0, i16 %y1, i16 %y2, i16 %y3, i16 %z0, i16 %z1, i16 %z2, i16 %z3) {
  %d1 = getelementptr i16, ptr %d, i64 1
  %d2 = getelementptr i16, ptr %d, i64 2
  %d3 = getelementptr i16, ptr %d, i64 3
  %t1 = getelementptr i16, ptr %t, i64 1
  %t2 = getelementptr i16, ptr %t, i64 2
  %t3 = getelementptr i16, ptr %t, i64 3
  %w1 = getelementptr i16, ptr %w, i64 1
  %w2 = getelementptr i16, ptr %w, i64 2
  %w3 = getelementptr i16, ptr %w, i64 3
  %a0 = xor i16 %y0, %z0
  %a1 = xor i16 %y1, %z1
  %a2 = xor i16 %y2, %z2
  %a3 = xor i16 %y3, %z3
  %l0 = load i16, ptr %w, align 2
  %m0 = load i16, ptr %t, align 2
  %b0 = sub i16 %l0, %a0
  %c0 = add i16 %b0, %m0
  %e0 = mul i16 %a0, %c0
  %g0 = add i16 %e0, %y0
  %l1 = load i16, ptr %w1, align 2
  %m1 = load i16, ptr %t1, align 2
  %b1 = sub i16 %l1, %a1
  %c1 = add i16 %b1, %m1
  %e1 = mul i16 %a1, %c1
  %g1 = add i16 %e1, %y1
  %l2 = load i16, ptr %w2, align 2
  %m2 = load i16, ptr %t2, align 2
  %b2 = sub i16 %l2, %a2
  %c2 = add i16 %b2, %m2
  %e2 = mul i16 %a2, %c2
  %g2 = add i16 %e2, %y2
  %l3 = load i16, ptr %w3, align 2
  %m3 = load i16, ptr %t3, align 2
  %b3 = sub i16 %l3, %a3
  %c3 = add i16 %b3, %m3
  %e3 = mul i16 %a3, %c3
  %g3 = add i16 %e3, %y3
  store i16 %g0, ptr %d, align 2
  store i16 %g1, ptr %d1, align 2
  store i16 %g2, ptr %d2, align 2
  store i16 %g3, ptr %d3, align 2
  ret void
}
