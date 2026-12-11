target datalayout = "e-m:e-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
define void @f(ptr %p, ptr %x, ptr %y, ptr %z) {
entry:
  %xp0 = getelementptr inbounds i32, ptr %x, i64 0
  %yp0 = getelementptr inbounds i32, ptr %y, i64 0
  %pp0 = getelementptr inbounds i32, ptr %p, i64 0
  %xa0 = load i32, ptr %xp0, align 4
  %ya0 = load i32, ptr %yp0, align 4
  %s0 = add i32 %xa0, %ya0
  %xp1 = getelementptr inbounds i32, ptr %x, i64 1
  %yp1 = getelementptr inbounds i32, ptr %y, i64 1
  %pp1 = getelementptr inbounds i32, ptr %p, i64 1
  %xa1 = load i32, ptr %xp1, align 4
  %ya1 = load i32, ptr %yp1, align 4
  %s1 = add i32 %xa1, %ya1
  %xp2 = getelementptr inbounds i32, ptr %x, i64 2
  %yp2 = getelementptr inbounds i32, ptr %y, i64 2
  %pp2 = getelementptr inbounds i32, ptr %p, i64 2
  %xa2 = load i32, ptr %xp2, align 4
  %ya2 = load i32, ptr %yp2, align 4
  %s2 = add i32 %xa2, %ya2
  %xp3 = getelementptr inbounds i32, ptr %x, i64 3
  %yp3 = getelementptr inbounds i32, ptr %y, i64 3
  %pp3 = getelementptr inbounds i32, ptr %p, i64 3
  %xa3 = load i32, ptr %xp3, align 4
  %ya3 = load i32, ptr %yp3, align 4
  %s3 = add i32 %xa3, %ya3
  %ld = load i32, ptr %z, align 4
  %r0 = add i32 %s0, %ld
  store i32 %r0, ptr %pp0, align 4
  %r1 = add i32 %s1, %s1
  store i32 %r1, ptr %pp1, align 4
  %r2 = add i32 %s2, %s2
  store i32 %r2, ptr %pp2, align 4
  %r3 = add i32 %s3, %s3
  store i32 %r3, ptr %pp3, align 4
  ret void
}
