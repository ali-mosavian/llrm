target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"X#" = internal global [1 x double] zeroinitializer, align 8

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  br label %b5

b5:
  %0 = phi i16 [ %2, %b5 ], [ 5, %b1 ]
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDR8(ptr addrspace(1) addrspacecast (ptr @"X#" to ptr addrspace(1)))
  %1 = load double, ptr @"X#", align 8, !tbaa !2
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %1)
  %2 = add nsw i16 %0, -1
  %exitcond = icmp eq i16 %2, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double 1.000000e+00)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double 0x41E0000000000000)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER4(float 0x423CBE9920000000)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double 0x41E0000000000000)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double 0x423CBE991A140000)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double 0x43118B54F22AEB00)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double 1.000000e+20)
  ret void
}

declare cc 1005 void @llrm.qb.B$RDR8(ptr addrspace(1) nocapture noretain) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PER8(double) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PER4(float) addrspace(1) nocallback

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
