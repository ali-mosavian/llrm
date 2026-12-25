target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"X#" = internal global [1 x double] zeroinitializer, align 8
@"K%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$string5 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string5, i16 4), [6 x i8] c"log ok" }>
@$string6 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string6, i16 4), [6 x i8] c"sqr ok" }>
@$string7 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string7, i16 4), [2 x i8] c".\00" }>
@$string9 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string9, i16 4), [6 x i8] c"sin ok" }>
@$string10 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string10, i16 4), [6 x i8] c"cos ok" }>
@$string11 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string11, i16 4), [6 x i8] c"tan ok" }>
@$string12 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string12, i16 4), [2 x i8] c".\00" }>
@$string13 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string13, i16 4), [6 x i8] c"error\00" }>
@$data.0 = internal global i16 0
@$data.1 = internal global i16 0
@$data.2 = internal global i16 0
@$data.3 = internal global i16 0

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" noreturn personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$RSTB(i16 0)
          to label %b6 unwind label %landing

b6:
  store i16 1, ptr @"K%", !tbaa !2
  store i16 6, ptr @$data.0, !tbaa !2
  store i16 1, ptr @$data.1, !tbaa !2
  br label %b7

b7:
  %0 = phi i16 [ %12, %b20 ], [ 1, %b6 ]
  %1 = phi i16 [ %11, %b20 ], [ 1, %b6 ]
  %2 = icmp sgt i16 %1, -1
  br i1 %2, label %b8, label %b9

b8:
  %3 = load i16, ptr @$data.0, !tbaa !2
  %4 = icmp sgt i16 %0, %3
  br i1 %4, label %b11, label %b10

b9:
  %5 = load i16, ptr @$data.0, !tbaa !2
  %6 = icmp slt i16 %0, %5
  br i1 %6, label %b11, label %b10

b10:
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$RDR8(ptr addrspace(1) addrspacecast (ptr @"X#" to ptr addrspace(1)))
          to label %b12 unwind label %landing

b11:
  store i16 7, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$RSTB(i16 1)
          to label %b21 unwind label %landing

b12:
  %7 = load double, ptr @"X#", align 8, !tbaa !2
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSR8(double %7)
          to label %36 unwind label %landing

b13:
  %8 = load double, ptr @"X#", align 8, !tbaa !2
  %9 = fcmp ugt double %8, 0.000000e+00
  br i1 %9, label %b16, label %b14, !prof !11

b14:
  store i16 3, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5)
          to label %38 unwind label %landing

b16:
  store i16 4, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string5)
          to label %37 unwind label %landing

b17:
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string6)
          to label %b19 unwind label %landing

b19:
  store i16 6, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string7)
          to label %b20 unwind label %landing

b20:
  %10 = load i16, ptr @"K%", !tbaa !2
  %11 = load i16, ptr @$data.1, !tbaa !2
  %12 = add nsw i16 %11, %10
  store i16 %12, ptr @"K%", !tbaa !2
  br label %b7

b21:
  store i16 1, ptr @"K%", !tbaa !2
  store i16 7, ptr @$data.2, !tbaa !2
  store i16 1, ptr @$data.3, !tbaa !2
  br label %b22

b22:
  %13 = phi i16 [ %32, %b41 ], [ 1, %b21 ]
  %14 = phi i16 [ %31, %b41 ], [ 1, %b21 ]
  %15 = icmp sgt i16 %14, -1
  br i1 %15, label %b23, label %b24

b23:
  %16 = load i16, ptr @$data.2, !tbaa !2
  %17 = icmp sgt i16 %13, %16
  br i1 %17, label %b26, label %b25, !prof !13

b24:
  %18 = load i16, ptr @$data.2, !tbaa !2
  %19 = icmp slt i16 %13, %18
  br i1 %19, label %b26, label %b25, !prof !12

b25:
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$RDR8(ptr addrspace(1) addrspacecast (ptr @"X#" to ptr addrspace(1)))
          to label %b27 unwind label %landing

b26:
  call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

b27:
  %20 = load double, ptr @"X#", align 8, !tbaa !2
  store i16 9, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSR8(double %20)
          to label %39 unwind label %landing

b28:
  %21 = load double, ptr @"X#", align 8, !tbaa !2
  %22 = call double @llvm.fabs.f64(double %21)
  %23 = fcmp ogt double %22, 0x41E0000000000000
  br i1 %23, label %b29, label %b31, !prof !9

b29:
  store i16 10, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5)
          to label %44 unwind label %landing

b31:
  store i16 11, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string9)
          to label %40 unwind label %landing

b32:
  %24 = load double, ptr @"X#", align 8, !tbaa !2
  %25 = call double @llvm.fabs.f64(double %24)
  %26 = fcmp ogt double %25, 0x41E0000000000000
  br i1 %26, label %b33, label %b35, !prof !9

b33:
  store i16 12, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5)
          to label %43 unwind label %landing

b35:
  store i16 13, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string10)
          to label %41 unwind label %landing

b36:
  %27 = load double, ptr @"X#", align 8, !tbaa !2
  %28 = call double @llvm.fabs.f64(double %27)
  %29 = fcmp ogt double %28, 0x41E0000000000000
  br i1 %29, label %b37, label %b39, !prof !9

b37:
  store i16 14, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5)
          to label %42 unwind label %landing

b39:
  store i16 15, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string11)
          to label %b40 unwind label %landing

b40:
  store i16 16, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string12)
          to label %b41 unwind label %landing

b41:
  %30 = load i16, ptr @"K%", !tbaa !2
  %31 = load i16, ptr @$data.3, !tbaa !2
  %32 = add nsw i16 %31, %30
  store i16 %32, ptr @"K%", !tbaa !2
  br label %b22

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %33 = extractvalue { ptr, i32 } %landed, 1
  %34 = trunc i32 %33 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %34)
  %35 = load i16, ptr %site
  switch i16 %35, label %45 [
    i16 0, label %b6
    i16 1, label %b12
    i16 2, label %b13
    i16 3, label %b16
    i16 4, label %b17
    i16 5, label %b19
    i16 6, label %b20
    i16 7, label %b21
    i16 8, label %b27
    i16 9, label %b28
    i16 10, label %b31
    i16 11, label %b32
    i16 12, label %b35
    i16 13, label %b36
    i16 14, label %b39
    i16 15, label %b40
    i16 16, label %b41
  ]

36:
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEOS()
          to label %b13 unwind label %landing

37:
  store i16 4, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEOS()
          to label %b17 unwind label %landing

38:
  unreachable

39:
  store i16 9, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEOS()
          to label %b28 unwind label %landing

40:
  store i16 11, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEOS()
          to label %b32 unwind label %landing

41:
  store i16 13, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEOS()
          to label %b36 unwind label %landing

42:
  unreachable

43:
  unreachable

44:
  unreachable

45:
  unreachable
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) noreturn

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1) nounwind

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$RSTB(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$RDR8(ptr addrspace(1) nocapture noretain) addrspace(1)

declare cc 1005 void @llrm.qb.B$PSR8(double) addrspace(1)

declare cc 1005 void @llrm.qb.B$PEOS() addrspace(1)

declare double @llvm.log.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare double @llvm.sqrt.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1)

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nounwind noreturn

declare double @llvm.fabs.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare double @llvm.sin.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare double @llvm.cos.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

define internal fastcc void @__main$handler(i16 %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse personality ptr addrspace(1) @llrm.qb.personality {
entry:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string13)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %0)
  tail call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  ret void
}

declare i32 @llrm.qb.personality(...) addrspace(1)

declare cc 1000 void @llrm.qb.onerror(i1) addrspace(1) nounwind frame_bound

declare cc 1000 void @llrm.qb.frame(ptr) addrspace(1) nounwind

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
!11 = !{!"branch_weights", i32 1048575, i32 1}
!12 = !{!"branch_weights", i32 1, i32 1048575}
!13 = !{!"branch_weights", i32 1, i32 1048575}
