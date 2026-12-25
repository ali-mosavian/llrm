target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"A%" = internal global [60 x i16] zeroinitializer, align 2

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  br label %b5

b5:
  %0 = phi i16 [ %4, %b5 ], [ -120, %b1 ]
  %1 = getelementptr i8, ptr @"A%", i16 %0
  %2 = getelementptr i8, ptr %1, i16 120
  %3 = addrspacecast ptr %2 to ptr addrspace(1)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDI2(ptr addrspace(1) %3)
  %4 = add nsw i16 %0, 2
  %exitcond = icmp eq i16 %4, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  %5 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"A%", i16 118), !tbaa !4
  %6 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI2(i16 %5)
  %7 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %6)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %7)
  ret void
}

declare cc 1005 void @llrm.qb.B$RDI2(ptr addrspace(1) nocapture noretain) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$STI2(i16) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$LTRM(ptr) addrspace(1) nocallback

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
