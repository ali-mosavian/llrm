target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [0 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"C@" = internal global [1 x i64] zeroinitializer, align 1
@"D#" = internal global [1 x double] zeroinitializer, align 1
@$float3 = internal constant [8 x i8] c"-C\1C\EB\E26\0A?"
@$float4 = internal constant [4 x i8] c"\00@\1CF"
@$arguments$5 = internal global [16 x i8] zeroinitializer
@$float6 = internal constant [8 x i8] c"\FC\A9\F1\D2Mb0?"

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  %0 = load double, ptr @$float3, !tbaa !2
  %1 = fpround double %0 to double
  store double %1, ptr @"D#", !tbaa !2
  %2 = load double, ptr @"D#", !tbaa !2
  %3 = fpext double %2 to x86_fp80
  %4 = load float, ptr @$float4, !tbaa !2
  %5 = fpext float %4 to x86_fp80
  %6 = fmul x86_fp80 %3, %5
  %7 = call i64 @llvm.lrint.i64.f80(x86_fp80 %6)
  store i64 %7, ptr @"C@", !tbaa !2
  %8 = load i64, ptr @"C@", !tbaa !2
  store i64 %8, ptr @$arguments$5, !tbaa !2
  %9 = load i64, ptr @$arguments$5, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %9)
  %10 = load double, ptr @$float6, !tbaa !2
  %11 = fpround double %10 to double
  store double %11, ptr @"D#", !tbaa !2
  %12 = load double, ptr @"D#", !tbaa !2
  %13 = fpext double %12 to x86_fp80
  %14 = load float, ptr @$float4, !tbaa !2
  %15 = fpext float %14 to x86_fp80
  %16 = fmul x86_fp80 %13, %15
  %17 = call i64 @llvm.lrint.i64.f80(x86_fp80 %16)
  store i64 %17, ptr @"C@", !tbaa !2
  %18 = load i64, ptr @"C@", !tbaa !2
  %19 = getelementptr i8, ptr @$arguments$5, i16 8
  store i64 %18, ptr %19, !tbaa !2
  %20 = getelementptr i8, ptr @$arguments$5, i16 8
  %21 = load i64, ptr %20, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %21)
  ret void
}

declare i64 @llvm.lrint.i64.f80(x86_fp80) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$PECY(i64) addrspace(1)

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
