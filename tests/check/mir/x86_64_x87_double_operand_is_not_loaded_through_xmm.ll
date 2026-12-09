; RUN: llrm-llc -Os --isel=dag -S -o /dev/stdout %s
; RUN: llrm-llc -O2 --isel=dag -S -o /dev/stdout %s
; QuickrBasic pfpu.c `scale10` (x86-64 -Os, 83 B against gcc's 63): `x * p10[p]` with `x` long double and `p10` a `double` table loaded the
; double with `movsd xmm0`, stored it to the red zone and `fmul`ed that, where the pin's `fpext (load)` -> `extload` fold and gcc give one
; `fmul qword ptr [table + index * 8]`. Only a constant address folded.
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@p10 = internal constant [4 x double] [double 1.0, double 10.0, double 100.0, double 1000.0]

define x86_fp80 @f(x86_fp80 %x, i32 %p) {
  %i = sext i32 %p to i64
  %a = getelementptr [4 x double], ptr @p10, i64 0, i64 %i
  %d = load double, ptr %a
  %e = fpext double %d to x86_fp80
  %r = fmul x86_fp80 %x, %e
  ret x86_fp80 %r
}

; CHECK-LABEL: f proc
; CHECK-NOT: movsd
; CHECK: fmul qword ptr [{{.*}}*8]
