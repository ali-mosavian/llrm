; `main` reaches `used`, `used_words` and `used_zeros`; `unused` reaches the rest. Each of the two switches is a jump table.
@used_words = dso_local constant [4 x i32] [i32 11, i32 22, i32 33, i32 44], align 4
@used_zeros = dso_local global [4 x i32] zeroinitializer, align 4
@unused_words = dso_local constant [4 x i32] [i32 55, i32 66, i32 77, i32 88], align 4
@unused_state = dso_local global [2 x i32] [i32 1, i32 2], align 4
@unused_zeros = dso_local global [4 x i32] zeroinitializer, align 4
declare void @f0()
declare void @f1()
declare void @f2()
declare void @f3()
declare void @f4()
declare void @f5()
declare void @f6()
declare void @f7()
declare void @f8()
declare void @f9()
define dso_local i32 @used(i32 %x) noinline {
  switch i32 %x, label %d [
    i32 0, label %l0
    i32 1, label %l1
    i32 2, label %l2
    i32 3, label %l3
    i32 4, label %l4
    i32 5, label %l5
    i32 6, label %l6
    i32 7, label %l7
    i32 8, label %l8
    i32 9, label %l9
  ]
l0:
  call void @f0()
  br label %d
l1:
  call void @f1()
  br label %d
l2:
  call void @f2()
  br label %d
l3:
  call void @f3()
  br label %d
l4:
  call void @f4()
  br label %d
l5:
  call void @f5()
  br label %d
l6:
  call void @f6()
  br label %d
l7:
  call void @f7()
  br label %d
l8:
  call void @f8()
  br label %d
l9:
  call void @f9()
  br label %d
d:
  %p0 = getelementptr inbounds [4 x i32], ptr @used_words, i64 0, i64 1
  %v0 = load volatile i32, ptr %p0, align 4
  %s0 = add i32 %x, %v0
  %p1 = getelementptr inbounds [4 x i32], ptr @used_zeros, i64 0, i64 1
  %v1 = load volatile i32, ptr %p1, align 4
  %s1 = add i32 %s0, %v1
  ret i32 %s1
}
define dso_local i32 @unused(i32 %x) noinline {
  switch i32 %x, label %d [
    i32 0, label %l0
    i32 1, label %l1
    i32 2, label %l2
    i32 3, label %l3
    i32 4, label %l4
    i32 5, label %l5
    i32 6, label %l6
    i32 7, label %l7
    i32 8, label %l8
    i32 9, label %l9
  ]
l0:
  call void @f0()
  br label %d
l1:
  call void @f1()
  br label %d
l2:
  call void @f2()
  br label %d
l3:
  call void @f3()
  br label %d
l4:
  call void @f4()
  br label %d
l5:
  call void @f5()
  br label %d
l6:
  call void @f6()
  br label %d
l7:
  call void @f7()
  br label %d
l8:
  call void @f8()
  br label %d
l9:
  call void @f9()
  br label %d
d:
  %p0 = getelementptr inbounds [4 x i32], ptr @unused_words, i64 0, i64 1
  %v0 = load volatile i32, ptr %p0, align 4
  %s0 = add i32 %x, %v0
  %p1 = getelementptr inbounds [2 x i32], ptr @unused_state, i64 0, i64 1
  %v1 = load volatile i32, ptr %p1, align 4
  %s1 = add i32 %s0, %v1
  %p2 = getelementptr inbounds [4 x i32], ptr @unused_zeros, i64 0, i64 1
  %v2 = load volatile i32, ptr %p2, align 4
  %s2 = add i32 %s1, %v2
  ret i32 %s2
}
define dso_local i32 @main(i32 %x) {
  %r = call i32 @used(i32 %x)
  %t = add i32 %r, 1
  ret i32 %t
}
