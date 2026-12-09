target datalayout = "e-m:o-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "arm64-apple-macosx"
define <4 x i32> @g(<4 x i32> %a0, <4 x i32> %a1, <4 x i32> %a2, <4 x i32> %a3, <4 x i32> %a4, <4 x i32> %a5, <4 x i32> %a6, <4 x i32> %a7, <2 x i32> %d, <4 x i32> %q, i8 %c, <2 x i32> %e) {
  %r = add <4 x i32> %a0, %q
  %s = add <4 x i32> %r, %a7
  %t = zext <2 x i32> %d to <2 x i64>
  %u = zext <2 x i32> %e to <2 x i64>
  %v = add <2 x i64> %t, %u
  %w = bitcast <2 x i64> %v to <4 x i32>
  %x = add <4 x i32> %s, %w
  ret <4 x i32> %x
}
define float @f(float %a0, float %a1, float %a2, float %a3, float %a4, float %a5, float %a6, [4 x float] %h, float %z) {
  %p = extractvalue [4 x float] %h, 3
  %r = fadd float %p, %z
  ret float %r
}
