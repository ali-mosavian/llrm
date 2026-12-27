target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"

define void @last(ptr noalias %d, ptr noalias %t) {
  %t1 = getelementptr inbounds i32, ptr %t, i64 1
  %t2 = getelementptr inbounds i32, ptr %t, i64 2
  %t3 = getelementptr inbounds i32, ptr %t, i64 3
  %d1 = getelementptr inbounds i32, ptr %d, i64 1
  %d2 = getelementptr inbounds i32, ptr %d, i64 2
  %d3 = getelementptr inbounds i32, ptr %d, i64 3
  %x0 = load i32, ptr %t, align 4
  %m0 = and i32 %x0, 3
  %x1 = load i32, ptr %t1, align 4
  %m1 = and i32 %x1, 5
  %x2 = load i32, ptr %t2, align 4
  %m2 = and i32 %x2, 6
  %x3 = load i32, ptr %t3, align 4
  store i32 %m0, ptr %d, align 4
  store i32 %m1, ptr %d1, align 4
  store i32 %m2, ptr %d2, align 4
  store i32 %x3, ptr %d3, align 4
  ret void
}

define void @waits(ptr noalias %d, ptr noalias %t, i32 %k) {
  %t1 = getelementptr inbounds i32, ptr %t, i64 1
  %t2 = getelementptr inbounds i32, ptr %t, i64 2
  %d1 = getelementptr inbounds i32, ptr %d, i64 1
  %d2 = getelementptr inbounds i32, ptr %d, i64 2
  %d3 = getelementptr inbounds i32, ptr %d, i64 3
  %x0 = load i32, ptr %t, align 4
  %m0 = and i32 %x0, 3
  %x1 = load i32, ptr %t1, align 4
  %m1 = and i32 %x1, 5
  %x2 = load i32, ptr %t2, align 4
  %m2 = and i32 %x2, 6
  %y = xor i32 %m1, %k
  %x3 = mul i32 %y, %k
  store i32 %m0, ptr %d, align 4
  store i32 %m1, ptr %d1, align 4
  store i32 %m2, ptr %d2, align 4
  store i32 %x3, ptr %d3, align 4
  ret void
}
