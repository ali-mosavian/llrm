target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"

define <8 x i16> @widened(ptr %a, i16 %c, i16 %d) {
  %a1 = getelementptr inbounds i16, ptr %a, i64 1
  %x0 = load i16, ptr %a, align 2
  %x1 = load i16, ptr %a1, align 2
  %m0 = and i16 %x0, 127
  %m1 = and i16 %x1, 1
  %v0 = insertelement <8 x i16> poison, i16 %m0, i64 0
  %v1 = insertelement <8 x i16> %v0, i16 %m1, i64 1
  %v2 = insertelement <8 x i16> %v1, i16 %c, i64 2
  %v3 = insertelement <8 x i16> %v2, i16 %d, i64 3
  %v4 = insertelement <8 x i16> %v3, i16 %c, i64 4
  %v5 = insertelement <8 x i16> %v4, i16 %d, i64 5
  %v6 = insertelement <8 x i16> %v5, i16 %c, i64 6
  %v7 = insertelement <8 x i16> %v6, i16 %d, i64 7
  ret <8 x i16> %v7
}
