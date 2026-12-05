define i64 @f(i1 %k) {
entry:
  br i1 %k, label %0, label %1

0:
  br label %1

1:
  %2 = phi i64 [ 1, %0 ], [ 0, %entry ]
  ret i64 %2
}
