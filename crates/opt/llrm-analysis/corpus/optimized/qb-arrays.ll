target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"X&" = internal unnamed_addr global [5 x i32] zeroinitializer, align 4
@"Y&" = internal unnamed_addr global [5 x i32] zeroinitializer, align 4
@TAG$ = internal global [4 x i8] zeroinitializer
@$string5 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string5, i16 4), [2 x i8] c"P\00" }>
@$string6 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string6, i16 4), [2 x i8] c"=\00" }>
@$string7 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string7, i16 4), [2 x i8] c"S\00" }>
@$string8 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string8, i16 4), [2 x i8] c"=\00" }>
@$string9 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string9, i16 4), [2 x i8] c"F\00" }>
@$string10 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string10, i16 4), [2 x i8] c"=\00" }>
@$string11 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string11, i16 4), [2 x i8] c"R\00" }>
@$string12 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string12, i16 4), [2 x i8] c"=\00" }>
@$string13 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string13, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn llrm-end-biased {
b1:
  br label %b5

b5:
  %0 = phi i32 [ %8, %b5 ], [ 200000, %b1 ]
  %1 = phi i16 [ %7, %b5 ], [ -16, %b1 ]
  %2 = add i32 %0, -100000
  %3 = getelementptr i8, ptr @"X&", i16 %1
  %4 = getelementptr i8, ptr %3, i16 16
  store i32 %2, ptr %4, align 4, !tbaa !4
  %5 = getelementptr i8, ptr @"Y&", i16 %1
  %6 = getelementptr i8, ptr %5, i16 16
  store i32 %0, ptr %6, align 4, !tbaa !4
  %7 = add nsw i16 %1, 4
  %8 = add nuw nsw i32 %0, 100000
  %exitcond = icmp eq i16 %7, 0
  br i1 %exitcond, label %9, label %b5

9:
  br label %b10

b10:
  %10 = phi i16 [ -16, %9 ], [ %37, %b13 ]
  %11 = phi i16 [ %36, %b13 ], [ 0, %9 ]
  %12 = getelementptr i8, ptr @"X&", i16 %10
  %13 = getelementptr i8, ptr %12, i16 16
  %14 = load i32, ptr %13, align 4, !tbaa !4
  %15 = getelementptr i8, ptr @"Y&", i16 %10
  %16 = getelementptr i8, ptr %15, i16 16
  %17 = load i32, ptr %16, align 4, !tbaa !4
  %18 = mul i32 %17, %14
  %19 = sdiv i32 %18, 1000
  %20 = add nsw i32 %19, 1000000
  %21 = sdiv i32 %20, 1000
  %22 = call { i32, i1 } @llvm.uadd.with.overflow.i32(i32 %21, i32 1)
  %math = extractvalue { i32, i1 } %22, 0
  %ov = extractvalue { i32, i1 } %22, 1
  br i1 %ov, label %b12, label %b13, !prof !9

b11:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string13)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

b12:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11) cold
  unreachable

b13:
  %23 = sdiv i32 50000, %math
  %24 = mul i32 %23, %14
  %25 = sdiv i32 %24, 512
  %26 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI2(i16 %11)
  %27 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %26)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$SASS(ptr %27, ptr @TAG$)
  %28 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string5, ptr @TAG$)
  %29 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %28, ptr @$string6)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr %29)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %18)
  %30 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string7, ptr @TAG$)
  %31 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %30, ptr @$string8)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr %31)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %20)
  %32 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string9, ptr @TAG$)
  %33 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %32, ptr @$string10)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr %33)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %23)
  %34 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string11, ptr @TAG$)
  %35 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %34, ptr @$string12)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr %35)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %25)
  %36 = add nuw nsw i16 %11, 1
  %37 = add nsw i16 %10, 4
  %exitcond1 = icmp eq i16 %37, 0
  br i1 %exitcond1, label %b11, label %b10, !prof !12
}

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nocallback nounwind noreturn

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) nocallback noreturn

declare cc 1005 ptr @llrm.qb.B$STI2(i16) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$LTRM(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$SASS(ptr, ptr) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$SCAT(ptr, ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI4(i32) addrspace(1) nocallback

declare { i32, i1 } @llvm.uadd.with.overflow.i32(i32, i32) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
!11 = !{!"branch_weights", i32 1048574, i32 1}
!12 = !{!"branch_weights", i32 1, i32 1048574}
