target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [0 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"D#" = internal global [1 x double] zeroinitializer, align 1
@$arguments$2 = internal global [16 x i8] zeroinitializer

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  %0 = call cc 1000 addrspace(1) ptr @llrm.qb.B$DTSR(i16 1992, i16 2, i16 29)
  %1 = load double, ptr %0
  %2 = fpround double %1 to double
  store double %2, ptr @"D#", !tbaa !2
  %3 = load double, ptr @"D#", !tbaa !2
  %4 = fpround double %3 to double
  store double %4, ptr @$arguments$2, !tbaa !2
  %5 = load double, ptr @$arguments$2, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %5)
  %6 = call cc 1000 addrspace(1) ptr @llrm.qb.B$DTSR(i16 1899, i16 12, i16 30)
  %7 = load double, ptr %6
  %8 = fpround double %7 to double
  %9 = getelementptr i8, ptr @$arguments$2, i16 8
  store double %8, ptr %9, !tbaa !2
  %10 = getelementptr i8, ptr @$arguments$2, i16 8
  %11 = load double, ptr %10, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %11)
  call cc 1000 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

declare cc 1000 ptr @llrm.qb.B$DTSR(i16, i16, i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$PER8(double) addrspace(1)

declare cc 1000 void @llrm.qb.B$CEND() addrspace(1)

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
