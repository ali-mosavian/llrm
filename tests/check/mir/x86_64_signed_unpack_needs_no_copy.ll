; RUN: llrm-llc --no-midend -O2 -S -o /dev/stdout %s
; A signed unpack copied its source to fill the lane the shift drops (one
; instruction a turn over pin llc in the word-to-float interleaved loop); the
; pin leaves that operand undefined.
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

define void @f(ptr %p, ptr %r) {
  %a = load <8 x i16>, ptr %p, align 16
  %z = sext <8 x i16> %a to <8 x i32>
  store <8 x i32> %z, ptr %r, align 16
  ret void
}

; CHECK-LABEL: f proc
; CHECK: movaps xmm0, xmmword ptr [rdi]
; CHECK-NOT: movaps xmm1, xmm0
; CHECK: movaps xmmword ptr
