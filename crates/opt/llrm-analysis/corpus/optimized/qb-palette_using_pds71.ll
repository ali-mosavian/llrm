target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"P&" = internal global [256 x i32] zeroinitializer, align 4
@P$descriptor = internal constant <{ ptr addrspace(1), [6 x i8], ptr, [6 x i8] }> <{ ptr addrspace(1) addrspacecast (ptr @"P&" to ptr addrspace(1)), [6 x i8] c"\00\00\00\00\01@", ptr @"P&", [6 x i8] c"\04\00\00\01\00\00" }>
@"Q&" = internal global [4 x i32] zeroinitializer, align 4
@Q$descriptor = internal constant <{ ptr addrspace(1), [6 x i8], ptr, [6 x i8] }> <{ ptr addrspace(1) addrspacecast (ptr @"Q&" to ptr addrspace(1)), [6 x i8] c"\00\00\00\00\01@", ptr @"Q&", [6 x i8] c"\04\00\04\00\00\00" }>
@"I%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$string5 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string5, i16 4), [4 x i8] c"kept" }>
@$string6 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string6, i16 4), [6 x i8] c"caught" }>
@$data.2 = internal global i16 0
@$data.3 = internal global i16 0

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" noreturn llrm-end-biased personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$CSCN(i16 1, i16 13, i16 2)
          to label %0 unwind label %landing

0:
  %1 = phi i16 [ %45, %landing ], [ 0, %frame ]
  %2 = mul i16 %1, 5
  %3 = shl i16 %1, 2
  %4 = getelementptr i8, ptr @"P&", i16 %3
  %5 = mul i16 %1, 768
  br label %b7

b7:
  %6 = phi i16 [ %5, %0 ], [ %21, %b7 ]
  %7 = phi ptr [ %4, %0 ], [ %20, %b7 ]
  %8 = phi i16 [ %2, %0 ], [ %19, %b7 ]
  %9 = phi i16 [ %18, %b7 ], [ %1, %0 ]
  %10 = and i16 %9, 63
  %11 = and i16 %6, 16128
  %12 = or disjoint i16 %11, %10
  %13 = zext nneg i16 %12 to i32
  %14 = and i16 %8, 63
  %15 = zext nneg i16 %14 to i32
  %16 = shl nuw nsw i32 %15, 16
  %17 = or disjoint i32 %16, %13
  store i32 %17, ptr %7, align 4, !tbaa !4
  %18 = add nuw nsw i16 %9, 1
  %19 = add i16 %8, 5
  %20 = getelementptr i8, ptr %7, i16 4
  %21 = add i16 %6, 768
  %exitcond = icmp eq i16 %19, 1280
  br i1 %exitcond, label %b8, label %b7

b8:
  store i16 256, ptr @"I%", align 2, !tbaa !2
  store i32 -1, ptr getelementptr inbounds nuw (i8, ptr @"P&", i16 28), align 4, !tbaa !4
  call void @llrm.ia16.out.i8(i16 968, i8 7) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 1) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 2) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 3) memory(inaccessiblemem: readwrite)
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PALU(ptr addrspace(1) addrspacecast (ptr @"P&" to ptr addrspace(1)), ptr @P$descriptor)
          to label %b15 unwind label %landing

b15:
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  store i16 0, ptr @"I%", !tbaa !2
  store i16 255, ptr @$data.2, !tbaa !2
  store i16 51, ptr @$data.3, !tbaa !2
  br label %b17

b17:
  %22 = phi i16 [ %42, %b26 ], [ 0, %b15 ]
  %23 = phi i16 [ %41, %b26 ], [ 51, %b15 ]
  %24 = icmp sgt i16 %23, -1
  br i1 %24, label %b18, label %b19

b18:
  %25 = load i16, ptr @$data.2, !tbaa !2
  %26 = icmp sgt i16 %22, %25
  br i1 %26, label %b21, label %b20

b19:
  %27 = load i16, ptr @$data.2, !tbaa !2
  %28 = icmp slt i16 %22, %27
  br i1 %28, label %b21, label %b20

b20:
  %29 = trunc i16 %22 to i8
  call void @llrm.ia16.out.i8(i16 967, i8 %29) memory(inaccessiblemem: readwrite)
  %30 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %31 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %32 = zext i8 %31 to i16
  %33 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %34 = zext i8 %33 to i16
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %22)
          to label %46 unwind label %landing

b21:
  call void @llrm.ia16.out.i8(i16 967, i8 7) memory(inaccessiblemem: readwrite)
  %35 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %36 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %37 = zext i8 %36 to i16
  %38 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %39 = zext i8 %38 to i16
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string5)
          to label %50 unwind label %landing

b26:
  %40 = load i16, ptr @"I%", !tbaa !2
  %41 = load i16, ptr @$data.3, !tbaa !2
  %42 = add nsw i16 %41, %40
  store i16 %42, ptr @"I%", !tbaa !2
  br label %b17

b31:
  store i16 4, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PALU(ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @"P&", i16 800) to ptr addrspace(1)), ptr @P$descriptor)
          to label %b32 unwind label %landing

b32:
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PALU(ptr addrspace(1) addrspacecast (ptr @"Q&" to ptr addrspace(1)), ptr @Q$descriptor)
          to label %b33 unwind label %landing

b33:
  store i32 64, ptr getelementptr inbounds nuw (i8, ptr @"P&", i16 36), align 4, !tbaa !4
  store i16 6, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PALU(ptr addrspace(1) addrspacecast (ptr @"P&" to ptr addrspace(1)), ptr @P$descriptor)
          to label %b35 unwind label %landing

b35:
  store i16 7, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$CSCN(i16 1, i16 0, i16 2)
          to label %b36 unwind label %landing

b36:
  call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %43 = extractvalue { ptr, i32 } %landed, 1
  %44 = trunc i32 %43 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %44)
  %45 = load i16, ptr %site
  switch i16 %45, label %54 [
    i16 0, label %0
    i16 1, label %b15
    i16 2, label %b26
    i16 3, label %b31
    i16 4, label %b32
    i16 5, label %b33
    i16 6, label %b35
    i16 7, label %b36
  ]

46:
  %47 = zext i8 %30 to i16
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %47)
          to label %48 unwind label %landing

48:
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %32)
          to label %49 unwind label %landing

49:
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %34)
          to label %b26 unwind label %landing

50:
  %51 = zext i8 %35 to i16
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %51)
          to label %52 unwind label %landing

52:
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %37)
          to label %53 unwind label %landing

53:
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %39)
          to label %b31 unwind label %landing

54:
  unreachable
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) noreturn

declare cc 1000 void @llrm.qb.B$CSCN(i16, i16, i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1) nounwind

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare void @llrm.ia16.out.i8(i16, i8) nocallback nofree nounwind willreturn memory(readwrite)

declare cc 1005 void @llrm.qb.B$PALU(ptr addrspace(1), ptr) addrspace(1)

declare i8 @llrm.ia16.in.i8(i16) nocallback nofree nounwind willreturn memory(readwrite)

declare cc 1005 void @llrm.qb.B$PSI2(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nounwind noreturn

define internal fastcc void @__main$handler(i16 %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse personality ptr addrspace(1) @llrm.qb.personality {
entry:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string6)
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
