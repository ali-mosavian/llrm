@flag = internal global i32 0, align 4
@data = internal global [16 x i32] zeroinitializer, align 16

define i32 @spin() {
  %1 = load atomic i32, ptr @flag acquire, align 4
  %2 = icmp eq i32 %1, 0
  br i1 %2, label %3, label %10

3:
  br label %4

4:
  %5 = phi i32 [ %7, %4 ], [ 0, %3 ]
  %6 = load i32, ptr @data, align 16
  %7 = add nsw i32 %6, %5
  %8 = load atomic i32, ptr @flag acquire, align 4
  %9 = icmp eq i32 %8, 0
  br i1 %9, label %4, label %10

10:
  %11 = phi i32 [ 0, %0 ], [ %7, %4 ]
  ret i32 %11
}

define void @publish(i32 %x) {
  store i32 %x, ptr @data, align 16
  store atomic i32 1, ptr @flag release, align 4
  ret void
}
