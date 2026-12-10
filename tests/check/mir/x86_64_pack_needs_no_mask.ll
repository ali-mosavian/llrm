; RUN: llrm-llc --no-midend -O2 -S -o /dev/stdout %s
; A truncation of lanes a saturating pack already keeps was masked or shifted
; first (`pslld`+`psrad` a register), where the pin only packs
; (`matchTruncateWithPACK`).
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

define void @signs(ptr %p, ptr %r) {
  %a = load <8 x i32>, ptr %p, align 16
  %s = ashr <8 x i32> %a, <i32 24, i32 24, i32 24, i32 24, i32 24, i32 24, i32 24, i32 24>
  %t = trunc <8 x i32> %s to <8 x i16>
  store <8 x i16> %t, ptr %r, align 16
  ret void
}

define void @zeros(ptr %p, ptr %r) {
  %a = load <8 x i32>, ptr %p, align 16
  %s = lshr <8 x i32> %a, <i32 24, i32 24, i32 24, i32 24, i32 24, i32 24, i32 24, i32 24>
  %t = trunc <8 x i32> %s to <8 x i16>
  store <8 x i16> %t, ptr %r, align 16
  ret void
}

; CHECK-LABEL: signs proc
; CHECK-NOT: pslld
; CHECK: packssdw
; CHECK-LABEL: zeros proc
; CHECK-NOT: pslld
; CHECK: packuswb
