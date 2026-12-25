target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"CAUGHT%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"WHERE%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"K%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"I%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"SUM%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"A&" = internal unnamed_addr global [1 x i32] zeroinitializer, align 4
@S$ = internal global [4 x i8] zeroinitializer
@$string3 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string3, i16 4), [6 x i8] c"ERROR=" }>
@$string4 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string4, i16 4), [6 x i8] c"SPACE=" }>
@$string5 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string5, i16 4), [6 x i8] c"RETRY=" }>
@$string6 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string6, i16 4), [8 x i8] c"SKIPPED\00" }>
@$string7 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string7, i16 4), [6 x i8] c"LABEL=" }>
@$string8 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string8, i16 4), [4 x i8] c"abc\00" }>
@$string9 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string9, i16 4), [6 x i8] c"LOOP=\00" }>
@$string10 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string10, i16 4), [6 x i8] c"KEPT=\00" }>
@$string11 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string11, i16 4), [4 x i8] c"DONE" }>
@$data.0 = internal global i16 0
@$data.1 = internal global i16 0

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" noreturn personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  store i16 1, ptr @"WHERE%", !tbaa !2
  br label %b5

b2:
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string7)
          to label %44 unwind label %landing

b5:
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 52)
          to label %29 unwind label %landing

b6:
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string3)
          to label %30 unwind label %landing

b7:
  store i16 2, ptr @"WHERE%", !tbaa !2
  store i16 -1, ptr @"K%", !tbaa !2
  br label %b9

b9:
  %0 = phi i16 [ %25, %24 ], [ -1, %b7 ]
  store i16 2, ptr %site
  %1 = invoke cc 1005 addrspace(1) ptr @llrm.qb.B$SPAC(i16 %0)
          to label %34 unwind label %landing

b10:
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string4)
          to label %35 unwind label %landing

b11:
  store i16 3, ptr @"WHERE%", !tbaa !2
  store i16 300, ptr @"K%", !tbaa !2
  br label %b13

b13:
  %2 = phi i16 [ %23, %22 ], [ 300, %b11 ]
  store i16 4, ptr %site
  %3 = invoke cc 1005 addrspace(1) ptr @llrm.qb.B$FCHR(i16 %2)
          to label %37 unwind label %landing

b14:
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string5)
          to label %38 unwind label %landing

b15:
  store i16 4, ptr @"WHERE%", !tbaa !2
  br label %b16

b16:
  store i16 6, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 7)
          to label %43 unwind label %landing

b17:
  store i16 7, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string6)
          to label %b2 unwind label %landing

b18:
  store i16 5, ptr @"WHERE%", !tbaa !2
  store i16 0, ptr @"SUM%", !tbaa !2
  store i16 1, ptr @"I%", !tbaa !2
  store i16 5, ptr @$data.0, !tbaa !2
  store i16 1, ptr @$data.1, !tbaa !2
  br label %b21

b21:
  %4 = phi i16 [ %18, %b26 ], [ 1, %b18 ]
  %5 = phi i16 [ %17, %b26 ], [ 1, %b18 ]
  %6 = icmp sgt i16 %5, -1
  br i1 %6, label %b22, label %b23

b22:
  %7 = load i16, ptr @$data.0, !tbaa !2
  %8 = icmp sgt i16 %4, %7
  br i1 %8, label %b25, label %b24

b23:
  %9 = load i16, ptr @$data.0, !tbaa !2
  %10 = icmp slt i16 %4, %9
  br i1 %10, label %b25, label %b24

b24:
  %11 = phi i16 [ %27, %26 ], [ %4, %b22 ], [ %4, %b23 ]
  %12 = sub i16 3, %11
  store i16 9, ptr %site
  %13 = invoke cc 1005 addrspace(1) ptr @llrm.qb.B$LEFT(ptr @$string8, i16 %12)
          to label %50 unwind label %landing

b25:
  store i16 10, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string9)
          to label %46 unwind label %landing

b26:
  %14 = load i16, ptr @"SUM%", !tbaa !2
  %15 = load i16, ptr @"I%", !tbaa !2
  %16 = add i16 %15, %14
  store i16 %16, ptr @"SUM%", !tbaa !2
  %17 = load i16, ptr @$data.1, !tbaa !2
  %18 = add nsw i16 %17, %15
  store i16 %18, ptr @"I%", !tbaa !2
  br label %b21

b28:
  store i32 305419896, ptr @"A&", align 4, !tbaa !2
  store i16 6, ptr @"WHERE%", !tbaa !2
  br label %b30

b30:
  store i16 11, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 9)
          to label %51 unwind label %landing

b31:
  store i16 12, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string10)
          to label %52 unwind label %landing

b32:
  store i16 13, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string11)
          to label %b33 unwind label %landing

b33:
  call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %19 = extractvalue { ptr, i32 } %landed, 1
  %20 = trunc i32 %19 to i16
  %resumed = call fastcc addrspace(1) i16 @__main$handler(i16 %20)
  switch i16 %resumed, label %default.unreachable1 [
    i16 0, label %again
    i16 1, label %next
    i16 2, label %b2
  ]

again:
  %21 = load i16, ptr %site
  switch i16 %21, label %56 [
    i16 0, label %b5
    i16 1, label %b6
    i16 2, label %24
    i16 3, label %b10
    i16 4, label %22
    i16 5, label %b14
    i16 6, label %b16
    i16 7, label %b17
    i16 8, label %b2
    i16 9, label %26
    i16 10, label %b25
    i16 11, label %b30
    i16 12, label %b31
    i16 13, label %b32
  ]

22:
  %23 = load i16, ptr @"K%", !tbaa !2
  br label %b13

24:
  %25 = load i16, ptr @"K%", !tbaa !2
  br label %b9

26:
  %27 = load i16, ptr @"I%", !tbaa !2
  br label %b24

next:
  %28 = load i16, ptr %site
  switch i16 %28, label %57 [
    i16 0, label %b6
    i16 1, label %b7
    i16 2, label %b10
    i16 3, label %b11
    i16 4, label %b14
    i16 5, label %b15
    i16 6, label %b17
    i16 7, label %b2
    i16 8, label %b18
    i16 9, label %b26
    i16 10, label %b28
    i16 11, label %b31
    i16 12, label %b32
    i16 13, label %b33
  ]

default.unreachable1:
  unreachable

29:
  unreachable

30:
  %31 = load i16, ptr @"CAUGHT%", !tbaa !2
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %31)
          to label %32 unwind label %landing

32:
  %33 = call cc 1000 addrspace(1) i16 @llrm.qb.B$FERR()
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %33)
          to label %b7 unwind label %landing

34:
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$SASS(ptr %1, ptr @S$)
          to label %b10 unwind label %landing

35:
  %36 = load i16, ptr @"CAUGHT%", !tbaa !2
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %36)
          to label %b11 unwind label %landing

37:
  store i16 4, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$SASS(ptr %3, ptr @S$)
          to label %b14 unwind label %landing

38:
  %39 = load i16, ptr @"CAUGHT%", !tbaa !2
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %39)
          to label %40 unwind label %landing

40:
  store i16 5, ptr %site
  %41 = invoke cc 1005 addrspace(1) i16 @llrm.qb.B$FASC(ptr @S$)
          to label %42 unwind label %landing

42:
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %41)
          to label %b15 unwind label %landing

43:
  unreachable

44:
  %45 = load i16, ptr @"CAUGHT%", !tbaa !2
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %45)
          to label %b18 unwind label %landing

46:
  %47 = load i16, ptr @"CAUGHT%", !tbaa !2
  store i16 10, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %47)
          to label %48 unwind label %landing

48:
  %49 = load i16, ptr @"SUM%", !tbaa !2
  store i16 10, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %49)
          to label %b28 unwind label %landing

50:
  store i16 9, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$SASS(ptr %13, ptr @S$)
          to label %b26 unwind label %landing

51:
  unreachable

52:
  %53 = load i32, ptr @"A&", align 4, !tbaa !2
  store i16 12, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 %53)
          to label %54 unwind label %landing

54:
  %55 = load i16, ptr @"CAUGHT%", !tbaa !2
  store i16 12, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %55)
          to label %b32 unwind label %landing

56:
  unreachable

57:
  unreachable
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) noreturn

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1) nounwind

declare cc 1005 void @llrm.qb.B$PSI2(i16) addrspace(1)

declare cc 1005 ptr @llrm.qb.B$SPAC(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$SASS(ptr, ptr) addrspace(1)

declare cc 1005 ptr @llrm.qb.B$FCHR(i16) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended"

declare cc 1005 i16 @llrm.qb.B$FASC(ptr releases) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended"

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1)

declare cc 1005 ptr @llrm.qb.B$LEFT(ptr, i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$PSI4(i32) addrspace(1)

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nounwind noreturn

define internal fastcc range(i16 0, 3) i16 @__main$handler(i16 %0) addrspace(1) "llrm-fp-eval"="x87-extended" nounwind norecurse personality ptr addrspace(1) @llrm.qb.personality {
entry:
  store i16 %0, ptr @"CAUGHT%", !tbaa !2
  %1 = load i16, ptr @"WHERE%", !tbaa !2
  switch i16 %1, label %b42 [
    i16 3, label %b37
    i16 4, label %common.ret
  ]

b37:
  store i16 65, ptr @"K%", !tbaa !2
  br label %common.ret

common.ret:
  %common.op = phi i16 [ 0, %b37 ], [ 1, %b42 ], [ 2, %entry ]
  tail call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  ret i16 %common.op

b42:
  br label %common.ret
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
