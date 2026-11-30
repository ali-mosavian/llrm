@g = internal global i32 0, align 4

define void @f() {
  %1 = load i32, ptr @g, align 4
  %2 = add i32 %1, 1
  store atomic i32 %2, ptr @g release, align 4
  ret void
}

define i32 @r() {
  %1 = load atomic i32, ptr @g acquire, align 4
  ret i32 %1
}
