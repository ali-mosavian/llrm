target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"

define i64 @f(i1 %c, i64 %a, i64 %b) {
entry:
  br i1 %c, label %then, label %join

then:
  %ak = mul i64 %a, 3
  %aq = sdiv i64 %ak, 512
  %xa = add i64 0, %aq
  %bk = mul i64 %b, 3
  %bq = sdiv i64 %bk, 512
  %ya = add i64 0, %bq
  br label %join

join:
  %xs = phi i64 [ %xa, %then ], [ 0, %entry ]
  %ys = phi i64 [ %ya, %then ], [ 0, %entry ]
  ret i64 0
}
