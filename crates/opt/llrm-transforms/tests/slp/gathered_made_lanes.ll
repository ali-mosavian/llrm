target datalayout = "e-m:e-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
define void @f(ptr %p, ptr %a, ptr %b, i32 %y) {
entry:
  %pa0 = getelementptr inbounds i32, ptr %a, i64 0
  %pb0 = getelementptr inbounds i32, ptr %b, i64 0
  %a0 = load i32, ptr %pa0, align 4
  %b0 = load i32, ptr %pb0, align 4
  %s0 = add i32 %a0, %b0
  %pa1 = getelementptr inbounds i32, ptr %a, i64 1
  %pb1 = getelementptr inbounds i32, ptr %b, i64 1
  %a1 = load i32, ptr %pa1, align 4
  %b1 = load i32, ptr %pb1, align 4
  %s1 = add i32 %a1, %b1
  %pa2 = getelementptr inbounds i32, ptr %a, i64 2
  %pb2 = getelementptr inbounds i32, ptr %b, i64 2
  %a2 = load i32, ptr %pa2, align 4
  %b2 = load i32, ptr %pb2, align 4
  %s2 = add i32 %a2, %b2
  %pa3 = getelementptr inbounds i32, ptr %a, i64 3
  %pb3 = getelementptr inbounds i32, ptr %b, i64 3
  %a3 = load i32, ptr %pa3, align 4
  %b3 = load i32, ptr %pb3, align 4
  %s3 = add i32 %a3, %b3
  %r0 = mul i32 %s0, %s1
  %r1 = mul i32 %s1, %s2
  %r2 = mul i32 %s2, %s3
  %r3 = mul i32 %s3, %y
  store i32 %r0, ptr %p, align 4
  %p1 = getelementptr inbounds i32, ptr %p, i64 1
  store i32 %r1, ptr %p1, align 4
  %p2 = getelementptr inbounds i32, ptr %p, i64 2
  store i32 %r2, ptr %p2, align 4
  %p3 = getelementptr inbounds i32, ptr %p, i64 3
  store i32 %r3, ptr %p3, align 4
  ret void
}
