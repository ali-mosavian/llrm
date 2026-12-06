; tryToUnfoldSelectInCurrBB: a select of the integers 1 and 0 (not a logical and/or: its type is not i1) on a compare of a phi of constants becomes a branch.
define i64 @f(i1 %k) {
entry:
  br i1 %k, label %b1, label %b2

b1:
  br label %bb

b2:
  br label %bb

bb:
  %p = phi i32 [ 2, %b1 ], [ 1, %b2 ]
  %c = icmp eq i32 %p, 2
  %s = select i1 %c, i64 1, i64 0
  ret i64 %s
}
