target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"A!" = internal global [1 x float] zeroinitializer, align 4
@"B!" = internal global [1 x float] zeroinitializer, align 4
@"C!" = internal global [1 x float] zeroinitializer, align 4
@$string5 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string5, i16 4), [2 x i8] c"S=" }>
@$string6 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string6, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDR4(ptr addrspace(1) addrspacecast (ptr @"A!" to ptr addrspace(1)))
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDR4(ptr addrspace(1) addrspacecast (ptr @"B!" to ptr addrspace(1)))
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDR4(ptr addrspace(1) addrspacecast (ptr @"C!" to ptr addrspace(1)))
  %0 = load float, ptr @"A!", align 4, !tbaa !2
  %1 = load float, ptr @"B!", align 4, !tbaa !2
  %2 = fadd float %0, %1
  %3 = load float, ptr @"C!", align 4, !tbaa !2
  %4 = fmul float %2, %3
  %5 = fpround float %4 to float
  %6 = fdiv float %2, %3
  %7 = fpround float %6 to float
  br label %b5

b5:
  %8 = phi i16 [ %13, %b5 ], [ 10, %b1 ]
  %9 = phi float [ 0.000000e+00, %b1 ], [ %12, %b5 ]
  %10 = fadd float %9, %5
  %11 = fadd float %10, %7
  %12 = fpround float %11 to float
  %13 = add nsw i16 %8, -1
  %exitcond = icmp eq i16 %13, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string5)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER4(float %12)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string6)
  ret void
}

declare cc 1005 void @llrm.qb.B$RDR4(ptr addrspace(1) nocapture noretain) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PER4(float) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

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
