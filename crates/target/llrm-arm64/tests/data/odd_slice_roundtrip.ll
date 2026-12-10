target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

; A 6-byte struct copied through a local: the i48 store into an i64 slot and
; the i64 reload of it.
define void @f(ptr %p, i64 %v) {
  %s = alloca i64, align 8
  %t = trunc i64 %v to i48
  store i48 %t, ptr %s, align 8
  %l = load i64, ptr %s, align 8
  %t2 = trunc i64 %l to i48
  store i48 %t2, ptr %p, align 1
  ret void
}
