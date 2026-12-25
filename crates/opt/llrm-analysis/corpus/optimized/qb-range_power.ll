target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"X#" = internal global [1 x double] zeroinitializer, align 8
@"Y#" = internal global [1 x double] zeroinitializer, align 8
@"K%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$string7 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string7, i16 4), [2 x i8] c"ok" }>
@$string8 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string8, i16 4), [2 x i8] c".\00" }>
@$string9 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string9, i16 4), [6 x i8] c"error\00" }>
@$data.0 = internal global i16 0
@$data.1 = internal global i16 0

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" noreturn personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$RSTB(i16 0)
          to label %b5 unwind label %landing

b5:
  store i16 1, ptr @"K%", !tbaa !2
  store i16 10, ptr @$data.0, !tbaa !2
  store i16 1, ptr @$data.1, !tbaa !2
  br label %b6

b6:
  %0 = phi i16 [ %26, %b30 ], [ 1, %b5 ]
  %1 = phi i16 [ %25, %b30 ], [ 1, %b5 ]
  %2 = icmp sgt i16 %1, -1
  br i1 %2, label %b7, label %b8

b7:
  %3 = load i16, ptr @$data.0, !tbaa !2
  %4 = icmp sgt i16 %0, %3
  br i1 %4, label %b10, label %b9, !prof !12

b8:
  %5 = load i16, ptr @$data.0, !tbaa !2
  %6 = icmp slt i16 %0, %5
  br i1 %6, label %b10, label %b9, !prof !11

b9:
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$RDR8(ptr addrspace(1) addrspacecast (ptr @"X#" to ptr addrspace(1)))
          to label %30 unwind label %landing

b10:
  call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

b11:
  %7 = load double, ptr @"X#", align 8, !tbaa !2
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSR8(double %7)
          to label %31 unwind label %landing

b12:
  %8 = load double, ptr @"X#", align 8, !tbaa !2
  %9 = load double, ptr @"Y#", align 8, !tbaa !2
  %10 = fcmp ogt double %8, 0.000000e+00
  br i1 %10, label %b13, label %b14

b13:
  %11 = call double @llvm.log2.f64(double %8)
  %12 = fmul double %11, %9
  %13 = fcmp ult double %12, 3.276750e+04
  br i1 %13, label %b28, label %b22, !prof !14

b14:
  %14 = fcmp oeq double %8, 0.000000e+00
  br i1 %14, label %b15, label %b17

b15:
  %15 = fcmp ogt double %9, 0.000000e+00
  %16 = fcmp oeq double %9, 0.000000e+00
  %or.cond = or i1 %15, %16
  br i1 %or.cond, label %b28, label %b20, !prof !15

b17:
  %17 = call i32 @llvm.lrint.i32.f64(double %9)
  %18 = sitofp i32 %17 to double
  %19 = fcmp oeq double %9, %18
  br i1 %19, label %b18, label %b20, !prof !10

b18:
  %20 = fneg double %8
  %21 = call double @llvm.log2.f64(double %20)
  %22 = fmul double %21, %9
  %23 = fcmp ult double %22, 3.276750e+04
  br i1 %23, label %b28, label %b26, !prof !13

b20:
  store i16 3, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5)
          to label %35 unwind label %landing

b22:
  store i16 3, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %36 unwind label %landing

b26:
  store i16 3, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %34 unwind label %landing

b28:
  store i16 4, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string7)
          to label %b29 unwind label %landing

b29:
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string8)
          to label %b30 unwind label %landing

b30:
  %24 = load i16, ptr @"K%", !tbaa !2
  %25 = load i16, ptr @$data.1, !tbaa !2
  %26 = add nsw i16 %25, %24
  store i16 %26, ptr @"K%", !tbaa !2
  br label %b6

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %27 = extractvalue { ptr, i32 } %landed, 1
  %28 = trunc i32 %27 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %28)
  %29 = load i16, ptr %site
  switch i16 %29, label %37 [
    i16 0, label %b5
    i16 1, label %b11
    i16 2, label %b12
    i16 3, label %b28
    i16 4, label %b29
    i16 5, label %b30
  ]

30:
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$RDR8(ptr addrspace(1) addrspacecast (ptr @"Y#" to ptr addrspace(1)))
          to label %b11 unwind label %landing

31:
  %32 = load double, ptr @"Y#", align 8, !tbaa !2
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSR8(double %32)
          to label %33 unwind label %landing

33:
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEOS()
          to label %b12 unwind label %landing

34:
  unreachable

35:
  unreachable

36:
  unreachable

37:
  unreachable
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) noreturn

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1) nounwind

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$RSTB(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$RDR8(ptr addrspace(1) nocapture noretain) addrspace(1)

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nounwind noreturn

declare cc 1005 void @llrm.qb.B$PSR8(double) addrspace(1)

declare cc 1005 void @llrm.qb.B$PEOS() addrspace(1)

declare double @llvm.log2.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i32 @llvm.lrint.i32.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare double @llvm.exp2.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1)

define internal fastcc void @__main$handler(i16 %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse personality ptr addrspace(1) @llrm.qb.personality {
entry:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string9)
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
!11 = !{!"branch_weights", i32 1, i32 1048575}
!12 = !{!"branch_weights", i32 1, i32 1048575}
!13 = !{!"branch_weights", i32 1048575, i32 1}
!14 = !{!"branch_weights", i32 1048575, i32 1}
!15 = !{!"branch_weights", i32 2097151, i32 1}
