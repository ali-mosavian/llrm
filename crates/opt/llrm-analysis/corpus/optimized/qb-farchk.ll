target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"S%" = internal unnamed_addr global [10 x i16] zeroinitializer, align 2
@"D%" = internal global [46 x i8] zeroinitializer
@$string4 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string4, i16 4), [4 x i8] c"DONE" }>
@$string5 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string5, i16 4), [4 x i8] c"ERR\00" }>

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" noreturn personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 -2, i16 5, i16 0, i16 3, i16 2, i16 258, ptr @"D%")
          to label %b4 unwind label %landing

b4:
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  store i16 1, ptr getelementptr inbounds nuw (i8, ptr @"S%", i16 18), !tbaa !4
  %0 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 2), !tbaa !2
  %1 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 10), !tbaa !2
  %2 = inttoptr i16 %0 to ptr addrspace(2), !llrm.descriptor !13
  %3 = addrspacecast ptr addrspace(2) %2 to ptr addrspace(1)
  %4 = getelementptr i8, ptr addrspace(1) %3, i16 %1
  %5 = getelementptr i8, ptr addrspace(1) %4, i16 -4
  store i16 4, ptr addrspace(1) %5, !tbaa !10
  %6 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 18), !tbaa !2
  %7 = mul i16 %6, 6
  %8 = getelementptr i8, ptr addrspace(1) %4, i16 %7
  %9 = getelementptr i8, ptr addrspace(1) %8, i16 10
  store i16 6, ptr addrspace(1) %9, !tbaa !10
  %10 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"S%", i16 18), !tbaa !4
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %10)
          to label %52 unwind label %landing

b9:
  %11 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"S%", i16 20), !tbaa !4
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %11)
          to label %b10 unwind label %landing

b10:
  %12 = load i16, ptr getelementptr inbounds (i8, ptr @"S%", i16 -2), !tbaa !4
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %12)
          to label %b11 unwind label %landing

b11:
  %13 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 2), !tbaa !2
  %14 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 10), !tbaa !2
  %15 = inttoptr i16 %13 to ptr addrspace(2), !llrm.descriptor !13
  %16 = addrspacecast ptr addrspace(2) %15 to ptr addrspace(1)
  %17 = getelementptr i8, ptr addrspace(1) %16, i16 %14
  %18 = getelementptr i8, ptr addrspace(1) %17, i16 12
  %19 = load i16, ptr addrspace(1) %18, !tbaa !10
  store i16 4, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %19)
          to label %b12 unwind label %landing

b12:
  %20 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 2), !tbaa !2
  %21 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 10), !tbaa !2
  %22 = inttoptr i16 %20 to ptr addrspace(2), !llrm.descriptor !13
  %23 = addrspacecast ptr addrspace(2) %22 to ptr addrspace(1)
  %24 = getelementptr i8, ptr addrspace(1) %23, i16 %21
  %25 = getelementptr i8, ptr addrspace(1) %24, i16 -6
  %26 = load i16, ptr addrspace(1) %25, !tbaa !10
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %26)
          to label %b13 unwind label %landing

b13:
  %27 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 18), !tbaa !2
  %28 = shl i16 %27, 3
  %29 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 2), !tbaa !2
  %30 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 10), !tbaa !2
  %31 = inttoptr i16 %29 to ptr addrspace(2), !llrm.descriptor !13
  %32 = addrspacecast ptr addrspace(2) %31 to ptr addrspace(1)
  %33 = getelementptr i8, ptr addrspace(1) %32, i16 %30
  %34 = getelementptr i8, ptr addrspace(1) %33, i16 %28
  %35 = load i16, ptr addrspace(1) %34, !tbaa !10
  store i16 6, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %35)
          to label %b14 unwind label %landing

b14:
  %36 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 2), !tbaa !2
  %37 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 10), !tbaa !2
  %38 = inttoptr i16 %36 to ptr addrspace(2), !llrm.descriptor !13
  %39 = addrspacecast ptr addrspace(2) %38 to ptr addrspace(1)
  %40 = getelementptr i8, ptr addrspace(1) %39, i16 %37
  %41 = getelementptr i8, ptr addrspace(1) %40, i16 8928
  %42 = load i16, ptr addrspace(1) %41, !tbaa !10
  store i16 7, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %42)
          to label %b16 unwind label %landing

b16:
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$ERAS(ptr @"D%")
          to label %b17 unwind label %landing

b17:
  %43 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 2), !tbaa !2
  %44 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 10), !tbaa !2
  %45 = inttoptr i16 %43 to ptr addrspace(2), !llrm.descriptor !13
  %46 = addrspacecast ptr addrspace(2) %45 to ptr addrspace(1)
  %47 = getelementptr i8, ptr addrspace(1) %46, i16 %44
  %48 = load i16, ptr addrspace(1) %47, !tbaa !10
  store i16 9, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %48)
          to label %b18 unwind label %landing

b18:
  store i16 10, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string4)
          to label %b19 unwind label %landing

b19:
  call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %49 = extractvalue { ptr, i32 } %landed, 1
  %50 = trunc i32 %49 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %50)
  %51 = load i16, ptr %site
  switch i16 %51, label %71 [
    i16 0, label %b4
    i16 1, label %b9
    i16 2, label %b10
    i16 3, label %b11
    i16 4, label %b12
    i16 5, label %b13
    i16 6, label %b14
    i16 7, label %b16
    i16 8, label %b17
    i16 9, label %b18
    i16 10, label %b19
  ]

52:
  %53 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 2), !tbaa !2
  %54 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 10), !tbaa !2
  %55 = inttoptr i16 %53 to ptr addrspace(2), !llrm.descriptor !13
  %56 = addrspacecast ptr addrspace(2) %55 to ptr addrspace(1)
  %57 = getelementptr i8, ptr addrspace(1) %56, i16 %54
  %58 = getelementptr i8, ptr addrspace(1) %57, i16 -4
  %59 = load i16, ptr addrspace(1) %58, !tbaa !10
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %59)
          to label %60 unwind label %landing

60:
  %61 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 18), !tbaa !2
  %62 = mul i16 %61, 6
  %63 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 2), !tbaa !2
  %64 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"D%", i16 10), !tbaa !2
  %65 = inttoptr i16 %63 to ptr addrspace(2), !llrm.descriptor !13
  %66 = addrspacecast ptr addrspace(2) %65 to ptr addrspace(1)
  %67 = getelementptr i8, ptr addrspace(1) %66, i16 %64
  %68 = getelementptr i8, ptr addrspace(1) %67, i16 %62
  %69 = getelementptr i8, ptr addrspace(1) %68, i16 10
  %70 = load i16, ptr addrspace(1) %69, !tbaa !10
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %70)
          to label %b9 unwind label %landing

71:
  unreachable
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) noreturn

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1) nounwind

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$RDIM(i16, i16, i16, i16, i16, i16, ptr) addrspace(1)

declare cc 1005 void @llrm.qb.B$PSI2(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$ERAS(ptr nocapture noretain) addrspace(1)

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1)

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nounwind noreturn

define internal fastcc void @__main$handler(i16 %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse personality ptr addrspace(1) @llrm.qb.personality {
entry:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string5)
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
!9 = !{!"allocation.0", !3, i64 0}
!10 = !{!9, !9, i64 0}
!11 = !{!"branch_weights", i32 1, i32 1048575}
!12 = !{!"branch_weights", i32 1048575, i32 1}
!13 = !{}
