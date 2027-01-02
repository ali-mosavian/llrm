; `sum_*`: ten vectors narrower than a register, the last two on the stack.
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"
define <2 x i8> @sum_v2i8(<2 x i8> %a0, <2 x i8> %a1, <2 x i8> %a2, <2 x i8> %a3, <2 x i8> %a4, <2 x i8> %a5, <2 x i8> %a6, <2 x i8> %a7, <2 x i8> %a8, <2 x i8> %a9) noinline {
  %s1 = add <2 x i8> %a0, %a1
  %s2 = add <2 x i8> %s1, %a2
  %s3 = add <2 x i8> %s2, %a3
  %s4 = add <2 x i8> %s3, %a4
  %s5 = add <2 x i8> %s4, %a5
  %s6 = add <2 x i8> %s5, %a6
  %s7 = add <2 x i8> %s6, %a7
  %s8 = add <2 x i8> %s7, %a8
  %s9 = add <2 x i8> %s8, %a9
  ret <2 x i8> %s9
}
define <2 x i8> @constant_v2i8() noinline {
  ret <2 x i8> <i8 3, i8 4>
}
define <4 x i8> @sum_v4i8(<4 x i8> %a0, <4 x i8> %a1, <4 x i8> %a2, <4 x i8> %a3, <4 x i8> %a4, <4 x i8> %a5, <4 x i8> %a6, <4 x i8> %a7, <4 x i8> %a8, <4 x i8> %a9) noinline {
  %s1 = add <4 x i8> %a0, %a1
  %s2 = add <4 x i8> %s1, %a2
  %s3 = add <4 x i8> %s2, %a3
  %s4 = add <4 x i8> %s3, %a4
  %s5 = add <4 x i8> %s4, %a5
  %s6 = add <4 x i8> %s5, %a6
  %s7 = add <4 x i8> %s6, %a7
  %s8 = add <4 x i8> %s7, %a8
  %s9 = add <4 x i8> %s8, %a9
  ret <4 x i8> %s9
}
define <4 x i8> @constant_v4i8() noinline {
  ret <4 x i8> <i8 3, i8 4, i8 5, i8 6>
}
define <8 x i8> @sum_v8i8(<8 x i8> %a0, <8 x i8> %a1, <8 x i8> %a2, <8 x i8> %a3, <8 x i8> %a4, <8 x i8> %a5, <8 x i8> %a6, <8 x i8> %a7, <8 x i8> %a8, <8 x i8> %a9) noinline {
  %s1 = add <8 x i8> %a0, %a1
  %s2 = add <8 x i8> %s1, %a2
  %s3 = add <8 x i8> %s2, %a3
  %s4 = add <8 x i8> %s3, %a4
  %s5 = add <8 x i8> %s4, %a5
  %s6 = add <8 x i8> %s5, %a6
  %s7 = add <8 x i8> %s6, %a7
  %s8 = add <8 x i8> %s7, %a8
  %s9 = add <8 x i8> %s8, %a9
  ret <8 x i8> %s9
}
define <8 x i8> @constant_v8i8() noinline {
  ret <8 x i8> <i8 3, i8 4, i8 5, i8 6, i8 7, i8 8, i8 9, i8 10>
}
define <2 x i16> @sum_v2i16(<2 x i16> %a0, <2 x i16> %a1, <2 x i16> %a2, <2 x i16> %a3, <2 x i16> %a4, <2 x i16> %a5, <2 x i16> %a6, <2 x i16> %a7, <2 x i16> %a8, <2 x i16> %a9) noinline {
  %s1 = add <2 x i16> %a0, %a1
  %s2 = add <2 x i16> %s1, %a2
  %s3 = add <2 x i16> %s2, %a3
  %s4 = add <2 x i16> %s3, %a4
  %s5 = add <2 x i16> %s4, %a5
  %s6 = add <2 x i16> %s5, %a6
  %s7 = add <2 x i16> %s6, %a7
  %s8 = add <2 x i16> %s7, %a8
  %s9 = add <2 x i16> %s8, %a9
  ret <2 x i16> %s9
}
define <2 x i16> @constant_v2i16() noinline {
  ret <2 x i16> <i16 3, i16 4>
}
define <4 x i16> @sum_v4i16(<4 x i16> %a0, <4 x i16> %a1, <4 x i16> %a2, <4 x i16> %a3, <4 x i16> %a4, <4 x i16> %a5, <4 x i16> %a6, <4 x i16> %a7, <4 x i16> %a8, <4 x i16> %a9) noinline {
  %s1 = add <4 x i16> %a0, %a1
  %s2 = add <4 x i16> %s1, %a2
  %s3 = add <4 x i16> %s2, %a3
  %s4 = add <4 x i16> %s3, %a4
  %s5 = add <4 x i16> %s4, %a5
  %s6 = add <4 x i16> %s5, %a6
  %s7 = add <4 x i16> %s6, %a7
  %s8 = add <4 x i16> %s7, %a8
  %s9 = add <4 x i16> %s8, %a9
  ret <4 x i16> %s9
}
define <4 x i16> @constant_v4i16() noinline {
  ret <4 x i16> <i16 3, i16 4, i16 5, i16 6>
}
define <2 x i32> @sum_v2i32(<2 x i32> %a0, <2 x i32> %a1, <2 x i32> %a2, <2 x i32> %a3, <2 x i32> %a4, <2 x i32> %a5, <2 x i32> %a6, <2 x i32> %a7, <2 x i32> %a8, <2 x i32> %a9) noinline {
  %s1 = add <2 x i32> %a0, %a1
  %s2 = add <2 x i32> %s1, %a2
  %s3 = add <2 x i32> %s2, %a3
  %s4 = add <2 x i32> %s3, %a4
  %s5 = add <2 x i32> %s4, %a5
  %s6 = add <2 x i32> %s5, %a6
  %s7 = add <2 x i32> %s6, %a7
  %s8 = add <2 x i32> %s7, %a8
  %s9 = add <2 x i32> %s8, %a9
  ret <2 x i32> %s9
}
define <2 x i32> @constant_v2i32() noinline {
  ret <2 x i32> <i32 3, i32 4>
}
define <2 x float> @sum_v2f32(<2 x float> %a0, <2 x float> %a1, <2 x float> %a2, <2 x float> %a3, <2 x float> %a4, <2 x float> %a5, <2 x float> %a6, <2 x float> %a7, <2 x float> %a8, <2 x float> %a9) noinline {
  %s1 = fadd <2 x float> %a0, %a1
  %s2 = fadd <2 x float> %s1, %a2
  %s3 = fadd <2 x float> %s2, %a3
  %s4 = fadd <2 x float> %s3, %a4
  %s5 = fadd <2 x float> %s4, %a5
  %s6 = fadd <2 x float> %s5, %a6
  %s7 = fadd <2 x float> %s6, %a7
  %s8 = fadd <2 x float> %s7, %a8
  %s9 = fadd <2 x float> %s8, %a9
  ret <2 x float> %s9
}
define <2 x float> @constant_v2f32() noinline {
  ret <2 x float> <float 3.0, float 4.0>
}
