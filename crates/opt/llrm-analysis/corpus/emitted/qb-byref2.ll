target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [0 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"S!" = internal global [1 x float] zeroinitializer, align 1
@"D#" = internal global [1 x double] zeroinitializer, align 1
@$float3 = internal constant [4 x i8] c"\00\00\80@"
@$float4 = internal constant [4 x i8] c"\00\00\00A"
@$arguments$5 = internal global [24 x i8] zeroinitializer
@$string6 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string6, i16 4), [4 x i8] c"DONE" }>

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  %0 = load float, ptr @$float3, !tbaa !2
  %1 = fpround float %0 to float
  store float %1, ptr @"S!", !tbaa !2
  %2 = load float, ptr @$float4, !tbaa !2
  %3 = fpext float %2 to double
  %4 = fpround double %3 to double
  store double %4, ptr @"D#", !tbaa !2
  %5 = call cc 1000 addrspace(1) ptr @"HALF!"(ptr @"S!", ptr @$arguments$5)
  %6 = load float, ptr %5
  %7 = fpround float %6 to float
  %8 = getelementptr i8, ptr @$arguments$5, i16 4
  store float %7, ptr %8, !tbaa !2
  %9 = getelementptr i8, ptr @$arguments$5, i16 4
  %10 = load float, ptr %9, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER4(float %10)
  %11 = getelementptr i8, ptr @$arguments$5, i16 8
  %12 = call cc 1000 addrspace(1) ptr @"DOUBLED#"(ptr @"D#", ptr %11)
  %13 = load double, ptr %12
  %14 = fpround double %13 to double
  %15 = getelementptr i8, ptr @$arguments$5, i16 16
  store double %14, ptr %15, !tbaa !2
  %16 = getelementptr i8, ptr @$arguments$5, i16 16
  %17 = load double, ptr %16, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %17)
  call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string6)
  ret void
}

define cc 1000 ptr @"HALF!"(ptr dereferenceable(4) nonnull noundef %0, ptr %1) addrspace(1) mustprogress "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca i16
  %3 = alloca float
  %4 = load float, ptr %0
  store i16 2, ptr %2, !tbaa !2
  %5 = load i16, ptr %2, !tbaa !2
  %6 = sitofp i16 %5 to float
  %7 = fdiv float %4, %6
  %8 = fpround float %7 to float
  store float %8, ptr %3, !tbaa !2
  br label %b2

b2:
  %9 = load float, ptr %3, !tbaa !2
  store float %9, ptr %1
  ret ptr %1
}

define cc 1000 ptr @"DOUBLED#"(ptr dereferenceable(8) nonnull noundef %0, ptr %1) addrspace(1) mustprogress "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca i16
  %3 = alloca double
  %4 = load double, ptr %0
  store i16 2, ptr %2, !tbaa !2
  %5 = load i16, ptr %2, !tbaa !2
  %6 = sitofp i16 %5 to double
  %7 = fmul double %4, %6
  %8 = fpround double %7 to double
  store double %8, ptr %3, !tbaa !2
  br label %b2

b2:
  %9 = load double, ptr %3, !tbaa !2
  store double %9, ptr %1
  ret ptr %1
}

declare cc 1000 void @llrm.qb.B$PER4(float) addrspace(1)

declare cc 1000 void @llrm.qb.B$PER8(double) addrspace(1)

declare cc 1000 void @llrm.qb.B$PESD(ptr) addrspace(1)

!0 = !{!"llrm hir"}
!1 = !{!"place", !5, i64 0}
!2 = !{!1, !1, i64 0}
!3 = !{!"allocation", !5, i64 0}
!4 = !{!3, !3, i64 0}
!5 = !{!"referent", !0, i64 0}
!6 = !{!5, !5, i64 0}
!7 = !{!"absolute", !0, i64 0}
!8 = !{!7, !7, i64 0}
!9 = !{!"branch_weights", i32 1, i32 1048575}
!10 = !{!"branch_weights", i32 1048575, i32 1}
