; RUN: llrm-llc --no-midend -O2 -S -o /dev/stdout %s
; A boolean vector past sixteen lanes had no type: a `<32 x i16>` compare was
; refused ("vector with no register class"), its logic "split extension", and
; one carried across blocks the same.
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

define void @compare(ptr %p, ptr %q, ptr %r) {
  %a = load <32 x i16>, ptr %p, align 16
  %b = load <32 x i16>, ptr %q, align 16
  %c = icmp sgt <32 x i16> %a, %b
  %s = sext <32 x i1> %c to <32 x i8>
  store <32 x i8> %s, ptr %r, align 16
  ret void
}

define void @logic(ptr %p, ptr %q, ptr %r) {
  %a = load <32 x i16>, ptr %p, align 16
  %b = load <32 x i16>, ptr %q, align 16
  %c = icmp sgt <32 x i16> %a, %b
  %e = icmp eq <32 x i16> %a, %b
  %o = or <32 x i1> %c, %e
  %s = sext <32 x i1> %o to <32 x i8>
  store <32 x i8> %s, ptr %r, align 16
  ret void
}

define void @across(ptr %p, ptr %q, ptr %r, i32 %flag) {
entry:
  %a = load <32 x i16>, ptr %p, align 16
  %b = load <32 x i16>, ptr %q, align 16
  %c = icmp sgt <32 x i16> %a, %b
  %e = icmp eq <32 x i16> %a, %b
  %t = icmp eq i32 %flag, 0
  br i1 %t, label %x, label %y
x:
  br label %m
y:
  br label %m
m:
  %h = phi <32 x i1> [ %c, %x ], [ %e, %y ]
  %s = sext <32 x i1> %h to <32 x i8>
  store <32 x i8> %s, ptr %r, align 16
  ret void
}

define void @pick(ptr %p, ptr %q, ptr %r, i32 %flag) {
  %a = load <32 x i16>, ptr %p, align 16
  %b = load <32 x i16>, ptr %q, align 16
  %c = icmp sgt <32 x i16> %a, %b
  %e = icmp eq <32 x i16> %a, %b
  %t = icmp eq i32 %flag, 0
  %h = select i1 %t, <32 x i1> %c, <32 x i1> %e
  %s = sext <32 x i1> %h to <32 x i8>
  store <32 x i8> %s, ptr %r, align 16
  ret void
}

; CHECK-LABEL: compare proc
; CHECK: pcmpgtw
; CHECK: packsswb
; CHECK-LABEL: logic proc
; CHECK: packsswb
; CHECK-LABEL: across proc
; CHECK-NOT: byte ptr
; CHECK: packsswb
; CHECK-LABEL: pick proc
; CHECK: packsswb
