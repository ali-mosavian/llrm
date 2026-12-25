target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$string4 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string4, i16 4), [2 x i8] c"T=" }>
@$string5 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string5, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  br label %0

0:
  %1 = phi i16 [ %11, %b11 ], [ 0, %b1 ]
  %2 = phi i16 [ 0, %b1 ], [ %8, %b11 ]
  %3 = phi i16 [ 0, %b1 ], [ %10, %b11 ]
  br label %b10

b6:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string4)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %8)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string5)
  ret void

b10:
  %4 = phi i16 [ %math, %b10 ], [ -6, %0 ]
  %5 = phi i16 [ %2, %0 ], [ %8, %b10 ]
  %6 = add i16 %1, %4
  %7 = add i16 %6, 6
  %8 = add i16 %5, %7
  %9 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %4, i16 1)
  %math = extractvalue { i16, i1 } %9, 0
  %ov = extractvalue { i16, i1 } %9, 1
  br i1 %ov, label %b11, label %b10

b11:
  %10 = add nuw nsw i16 %3, 1
  %11 = add nuw nsw i16 %1, 10
  %exitcond1 = icmp eq i16 %10, 5
  br i1 %exitcond1, label %b6, label %0
}

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare { i16, i1 } @llvm.uadd.with.overflow.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
