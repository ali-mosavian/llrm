target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"M%" = internal unnamed_addr global [401 x i16] zeroinitializer, align 2
@$string4 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string4, i16 4), [2 x i8] c"T=" }>
@$string5 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string5, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = getelementptr i8, ptr @"M%", i16 40
  br label %1

1:
  %2 = phi ptr [ %10, %b11 ], [ %0, %b1 ]
  %3 = phi i16 [ 0, %b1 ], [ %9, %b11 ]
  br label %b10

b10:
  %4 = phi i16 [ %8, %b10 ], [ %3, %1 ]
  %5 = phi i16 [ %7, %b10 ], [ -40, %1 ]
  %6 = getelementptr i8, ptr %2, i16 %5
  store i16 %4, ptr %6, !tbaa !4
  %7 = add nsw i16 %5, 2
  %8 = add nuw nsw i16 %4, 1
  %exitcond = icmp eq i16 %7, 0
  br i1 %exitcond, label %b11, label %b10

b11:
  %9 = add nuw nsw i16 %3, 1
  %10 = getelementptr i8, ptr %2, i16 40
  %exitcond1 = icmp eq i16 %9, 20
  br i1 %exitcond1, label %11, label %1

11:
  br label %b15

b15:
  %12 = phi i16 [ -840, %11 ], [ %18, %b15 ]
  %13 = phi i16 [ %17, %b15 ], [ 0, %11 ]
  %14 = getelementptr i8, ptr @"M%", i16 %12
  %15 = getelementptr i8, ptr %14, i16 840
  %16 = load i16, ptr %15, !tbaa !4
  %17 = add i16 %16, %13
  %18 = add nsw i16 %12, 42
  %exitcond2 = icmp eq i16 %18, 0
  br i1 %exitcond2, label %b16, label %b15

b16:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string4)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %17)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string5)
  ret void
}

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
!9 = !{!"branch_weights", i32 1, i32 1048575}
!10 = !{!"branch_weights", i32 1048575, i32 1}
