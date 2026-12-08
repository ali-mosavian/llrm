target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16"
declare void @a()
declare void @b()
declare void @c()
declare void @d()
declare i32 @next()
define void @f(i32 %n) {
entry:
  br label %head
head:
  %v = call i32 @next()
  %odd = icmp eq i32 %v, 7
  br i1 %odd, label %one, label %two
one:
  call void @a()
  br label %dispatch
two:
  %z = icmp eq i32 %v, 9
  br i1 %z, label %three, label %four
three:
  call void @b()
  br label %dispatch
four:
  %m = and i32 %v, 3
  br label %dispatch
dispatch:
  %k = phi i32 [ 2, %one ], [ 1, %three ], [ %m, %four ]
  switch i32 %k, label %never [
    i32 0, label %c0
    i32 1, label %c1
    i32 2, label %c2
    i32 3, label %c3
    i32 4, label %done
  ]
c0:
  call void @a()
  br label %head
c1:
  call void @b()
  br label %head
c2:
  call void @c()
  br label %head
c3:
  call void @d()
  br label %head
never:
  unreachable
done:
  ret void
}
