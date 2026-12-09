target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

%struct.F4 = type { float, float, float, float }
%struct.D2 = type { double, double }
%struct.V2 = type { <4 x i32>, <4 x i32> }

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local %struct.F4 @h_f4([4 x float] alignstack(8) %0, [4 x float] alignstack(8) %1) local_unnamed_addr #0 {
  %3 = extractvalue [4 x float] %0, 0
  %4 = extractvalue [4 x float] %0, 1
  %5 = extractvalue [4 x float] %0, 2
  %6 = extractvalue [4 x float] %0, 3
  %7 = extractvalue [4 x float] %1, 0
  %8 = extractvalue [4 x float] %1, 1
  %9 = extractvalue [4 x float] %1, 2
  %10 = extractvalue [4 x float] %1, 3
  %11 = fadd float %3, %7
  %12 = fadd float %4, %8
  %13 = fadd float %5, %9
  %14 = fadd float %6, %10
  %15 = insertvalue %struct.F4 poison, float %11, 0
  %16 = insertvalue %struct.F4 %15, float %12, 1
  %17 = insertvalue %struct.F4 %16, float %13, 2
  %18 = insertvalue %struct.F4 %17, float %14, 3
  ret %struct.F4 %18
}

; Function Attrs: nounwind
define dso_local %struct.F4 @call_f4([4 x float] alignstack(8) %0, [4 x float] alignstack(8) %1) local_unnamed_addr #1 {
  %3 = tail call %struct.F4 @gf4([4 x float] alignstack(8) %1, [4 x float] alignstack(8) %0) #3
  ret %struct.F4 %3
}

declare %struct.F4 @gf4([4 x float] alignstack(8), [4 x float] alignstack(8)) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local %struct.D2 @h_d2([2 x double] alignstack(8) %0, [2 x double] alignstack(8) %1) local_unnamed_addr #0 {
  %3 = extractvalue [2 x double] %0, 0
  %4 = extractvalue [2 x double] %0, 1
  %5 = extractvalue [2 x double] %1, 0
  %6 = extractvalue [2 x double] %1, 1
  %7 = fsub double %3, %5
  %8 = fsub double %4, %6
  %9 = insertvalue %struct.D2 poison, double %7, 0
  %10 = insertvalue %struct.D2 %9, double %8, 1
  ret %struct.D2 %10
}

; Function Attrs: nounwind
define dso_local %struct.D2 @call_d2([2 x double] alignstack(8) %0, [2 x double] alignstack(8) %1) local_unnamed_addr #1 {
  %3 = tail call %struct.D2 @gd2([2 x double] alignstack(8) %1, [2 x double] alignstack(8) %0) #3
  ret %struct.D2 %3
}

declare %struct.D2 @gd2([2 x double] alignstack(8), [2 x double] alignstack(8)) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local %struct.V2 @h_v2([2 x <4 x i32>] alignstack(16) %0, [2 x <4 x i32>] alignstack(16) %1) local_unnamed_addr #0 {
  %3 = extractvalue [2 x <4 x i32>] %0, 0
  %4 = extractvalue [2 x <4 x i32>] %0, 1
  %5 = extractvalue [2 x <4 x i32>] %1, 0
  %6 = extractvalue [2 x <4 x i32>] %1, 1
  %7 = add <4 x i32> %5, %3
  %8 = add <4 x i32> %6, %4
  %9 = insertvalue %struct.V2 poison, <4 x i32> %7, 0
  %10 = insertvalue %struct.V2 %9, <4 x i32> %8, 1
  ret %struct.V2 %10
}

; Function Attrs: nounwind
define dso_local %struct.V2 @call_v2([2 x <4 x i32>] alignstack(16) %0, [2 x <4 x i32>] alignstack(16) %1) local_unnamed_addr #1 {
  %3 = tail call %struct.V2 @gv2([2 x <4 x i32>] alignstack(16) %1, [2 x <4 x i32>] alignstack(16) %0) #3
  ret %struct.V2 %3
}

declare %struct.V2 @gv2([2 x <4 x i32>] alignstack(16), [2 x <4 x i32>] alignstack(16)) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local [2 x i64] @h_l2([2 x i64] %0, [2 x i64] %1) local_unnamed_addr #0 {
  %3 = extractvalue [2 x i64] %0, 0
  %4 = extractvalue [2 x i64] %0, 1
  %5 = extractvalue [2 x i64] %1, 0
  %6 = extractvalue [2 x i64] %1, 1
  %7 = add nsw i64 %5, %3
  %8 = mul nsw i64 %6, %4
  %9 = insertvalue [2 x i64] poison, i64 %7, 0
  %10 = insertvalue [2 x i64] %9, i64 %8, 1
  ret [2 x i64] %10
}

; Function Attrs: nounwind
define dso_local [2 x i64] @call_l2([2 x i64] %0, [2 x i64] %1) local_unnamed_addr #1 {
  %3 = tail call [2 x i64] @gl2([2 x i64] %1, [2 x i64] %0) #3
  ret [2 x i64] %3
}

declare [2 x i64] @gl2([2 x i64], [2 x i64]) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local %struct.F4 @h_f4_late(float noundef %0, float noundef %1, float noundef %2, float noundef %3, float noundef %4, float noundef %5, float noundef %6, [4 x float] alignstack(8) %7, float noundef %8) local_unnamed_addr #0 {
  %10 = extractvalue [4 x float] %7, 0
  %11 = extractvalue [4 x float] %7, 1
  %12 = extractvalue [4 x float] %7, 2
  %13 = extractvalue [4 x float] %7, 3
  %14 = fadd float %0, %10
  %15 = fadd float %1, %11
  %16 = fadd float %8, %15
  %17 = fadd float %2, %12
  %18 = fadd float %3, %17
  %19 = fadd float %4, %13
  %20 = fadd float %5, %19
  %21 = fadd float %6, %20
  %22 = insertvalue %struct.F4 poison, float %14, 0
  %23 = insertvalue %struct.F4 %22, float %16, 1
  %24 = insertvalue %struct.F4 %23, float %18, 2
  %25 = insertvalue %struct.F4 %24, float %21, 3
  ret %struct.F4 %25
}

; Function Attrs: nounwind
define dso_local %struct.F4 @call_f4_late(float noundef %0, float noundef %1, float noundef %2, float noundef %3, float noundef %4, float noundef %5, float noundef %6, [4 x float] alignstack(8) %7, float noundef %8) local_unnamed_addr #1 {
  %10 = tail call %struct.F4 @gf4_late(float noundef %0, float noundef %1, float noundef %2, float noundef %3, float noundef %4, float noundef %5, float noundef %6, [4 x float] alignstack(8) %7, float noundef %8) #3
  ret %struct.F4 %10
}

declare %struct.F4 @gf4_late(float noundef, float noundef, float noundef, float noundef, float noundef, float noundef, float noundef, [4 x float] alignstack(8), float noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local %struct.V2 @h_v2_late(<4 x i32> noundef %0, <4 x i32> noundef %1, <4 x i32> noundef %2, <4 x i32> noundef %3, <4 x i32> noundef %4, <4 x i32> noundef %5, <4 x i32> noundef %6, [2 x <4 x i32>] alignstack(16) %7, <4 x i32> noundef %8) local_unnamed_addr #0 {
  %10 = extractvalue [2 x <4 x i32>] %7, 0
  %11 = extractvalue [2 x <4 x i32>] %7, 1
  %12 = add <4 x i32> %1, %0
  %13 = add <4 x i32> %12, %6
  %14 = add <4 x i32> %13, %10
  %15 = add <4 x i32> %14, %8
  %16 = add <4 x i32> %3, %2
  %17 = add <4 x i32> %16, %4
  %18 = add <4 x i32> %17, %5
  %19 = add <4 x i32> %18, %11
  %20 = insertvalue %struct.V2 poison, <4 x i32> %15, 0
  %21 = insertvalue %struct.V2 %20, <4 x i32> %19, 1
  ret %struct.V2 %21
}

; Function Attrs: nounwind
define dso_local %struct.V2 @call_v2_late(<4 x i32> noundef %0, <4 x i32> noundef %1, <4 x i32> noundef %2, <4 x i32> noundef %3, <4 x i32> noundef %4, <4 x i32> noundef %5, <4 x i32> noundef %6, [2 x <4 x i32>] alignstack(16) %7, <4 x i32> noundef %8) local_unnamed_addr #1 {
  %10 = tail call %struct.V2 @gv2_late(<4 x i32> noundef %0, <4 x i32> noundef %1, <4 x i32> noundef %2, <4 x i32> noundef %3, <4 x i32> noundef %4, <4 x i32> noundef %5, <4 x i32> noundef %6, [2 x <4 x i32>] alignstack(16) %7, <4 x i32> noundef %8) #3
  ret %struct.V2 %10
}

declare %struct.V2 @gv2_late(<4 x i32> noundef, <4 x i32> noundef, <4 x i32> noundef, <4 x i32> noundef, <4 x i32> noundef, <4 x i32> noundef, <4 x i32> noundef, [2 x <4 x i32>] alignstack(16), <4 x i32> noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local [2 x i64] @h_l2_late(i64 noundef %0, i64 noundef %1, i64 noundef %2, i64 noundef %3, i64 noundef %4, i64 noundef %5, i64 noundef %6, [2 x i64] %7, i64 noundef %8) local_unnamed_addr #0 {
  %10 = extractvalue [2 x i64] %7, 0
  %11 = extractvalue [2 x i64] %7, 1
  %12 = add nsw i64 %10, %0
  %13 = add nsw i64 %12, %8
  %14 = add i64 %2, %1
  %15 = add i64 %14, %3
  %16 = add i64 %15, %4
  %17 = add i64 %16, %5
  %18 = add i64 %17, %6
  %19 = add i64 %18, %11
  %20 = insertvalue [2 x i64] poison, i64 %13, 0
  %21 = insertvalue [2 x i64] %20, i64 %19, 1
  ret [2 x i64] %21
}

; Function Attrs: nounwind
define dso_local [2 x i64] @call_l2_late(i64 noundef %0, i64 noundef %1, i64 noundef %2, i64 noundef %3, i64 noundef %4, i64 noundef %5, i64 noundef %6, [2 x i64] %7, i64 noundef %8) local_unnamed_addr #1 {
  %10 = tail call [2 x i64] @gl2_late(i64 noundef %0, i64 noundef %1, i64 noundef %2, i64 noundef %3, i64 noundef %4, i64 noundef %5, i64 noundef %6, [2 x i64] %7, i64 noundef %8) #3
  ret [2 x i64] %10
}

declare [2 x i64] @gl2_late(i64 noundef, i64 noundef, i64 noundef, i64 noundef, i64 noundef, i64 noundef, i64 noundef, [2 x i64], i64 noundef) local_unnamed_addr #2

attributes #0 = { mustprogress nofree norecurse nosync nounwind willreturn memory(none) "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #1 = { nounwind "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #2 = { "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #3 = { nounwind }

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
