; RUN: llrm-llc -O2 -S -o /dev/stdout %s
; A sum over a run-time count is unrolled four times, as the pin does: the carried `addsd` bounds a trip, and the copies
; still drop the counter and branch of three trips in four (loop_countdown_sum -O2: 459,672 instructions, pin 442,615).
; DEVIATE RU-REC vetoed it (clocks), so the loop kept one `addsd` and a branch a trip.
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

define double @sum(ptr %p, i64 %n) {
entry:
  %e = icmp eq i64 %n, 0
  br i1 %e, label %out, label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %i1, %loop ]
  %s = phi double [ 0.0, %entry ], [ %s1, %loop ]
  %a = getelementptr double, ptr %p, i64 %i
  %v = load double, ptr %a
  %s1 = fadd double %v, %s
  %i1 = add i64 %i, 1
  %d = icmp eq i64 %i1, %n
  br i1 %d, label %out, label %loop
out:
  %r = phi double [ 0.0, %entry ], [ %s1, %loop ]
  ret double %r
}

; CHECK-LABEL: sum proc
; CHECK: addsd
; CHECK: addsd
; CHECK: addsd
; CHECK: addsd
; CHECK-NEXT: add
; CHECK: jne
