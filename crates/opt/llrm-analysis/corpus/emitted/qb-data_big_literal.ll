target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [4 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"X#" = internal global [1 x double] zeroinitializer, align 1
@$qb$readData = internal constant [71 x i8] c" 123456789012345, 2147483648, -2147483649, 32768, 99999999999999999999\00"
@"I%" = internal global [1 x i16] zeroinitializer, align 1
@$arguments$5 = internal global [60 x i8] zeroinitializer
@$float5 = internal constant [8 x i8] c"\00\00\00\00\00\00\F0?"
@"Y#" = internal global [1 x double] zeroinitializer, align 1
@$float6 = internal constant [8 x i8] c"\00\00\00\00\00\00\E0A"
@"Z!" = internal global [1 x float] zeroinitializer, align 1
@$float7 = internal constant [8 x i8] c"\00\00\14\1A\99\BE<B"
@$float8 = internal constant [8 x i8] c"\00\EB*\F2T\8B\11C"
@$float9 = internal constant [8 x i8] c"@\8C\B5x\1D\AF\15D"

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  call cc 1000 addrspace(1) void @"llrm.qb.$QB$DATA:0"()
  store i16 1, ptr @"I%", !tbaa !2
  store i16 5, ptr @$data, !tbaa !2
  %0 = getelementptr i8, ptr @$data, i16 2
  store i16 1, ptr %0, !tbaa !2
  br label %b2

b2:
  %1 = getelementptr i8, ptr @$data, i16 2
  %2 = load i16, ptr %1, !tbaa !2
  %3 = icmp sge i16 %2, 0
  br i1 %3, label %b3, label %b4

b3:
  %4 = load i16, ptr @"I%", !tbaa !2
  %5 = load i16, ptr @$data, !tbaa !2
  %6 = icmp sle i16 %4, %5
  br i1 %6, label %b5, label %b6

b4:
  %7 = load i16, ptr @"I%", !tbaa !2
  %8 = load i16, ptr @$data, !tbaa !2
  %9 = icmp sge i16 %7, %8
  br i1 %9, label %b5, label %b6

b5:
  %10 = addrspacecast ptr @"X#" to ptr addrspace(1)
  call cc 1000 addrspace(1) void @llrm.qb.B$RDR8(ptr addrspace(1) %10)
  %11 = load double, ptr @"X#", !tbaa !2
  %12 = fpround double %11 to double
  store double %12, ptr @$arguments$5, !tbaa !2
  %13 = load double, ptr @$arguments$5, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %13)
  %14 = load i16, ptr @"I%", !tbaa !2
  %15 = getelementptr i8, ptr @$data, i16 2
  %16 = load i16, ptr %15, !tbaa !2
  %17 = add nsw i16 %14, %16
  store i16 %17, ptr @"I%", !tbaa !2
  br label %b2

b6:
  %18 = load double, ptr @$float5, !tbaa !2
  %19 = fpround double %18 to double
  %20 = getelementptr i8, ptr @$arguments$5, i16 8
  store double %19, ptr %20, !tbaa !2
  %21 = getelementptr i8, ptr @$arguments$5, i16 8
  %22 = load double, ptr %21, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %22)
  %23 = load double, ptr @$float6, !tbaa !2
  %24 = fpround double %23 to double
  store double %24, ptr @"Y#", !tbaa !2
  %25 = load double, ptr @"Y#", !tbaa !2
  %26 = fpround double %25 to double
  %27 = getelementptr i8, ptr @$arguments$5, i16 16
  store double %26, ptr %27, !tbaa !2
  %28 = getelementptr i8, ptr @$arguments$5, i16 16
  %29 = load double, ptr %28, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %29)
  %30 = load double, ptr @$float7, !tbaa !2
  %31 = fptrunc double %30 to float
  %32 = fpround float %31 to float
  store float %32, ptr @"Z!", !tbaa !2
  %33 = load float, ptr @"Z!", !tbaa !2
  %34 = fpround float %33 to float
  %35 = getelementptr i8, ptr @$arguments$5, i16 24
  store float %34, ptr %35, !tbaa !2
  %36 = getelementptr i8, ptr @$arguments$5, i16 24
  %37 = load float, ptr %36, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER4(float %37)
  %38 = load double, ptr @$float6, !tbaa !2
  %39 = fpround double %38 to double
  %40 = getelementptr i8, ptr @$arguments$5, i16 28
  store double %39, ptr %40, !tbaa !2
  %41 = getelementptr i8, ptr @$arguments$5, i16 28
  %42 = load double, ptr %41, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %42)
  %43 = load double, ptr @$float7, !tbaa !2
  %44 = fpround double %43 to double
  %45 = getelementptr i8, ptr @$arguments$5, i16 36
  store double %44, ptr %45, !tbaa !2
  %46 = getelementptr i8, ptr @$arguments$5, i16 36
  %47 = load double, ptr %46, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %47)
  %48 = load double, ptr @$float8, !tbaa !2
  %49 = fpround double %48 to double
  %50 = getelementptr i8, ptr @$arguments$5, i16 44
  store double %49, ptr %50, !tbaa !2
  %51 = getelementptr i8, ptr @$arguments$5, i16 44
  %52 = load double, ptr %51, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %52)
  %53 = load double, ptr @$float9, !tbaa !2
  %54 = fpround double %53 to double
  %55 = getelementptr i8, ptr @$arguments$5, i16 52
  store double %54, ptr %55, !tbaa !2
  %56 = getelementptr i8, ptr @$arguments$5, i16 52
  %57 = load double, ptr %56, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %57)
  ret void
}

declare cc 1000 void @"llrm.qb.$QB$DATA:0"() addrspace(1)

declare cc 1000 void @llrm.qb.B$RDR8(ptr addrspace(1)) addrspace(1)

declare cc 1000 void @llrm.qb.B$PER8(double) addrspace(1)

declare cc 1000 void @llrm.qb.B$PER4(float) addrspace(1)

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
