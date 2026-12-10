target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
declare float @llvm.fmuladd.f32(float,float,float)
declare i16 @llvm.smax.i16(i16, i16)
declare i16 @llvm.smin.i16(i16, i16)
declare void @report(i64)
define i64 @bench_fpbench(i16 signext %0) {
  %2 = alloca [6 x float], align 16
  %3 = alloca [6 x float], align 16
  %4 = alloca [6 x float], align 16
  %5 = alloca [6 x float], align 16
  %6 = getelementptr inbounds nuw i8, ptr %2, i64 4
  store float -8.000000e+00, ptr %6, align 4
  %7 = getelementptr inbounds nuw i8, ptr %3, i64 4
  store float -7.000000e+00, ptr %7, align 4
  %8 = getelementptr inbounds nuw i8, ptr %2, i64 8
  store float -1.000000e+00, ptr %8, align 8
  %9 = getelementptr inbounds nuw i8, ptr %3, i64 8
  store float -2.000000e+00, ptr %9, align 8
  %10 = getelementptr inbounds nuw i8, ptr %2, i64 12
  store float 6.000000e+00, ptr %10, align 4
  %11 = getelementptr inbounds nuw i8, ptr %3, i64 12
  store float 3.000000e+00, ptr %11, align 4
  %12 = getelementptr inbounds nuw i8, ptr %2, i64 16
  store float 1.300000e+01, ptr %12, align 16
  %13 = getelementptr inbounds nuw i8, ptr %3, i64 16
  store float 8.000000e+00, ptr %13, align 16
  %14 = getelementptr inbounds nuw i8, ptr %2, i64 20
  store float 2.000000e+01, ptr %14, align 4
  %15 = getelementptr inbounds nuw i8, ptr %3, i64 20
  store float 1.300000e+01, ptr %15, align 4
  %16 = icmp slt i16 %0, 1
  br i1 %16, label %139, label %17

17:                                               ; preds = %1
  %18 = add nuw i16 %0, 1
  %19 = call i16 @llvm.smax.i16(i16 %18, i16 2)
  %20 = getelementptr inbounds nuw i8, ptr %5, i64 20
  %21 = getelementptr inbounds nuw i8, ptr %4, i64 20
  %22 = getelementptr inbounds nuw i8, ptr %5, i64 16
  %23 = getelementptr inbounds nuw i8, ptr %4, i64 16
  %24 = getelementptr inbounds nuw i8, ptr %5, i64 12
  %25 = getelementptr inbounds nuw i8, ptr %4, i64 12
  %26 = getelementptr inbounds nuw i8, ptr %5, i64 8
  %27 = getelementptr inbounds nuw i8, ptr %4, i64 8
  %28 = getelementptr inbounds nuw i8, ptr %5, i64 4
  %29 = getelementptr inbounds nuw i8, ptr %4, i64 4
  br label %30

30:                                               ; preds = %17, %238
  %31 = phi float [ %91, %238 ], [ 0.000000e+00, %17 ]
  %32 = phi float [ %89, %238 ], [ 0.000000e+00, %17 ]
  %33 = phi float [ %259, %238 ], [ 2.000000e+01, %17 ]
  %34 = phi float [ %257, %238 ], [ 1.300000e+01, %17 ]
  %35 = phi float [ %255, %238 ], [ 6.000000e+00, %17 ]
  %36 = phi float [ %253, %238 ], [ -1.000000e+00, %17 ]
  %37 = phi float [ %251, %238 ], [ -8.000000e+00, %17 ]
  %38 = phi float [ %249, %238 ], [ -1.500000e+01, %17 ]
  %39 = phi float [ %260, %238 ], [ 1.300000e+01, %17 ]
  %40 = phi float [ %258, %238 ], [ 8.000000e+00, %17 ]
  %41 = phi float [ %256, %238 ], [ 3.000000e+00, %17 ]
  %42 = phi float [ %254, %238 ], [ -2.000000e+00, %17 ]
  %43 = phi float [ %252, %238 ], [ -7.000000e+00, %17 ]
  %44 = phi float [ %250, %238 ], [ -1.200000e+01, %17 ]
  %45 = phi i16 [ %261, %238 ], [ 1, %17 ]
  %46 = fsub float %37, %38
  %47 = fsub float %43, %44
  %48 = fmul float %47, %47
  %49 = tail call float @llvm.fmuladd.f32(float %46, float %46, float %48)
  %50 = fadd float %49, 1.000000e+00
  %51 = fdiv float 1.000000e+00, %50
  %52 = tail call float @llvm.fmuladd.f32(float %46, float %51, float 0.000000e+00)
  %53 = tail call float @llvm.fmuladd.f32(float %47, float %51, float 0.000000e+00)
  %54 = fsub float %36, %38
  %55 = fsub float %42, %44
  %56 = fmul float %55, %55
  %57 = tail call float @llvm.fmuladd.f32(float %54, float %54, float %56)
  %58 = fadd float %57, 1.000000e+00
  %59 = fdiv float 1.000000e+00, %58
  %60 = tail call float @llvm.fmuladd.f32(float %54, float %59, float %52)
  %61 = tail call float @llvm.fmuladd.f32(float %55, float %59, float %53)
  %62 = fsub float %35, %38
  %63 = fsub float %41, %44
  %64 = fmul float %63, %63
  %65 = tail call float @llvm.fmuladd.f32(float %62, float %62, float %64)
  %66 = fadd float %65, 1.000000e+00
  %67 = fdiv float 1.000000e+00, %66
  %68 = tail call float @llvm.fmuladd.f32(float %62, float %67, float %60)
  %69 = tail call float @llvm.fmuladd.f32(float %63, float %67, float %61)
  %70 = fsub float %34, %38
  %71 = fsub float %40, %44
  %72 = fmul float %71, %71
  %73 = tail call float @llvm.fmuladd.f32(float %70, float %70, float %72)
  %74 = fadd float %73, 1.000000e+00
  %75 = fdiv float 1.000000e+00, %74
  %76 = tail call float @llvm.fmuladd.f32(float %70, float %75, float %68)
  %77 = tail call float @llvm.fmuladd.f32(float %71, float %75, float %69)
  %78 = fsub float %39, %44
  %79 = fsub float %33, %38
  %80 = fmul float %78, %78
  %81 = tail call float @llvm.fmuladd.f32(float %79, float %79, float %80)
  %82 = fadd float %81, 1.000000e+00
  %83 = fdiv float 1.000000e+00, %82
  %84 = tail call float @llvm.fmuladd.f32(float %78, float %83, float %77)
  %85 = tail call float @llvm.fmuladd.f32(float %79, float %83, float %76)
  %86 = fadd float %85, %32
  %87 = fadd float %84, %31
  %88 = fmul float %86, 6.250000e-02
  %89 = fsub float %86, %88
  %90 = fmul float %87, 6.250000e-02
  %91 = fsub float %87, %90
  br label %141

92:                                               ; preds = %238
  %93 = fmul float %249, 6.400000e+01
  %94 = fptosi float %93 to i64
  %95 = fmul float %250, 6.400000e+01
  %96 = fptosi float %95 to i64
  %97 = mul nsw i64 %96, 7
  %98 = add i64 %97, %94
  %99 = fmul float %251, 6.400000e+01
  %100 = fptosi float %99 to i64
  %101 = shl nsw i64 %100, 1
  %102 = fmul float %252, 6.400000e+01
  %103 = fptosi float %102 to i64
  %104 = shl nsw i64 %103, 3
  %105 = add i64 %101, %98
  %106 = add i64 %105, %104
  %107 = fmul float %253, 6.400000e+01
  %108 = fptosi float %107 to i64
  %109 = mul nsw i64 %108, 3
  %110 = fmul float %254, 6.400000e+01
  %111 = fptosi float %110 to i64
  %112 = mul nsw i64 %111, 9
  %113 = add i64 %109, %106
  %114 = add i64 %113, %112
  %115 = fmul float %255, 6.400000e+01
  %116 = fptosi float %115 to i64
  %117 = shl nsw i64 %116, 2
  %118 = fmul float %256, 6.400000e+01
  %119 = fptosi float %118 to i64
  %120 = mul nsw i64 %119, 10
  %121 = add i64 %117, %114
  %122 = add i64 %121, %120
  %123 = fmul float %257, 6.400000e+01
  %124 = fptosi float %123 to i64
  %125 = mul nsw i64 %124, 5
  %126 = fmul float %258, 6.400000e+01
  %127 = fptosi float %126 to i64
  %128 = mul nsw i64 %127, 11
  %129 = add i64 %125, %122
  %130 = add i64 %129, %128
  %131 = fmul float %259, 6.400000e+01
  %132 = fptosi float %131 to i64
  %133 = mul nsw i64 %132, 6
  %134 = fmul float %260, 6.400000e+01
  %135 = fptosi float %134 to i64
  %136 = mul nsw i64 %135, 12
  %137 = add i64 %133, %130
  %138 = add i64 %137, %136
  br label %139

139:                                              ; preds = %92, %1
  %140 = phi i64 [ %138, %92 ], [ 18624, %1 ]
  ret i64 %140

141:                                              ; preds = %30, %223
  %142 = phi i64 [ 1, %30 ], [ %236, %223 ]
  %143 = getelementptr inbounds nuw [4 x i8], ptr %2, i64 %142
  %144 = getelementptr inbounds nuw [4 x i8], ptr %3, i64 %142
  %145 = load float, ptr %143, align 4
  %146 = fsub float %38, %145
  %147 = load float, ptr %144, align 4
  %148 = fsub float %44, %147
  %149 = fmul float %148, %148
  %150 = tail call float @llvm.fmuladd.f32(float %146, float %146, float %149)
  %151 = fadd float %150, 1.000000e+00
  %152 = fdiv float 1.000000e+00, %151
  %153 = tail call float @llvm.fmuladd.f32(float %146, float %152, float 0.000000e+00)
  %154 = tail call float @llvm.fmuladd.f32(float %148, float %152, float 0.000000e+00)
  %155 = icmp eq i64 %142, 1
  br i1 %155, label %168, label %156

156:                                              ; preds = %141
  %157 = load float, ptr %143, align 4
  %158 = fsub float %37, %157
  %159 = load float, ptr %144, align 4
  %160 = fsub float %43, %159
  %161 = fmul float %160, %160
  %162 = tail call float @llvm.fmuladd.f32(float %158, float %158, float %161)
  %163 = fadd float %162, 1.000000e+00
  %164 = fdiv float 1.000000e+00, %163
  %165 = tail call float @llvm.fmuladd.f32(float %158, float %164, float %153)
  %166 = tail call float @llvm.fmuladd.f32(float %160, float %164, float %154)
  %167 = icmp eq i64 %142, 2
  br i1 %167, label %182, label %168

168:                                              ; preds = %141, %156
  %169 = phi float [ %166, %156 ], [ %154, %141 ]
  %170 = phi float [ %165, %156 ], [ %153, %141 ]
  %171 = load float, ptr %143, align 4
  %172 = fsub float %36, %171
  %173 = load float, ptr %144, align 4
  %174 = fsub float %42, %173
  %175 = fmul float %174, %174
  %176 = tail call float @llvm.fmuladd.f32(float %172, float %172, float %175)
  %177 = fadd float %176, 1.000000e+00
  %178 = fdiv float 1.000000e+00, %177
  %179 = tail call float @llvm.fmuladd.f32(float %172, float %178, float %170)
  %180 = tail call float @llvm.fmuladd.f32(float %174, float %178, float %169)
  %181 = icmp eq i64 %142, 3
  br i1 %181, label %196, label %182

182:                                              ; preds = %156, %168
  %183 = phi float [ %180, %168 ], [ %166, %156 ]
  %184 = phi float [ %179, %168 ], [ %165, %156 ]
  %185 = load float, ptr %143, align 4
  %186 = fsub float %35, %185
  %187 = load float, ptr %144, align 4
  %188 = fsub float %41, %187
  %189 = fmul float %188, %188
  %190 = tail call float @llvm.fmuladd.f32(float %186, float %186, float %189)
  %191 = fadd float %190, 1.000000e+00
  %192 = fdiv float 1.000000e+00, %191
  %193 = tail call float @llvm.fmuladd.f32(float %186, float %192, float %184)
  %194 = tail call float @llvm.fmuladd.f32(float %188, float %192, float %183)
  %195 = icmp eq i64 %142, 4
  br i1 %195, label %210, label %196

196:                                              ; preds = %168, %182
  %197 = phi float [ %194, %182 ], [ %180, %168 ]
  %198 = phi float [ %193, %182 ], [ %179, %168 ]
  %199 = load float, ptr %143, align 4
  %200 = fsub float %34, %199
  %201 = load float, ptr %144, align 4
  %202 = fsub float %40, %201
  %203 = fmul float %202, %202
  %204 = tail call float @llvm.fmuladd.f32(float %200, float %200, float %203)
  %205 = fadd float %204, 1.000000e+00
  %206 = fdiv float 1.000000e+00, %205
  %207 = tail call float @llvm.fmuladd.f32(float %200, float %206, float %198)
  %208 = tail call float @llvm.fmuladd.f32(float %202, float %206, float %197)
  %209 = icmp eq i64 %142, 5
  br i1 %209, label %223, label %210

210:                                              ; preds = %182, %196
  %211 = phi float [ %208, %196 ], [ %194, %182 ]
  %212 = phi float [ %207, %196 ], [ %193, %182 ]
  %213 = load float, ptr %143, align 4
  %214 = fsub float %33, %213
  %215 = load float, ptr %144, align 4
  %216 = fsub float %39, %215
  %217 = fmul float %216, %216
  %218 = tail call float @llvm.fmuladd.f32(float %214, float %214, float %217)
  %219 = fadd float %218, 1.000000e+00
  %220 = fdiv float 1.000000e+00, %219
  %221 = tail call float @llvm.fmuladd.f32(float %214, float %220, float %212)
  %222 = tail call float @llvm.fmuladd.f32(float %216, float %220, float %211)
  br label %223

223:                                              ; preds = %210, %196
  %224 = phi float [ %221, %210 ], [ %207, %196 ]
  %225 = phi float [ %222, %210 ], [ %208, %196 ]
  %226 = getelementptr inbounds nuw [4 x i8], ptr %4, i64 %142
  %227 = load float, ptr %226, align 4
  %228 = fadd float %224, %227
  %229 = getelementptr inbounds nuw [4 x i8], ptr %5, i64 %142
  %230 = load float, ptr %229, align 4
  %231 = fadd float %225, %230
  %232 = fmul float %228, 6.250000e-02
  %233 = fsub float %228, %232
  store float %233, ptr %226, align 4
  %234 = fmul float %231, 6.250000e-02
  %235 = fsub float %231, %234
  store float %235, ptr %229, align 4
  %236 = add nuw nsw i64 %142, 1
  %237 = icmp eq i64 %236, 6
  br i1 %237, label %238, label %141

238:                                              ; preds = %223
  %239 = load float, ptr %20, align 4
  %240 = load float, ptr %21, align 4
  %241 = load float, ptr %22, align 16
  %242 = load float, ptr %23, align 16
  %243 = load float, ptr %24, align 4
  %244 = load float, ptr %25, align 4
  %245 = load float, ptr %26, align 8
  %246 = load float, ptr %27, align 8
  %247 = load float, ptr %28, align 4
  %248 = load float, ptr %29, align 4
  %249 = fadd float %38, %89
  %250 = fadd float %44, %91
  %251 = fadd float %37, %248
  store float %251, ptr %6, align 4
  %252 = fadd float %43, %247
  store float %252, ptr %7, align 4
  %253 = fadd float %36, %246
  store float %253, ptr %8, align 8
  %254 = fadd float %42, %245
  store float %254, ptr %9, align 8
  %255 = fadd float %35, %244
  store float %255, ptr %10, align 4
  %256 = fadd float %41, %243
  store float %256, ptr %11, align 4
  %257 = fadd float %34, %242
  store float %257, ptr %12, align 16
  %258 = fadd float %40, %241
  store float %258, ptr %13, align 16
  %259 = fadd float %33, %240
  store float %259, ptr %14, align 4
  %260 = fadd float %39, %239
  store float %260, ptr %15, align 4
  %261 = add nuw nsw i16 %45, 1
  %262 = icmp eq i16 %261, %19
  br i1 %262, label %92, label %30
}
