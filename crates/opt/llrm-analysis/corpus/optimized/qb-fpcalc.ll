target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"INPUTVALUE%" = internal global [1 x i16] zeroinitializer, align 2
@$string5 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string5, i16 4), [6 x i8] c"VALUE=" }>
@$string6 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string6, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn {
b1:
  br label %b5

b5:
  %0 = phi i16 [ %5, %b5 ], [ 3, %b1 ]
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDI2(ptr addrspace(1) addrspacecast (ptr @"INPUTVALUE%" to ptr addrspace(1)))
  %1 = load i16, ptr @"INPUTVALUE%", !tbaa !2
  %2 = add i16 %1, 1
  %3 = sitofp i16 %2 to double
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string5)
  %4 = tail call i32 @llvm.lrint.i32.f64(double %3)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 %4)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %4)
  %5 = add nsw i16 %0, -1
  %exitcond = icmp eq i16 %5, 0
  br i1 %exitcond, label %b6, label %b5, !prof !12

b6:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string6)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

declare cc 1005 void @llrm.qb.B$RDI2(ptr addrspace(1) nocapture noretain) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1) nocallback

declare i32 @llvm.lrint.i32.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @llrm.qb.B$PSI4(i32) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI4(i32) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nocallback nounwind noreturn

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
!11 = !{!"branch_weights", i32 1048574, i32 1}
!12 = !{!"branch_weights", i32 1, i32 1048574}
