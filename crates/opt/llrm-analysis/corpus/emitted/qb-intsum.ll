target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [0 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"X!" = internal global [1 x float] zeroinitializer, align 1
@$arguments$2 = internal global [64 x i8] zeroinitializer
@"Y!" = internal global [1 x float] zeroinitializer, align 1
@$float4 = internal constant [4 x i8] c"\00\00\00?"
@"Z!" = internal global [1 x float] zeroinitializer, align 1
@DONE$ = internal global [4 x i8] zeroinitializer
@$string5 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string5, i16 4), [4 x i8] c"DONE" }>

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  store i16 3, ptr @$arguments$2, !tbaa !2
  %0 = load i16, ptr @$arguments$2, !tbaa !2
  %1 = sitofp i16 %0 to float
  %2 = fpround float %1 to float
  store float %2, ptr @"X!", !tbaa !2
  %3 = load float, ptr @$float4, !tbaa !2
  %4 = fpround float %3 to float
  store float %4, ptr @"Y!", !tbaa !2
  %5 = getelementptr i8, ptr @$arguments$2, i16 2
  store i16 -3, ptr %5, !tbaa !2
  %6 = getelementptr i8, ptr @$arguments$2, i16 2
  %7 = load i16, ptr %6, !tbaa !2
  %8 = sitofp i16 %7 to float
  %9 = fpround float %8 to float
  store float %9, ptr @"Z!", !tbaa !2
  %10 = load float, ptr @"X!", !tbaa !2
  %11 = getelementptr i8, ptr @$arguments$2, i16 4
  store i16 1, ptr %11, !tbaa !2
  %12 = getelementptr i8, ptr @$arguments$2, i16 4
  %13 = load i16, ptr %12, !tbaa !2
  %14 = sitofp i16 %13 to float
  %15 = fadd float %10, %14
  %16 = getelementptr i8, ptr @$arguments$2, i16 6
  store i16 2, ptr %16, !tbaa !2
  %17 = getelementptr i8, ptr @$arguments$2, i16 6
  %18 = load i16, ptr %17, !tbaa !2
  %19 = sitofp i16 %18 to float
  %20 = fdiv float %15, %19
  %21 = call float @llvm.rint.f32(float %20)
  %22 = fcmp olt float %20, %21
  %23 = sext i1 %22 to i16
  %24 = getelementptr i8, ptr @$arguments$2, i16 8
  store i16 %23, ptr %24, !tbaa !2
  %25 = getelementptr i8, ptr @$arguments$2, i16 8
  %26 = load i16, ptr %25, !tbaa !2
  %27 = sitofp i16 %26 to float
  %28 = fadd float %21, %27
  %29 = fpround float %28 to float
  %30 = getelementptr i8, ptr @$arguments$2, i16 10
  store float %29, ptr %30, !tbaa !2
  %31 = getelementptr i8, ptr @$arguments$2, i16 10
  %32 = load float, ptr %31, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PSR4(float %32)
  %33 = load float, ptr @"X!", !tbaa !2
  %34 = getelementptr i8, ptr @$arguments$2, i16 14
  store i16 -1, ptr %34, !tbaa !2
  %35 = getelementptr i8, ptr @$arguments$2, i16 14
  %36 = load i16, ptr %35, !tbaa !2
  %37 = sitofp i16 %36 to float
  %38 = fadd float %33, %37
  %39 = getelementptr i8, ptr @$arguments$2, i16 16
  store i16 2, ptr %39, !tbaa !2
  %40 = getelementptr i8, ptr @$arguments$2, i16 16
  %41 = load i16, ptr %40, !tbaa !2
  %42 = sitofp i16 %41 to float
  %43 = fdiv float %38, %42
  %44 = call float @llvm.rint.f32(float %43)
  %45 = fcmp olt float %43, %44
  %46 = sext i1 %45 to i16
  %47 = getelementptr i8, ptr @$arguments$2, i16 18
  store i16 %46, ptr %47, !tbaa !2
  %48 = getelementptr i8, ptr @$arguments$2, i16 18
  %49 = load i16, ptr %48, !tbaa !2
  %50 = sitofp i16 %49 to float
  %51 = fadd float %44, %50
  %52 = fpround float %51 to float
  %53 = getelementptr i8, ptr @$arguments$2, i16 20
  store float %52, ptr %53, !tbaa !2
  %54 = getelementptr i8, ptr @$arguments$2, i16 20
  %55 = load float, ptr %54, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PSR4(float %55)
  %56 = load float, ptr @"X!", !tbaa !2
  %57 = getelementptr i8, ptr @$arguments$2, i16 24
  store i16 1, ptr %57, !tbaa !2
  %58 = getelementptr i8, ptr @$arguments$2, i16 24
  %59 = load i16, ptr %58, !tbaa !2
  %60 = sitofp i16 %59 to float
  %61 = fadd float %56, %60
  %62 = getelementptr i8, ptr @$arguments$2, i16 26
  store i16 4, ptr %62, !tbaa !2
  %63 = getelementptr i8, ptr @$arguments$2, i16 26
  %64 = load i16, ptr %63, !tbaa !2
  %65 = sitofp i16 %64 to float
  %66 = fdiv float %61, %65
  %67 = call float @llvm.rint.f32(float %66)
  %68 = fcmp olt float %66, %67
  %69 = sext i1 %68 to i16
  %70 = getelementptr i8, ptr @$arguments$2, i16 28
  store i16 %69, ptr %70, !tbaa !2
  %71 = getelementptr i8, ptr @$arguments$2, i16 28
  %72 = load i16, ptr %71, !tbaa !2
  %73 = sitofp i16 %72 to float
  %74 = fadd float %67, %73
  %75 = fpround float %74 to float
  %76 = getelementptr i8, ptr @$arguments$2, i16 30
  store float %75, ptr %76, !tbaa !2
  %77 = getelementptr i8, ptr @$arguments$2, i16 30
  %78 = load float, ptr %77, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER4(float %78)
  %79 = load float, ptr @"Y!", !tbaa !2
  %80 = getelementptr i8, ptr @$arguments$2, i16 34
  store i16 1, ptr %80, !tbaa !2
  %81 = getelementptr i8, ptr @$arguments$2, i16 34
  %82 = load i16, ptr %81, !tbaa !2
  %83 = sitofp i16 %82 to float
  %84 = fadd float %79, %83
  %85 = getelementptr i8, ptr @$arguments$2, i16 36
  store i16 2, ptr %85, !tbaa !2
  %86 = getelementptr i8, ptr @$arguments$2, i16 36
  %87 = load i16, ptr %86, !tbaa !2
  %88 = sitofp i16 %87 to float
  %89 = fdiv float %84, %88
  %90 = call float @llvm.rint.f32(float %89)
  %91 = fcmp olt float %89, %90
  %92 = sext i1 %91 to i16
  %93 = getelementptr i8, ptr @$arguments$2, i16 38
  store i16 %92, ptr %93, !tbaa !2
  %94 = getelementptr i8, ptr @$arguments$2, i16 38
  %95 = load i16, ptr %94, !tbaa !2
  %96 = sitofp i16 %95 to float
  %97 = fadd float %90, %96
  %98 = fpround float %97 to float
  %99 = getelementptr i8, ptr @$arguments$2, i16 40
  store float %98, ptr %99, !tbaa !2
  %100 = getelementptr i8, ptr @$arguments$2, i16 40
  %101 = load float, ptr %100, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PSR4(float %101)
  %102 = load float, ptr @"Z!", !tbaa !2
  %103 = getelementptr i8, ptr @$arguments$2, i16 44
  store i16 1, ptr %103, !tbaa !2
  %104 = getelementptr i8, ptr @$arguments$2, i16 44
  %105 = load i16, ptr %104, !tbaa !2
  %106 = sitofp i16 %105 to float
  %107 = fadd float %102, %106
  %108 = getelementptr i8, ptr @$arguments$2, i16 46
  store i16 2, ptr %108, !tbaa !2
  %109 = getelementptr i8, ptr @$arguments$2, i16 46
  %110 = load i16, ptr %109, !tbaa !2
  %111 = sitofp i16 %110 to float
  %112 = fdiv float %107, %111
  %113 = call float @llvm.rint.f32(float %112)
  %114 = fcmp olt float %112, %113
  %115 = sext i1 %114 to i16
  %116 = getelementptr i8, ptr @$arguments$2, i16 48
  store i16 %115, ptr %116, !tbaa !2
  %117 = getelementptr i8, ptr @$arguments$2, i16 48
  %118 = load i16, ptr %117, !tbaa !2
  %119 = sitofp i16 %118 to float
  %120 = fadd float %113, %119
  %121 = fpround float %120 to float
  %122 = getelementptr i8, ptr @$arguments$2, i16 50
  store float %121, ptr %122, !tbaa !2
  %123 = getelementptr i8, ptr @$arguments$2, i16 50
  %124 = load float, ptr %123, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PSR4(float %124)
  %125 = load float, ptr @"Z!", !tbaa !2
  %126 = getelementptr i8, ptr @$arguments$2, i16 54
  store i16 -1, ptr %126, !tbaa !2
  %127 = getelementptr i8, ptr @$arguments$2, i16 54
  %128 = load i16, ptr %127, !tbaa !2
  %129 = sitofp i16 %128 to float
  %130 = fadd float %125, %129
  %131 = getelementptr i8, ptr @$arguments$2, i16 56
  store i16 4, ptr %131, !tbaa !2
  %132 = getelementptr i8, ptr @$arguments$2, i16 56
  %133 = load i16, ptr %132, !tbaa !2
  %134 = sitofp i16 %133 to float
  %135 = fdiv float %130, %134
  %136 = call float @llvm.rint.f32(float %135)
  %137 = fcmp olt float %135, %136
  %138 = sext i1 %137 to i16
  %139 = getelementptr i8, ptr @$arguments$2, i16 58
  store i16 %138, ptr %139, !tbaa !2
  %140 = getelementptr i8, ptr @$arguments$2, i16 58
  %141 = load i16, ptr %140, !tbaa !2
  %142 = sitofp i16 %141 to float
  %143 = fadd float %136, %142
  %144 = fpround float %143 to float
  %145 = getelementptr i8, ptr @$arguments$2, i16 60
  store float %144, ptr %145, !tbaa !2
  %146 = getelementptr i8, ptr @$arguments$2, i16 60
  %147 = load float, ptr %146, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER4(float %147)
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string5, ptr @DONE$)
  call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @DONE$)
  call cc 1000 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

declare float @llvm.rint.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$PSR4(float) addrspace(1)

declare cc 1000 void @llrm.qb.B$PER4(float) addrspace(1)

declare cc 1000 void @llrm.qb.B$SASS(ptr, ptr) addrspace(1)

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
