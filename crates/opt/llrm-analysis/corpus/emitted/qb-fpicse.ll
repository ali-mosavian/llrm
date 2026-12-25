target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [4 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"INPUTVALUE&" = internal global [1 x i32] zeroinitializer, align 1
@"SAMPLE%" = internal global [1 x i16] zeroinitializer, align 1
@"FIRSTVALUE#" = internal global [1 x double] zeroinitializer, align 1
@"SECONDVALUE#" = internal global [1 x double] zeroinitializer, align 1
@$qb$readData = internal constant [20 x i8] c" -32768, 123, 32767\00"
@$arguments$7 = internal global [8 x i8] zeroinitializer
@$string5 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string5, i16 4), [6 x i8] c"VALUE=" }>
@$string6 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string6, i16 4), [4 x i8] c"DONE" }>

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  call cc 1000 addrspace(1) void @"llrm.qb.$QB$DATA:0"()
  store i16 1, ptr @"SAMPLE%", !tbaa !2
  store i16 3, ptr @$data, !tbaa !2
  %0 = getelementptr i8, ptr @$data, i16 2
  store i16 1, ptr %0, !tbaa !2
  br label %b2

b2:
  %1 = getelementptr i8, ptr @$data, i16 2
  %2 = load i16, ptr %1, !tbaa !2
  %3 = icmp sge i16 %2, 0
  br i1 %3, label %b3, label %b4

b3:
  %4 = load i16, ptr @"SAMPLE%", !tbaa !2
  %5 = load i16, ptr @$data, !tbaa !2
  %6 = icmp sle i16 %4, %5
  br i1 %6, label %b5, label %b6, !prof !10

b4:
  %7 = load i16, ptr @"SAMPLE%", !tbaa !2
  %8 = load i16, ptr @$data, !tbaa !2
  %9 = icmp sge i16 %7, %8
  br i1 %9, label %b5, label %b6, !prof !10

b5:
  %10 = addrspacecast ptr @"INPUTVALUE&" to ptr addrspace(1)
  call cc 1000 addrspace(1) void @llrm.qb.B$RDI4(ptr addrspace(1) %10)
  %11 = load i32, ptr @"INPUTVALUE&", !tbaa !2
  store i32 %11, ptr @$arguments$7, !tbaa !2
  %12 = load i32, ptr @$arguments$7, !tbaa !2
  %13 = sitofp i32 %12 to double
  %14 = fpround double %13 to double
  store double %14, ptr @"FIRSTVALUE#", !tbaa !2
  %15 = load i32, ptr @"INPUTVALUE&", !tbaa !2
  %16 = getelementptr i8, ptr @$arguments$7, i16 4
  store i32 %15, ptr %16, !tbaa !2
  %17 = getelementptr i8, ptr @$arguments$7, i16 4
  %18 = load i32, ptr %17, !tbaa !2
  %19 = sitofp i32 %18 to double
  %20 = fpround double %19 to double
  store double %20, ptr @"SECONDVALUE#", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string5)
  %21 = load double, ptr @"FIRSTVALUE#", !tbaa !2
  %22 = call i32 @llvm.lrint.i32.f64(double %21)
  call cc 1000 addrspace(1) void @llrm.qb.B$PSI4(i32 %22)
  %23 = load double, ptr @"SECONDVALUE#", !tbaa !2
  %24 = call i32 @llvm.lrint.i32.f64(double %23)
  call cc 1000 addrspace(1) void @llrm.qb.B$PEI4(i32 %24)
  %25 = load i16, ptr @"SAMPLE%", !tbaa !2
  %26 = getelementptr i8, ptr @$data, i16 2
  %27 = load i16, ptr %26, !tbaa !2
  %28 = add nsw i16 %25, %27
  store i16 %28, ptr @"SAMPLE%", !tbaa !2
  br label %b2

b6:
  call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string6)
  call cc 1000 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

declare cc 1000 void @"llrm.qb.$QB$DATA:0"() addrspace(1)

declare cc 1000 void @llrm.qb.B$RDI4(ptr addrspace(1)) addrspace(1)

declare cc 1000 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare i32 @llvm.lrint.i32.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$PSI4(i32) addrspace(1)

declare cc 1000 void @llrm.qb.B$PEI4(i32) addrspace(1)

declare cc 1000 void @llrm.qb.B$PESD(ptr) addrspace(1)

declare cc 1000 void @llrm.qb.B$CEND() addrspace(1)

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
