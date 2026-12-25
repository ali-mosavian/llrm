target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$string3 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string3, i16 4), [4 x i8] c"done" }>
@"J%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$string4 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string4, i16 4), [6 x i8] c"w done" }>
@"I%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$string5 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string5, i16 4), [6 x i8] c"d done" }>
@"N%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$string6 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string6, i16 4), [2 x i8] c"k\00" }>
@$string7 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string7, i16 4), [6 x i8] c"a done" }>
@$string8 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string8, i16 4), [4 x i8] c"err\00" }>
@$data.2 = internal global i16 0
@$data.3 = internal global i16 0

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" noreturn personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  br label %b5

b5:
  %storemerge = phi i16 [ 1, %frame ], [ %4, %b11 ]
  %0 = icmp sgt i16 %storemerge, 3
  br i1 %0, label %b8, label %b7

b7:
  %1 = add nsw i16 %storemerge, -1
  %2 = icmp eq i16 %1, 0
  br i1 %2, label %b9, label %39, !prof !9

b8:
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string3)
          to label %b12 unwind label %landing

b9:
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11)
          to label %41 unwind label %landing

b11:
  %3 = phi i16 [ %storemerge, %39 ], [ %35, %landing ]
  %4 = add nsw i16 %3, 1
  br label %b5

b12:
  %5 = phi i16 [ %storemerge, %b8 ], [ %35, %landing ]
  store i16 0, ptr @"J%", !tbaa !2
  br label %b14

b14:
  %6 = phi i16 [ %12, %b20 ], [ %5, %b12 ]
  %7 = phi i16 [ %13, %b20 ], [ 0, %b12 ]
  %8 = icmp slt i16 %7, 3
  br i1 %8, label %b15, label %b16

b15:
  %9 = add nsw i16 %7, 1
  store i16 %9, ptr @"J%", !tbaa !2
  %10 = add i16 %7, -1
  %11 = icmp eq i16 %10, 0
  br i1 %11, label %b18, label %42, !prof !9

b16:
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string4)
          to label %b24 unwind label %landing

b18:
  store i16 2, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11)
          to label %44 unwind label %landing

b20:
  %12 = phi i16 [ %6, %42 ], [ %35, %landing ]
  %13 = load i16, ptr @"J%", !tbaa !2
  br label %b14

b24:
  %14 = phi i16 [ %20, %b29 ], [ 0, %b16 ], [ 0, %landing ]
  %15 = phi i16 [ %19, %b29 ], [ %6, %b16 ], [ %35, %landing ]
  %16 = add nsw i16 %14, 1
  store i16 %16, ptr @"I%", !tbaa !2
  %17 = add i16 %14, -1
  %18 = icmp eq i16 %17, 0
  br i1 %18, label %b27, label %45, !prof !9

b25:
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string5)
          to label %b30 unwind label %landing

b27:
  store i16 4, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11)
          to label %47 unwind label %landing

b29:
  %19 = phi i16 [ %15, %45 ], [ %35, %landing ]
  %20 = load i16, ptr @"I%", !tbaa !2
  %21 = icmp slt i16 %20, 3
  br i1 %21, label %b24, label %b25

b30:
  store i16 0, ptr @"N%", !tbaa !2
  store i16 3, ptr @$data.2, !tbaa !2
  store i16 1, ptr @$data.3, !tbaa !2
  br label %b32

b32:
  %22 = phi i16 [ %34, %b40 ], [ 1, %b30 ]
  %23 = phi i16 [ %33, %b40 ], [ 1, %b30 ]
  %24 = icmp sgt i16 %23, -1
  br i1 %24, label %b33, label %b34

b33:
  %25 = load i16, ptr @$data.2, !tbaa !2
  %26 = icmp sgt i16 %22, %25
  br i1 %26, label %b36, label %b35

b34:
  %27 = load i16, ptr @$data.2, !tbaa !2
  %28 = icmp slt i16 %22, %27
  br i1 %28, label %b36, label %b35

b35:
  store i16 6, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string6)
          to label %50 unwind label %landing

b36:
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string7)
          to label %48 unwind label %landing

b37:
  %29 = phi i16 [ %22, %50 ], [ %35, %landing ]
  %30 = add i16 %29, -2
  %31 = icmp eq i16 %30, 0
  br i1 %31, label %b38, label %51, !prof !9

b38:
  store i16 7, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11)
          to label %55 unwind label %landing

b40:
  %32 = phi i16 [ %35, %landing ], [ %29, %51 ]
  %33 = load i16, ptr @$data.3, !tbaa !2
  %34 = add nsw i16 %33, %32
  br label %b32

b41:
  call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

landing:
  %35 = phi i16 [ 2, %b38 ], [ %22, %50 ], [ %22, %b35 ], [ %22, %48 ], [ %22, %b36 ], [ %15, %b27 ], [ %15, %45 ], [ %19, %b25 ], [ %6, %b18 ], [ %6, %42 ], [ %6, %b16 ], [ 1, %b9 ], [ %storemerge, %39 ], [ %storemerge, %b8 ]
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %36 = extractvalue { ptr, i32 } %landed, 1
  %37 = trunc i32 %36 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %37)
  %38 = load i16, ptr %site
  switch i16 %38, label %56 [
    i16 0, label %b11
    i16 1, label %b12
    i16 2, label %b20
    i16 3, label %b24
    i16 4, label %b29
    i16 5, label %b30
    i16 6, label %b37
    i16 7, label %b40
    i16 8, label %b41
  ]

39:
  %40 = sdiv i16 10, %1
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %40)
          to label %b11 unwind label %landing

41:
  unreachable

42:
  %43 = sdiv i16 10, %10
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %43)
          to label %b20 unwind label %landing

44:
  unreachable

45:
  %46 = sdiv i16 10, %17
  store i16 4, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %46)
          to label %b29 unwind label %landing

47:
  unreachable

48:
  %49 = load i16, ptr @"N%", !tbaa !2
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %49)
          to label %b41 unwind label %landing

50:
  store i16 6, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %22)
          to label %b37 unwind label %landing

51:
  %52 = load i16, ptr @"N%", !tbaa !2
  %53 = sdiv i16 10, %30
  %54 = add i16 %53, %52
  store i16 %54, ptr @"N%", !tbaa !2
  br label %b40

55:
  unreachable

56:
  unreachable
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) noreturn

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1) nounwind

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1)

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nounwind noreturn

define internal fastcc void @__main$handler(i16 %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse personality ptr addrspace(1) @llrm.qb.personality {
entry:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string8)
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
