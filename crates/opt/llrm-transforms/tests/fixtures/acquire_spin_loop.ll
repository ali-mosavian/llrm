@flag = internal global i32 0, align 4
@data = internal global i32 0, align 4

define i32 @wait() {
b0:
  br label %h

h:
  %s = phi i32 [ 0, %b0 ], [ %t, %h ]
  %v = load atomic i32, ptr @flag acquire, align 4
  %d = load i32, ptr @data, align 4
  %t = add i32 %s, %d
  %z = icmp eq i32 %v, 0
  br i1 %z, label %h, label %exit

exit:
  ret i32 %t
}

define void @publish(i32 %x) {
  store i32 %x, ptr @data, align 4
  store atomic i32 1, ptr @flag release, align 4
  ret void
}
