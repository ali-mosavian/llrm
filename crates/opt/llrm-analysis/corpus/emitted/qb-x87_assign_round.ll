target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [4 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"D#" = internal global [1 x double] zeroinitializer, align 1
@$float3 = internal constant [8 x i8] c"I\92$I\92$\09@"
@$float4 = internal constant [8 x i8] c"\9A\99\99\99\99\99\0D@"
@$arguments$4 = internal global [124 x i8] zeroinitializer
@"S!" = internal global [1 x float] zeroinitializer, align 1
@$float6 = internal constant [4 x i8] c"\00\00\80?"
@"I%" = internal global [1 x i16] zeroinitializer, align 1
@$float7 = internal constant [4 x i8] c"\95\BFV3"
@$string8 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string8, i16 4), [4 x i8] c"DONE" }>

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  %0 = load double, ptr @$float3, !tbaa !2
  %1 = fpround double %0 to double
  store double %1, ptr @"D#", !tbaa !2
  %2 = load double, ptr @"D#", !tbaa !2
  %3 = load double, ptr @$float4, !tbaa !2
  %4 = fmul double %2, %3
  store i16 1, ptr @$arguments$4, !tbaa !2
  %5 = load i16, ptr @$arguments$4, !tbaa !2
  %6 = sitofp i16 %5 to double
  %7 = fadd double %4, %6
  %8 = fpround double %7 to double
  store double %8, ptr @"D#", !tbaa !2
  %9 = load double, ptr @"D#", !tbaa !2
  %10 = fpround double %9 to double
  %11 = getelementptr i8, ptr @$arguments$4, i16 2
  store double %10, ptr %11, !tbaa !2
  %12 = getelementptr i8, ptr @$arguments$4, i16 2
  %13 = load double, ptr %12, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %13)
  %14 = load double, ptr @"D#", !tbaa !2
  %15 = load double, ptr @$float4, !tbaa !2
  %16 = fmul double %14, %15
  %17 = getelementptr i8, ptr @$arguments$4, i16 10
  store i16 2, ptr %17, !tbaa !2
  %18 = getelementptr i8, ptr @$arguments$4, i16 10
  %19 = load i16, ptr %18, !tbaa !2
  %20 = sitofp i16 %19 to double
  %21 = fadd double %16, %20
  %22 = fpround double %21 to double
  store double %22, ptr @"D#", !tbaa !2
  %23 = load double, ptr @"D#", !tbaa !2
  %24 = fpround double %23 to double
  %25 = getelementptr i8, ptr @$arguments$4, i16 12
  store double %24, ptr %25, !tbaa !2
  %26 = getelementptr i8, ptr @$arguments$4, i16 12
  %27 = load double, ptr %26, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %27)
  %28 = load double, ptr @"D#", !tbaa !2
  %29 = load double, ptr @$float4, !tbaa !2
  %30 = fmul double %28, %29
  %31 = getelementptr i8, ptr @$arguments$4, i16 20
  store i16 3, ptr %31, !tbaa !2
  %32 = getelementptr i8, ptr @$arguments$4, i16 20
  %33 = load i16, ptr %32, !tbaa !2
  %34 = sitofp i16 %33 to double
  %35 = fadd double %30, %34
  %36 = fpround double %35 to double
  store double %36, ptr @"D#", !tbaa !2
  %37 = load double, ptr @"D#", !tbaa !2
  %38 = fpround double %37 to double
  %39 = getelementptr i8, ptr @$arguments$4, i16 22
  store double %38, ptr %39, !tbaa !2
  %40 = getelementptr i8, ptr @$arguments$4, i16 22
  %41 = load double, ptr %40, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %41)
  %42 = load double, ptr @"D#", !tbaa !2
  %43 = load double, ptr @$float4, !tbaa !2
  %44 = fmul double %42, %43
  %45 = getelementptr i8, ptr @$arguments$4, i16 30
  store i16 4, ptr %45, !tbaa !2
  %46 = getelementptr i8, ptr @$arguments$4, i16 30
  %47 = load i16, ptr %46, !tbaa !2
  %48 = sitofp i16 %47 to double
  %49 = fadd double %44, %48
  %50 = fpround double %49 to double
  store double %50, ptr @"D#", !tbaa !2
  %51 = load double, ptr @"D#", !tbaa !2
  %52 = fpround double %51 to double
  %53 = getelementptr i8, ptr @$arguments$4, i16 32
  store double %52, ptr %53, !tbaa !2
  %54 = getelementptr i8, ptr @$arguments$4, i16 32
  %55 = load double, ptr %54, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %55)
  %56 = load double, ptr @"D#", !tbaa !2
  %57 = load double, ptr @$float4, !tbaa !2
  %58 = fmul double %56, %57
  %59 = getelementptr i8, ptr @$arguments$4, i16 40
  store i16 5, ptr %59, !tbaa !2
  %60 = getelementptr i8, ptr @$arguments$4, i16 40
  %61 = load i16, ptr %60, !tbaa !2
  %62 = sitofp i16 %61 to double
  %63 = fadd double %58, %62
  %64 = fpround double %63 to double
  store double %64, ptr @"D#", !tbaa !2
  %65 = load double, ptr @"D#", !tbaa !2
  %66 = fpround double %65 to double
  %67 = getelementptr i8, ptr @$arguments$4, i16 42
  store double %66, ptr %67, !tbaa !2
  %68 = getelementptr i8, ptr @$arguments$4, i16 42
  %69 = load double, ptr %68, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %69)
  %70 = load double, ptr @"D#", !tbaa !2
  %71 = load double, ptr @$float4, !tbaa !2
  %72 = fmul double %70, %71
  %73 = getelementptr i8, ptr @$arguments$4, i16 50
  store i16 6, ptr %73, !tbaa !2
  %74 = getelementptr i8, ptr @$arguments$4, i16 50
  %75 = load i16, ptr %74, !tbaa !2
  %76 = sitofp i16 %75 to double
  %77 = fadd double %72, %76
  %78 = fpround double %77 to double
  store double %78, ptr @"D#", !tbaa !2
  %79 = load double, ptr @"D#", !tbaa !2
  %80 = fpround double %79 to double
  %81 = getelementptr i8, ptr @$arguments$4, i16 52
  store double %80, ptr %81, !tbaa !2
  %82 = getelementptr i8, ptr @$arguments$4, i16 52
  %83 = load double, ptr %82, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %83)
  %84 = load double, ptr @"D#", !tbaa !2
  %85 = load double, ptr @$float4, !tbaa !2
  %86 = fmul double %84, %85
  %87 = getelementptr i8, ptr @$arguments$4, i16 60
  store i16 7, ptr %87, !tbaa !2
  %88 = getelementptr i8, ptr @$arguments$4, i16 60
  %89 = load i16, ptr %88, !tbaa !2
  %90 = sitofp i16 %89 to double
  %91 = fadd double %86, %90
  %92 = fpround double %91 to double
  store double %92, ptr @"D#", !tbaa !2
  %93 = load double, ptr @"D#", !tbaa !2
  %94 = fpround double %93 to double
  %95 = getelementptr i8, ptr @$arguments$4, i16 62
  store double %94, ptr %95, !tbaa !2
  %96 = getelementptr i8, ptr @$arguments$4, i16 62
  %97 = load double, ptr %96, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %97)
  %98 = load double, ptr @"D#", !tbaa !2
  %99 = load double, ptr @$float4, !tbaa !2
  %100 = fmul double %98, %99
  %101 = getelementptr i8, ptr @$arguments$4, i16 70
  store i16 8, ptr %101, !tbaa !2
  %102 = getelementptr i8, ptr @$arguments$4, i16 70
  %103 = load i16, ptr %102, !tbaa !2
  %104 = sitofp i16 %103 to double
  %105 = fadd double %100, %104
  %106 = fpround double %105 to double
  store double %106, ptr @"D#", !tbaa !2
  %107 = load double, ptr @"D#", !tbaa !2
  %108 = fpround double %107 to double
  %109 = getelementptr i8, ptr @$arguments$4, i16 72
  store double %108, ptr %109, !tbaa !2
  %110 = getelementptr i8, ptr @$arguments$4, i16 72
  %111 = load double, ptr %110, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %111)
  %112 = load double, ptr @"D#", !tbaa !2
  %113 = load double, ptr @$float4, !tbaa !2
  %114 = fmul double %112, %113
  %115 = getelementptr i8, ptr @$arguments$4, i16 80
  store i16 9, ptr %115, !tbaa !2
  %116 = getelementptr i8, ptr @$arguments$4, i16 80
  %117 = load i16, ptr %116, !tbaa !2
  %118 = sitofp i16 %117 to double
  %119 = fadd double %114, %118
  %120 = fpround double %119 to double
  store double %120, ptr @"D#", !tbaa !2
  %121 = load double, ptr @"D#", !tbaa !2
  %122 = fpround double %121 to double
  %123 = getelementptr i8, ptr @$arguments$4, i16 82
  store double %122, ptr %123, !tbaa !2
  %124 = getelementptr i8, ptr @$arguments$4, i16 82
  %125 = load double, ptr %124, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %125)
  %126 = load double, ptr @"D#", !tbaa !2
  %127 = load double, ptr @$float4, !tbaa !2
  %128 = fmul double %126, %127
  %129 = getelementptr i8, ptr @$arguments$4, i16 90
  store i16 10, ptr %129, !tbaa !2
  %130 = getelementptr i8, ptr @$arguments$4, i16 90
  %131 = load i16, ptr %130, !tbaa !2
  %132 = sitofp i16 %131 to double
  %133 = fadd double %128, %132
  %134 = fpround double %133 to double
  store double %134, ptr @"D#", !tbaa !2
  %135 = load double, ptr @"D#", !tbaa !2
  %136 = fpround double %135 to double
  %137 = getelementptr i8, ptr @$arguments$4, i16 92
  store double %136, ptr %137, !tbaa !2
  %138 = getelementptr i8, ptr @$arguments$4, i16 92
  %139 = load double, ptr %138, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %139)
  %140 = load double, ptr @"D#", !tbaa !2
  %141 = load double, ptr @$float4, !tbaa !2
  %142 = fmul double %140, %141
  %143 = getelementptr i8, ptr @$arguments$4, i16 100
  store i16 11, ptr %143, !tbaa !2
  %144 = getelementptr i8, ptr @$arguments$4, i16 100
  %145 = load i16, ptr %144, !tbaa !2
  %146 = sitofp i16 %145 to double
  %147 = fadd double %142, %146
  %148 = fpround double %147 to double
  store double %148, ptr @"D#", !tbaa !2
  %149 = load double, ptr @"D#", !tbaa !2
  %150 = fpround double %149 to double
  %151 = getelementptr i8, ptr @$arguments$4, i16 102
  store double %150, ptr %151, !tbaa !2
  %152 = getelementptr i8, ptr @$arguments$4, i16 102
  %153 = load double, ptr %152, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %153)
  %154 = load double, ptr @"D#", !tbaa !2
  %155 = load double, ptr @$float4, !tbaa !2
  %156 = fmul double %154, %155
  %157 = getelementptr i8, ptr @$arguments$4, i16 110
  store i16 12, ptr %157, !tbaa !2
  %158 = getelementptr i8, ptr @$arguments$4, i16 110
  %159 = load i16, ptr %158, !tbaa !2
  %160 = sitofp i16 %159 to double
  %161 = fadd double %156, %160
  %162 = fpround double %161 to double
  store double %162, ptr @"D#", !tbaa !2
  %163 = load double, ptr @"D#", !tbaa !2
  %164 = fpround double %163 to double
  %165 = getelementptr i8, ptr @$arguments$4, i16 112
  store double %164, ptr %165, !tbaa !2
  %166 = getelementptr i8, ptr @$arguments$4, i16 112
  %167 = load double, ptr %166, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %167)
  %168 = load float, ptr @$float6, !tbaa !2
  %169 = fpround float %168 to float
  store float %169, ptr @"S!", !tbaa !2
  store i16 1, ptr @"I%", !tbaa !2
  store i16 20, ptr @$data, !tbaa !2
  %170 = getelementptr i8, ptr @$data, i16 2
  store i16 1, ptr %170, !tbaa !2
  br label %b2

b2:
  %171 = getelementptr i8, ptr @$data, i16 2
  %172 = load i16, ptr %171, !tbaa !2
  %173 = icmp sge i16 %172, 0
  br i1 %173, label %b3, label %b4

b3:
  %174 = load i16, ptr @"I%", !tbaa !2
  %175 = load i16, ptr @$data, !tbaa !2
  %176 = icmp sle i16 %174, %175
  br i1 %176, label %b5, label %b6

b4:
  %177 = load i16, ptr @"I%", !tbaa !2
  %178 = load i16, ptr @$data, !tbaa !2
  %179 = icmp sge i16 %177, %178
  br i1 %179, label %b5, label %b6

b5:
  %180 = load float, ptr @"S!", !tbaa !2
  %181 = load float, ptr @$float7, !tbaa !2
  %182 = fadd float %180, %181
  %183 = fpround float %182 to float
  store float %183, ptr @"S!", !tbaa !2
  %184 = load i16, ptr @"I%", !tbaa !2
  %185 = getelementptr i8, ptr @$data, i16 2
  %186 = load i16, ptr %185, !tbaa !2
  %187 = add nsw i16 %184, %186
  store i16 %187, ptr @"I%", !tbaa !2
  br label %b2

b6:
  %188 = load float, ptr @"S!", !tbaa !2
  %189 = fpround float %188 to float
  %190 = getelementptr i8, ptr @$arguments$4, i16 120
  store float %189, ptr %190, !tbaa !2
  %191 = getelementptr i8, ptr @$arguments$4, i16 120
  %192 = load float, ptr %191, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER4(float %192)
  call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string8)
  ret void
}

declare cc 1000 void @llrm.qb.B$PER8(double) addrspace(1)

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
