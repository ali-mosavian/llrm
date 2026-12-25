target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"X%" = internal global [1 x i16] zeroinitializer, align 2
@"Y&" = internal unnamed_addr global [1 x i32] zeroinitializer, align 4
@b$seg = external global [2 x i8]

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  store i16 ptrtoint (ptr addrspace(2) addrspacecast (ptr @"X%" to ptr addrspace(2)) to i16), ptr @b$seg, !tbaa !2
  %promoted1 = load i32, ptr @"Y&", align 4
  br label %b5

b5:
  %0 = phi i8 [ 0, %b1 ], [ %7, %b5 ]
  %1 = phi i16 [ 0, %b1 ], [ %6, %b5 ]
  %2 = phi i32 [ %promoted1, %b1 ], [ %5, %b5 ]
  store volatile i8 %0, ptr addrspace(1) addrspacecast (ptr @"X%" to ptr addrspace(1)), !tbaa !2
  %tmp = trunc i16 %1 to i8
  store volatile i8 %tmp, ptr addrspace(1) getelementptr (i8, ptr addrspace(1) addrspacecast (ptr @"X%" to ptr addrspace(1)), i16 1), !tbaa !2
  %3 = load i16, ptr @"X%", !tbaa !2
  %4 = sext i16 %3 to i32
  %5 = add i32 %2, %4
  store i32 %5, ptr @"Y&", align 4, !tbaa !2
  %6 = add nuw nsw i16 %1, 11
  %7 = add nuw i8 %0, 37
  %exitcond = icmp eq i16 %6, 66
  br i1 %exitcond, label %b6, label %b5

b6:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$DSG0()
  %8 = load i16, ptr @"X%", !tbaa !2
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %8)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %5)
  ret void
}

declare cc 1005 void @llrm.qb.B$DSG0() addrspace(1) nocallback nounwind

declare cc 1005 void @llrm.qb.B$PSI2(i16) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI4(i32) addrspace(1) nocallback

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
