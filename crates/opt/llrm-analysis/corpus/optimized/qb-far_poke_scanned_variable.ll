target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal unnamed_addr global [8 x i8] zeroinitializer
@"Z%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"W%" = internal global [1 x i16] zeroinitializer, align 2
@"ROUND%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@b$seg = external global [2 x i8]
@"FOUND%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  store i16 1, ptr @"W%", !tbaa !2
  store i16 1, ptr @"ROUND%", !tbaa !2
  store i32 65539, ptr @$data
  %0 = add i16 ptrtoint (ptr addrspace(1) addrspacecast (ptr @"W%" to ptr addrspace(1)) to i16), -1024
  %1 = tail call i16 @llvm.smax.i16(i16 %0, i16 0)
  %2 = add nuw i16 %1, 2048
  %3 = add nuw i16 %1, 2048
  br label %b2

b2:
  %4 = phi i16 [ %45, %b21 ], [ 1, %b1 ]
  %5 = phi i16 [ %49, %b21 ], [ 1, %b1 ]
  %6 = icmp sgt i16 %4, -1
  br i1 %6, label %b3, label %b4

b3:
  %7 = load i16, ptr @$data, !tbaa !2
  %8 = icmp sgt i16 %5, %7
  br i1 %8, label %b6, label %b5

b4:
  %9 = load i16, ptr @$data, !tbaa !2
  %10 = icmp slt i16 %5, %9
  br i1 %10, label %b6, label %b5

b5:
  %11 = icmp sgt i16 %1, %2
  %12 = mul i16 %5, 257
  %13 = add i16 %12, 21000
  store i16 %13, ptr @"Z%", !tbaa !2
  %14 = sdiv i16 %13, 256
  store i16 ptrtoint (ptr addrspace(2) addrspacecast (ptr @"W%" to ptr addrspace(2)) to i16), ptr @b$seg, !tbaa !2
  store i16 -1, ptr @"FOUND%", !tbaa !2
  store i16 %2, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 4), !tbaa !2
  store i16 1, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 6), !tbaa !2
  br i1 %11, label %b21, label %15

15:
  %16 = trunc i16 %13 to i8
  br label %b13

b6:
  %17 = load i16, ptr @"Z%", !tbaa !2
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %17)
  ret void

b13:
  %18 = phi i16 [ %1, %15 ], [ %28, %b17 ]
  %19 = getelementptr i8, ptr addrspace(1) addrspacecast (ptr addrspace(2) addrspacecast (ptr @"W%" to ptr addrspace(2)) to ptr addrspace(1)), i16 %18
  %20 = load volatile i8, ptr addrspace(1) %19
  %21 = icmp eq i8 %20, %16
  %22 = getelementptr i8, ptr addrspace(1) %19, i16 1
  %23 = load volatile i8, ptr addrspace(1) %22
  %24 = zext i8 %23 to i16
  %25 = icmp eq i16 %14, %24
  %26 = and i1 %21, %25
  br i1 %26, label %b14, label %b17

b14:
  store i16 %18, ptr @"FOUND%", !tbaa !2
  %27 = icmp sgt i16 %18, -1
  br i1 %27, label %b19, label %b21

b17:
  %28 = add nuw i16 %18, 1
  %29 = icmp eq i16 %18, %3
  br i1 %29, label %b21, label %b13

b19:
  %30 = trunc i16 %5 to i8
  %31 = add i8 %30, 99
  %32 = getelementptr i8, ptr addrspace(1) addrspacecast (ptr addrspace(2) addrspacecast (ptr @"W%" to ptr addrspace(2)) to ptr addrspace(1)), i16 %18
  store volatile i8 %31, ptr addrspace(1) %32
  %33 = load i16, ptr @"FOUND%", !tbaa !2
  %34 = load i16, ptr @b$seg, !tbaa !2
  %35 = inttoptr i16 %34 to ptr addrspace(2)
  %36 = addrspacecast ptr addrspace(2) %35 to ptr addrspace(1)
  %37 = getelementptr i8, ptr addrspace(1) %36, i16 %33
  %38 = getelementptr i8, ptr addrspace(1) %37, i16 1
  store volatile i8 0, ptr addrspace(1) %38
  %39 = load i16, ptr @"ROUND%", !tbaa !2
  %40 = load i16, ptr @"FOUND%", !tbaa !2
  %41 = load i16, ptr @"Z%", !tbaa !2
  %42 = load i16, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 2), !tbaa !2
  %43 = icmp sgt i16 %40, -1
  %44 = sext i1 %43 to i16
  br label %b21

b21:
  %45 = phi i16 [ %4, %b14 ], [ %42, %b19 ], [ %4, %b5 ], [ %4, %b17 ]
  %46 = phi i16 [ %13, %b14 ], [ %41, %b19 ], [ %13, %b5 ], [ %13, %b17 ]
  %47 = phi i16 [ 0, %b14 ], [ %44, %b19 ], [ 0, %b5 ], [ 0, %b17 ]
  %48 = phi i16 [ %5, %b14 ], [ %39, %b19 ], [ %5, %b5 ], [ %5, %b17 ]
  tail call cc 1005 addrspace(1) void @llrm.qb.B$DSG0()
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %48)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %47)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %46)
  %49 = add nsw i16 %45, %48
  store i16 %49, ptr @"ROUND%", !tbaa !2
  br label %b2
}

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$DSG0() addrspace(1) nocallback nounwind

declare cc 1005 void @llrm.qb.B$PSI2(i16) addrspace(1) nocallback

declare i16 @llvm.smax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
