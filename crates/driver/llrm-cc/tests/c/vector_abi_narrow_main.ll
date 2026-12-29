target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"
declare i32 @printf(ptr, ...)
@fmt = private constant [7 x i8] c"%s %d\0A\00"
declare <2 x i8> @sum_v2i8(<2 x i8>, <2 x i8>, <2 x i8>, <2 x i8>, <2 x i8>, <2 x i8>, <2 x i8>, <2 x i8>, <2 x i8>, <2 x i8>)
declare <2 x i8> @constant_v2i8()
@n_v2i8 = private constant [5 x i8] c"v2i8\00"
define i32 @check_v2i8() noinline {
  %s = call <2 x i8> @sum_v2i8(<2 x i8> <i8 1, i8 2>, <2 x i8> <i8 4, i8 5>, <2 x i8> <i8 7, i8 8>, <2 x i8> <i8 10, i8 11>, <2 x i8> <i8 13, i8 14>, <2 x i8> <i8 16, i8 17>, <2 x i8> <i8 19, i8 20>, <2 x i8> <i8 22, i8 23>, <2 x i8> <i8 25, i8 26>, <2 x i8> <i8 28, i8 29>)
  %c = call <2 x i8> @constant_v2i8()
  %r = add <2 x i8> %s, %c
  %e0 = extractelement <2 x i8> %r, i32 0
  %w0 = zext i8 %e0 to i32
  %m0 = mul i32 0, 31
  %z0 = add i32 %m0, %w0
  %e1 = extractelement <2 x i8> %r, i32 1
  %w1 = zext i8 %e1 to i32
  %m1 = mul i32 %z0, 31
  %z1 = add i32 %m1, %w1
  ret i32 %z1
}
declare <4 x i8> @sum_v4i8(<4 x i8>, <4 x i8>, <4 x i8>, <4 x i8>, <4 x i8>, <4 x i8>, <4 x i8>, <4 x i8>, <4 x i8>, <4 x i8>)
declare <4 x i8> @constant_v4i8()
@n_v4i8 = private constant [5 x i8] c"v4i8\00"
define i32 @check_v4i8() noinline {
  %s = call <4 x i8> @sum_v4i8(<4 x i8> <i8 1, i8 2, i8 3, i8 4>, <4 x i8> <i8 4, i8 5, i8 6, i8 7>, <4 x i8> <i8 7, i8 8, i8 9, i8 10>, <4 x i8> <i8 10, i8 11, i8 12, i8 13>, <4 x i8> <i8 13, i8 14, i8 15, i8 16>, <4 x i8> <i8 16, i8 17, i8 18, i8 19>, <4 x i8> <i8 19, i8 20, i8 21, i8 22>, <4 x i8> <i8 22, i8 23, i8 24, i8 25>, <4 x i8> <i8 25, i8 26, i8 27, i8 28>, <4 x i8> <i8 28, i8 29, i8 30, i8 31>)
  %c = call <4 x i8> @constant_v4i8()
  %r = add <4 x i8> %s, %c
  %e0 = extractelement <4 x i8> %r, i32 0
  %w0 = zext i8 %e0 to i32
  %m0 = mul i32 0, 31
  %z0 = add i32 %m0, %w0
  %e1 = extractelement <4 x i8> %r, i32 1
  %w1 = zext i8 %e1 to i32
  %m1 = mul i32 %z0, 31
  %z1 = add i32 %m1, %w1
  %e2 = extractelement <4 x i8> %r, i32 2
  %w2 = zext i8 %e2 to i32
  %m2 = mul i32 %z1, 31
  %z2 = add i32 %m2, %w2
  %e3 = extractelement <4 x i8> %r, i32 3
  %w3 = zext i8 %e3 to i32
  %m3 = mul i32 %z2, 31
  %z3 = add i32 %m3, %w3
  ret i32 %z3
}
declare <8 x i8> @sum_v8i8(<8 x i8>, <8 x i8>, <8 x i8>, <8 x i8>, <8 x i8>, <8 x i8>, <8 x i8>, <8 x i8>, <8 x i8>, <8 x i8>)
declare <8 x i8> @constant_v8i8()
@n_v8i8 = private constant [5 x i8] c"v8i8\00"
define i32 @check_v8i8() noinline {
  %s = call <8 x i8> @sum_v8i8(<8 x i8> <i8 1, i8 2, i8 3, i8 4, i8 5, i8 6, i8 7, i8 8>, <8 x i8> <i8 4, i8 5, i8 6, i8 7, i8 8, i8 9, i8 10, i8 11>, <8 x i8> <i8 7, i8 8, i8 9, i8 10, i8 11, i8 12, i8 13, i8 14>, <8 x i8> <i8 10, i8 11, i8 12, i8 13, i8 14, i8 15, i8 16, i8 17>, <8 x i8> <i8 13, i8 14, i8 15, i8 16, i8 17, i8 18, i8 19, i8 20>, <8 x i8> <i8 16, i8 17, i8 18, i8 19, i8 20, i8 21, i8 22, i8 23>, <8 x i8> <i8 19, i8 20, i8 21, i8 22, i8 23, i8 24, i8 25, i8 26>, <8 x i8> <i8 22, i8 23, i8 24, i8 25, i8 26, i8 27, i8 28, i8 29>, <8 x i8> <i8 25, i8 26, i8 27, i8 28, i8 29, i8 30, i8 31, i8 32>, <8 x i8> <i8 28, i8 29, i8 30, i8 31, i8 32, i8 33, i8 34, i8 35>)
  %c = call <8 x i8> @constant_v8i8()
  %r = add <8 x i8> %s, %c
  %e0 = extractelement <8 x i8> %r, i32 0
  %w0 = zext i8 %e0 to i32
  %m0 = mul i32 0, 31
  %z0 = add i32 %m0, %w0
  %e1 = extractelement <8 x i8> %r, i32 1
  %w1 = zext i8 %e1 to i32
  %m1 = mul i32 %z0, 31
  %z1 = add i32 %m1, %w1
  %e2 = extractelement <8 x i8> %r, i32 2
  %w2 = zext i8 %e2 to i32
  %m2 = mul i32 %z1, 31
  %z2 = add i32 %m2, %w2
  %e3 = extractelement <8 x i8> %r, i32 3
  %w3 = zext i8 %e3 to i32
  %m3 = mul i32 %z2, 31
  %z3 = add i32 %m3, %w3
  %e4 = extractelement <8 x i8> %r, i32 4
  %w4 = zext i8 %e4 to i32
  %m4 = mul i32 %z3, 31
  %z4 = add i32 %m4, %w4
  %e5 = extractelement <8 x i8> %r, i32 5
  %w5 = zext i8 %e5 to i32
  %m5 = mul i32 %z4, 31
  %z5 = add i32 %m5, %w5
  %e6 = extractelement <8 x i8> %r, i32 6
  %w6 = zext i8 %e6 to i32
  %m6 = mul i32 %z5, 31
  %z6 = add i32 %m6, %w6
  %e7 = extractelement <8 x i8> %r, i32 7
  %w7 = zext i8 %e7 to i32
  %m7 = mul i32 %z6, 31
  %z7 = add i32 %m7, %w7
  ret i32 %z7
}
declare <2 x i16> @sum_v2i16(<2 x i16>, <2 x i16>, <2 x i16>, <2 x i16>, <2 x i16>, <2 x i16>, <2 x i16>, <2 x i16>, <2 x i16>, <2 x i16>)
declare <2 x i16> @constant_v2i16()
@n_v2i16 = private constant [6 x i8] c"v2i16\00"
define i32 @check_v2i16() noinline {
  %s = call <2 x i16> @sum_v2i16(<2 x i16> <i16 1, i16 2>, <2 x i16> <i16 4, i16 5>, <2 x i16> <i16 7, i16 8>, <2 x i16> <i16 10, i16 11>, <2 x i16> <i16 13, i16 14>, <2 x i16> <i16 16, i16 17>, <2 x i16> <i16 19, i16 20>, <2 x i16> <i16 22, i16 23>, <2 x i16> <i16 25, i16 26>, <2 x i16> <i16 28, i16 29>)
  %c = call <2 x i16> @constant_v2i16()
  %r = add <2 x i16> %s, %c
  %e0 = extractelement <2 x i16> %r, i32 0
  %w0 = zext i16 %e0 to i32
  %m0 = mul i32 0, 31
  %z0 = add i32 %m0, %w0
  %e1 = extractelement <2 x i16> %r, i32 1
  %w1 = zext i16 %e1 to i32
  %m1 = mul i32 %z0, 31
  %z1 = add i32 %m1, %w1
  ret i32 %z1
}
declare <4 x i16> @sum_v4i16(<4 x i16>, <4 x i16>, <4 x i16>, <4 x i16>, <4 x i16>, <4 x i16>, <4 x i16>, <4 x i16>, <4 x i16>, <4 x i16>)
declare <4 x i16> @constant_v4i16()
@n_v4i16 = private constant [6 x i8] c"v4i16\00"
define i32 @check_v4i16() noinline {
  %s = call <4 x i16> @sum_v4i16(<4 x i16> <i16 1, i16 2, i16 3, i16 4>, <4 x i16> <i16 4, i16 5, i16 6, i16 7>, <4 x i16> <i16 7, i16 8, i16 9, i16 10>, <4 x i16> <i16 10, i16 11, i16 12, i16 13>, <4 x i16> <i16 13, i16 14, i16 15, i16 16>, <4 x i16> <i16 16, i16 17, i16 18, i16 19>, <4 x i16> <i16 19, i16 20, i16 21, i16 22>, <4 x i16> <i16 22, i16 23, i16 24, i16 25>, <4 x i16> <i16 25, i16 26, i16 27, i16 28>, <4 x i16> <i16 28, i16 29, i16 30, i16 31>)
  %c = call <4 x i16> @constant_v4i16()
  %r = add <4 x i16> %s, %c
  %e0 = extractelement <4 x i16> %r, i32 0
  %w0 = zext i16 %e0 to i32
  %m0 = mul i32 0, 31
  %z0 = add i32 %m0, %w0
  %e1 = extractelement <4 x i16> %r, i32 1
  %w1 = zext i16 %e1 to i32
  %m1 = mul i32 %z0, 31
  %z1 = add i32 %m1, %w1
  %e2 = extractelement <4 x i16> %r, i32 2
  %w2 = zext i16 %e2 to i32
  %m2 = mul i32 %z1, 31
  %z2 = add i32 %m2, %w2
  %e3 = extractelement <4 x i16> %r, i32 3
  %w3 = zext i16 %e3 to i32
  %m3 = mul i32 %z2, 31
  %z3 = add i32 %m3, %w3
  ret i32 %z3
}
declare <2 x i32> @sum_v2i32(<2 x i32>, <2 x i32>, <2 x i32>, <2 x i32>, <2 x i32>, <2 x i32>, <2 x i32>, <2 x i32>, <2 x i32>, <2 x i32>)
declare <2 x i32> @constant_v2i32()
@n_v2i32 = private constant [6 x i8] c"v2i32\00"
define i32 @check_v2i32() noinline {
  %s = call <2 x i32> @sum_v2i32(<2 x i32> <i32 1, i32 2>, <2 x i32> <i32 4, i32 5>, <2 x i32> <i32 7, i32 8>, <2 x i32> <i32 10, i32 11>, <2 x i32> <i32 13, i32 14>, <2 x i32> <i32 16, i32 17>, <2 x i32> <i32 19, i32 20>, <2 x i32> <i32 22, i32 23>, <2 x i32> <i32 25, i32 26>, <2 x i32> <i32 28, i32 29>)
  %c = call <2 x i32> @constant_v2i32()
  %r = add <2 x i32> %s, %c
  %e0 = extractelement <2 x i32> %r, i32 0
  %w0 = add i32 %e0, 0
  %m0 = mul i32 0, 31
  %z0 = add i32 %m0, %w0
  %e1 = extractelement <2 x i32> %r, i32 1
  %w1 = add i32 %e1, 0
  %m1 = mul i32 %z0, 31
  %z1 = add i32 %m1, %w1
  ret i32 %z1
}
declare <2 x float> @sum_v2f32(<2 x float>, <2 x float>, <2 x float>, <2 x float>, <2 x float>, <2 x float>, <2 x float>, <2 x float>, <2 x float>, <2 x float>)
declare <2 x float> @constant_v2f32()
@n_v2f32 = private constant [6 x i8] c"v2f32\00"
define i32 @check_v2f32() noinline {
  %s = call <2 x float> @sum_v2f32(<2 x float> <float 1.0, float 2.0>, <2 x float> <float 4.0, float 5.0>, <2 x float> <float 7.0, float 8.0>, <2 x float> <float 10.0, float 11.0>, <2 x float> <float 13.0, float 14.0>, <2 x float> <float 16.0, float 17.0>, <2 x float> <float 19.0, float 20.0>, <2 x float> <float 22.0, float 23.0>, <2 x float> <float 25.0, float 26.0>, <2 x float> <float 28.0, float 29.0>)
  %c = call <2 x float> @constant_v2f32()
  %r = fadd <2 x float> %s, %c
  %e0 = extractelement <2 x float> %r, i32 0
  %w0 = fptosi float %e0 to i32
  %m0 = mul i32 0, 31
  %z0 = add i32 %m0, %w0
  %e1 = extractelement <2 x float> %r, i32 1
  %w1 = fptosi float %e1 to i32
  %m1 = mul i32 %z0, 31
  %z1 = add i32 %m1, %w1
  ret i32 %z1
}
define i32 @main() {
  %v0 = call i32 @check_v2i8()
  %p0 = call i32 (ptr, ...) @printf(ptr @fmt, ptr @n_v2i8, i32 %v0)
  %v1 = call i32 @check_v4i8()
  %p1 = call i32 (ptr, ...) @printf(ptr @fmt, ptr @n_v4i8, i32 %v1)
  %v2 = call i32 @check_v8i8()
  %p2 = call i32 (ptr, ...) @printf(ptr @fmt, ptr @n_v8i8, i32 %v2)
  %v3 = call i32 @check_v2i16()
  %p3 = call i32 (ptr, ...) @printf(ptr @fmt, ptr @n_v2i16, i32 %v3)
  %v4 = call i32 @check_v4i16()
  %p4 = call i32 (ptr, ...) @printf(ptr @fmt, ptr @n_v4i16, i32 %v4)
  %v5 = call i32 @check_v2i32()
  %p5 = call i32 (ptr, ...) @printf(ptr @fmt, ptr @n_v2i32, i32 %v5)
  %v6 = call i32 @check_v2f32()
  %p6 = call i32 (ptr, ...) @printf(ptr @fmt, ptr @n_v2f32, i32 %v6)
  ret i32 0
}
