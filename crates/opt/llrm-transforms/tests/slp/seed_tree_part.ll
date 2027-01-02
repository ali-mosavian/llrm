target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"

define void @f(ptr noalias %d, ptr noalias %s, i64 %a, i64 %b) {
entry:
  %s1 = getelementptr i64, ptr %s, i64 1
  %d1 = getelementptr i64, ptr %d, i64 1
  %x0 = load i64, ptr %s
  %x1 = load i64, ptr %s1
  %q0 = sdiv i64 %x0, 512
  %q1 = sdiv i64 %x1, 512
  %p0 = mul i64 %q0, %a
  %p1 = mul i64 %q1, %b
  store i64 %p0, ptr %d
  store i64 %p1, ptr %d1
  ret void
}
