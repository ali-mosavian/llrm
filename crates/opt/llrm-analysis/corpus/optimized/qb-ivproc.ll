target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"BRANCHCHOICE&" = internal global [1 x i32] zeroinitializer, align 4
@$string5 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string5, i16 4), [4 x i8] c"DONE" }>
@"VALUES%.0" = internal global i16 0, align 2
@"VALUES%.1" = internal global i16 0, align 2

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDI4(ptr addrspace(1) addrspacecast (ptr @"BRANCHCHOICE&" to ptr addrspace(1)))
  %0 = load i32, ptr @"BRANCHCHOICE&", align 4, !tbaa !2
  %1 = icmp eq i32 %0, 0
  %2 = select i1 %1, ptr @"VALUES%.1", ptr @"VALUES%.0"
  br label %b5

b5:
  %3 = phi i16 [ 7, %b1 ], [ %4, %b5 ]
  %4 = add nuw nsw i16 %3, 3
  %exitcond = icmp eq i16 %4, 37
  br i1 %exitcond, label %b6, label %b5

b6:
  store i16 %3, ptr %2, align 1, !tbaa !4
  %5 = load i16, ptr @"VALUES%.0", !tbaa !4
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %5)
  %6 = load i16, ptr @"VALUES%.1", !tbaa !4
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %6)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 11)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 37)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string5)
  ret void
}

define cc 1000 void @ANNOUNCE() addrspace(1) mustprogress "llrm-fp-eval"="x87-extended" norecurse {
b1:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string5)
  ret void
}

declare cc 1005 void @llrm.qb.B$RDI4(ptr addrspace(1) nocapture noretain) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PSI2(i16) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1) nocallback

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
