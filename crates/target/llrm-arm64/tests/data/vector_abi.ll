target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <8 x i8> @add_v8i8(<8 x i8> noundef %0, <8 x i8> noundef %1) local_unnamed_addr #0 {
  %3 = add <8 x i8> %1, %0
  ret <8 x i8> %3
}

; Function Attrs: nounwind
define dso_local <8 x i8> @call_v8i8(<8 x i8> noundef %0, <8 x i8> noundef %1) local_unnamed_addr #1 {
  %3 = tail call <8 x i8> @gadd_v8i8(<8 x i8> noundef %0, <8 x i8> noundef %1) #4
  ret <8 x i8> %3
}

declare <8 x i8> @gadd_v8i8(<8 x i8> noundef, <8 x i8> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <8 x i8> @many_v8i8(<8 x i8> noundef %0, <8 x i8> noundef %1, <8 x i8> noundef %2, <8 x i8> noundef %3, <8 x i8> noundef %4, <8 x i8> noundef %5, <8 x i8> noundef %6, <8 x i8> noundef %7, <8 x i8> noundef %8, <8 x i8> noundef %9) local_unnamed_addr #0 {
  %11 = mul <8 x i8> %2, %1
  %12 = mul <8 x i8> %5, %4
  %13 = mul <8 x i8> %8, %7
  %14 = add <8 x i8> %11, %0
  %15 = add <8 x i8> %14, %12
  %16 = add <8 x i8> %3, %6
  %17 = add <8 x i8> %15, %13
  %18 = add <8 x i8> %16, %9
  %19 = sub <8 x i8> %17, %18
  ret <8 x i8> %19
}

; Function Attrs: nounwind
define dso_local <8 x i8> @call_many_v8i8(<8 x i8> noundef %0, <8 x i8> noundef %1, <8 x i8> noundef %2, <8 x i8> noundef %3, <8 x i8> noundef %4, <8 x i8> noundef %5, <8 x i8> noundef %6, <8 x i8> noundef %7, <8 x i8> noundef %8, <8 x i8> noundef %9) local_unnamed_addr #1 {
  %11 = tail call <8 x i8> @gmany_v8i8(<8 x i8> noundef %9, <8 x i8> noundef %8, <8 x i8> noundef %7, <8 x i8> noundef %6, <8 x i8> noundef %5, <8 x i8> noundef %4, <8 x i8> noundef %3, <8 x i8> noundef %2, <8 x i8> noundef %1, <8 x i8> noundef %0) #4
  ret <8 x i8> %11
}

declare <8 x i8> @gmany_v8i8(<8 x i8> noundef, <8 x i8> noundef, <8 x i8> noundef, <8 x i8> noundef, <8 x i8> noundef, <8 x i8> noundef, <8 x i8> noundef, <8 x i8> noundef, <8 x i8> noundef, <8 x i8> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local <8 x i8> @mix_v8i8(i64 noundef %0, <8 x i8> noundef %1, double noundef %2, <8 x i8> noundef %3, i32 noundef %4, <8 x i8> noundef %5) local_unnamed_addr #0 {
  %7 = add <8 x i8> %3, %1
  %8 = add <8 x i8> %7, %5
  %9 = zext i32 %4 to i64
  %10 = fptosi double %2 to i64
  %11 = add i64 %0, %10
  %12 = add i64 %11, %9
  %13 = extractelement <8 x i8> %8, i64 0
  %14 = trunc i64 %12 to i8
  %15 = add i8 %13, %14
  %16 = insertelement <8 x i8> %8, i8 %15, i64 0
  ret <8 x i8> %16
}

; Function Attrs: nounwind
define dso_local <8 x i8> @call_mix_v8i8(i64 noundef %0, <8 x i8> noundef %1, double noundef %2, <8 x i8> noundef %3, i32 noundef %4, <8 x i8> noundef %5) local_unnamed_addr #1 {
  %7 = tail call <8 x i8> @gmix_v8i8(i64 noundef %0, <8 x i8> noundef %1, double noundef %2, <8 x i8> noundef %3, i32 noundef %4, <8 x i8> noundef %5) #4
  ret <8 x i8> %7
}

declare <8 x i8> @gmix_v8i8(i64 noundef, <8 x i8> noundef, double noundef, <8 x i8> noundef, i32 noundef, <8 x i8> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <4 x i16> @add_v4i16(<4 x i16> noundef %0, <4 x i16> noundef %1) local_unnamed_addr #0 {
  %3 = add <4 x i16> %1, %0
  ret <4 x i16> %3
}

; Function Attrs: nounwind
define dso_local <4 x i16> @call_v4i16(<4 x i16> noundef %0, <4 x i16> noundef %1) local_unnamed_addr #1 {
  %3 = tail call <4 x i16> @gadd_v4i16(<4 x i16> noundef %0, <4 x i16> noundef %1) #4
  ret <4 x i16> %3
}

declare <4 x i16> @gadd_v4i16(<4 x i16> noundef, <4 x i16> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <4 x i16> @many_v4i16(<4 x i16> noundef %0, <4 x i16> noundef %1, <4 x i16> noundef %2, <4 x i16> noundef %3, <4 x i16> noundef %4, <4 x i16> noundef %5, <4 x i16> noundef %6, <4 x i16> noundef %7, <4 x i16> noundef %8, <4 x i16> noundef %9) local_unnamed_addr #0 {
  %11 = mul <4 x i16> %2, %1
  %12 = mul <4 x i16> %5, %4
  %13 = mul <4 x i16> %8, %7
  %14 = add <4 x i16> %11, %0
  %15 = add <4 x i16> %14, %12
  %16 = add <4 x i16> %3, %6
  %17 = add <4 x i16> %15, %13
  %18 = add <4 x i16> %16, %9
  %19 = sub <4 x i16> %17, %18
  ret <4 x i16> %19
}

; Function Attrs: nounwind
define dso_local <4 x i16> @call_many_v4i16(<4 x i16> noundef %0, <4 x i16> noundef %1, <4 x i16> noundef %2, <4 x i16> noundef %3, <4 x i16> noundef %4, <4 x i16> noundef %5, <4 x i16> noundef %6, <4 x i16> noundef %7, <4 x i16> noundef %8, <4 x i16> noundef %9) local_unnamed_addr #1 {
  %11 = tail call <4 x i16> @gmany_v4i16(<4 x i16> noundef %9, <4 x i16> noundef %8, <4 x i16> noundef %7, <4 x i16> noundef %6, <4 x i16> noundef %5, <4 x i16> noundef %4, <4 x i16> noundef %3, <4 x i16> noundef %2, <4 x i16> noundef %1, <4 x i16> noundef %0) #4
  ret <4 x i16> %11
}

declare <4 x i16> @gmany_v4i16(<4 x i16> noundef, <4 x i16> noundef, <4 x i16> noundef, <4 x i16> noundef, <4 x i16> noundef, <4 x i16> noundef, <4 x i16> noundef, <4 x i16> noundef, <4 x i16> noundef, <4 x i16> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local <4 x i16> @mix_v4i16(i64 noundef %0, <4 x i16> noundef %1, double noundef %2, <4 x i16> noundef %3, i32 noundef %4, <4 x i16> noundef %5) local_unnamed_addr #0 {
  %7 = add <4 x i16> %3, %1
  %8 = add <4 x i16> %7, %5
  %9 = zext i32 %4 to i64
  %10 = fptosi double %2 to i64
  %11 = add i64 %0, %10
  %12 = add i64 %11, %9
  %13 = extractelement <4 x i16> %8, i64 0
  %14 = trunc i64 %12 to i16
  %15 = add i16 %13, %14
  %16 = insertelement <4 x i16> %8, i16 %15, i64 0
  ret <4 x i16> %16
}

; Function Attrs: nounwind
define dso_local <4 x i16> @call_mix_v4i16(i64 noundef %0, <4 x i16> noundef %1, double noundef %2, <4 x i16> noundef %3, i32 noundef %4, <4 x i16> noundef %5) local_unnamed_addr #1 {
  %7 = tail call <4 x i16> @gmix_v4i16(i64 noundef %0, <4 x i16> noundef %1, double noundef %2, <4 x i16> noundef %3, i32 noundef %4, <4 x i16> noundef %5) #4
  ret <4 x i16> %7
}

declare <4 x i16> @gmix_v4i16(i64 noundef, <4 x i16> noundef, double noundef, <4 x i16> noundef, i32 noundef, <4 x i16> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <2 x i32> @add_v2i32(<2 x i32> noundef %0, <2 x i32> noundef %1) local_unnamed_addr #0 {
  %3 = add <2 x i32> %1, %0
  ret <2 x i32> %3
}

; Function Attrs: nounwind
define dso_local <2 x i32> @call_v2i32(<2 x i32> noundef %0, <2 x i32> noundef %1) local_unnamed_addr #1 {
  %3 = tail call <2 x i32> @gadd_v2i32(<2 x i32> noundef %0, <2 x i32> noundef %1) #4
  ret <2 x i32> %3
}

declare <2 x i32> @gadd_v2i32(<2 x i32> noundef, <2 x i32> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <2 x i32> @many_v2i32(<2 x i32> noundef %0, <2 x i32> noundef %1, <2 x i32> noundef %2, <2 x i32> noundef %3, <2 x i32> noundef %4, <2 x i32> noundef %5, <2 x i32> noundef %6, <2 x i32> noundef %7, <2 x i32> noundef %8, <2 x i32> noundef %9) local_unnamed_addr #0 {
  %11 = mul <2 x i32> %2, %1
  %12 = mul <2 x i32> %5, %4
  %13 = mul <2 x i32> %8, %7
  %14 = add <2 x i32> %11, %0
  %15 = add <2 x i32> %14, %12
  %16 = add <2 x i32> %3, %6
  %17 = add <2 x i32> %15, %13
  %18 = add <2 x i32> %16, %9
  %19 = sub <2 x i32> %17, %18
  ret <2 x i32> %19
}

; Function Attrs: nounwind
define dso_local <2 x i32> @call_many_v2i32(<2 x i32> noundef %0, <2 x i32> noundef %1, <2 x i32> noundef %2, <2 x i32> noundef %3, <2 x i32> noundef %4, <2 x i32> noundef %5, <2 x i32> noundef %6, <2 x i32> noundef %7, <2 x i32> noundef %8, <2 x i32> noundef %9) local_unnamed_addr #1 {
  %11 = tail call <2 x i32> @gmany_v2i32(<2 x i32> noundef %9, <2 x i32> noundef %8, <2 x i32> noundef %7, <2 x i32> noundef %6, <2 x i32> noundef %5, <2 x i32> noundef %4, <2 x i32> noundef %3, <2 x i32> noundef %2, <2 x i32> noundef %1, <2 x i32> noundef %0) #4
  ret <2 x i32> %11
}

declare <2 x i32> @gmany_v2i32(<2 x i32> noundef, <2 x i32> noundef, <2 x i32> noundef, <2 x i32> noundef, <2 x i32> noundef, <2 x i32> noundef, <2 x i32> noundef, <2 x i32> noundef, <2 x i32> noundef, <2 x i32> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local <2 x i32> @mix_v2i32(i64 noundef %0, <2 x i32> noundef %1, double noundef %2, <2 x i32> noundef %3, i32 noundef %4, <2 x i32> noundef %5) local_unnamed_addr #0 {
  %7 = add <2 x i32> %3, %1
  %8 = add <2 x i32> %7, %5
  %9 = fptosi double %2 to i64
  %10 = add i64 %0, %9
  %11 = extractelement <2 x i32> %8, i64 0
  %12 = trunc i64 %10 to i32
  %13 = add i32 %4, %12
  %14 = add i32 %13, %11
  %15 = insertelement <2 x i32> %8, i32 %14, i64 0
  ret <2 x i32> %15
}

; Function Attrs: nounwind
define dso_local <2 x i32> @call_mix_v2i32(i64 noundef %0, <2 x i32> noundef %1, double noundef %2, <2 x i32> noundef %3, i32 noundef %4, <2 x i32> noundef %5) local_unnamed_addr #1 {
  %7 = tail call <2 x i32> @gmix_v2i32(i64 noundef %0, <2 x i32> noundef %1, double noundef %2, <2 x i32> noundef %3, i32 noundef %4, <2 x i32> noundef %5) #4
  ret <2 x i32> %7
}

declare <2 x i32> @gmix_v2i32(i64 noundef, <2 x i32> noundef, double noundef, <2 x i32> noundef, i32 noundef, <2 x i32> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <2 x float> @add_v2f32(<2 x float> noundef %0, <2 x float> noundef %1) local_unnamed_addr #0 {
  %3 = fadd <2 x float> %0, %1
  ret <2 x float> %3
}

; Function Attrs: nounwind
define dso_local <2 x float> @call_v2f32(<2 x float> noundef %0, <2 x float> noundef %1) local_unnamed_addr #1 {
  %3 = tail call <2 x float> @gadd_v2f32(<2 x float> noundef %0, <2 x float> noundef %1) #4
  ret <2 x float> %3
}

declare <2 x float> @gadd_v2f32(<2 x float> noundef, <2 x float> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local <2 x float> @many_v2f32(<2 x float> noundef %0, <2 x float> noundef %1, <2 x float> noundef %2, <2 x float> noundef %3, <2 x float> noundef %4, <2 x float> noundef %5, <2 x float> noundef %6, <2 x float> noundef %7, <2 x float> noundef %8, <2 x float> noundef %9) local_unnamed_addr #0 {
  %11 = tail call <2 x float> @llvm.fmuladd.v2f32(<2 x float> %1, <2 x float> %2, <2 x float> %0)
  %12 = fsub <2 x float> %11, %3
  %13 = tail call <2 x float> @llvm.fmuladd.v2f32(<2 x float> %4, <2 x float> %5, <2 x float> %12)
  %14 = fsub <2 x float> %13, %6
  %15 = tail call <2 x float> @llvm.fmuladd.v2f32(<2 x float> %7, <2 x float> %8, <2 x float> %14)
  %16 = fsub <2 x float> %15, %9
  ret <2 x float> %16
}

; Function Attrs: mustprogress nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare <2 x float> @llvm.fmuladd.v2f32(<2 x float>, <2 x float>, <2 x float>) #3

; Function Attrs: nounwind
define dso_local <2 x float> @call_many_v2f32(<2 x float> noundef %0, <2 x float> noundef %1, <2 x float> noundef %2, <2 x float> noundef %3, <2 x float> noundef %4, <2 x float> noundef %5, <2 x float> noundef %6, <2 x float> noundef %7, <2 x float> noundef %8, <2 x float> noundef %9) local_unnamed_addr #1 {
  %11 = tail call <2 x float> @gmany_v2f32(<2 x float> noundef %9, <2 x float> noundef %8, <2 x float> noundef %7, <2 x float> noundef %6, <2 x float> noundef %5, <2 x float> noundef %4, <2 x float> noundef %3, <2 x float> noundef %2, <2 x float> noundef %1, <2 x float> noundef %0) #4
  ret <2 x float> %11
}

declare <2 x float> @gmany_v2f32(<2 x float> noundef, <2 x float> noundef, <2 x float> noundef, <2 x float> noundef, <2 x float> noundef, <2 x float> noundef, <2 x float> noundef, <2 x float> noundef, <2 x float> noundef, <2 x float> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local <2 x float> @mix_v2f32(i64 noundef %0, <2 x float> noundef %1, double noundef %2, <2 x float> noundef %3, i32 noundef %4, <2 x float> noundef %5) local_unnamed_addr #0 {
  %7 = fadd <2 x float> %1, %3
  %8 = fadd <2 x float> %7, %5
  %9 = sext i32 %4 to i64
  %10 = fptosi double %2 to i64
  %11 = add i64 %0, %10
  %12 = add i64 %11, %9
  %13 = sitofp i64 %12 to float
  %14 = extractelement <2 x float> %8, i64 0
  %15 = fadd float %14, %13
  %16 = insertelement <2 x float> %8, float %15, i64 0
  ret <2 x float> %16
}

; Function Attrs: nounwind
define dso_local <2 x float> @call_mix_v2f32(i64 noundef %0, <2 x float> noundef %1, double noundef %2, <2 x float> noundef %3, i32 noundef %4, <2 x float> noundef %5) local_unnamed_addr #1 {
  %7 = tail call <2 x float> @gmix_v2f32(i64 noundef %0, <2 x float> noundef %1, double noundef %2, <2 x float> noundef %3, i32 noundef %4, <2 x float> noundef %5) #4
  ret <2 x float> %7
}

declare <2 x float> @gmix_v2f32(i64 noundef, <2 x float> noundef, double noundef, <2 x float> noundef, i32 noundef, <2 x float> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <16 x i8> @add_v16i8(<16 x i8> noundef %0, <16 x i8> noundef %1) local_unnamed_addr #0 {
  %3 = add <16 x i8> %1, %0
  ret <16 x i8> %3
}

; Function Attrs: nounwind
define dso_local <16 x i8> @call_v16i8(<16 x i8> noundef %0, <16 x i8> noundef %1) local_unnamed_addr #1 {
  %3 = tail call <16 x i8> @gadd_v16i8(<16 x i8> noundef %0, <16 x i8> noundef %1) #4
  ret <16 x i8> %3
}

declare <16 x i8> @gadd_v16i8(<16 x i8> noundef, <16 x i8> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <16 x i8> @many_v16i8(<16 x i8> noundef %0, <16 x i8> noundef %1, <16 x i8> noundef %2, <16 x i8> noundef %3, <16 x i8> noundef %4, <16 x i8> noundef %5, <16 x i8> noundef %6, <16 x i8> noundef %7, <16 x i8> noundef %8, <16 x i8> noundef %9) local_unnamed_addr #0 {
  %11 = mul <16 x i8> %2, %1
  %12 = mul <16 x i8> %5, %4
  %13 = mul <16 x i8> %8, %7
  %14 = add <16 x i8> %11, %0
  %15 = add <16 x i8> %14, %12
  %16 = add <16 x i8> %3, %6
  %17 = add <16 x i8> %15, %13
  %18 = add <16 x i8> %16, %9
  %19 = sub <16 x i8> %17, %18
  ret <16 x i8> %19
}

; Function Attrs: nounwind
define dso_local <16 x i8> @call_many_v16i8(<16 x i8> noundef %0, <16 x i8> noundef %1, <16 x i8> noundef %2, <16 x i8> noundef %3, <16 x i8> noundef %4, <16 x i8> noundef %5, <16 x i8> noundef %6, <16 x i8> noundef %7, <16 x i8> noundef %8, <16 x i8> noundef %9) local_unnamed_addr #1 {
  %11 = tail call <16 x i8> @gmany_v16i8(<16 x i8> noundef %9, <16 x i8> noundef %8, <16 x i8> noundef %7, <16 x i8> noundef %6, <16 x i8> noundef %5, <16 x i8> noundef %4, <16 x i8> noundef %3, <16 x i8> noundef %2, <16 x i8> noundef %1, <16 x i8> noundef %0) #4
  ret <16 x i8> %11
}

declare <16 x i8> @gmany_v16i8(<16 x i8> noundef, <16 x i8> noundef, <16 x i8> noundef, <16 x i8> noundef, <16 x i8> noundef, <16 x i8> noundef, <16 x i8> noundef, <16 x i8> noundef, <16 x i8> noundef, <16 x i8> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local <16 x i8> @mix_v16i8(i64 noundef %0, <16 x i8> noundef %1, double noundef %2, <16 x i8> noundef %3, i32 noundef %4, <16 x i8> noundef %5) local_unnamed_addr #0 {
  %7 = add <16 x i8> %3, %1
  %8 = add <16 x i8> %7, %5
  %9 = zext i32 %4 to i64
  %10 = fptosi double %2 to i64
  %11 = add i64 %0, %10
  %12 = add i64 %11, %9
  %13 = extractelement <16 x i8> %8, i64 0
  %14 = trunc i64 %12 to i8
  %15 = add i8 %13, %14
  %16 = insertelement <16 x i8> %8, i8 %15, i64 0
  ret <16 x i8> %16
}

; Function Attrs: nounwind
define dso_local <16 x i8> @call_mix_v16i8(i64 noundef %0, <16 x i8> noundef %1, double noundef %2, <16 x i8> noundef %3, i32 noundef %4, <16 x i8> noundef %5) local_unnamed_addr #1 {
  %7 = tail call <16 x i8> @gmix_v16i8(i64 noundef %0, <16 x i8> noundef %1, double noundef %2, <16 x i8> noundef %3, i32 noundef %4, <16 x i8> noundef %5) #4
  ret <16 x i8> %7
}

declare <16 x i8> @gmix_v16i8(i64 noundef, <16 x i8> noundef, double noundef, <16 x i8> noundef, i32 noundef, <16 x i8> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <8 x i16> @add_v8i16(<8 x i16> noundef %0, <8 x i16> noundef %1) local_unnamed_addr #0 {
  %3 = add <8 x i16> %1, %0
  ret <8 x i16> %3
}

; Function Attrs: nounwind
define dso_local <8 x i16> @call_v8i16(<8 x i16> noundef %0, <8 x i16> noundef %1) local_unnamed_addr #1 {
  %3 = tail call <8 x i16> @gadd_v8i16(<8 x i16> noundef %0, <8 x i16> noundef %1) #4
  ret <8 x i16> %3
}

declare <8 x i16> @gadd_v8i16(<8 x i16> noundef, <8 x i16> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <8 x i16> @many_v8i16(<8 x i16> noundef %0, <8 x i16> noundef %1, <8 x i16> noundef %2, <8 x i16> noundef %3, <8 x i16> noundef %4, <8 x i16> noundef %5, <8 x i16> noundef %6, <8 x i16> noundef %7, <8 x i16> noundef %8, <8 x i16> noundef %9) local_unnamed_addr #0 {
  %11 = mul <8 x i16> %2, %1
  %12 = mul <8 x i16> %5, %4
  %13 = mul <8 x i16> %8, %7
  %14 = add <8 x i16> %11, %0
  %15 = add <8 x i16> %14, %12
  %16 = add <8 x i16> %3, %6
  %17 = add <8 x i16> %15, %13
  %18 = add <8 x i16> %16, %9
  %19 = sub <8 x i16> %17, %18
  ret <8 x i16> %19
}

; Function Attrs: nounwind
define dso_local <8 x i16> @call_many_v8i16(<8 x i16> noundef %0, <8 x i16> noundef %1, <8 x i16> noundef %2, <8 x i16> noundef %3, <8 x i16> noundef %4, <8 x i16> noundef %5, <8 x i16> noundef %6, <8 x i16> noundef %7, <8 x i16> noundef %8, <8 x i16> noundef %9) local_unnamed_addr #1 {
  %11 = tail call <8 x i16> @gmany_v8i16(<8 x i16> noundef %9, <8 x i16> noundef %8, <8 x i16> noundef %7, <8 x i16> noundef %6, <8 x i16> noundef %5, <8 x i16> noundef %4, <8 x i16> noundef %3, <8 x i16> noundef %2, <8 x i16> noundef %1, <8 x i16> noundef %0) #4
  ret <8 x i16> %11
}

declare <8 x i16> @gmany_v8i16(<8 x i16> noundef, <8 x i16> noundef, <8 x i16> noundef, <8 x i16> noundef, <8 x i16> noundef, <8 x i16> noundef, <8 x i16> noundef, <8 x i16> noundef, <8 x i16> noundef, <8 x i16> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local <8 x i16> @mix_v8i16(i64 noundef %0, <8 x i16> noundef %1, double noundef %2, <8 x i16> noundef %3, i32 noundef %4, <8 x i16> noundef %5) local_unnamed_addr #0 {
  %7 = add <8 x i16> %3, %1
  %8 = add <8 x i16> %7, %5
  %9 = zext i32 %4 to i64
  %10 = fptosi double %2 to i64
  %11 = add i64 %0, %10
  %12 = add i64 %11, %9
  %13 = extractelement <8 x i16> %8, i64 0
  %14 = trunc i64 %12 to i16
  %15 = add i16 %13, %14
  %16 = insertelement <8 x i16> %8, i16 %15, i64 0
  ret <8 x i16> %16
}

; Function Attrs: nounwind
define dso_local <8 x i16> @call_mix_v8i16(i64 noundef %0, <8 x i16> noundef %1, double noundef %2, <8 x i16> noundef %3, i32 noundef %4, <8 x i16> noundef %5) local_unnamed_addr #1 {
  %7 = tail call <8 x i16> @gmix_v8i16(i64 noundef %0, <8 x i16> noundef %1, double noundef %2, <8 x i16> noundef %3, i32 noundef %4, <8 x i16> noundef %5) #4
  ret <8 x i16> %7
}

declare <8 x i16> @gmix_v8i16(i64 noundef, <8 x i16> noundef, double noundef, <8 x i16> noundef, i32 noundef, <8 x i16> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <4 x i32> @add_v4i32(<4 x i32> noundef %0, <4 x i32> noundef %1) local_unnamed_addr #0 {
  %3 = add <4 x i32> %1, %0
  ret <4 x i32> %3
}

; Function Attrs: nounwind
define dso_local <4 x i32> @call_v4i32(<4 x i32> noundef %0, <4 x i32> noundef %1) local_unnamed_addr #1 {
  %3 = tail call <4 x i32> @gadd_v4i32(<4 x i32> noundef %0, <4 x i32> noundef %1) #4
  ret <4 x i32> %3
}

declare <4 x i32> @gadd_v4i32(<4 x i32> noundef, <4 x i32> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <4 x i32> @many_v4i32(<4 x i32> noundef %0, <4 x i32> noundef %1, <4 x i32> noundef %2, <4 x i32> noundef %3, <4 x i32> noundef %4, <4 x i32> noundef %5, <4 x i32> noundef %6, <4 x i32> noundef %7, <4 x i32> noundef %8, <4 x i32> noundef %9) local_unnamed_addr #0 {
  %11 = mul <4 x i32> %2, %1
  %12 = mul <4 x i32> %5, %4
  %13 = mul <4 x i32> %8, %7
  %14 = add <4 x i32> %11, %0
  %15 = add <4 x i32> %14, %12
  %16 = add <4 x i32> %3, %6
  %17 = add <4 x i32> %15, %13
  %18 = add <4 x i32> %16, %9
  %19 = sub <4 x i32> %17, %18
  ret <4 x i32> %19
}

; Function Attrs: nounwind
define dso_local <4 x i32> @call_many_v4i32(<4 x i32> noundef %0, <4 x i32> noundef %1, <4 x i32> noundef %2, <4 x i32> noundef %3, <4 x i32> noundef %4, <4 x i32> noundef %5, <4 x i32> noundef %6, <4 x i32> noundef %7, <4 x i32> noundef %8, <4 x i32> noundef %9) local_unnamed_addr #1 {
  %11 = tail call <4 x i32> @gmany_v4i32(<4 x i32> noundef %9, <4 x i32> noundef %8, <4 x i32> noundef %7, <4 x i32> noundef %6, <4 x i32> noundef %5, <4 x i32> noundef %4, <4 x i32> noundef %3, <4 x i32> noundef %2, <4 x i32> noundef %1, <4 x i32> noundef %0) #4
  ret <4 x i32> %11
}

declare <4 x i32> @gmany_v4i32(<4 x i32> noundef, <4 x i32> noundef, <4 x i32> noundef, <4 x i32> noundef, <4 x i32> noundef, <4 x i32> noundef, <4 x i32> noundef, <4 x i32> noundef, <4 x i32> noundef, <4 x i32> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local <4 x i32> @mix_v4i32(i64 noundef %0, <4 x i32> noundef %1, double noundef %2, <4 x i32> noundef %3, i32 noundef %4, <4 x i32> noundef %5) local_unnamed_addr #0 {
  %7 = add <4 x i32> %3, %1
  %8 = add <4 x i32> %7, %5
  %9 = fptosi double %2 to i64
  %10 = add i64 %0, %9
  %11 = extractelement <4 x i32> %8, i64 0
  %12 = trunc i64 %10 to i32
  %13 = add i32 %4, %12
  %14 = add i32 %13, %11
  %15 = insertelement <4 x i32> %8, i32 %14, i64 0
  ret <4 x i32> %15
}

; Function Attrs: nounwind
define dso_local <4 x i32> @call_mix_v4i32(i64 noundef %0, <4 x i32> noundef %1, double noundef %2, <4 x i32> noundef %3, i32 noundef %4, <4 x i32> noundef %5) local_unnamed_addr #1 {
  %7 = tail call <4 x i32> @gmix_v4i32(i64 noundef %0, <4 x i32> noundef %1, double noundef %2, <4 x i32> noundef %3, i32 noundef %4, <4 x i32> noundef %5) #4
  ret <4 x i32> %7
}

declare <4 x i32> @gmix_v4i32(i64 noundef, <4 x i32> noundef, double noundef, <4 x i32> noundef, i32 noundef, <4 x i32> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <2 x i64> @add_v2i64(<2 x i64> noundef %0, <2 x i64> noundef %1) local_unnamed_addr #0 {
  %3 = add <2 x i64> %1, %0
  ret <2 x i64> %3
}

; Function Attrs: nounwind
define dso_local <2 x i64> @call_v2i64(<2 x i64> noundef %0, <2 x i64> noundef %1) local_unnamed_addr #1 {
  %3 = tail call <2 x i64> @gadd_v2i64(<2 x i64> noundef %0, <2 x i64> noundef %1) #4
  ret <2 x i64> %3
}

declare <2 x i64> @gadd_v2i64(<2 x i64> noundef, <2 x i64> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <2 x i64> @many_v2i64(<2 x i64> noundef %0, <2 x i64> noundef %1, <2 x i64> noundef %2, <2 x i64> noundef %3, <2 x i64> noundef %4, <2 x i64> noundef %5, <2 x i64> noundef %6, <2 x i64> noundef %7, <2 x i64> noundef %8, <2 x i64> noundef %9) local_unnamed_addr #0 {
  %11 = mul <2 x i64> %2, %1
  %12 = mul <2 x i64> %5, %4
  %13 = mul <2 x i64> %8, %7
  %14 = add <2 x i64> %11, %0
  %15 = add <2 x i64> %14, %12
  %16 = add <2 x i64> %3, %6
  %17 = add <2 x i64> %15, %13
  %18 = add <2 x i64> %16, %9
  %19 = sub <2 x i64> %17, %18
  ret <2 x i64> %19
}

; Function Attrs: nounwind
define dso_local <2 x i64> @call_many_v2i64(<2 x i64> noundef %0, <2 x i64> noundef %1, <2 x i64> noundef %2, <2 x i64> noundef %3, <2 x i64> noundef %4, <2 x i64> noundef %5, <2 x i64> noundef %6, <2 x i64> noundef %7, <2 x i64> noundef %8, <2 x i64> noundef %9) local_unnamed_addr #1 {
  %11 = tail call <2 x i64> @gmany_v2i64(<2 x i64> noundef %9, <2 x i64> noundef %8, <2 x i64> noundef %7, <2 x i64> noundef %6, <2 x i64> noundef %5, <2 x i64> noundef %4, <2 x i64> noundef %3, <2 x i64> noundef %2, <2 x i64> noundef %1, <2 x i64> noundef %0) #4
  ret <2 x i64> %11
}

declare <2 x i64> @gmany_v2i64(<2 x i64> noundef, <2 x i64> noundef, <2 x i64> noundef, <2 x i64> noundef, <2 x i64> noundef, <2 x i64> noundef, <2 x i64> noundef, <2 x i64> noundef, <2 x i64> noundef, <2 x i64> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local <2 x i64> @mix_v2i64(i64 noundef %0, <2 x i64> noundef %1, double noundef %2, <2 x i64> noundef %3, i32 noundef %4, <2 x i64> noundef %5) local_unnamed_addr #0 {
  %7 = add <2 x i64> %3, %1
  %8 = add <2 x i64> %7, %5
  %9 = sext i32 %4 to i64
  %10 = fptosi double %2 to i64
  %11 = extractelement <2 x i64> %8, i64 0
  %12 = add i64 %0, %10
  %13 = add i64 %12, %9
  %14 = add nsw i64 %13, %11
  %15 = insertelement <2 x i64> %8, i64 %14, i64 0
  ret <2 x i64> %15
}

; Function Attrs: nounwind
define dso_local <2 x i64> @call_mix_v2i64(i64 noundef %0, <2 x i64> noundef %1, double noundef %2, <2 x i64> noundef %3, i32 noundef %4, <2 x i64> noundef %5) local_unnamed_addr #1 {
  %7 = tail call <2 x i64> @gmix_v2i64(i64 noundef %0, <2 x i64> noundef %1, double noundef %2, <2 x i64> noundef %3, i32 noundef %4, <2 x i64> noundef %5) #4
  ret <2 x i64> %7
}

declare <2 x i64> @gmix_v2i64(i64 noundef, <2 x i64> noundef, double noundef, <2 x i64> noundef, i32 noundef, <2 x i64> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <4 x float> @add_v4f32(<4 x float> noundef %0, <4 x float> noundef %1) local_unnamed_addr #0 {
  %3 = fadd <4 x float> %0, %1
  ret <4 x float> %3
}

; Function Attrs: nounwind
define dso_local <4 x float> @call_v4f32(<4 x float> noundef %0, <4 x float> noundef %1) local_unnamed_addr #1 {
  %3 = tail call <4 x float> @gadd_v4f32(<4 x float> noundef %0, <4 x float> noundef %1) #4
  ret <4 x float> %3
}

declare <4 x float> @gadd_v4f32(<4 x float> noundef, <4 x float> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local <4 x float> @many_v4f32(<4 x float> noundef %0, <4 x float> noundef %1, <4 x float> noundef %2, <4 x float> noundef %3, <4 x float> noundef %4, <4 x float> noundef %5, <4 x float> noundef %6, <4 x float> noundef %7, <4 x float> noundef %8, <4 x float> noundef %9) local_unnamed_addr #0 {
  %11 = tail call <4 x float> @llvm.fmuladd.v4f32(<4 x float> %1, <4 x float> %2, <4 x float> %0)
  %12 = fsub <4 x float> %11, %3
  %13 = tail call <4 x float> @llvm.fmuladd.v4f32(<4 x float> %4, <4 x float> %5, <4 x float> %12)
  %14 = fsub <4 x float> %13, %6
  %15 = tail call <4 x float> @llvm.fmuladd.v4f32(<4 x float> %7, <4 x float> %8, <4 x float> %14)
  %16 = fsub <4 x float> %15, %9
  ret <4 x float> %16
}

; Function Attrs: mustprogress nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare <4 x float> @llvm.fmuladd.v4f32(<4 x float>, <4 x float>, <4 x float>) #3

; Function Attrs: nounwind
define dso_local <4 x float> @call_many_v4f32(<4 x float> noundef %0, <4 x float> noundef %1, <4 x float> noundef %2, <4 x float> noundef %3, <4 x float> noundef %4, <4 x float> noundef %5, <4 x float> noundef %6, <4 x float> noundef %7, <4 x float> noundef %8, <4 x float> noundef %9) local_unnamed_addr #1 {
  %11 = tail call <4 x float> @gmany_v4f32(<4 x float> noundef %9, <4 x float> noundef %8, <4 x float> noundef %7, <4 x float> noundef %6, <4 x float> noundef %5, <4 x float> noundef %4, <4 x float> noundef %3, <4 x float> noundef %2, <4 x float> noundef %1, <4 x float> noundef %0) #4
  ret <4 x float> %11
}

declare <4 x float> @gmany_v4f32(<4 x float> noundef, <4 x float> noundef, <4 x float> noundef, <4 x float> noundef, <4 x float> noundef, <4 x float> noundef, <4 x float> noundef, <4 x float> noundef, <4 x float> noundef, <4 x float> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local <4 x float> @mix_v4f32(i64 noundef %0, <4 x float> noundef %1, double noundef %2, <4 x float> noundef %3, i32 noundef %4, <4 x float> noundef %5) local_unnamed_addr #0 {
  %7 = fadd <4 x float> %1, %3
  %8 = fadd <4 x float> %7, %5
  %9 = sext i32 %4 to i64
  %10 = fptosi double %2 to i64
  %11 = add i64 %0, %10
  %12 = add i64 %11, %9
  %13 = sitofp i64 %12 to float
  %14 = extractelement <4 x float> %8, i64 0
  %15 = fadd float %14, %13
  %16 = insertelement <4 x float> %8, float %15, i64 0
  ret <4 x float> %16
}

; Function Attrs: nounwind
define dso_local <4 x float> @call_mix_v4f32(i64 noundef %0, <4 x float> noundef %1, double noundef %2, <4 x float> noundef %3, i32 noundef %4, <4 x float> noundef %5) local_unnamed_addr #1 {
  %7 = tail call <4 x float> @gmix_v4f32(i64 noundef %0, <4 x float> noundef %1, double noundef %2, <4 x float> noundef %3, i32 noundef %4, <4 x float> noundef %5) #4
  ret <4 x float> %7
}

declare <4 x float> @gmix_v4f32(i64 noundef, <4 x float> noundef, double noundef, <4 x float> noundef, i32 noundef, <4 x float> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef <2 x double> @add_v2f64(<2 x double> noundef %0, <2 x double> noundef %1) local_unnamed_addr #0 {
  %3 = fadd <2 x double> %0, %1
  ret <2 x double> %3
}

; Function Attrs: nounwind
define dso_local <2 x double> @call_v2f64(<2 x double> noundef %0, <2 x double> noundef %1) local_unnamed_addr #1 {
  %3 = tail call <2 x double> @gadd_v2f64(<2 x double> noundef %0, <2 x double> noundef %1) #4
  ret <2 x double> %3
}

declare <2 x double> @gadd_v2f64(<2 x double> noundef, <2 x double> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local <2 x double> @many_v2f64(<2 x double> noundef %0, <2 x double> noundef %1, <2 x double> noundef %2, <2 x double> noundef %3, <2 x double> noundef %4, <2 x double> noundef %5, <2 x double> noundef %6, <2 x double> noundef %7, <2 x double> noundef %8, <2 x double> noundef %9) local_unnamed_addr #0 {
  %11 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %1, <2 x double> %2, <2 x double> %0)
  %12 = fsub <2 x double> %11, %3
  %13 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %4, <2 x double> %5, <2 x double> %12)
  %14 = fsub <2 x double> %13, %6
  %15 = tail call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %7, <2 x double> %8, <2 x double> %14)
  %16 = fsub <2 x double> %15, %9
  ret <2 x double> %16
}

; Function Attrs: mustprogress nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare <2 x double> @llvm.fmuladd.v2f64(<2 x double>, <2 x double>, <2 x double>) #3

; Function Attrs: nounwind
define dso_local <2 x double> @call_many_v2f64(<2 x double> noundef %0, <2 x double> noundef %1, <2 x double> noundef %2, <2 x double> noundef %3, <2 x double> noundef %4, <2 x double> noundef %5, <2 x double> noundef %6, <2 x double> noundef %7, <2 x double> noundef %8, <2 x double> noundef %9) local_unnamed_addr #1 {
  %11 = tail call <2 x double> @gmany_v2f64(<2 x double> noundef %9, <2 x double> noundef %8, <2 x double> noundef %7, <2 x double> noundef %6, <2 x double> noundef %5, <2 x double> noundef %4, <2 x double> noundef %3, <2 x double> noundef %2, <2 x double> noundef %1, <2 x double> noundef %0) #4
  ret <2 x double> %11
}

declare <2 x double> @gmany_v2f64(<2 x double> noundef, <2 x double> noundef, <2 x double> noundef, <2 x double> noundef, <2 x double> noundef, <2 x double> noundef, <2 x double> noundef, <2 x double> noundef, <2 x double> noundef, <2 x double> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local <2 x double> @mix_v2f64(i64 noundef %0, <2 x double> noundef %1, double noundef %2, <2 x double> noundef %3, i32 noundef %4, <2 x double> noundef %5) local_unnamed_addr #0 {
  %7 = fadd <2 x double> %1, %3
  %8 = fadd <2 x double> %7, %5
  %9 = sext i32 %4 to i64
  %10 = fptosi double %2 to i64
  %11 = add i64 %0, %10
  %12 = add i64 %11, %9
  %13 = sitofp i64 %12 to double
  %14 = extractelement <2 x double> %8, i64 0
  %15 = fadd double %14, %13
  %16 = insertelement <2 x double> %8, double %15, i64 0
  ret <2 x double> %16
}

; Function Attrs: nounwind
define dso_local <2 x double> @call_mix_v2f64(i64 noundef %0, <2 x double> noundef %1, double noundef %2, <2 x double> noundef %3, i32 noundef %4, <2 x double> noundef %5) local_unnamed_addr #1 {
  %7 = tail call <2 x double> @gmix_v2f64(i64 noundef %0, <2 x double> noundef %1, double noundef %2, <2 x double> noundef %3, i32 noundef %4, <2 x double> noundef %5) #4
  ret <2 x double> %7
}

declare <2 x double> @gmix_v2f64(i64 noundef, <2 x double> noundef, double noundef, <2 x double> noundef, i32 noundef, <2 x double> noundef) local_unnamed_addr #2

attributes #0 = { mustprogress nofree norecurse nosync nounwind willreturn memory(none) "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #1 = { nounwind "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #2 = { "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #3 = { mustprogress nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
attributes #4 = { nounwind }

!llvm.module.flags = !{!0, !1, !2, !3, !4, !5, !6, !7, !8}
!llvm.errno.tbaa = !{!10}

!0 = !{i32 1, !"ptrauth-elf-got", i32 0}
!1 = !{i32 1, !"ptrauth-init-fini", i32 0}
!2 = !{i32 1, !"ptrauth-init-fini-address-discrimination", i32 0}
!3 = !{i32 1, !"ptrauth-sign-personality", i32 0}
!4 = !{i32 1, !"aarch64-elf-pauthabi-platform", i32 268435458}
!5 = !{i32 1, !"aarch64-elf-pauthabi-version", i32 0}
!6 = !{i32 8, !"PIC Level", i32 2}
!7 = !{i32 7, !"PIE Level", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 4}
!10 = !{!11, !12, i64 0}
!11 = !{!"__libc_errno", !12, i64 0}
!12 = !{!"int", !13, i64 0}
!13 = !{!"omnipotent char", !14, i64 0}
!14 = !{!"Simple C/C++ TBAA"}
