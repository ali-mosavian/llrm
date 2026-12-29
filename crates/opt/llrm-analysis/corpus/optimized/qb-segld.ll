target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"A%" = internal global [18 x i8] zeroinitializer
@$string3 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string3, i16 4), [2 x i8] c"T=" }>
@$string4 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string4, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 100, i16 2, i16 257, ptr @"A%")
  %0 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"A%", i16 2), !tbaa !2
  %1 = inttoptr i16 %0 to ptr addrspace(2), !llrm.descriptor !13
  br label %2

2:
  %3 = phi i16 [ 1, %b1 ], [ %11, %b11 ]
  br label %b10

b6:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string3)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 1050)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string4)
  ret void

b10:
  %4 = phi i16 [ %10, %b10 ], [ -40, %2 ]
  %5 = phi i16 [ 1, %2 ], [ %9, %b10 ]
  %6 = addrspacecast ptr addrspace(2) %1 to ptr addrspace(1)
  %7 = getelementptr i8, ptr addrspace(1) %6, i16 %4
  %8 = getelementptr i8, ptr addrspace(1) %7, i16 42
  store i16 %5, ptr addrspace(1) %8, !tbaa !10
  %9 = add nuw nsw i16 %5, 1
  %10 = add nsw i16 %4, 2
  %exitcond = icmp eq i16 %10, 0
  br i1 %exitcond, label %b11, label %b10

b11:
  %11 = add nuw nsw i16 %3, 1
  %exitcond1 = icmp eq i16 %11, 6
  br i1 %exitcond1, label %b6, label %2
}

declare cc 1000 void @llrm.qb.B$DDIM(i16, i16, i16, i16, ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1) nocallback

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
!9 = !{!"allocation.0", !3, i64 0}
!10 = !{!9, !9, i64 0}
!11 = !{!"branch_weights", i32 1, i32 1048575}
!12 = !{!"branch_weights", i32 1048575, i32 1}
!13 = !{}
