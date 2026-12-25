target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$string6 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string6, i16 4), [4 x i8] c"exp\00" }>
@$string8 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string8, i16 4), [4 x i8] c"log\00" }>
@$string10 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string10, i16 4), [4 x i8] c"sin\00" }>
@$string12 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string12, i16 4), [4 x i8] c"done" }>
@$string13 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string13, i16 4), [4 x i8] c"err\00" }>
@$data.2 = internal global i16 0
@$data.3 = internal global i16 0

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" noreturn personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  %0 = fmul float 1.000000e+10, 1.000000e+03
  %1 = call float @llvm.fabs.f32(float %0)
  %2 = call float @llvm.sin.f32(float %0)
  %3 = fpround float %2 to float
  br label %b5

b5:
  %storemerge = phi i16 [ 1, %frame ], [ %10, %b12 ]
  %4 = icmp sgt i16 %storemerge, 3
  br i1 %4, label %b8, label %b7

b7:
  %5 = sitofp i16 %storemerge to double
  %6 = fmul double %5, 3.000000e+04
  %7 = fcmp ult double %6, 0x40D62E2CD0B73AF5
  br i1 %7, label %b11, label %b9, !prof !11

b8:
  store i16 2, ptr @$data.2, !tbaa !2
  store i16 1, ptr @$data.3, !tbaa !2
  br label %b13

b9:
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %30 unwind label %landing

b11:
  %8 = phi i16 [ %25, %landing ], [ %storemerge, %b7 ]
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string6)
          to label %29 unwind label %landing

b12:
  %9 = phi i16 [ %8, %29 ], [ %25, %landing ]
  %10 = add nsw i16 %9, 1
  br label %b5

b13:
  %11 = phi i16 [ %23, %b21 ], [ 0, %b8 ]
  %12 = phi i16 [ %22, %b21 ], [ 1, %b8 ]
  %13 = icmp sgt i16 %12, -1
  br i1 %13, label %b14, label %b15

b14:
  %14 = load i16, ptr @$data.2, !tbaa !2
  %15 = icmp sgt i16 %11, %14
  br i1 %15, label %b17, label %b16

b15:
  %16 = load i16, ptr @$data.2, !tbaa !2
  %17 = icmp slt i16 %11, %16
  br i1 %17, label %b17, label %b16

b16:
  %18 = add i16 %11, -1
  %19 = icmp sgt i16 %18, 0
  br i1 %19, label %b20, label %b18, !prof !12

b17:
  store i16 4, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string10)
          to label %33 unwind label %landing

b18:
  store i16 2, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5)
          to label %32 unwind label %landing

b20:
  %20 = phi i16 [ %25, %landing ], [ %11, %b16 ]
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string8)
          to label %31 unwind label %landing

b21:
  %21 = phi i16 [ %20, %31 ], [ %25, %landing ]
  %22 = load i16, ptr @$data.3, !tbaa !2
  %23 = add nsw i16 %22, %21
  br label %b13

b23:
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5)
          to label %35 unwind label %landing

b24:
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PER4(float %3)
          to label %b25 unwind label %landing

b25:
  %24 = phi i16 [ %11, %b24 ], [ %25, %landing ]
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string12)
          to label %b26 unwind label %landing

b26:
  call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

landing:
  %25 = phi i16 [ %24, %b25 ], [ %11, %b23 ], [ %11, %b24 ], [ %11, %b17 ], [ %11, %b18 ], [ %20, %31 ], [ %20, %b20 ], [ %storemerge, %b9 ], [ %8, %29 ], [ %8, %b11 ]
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %26 = extractvalue { ptr, i32 } %landed, 1
  %27 = trunc i32 %26 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %27)
  %28 = load i16, ptr %site
  switch i16 %28, label %36 [
    i16 0, label %b11
    i16 1, label %b12
    i16 2, label %b20
    i16 3, label %b21
    i16 4, label %b25
    i16 5, label %b26
  ]

29:
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %8)
          to label %b12 unwind label %landing

30:
  unreachable

31:
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %20)
          to label %b21 unwind label %landing

32:
  unreachable

33:
  %34 = fcmp ogt float %1, 0x41E0000000000000
  store i16 4, ptr %site
  br i1 %34, label %b23, label %b24, !prof !9

35:
  unreachable

36:
  unreachable
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) noreturn

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1) nounwind

declare cc 1005 void @llrm.qb.B$PSI2(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$PEI4(i32) addrspace(1)

declare double @llvm.exp.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare float @llvm.log.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare float @llvm.fabs.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare float @llvm.sin.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @llrm.qb.B$PER4(float) addrspace(1)

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1)

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nounwind noreturn

define internal fastcc void @__main$handler(i16 %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse personality ptr addrspace(1) @llrm.qb.personality {
entry:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string13)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %0)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 0)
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
!12 = !{!"branch_weights", i32 1048575, i32 1}
