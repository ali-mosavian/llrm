target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"X#" = internal global [1 x double] zeroinitializer, align 8
@"S!" = internal global [1 x float] zeroinitializer, align 4
@"K%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$string5 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string5, i16 4), [2 x i8] c"ok" }>
@$string6 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string6, i16 4), [2 x i8] c".\00" }>
@$string8 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string8, i16 4), [2 x i8] c"ok" }>
@$string9 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string9, i16 4), [2 x i8] c".\00" }>
@$string10 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string10, i16 4), [6 x i8] c"error\00" }>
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
  store i16 8, ptr @$data.0, !tbaa !2
  store i16 1, ptr @$data.1, !tbaa !2
  br label %b7

b7:
  %0 = phi i16 [ %12, %b19 ], [ 1, %b6 ]
  %1 = phi i16 [ %11, %b19 ], [ 1, %b6 ]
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
  store i16 6, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$RSTB(i16 1)
          to label %b20 unwind label %landing

b12:
  %7 = load double, ptr @"X#", align 8, !tbaa !2
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSR8(double %7)
          to label %29 unwind label %landing

b14:
  %8 = load double, ptr @"X#", align 8, !tbaa !2
  %9 = fcmp ult double %8, 0x40D62E2CD0B73AF5
  br i1 %9, label %b17, label %b15, !prof !11

b15:
  store i16 3, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %30 unwind label %landing

b17:
  store i16 4, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string5)
          to label %b18 unwind label %landing

b18:
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string6)
          to label %b19 unwind label %landing

b19:
  %10 = load i16, ptr @"K%", !tbaa !2
  %11 = load i16, ptr @$data.1, !tbaa !2
  %12 = add nsw i16 %11, %10
  store i16 %12, ptr @"K%", !tbaa !2
  br label %b7

b20:
  store i16 1, ptr @"K%", !tbaa !2
  store i16 4, ptr @$data.2, !tbaa !2
  store i16 1, ptr @$data.3, !tbaa !2
  br label %b21

b21:
  %13 = phi i16 [ %25, %b32 ], [ 1, %b20 ]
  %14 = phi i16 [ %24, %b32 ], [ 1, %b20 ]
  %15 = icmp sgt i16 %14, -1
  br i1 %15, label %b22, label %b23

b22:
  %16 = load i16, ptr @$data.2, !tbaa !2
  %17 = icmp sgt i16 %13, %16
  br i1 %17, label %b25, label %b24, !prof !13

b23:
  %18 = load i16, ptr @$data.2, !tbaa !2
  %19 = icmp slt i16 %13, %18
  br i1 %19, label %b25, label %b24, !prof !12

b24:
  store i16 7, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$RDR4(ptr addrspace(1) addrspacecast (ptr @"S!" to ptr addrspace(1)))
          to label %b26 unwind label %landing

b25:
  call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

b26:
  %20 = load float, ptr @"S!", align 4, !tbaa !2
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSR4(float %20)
          to label %31 unwind label %landing

b27:
  %21 = load float, ptr @"S!", align 4, !tbaa !2
  %22 = fcmp ult float %21, 0x40D62E2CE0000000
  br i1 %22, label %b30, label %b28, !prof !14

b28:
  store i16 9, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %32 unwind label %landing

b30:
  store i16 10, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string8)
          to label %b31 unwind label %landing

b31:
  store i16 11, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string9)
          to label %b32 unwind label %landing

b32:
  %23 = load i16, ptr @"K%", !tbaa !2
  %24 = load i16, ptr @$data.3, !tbaa !2
  %25 = add nsw i16 %24, %23
  store i16 %25, ptr @"K%", !tbaa !2
  br label %b21

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %26 = extractvalue { ptr, i32 } %landed, 1
  %27 = trunc i32 %26 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %27)
  %28 = load i16, ptr %site
  switch i16 %28, label %33 [
    i16 0, label %b6
    i16 1, label %b12
    i16 2, label %b14
    i16 3, label %b17
    i16 4, label %b18
    i16 5, label %b19
    i16 6, label %b20
    i16 7, label %b26
    i16 8, label %b27
    i16 9, label %b30
    i16 10, label %b31
    i16 11, label %b32
  ]

29:
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEOS()
          to label %b14 unwind label %landing

30:
  unreachable

31:
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEOS()
          to label %b27 unwind label %landing

32:
  unreachable

33:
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

declare double @llvm.exp.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1)

declare cc 1005 void @llrm.qb.B$RDR4(ptr addrspace(1) nocapture noretain) addrspace(1)

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nounwind noreturn

declare cc 1005 void @llrm.qb.B$PSR4(float) addrspace(1)

declare float @llvm.exp.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

define internal fastcc void @__main$handler(i16 %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse personality ptr addrspace(1) @llrm.qb.personality {
entry:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string10)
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
!14 = !{!"branch_weights", i32 1048575, i32 1}
