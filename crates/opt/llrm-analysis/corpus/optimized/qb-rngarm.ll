target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"VALUES%" = internal unnamed_addr global [4 x i16] zeroinitializer, align 2
@"FACTOR%" = internal global [1 x i16] zeroinitializer, align 2
@"TOTAL%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$string5 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string5, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDI2(ptr addrspace(1) addrspacecast (ptr @"FACTOR%" to ptr addrspace(1)))
  %promoted = load i16, ptr @"TOTAL%", align 2
  %0 = load i16, ptr @"FACTOR%", !tbaa !2
  br label %b5

b5:
  %1 = phi i16 [ %13, %b9 ], [ -20, %b1 ]
  %2 = phi i16 [ 0, %b1 ], [ %12, %b9 ]
  %3 = phi i16 [ %promoted, %b1 ], [ %11, %b9 ]
  %4 = icmp samesign ult i16 %2, 4
  br i1 %4, label %b7, label %b9

b6:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %11)
  %5 = load i16, ptr @"VALUES%", !tbaa !4
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %5)
  %6 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"VALUES%", i16 6), !tbaa !4
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %6)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string5)
  ret void

b7:
  %7 = add i16 %0, %2
  %8 = getelementptr i8, ptr @"VALUES%", i16 %1
  %9 = getelementptr i8, ptr %8, i16 20
  store i16 %7, ptr %9, !tbaa !4
  %10 = add i16 %3, %0
  store i16 %10, ptr @"TOTAL%", !tbaa !2
  br label %b9

b9:
  %11 = phi i16 [ %3, %b5 ], [ %10, %b7 ]
  %12 = add nuw nsw i16 %2, 1
  %13 = add nsw i16 %1, 2
  %exitcond = icmp eq i16 %13, 0
  br i1 %exitcond, label %b6, label %b5
}

declare cc 1005 void @llrm.qb.B$RDI2(ptr addrspace(1) nocapture noretain) addrspace(1) nocallback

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
