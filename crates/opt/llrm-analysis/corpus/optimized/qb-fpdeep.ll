target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"P!" = internal unnamed_addr global [3 x float] zeroinitializer, align 4
@$string5 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string5, i16 4), [2 x i8] c"SQ" }>
@$string6 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string6, i16 4), [2 x i8] c"=\00" }>
@$string7 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string7, i16 4), [6 x i8] c"RATIO\00" }>
@$string8 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string8, i16 4), [2 x i8] c"=\00" }>
@$string9 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string9, i16 4), [4 x i8] c"MIX\00" }>
@$string10 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string10, i16 4), [2 x i8] c"=\00" }>
@$string11 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string11, i16 4), [4 x i8] c"DSQ=" }>
@$string12 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string12, i16 4), [8 x i8] c"DRATIO=\00" }>
@$string13 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string13, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn {
b1:
  store float 1.200000e+01, ptr @"P!", align 4, !tbaa !4
  store float 2.800000e+01, ptr getelementptr inbounds nuw (i8, ptr @"P!", i16 4), align 4, !tbaa !4
  store float 6.000000e+01, ptr getelementptr inbounds nuw (i8, ptr @"P!", i16 8), align 4, !tbaa !4
  br label %b5

b5:
  %0 = phi i16 [ %22, %b5 ], [ -12, %b1 ]
  %1 = phi i16 [ 1, %b1 ], [ %21, %b5 ]
  %2 = getelementptr i8, ptr @"P!", i16 %0
  %3 = getelementptr i8, ptr %2, i16 12
  %4 = load float, ptr %3, align 4, !tbaa !4
  %5 = fmul float %4, %4
  %6 = fpround float %5 to float
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string5)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %1)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string6)
  %7 = tail call i32 @llvm.lrint.i32.f32(float %6)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %7)
  %8 = load float, ptr %3, align 4, !tbaa !4
  %9 = fmul float %8, %8
  %10 = fadd float %8, %8
  %11 = fdiv float %9, %10
  %12 = fpround float %11 to float
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string7)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %1)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string8)
  %13 = tail call i32 @llvm.lrint.i32.f32(float %12)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %13)
  %14 = load float, ptr %3, align 4, !tbaa !4
  %15 = fadd float %14, -4.000000e+00
  %16 = fadd float %14, 4.000000e+00
  %17 = fdiv float %15, %16
  %18 = fpround float %17 to float
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string9)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %1)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string10)
  %19 = fmul float %18, 1.024000e+03
  %20 = tail call i32 @llvm.lrint.i32.f32(float %19)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %20)
  %21 = add nuw nsw i16 %1, 1
  %22 = add nsw i16 %0, 4
  %exitcond = icmp eq i16 %22, 0
  br i1 %exitcond, label %b6, label %b5, !prof !12

b6:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string11)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 144)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string12)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 6)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string13)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PSI2(i16) addrspace(1) nocallback

declare i32 @llvm.lrint.i32.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @llrm.qb.B$PEI4(i32) addrspace(1) nocallback

declare i32 @llvm.lrint.i32.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nocallback nounwind noreturn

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
