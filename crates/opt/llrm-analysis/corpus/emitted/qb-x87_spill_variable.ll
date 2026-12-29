target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [20 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"X#" = internal global [1 x double] zeroinitializer, align 1
@$float3 = internal constant [8 x i8] c"\00\00\00\00\00\00pA"
@$float4 = internal constant [8 x i8] c"\00\00\000\00\00pA"
@$arguments$5 = internal global [22 x i8] zeroinitializer
@$float6 = internal constant [8 x i8] zeroinitializer
@"D#" = internal global [1 x double] zeroinitializer, align 1
@$float7 = internal constant [8 x i8] c"\00\00\00\00\00\00\F0?"
@"S!" = internal global [1 x float] zeroinitializer, align 1
@$float8 = internal constant [4 x i8] c"\00\00\80?"
@"I%" = internal global [1 x i16] zeroinitializer, align 1
@$float9 = internal constant [8 x i8] c"\97\D4FF\F5\0Eg<"
@$float10 = internal constant [4 x i8] c"w\CC+2"
@$string11 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string11, i16 4), [4 x i8] c"DONE" }>

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  %0 = load double, ptr @$float3, !tbaa !2
  %1 = fpround double %0 to double
  store double %1, ptr @"X#", !tbaa !2
  %2 = load double, ptr @$float4, !tbaa !2
  %3 = fpround double %2 to double
  store double %3, ptr @$data, !tbaa !2
  store i16 1, ptr @$arguments$5, !tbaa !2
  %4 = load i16, ptr @$arguments$5, !tbaa !2
  %5 = sitofp i16 %4 to double
  %6 = fpround double %5 to double
  %7 = getelementptr i8, ptr @$data, i16 8
  store double %6, ptr %7, !tbaa !2
  br label %b2

b2:
  %8 = getelementptr i8, ptr @$data, i16 8
  %9 = load double, ptr %8, !tbaa !2
  %10 = load double, ptr @$float6, !tbaa !2
  %11 = fcmp oge double %9, %10
  br i1 %11, label %b3, label %b4

b3:
  %12 = load double, ptr @"X#", !tbaa !2
  %13 = load double, ptr @$data, !tbaa !2
  %14 = fcmp ole double %12, %13
  br i1 %14, label %b5, label %b6

b4:
  %15 = load double, ptr @"X#", !tbaa !2
  %16 = load double, ptr @$data, !tbaa !2
  %17 = fcmp oge double %15, %16
  br i1 %17, label %b5, label %b6

b5:
  %18 = load double, ptr @"X#", !tbaa !2
  %19 = fpround double %18 to double
  %20 = getelementptr i8, ptr @$arguments$5, i16 2
  store double %19, ptr %20, !tbaa !2
  %21 = getelementptr i8, ptr @$arguments$5, i16 2
  %22 = load double, ptr %21, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %22)
  %23 = load double, ptr @"X#", !tbaa !2
  %24 = getelementptr i8, ptr @$data, i16 8
  %25 = load double, ptr %24, !tbaa !2
  %26 = fadd double %23, %25
  %27 = fpround double %26 to double
  store double %27, ptr @"X#", !tbaa !2
  br label %b2

b6:
  %28 = load double, ptr @$float7, !tbaa !2
  %29 = fpround double %28 to double
  store double %29, ptr @"D#", !tbaa !2
  %30 = load float, ptr @$float8, !tbaa !2
  %31 = fpround float %30 to float
  store float %31, ptr @"S!", !tbaa !2
  store i16 1, ptr @"I%", !tbaa !2
  %32 = getelementptr i8, ptr @$data, i16 16
  store i16 4, ptr %32, !tbaa !2
  %33 = getelementptr i8, ptr @$data, i16 18
  store i16 1, ptr %33, !tbaa !2
  br label %b7

b7:
  %34 = getelementptr i8, ptr @$data, i16 18
  %35 = load i16, ptr %34, !tbaa !2
  %36 = icmp sge i16 %35, 0
  br i1 %36, label %b8, label %b9

b8:
  %37 = load i16, ptr @"I%", !tbaa !2
  %38 = getelementptr i8, ptr @$data, i16 16
  %39 = load i16, ptr %38, !tbaa !2
  %40 = icmp sle i16 %37, %39
  br i1 %40, label %b10, label %b11

b9:
  %41 = load i16, ptr @"I%", !tbaa !2
  %42 = getelementptr i8, ptr @$data, i16 16
  %43 = load i16, ptr %42, !tbaa !2
  %44 = icmp sge i16 %41, %43
  br i1 %44, label %b10, label %b11

b10:
  %45 = load double, ptr @"D#", !tbaa !2
  %46 = load double, ptr @$float9, !tbaa !2
  %47 = fadd double %45, %46
  %48 = fpround double %47 to double
  store double %48, ptr @"D#", !tbaa !2
  %49 = load float, ptr @"S!", !tbaa !2
  %50 = load float, ptr @$float10, !tbaa !2
  %51 = fadd float %49, %50
  %52 = fpround float %51 to float
  store float %52, ptr @"S!", !tbaa !2
  %53 = load i16, ptr @"I%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %53)
  %54 = load i16, ptr @"I%", !tbaa !2
  %55 = getelementptr i8, ptr @$data, i16 18
  %56 = load i16, ptr %55, !tbaa !2
  %57 = add nsw i16 %54, %56
  store i16 %57, ptr @"I%", !tbaa !2
  br label %b7

b11:
  %58 = load double, ptr @"D#", !tbaa !2
  %59 = load double, ptr @$float7, !tbaa !2
  %60 = fsub double %58, %59
  %61 = fpround double %60 to double
  %62 = getelementptr i8, ptr @$arguments$5, i16 10
  store double %61, ptr %62, !tbaa !2
  %63 = getelementptr i8, ptr @$arguments$5, i16 10
  %64 = load double, ptr %63, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %64)
  %65 = load float, ptr @"S!", !tbaa !2
  %66 = load float, ptr @$float8, !tbaa !2
  %67 = fsub float %65, %66
  %68 = fpround float %67 to float
  %69 = getelementptr i8, ptr @$arguments$5, i16 18
  store float %68, ptr %69, !tbaa !2
  %70 = getelementptr i8, ptr @$arguments$5, i16 18
  %71 = load float, ptr %70, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER4(float %71)
  call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string11)
  ret void
}

declare cc 1000 void @llrm.qb.B$PER8(double) addrspace(1)

declare cc 1000 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$PER4(float) addrspace(1)

declare cc 1000 void @llrm.qb.B$PESD(ptr) addrspace(1)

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
