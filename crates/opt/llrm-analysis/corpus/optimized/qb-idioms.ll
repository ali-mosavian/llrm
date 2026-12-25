target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"A%" = internal unnamed_addr global [160 x i16] zeroinitializer, align 2
@"B%" = internal unnamed_addr global [160 x i16] zeroinitializer, align 2
@"C%" = internal unnamed_addr global [160 x i16] zeroinitializer, align 2
@"PAL%" = internal unnamed_addr global [64 x i16] zeroinitializer, align 2
@"L&" = internal unnamed_addr global [40 x i32] zeroinitializer, align 4
@"M&" = internal unnamed_addr global [40 x i32] zeroinitializer, align 4
@"N%" = internal global [1 x i16] zeroinitializer, align 2

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn llrm-end-biased {
b1:
  br label %b5

b5:
  %0 = phi i16 [ 0, %b1 ], [ %547, %544 ]
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDI2(ptr addrspace(1) addrspacecast (ptr @"N%" to ptr addrspace(1)))
  br label %1

1:
  %2 = phi i16 [ %16, %1 ], [ 1, %b5 ]
  %3 = phi i16 [ %15, %1 ], [ 2, %b5 ]
  %4 = phi i16 [ %14, %1 ], [ 1000, %b5 ]
  %5 = shl nuw nsw i16 %4, 1
  %6 = getelementptr i8, ptr @"A%", i16 %5
  %7 = getelementptr i8, ptr %6, i16 -2000
  store i16 %4, ptr %7, !tbaa !4
  %8 = shl nuw nsw i16 %4, 1
  %9 = getelementptr i8, ptr @"B%", i16 %8
  %10 = getelementptr i8, ptr %9, i16 -2000
  store i16 %2, ptr %10, !tbaa !4
  %11 = shl nuw nsw i16 %4, 1
  %12 = getelementptr i8, ptr @"C%", i16 %11
  %13 = getelementptr i8, ptr %12, i16 -2000
  store i16 %3, ptr %13, !tbaa !4
  %14 = add nuw nsw i16 %4, 1
  %15 = add nuw nsw i16 %3, 5
  %16 = add nuw nsw i16 %2, 3
  %exitcond32 = icmp eq i16 %14, 1160
  br i1 %exitcond32, label %17, label %1

17:
  %18 = load i16, ptr @"N%", !tbaa !2
  %19 = sdiv i16 %18, 10
  %20 = icmp slt i16 %18, 10
  br i1 %20, label %27, label %21

21:
  br label %22

22:
  %23 = phi ptr [ @"A%", %21 ], [ %26, %22 ]
  %24 = phi i16 [ %19, %21 ], [ %25, %22 ]
  tail call void @llvm.experimental.memset.pattern.p0.i16.i16(ptr align 2 %23, i16 4660, i16 16, i1 false)
  %25 = add i16 %24, -1
  %26 = getelementptr i8, ptr %23, i16 32
  %exitcond31 = icmp eq i16 %25, 0
  br i1 %exitcond31, label %27, label %22

27:
  br label %28

28:
  %29 = phi i32 [ 1, %27 ], [ %39, %28 ]
  %30 = phi i16 [ -320, %27 ], [ %38, %28 ]
  %31 = phi i32 [ %37, %28 ], [ 0, %27 ]
  %32 = getelementptr i8, ptr @"A%", i16 %30
  %33 = getelementptr i8, ptr %32, i16 320
  %34 = load i16, ptr %33, !tbaa !4
  %35 = sext i16 %34 to i32
  %36 = mul nsw i32 %35, %29
  %37 = add i32 %36, %31
  %38 = add nsw i16 %30, 2
  %39 = add nuw nsw i32 %29, 1
  %exitcond30 = icmp eq i16 %38, 0
  br i1 %exitcond30, label %40, label %28

40:
  %41 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %37)
  %42 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %41)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %42)
  tail call void @llvm.memset.p0.i16(ptr align 2 @"PAL%", i8 -1, i16 128, i1 false)
  %43 = load i16, ptr @"N%"
  %44 = tail call i16 @llvm.smin.i16(i16 %43, i16 64)
  %45 = add i16 %44, -1
  %46 = icmp slt i16 %45, 0
  br i1 %46, label %50, label %47

b6:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

47:
  %48 = shl i16 %43, 8
  %49 = or disjoint i16 %48, 52
  tail call void @llvm.experimental.memset.pattern.p0.i16.i16(ptr align 2 @"PAL%", i16 %49, i16 %44, i1 false)
  br label %50

50:
  br label %51

51:
  %52 = phi i32 [ 1, %50 ], [ %62, %51 ]
  %53 = phi i16 [ -128, %50 ], [ %61, %51 ]
  %54 = phi i32 [ %60, %51 ], [ 0, %50 ]
  %55 = getelementptr i8, ptr @"PAL%", i16 %53
  %56 = getelementptr i8, ptr %55, i16 128
  %57 = load i16, ptr %56, !tbaa !4
  %58 = sext i16 %57 to i32
  %59 = mul nsw i32 %58, %52
  %60 = add i32 %59, %54
  %61 = add nsw i16 %53, 2
  %62 = add nuw nsw i32 %52, 1
  %exitcond29 = icmp eq i16 %61, 0
  br i1 %exitcond29, label %63, label %51

63:
  %64 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %60)
  %65 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %64)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %65)
  br label %66

66:
  %67 = phi i16 [ %81, %66 ], [ 1, %63 ]
  %68 = phi i16 [ %80, %66 ], [ 2, %63 ]
  %69 = phi i16 [ %79, %66 ], [ 1000, %63 ]
  %70 = shl nuw nsw i16 %69, 1
  %71 = getelementptr i8, ptr @"A%", i16 %70
  %72 = getelementptr i8, ptr %71, i16 -2000
  store i16 %69, ptr %72, !tbaa !4
  %73 = shl nuw nsw i16 %69, 1
  %74 = getelementptr i8, ptr @"B%", i16 %73
  %75 = getelementptr i8, ptr %74, i16 -2000
  store i16 %67, ptr %75, !tbaa !4
  %76 = shl nuw nsw i16 %69, 1
  %77 = getelementptr i8, ptr @"C%", i16 %76
  %78 = getelementptr i8, ptr %77, i16 -2000
  store i16 %68, ptr %78, !tbaa !4
  %79 = add nuw nsw i16 %69, 1
  %80 = add nuw nsw i16 %68, 5
  %81 = add nuw nsw i16 %67, 3
  %exitcond28 = icmp eq i16 %79, 1160
  br i1 %exitcond28, label %82, label %66

82:
  %83 = load i16, ptr @"N%"
  %84 = add i16 %83, -1
  %85 = icmp slt i16 %84, 0
  br i1 %85, label %88, label %86

86:
  %87 = shl i16 %83, 1
  tail call void @llvm.memcpy.p0.p0.i16(ptr align 2 @"A%", ptr align 2 @"B%", i16 %87, i1 false)
  br label %88

88:
  br label %89

89:
  %90 = phi i32 [ 1, %88 ], [ %100, %89 ]
  %91 = phi i16 [ -320, %88 ], [ %99, %89 ]
  %92 = phi i32 [ %98, %89 ], [ 0, %88 ]
  %93 = getelementptr i8, ptr @"A%", i16 %91
  %94 = getelementptr i8, ptr %93, i16 320
  %95 = load i16, ptr %94, !tbaa !4
  %96 = sext i16 %95 to i32
  %97 = mul nsw i32 %96, %90
  %98 = add i32 %97, %92
  %99 = add nsw i16 %91, 2
  %100 = add nuw nsw i32 %90, 1
  %exitcond27 = icmp eq i16 %99, 0
  br i1 %exitcond27, label %101, label %89

101:
  %102 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %98)
  %103 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %102)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %103)
  br label %104

104:
  %105 = phi i16 [ %119, %104 ], [ 1, %101 ]
  %106 = phi i16 [ %118, %104 ], [ 2, %101 ]
  %107 = phi i16 [ %117, %104 ], [ 1000, %101 ]
  %108 = shl nuw nsw i16 %107, 1
  %109 = getelementptr i8, ptr @"A%", i16 %108
  %110 = getelementptr i8, ptr %109, i16 -2000
  store i16 %107, ptr %110, !tbaa !4
  %111 = shl nuw nsw i16 %107, 1
  %112 = getelementptr i8, ptr @"B%", i16 %111
  %113 = getelementptr i8, ptr %112, i16 -2000
  store i16 %105, ptr %113, !tbaa !4
  %114 = shl nuw nsw i16 %107, 1
  %115 = getelementptr i8, ptr @"C%", i16 %114
  %116 = getelementptr i8, ptr %115, i16 -2000
  store i16 %106, ptr %116, !tbaa !4
  %117 = add nuw nsw i16 %107, 1
  %118 = add nuw nsw i16 %106, 5
  %119 = add nuw nsw i16 %105, 3
  %exitcond26 = icmp eq i16 %117, 1160
  br i1 %exitcond26, label %120, label %104

120:
  %121 = load i16, ptr @"N%"
  %122 = add i16 %121, -1
  %123 = icmp slt i16 %122, 0
  br i1 %123, label %131, label %124

124:
  br label %125

125:
  %126 = phi i16 [ %130, %125 ], [ 0, %124 ]
  %127 = getelementptr [2 x i8], ptr @"A%", i16 %126
  %128 = getelementptr i8, ptr %127, i16 32
  %129 = load i16, ptr %128, !tbaa !4
  store i16 %129, ptr %127, !tbaa !4
  %130 = add nuw i16 %126, 1
  %exitcond25 = icmp eq i16 %130, %121
  br i1 %exitcond25, label %131, label %125

131:
  br label %132

132:
  %133 = phi i32 [ 1, %131 ], [ %143, %132 ]
  %134 = phi i16 [ -320, %131 ], [ %142, %132 ]
  %135 = phi i32 [ %141, %132 ], [ 0, %131 ]
  %136 = getelementptr i8, ptr @"A%", i16 %134
  %137 = getelementptr i8, ptr %136, i16 320
  %138 = load i16, ptr %137, !tbaa !4
  %139 = sext i16 %138 to i32
  %140 = mul nsw i32 %139, %133
  %141 = add i32 %140, %135
  %142 = add nsw i16 %134, 2
  %143 = add nuw nsw i32 %133, 1
  %exitcond24 = icmp eq i16 %142, 0
  br i1 %exitcond24, label %144, label %132

144:
  %145 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %141)
  %146 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %145)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %146)
  br label %147

147:
  %148 = phi i16 [ %162, %147 ], [ 1, %144 ]
  %149 = phi i16 [ %161, %147 ], [ 2, %144 ]
  %150 = phi i16 [ %160, %147 ], [ 1000, %144 ]
  %151 = shl nuw nsw i16 %150, 1
  %152 = getelementptr i8, ptr @"A%", i16 %151
  %153 = getelementptr i8, ptr %152, i16 -2000
  store i16 %150, ptr %153, !tbaa !4
  %154 = shl nuw nsw i16 %150, 1
  %155 = getelementptr i8, ptr @"B%", i16 %154
  %156 = getelementptr i8, ptr %155, i16 -2000
  store i16 %148, ptr %156, !tbaa !4
  %157 = shl nuw nsw i16 %150, 1
  %158 = getelementptr i8, ptr @"C%", i16 %157
  %159 = getelementptr i8, ptr %158, i16 -2000
  store i16 %149, ptr %159, !tbaa !4
  %160 = add nuw nsw i16 %150, 1
  %161 = add nuw nsw i16 %149, 5
  %162 = add nuw nsw i16 %148, 3
  %exitcond23 = icmp eq i16 %160, 1160
  br i1 %exitcond23, label %163, label %147

163:
  %164 = load i16, ptr @"N%"
  %165 = add i16 %164, -1
  %166 = icmp sgt i16 %165, -1
  br i1 %166, label %167, label %176

167:
  br label %168

168:
  %169 = phi i16 [ %math, %168 ], [ %165, %167 ]
  %170 = phi i16 [ %169, %168 ], [ %164, %167 ]
  %171 = getelementptr inbounds nuw [2 x i8], ptr @"A%", i16 %169
  %172 = load i16, ptr %171, !tbaa !4
  %173 = getelementptr [2 x i8], ptr @"A%", i16 %170
  %174 = getelementptr i8, ptr %173, i16 30
  store i16 %172, ptr %174, !tbaa !4
  %175 = call { i16, i1 } @llvm.usub.with.overflow.i16(i16 %169, i16 1)
  %math = extractvalue { i16, i1 } %175, 0
  %ov = extractvalue { i16, i1 } %175, 1
  br i1 %ov, label %176, label %168

176:
  br label %177

177:
  %178 = phi i32 [ 1, %176 ], [ %188, %177 ]
  %179 = phi i16 [ -320, %176 ], [ %187, %177 ]
  %180 = phi i32 [ %186, %177 ], [ 0, %176 ]
  %181 = getelementptr i8, ptr @"A%", i16 %179
  %182 = getelementptr i8, ptr %181, i16 320
  %183 = load i16, ptr %182, !tbaa !4
  %184 = sext i16 %183 to i32
  %185 = mul nsw i32 %184, %178
  %186 = add i32 %185, %180
  %187 = add nsw i16 %179, 2
  %188 = add nuw nsw i32 %178, 1
  %exitcond22 = icmp eq i16 %187, 0
  br i1 %exitcond22, label %189, label %177

189:
  %190 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %186)
  %191 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %190)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %191)
  br label %192

192:
  %193 = phi i16 [ %207, %192 ], [ 1, %189 ]
  %194 = phi i16 [ %206, %192 ], [ 2, %189 ]
  %195 = phi i16 [ %205, %192 ], [ 1000, %189 ]
  %196 = shl nuw nsw i16 %195, 1
  %197 = getelementptr i8, ptr @"A%", i16 %196
  %198 = getelementptr i8, ptr %197, i16 -2000
  store i16 %195, ptr %198, !tbaa !4
  %199 = shl nuw nsw i16 %195, 1
  %200 = getelementptr i8, ptr @"B%", i16 %199
  %201 = getelementptr i8, ptr %200, i16 -2000
  store i16 %193, ptr %201, !tbaa !4
  %202 = shl nuw nsw i16 %195, 1
  %203 = getelementptr i8, ptr @"C%", i16 %202
  %204 = getelementptr i8, ptr %203, i16 -2000
  store i16 %194, ptr %204, !tbaa !4
  %205 = add nuw nsw i16 %195, 1
  %206 = add nuw nsw i16 %194, 5
  %207 = add nuw nsw i16 %193, 3
  %exitcond21 = icmp eq i16 %205, 1160
  br i1 %exitcond21, label %208, label %192

208:
  %209 = load i16, ptr @"N%"
  %210 = add i16 %209, -1
  %211 = icmp slt i16 %210, 0
  br i1 %211, label %214, label %212

212:
  %213 = load i16, ptr @"A%", !tbaa !4
  tail call void @llvm.experimental.memset.pattern.p0.i16.i16(ptr align 2 getelementptr inbounds nuw (i8, ptr @"A%", i16 2), i16 %213, i16 %209, i1 false)
  br label %214

214:
  br label %215

215:
  %216 = phi i32 [ 1, %214 ], [ %226, %215 ]
  %217 = phi i16 [ -320, %214 ], [ %225, %215 ]
  %218 = phi i32 [ %224, %215 ], [ 0, %214 ]
  %219 = getelementptr i8, ptr @"A%", i16 %217
  %220 = getelementptr i8, ptr %219, i16 320
  %221 = load i16, ptr %220, !tbaa !4
  %222 = sext i16 %221 to i32
  %223 = mul nsw i32 %222, %216
  %224 = add i32 %223, %218
  %225 = add nsw i16 %217, 2
  %226 = add nuw nsw i32 %216, 1
  %exitcond20 = icmp eq i16 %225, 0
  br i1 %exitcond20, label %227, label %215

227:
  %228 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %224)
  %229 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %228)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %229)
  br label %230

230:
  %231 = phi i16 [ %245, %230 ], [ 1, %227 ]
  %232 = phi i16 [ %244, %230 ], [ 2, %227 ]
  %233 = phi i16 [ %243, %230 ], [ 1000, %227 ]
  %234 = shl nuw nsw i16 %233, 1
  %235 = getelementptr i8, ptr @"A%", i16 %234
  %236 = getelementptr i8, ptr %235, i16 -2000
  store i16 %233, ptr %236, !tbaa !4
  %237 = shl nuw nsw i16 %233, 1
  %238 = getelementptr i8, ptr @"B%", i16 %237
  %239 = getelementptr i8, ptr %238, i16 -2000
  store i16 %231, ptr %239, !tbaa !4
  %240 = shl nuw nsw i16 %233, 1
  %241 = getelementptr i8, ptr @"C%", i16 %240
  %242 = getelementptr i8, ptr %241, i16 -2000
  store i16 %232, ptr %242, !tbaa !4
  %243 = add nuw nsw i16 %233, 1
  %244 = add nuw nsw i16 %232, 5
  %245 = add nuw nsw i16 %231, 3
  %exitcond19 = icmp eq i16 %243, 1160
  br i1 %exitcond19, label %246, label %230

246:
  %247 = load i16, ptr @"N%"
  %248 = add i16 %247, -1
  %249 = icmp slt i16 %248, 0
  br i1 %249, label %260, label %250

250:
  br label %251

251:
  %252 = phi i16 [ 0, %250 ], [ %259, %251 ]
  %253 = phi i16 [ %247, %250 ], [ %258, %251 ]
  %254 = getelementptr i8, ptr @"B%", i16 %252
  %255 = load i16, ptr %254, !tbaa !4
  %256 = add i16 %255, 1
  %257 = getelementptr i8, ptr @"A%", i16 %252
  store i16 %256, ptr %257, !tbaa !4
  %258 = add i16 %253, -1
  %259 = add nuw i16 %252, 2
  %exitcond18 = icmp eq i16 %258, 0
  br i1 %exitcond18, label %260, label %251

260:
  br label %261

261:
  %262 = phi i32 [ 1, %260 ], [ %272, %261 ]
  %263 = phi i16 [ -320, %260 ], [ %271, %261 ]
  %264 = phi i32 [ %270, %261 ], [ 0, %260 ]
  %265 = getelementptr i8, ptr @"A%", i16 %263
  %266 = getelementptr i8, ptr %265, i16 320
  %267 = load i16, ptr %266, !tbaa !4
  %268 = sext i16 %267 to i32
  %269 = mul nsw i32 %268, %262
  %270 = add i32 %269, %264
  %271 = add nsw i16 %263, 2
  %272 = add nuw nsw i32 %262, 1
  %exitcond17 = icmp eq i16 %271, 0
  br i1 %exitcond17, label %273, label %261

273:
  %274 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %270)
  %275 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %274)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %275)
  br label %276

276:
  %277 = phi i16 [ %291, %276 ], [ 1, %273 ]
  %278 = phi i16 [ %290, %276 ], [ 2, %273 ]
  %279 = phi i16 [ %289, %276 ], [ 1000, %273 ]
  %280 = shl nuw nsw i16 %279, 1
  %281 = getelementptr i8, ptr @"A%", i16 %280
  %282 = getelementptr i8, ptr %281, i16 -2000
  store i16 %279, ptr %282, !tbaa !4
  %283 = shl nuw nsw i16 %279, 1
  %284 = getelementptr i8, ptr @"B%", i16 %283
  %285 = getelementptr i8, ptr %284, i16 -2000
  store i16 %277, ptr %285, !tbaa !4
  %286 = shl nuw nsw i16 %279, 1
  %287 = getelementptr i8, ptr @"C%", i16 %286
  %288 = getelementptr i8, ptr %287, i16 -2000
  store i16 %278, ptr %288, !tbaa !4
  %289 = add nuw nsw i16 %279, 1
  %290 = add nuw nsw i16 %278, 5
  %291 = add nuw nsw i16 %277, 3
  %exitcond16 = icmp eq i16 %289, 1160
  br i1 %exitcond16, label %292, label %276

292:
  %293 = load i16, ptr @"N%"
  %294 = add i16 %293, -1
  %295 = icmp slt i16 %294, 0
  br i1 %295, label %306, label %296

296:
  br label %297

297:
  %298 = phi i16 [ 0, %296 ], [ %305, %297 ]
  %299 = phi i16 [ %293, %296 ], [ %304, %297 ]
  %300 = getelementptr i8, ptr @"B%", i16 %298
  %301 = load i16, ptr %300, !tbaa !4
  %302 = getelementptr i8, ptr @"A%", i16 %298
  store i16 %301, ptr %302, !tbaa !4
  %303 = getelementptr i8, ptr @"C%", i16 %298
  store i16 0, ptr %303, !tbaa !4
  %304 = add i16 %299, -1
  %305 = add nuw i16 %298, 2
  %exitcond15 = icmp eq i16 %304, 0
  br i1 %exitcond15, label %306, label %297

306:
  br label %307

307:
  %308 = phi i32 [ 1, %306 ], [ %318, %307 ]
  %309 = phi i16 [ -320, %306 ], [ %317, %307 ]
  %310 = phi i32 [ %316, %307 ], [ 0, %306 ]
  %311 = getelementptr i8, ptr @"A%", i16 %309
  %312 = getelementptr i8, ptr %311, i16 320
  %313 = load i16, ptr %312, !tbaa !4
  %314 = sext i16 %313 to i32
  %315 = mul nsw i32 %314, %308
  %316 = add i32 %315, %310
  %317 = add nsw i16 %309, 2
  %318 = add nuw nsw i32 %308, 1
  %exitcond14 = icmp eq i16 %317, 0
  br i1 %exitcond14, label %319, label %307

319:
  br label %320

320:
  %321 = phi i32 [ 1, %319 ], [ %331, %320 ]
  %322 = phi i16 [ -320, %319 ], [ %330, %320 ]
  %323 = phi i32 [ %329, %320 ], [ 0, %319 ]
  %324 = getelementptr i8, ptr @"C%", i16 %322
  %325 = getelementptr i8, ptr %324, i16 320
  %326 = load i16, ptr %325, !tbaa !4
  %327 = sext i16 %326 to i32
  %328 = mul nsw i32 %327, %321
  %329 = add i32 %328, %323
  %330 = add nsw i16 %322, 2
  %331 = add nuw nsw i32 %321, 1
  %exitcond13 = icmp eq i16 %330, 0
  br i1 %exitcond13, label %332, label %320

332:
  %333 = add i32 %329, %316
  %334 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %333)
  %335 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %334)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %335)
  br label %336

336:
  %337 = phi i16 [ %351, %336 ], [ 1, %332 ]
  %338 = phi i16 [ %350, %336 ], [ 2, %332 ]
  %339 = phi i16 [ %349, %336 ], [ 1000, %332 ]
  %340 = shl nuw nsw i16 %339, 1
  %341 = getelementptr i8, ptr @"A%", i16 %340
  %342 = getelementptr i8, ptr %341, i16 -2000
  store i16 %339, ptr %342, !tbaa !4
  %343 = shl nuw nsw i16 %339, 1
  %344 = getelementptr i8, ptr @"B%", i16 %343
  %345 = getelementptr i8, ptr %344, i16 -2000
  store i16 %337, ptr %345, !tbaa !4
  %346 = shl nuw nsw i16 %339, 1
  %347 = getelementptr i8, ptr @"C%", i16 %346
  %348 = getelementptr i8, ptr %347, i16 -2000
  store i16 %338, ptr %348, !tbaa !4
  %349 = add nuw nsw i16 %339, 1
  %350 = add nuw nsw i16 %338, 5
  %351 = add nuw nsw i16 %337, 3
  %exitcond12 = icmp eq i16 %349, 1160
  br i1 %exitcond12, label %352, label %336

352:
  %353 = load i16, ptr @"N%"
  %354 = lshr i16 %353, 1
  %355 = icmp sgt i16 %353, 1
  br i1 %355, label %356, label %367

356:
  %357 = mul i16 %354, -4
  %358 = shl i16 %354, 2
  br label %359

359:
  %360 = phi ptr [ @"B%", %356 ], [ %366, %359 ]
  %361 = phi i16 [ %357, %356 ], [ %365, %359 ]
  %362 = load i16, ptr %360, !tbaa !4
  %363 = getelementptr i8, ptr @"A%", i16 %358
  %364 = getelementptr i8, ptr %363, i16 %361
  store i16 %362, ptr %364, !tbaa !4
  %365 = add i16 %361, 4
  %366 = getelementptr i8, ptr %360, i16 2
  %exitcond10 = icmp eq i16 %365, 0
  br i1 %exitcond10, label %367, label %359

367:
  br label %368

368:
  %369 = phi i32 [ 1, %367 ], [ %379, %368 ]
  %370 = phi i16 [ -320, %367 ], [ %378, %368 ]
  %371 = phi i32 [ %377, %368 ], [ 0, %367 ]
  %372 = getelementptr i8, ptr @"A%", i16 %370
  %373 = getelementptr i8, ptr %372, i16 320
  %374 = load i16, ptr %373, !tbaa !4
  %375 = sext i16 %374 to i32
  %376 = mul nsw i32 %375, %369
  %377 = add i32 %376, %371
  %378 = add nsw i16 %370, 2
  %379 = add nuw nsw i32 %369, 1
  %exitcond9 = icmp eq i16 %378, 0
  br i1 %exitcond9, label %380, label %368

380:
  %381 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %377)
  %382 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %381)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %382)
  br label %383

383:
  %384 = phi i16 [ %398, %383 ], [ 1, %380 ]
  %385 = phi i16 [ %397, %383 ], [ 2, %380 ]
  %386 = phi i16 [ %396, %383 ], [ 1000, %380 ]
  %387 = shl nuw nsw i16 %386, 1
  %388 = getelementptr i8, ptr @"A%", i16 %387
  %389 = getelementptr i8, ptr %388, i16 -2000
  store i16 %386, ptr %389, !tbaa !4
  %390 = shl nuw nsw i16 %386, 1
  %391 = getelementptr i8, ptr @"B%", i16 %390
  %392 = getelementptr i8, ptr %391, i16 -2000
  store i16 %384, ptr %392, !tbaa !4
  %393 = shl nuw nsw i16 %386, 1
  %394 = getelementptr i8, ptr @"C%", i16 %393
  %395 = getelementptr i8, ptr %394, i16 -2000
  store i16 %385, ptr %395, !tbaa !4
  %396 = add nuw nsw i16 %386, 1
  %397 = add nuw nsw i16 %385, 5
  %398 = add nuw nsw i16 %384, 3
  %exitcond8 = icmp eq i16 %396, 1160
  br i1 %exitcond8, label %399, label %383

399:
  %400 = load i16, ptr @"N%"
  %401 = add i16 %400, -1
  %402 = icmp slt i16 %401, 0
  br i1 %402, label %411, label %403

403:
  br label %404

404:
  %405 = phi i16 [ 0, %403 ], [ %410, %404 ]
  %406 = phi i16 [ %400, %403 ], [ %409, %404 ]
  %407 = getelementptr i8, ptr @"B%", i16 %405
  store i16 0, ptr %407, !tbaa !4
  %408 = getelementptr i8, ptr @"A%", i16 %405
  store i16 0, ptr %408, !tbaa !4
  %409 = add i16 %406, -1
  %410 = add nuw i16 %405, 2
  %exitcond7 = icmp eq i16 %409, 0
  br i1 %exitcond7, label %411, label %404

411:
  br label %412

412:
  %413 = phi i32 [ 1, %411 ], [ %423, %412 ]
  %414 = phi i16 [ -320, %411 ], [ %422, %412 ]
  %415 = phi i32 [ %421, %412 ], [ 0, %411 ]
  %416 = getelementptr i8, ptr @"A%", i16 %414
  %417 = getelementptr i8, ptr %416, i16 320
  %418 = load i16, ptr %417, !tbaa !4
  %419 = sext i16 %418 to i32
  %420 = mul nsw i32 %419, %413
  %421 = add i32 %420, %415
  %422 = add nsw i16 %414, 2
  %423 = add nuw nsw i32 %413, 1
  %exitcond6 = icmp eq i16 %422, 0
  br i1 %exitcond6, label %424, label %412

424:
  br label %425

425:
  %426 = phi i32 [ 1, %424 ], [ %436, %425 ]
  %427 = phi i16 [ -320, %424 ], [ %435, %425 ]
  %428 = phi i32 [ %434, %425 ], [ 0, %424 ]
  %429 = getelementptr i8, ptr @"B%", i16 %427
  %430 = getelementptr i8, ptr %429, i16 320
  %431 = load i16, ptr %430, !tbaa !4
  %432 = sext i16 %431 to i32
  %433 = mul nsw i32 %432, %426
  %434 = add i32 %433, %428
  %435 = add nsw i16 %427, 2
  %436 = add nuw nsw i32 %426, 1
  %exitcond5 = icmp eq i16 %435, 0
  br i1 %exitcond5, label %437, label %425

437:
  %438 = add i32 %434, %421
  %439 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %438)
  %440 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %439)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %440)
  br label %441

441:
  %442 = phi i16 [ %456, %441 ], [ 1, %437 ]
  %443 = phi i16 [ %455, %441 ], [ 2, %437 ]
  %444 = phi i16 [ %454, %441 ], [ 1000, %437 ]
  %445 = shl nuw nsw i16 %444, 1
  %446 = getelementptr i8, ptr @"A%", i16 %445
  %447 = getelementptr i8, ptr %446, i16 -2000
  store i16 %444, ptr %447, !tbaa !4
  %448 = shl nuw nsw i16 %444, 1
  %449 = getelementptr i8, ptr @"B%", i16 %448
  %450 = getelementptr i8, ptr %449, i16 -2000
  store i16 %442, ptr %450, !tbaa !4
  %451 = shl nuw nsw i16 %444, 1
  %452 = getelementptr i8, ptr @"C%", i16 %451
  %453 = getelementptr i8, ptr %452, i16 -2000
  store i16 %443, ptr %453, !tbaa !4
  %454 = add nuw nsw i16 %444, 1
  %455 = add nuw nsw i16 %443, 5
  %456 = add nuw nsw i16 %442, 3
  %exitcond4 = icmp eq i16 %454, 1160
  br i1 %exitcond4, label %457, label %441

457:
  %458 = load i16, ptr @"N%", !tbaa !2
  %459 = sdiv i16 %458, 10
  %460 = icmp slt i16 %458, 10
  br i1 %460, label %478, label %461

461:
  br label %462

462:
  %463 = phi ptr [ @"B%", %461 ], [ %477, %474 ]
  %464 = phi ptr [ @"A%", %461 ], [ %476, %474 ]
  %465 = phi i16 [ %475, %474 ], [ 0, %461 ]
  br label %466

466:
  %467 = phi i16 [ %473, %466 ], [ 0, %462 ]
  %468 = phi i16 [ %472, %466 ], [ %459, %462 ]
  %469 = getelementptr i8, ptr %463, i16 %467
  %470 = load i16, ptr %469, !tbaa !4
  %471 = getelementptr i8, ptr %464, i16 %467
  store i16 %470, ptr %471, !tbaa !4
  %472 = add i16 %468, -1
  %473 = add i16 %467, 2
  %exitcond3 = icmp eq i16 %472, 0
  br i1 %exitcond3, label %474, label %466

474:
  %475 = add nuw nsw i16 %465, 1
  %476 = getelementptr i8, ptr %464, i16 32
  %477 = getelementptr i8, ptr %463, i16 40
  %exitcond11 = icmp eq i16 %475, 4
  br i1 %exitcond11, label %478, label %462

478:
  br label %479

479:
  %480 = phi i32 [ 1, %478 ], [ %490, %479 ]
  %481 = phi i16 [ -320, %478 ], [ %489, %479 ]
  %482 = phi i32 [ %488, %479 ], [ 0, %478 ]
  %483 = getelementptr i8, ptr @"A%", i16 %481
  %484 = getelementptr i8, ptr %483, i16 320
  %485 = load i16, ptr %484, !tbaa !4
  %486 = sext i16 %485 to i32
  %487 = mul nsw i32 %486, %480
  %488 = add i32 %487, %482
  %489 = add nsw i16 %481, 2
  %490 = add nuw nsw i32 %480, 1
  %exitcond2 = icmp eq i16 %489, 0
  br i1 %exitcond2, label %491, label %479

491:
  %492 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %488)
  %493 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %492)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %493)
  br label %b15

b15:
  %494 = phi i32 [ %503, %b15 ], [ 4096, %491 ]
  %495 = phi i32 [ %502, %b15 ], [ 8192, %491 ]
  %496 = phi i16 [ %501, %b15 ], [ -160, %491 ]
  %497 = getelementptr i8, ptr @"L&", i16 %496
  %498 = getelementptr i8, ptr %497, i16 160
  store i32 %494, ptr %498, align 4, !tbaa !4
  %499 = getelementptr i8, ptr @"M&", i16 %496
  %500 = getelementptr i8, ptr %499, i16 160
  store i32 %495, ptr %500, align 4, !tbaa !4
  %501 = add nsw i16 %496, 4
  %502 = add nuw nsw i32 %495, 3
  %503 = add nuw nsw i32 %494, 1
  %exitcond33 = icmp eq i16 %501, 0
  br i1 %exitcond33, label %b16, label %b15

b16:
  %504 = load i16, ptr @"N%"
  %505 = tail call i16 @llvm.smin.i16(i16 %504, i16 40)
  %506 = add i16 %505, -1
  %507 = icmp slt i16 %506, 0
  br i1 %507, label %510, label %508

508:
  %509 = shl i16 %505, 2
  tail call void @llvm.memcpy.p0.p0.i16(ptr align 4 @"L&", ptr align 4 @"M&", i16 %509, i1 false)
  br label %510

510:
  br label %511

511:
  %512 = phi i32 [ 1, %510 ], [ %521, %511 ]
  %513 = phi i16 [ -160, %510 ], [ %520, %511 ]
  %514 = phi i32 [ %519, %511 ], [ 0, %510 ]
  %515 = getelementptr i8, ptr @"L&", i16 %513
  %516 = getelementptr i8, ptr %515, i16 160
  %517 = load i32, ptr %516, align 4, !tbaa !4
  %518 = mul i32 %517, %512
  %519 = add i32 %518, %514
  %520 = add nsw i16 %513, 4
  %521 = add nuw nsw i32 %512, 1
  %exitcond1 = icmp eq i16 %520, 0
  br i1 %exitcond1, label %522, label %511

522:
  %523 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %519)
  %524 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %523)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %524)
  tail call void @llvm.memset.p0.i16(ptr align 4 @"L&", i8 -1, i16 160, i1 false)
  %525 = load i16, ptr @"N%"
  %526 = tail call i16 @llvm.smin.i16(i16 %525, i16 40)
  %527 = add i16 %526, -1
  %528 = icmp slt i16 %527, 0
  br i1 %528, label %532, label %529

529:
  %530 = sext i16 %525 to i32
  %531 = add nsw i32 %530, 1193046
  tail call void @llvm.experimental.memset.pattern.p0.i32.i16(ptr align 2 @"L&", i32 %531, i16 %526, i1 false)
  br label %532

532:
  br label %533

533:
  %534 = phi i32 [ 1, %532 ], [ %543, %533 ]
  %535 = phi i16 [ -160, %532 ], [ %542, %533 ]
  %536 = phi i32 [ %541, %533 ], [ 0, %532 ]
  %537 = getelementptr i8, ptr @"L&", i16 %535
  %538 = getelementptr i8, ptr %537, i16 160
  %539 = load i32, ptr %538, align 4, !tbaa !4
  %540 = mul i32 %539, %534
  %541 = add i32 %540, %536
  %542 = add nsw i16 %535, 4
  %543 = add nuw nsw i32 %534, 1
  %exitcond = icmp eq i16 %542, 0
  br i1 %exitcond, label %544, label %533

544:
  %545 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %541)
  %546 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %545)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %546)
  %547 = add nuw nsw i16 %0, 1
  %exitcond34 = icmp eq i16 %547, 6
  br i1 %exitcond34, label %b6, label %b5, !prof !12
}

define cc 1000 i16 @LIM(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %1) addrspace(1) mustprogress "llrm-fp-eval"="x87-extended" memory(argmem: read) willreturn nounwind nofree nosync norecurse {
b1:
  %2 = load i16, ptr %0
  %3 = load i16, ptr %1
  %4 = tail call i16 @llvm.smin.i16(i16 %2, i16 %3)
  ret i16 %4
}

define cc 1000 void @INIT() addrspace(1) "llrm-fp-eval"="x87-extended" memory(write, argmem: none, inaccessiblemem: none) nounwind nofree nosync norecurse {
b1:
  br label %b5

b5:
  %0 = phi i16 [ %14, %b5 ], [ 1, %b1 ]
  %1 = phi i16 [ %13, %b5 ], [ 2, %b1 ]
  %2 = phi i16 [ %12, %b5 ], [ 1000, %b1 ]
  %3 = shl nuw nsw i16 %2, 1
  %4 = getelementptr i8, ptr @"A%", i16 %3
  %5 = getelementptr i8, ptr %4, i16 -2000
  store i16 %2, ptr %5, !tbaa !4
  %6 = shl nuw nsw i16 %2, 1
  %7 = getelementptr i8, ptr @"B%", i16 %6
  %8 = getelementptr i8, ptr %7, i16 -2000
  store i16 %0, ptr %8, !tbaa !4
  %9 = shl nuw nsw i16 %2, 1
  %10 = getelementptr i8, ptr @"C%", i16 %9
  %11 = getelementptr i8, ptr %10, i16 -2000
  store i16 %1, ptr %11, !tbaa !4
  %12 = add nuw nsw i16 %2, 1
  %13 = add nuw nsw i16 %1, 5
  %14 = add nuw nsw i16 %0, 3
  %exitcond = icmp eq i16 %12, 1160
  br i1 %exitcond, label %b6, label %b5

b6:
  ret void
}

define cc 1000 i32 @"SUMA&"() addrspace(1) "llrm-fp-eval"="x87-extended" memory(read, argmem: none, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  br label %b5

b5:
  %0 = phi i32 [ %10, %b5 ], [ 1, %b1 ]
  %1 = phi i16 [ %9, %b5 ], [ -320, %b1 ]
  %2 = phi i32 [ 0, %b1 ], [ %8, %b5 ]
  %3 = getelementptr i8, ptr @"A%", i16 %1
  %4 = getelementptr i8, ptr %3, i16 320
  %5 = load i16, ptr %4, !tbaa !4
  %6 = sext i16 %5 to i32
  %7 = mul nsw i32 %6, %0
  %8 = add i32 %7, %2
  %9 = add nsw i16 %1, 2
  %10 = add nuw nsw i32 %0, 1
  %exitcond = icmp eq i16 %9, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  ret i32 %8
}

define cc 1000 i32 @"SUMB&"() addrspace(1) "llrm-fp-eval"="x87-extended" memory(read, argmem: none, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  br label %b5

b5:
  %0 = phi i32 [ %10, %b5 ], [ 1, %b1 ]
  %1 = phi i16 [ %9, %b5 ], [ -320, %b1 ]
  %2 = phi i32 [ 0, %b1 ], [ %8, %b5 ]
  %3 = getelementptr i8, ptr @"B%", i16 %1
  %4 = getelementptr i8, ptr %3, i16 320
  %5 = load i16, ptr %4, !tbaa !4
  %6 = sext i16 %5 to i32
  %7 = mul nsw i32 %6, %0
  %8 = add i32 %7, %2
  %9 = add nsw i16 %1, 2
  %10 = add nuw nsw i32 %0, 1
  %exitcond = icmp eq i16 %9, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  ret i32 %8
}

define cc 1000 i32 @"SUMC&"() addrspace(1) "llrm-fp-eval"="x87-extended" memory(read, argmem: none, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  br label %b5

b5:
  %0 = phi i32 [ %10, %b5 ], [ 1, %b1 ]
  %1 = phi i16 [ %9, %b5 ], [ -320, %b1 ]
  %2 = phi i32 [ 0, %b1 ], [ %8, %b5 ]
  %3 = getelementptr i8, ptr @"C%", i16 %1
  %4 = getelementptr i8, ptr %3, i16 320
  %5 = load i16, ptr %4, !tbaa !4
  %6 = sext i16 %5 to i32
  %7 = mul nsw i32 %6, %0
  %8 = add i32 %7, %2
  %9 = add nsw i16 %1, 2
  %10 = add nuw nsw i32 %0, 1
  %exitcond = icmp eq i16 %9, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  ret i32 %8
}

define cc 1000 i32 @"SUMPAL&"() addrspace(1) "llrm-fp-eval"="x87-extended" memory(read, argmem: none, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  br label %b5

b5:
  %0 = phi i32 [ %10, %b5 ], [ 1, %b1 ]
  %1 = phi i16 [ %9, %b5 ], [ -128, %b1 ]
  %2 = phi i32 [ 0, %b1 ], [ %8, %b5 ]
  %3 = getelementptr i8, ptr @"PAL%", i16 %1
  %4 = getelementptr i8, ptr %3, i16 128
  %5 = load i16, ptr %4, !tbaa !4
  %6 = sext i16 %5 to i32
  %7 = mul nsw i32 %6, %0
  %8 = add i32 %7, %2
  %9 = add nsw i16 %1, 2
  %10 = add nuw nsw i32 %0, 1
  %exitcond = icmp eq i16 %9, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  ret i32 %8
}

define cc 1000 i32 @"SUML&"() addrspace(1) "llrm-fp-eval"="x87-extended" memory(read, argmem: none, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  br label %b5

b5:
  %0 = phi i32 [ %9, %b5 ], [ 1, %b1 ]
  %1 = phi i16 [ %8, %b5 ], [ -160, %b1 ]
  %2 = phi i32 [ 0, %b1 ], [ %7, %b5 ]
  %3 = getelementptr i8, ptr @"L&", i16 %1
  %4 = getelementptr i8, ptr %3, i16 160
  %5 = load i32, ptr %4, align 4, !tbaa !4
  %6 = mul i32 %5, %0
  %7 = add i32 %6, %2
  %8 = add nsw i16 %1, 4
  %9 = add nuw nsw i32 %0, 1
  %exitcond = icmp eq i16 %8, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  ret i32 %7
}

define cc 1000 void @CLEARROWS(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" memory(write, argmem: read, inaccessiblemem: none) nounwind nofree nosync norecurse {
b1:
  %1 = load i16, ptr %0
  %2 = add i16 %1, -1
  %3 = icmp slt i16 %2, 0
  br i1 %3, label %b6, label %4

4:
  br label %5

5:
  %6 = phi ptr [ @"A%", %4 ], [ %9, %5 ]
  %7 = phi i16 [ %1, %4 ], [ %8, %5 ]
  tail call void @llvm.experimental.memset.pattern.p0.i16.i16(ptr align 2 %6, i16 4660, i16 16, i1 false)
  %8 = add i16 %7, -1
  %9 = getelementptr i8, ptr %6, i16 32
  %exitcond = icmp eq i16 %8, 0
  br i1 %exitcond, label %b6, label %5

b6:
  ret void
}

define cc 1000 void @SETPAL(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %1) addrspace(1) "llrm-fp-eval"="x87-extended" memory(write, argmem: read, inaccessiblemem: none) nounwind nofree nosync norecurse willreturn {
b1:
  %2 = load i16, ptr %0
  %3 = add i16 %2, -1
  %4 = icmp slt i16 %3, 0
  br i1 %4, label %b6, label %5

5:
  %6 = load i16, ptr %1
  tail call void @llvm.experimental.memset.pattern.p0.i16.i16(ptr align 2 @"PAL%", i16 %6, i16 %2, i1 false)
  ret void

b6:
  ret void
}

define cc 1000 void @DOCOPY(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" memory(readwrite, argmem: read, inaccessiblemem: none) nounwind nofree nosync norecurse willreturn {
b1:
  %1 = load i16, ptr %0
  %2 = add i16 %1, -1
  %3 = icmp slt i16 %2, 0
  br i1 %3, label %b6, label %4

4:
  %5 = shl i16 %1, 1
  tail call void @llvm.memcpy.p0.p0.i16(ptr align 2 @"A%", ptr align 2 @"B%", i16 %5, i1 false)
  ret void

b6:
  ret void
}

define cc 1000 void @SCROLLUP(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" memory(readwrite, argmem: read, inaccessiblemem: none) nounwind nofree nosync norecurse {
b1:
  %1 = load i16, ptr %0
  %2 = add i16 %1, -1
  %3 = icmp slt i16 %2, 0
  br i1 %3, label %b6, label %4

4:
  br label %b5

b5:
  %5 = phi i16 [ %9, %b5 ], [ 0, %4 ]
  %6 = getelementptr [2 x i8], ptr @"A%", i16 %5
  %7 = getelementptr i8, ptr %6, i16 32
  %8 = load i16, ptr %7, !tbaa !4
  store i16 %8, ptr %6, !tbaa !4
  %9 = add nuw i16 %5, 1
  %exitcond = icmp eq i16 %9, %1
  br i1 %exitcond, label %b6, label %b5

b6:
  ret void
}

define cc 1000 void @SCROLLDOWN(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" memory(readwrite, argmem: read, inaccessiblemem: none) nounwind nofree nosync norecurse {
b1:
  %1 = load i16, ptr %0
  %2 = add i16 %1, -1
  %3 = icmp sgt i16 %2, -1
  br i1 %3, label %4, label %b6

4:
  br label %b5

b5:
  %5 = phi i16 [ %math, %b5 ], [ %2, %4 ]
  %6 = phi i16 [ %5, %b5 ], [ %1, %4 ]
  %7 = getelementptr inbounds nuw [2 x i8], ptr @"A%", i16 %5
  %8 = load i16, ptr %7, !tbaa !4
  %9 = getelementptr [2 x i8], ptr @"A%", i16 %6
  %10 = getelementptr i8, ptr %9, i16 30
  store i16 %8, ptr %10, !tbaa !4
  %11 = call { i16, i1 } @llvm.usub.with.overflow.i16(i16 %5, i16 1)
  %math = extractvalue { i16, i1 } %11, 0
  %ov = extractvalue { i16, i1 } %11, 1
  br i1 %ov, label %b6, label %b5

b6:
  ret void
}

define cc 1000 void @SMEAR(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" memory(readwrite, argmem: read, inaccessiblemem: none) nounwind nofree nosync norecurse {
b1:
  %1 = load i16, ptr %0
  %2 = add i16 %1, -1
  %3 = icmp slt i16 %2, 0
  br i1 %3, label %b6, label %4

4:
  %5 = load i16, ptr @"A%", !tbaa !4
  br label %b5

b5:
  %6 = phi i16 [ %7, %b5 ], [ 0, %4 ]
  %7 = add i16 %6, 1
  %8 = getelementptr inbounds [2 x i8], ptr @"A%", i16 %7
  store i16 %5, ptr %8, !tbaa !4
  %9 = icmp sgt i16 %7, %2
  br i1 %9, label %b6, label %b5

b6:
  ret void
}

define cc 1000 void @CHANGED(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" memory(readwrite, argmem: read, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  %1 = load i16, ptr %0
  %2 = add i16 %1, -1
  %3 = icmp slt i16 %2, 0
  br i1 %3, label %b6, label %4

4:
  br label %b5

b5:
  %5 = phi i16 [ 0, %4 ], [ %12, %b5 ]
  %6 = phi i16 [ %1, %4 ], [ %11, %b5 ]
  %7 = getelementptr i8, ptr @"B%", i16 %5
  %8 = load i16, ptr %7, !tbaa !4
  %9 = add i16 %8, 1
  %10 = getelementptr i8, ptr @"A%", i16 %5
  store i16 %9, ptr %10, !tbaa !4
  %11 = add i16 %6, -1
  %12 = add nuw i16 %5, 2
  %exitcond = icmp eq i16 %11, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  ret void
}

define cc 1000 void @TWOSTORES(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" memory(readwrite, argmem: read, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  %1 = load i16, ptr %0
  %2 = add i16 %1, -1
  %3 = icmp slt i16 %2, 0
  br i1 %3, label %b6, label %4

4:
  br label %b5

b5:
  %5 = phi i16 [ 0, %4 ], [ %12, %b5 ]
  %6 = phi i16 [ %1, %4 ], [ %11, %b5 ]
  %7 = getelementptr i8, ptr @"B%", i16 %5
  %8 = load i16, ptr %7, !tbaa !4
  %9 = getelementptr i8, ptr @"A%", i16 %5
  store i16 %8, ptr %9, !tbaa !4
  %10 = getelementptr i8, ptr @"C%", i16 %5
  store i16 0, ptr %10, !tbaa !4
  %11 = add i16 %6, -1
  %12 = add nuw i16 %5, 2
  %exitcond = icmp eq i16 %11, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  ret void
}

define cc 1000 void @STRIDES(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" memory(readwrite, argmem: read, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  %1 = load i16, ptr %0
  %2 = lshr i16 %1, 1
  %3 = icmp sgt i16 %1, 1
  br i1 %3, label %4, label %b6

4:
  %5 = mul i16 %2, -4
  %6 = shl i16 %2, 2
  br label %b5

b5:
  %7 = phi ptr [ @"B%", %4 ], [ %13, %b5 ]
  %8 = phi i16 [ %5, %4 ], [ %12, %b5 ]
  %9 = load i16, ptr %7, !tbaa !4
  %10 = getelementptr i8, ptr @"A%", i16 %6
  %11 = getelementptr i8, ptr %10, i16 %8
  store i16 %9, ptr %11, !tbaa !4
  %12 = add i16 %8, 4
  %13 = getelementptr i8, ptr %7, i16 2
  %exitcond = icmp eq i16 %12, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  ret void
}

define cc 1000 void @WRITTEN(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" memory(write, argmem: read, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  %1 = load i16, ptr %0
  %2 = add i16 %1, -1
  %3 = icmp slt i16 %2, 0
  br i1 %3, label %b6, label %4

4:
  br label %b5

b5:
  %5 = phi i16 [ 0, %4 ], [ %10, %b5 ]
  %6 = phi i16 [ %1, %4 ], [ %9, %b5 ]
  %7 = getelementptr i8, ptr @"B%", i16 %5
  store i16 0, ptr %7, !tbaa !4
  %8 = getelementptr i8, ptr @"A%", i16 %5
  store i16 0, ptr %8, !tbaa !4
  %9 = add i16 %6, -1
  %10 = add nuw i16 %5, 2
  %exitcond = icmp eq i16 %9, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  ret void
}

define cc 1000 void @BLK(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" memory(readwrite, argmem: read, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  %1 = load i16, ptr %0
  %2 = add i16 %1, -1
  %3 = icmp slt i16 %2, 0
  br i1 %3, label %8, label %4

4:
  br label %b5

b5:
  %5 = phi ptr [ @"B%", %4 ], [ %18, %b11 ]
  %6 = phi ptr [ @"A%", %4 ], [ %17, %b11 ]
  %7 = phi i16 [ %16, %b11 ], [ 0, %4 ]
  br label %b10

8:
  ret void

b10:
  %9 = phi i16 [ %15, %b10 ], [ 0, %b5 ]
  %10 = phi i16 [ %14, %b10 ], [ %1, %b5 ]
  %11 = getelementptr i8, ptr %5, i16 %9
  %12 = load i16, ptr %11, !tbaa !4
  %13 = getelementptr i8, ptr %6, i16 %9
  store i16 %12, ptr %13, !tbaa !4
  %14 = add i16 %10, -1
  %15 = add i16 %9, 2
  %exitcond = icmp eq i16 %14, 0
  br i1 %exitcond, label %b11, label %b10

b11:
  %16 = add nuw nsw i16 %7, 1
  %17 = getelementptr i8, ptr %6, i16 32
  %18 = getelementptr i8, ptr %5, i16 40
  %exitcond1 = icmp eq i16 %16, 4
  br i1 %exitcond1, label %8, label %b5
}

define cc 1000 void @COPYLONG(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" memory(readwrite, argmem: read, inaccessiblemem: none) nounwind nofree nosync norecurse willreturn {
b1:
  %1 = load i16, ptr %0
  %2 = add i16 %1, -1
  %3 = icmp slt i16 %2, 0
  br i1 %3, label %b6, label %4

4:
  %5 = shl i16 %1, 2
  tail call void @llvm.memcpy.p0.p0.i16(ptr align 4 @"L&", ptr align 4 @"M&", i16 %5, i1 false)
  ret void

b6:
  ret void
}

define cc 1000 void @FILLLONG(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0, ptr dereferenceable(4) nonnull noundef nocapture nofree readonly "llrm.reads"="0:4" "llrm.writes"="" %1) addrspace(1) "llrm-fp-eval"="x87-extended" memory(write, argmem: read, inaccessiblemem: none) nounwind nofree nosync norecurse willreturn {
b1:
  %2 = load i16, ptr %0
  %3 = add i16 %2, -1
  %4 = icmp slt i16 %3, 0
  br i1 %4, label %b6, label %5

5:
  %6 = load i32, ptr %1
  tail call void @llvm.experimental.memset.pattern.p0.i32.i16(ptr align 2 @"L&", i32 %6, i16 %2, i1 false)
  ret void

b6:
  ret void
}

declare cc 1005 void @llrm.qb.B$RDI2(ptr addrspace(1) nocapture noretain) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$STI4(i32) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$LTRM(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nocallback nounwind noreturn

declare i16 @llvm.smin.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare void @llvm.experimental.memset.pattern.p0.i16.i16(ptr nocapture writeonly, i16, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.experimental.memset.pattern.p0.i32.i16(ptr nocapture writeonly, i32, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare { i16, i1 } @llvm.usub.with.overflow.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
