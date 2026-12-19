target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

declare fp128 @fx(fp128, fp128)

define float @f(float %a, float %b) optsize {
  %x = fpext float %a to fp128
  %y = fpext float %b to fp128
  %r = call fp128 @fx(fp128 %x, fp128 %y)
  %t = fptrunc fp128 %r to float
  ret float %t
}
