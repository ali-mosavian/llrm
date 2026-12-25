target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"DT100%" = internal unnamed_addr global [361 x i16] zeroinitializer, align 2
@$string4 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string4, i16 4), [4 x i8] c"SUM=" }>
@$string5 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string5, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn {
b1:
  tail call cc 1000 addrspace(1) void @RAMP()
  tail call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

define cc 1000 void @RAMP() addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  br label %b5

b5:
  %0 = phi i16 [ %18, %b5 ], [ 64, %b1 ]
  %1 = phi i16 [ %17, %b5 ], [ 312, %b1 ]
  %2 = phi i16 [ -1, %b1 ], [ %spec.store.select1, %b5 ]
  %3 = phi i16 [ -1, %b1 ], [ %16, %b5 ]
  %4 = and i16 %0, -64
  %5 = add i16 %3, %4
  %6 = sub i16 %0, %4
  %7 = getelementptr i8, ptr @"DT100%", i16 %1
  %8 = getelementptr i8, ptr %7, i16 46
  %9 = icmp eq i16 %2, 1
  %10 = select i1 %9, i16 %5, i16 %6
  store i16 %10, ptr %8, !tbaa !4
  %11 = icmp eq i16 %10, 0
  %12 = and i1 %9, %11
  %spec.store.select = select i1 %12, i16 -1, i16 %2
  %13 = icmp eq i16 %10, 63
  %14 = icmp eq i16 %spec.store.select, -1
  %15 = and i1 %13, %14
  %spec.store.select1 = select i1 %15, i16 1, i16 %spec.store.select
  %16 = add nsw i16 %3, -1
  %17 = add nsw i16 %1, -2
  %18 = add nuw nsw i16 %0, 1
  %exitcond = icmp eq i16 %17, 0
  br i1 %exitcond, label %19, label %b5

19:
  br label %b19

b19:
  %20 = phi i16 [ -314, %19 ], [ %36, %b19 ]
  %21 = phi i16 [ %spec.store.select3, %b19 ], [ 1, %19 ]
  %22 = phi i16 [ %35, %b19 ], [ 0, %19 ]
  %23 = and i16 %22, 63
  %24 = getelementptr i8, ptr @"DT100%", i16 %20
  %25 = getelementptr i8, ptr %24, i16 674
  %26 = icmp eq i16 %21, -1
  %27 = xor i16 %23, 63
  %28 = select i1 %26, i16 %27, i16 %23
  store i16 %28, ptr %25, !tbaa !4
  %29 = icmp eq i16 %28, 63
  %30 = icmp eq i16 %21, 1
  %31 = and i1 %30, %29
  %spec.store.select2 = select i1 %31, i16 -1, i16 %21
  %32 = icmp eq i16 %28, 0
  %33 = icmp eq i16 %spec.store.select2, -1
  %34 = and i1 %32, %33
  %spec.store.select3 = select i1 %34, i16 1, i16 %spec.store.select2
  %35 = add nuw nsw i16 %22, 1
  %36 = add nsw i16 %20, 2
  %exitcond1 = icmp eq i16 %36, 0
  br i1 %exitcond1, label %37, label %b19

37:
  br label %b33

b33:
  %38 = phi i16 [ 44, %37 ], [ %48, %b33 ]
  %39 = phi i16 [ -626, %37 ], [ %47, %b33 ]
  %40 = phi i32 [ %46, %b33 ], [ 0, %37 ]
  %41 = getelementptr i8, ptr @"DT100%", i16 %39
  %42 = getelementptr i8, ptr %41, i16 674
  %43 = load i16, ptr %42, !tbaa !4
  %44 = mul i16 %43, %38
  %45 = sext i16 %44 to i32
  %46 = add i32 %40, %45
  %47 = add nsw i16 %39, 2
  %48 = add nuw nsw i16 %38, 1
  %exitcond2 = icmp eq i16 %47, 0
  br i1 %exitcond2, label %b34, label %b33

b34:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string4)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %46)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string5)
  ret void
}

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nocallback nounwind noreturn

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI4(i32) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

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
