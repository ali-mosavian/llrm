target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [4 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"A#" = internal global [1 x double] zeroinitializer, align 1
@"B#" = internal global [1 x double] zeroinitializer, align 1
@"C#" = internal global [1 x double] zeroinitializer, align 1
@"D#" = internal global [1 x double] zeroinitializer, align 1
@"E#" = internal global [1 x double] zeroinitializer, align 1
@"F#" = internal global [1 x double] zeroinitializer, align 1
@"G#" = internal global [1 x double] zeroinitializer, align 1
@"H#" = internal global [1 x double] zeroinitializer, align 1
@"P#" = internal global [1 x double] zeroinitializer, align 1
@"Q#" = internal global [1 x double] zeroinitializer, align 1
@"R#" = internal global [1 x double] zeroinitializer, align 1
@$float3 = internal constant [8 x i8] c"\9A\99\99\99\99\99\F1?"
@$float4 = internal constant [8 x i8] c"\9A\99\99\99\99\99\01@"
@$float5 = internal constant [8 x i8] c"ffffff\0A@"
@$float6 = internal constant [8 x i8] c"\9A\99\99\99\99\99\11@"
@$float7 = internal constant [8 x i8] c"\00\00\00\00\00\00\16@"
@$float8 = internal constant [8 x i8] c"ffffff\1A@"
@$float9 = internal constant [8 x i8] c"\CD\CC\CC\CC\CC\CC\1E@"
@$float10 = internal constant [8 x i8] c"\9A\99\99\99\99\99!@"
@$float11 = internal constant [8 x i8] c"\CD\CC\CC\CC\CC\CC#@"
@$float12 = internal constant [8 x i8] c"333333$@"
@$float13 = internal constant [8 x i8] c"\B8\1E\85\EBQ8&@"
@"I%" = internal global [1 x i16] zeroinitializer, align 1
@$arguments$26 = internal global [92 x i8] zeroinitializer
@$float15 = internal constant [8 x i8] c"\00\00\00\00\00\00$@"
@$float16 = internal constant [8 x i8] c"\00\00\00\00\E0\FF\DF@"
@$float17 = internal constant [8 x i8] c"\8D\ED\B5\A0\F7\C6\B0>"
@$float18 = internal constant [8 x i8] c"q\AC\8B\DBh\00\F0?"
@$float19 = internal constant [8 x i8] c"\FC\A9\F1\D2MbP?"

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  %0 = load double, ptr @$float3, !tbaa !2
  %1 = fpround double %0 to double
  store double %1, ptr @"A#", !tbaa !2
  %2 = load double, ptr @$float4, !tbaa !2
  %3 = fpround double %2 to double
  store double %3, ptr @"B#", !tbaa !2
  %4 = load double, ptr @$float5, !tbaa !2
  %5 = fpround double %4 to double
  store double %5, ptr @"C#", !tbaa !2
  %6 = load double, ptr @$float6, !tbaa !2
  %7 = fpround double %6 to double
  store double %7, ptr @"D#", !tbaa !2
  %8 = load double, ptr @$float7, !tbaa !2
  %9 = fpround double %8 to double
  store double %9, ptr @"E#", !tbaa !2
  %10 = load double, ptr @$float8, !tbaa !2
  %11 = fpround double %10 to double
  store double %11, ptr @"F#", !tbaa !2
  %12 = load double, ptr @$float9, !tbaa !2
  %13 = fpround double %12 to double
  store double %13, ptr @"G#", !tbaa !2
  %14 = load double, ptr @$float10, !tbaa !2
  %15 = fpround double %14 to double
  store double %15, ptr @"H#", !tbaa !2
  %16 = load double, ptr @$float11, !tbaa !2
  %17 = fpround double %16 to double
  store double %17, ptr @"P#", !tbaa !2
  %18 = load double, ptr @$float12, !tbaa !2
  %19 = fpround double %18 to double
  store double %19, ptr @"Q#", !tbaa !2
  %20 = load double, ptr @$float13, !tbaa !2
  %21 = fpround double %20 to double
  store double %21, ptr @"R#", !tbaa !2
  store i16 1, ptr @"I%", !tbaa !2
  store i16 9, ptr @$data, !tbaa !2
  %22 = getelementptr i8, ptr @$data, i16 2
  store i16 1, ptr %22, !tbaa !2
  br label %b2

b2:
  %23 = getelementptr i8, ptr @$data, i16 2
  %24 = load i16, ptr %23, !tbaa !2
  %25 = icmp sge i16 %24, 0
  br i1 %25, label %b3, label %b4

b3:
  %26 = load i16, ptr @"I%", !tbaa !2
  %27 = load i16, ptr @$data, !tbaa !2
  %28 = icmp sle i16 %26, %27
  br i1 %28, label %b5, label %b6

b4:
  %29 = load i16, ptr @"I%", !tbaa !2
  %30 = load i16, ptr @$data, !tbaa !2
  %31 = icmp sge i16 %29, %30
  br i1 %31, label %b5, label %b6

b5:
  %32 = load double, ptr @"A#", !tbaa !2
  %33 = load i16, ptr @"I%", !tbaa !2
  %34 = sub i16 %33, 5
  store i16 %34, ptr @$arguments$26, !tbaa !2
  %35 = load i16, ptr @$arguments$26, !tbaa !2
  %36 = sitofp i16 %35 to double
  %37 = load double, ptr @$float15, !tbaa !2
  %38 = call double @llvm.log2.f64(double %37)
  %39 = fmul double %38, %36
  %40 = load double, ptr @$float16, !tbaa !2
  %41 = fcmp oge double %39, %40
  br i1 %41, label %b7, label %b8, !prof !9

b6:
  ret void

b7:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b8:
  %42 = call double @llvm.exp2.f64(double %39)
  %43 = fmul double %32, %42
  %44 = load double, ptr @"B#", !tbaa !2
  %45 = fadd double %43, %44
  %46 = fpround double %45 to double
  store double %46, ptr @"A#", !tbaa !2
  %47 = load double, ptr @"B#", !tbaa !2
  %48 = load double, ptr @"C#", !tbaa !2
  %49 = load i16, ptr @"I%", !tbaa !2
  %50 = getelementptr i8, ptr @$arguments$26, i16 2
  store i16 %49, ptr %50, !tbaa !2
  %51 = getelementptr i8, ptr @$arguments$26, i16 2
  %52 = load i16, ptr %51, !tbaa !2
  %53 = sitofp i16 %52 to double
  %54 = fadd double %48, %53
  %55 = load double, ptr @"D#", !tbaa !2
  %56 = fmul double %54, %55
  %57 = fadd double %47, %56
  %58 = fpround double %57 to double
  store double %58, ptr @"B#", !tbaa !2
  %59 = load double, ptr @"P#", !tbaa !2
  %60 = load double, ptr @"D#", !tbaa !2
  %61 = load double, ptr @"E#", !tbaa !2
  %62 = fmul double %60, %61
  %63 = load double, ptr @$float17, !tbaa !2
  %64 = fmul double %62, %63
  %65 = fadd double %59, %64
  %66 = fpround double %65 to double
  store double %66, ptr @"P#", !tbaa !2
  %67 = load double, ptr @"Q#", !tbaa !2
  %68 = load double, ptr @$float18, !tbaa !2
  %69 = fmul double %67, %68
  %70 = load double, ptr @"G#", !tbaa !2
  %71 = fadd double %69, %70
  %72 = fpround double %71 to double
  store double %72, ptr @"Q#", !tbaa !2
  %73 = load double, ptr @"R#", !tbaa !2
  %74 = load double, ptr @"H#", !tbaa !2
  %75 = load double, ptr @$float19, !tbaa !2
  %76 = fmul double %74, %75
  %77 = fadd double %73, %76
  %78 = fpround double %77 to double
  store double %78, ptr @"R#", !tbaa !2
  %79 = load double, ptr @"A#", !tbaa !2
  %80 = fpround double %79 to double
  %81 = getelementptr i8, ptr @$arguments$26, i16 4
  store double %80, ptr %81, !tbaa !2
  %82 = getelementptr i8, ptr @$arguments$26, i16 4
  %83 = load double, ptr %82, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PCR8(double %83)
  %84 = load double, ptr @"B#", !tbaa !2
  %85 = fpround double %84 to double
  %86 = getelementptr i8, ptr @$arguments$26, i16 12
  store double %85, ptr %86, !tbaa !2
  %87 = getelementptr i8, ptr @$arguments$26, i16 12
  %88 = load double, ptr %87, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PCR8(double %88)
  %89 = load double, ptr @"C#", !tbaa !2
  %90 = fpround double %89 to double
  %91 = getelementptr i8, ptr @$arguments$26, i16 20
  store double %90, ptr %91, !tbaa !2
  %92 = getelementptr i8, ptr @$arguments$26, i16 20
  %93 = load double, ptr %92, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %93)
  %94 = load double, ptr @"D#", !tbaa !2
  %95 = fpround double %94 to double
  %96 = getelementptr i8, ptr @$arguments$26, i16 28
  store double %95, ptr %96, !tbaa !2
  %97 = getelementptr i8, ptr @$arguments$26, i16 28
  %98 = load double, ptr %97, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PCR8(double %98)
  %99 = load double, ptr @"E#", !tbaa !2
  %100 = fpround double %99 to double
  %101 = getelementptr i8, ptr @$arguments$26, i16 36
  store double %100, ptr %101, !tbaa !2
  %102 = getelementptr i8, ptr @$arguments$26, i16 36
  %103 = load double, ptr %102, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PCR8(double %103)
  %104 = load double, ptr @"F#", !tbaa !2
  %105 = fpround double %104 to double
  %106 = getelementptr i8, ptr @$arguments$26, i16 44
  store double %105, ptr %106, !tbaa !2
  %107 = getelementptr i8, ptr @$arguments$26, i16 44
  %108 = load double, ptr %107, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %108)
  %109 = load double, ptr @"G#", !tbaa !2
  %110 = fpround double %109 to double
  %111 = getelementptr i8, ptr @$arguments$26, i16 52
  store double %110, ptr %111, !tbaa !2
  %112 = getelementptr i8, ptr @$arguments$26, i16 52
  %113 = load double, ptr %112, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PCR8(double %113)
  %114 = load double, ptr @"H#", !tbaa !2
  %115 = fpround double %114 to double
  %116 = getelementptr i8, ptr @$arguments$26, i16 60
  store double %115, ptr %116, !tbaa !2
  %117 = getelementptr i8, ptr @$arguments$26, i16 60
  %118 = load double, ptr %117, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PCR8(double %118)
  %119 = load double, ptr @"P#", !tbaa !2
  %120 = fpround double %119 to double
  %121 = getelementptr i8, ptr @$arguments$26, i16 68
  store double %120, ptr %121, !tbaa !2
  %122 = getelementptr i8, ptr @$arguments$26, i16 68
  %123 = load double, ptr %122, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PCR8(double %123)
  %124 = load double, ptr @"Q#", !tbaa !2
  %125 = fpround double %124 to double
  %126 = getelementptr i8, ptr @$arguments$26, i16 76
  store double %125, ptr %126, !tbaa !2
  %127 = getelementptr i8, ptr @$arguments$26, i16 76
  %128 = load double, ptr %127, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PCR8(double %128)
  %129 = load double, ptr @"R#", !tbaa !2
  %130 = fpround double %129 to double
  %131 = getelementptr i8, ptr @$arguments$26, i16 84
  store double %130, ptr %131, !tbaa !2
  %132 = getelementptr i8, ptr @$arguments$26, i16 84
  %133 = load double, ptr %132, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %133)
  %134 = load i16, ptr @"I%", !tbaa !2
  %135 = getelementptr i8, ptr @$data, i16 2
  %136 = load i16, ptr %135, !tbaa !2
  %137 = add nsw i16 %134, %136
  store i16 %137, ptr @"I%", !tbaa !2
  br label %b2
}

declare double @llvm.log2.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1)

declare double @llvm.exp2.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$PCR8(double) addrspace(1)

declare cc 1000 void @llrm.qb.B$PER8(double) addrspace(1)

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
