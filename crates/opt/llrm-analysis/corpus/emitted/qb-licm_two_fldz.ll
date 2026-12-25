target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [4 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"TOTAL#" = internal global [1 x double] zeroinitializer, align 1
@$arguments$2 = internal global [20 x i8] zeroinitializer
@"I%" = internal global [1 x i16] zeroinitializer, align 1
@"X#" = internal global [1 x double] zeroinitializer, align 1
@$float4 = internal constant [4 x i8] c"\CD\CC\CC="
@"Y#" = internal global [1 x double] zeroinitializer, align 1
@$float5 = internal constant [4 x i8] c"\9A\99\99>"
@"R#" = internal global [1 x double] zeroinitializer, align 1
@"M#" = internal global [1 x double] zeroinitializer, align 1
@"N%" = internal global [1 x i16] zeroinitializer, align 1
@"T#" = internal global [1 x double] zeroinitializer, align 1
@$string6 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string6, i16 4), [4 x i8] c"DONE" }>

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  store i16 0, ptr @$arguments$2, !tbaa !2
  %0 = load i16, ptr @$arguments$2, !tbaa !2
  %1 = sitofp i16 %0 to double
  %2 = fpround double %1 to double
  store double %2, ptr @"TOTAL#", !tbaa !2
  store i16 0, ptr @"I%", !tbaa !2
  store i16 9, ptr @$data, !tbaa !2
  %3 = getelementptr i8, ptr @$data, i16 2
  store i16 1, ptr %3, !tbaa !2
  br label %b2

b2:
  %4 = getelementptr i8, ptr @$data, i16 2
  %5 = load i16, ptr %4, !tbaa !2
  %6 = icmp sge i16 %5, 0
  br i1 %6, label %b3, label %b4

b3:
  %7 = load i16, ptr @"I%", !tbaa !2
  %8 = load i16, ptr @$data, !tbaa !2
  %9 = icmp sle i16 %7, %8
  br i1 %9, label %b5, label %b6

b4:
  %10 = load i16, ptr @"I%", !tbaa !2
  %11 = load i16, ptr @$data, !tbaa !2
  %12 = icmp sge i16 %10, %11
  br i1 %12, label %b5, label %b6

b5:
  %13 = load i16, ptr @"I%", !tbaa !2
  %14 = load float, ptr @$float4, !tbaa !2
  %15 = getelementptr i8, ptr @$arguments$2, i16 2
  store i16 %13, ptr %15, !tbaa !2
  %16 = getelementptr i8, ptr @$arguments$2, i16 2
  %17 = load i16, ptr %16, !tbaa !2
  %18 = sitofp i16 %17 to float
  %19 = fmul float %18, %14
  %20 = fpext float %19 to double
  %21 = fpround double %20 to double
  store double %21, ptr @"X#", !tbaa !2
  %22 = load float, ptr @$float5, !tbaa !2
  %23 = fpext float %22 to double
  %24 = fpround double %23 to double
  store double %24, ptr @"Y#", !tbaa !2
  %25 = getelementptr i8, ptr @$arguments$2, i16 4
  store i16 0, ptr %25, !tbaa !2
  %26 = getelementptr i8, ptr @$arguments$2, i16 4
  %27 = load i16, ptr %26, !tbaa !2
  %28 = sitofp i16 %27 to double
  %29 = fpround double %28 to double
  store double %29, ptr @"R#", !tbaa !2
  %30 = getelementptr i8, ptr @$arguments$2, i16 6
  store i16 0, ptr %30, !tbaa !2
  %31 = getelementptr i8, ptr @$arguments$2, i16 6
  %32 = load i16, ptr %31, !tbaa !2
  %33 = sitofp i16 %32 to double
  %34 = fpround double %33 to double
  store double %34, ptr @"M#", !tbaa !2
  store i16 0, ptr @"N%", !tbaa !2
  br label %b8

b6:
  %35 = load double, ptr @"TOTAL#", !tbaa !2
  %36 = fpround double %35 to double
  %37 = getelementptr i8, ptr @$arguments$2, i16 12
  store double %36, ptr %37, !tbaa !2
  %38 = getelementptr i8, ptr @$arguments$2, i16 12
  %39 = load double, ptr %38, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %39)
  call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string6)
  ret void

b7:
  %40 = load double, ptr @"R#", !tbaa !2
  %41 = load double, ptr @"R#", !tbaa !2
  %42 = fmul double %40, %41
  %43 = load double, ptr @"M#", !tbaa !2
  %44 = load double, ptr @"M#", !tbaa !2
  %45 = fmul double %43, %44
  %46 = fadd double %42, %45
  %47 = getelementptr i8, ptr @$arguments$2, i16 8
  store i16 4, ptr %47, !tbaa !2
  %48 = getelementptr i8, ptr @$arguments$2, i16 8
  %49 = load i16, ptr %48, !tbaa !2
  %50 = sitofp i16 %49 to double
  %51 = fcmp oge double %46, %50
  %52 = sext i1 %51 to i16
  %53 = load i16, ptr @"N%", !tbaa !2
  %54 = icmp eq i16 %53, 50
  %55 = sext i1 %54 to i16
  %56 = or i16 %52, %55
  %57 = icmp ne i16 %56, 0
  br i1 %57, label %b9, label %b8

b8:
  %58 = load double, ptr @"R#", !tbaa !2
  %59 = load double, ptr @"R#", !tbaa !2
  %60 = fmul double %58, %59
  %61 = load double, ptr @"M#", !tbaa !2
  %62 = load double, ptr @"M#", !tbaa !2
  %63 = fmul double %61, %62
  %64 = fsub double %60, %63
  %65 = fpround double %64 to double
  store double %65, ptr @"T#", !tbaa !2
  %66 = load double, ptr @"R#", !tbaa !2
  %67 = load double, ptr @"M#", !tbaa !2
  %68 = fmul double %66, %67
  %69 = fpround double %68 to double
  store double %69, ptr @"M#", !tbaa !2
  %70 = load double, ptr @"M#", !tbaa !2
  %71 = load double, ptr @"M#", !tbaa !2
  %72 = fadd double %70, %71
  %73 = load double, ptr @"Y#", !tbaa !2
  %74 = fadd double %72, %73
  %75 = fpround double %74 to double
  store double %75, ptr @"M#", !tbaa !2
  %76 = load double, ptr @"T#", !tbaa !2
  %77 = load double, ptr @"X#", !tbaa !2
  %78 = fadd double %76, %77
  %79 = fpround double %78 to double
  store double %79, ptr @"R#", !tbaa !2
  %80 = load i16, ptr @"N%", !tbaa !2
  %81 = add i16 %80, 1
  store i16 %81, ptr @"N%", !tbaa !2
  br label %b7

b9:
  %82 = load double, ptr @"TOTAL#", !tbaa !2
  %83 = load i16, ptr @"N%", !tbaa !2
  %84 = getelementptr i8, ptr @$arguments$2, i16 10
  store i16 %83, ptr %84, !tbaa !2
  %85 = getelementptr i8, ptr @$arguments$2, i16 10
  %86 = load i16, ptr %85, !tbaa !2
  %87 = sitofp i16 %86 to double
  %88 = fadd double %82, %87
  %89 = fpround double %88 to double
  store double %89, ptr @"TOTAL#", !tbaa !2
  %90 = load i16, ptr @"I%", !tbaa !2
  %91 = getelementptr i8, ptr @$data, i16 2
  %92 = load i16, ptr %91, !tbaa !2
  %93 = add nsw i16 %90, %92
  store i16 %93, ptr @"I%", !tbaa !2
  br label %b2
}

declare cc 1000 void @llrm.qb.B$PER8(double) addrspace(1)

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
