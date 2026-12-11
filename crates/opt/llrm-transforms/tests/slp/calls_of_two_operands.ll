target datalayout = "e-m:e-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
declare i32 @fib(i32)
define i32 @f() {
entry:
  %c9 = call i32 @fib(i32 9)
  %c8 = call i32 @fib(i32 8)
  %c7 = call i32 @fib(i32 7)
  %c6 = call i32 @fib(i32 6)
  %a0 = add i32 %c9, %c8
  %a1 = add i32 %c8, %c7
  %a2 = add i32 %c7, %c6
  %a3 = add i32 %c6, %c9
  %s0 = add i32 %a0, %a1
  %s1 = add i32 %a2, %a3
  %s = add i32 %s0, %s1
  ret i32 %s
}
