target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [0 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"X#" = internal global [1 x double] zeroinitializer, align 1
@"Y#" = internal global [1 x double] zeroinitializer, align 1
@"S!" = internal global [1 x float] zeroinitializer, align 1
@"U!" = internal global [1 x float] zeroinitializer, align 1
@$arguments$5 = internal global [158 x i8] zeroinitializer
@$float4 = internal constant [8 x i8] zeroinitializer
@$float5 = internal constant [8 x i8] c"\00\00\00\00\E0\FF\DF@"
@$float6 = internal constant [8 x i8] c"\00\00\00\00\00\00\F0?"
@$float7 = internal constant [4 x i8] zeroinitializer
@$float8 = internal constant [4 x i8] c"\00\FF\FFF"
@$float9 = internal constant [4 x i8] c"\00\00\80?"
@$float10 = internal constant [4 x i8] c"\00\00\00?"

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  store i16 10, ptr @$arguments$5, !tbaa !2
  %0 = load i16, ptr @$arguments$5, !tbaa !2
  %1 = sitofp i16 %0 to double
  %2 = fpround double %1 to double
  store double %2, ptr @"X#", !tbaa !2
  %3 = getelementptr i8, ptr @$arguments$5, i16 2
  store i16 308, ptr %3, !tbaa !2
  %4 = getelementptr i8, ptr @$arguments$5, i16 2
  %5 = load i16, ptr %4, !tbaa !2
  %6 = sitofp i16 %5 to double
  %7 = fpround double %6 to double
  store double %7, ptr @"Y#", !tbaa !2
  %8 = load double, ptr @"X#", !tbaa !2
  %9 = load double, ptr @"Y#", !tbaa !2
  %10 = fpround double %8 to double
  %11 = getelementptr i8, ptr @$arguments$5, i16 4
  store double %10, ptr %11, !tbaa !2
  %12 = fpround double %9 to double
  %13 = getelementptr i8, ptr @$arguments$5, i16 12
  store double %12, ptr %13, !tbaa !2
  %14 = getelementptr i8, ptr @$arguments$5, i16 4
  %15 = load double, ptr %14, !tbaa !2
  %16 = load double, ptr @$float4, !tbaa !2
  %17 = fcmp ogt double %15, %16
  br i1 %17, label %b2, label %b3

b2:
  %18 = getelementptr i8, ptr @$arguments$5, i16 4
  %19 = load double, ptr %18, !tbaa !2
  %20 = call double @llvm.log2.f64(double %19)
  %21 = getelementptr i8, ptr @$arguments$5, i16 12
  %22 = load double, ptr %21, !tbaa !2
  %23 = fmul double %20, %22
  %24 = load double, ptr @$float5, !tbaa !2
  %25 = fcmp oge double %23, %24
  br i1 %25, label %b11, label %b12, !prof !9

b3:
  %26 = getelementptr i8, ptr @$arguments$5, i16 4
  %27 = load double, ptr %26, !tbaa !2
  %28 = load double, ptr @$float4, !tbaa !2
  %29 = fcmp oeq double %27, %28
  br i1 %29, label %b4, label %b6

b4:
  %30 = getelementptr i8, ptr @$arguments$5, i16 12
  %31 = load double, ptr %30, !tbaa !2
  %32 = load double, ptr @$float4, !tbaa !2
  %33 = fcmp ogt double %31, %32
  br i1 %33, label %b13, label %b5

b5:
  %34 = getelementptr i8, ptr @$arguments$5, i16 12
  %35 = load double, ptr %34, !tbaa !2
  %36 = load double, ptr @$float4, !tbaa !2
  %37 = fcmp oeq double %35, %36
  br i1 %37, label %b14, label %b9, !prof !10

b6:
  %38 = getelementptr i8, ptr @$arguments$5, i16 12
  %39 = load double, ptr %38, !tbaa !2
  %40 = call i32 @llvm.lrint.i32.f64(double %39)
  %41 = getelementptr i8, ptr @$arguments$5, i16 28
  store i32 %40, ptr %41, !tbaa !2
  %42 = getelementptr i8, ptr @$arguments$5, i16 28
  %43 = load i32, ptr %42, !tbaa !2
  %44 = getelementptr i8, ptr @$arguments$5, i16 32
  store i32 %43, ptr %44, !tbaa !2
  %45 = getelementptr i8, ptr @$arguments$5, i16 32
  %46 = load i32, ptr %45, !tbaa !2
  %47 = sitofp i32 %46 to double
  %48 = getelementptr i8, ptr @$arguments$5, i16 12
  %49 = load double, ptr %48, !tbaa !2
  %50 = fcmp oeq double %47, %49
  br i1 %50, label %b7, label %b9, !prof !10

b7:
  %51 = getelementptr i8, ptr @$arguments$5, i16 4
  %52 = load double, ptr %51, !tbaa !2
  %53 = fneg double %52
  %54 = call double @llvm.log2.f64(double %53)
  %55 = getelementptr i8, ptr @$arguments$5, i16 12
  %56 = load double, ptr %55, !tbaa !2
  %57 = fmul double %54, %56
  %58 = load double, ptr @$float5, !tbaa !2
  %59 = fcmp oge double %57, %58
  br i1 %59, label %b15, label %b16, !prof !9

b8:
  %60 = getelementptr i8, ptr @$arguments$5, i16 20
  %61 = load double, ptr %60, !tbaa !2
  %62 = fneg double %61
  %63 = fpround double %62 to double
  %64 = getelementptr i8, ptr @$arguments$5, i16 20
  store double %63, ptr %64, !tbaa !2
  br label %b10

b9:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b10:
  %65 = getelementptr i8, ptr @$arguments$5, i16 20
  %66 = load double, ptr %65, !tbaa !2
  %67 = fpround double %66 to double
  %68 = getelementptr i8, ptr @$arguments$5, i16 36
  store double %67, ptr %68, !tbaa !2
  %69 = getelementptr i8, ptr @$arguments$5, i16 36
  %70 = load double, ptr %69, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %70)
  %71 = getelementptr i8, ptr @$arguments$5, i16 44
  store i16 10, ptr %71, !tbaa !2
  %72 = getelementptr i8, ptr @$arguments$5, i16 44
  %73 = load i16, ptr %72, !tbaa !2
  %74 = sitofp i16 %73 to float
  %75 = fpround float %74 to float
  store float %75, ptr @"S!", !tbaa !2
  %76 = getelementptr i8, ptr @$arguments$5, i16 46
  store i16 38, ptr %76, !tbaa !2
  %77 = getelementptr i8, ptr @$arguments$5, i16 46
  %78 = load i16, ptr %77, !tbaa !2
  %79 = sitofp i16 %78 to float
  %80 = fpround float %79 to float
  store float %80, ptr @"U!", !tbaa !2
  %81 = load float, ptr @"S!", !tbaa !2
  %82 = load float, ptr @"U!", !tbaa !2
  %83 = fpround float %81 to float
  %84 = getelementptr i8, ptr @$arguments$5, i16 48
  store float %83, ptr %84, !tbaa !2
  %85 = fpround float %82 to float
  %86 = getelementptr i8, ptr @$arguments$5, i16 52
  store float %85, ptr %86, !tbaa !2
  %87 = getelementptr i8, ptr @$arguments$5, i16 48
  %88 = load float, ptr %87, !tbaa !2
  %89 = load float, ptr @$float7, !tbaa !2
  %90 = fcmp ogt float %88, %89
  br i1 %90, label %b17, label %b18

b11:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b12:
  %91 = call double @llvm.exp2.f64(double %23)
  %92 = fpround double %91 to double
  %93 = getelementptr i8, ptr @$arguments$5, i16 20
  store double %92, ptr %93, !tbaa !2
  br label %b10

b13:
  %94 = load double, ptr @$float4, !tbaa !2
  %95 = fpround double %94 to double
  %96 = getelementptr i8, ptr @$arguments$5, i16 20
  store double %95, ptr %96, !tbaa !2
  br label %b10

b14:
  %97 = load double, ptr @$float6, !tbaa !2
  %98 = fpround double %97 to double
  %99 = getelementptr i8, ptr @$arguments$5, i16 20
  store double %98, ptr %99, !tbaa !2
  br label %b10

b15:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b16:
  %100 = call double @llvm.exp2.f64(double %57)
  %101 = fpround double %100 to double
  %102 = getelementptr i8, ptr @$arguments$5, i16 20
  store double %101, ptr %102, !tbaa !2
  %103 = getelementptr i8, ptr @$arguments$5, i16 28
  %104 = load i32, ptr %103, !tbaa !2
  %105 = and i32 %104, 1
  %106 = icmp ne i32 %105, 0
  br i1 %106, label %b8, label %b10

b17:
  %107 = getelementptr i8, ptr @$arguments$5, i16 48
  %108 = load float, ptr %107, !tbaa !2
  %109 = call float @llvm.log2.f32(float %108)
  %110 = getelementptr i8, ptr @$arguments$5, i16 52
  %111 = load float, ptr %110, !tbaa !2
  %112 = fmul float %109, %111
  %113 = load float, ptr @$float8, !tbaa !2
  %114 = fcmp oge float %112, %113
  br i1 %114, label %b26, label %b27, !prof !9

b18:
  %115 = getelementptr i8, ptr @$arguments$5, i16 48
  %116 = load float, ptr %115, !tbaa !2
  %117 = load float, ptr @$float7, !tbaa !2
  %118 = fcmp oeq float %116, %117
  br i1 %118, label %b19, label %b21

b19:
  %119 = getelementptr i8, ptr @$arguments$5, i16 52
  %120 = load float, ptr %119, !tbaa !2
  %121 = load float, ptr @$float7, !tbaa !2
  %122 = fcmp ogt float %120, %121
  br i1 %122, label %b28, label %b20

b20:
  %123 = getelementptr i8, ptr @$arguments$5, i16 52
  %124 = load float, ptr %123, !tbaa !2
  %125 = load float, ptr @$float7, !tbaa !2
  %126 = fcmp oeq float %124, %125
  br i1 %126, label %b29, label %b24, !prof !10

b21:
  %127 = getelementptr i8, ptr @$arguments$5, i16 52
  %128 = load float, ptr %127, !tbaa !2
  %129 = call i32 @llvm.lrint.i32.f32(float %128)
  %130 = getelementptr i8, ptr @$arguments$5, i16 60
  store i32 %129, ptr %130, !tbaa !2
  %131 = getelementptr i8, ptr @$arguments$5, i16 60
  %132 = load i32, ptr %131, !tbaa !2
  %133 = getelementptr i8, ptr @$arguments$5, i16 64
  store i32 %132, ptr %133, !tbaa !2
  %134 = getelementptr i8, ptr @$arguments$5, i16 64
  %135 = load i32, ptr %134, !tbaa !2
  %136 = sitofp i32 %135 to float
  %137 = getelementptr i8, ptr @$arguments$5, i16 52
  %138 = load float, ptr %137, !tbaa !2
  %139 = fcmp oeq float %136, %138
  br i1 %139, label %b22, label %b24, !prof !10

b22:
  %140 = getelementptr i8, ptr @$arguments$5, i16 48
  %141 = load float, ptr %140, !tbaa !2
  %142 = fneg float %141
  %143 = call float @llvm.log2.f32(float %142)
  %144 = getelementptr i8, ptr @$arguments$5, i16 52
  %145 = load float, ptr %144, !tbaa !2
  %146 = fmul float %143, %145
  %147 = load float, ptr @$float8, !tbaa !2
  %148 = fcmp oge float %146, %147
  br i1 %148, label %b30, label %b31, !prof !9

b23:
  %149 = getelementptr i8, ptr @$arguments$5, i16 56
  %150 = load float, ptr %149, !tbaa !2
  %151 = fneg float %150
  %152 = fpround float %151 to float
  %153 = getelementptr i8, ptr @$arguments$5, i16 56
  store float %152, ptr %153, !tbaa !2
  br label %b25

b24:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b25:
  %154 = getelementptr i8, ptr @$arguments$5, i16 56
  %155 = load float, ptr %154, !tbaa !2
  %156 = fpround float %155 to float
  %157 = getelementptr i8, ptr @$arguments$5, i16 68
  store float %156, ptr %157, !tbaa !2
  %158 = getelementptr i8, ptr @$arguments$5, i16 68
  %159 = load float, ptr %158, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER4(float %159)
  %160 = getelementptr i8, ptr @$arguments$5, i16 72
  store i16 10, ptr %160, !tbaa !2
  %161 = getelementptr i8, ptr @$arguments$5, i16 72
  %162 = load i16, ptr %161, !tbaa !2
  %163 = sitofp i16 %162 to double
  %164 = fpround double %163 to double
  store double %164, ptr @"X#", !tbaa !2
  %165 = getelementptr i8, ptr @$arguments$5, i16 74
  store i16 22, ptr %165, !tbaa !2
  %166 = getelementptr i8, ptr @$arguments$5, i16 74
  %167 = load i16, ptr %166, !tbaa !2
  %168 = sitofp i16 %167 to double
  %169 = fpround double %168 to double
  store double %169, ptr @"Y#", !tbaa !2
  %170 = load double, ptr @"X#", !tbaa !2
  %171 = load double, ptr @"Y#", !tbaa !2
  %172 = fpround double %170 to double
  %173 = getelementptr i8, ptr @$arguments$5, i16 76
  store double %172, ptr %173, !tbaa !2
  %174 = fpround double %171 to double
  %175 = getelementptr i8, ptr @$arguments$5, i16 84
  store double %174, ptr %175, !tbaa !2
  %176 = getelementptr i8, ptr @$arguments$5, i16 76
  %177 = load double, ptr %176, !tbaa !2
  %178 = load double, ptr @$float4, !tbaa !2
  %179 = fcmp ogt double %177, %178
  br i1 %179, label %b32, label %b33

b26:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b27:
  %180 = call float @llvm.exp2.f32(float %112)
  %181 = fpround float %180 to float
  %182 = getelementptr i8, ptr @$arguments$5, i16 56
  store float %181, ptr %182, !tbaa !2
  br label %b25

b28:
  %183 = load float, ptr @$float7, !tbaa !2
  %184 = fpround float %183 to float
  %185 = getelementptr i8, ptr @$arguments$5, i16 56
  store float %184, ptr %185, !tbaa !2
  br label %b25

b29:
  %186 = load float, ptr @$float9, !tbaa !2
  %187 = fpround float %186 to float
  %188 = getelementptr i8, ptr @$arguments$5, i16 56
  store float %187, ptr %188, !tbaa !2
  br label %b25

b30:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b31:
  %189 = call float @llvm.exp2.f32(float %146)
  %190 = fpround float %189 to float
  %191 = getelementptr i8, ptr @$arguments$5, i16 56
  store float %190, ptr %191, !tbaa !2
  %192 = getelementptr i8, ptr @$arguments$5, i16 60
  %193 = load i32, ptr %192, !tbaa !2
  %194 = and i32 %193, 1
  %195 = icmp ne i32 %194, 0
  br i1 %195, label %b23, label %b25

b32:
  %196 = getelementptr i8, ptr @$arguments$5, i16 76
  %197 = load double, ptr %196, !tbaa !2
  %198 = call double @llvm.log2.f64(double %197)
  %199 = getelementptr i8, ptr @$arguments$5, i16 84
  %200 = load double, ptr %199, !tbaa !2
  %201 = fmul double %198, %200
  %202 = load double, ptr @$float5, !tbaa !2
  %203 = fcmp oge double %201, %202
  br i1 %203, label %b41, label %b42, !prof !9

b33:
  %204 = getelementptr i8, ptr @$arguments$5, i16 76
  %205 = load double, ptr %204, !tbaa !2
  %206 = load double, ptr @$float4, !tbaa !2
  %207 = fcmp oeq double %205, %206
  br i1 %207, label %b34, label %b36

b34:
  %208 = getelementptr i8, ptr @$arguments$5, i16 84
  %209 = load double, ptr %208, !tbaa !2
  %210 = load double, ptr @$float4, !tbaa !2
  %211 = fcmp ogt double %209, %210
  br i1 %211, label %b43, label %b35

b35:
  %212 = getelementptr i8, ptr @$arguments$5, i16 84
  %213 = load double, ptr %212, !tbaa !2
  %214 = load double, ptr @$float4, !tbaa !2
  %215 = fcmp oeq double %213, %214
  br i1 %215, label %b44, label %b39, !prof !10

b36:
  %216 = getelementptr i8, ptr @$arguments$5, i16 84
  %217 = load double, ptr %216, !tbaa !2
  %218 = call i32 @llvm.lrint.i32.f64(double %217)
  %219 = getelementptr i8, ptr @$arguments$5, i16 100
  store i32 %218, ptr %219, !tbaa !2
  %220 = getelementptr i8, ptr @$arguments$5, i16 100
  %221 = load i32, ptr %220, !tbaa !2
  %222 = getelementptr i8, ptr @$arguments$5, i16 104
  store i32 %221, ptr %222, !tbaa !2
  %223 = getelementptr i8, ptr @$arguments$5, i16 104
  %224 = load i32, ptr %223, !tbaa !2
  %225 = sitofp i32 %224 to double
  %226 = getelementptr i8, ptr @$arguments$5, i16 84
  %227 = load double, ptr %226, !tbaa !2
  %228 = fcmp oeq double %225, %227
  br i1 %228, label %b37, label %b39, !prof !10

b37:
  %229 = getelementptr i8, ptr @$arguments$5, i16 76
  %230 = load double, ptr %229, !tbaa !2
  %231 = fneg double %230
  %232 = call double @llvm.log2.f64(double %231)
  %233 = getelementptr i8, ptr @$arguments$5, i16 84
  %234 = load double, ptr %233, !tbaa !2
  %235 = fmul double %232, %234
  %236 = load double, ptr @$float5, !tbaa !2
  %237 = fcmp oge double %235, %236
  br i1 %237, label %b45, label %b46, !prof !9

b38:
  %238 = getelementptr i8, ptr @$arguments$5, i16 92
  %239 = load double, ptr %238, !tbaa !2
  %240 = fneg double %239
  %241 = fpround double %240 to double
  %242 = getelementptr i8, ptr @$arguments$5, i16 92
  store double %241, ptr %242, !tbaa !2
  br label %b40

b39:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b40:
  %243 = getelementptr i8, ptr @$arguments$5, i16 92
  %244 = load double, ptr %243, !tbaa !2
  %245 = fpround double %244 to double
  %246 = getelementptr i8, ptr @$arguments$5, i16 108
  store double %245, ptr %246, !tbaa !2
  %247 = getelementptr i8, ptr @$arguments$5, i16 108
  %248 = load double, ptr %247, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %248)
  %249 = getelementptr i8, ptr @$arguments$5, i16 116
  store i16 2, ptr %249, !tbaa !2
  %250 = getelementptr i8, ptr @$arguments$5, i16 116
  %251 = load i16, ptr %250, !tbaa !2
  %252 = sitofp i16 %251 to double
  %253 = fpround double %252 to double
  store double %253, ptr @"X#", !tbaa !2
  %254 = load float, ptr @$float10, !tbaa !2
  %255 = fpext float %254 to double
  %256 = fpround double %255 to double
  store double %256, ptr @"Y#", !tbaa !2
  %257 = load double, ptr @"X#", !tbaa !2
  %258 = load double, ptr @"Y#", !tbaa !2
  %259 = fpround double %257 to double
  %260 = getelementptr i8, ptr @$arguments$5, i16 118
  store double %259, ptr %260, !tbaa !2
  %261 = fpround double %258 to double
  %262 = getelementptr i8, ptr @$arguments$5, i16 126
  store double %261, ptr %262, !tbaa !2
  %263 = getelementptr i8, ptr @$arguments$5, i16 118
  %264 = load double, ptr %263, !tbaa !2
  %265 = load double, ptr @$float4, !tbaa !2
  %266 = fcmp ogt double %264, %265
  br i1 %266, label %b47, label %b48

b41:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b42:
  %267 = call double @llvm.exp2.f64(double %201)
  %268 = fpround double %267 to double
  %269 = getelementptr i8, ptr @$arguments$5, i16 92
  store double %268, ptr %269, !tbaa !2
  br label %b40

b43:
  %270 = load double, ptr @$float4, !tbaa !2
  %271 = fpround double %270 to double
  %272 = getelementptr i8, ptr @$arguments$5, i16 92
  store double %271, ptr %272, !tbaa !2
  br label %b40

b44:
  %273 = load double, ptr @$float6, !tbaa !2
  %274 = fpround double %273 to double
  %275 = getelementptr i8, ptr @$arguments$5, i16 92
  store double %274, ptr %275, !tbaa !2
  br label %b40

b45:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b46:
  %276 = call double @llvm.exp2.f64(double %235)
  %277 = fpround double %276 to double
  %278 = getelementptr i8, ptr @$arguments$5, i16 92
  store double %277, ptr %278, !tbaa !2
  %279 = getelementptr i8, ptr @$arguments$5, i16 100
  %280 = load i32, ptr %279, !tbaa !2
  %281 = and i32 %280, 1
  %282 = icmp ne i32 %281, 0
  br i1 %282, label %b38, label %b40

b47:
  %283 = getelementptr i8, ptr @$arguments$5, i16 118
  %284 = load double, ptr %283, !tbaa !2
  %285 = call double @llvm.log2.f64(double %284)
  %286 = getelementptr i8, ptr @$arguments$5, i16 126
  %287 = load double, ptr %286, !tbaa !2
  %288 = fmul double %285, %287
  %289 = load double, ptr @$float5, !tbaa !2
  %290 = fcmp oge double %288, %289
  br i1 %290, label %b56, label %b57, !prof !9

b48:
  %291 = getelementptr i8, ptr @$arguments$5, i16 118
  %292 = load double, ptr %291, !tbaa !2
  %293 = load double, ptr @$float4, !tbaa !2
  %294 = fcmp oeq double %292, %293
  br i1 %294, label %b49, label %b51

b49:
  %295 = getelementptr i8, ptr @$arguments$5, i16 126
  %296 = load double, ptr %295, !tbaa !2
  %297 = load double, ptr @$float4, !tbaa !2
  %298 = fcmp ogt double %296, %297
  br i1 %298, label %b58, label %b50

b50:
  %299 = getelementptr i8, ptr @$arguments$5, i16 126
  %300 = load double, ptr %299, !tbaa !2
  %301 = load double, ptr @$float4, !tbaa !2
  %302 = fcmp oeq double %300, %301
  br i1 %302, label %b59, label %b54, !prof !10

b51:
  %303 = getelementptr i8, ptr @$arguments$5, i16 126
  %304 = load double, ptr %303, !tbaa !2
  %305 = call i32 @llvm.lrint.i32.f64(double %304)
  %306 = getelementptr i8, ptr @$arguments$5, i16 142
  store i32 %305, ptr %306, !tbaa !2
  %307 = getelementptr i8, ptr @$arguments$5, i16 142
  %308 = load i32, ptr %307, !tbaa !2
  %309 = getelementptr i8, ptr @$arguments$5, i16 146
  store i32 %308, ptr %309, !tbaa !2
  %310 = getelementptr i8, ptr @$arguments$5, i16 146
  %311 = load i32, ptr %310, !tbaa !2
  %312 = sitofp i32 %311 to double
  %313 = getelementptr i8, ptr @$arguments$5, i16 126
  %314 = load double, ptr %313, !tbaa !2
  %315 = fcmp oeq double %312, %314
  br i1 %315, label %b52, label %b54, !prof !10

b52:
  %316 = getelementptr i8, ptr @$arguments$5, i16 118
  %317 = load double, ptr %316, !tbaa !2
  %318 = fneg double %317
  %319 = call double @llvm.log2.f64(double %318)
  %320 = getelementptr i8, ptr @$arguments$5, i16 126
  %321 = load double, ptr %320, !tbaa !2
  %322 = fmul double %319, %321
  %323 = load double, ptr @$float5, !tbaa !2
  %324 = fcmp oge double %322, %323
  br i1 %324, label %b60, label %b61, !prof !9

b53:
  %325 = getelementptr i8, ptr @$arguments$5, i16 134
  %326 = load double, ptr %325, !tbaa !2
  %327 = fneg double %326
  %328 = fpround double %327 to double
  %329 = getelementptr i8, ptr @$arguments$5, i16 134
  store double %328, ptr %329, !tbaa !2
  br label %b55

b54:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b55:
  %330 = getelementptr i8, ptr @$arguments$5, i16 134
  %331 = load double, ptr %330, !tbaa !2
  %332 = fpround double %331 to double
  %333 = getelementptr i8, ptr @$arguments$5, i16 150
  store double %332, ptr %333, !tbaa !2
  %334 = getelementptr i8, ptr @$arguments$5, i16 150
  %335 = load double, ptr %334, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PER8(double %335)
  ret void

b56:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b57:
  %336 = call double @llvm.exp2.f64(double %288)
  %337 = fpround double %336 to double
  %338 = getelementptr i8, ptr @$arguments$5, i16 134
  store double %337, ptr %338, !tbaa !2
  br label %b55

b58:
  %339 = load double, ptr @$float4, !tbaa !2
  %340 = fpround double %339 to double
  %341 = getelementptr i8, ptr @$arguments$5, i16 134
  store double %340, ptr %341, !tbaa !2
  br label %b55

b59:
  %342 = load double, ptr @$float6, !tbaa !2
  %343 = fpround double %342 to double
  %344 = getelementptr i8, ptr @$arguments$5, i16 134
  store double %343, ptr %344, !tbaa !2
  br label %b55

b60:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b61:
  %345 = call double @llvm.exp2.f64(double %322)
  %346 = fpround double %345 to double
  %347 = getelementptr i8, ptr @$arguments$5, i16 134
  store double %346, ptr %347, !tbaa !2
  %348 = getelementptr i8, ptr @$arguments$5, i16 142
  %349 = load i32, ptr %348, !tbaa !2
  %350 = and i32 %349, 1
  %351 = icmp ne i32 %350, 0
  br i1 %351, label %b53, label %b55
}

declare double @llvm.log2.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i32 @llvm.lrint.i32.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$PER8(double) addrspace(1)

declare double @llvm.exp2.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare float @llvm.log2.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i32 @llvm.lrint.i32.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$PER4(float) addrspace(1)

declare float @llvm.exp2.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
