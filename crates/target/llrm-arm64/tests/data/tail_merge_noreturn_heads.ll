; Two arms that call the noreturn `failw` with different codes (60, 58) share the call; each arm's own `movz` must still reach it.
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"
declare fastcc void @failw(ptr, i8, i8, ptr) noreturn
define void @f(ptr %sc, i32 %x) {
entry:
  %c = icmp eq i32 %x, 1
  br i1 %c, label %a, label %b
a:
  call fastcc void @failw(ptr %sc, i8 60, i8 0, ptr null) noreturn
  unreachable
b:
  %d = icmp eq i32 %x, 2
  br i1 %d, label %c1, label %e
c1:
  call fastcc void @failw(ptr %sc, i8 58, i8 0, ptr null) noreturn
  unreachable
e:
  ret void
}
