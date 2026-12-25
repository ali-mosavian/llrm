target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"H&" = internal global [46 x i8] zeroinitializer
@"G%" = internal global [46 x i8] zeroinitializer

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 0, i16 32766, i16 4, i16 257, ptr @"H&")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 -2, i16 0, i16 -2, i16 32764, i16 2, i16 258, ptr @"G%")
  %0 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"H&", i16 2), !tbaa !2
  %1 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"H&", i16 10), !tbaa !2
  %2 = inttoptr i16 %0 to ptr addrspace(2), !llrm.descriptor !15
  %3 = addrspacecast ptr addrspace(2) %2 to ptr addrspace(1)
  %4 = getelementptr i8, ptr addrspace(1) %3, i16 %1
  store i32 5, ptr addrspace(1) %4, !tbaa !10
  %5 = getelementptr i8, ptr addrspace(1) %4, i16 -8
  store i32 7, ptr addrspace(1) %5, !tbaa !10
  %6 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 18), !tbaa !2
  %7 = mul i16 %6, -4
  %8 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %9 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %10 = inttoptr i16 %8 to ptr addrspace(2), !llrm.descriptor !15
  %11 = addrspacecast ptr addrspace(2) %10 to ptr addrspace(1)
  %12 = getelementptr i8, ptr addrspace(1) %11, i16 %9
  %13 = getelementptr i8, ptr addrspace(1) %12, i16 %7
  %14 = getelementptr i8, ptr addrspace(1) %13, i16 -4
  store i16 11, ptr addrspace(1) %14, !tbaa !12
  %15 = mul i16 %6, -8
  %16 = getelementptr i8, ptr addrspace(1) %12, i16 %15
  store i16 13, ptr addrspace(1) %16, !tbaa !12
  %17 = mul i16 %6, -25536
  %18 = getelementptr i8, ptr addrspace(1) %12, i16 %17
  %19 = getelementptr i8, ptr addrspace(1) %18, i16 -2
  store i16 17, ptr addrspace(1) %19, !tbaa !12
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 5)
  %20 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"H&", i16 2), !tbaa !2
  %21 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"H&", i16 10), !tbaa !2
  %22 = inttoptr i16 %20 to ptr addrspace(2), !llrm.descriptor !15
  %23 = addrspacecast ptr addrspace(2) %22 to ptr addrspace(1)
  %24 = getelementptr i8, ptr addrspace(1) %23, i16 %21
  %25 = getelementptr i8, ptr addrspace(1) %24, i16 -8
  %26 = load i32, ptr addrspace(1) %25, !tbaa !10
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 %26)
  %27 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 18), !tbaa !2
  %28 = mul i16 %27, -4
  %29 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %30 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %31 = inttoptr i16 %29 to ptr addrspace(2), !llrm.descriptor !15
  %32 = addrspacecast ptr addrspace(2) %31 to ptr addrspace(1)
  %33 = getelementptr i8, ptr addrspace(1) %32, i16 %30
  %34 = getelementptr i8, ptr addrspace(1) %33, i16 %28
  %35 = getelementptr i8, ptr addrspace(1) %34, i16 -4
  %36 = load i16, ptr addrspace(1) %35, !tbaa !12
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %36)
  %37 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 18), !tbaa !2
  %38 = mul i16 %37, -8
  %39 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %40 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %41 = inttoptr i16 %39 to ptr addrspace(2), !llrm.descriptor !15
  %42 = addrspacecast ptr addrspace(2) %41 to ptr addrspace(1)
  %43 = getelementptr i8, ptr addrspace(1) %42, i16 %40
  %44 = getelementptr i8, ptr addrspace(1) %43, i16 %38
  %45 = load i16, ptr addrspace(1) %44, !tbaa !12
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %45)
  %46 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 18), !tbaa !2
  %47 = mul i16 %46, -25536
  %48 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %49 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %50 = inttoptr i16 %48 to ptr addrspace(2), !llrm.descriptor !15
  %51 = addrspacecast ptr addrspace(2) %50 to ptr addrspace(1)
  %52 = getelementptr i8, ptr addrspace(1) %51, i16 %49
  %53 = getelementptr i8, ptr addrspace(1) %52, i16 %47
  %54 = getelementptr i8, ptr addrspace(1) %53, i16 -2
  %55 = load i16, ptr addrspace(1) %54, !tbaa !12
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %55)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 -2)
  ret void
}

declare cc 1000 void @llrm.qb.B$RDIM(i16, i16, i16, i16, ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PSI4(i32) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PSI2(i16) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1) nocallback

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
!11 = !{!"allocation.1", !3, i64 0}
!12 = !{!11, !11, i64 0}
!13 = !{!"branch_weights", i32 1, i32 1048575}
!14 = !{!"branch_weights", i32 1048575, i32 1}
!15 = !{}
