target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"PA%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$string4 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string4, i16 4), [4 x i8] c"PA=\00" }>
@$string5 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string5, i16 4), [4 x i8] c"DONE" }>
@"KON%.0" = internal global i16 0, align 2
@"KON%.1" = internal global i16 0, align 2

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn {
b1:
  store i16 355, ptr @"PA%", !tbaa !2
  store i16 1, ptr @"KON%.0", !tbaa !4
  br label %b5

b5:
  %0 = phi i16 [ %1, %b5 ], [ 10, %b1 ]
  tail call cc 1000 addrspace(1) void @TURN()
  %1 = add nsw i16 %0, -1
  %exitcond = icmp eq i16 %1, 0
  br i1 %exitcond, label %b6, label %b5, !prof !12

b6:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string4)
  %2 = load i16, ptr @"PA%", !tbaa !2
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %2)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string5)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

define cc 1000 void @TURN() addrspace(1) mustprogress "llrm-fp-eval"="x87-extended" memory(readwrite, argmem: none, inaccessiblemem: none) willreturn nounwind nofree nosync norecurse {
b1:
  %0 = load i16, ptr @"KON%.0", !tbaa !4
  %1 = icmp eq i16 %0, 1
  br i1 %1, label %b5, label %b11

b3:
  ret void

b5:
  %2 = load i16, ptr @"PA%", !tbaa !2
  %3 = add i16 %2, 1
  store i16 %3, ptr @"PA%", !tbaa !2
  %4 = icmp sgt i16 %3, 360
  br i1 %4, label %b7, label %b11

b7:
  %5 = add nsw i16 %2, -359
  store i16 %5, ptr @"PA%", !tbaa !2
  br label %b11

b11:
  %6 = load i16, ptr @"KON%.1", !tbaa !4
  %7 = icmp eq i16 %6, 1
  br i1 %7, label %b12, label %b3

b12:
  %8 = load i16, ptr @"PA%", !tbaa !2
  %9 = add i16 %8, -1
  store i16 %9, ptr @"PA%", !tbaa !2
  %10 = icmp slt i16 %9, 0
  br i1 %10, label %b14, label %b3

b14:
  %11 = add nsw i16 %8, 359
  store i16 %11, ptr @"PA%", !tbaa !2
  br label %b3
}

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1) nocallback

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
