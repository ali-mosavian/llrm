target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [10 x i8] c"\08\00\03\00\03\00the\00"
@$str3 = internal constant [10 x i8] c"\08\00\03\00\03\00cat\00"
@$str4 = internal constant [10 x i8] c"\08\00\03\00\03\00saw\00"
@$str5 = internal constant [10 x i8] c"\08\00\03\00\03\00dog\00"
@$str6 = internal constant [10 x i8] c"\08\00\03\00\03\00and\00"
@$str7 = internal constant [10 x i8] c"\08\00\03\00\03\00ran\00"
@$str8 = internal constant [10 x i8] c"\08\00\03\00\03\00owl\00"
@$str9 = internal constant [20 x i8] c"\08\00\0D\00\0D\00 words, the x\00"
@$str10 = internal constant [14 x i8] c"\08\00\07\00\07\00, owl x\00"
@$str11 = internal constant [14 x i8] c"\08\00\07\00\07\00hearts \00"
@$str12 = internal constant [18 x i8] c"\08\00\0B\00\0B\00, distinct \00"
@$str13 = internal constant [15 x i8] c"\08\00\08\00\08\00, queen \00"
@$str14 = internal constant [17 x i8] c"\08\00\0A\00\0A\00 squares, \00"
@$str15 = internal constant [11 x i8] c"\08\00\04\00\04\00 -> \00"

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i8
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca ptr
  %9 = alloca i16
  %10 = alloca i8
  %11 = alloca i16
  %12 = alloca i16
  %13 = alloca i16
  %14 = alloca i16
  %15 = alloca i16
  %16 = alloca ptr
  %17 = alloca i8
  %18 = alloca i16
  %19 = alloca i8
  %20 = alloca i16
  %21 = alloca i16
  %22 = alloca [2 x i8]
  %23 = alloca i16
  %24 = alloca i16
  %25 = alloca i16
  %26 = alloca i8
  %27 = alloca i16
  %28 = alloca i16
  %29 = alloca i8
  %30 = alloca i16
  %31 = alloca i8
  %32 = alloca i16
  %33 = alloca i16
  %34 = alloca [2 x i8]
  %35 = alloca i16
  %36 = alloca i8
  %37 = alloca i16
  %38 = alloca i16
  %39 = alloca i8
  %40 = alloca i16
  %41 = alloca ptr
  %42 = alloca ptr
  %43 = alloca ptr
  %44 = alloca i16
  %45 = alloca i8
  %46 = alloca i16
  %47 = alloca i16
  %48 = alloca i8
  %49 = alloca i16
  %50 = alloca i8
  %51 = alloca i16
  %52 = alloca i16
  %53 = alloca i8
  %54 = alloca ptr
  %55 = alloca ptr
  %56 = alloca i16
  %57 = alloca i16
  %58 = alloca [8 x i8]
  %59 = alloca [8 x i8]
  %60 = alloca i16
  %61 = alloca i8
  %62 = alloca i16
  %63 = alloca i16
  %64 = alloca [8 x i8]
  %65 = alloca ptr
  %66 = alloca i16
  %67 = alloca i16
  %68 = alloca i16
  %69 = alloca [8 x i8]
  %70 = alloca [8 x i8]
  %71 = alloca i16
  %72 = alloca i8
  %73 = alloca i16
  %74 = alloca i16
  %75 = alloca [8 x i8]
  %76 = alloca ptr
  %77 = alloca i16
  %78 = alloca [8 x i8]
  %79 = alloca i16
  %80 = alloca i8
  %81 = alloca i16
  %82 = alloca i16
  %83 = alloca [8 x i8]
  %84 = alloca [8 x i8]
  %85 = alloca [8 x i8]
  %86 = alloca i16
  %87 = alloca i8
  %88 = alloca i16
  %89 = alloca i16
  %90 = alloca [8 x i8]
  %91 = alloca ptr
  %92 = alloca i16
  %93 = alloca ptr
  %94 = alloca ptr
  %95 = alloca ptr
  %96 = getelementptr i8, ptr @$str1, i16 6
  %97 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %96, i16 9, i16 2)
  %98 = getelementptr inbounds i8, ptr %97, i16 0
  %99 = getelementptr i8, ptr @$str2, i16 6
  store ptr %99, ptr %98
  %100 = getelementptr inbounds i8, ptr %97, i16 2
  %101 = getelementptr i8, ptr @$str3, i16 6
  store ptr %101, ptr %100
  %102 = getelementptr inbounds i8, ptr %97, i16 4
  %103 = getelementptr i8, ptr @$str4, i16 6
  store ptr %103, ptr %102
  %104 = getelementptr inbounds i8, ptr %97, i16 6
  %105 = getelementptr i8, ptr @$str2, i16 6
  store ptr %105, ptr %104
  %106 = getelementptr inbounds i8, ptr %97, i16 8
  %107 = getelementptr i8, ptr @$str5, i16 6
  store ptr %107, ptr %106
  %108 = getelementptr inbounds i8, ptr %97, i16 10
  %109 = getelementptr i8, ptr @$str6, i16 6
  store ptr %109, ptr %108
  %110 = getelementptr inbounds i8, ptr %97, i16 12
  %111 = getelementptr i8, ptr @$str2, i16 6
  store ptr %111, ptr %110
  %112 = getelementptr inbounds i8, ptr %97, i16 14
  %113 = getelementptr i8, ptr @$str3, i16 6
  store ptr %113, ptr %112
  %114 = getelementptr inbounds i8, ptr %97, i16 16
  %115 = getelementptr i8, ptr @$str7, i16 6
  store ptr %115, ptr %114
  store ptr %97, ptr %95, !tbaa !2
  %116 = getelementptr i8, ptr @$str1, i16 6
  store ptr %116, ptr %94, !tbaa !2
  %117 = load ptr, ptr %94, !tbaa !2
  store ptr null, ptr %94, !tbaa !2
  store ptr %117, ptr %93, !tbaa !2
  %118 = load ptr, ptr %95, !tbaa !2
  %119 = getelementptr i8, ptr %118, i16 -4
  %120 = load i16, ptr %119
  store i16 0, ptr %92, !tbaa !2
  br label %b2

b2:
  %121 = load i16, ptr %92, !tbaa !2
  %122 = icmp ult i16 %121, %120
  br i1 %122, label %b3, label %b5

b3:
  %123 = mul i16 %121, 2
  %124 = getelementptr inbounds i8, ptr %118, i16 %123
  %125 = load ptr, ptr %93, !tbaa !2
  %126 = call cc 1005 addrspace(1) ptr @N$DRES(ptr %125, i16 6)
  store ptr %126, ptr %93, !tbaa !2
  %127 = load ptr, ptr %124
  %128 = call cc 1005 addrspace(1) ptr @N$BCLN(ptr %127, i16 1)
  store ptr %128, ptr %91, !tbaa !2
  %129 = load ptr, ptr %91, !tbaa !2
  %130 = getelementptr i8, ptr %129, i16 -4
  %131 = load i16, ptr %130
  %132 = addrspacecast ptr %129 to ptr addrspace(1)
  store i16 %131, ptr %90, !tbaa !2
  %133 = getelementptr inbounds i8, ptr %90, i16 2
  store i16 %131, ptr %133, !tbaa !2
  %134 = getelementptr inbounds i8, ptr %90, i16 4
  store ptr addrspace(1) %132, ptr %134, !tbaa !2
  %135 = addrspacecast ptr %90 to ptr addrspace(1)
  %136 = load i16, ptr addrspace(1) %135, !tbaa !2
  %137 = getelementptr i8, ptr addrspace(1) %135, i16 2
  %138 = load i16, ptr addrspace(1) %137, !tbaa !2
  %139 = getelementptr i8, ptr addrspace(1) %135, i16 4
  %140 = load ptr addrspace(1), ptr addrspace(1) %139, !tbaa !2
  %141 = call cc 1005 addrspace(1) i16 @string.hash(i16 %136, i16 %138, ptr addrspace(1) %140)
  %142 = or i16 %141, 1
  store i16 %142, ptr %89, !tbaa !2
  store i16 0, ptr %88, !tbaa !2
  store i8 0, ptr %87, !tbaa !2
  %143 = getelementptr i8, ptr %126, i16 -4
  %144 = load i16, ptr %143
  %145 = icmp ne i16 %144, 0
  br i1 %145, label %b6, label %b7

b4:
  %146 = load i16, ptr %92, !tbaa !2
  %147 = add i16 %146, 1
  store i16 %147, ptr %92, !tbaa !2
  br label %b2

b5:
  %148 = load ptr, ptr %93, !tbaa !2
  %149 = getelementptr i8, ptr @$str2, i16 6
  store ptr %149, ptr %76, !tbaa !2
  %150 = load ptr, ptr %76, !tbaa !2
  %151 = getelementptr i8, ptr %150, i16 -4
  %152 = load i16, ptr %151
  %153 = addrspacecast ptr %150 to ptr addrspace(1)
  store i16 %152, ptr %75, !tbaa !2
  %154 = getelementptr inbounds i8, ptr %75, i16 2
  store i16 %152, ptr %154, !tbaa !2
  %155 = getelementptr inbounds i8, ptr %75, i16 4
  store ptr addrspace(1) %153, ptr %155, !tbaa !2
  %156 = addrspacecast ptr %75 to ptr addrspace(1)
  %157 = load i16, ptr addrspace(1) %156, !tbaa !2
  %158 = getelementptr i8, ptr addrspace(1) %156, i16 2
  %159 = load i16, ptr addrspace(1) %158, !tbaa !2
  %160 = getelementptr i8, ptr addrspace(1) %156, i16 4
  %161 = load ptr addrspace(1), ptr addrspace(1) %160, !tbaa !2
  %162 = call cc 1005 addrspace(1) i16 @string.hash(i16 %157, i16 %159, ptr addrspace(1) %161)
  %163 = or i16 %162, 1
  store i16 %163, ptr %74, !tbaa !2
  store i16 0, ptr %73, !tbaa !2
  store i8 0, ptr %72, !tbaa !2
  %164 = getelementptr i8, ptr %148, i16 -4
  %165 = load i16, ptr %164
  %166 = icmp ne i16 %165, 0
  br i1 %166, label %b45, label %b46

b6:
  %167 = getelementptr i8, ptr %126, i16 -4
  %168 = load i16, ptr %167
  %169 = sub i16 %168, 1
  store i16 %169, ptr %86, !tbaa !2
  %170 = load i16, ptr %89, !tbaa !2
  %171 = load i16, ptr %86, !tbaa !2
  %172 = and i16 %170, %171
  store i16 %172, ptr %88, !tbaa !2
  br label %b9

b7:
  br label %b8

b8:
  %173 = load i8, ptr %87, !tbaa !2, !range !9
  %174 = icmp ne i8 %173, 0
  br i1 %174, label %b21, label %b20

b9:
  %175 = load i16, ptr %88, !tbaa !2
  %176 = getelementptr i8, ptr %126, i16 -4
  %177 = load i16, ptr %176
  %178 = icmp ult i16 %175, %177
  br i1 %178, label %b13, label %b12, !prof !30

b10:
  %179 = load i16, ptr %88, !tbaa !2
  %180 = getelementptr i8, ptr %126, i16 -4
  %181 = load i16, ptr %180
  %182 = icmp ult i16 %179, %181
  br i1 %182, label %b18, label %b12, !prof !30

b11:
  br label %b8

b12:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b13:
  %183 = mul i16 %175, 6
  %184 = getelementptr inbounds i8, ptr %126, i16 %183
  %185 = load i16, ptr %184
  %186 = icmp ne i16 %185, 0
  br i1 %186, label %b10, label %b11

b14:
  store i8 1, ptr %87, !tbaa !2
  br label %b11

b15:
  br label %b16

b16:
  %187 = load i16, ptr %88, !tbaa !2
  %188 = add i16 %187, 1
  %189 = load i16, ptr %86, !tbaa !2
  %190 = and i16 %188, %189
  store i16 %190, ptr %88, !tbaa !2
  br label %b9

b17:
  %191 = load i16, ptr %88, !tbaa !2
  %192 = getelementptr i8, ptr %126, i16 -4
  %193 = load i16, ptr %192
  %194 = icmp ult i16 %191, %193
  br i1 %194, label %b19, label %b12, !prof !30

b18:
  %195 = mul i16 %179, 6
  %196 = getelementptr inbounds i8, ptr %126, i16 %195
  %197 = load i16, ptr %196
  %198 = load i16, ptr %89, !tbaa !2
  %199 = icmp eq i16 %197, %198
  br i1 %199, label %b17, label %b15

b19:
  %200 = mul i16 %191, 6
  %201 = getelementptr inbounds i8, ptr %126, i16 %200
  %202 = getelementptr i8, ptr %201, i16 2
  %203 = load ptr, ptr %202
  %204 = getelementptr i8, ptr %203, i16 -4
  %205 = load i16, ptr %204
  %206 = addrspacecast ptr %203 to ptr addrspace(1)
  store i16 %205, ptr %85, !tbaa !2
  %207 = getelementptr inbounds i8, ptr %85, i16 2
  store i16 %205, ptr %207, !tbaa !2
  %208 = getelementptr inbounds i8, ptr %85, i16 4
  store ptr addrspace(1) %206, ptr %208, !tbaa !2
  %209 = addrspacecast ptr %85 to ptr addrspace(1)
  %210 = load i16, ptr addrspace(1) %209, !tbaa !2
  %211 = getelementptr i8, ptr addrspace(1) %209, i16 2
  %212 = load i16, ptr addrspace(1) %211, !tbaa !2
  %213 = getelementptr i8, ptr addrspace(1) %209, i16 4
  %214 = load ptr addrspace(1), ptr addrspace(1) %213, !tbaa !2
  %215 = load ptr, ptr %91, !tbaa !2
  %216 = getelementptr i8, ptr %215, i16 -4
  %217 = load i16, ptr %216
  %218 = addrspacecast ptr %215 to ptr addrspace(1)
  store i16 %217, ptr %84, !tbaa !2
  %219 = getelementptr inbounds i8, ptr %84, i16 2
  store i16 %217, ptr %219, !tbaa !2
  %220 = getelementptr inbounds i8, ptr %84, i16 4
  store ptr addrspace(1) %218, ptr %220, !tbaa !2
  %221 = addrspacecast ptr %84 to ptr addrspace(1)
  %222 = load i16, ptr addrspace(1) %221, !tbaa !2
  %223 = getelementptr i8, ptr addrspace(1) %221, i16 2
  %224 = load i16, ptr addrspace(1) %223, !tbaa !2
  %225 = getelementptr i8, ptr addrspace(1) %221, i16 4
  %226 = load ptr addrspace(1), ptr addrspace(1) %225, !tbaa !2
  %227 = call cc 1005 addrspace(1) i8 @string.eq(i16 %210, i16 %212, ptr addrspace(1) %214, i16 %222, i16 %224, ptr addrspace(1) %226)
  %228 = icmp ne i8 %227, 0
  br i1 %228, label %b14, label %b15

b20:
  %229 = load i16, ptr %88, !tbaa !2
  %230 = getelementptr i8, ptr %126, i16 -4
  %231 = load i16, ptr %230
  %232 = icmp ult i16 %229, %231
  br i1 %232, label %b23, label %b12, !prof !30

b21:
  br label %b22

b22:
  %233 = load i8, ptr %87, !tbaa !2, !range !10
  %234 = icmp ne i8 %233, 0
  br i1 %234, label %b26, label %b25

b23:
  %235 = mul i16 %229, 6
  %236 = getelementptr inbounds i8, ptr %126, i16 %235
  %237 = load i16, ptr %89, !tbaa !2
  store i16 %237, ptr %236
  %238 = load i16, ptr %88, !tbaa !2
  %239 = getelementptr i8, ptr %126, i16 -4
  %240 = load i16, ptr %239
  %241 = icmp ult i16 %238, %240
  br i1 %241, label %b24, label %b12, !prof !30

b24:
  %242 = mul i16 %238, 6
  %243 = getelementptr inbounds i8, ptr %126, i16 %242
  %244 = load ptr, ptr %91, !tbaa !2
  store ptr null, ptr %91, !tbaa !2
  %245 = getelementptr i8, ptr %243, i16 2
  %246 = load ptr, ptr %245
  call cc 1005 addrspace(1) void @N$BDRP(ptr %246)
  %247 = getelementptr i8, ptr %243, i16 2
  store ptr %244, ptr %247
  br label %b22

b25:
  %248 = getelementptr i8, ptr %126, i16 -2
  %249 = load i16, ptr %248
  %250 = add i16 %249, 1
  %251 = getelementptr i8, ptr %126, i16 -2
  store i16 %250, ptr %251
  br label %b26

b26:
  %252 = load i16, ptr %88, !tbaa !2
  %253 = getelementptr i8, ptr %126, i16 -4
  %254 = load i16, ptr %253
  %255 = icmp ult i16 %252, %254
  br i1 %255, label %b27, label %b12, !prof !30

b27:
  %256 = mul i16 %252, 6
  %257 = getelementptr inbounds i8, ptr %126, i16 %256
  %258 = load ptr, ptr %93, !tbaa !2
  %259 = load ptr, ptr %124
  %260 = getelementptr i8, ptr %259, i16 -4
  %261 = load i16, ptr %260
  %262 = addrspacecast ptr %259 to ptr addrspace(1)
  store i16 %261, ptr %83, !tbaa !2
  %263 = getelementptr inbounds i8, ptr %83, i16 2
  store i16 %261, ptr %263, !tbaa !2
  %264 = getelementptr inbounds i8, ptr %83, i16 4
  store ptr addrspace(1) %262, ptr %264, !tbaa !2
  %265 = addrspacecast ptr %83 to ptr addrspace(1)
  %266 = load i16, ptr addrspace(1) %265, !tbaa !2
  %267 = getelementptr i8, ptr addrspace(1) %265, i16 2
  %268 = load i16, ptr addrspace(1) %267, !tbaa !2
  %269 = getelementptr i8, ptr addrspace(1) %265, i16 4
  %270 = load ptr addrspace(1), ptr addrspace(1) %269, !tbaa !2
  %271 = call cc 1005 addrspace(1) i16 @string.hash(i16 %266, i16 %268, ptr addrspace(1) %270)
  %272 = or i16 %271, 1
  store i16 %272, ptr %82, !tbaa !2
  store i16 0, ptr %81, !tbaa !2
  store i8 0, ptr %80, !tbaa !2
  %273 = getelementptr i8, ptr %258, i16 -4
  %274 = load i16, ptr %273
  %275 = icmp ne i16 %274, 0
  br i1 %275, label %b28, label %b29

b28:
  %276 = getelementptr i8, ptr %258, i16 -4
  %277 = load i16, ptr %276
  %278 = sub i16 %277, 1
  store i16 %278, ptr %79, !tbaa !2
  %279 = load i16, ptr %82, !tbaa !2
  %280 = load i16, ptr %79, !tbaa !2
  %281 = and i16 %279, %280
  store i16 %281, ptr %81, !tbaa !2
  br label %b31

b29:
  br label %b30

b30:
  %282 = load i8, ptr %80, !tbaa !2, !range !11
  %283 = icmp ne i8 %282, 0
  br i1 %283, label %b41, label %b42

b31:
  %284 = load i16, ptr %81, !tbaa !2
  %285 = getelementptr i8, ptr %258, i16 -4
  %286 = load i16, ptr %285
  %287 = icmp ult i16 %284, %286
  br i1 %287, label %b34, label %b12, !prof !30

b32:
  %288 = load i16, ptr %81, !tbaa !2
  %289 = getelementptr i8, ptr %258, i16 -4
  %290 = load i16, ptr %289
  %291 = icmp ult i16 %288, %290
  br i1 %291, label %b39, label %b12, !prof !30

b33:
  br label %b30

b34:
  %292 = mul i16 %284, 6
  %293 = getelementptr inbounds i8, ptr %258, i16 %292
  %294 = load i16, ptr %293
  %295 = icmp ne i16 %294, 0
  br i1 %295, label %b32, label %b33

b35:
  store i8 1, ptr %80, !tbaa !2
  br label %b33

b36:
  br label %b37

b37:
  %296 = load i16, ptr %81, !tbaa !2
  %297 = add i16 %296, 1
  %298 = load i16, ptr %79, !tbaa !2
  %299 = and i16 %297, %298
  store i16 %299, ptr %81, !tbaa !2
  br label %b31

b38:
  %300 = load i16, ptr %81, !tbaa !2
  %301 = getelementptr i8, ptr %258, i16 -4
  %302 = load i16, ptr %301
  %303 = icmp ult i16 %300, %302
  br i1 %303, label %b40, label %b12, !prof !30

b39:
  %304 = mul i16 %288, 6
  %305 = getelementptr inbounds i8, ptr %258, i16 %304
  %306 = load i16, ptr %305
  %307 = load i16, ptr %82, !tbaa !2
  %308 = icmp eq i16 %306, %307
  br i1 %308, label %b38, label %b36

b40:
  %309 = mul i16 %300, 6
  %310 = getelementptr inbounds i8, ptr %258, i16 %309
  %311 = getelementptr i8, ptr %310, i16 2
  %312 = load ptr, ptr %311
  %313 = getelementptr i8, ptr %312, i16 -4
  %314 = load i16, ptr %313
  %315 = addrspacecast ptr %312 to ptr addrspace(1)
  store i16 %314, ptr %78, !tbaa !2
  %316 = getelementptr inbounds i8, ptr %78, i16 2
  store i16 %314, ptr %316, !tbaa !2
  %317 = getelementptr inbounds i8, ptr %78, i16 4
  store ptr addrspace(1) %315, ptr %317, !tbaa !2
  %318 = addrspacecast ptr %78 to ptr addrspace(1)
  %319 = load i16, ptr addrspace(1) %318, !tbaa !2
  %320 = getelementptr i8, ptr addrspace(1) %318, i16 2
  %321 = load i16, ptr addrspace(1) %320, !tbaa !2
  %322 = getelementptr i8, ptr addrspace(1) %318, i16 4
  %323 = load ptr addrspace(1), ptr addrspace(1) %322, !tbaa !2
  %324 = load i16, ptr addrspace(1) %265, !tbaa !2
  %325 = getelementptr i8, ptr addrspace(1) %265, i16 2
  %326 = load i16, ptr addrspace(1) %325, !tbaa !2
  %327 = getelementptr i8, ptr addrspace(1) %265, i16 4
  %328 = load ptr addrspace(1), ptr addrspace(1) %327, !tbaa !2
  %329 = call cc 1005 addrspace(1) i8 @string.eq(i16 %319, i16 %321, ptr addrspace(1) %323, i16 %324, i16 %326, ptr addrspace(1) %328)
  %330 = icmp ne i8 %329, 0
  br i1 %330, label %b35, label %b36

b41:
  %331 = load i16, ptr %81, !tbaa !2
  %332 = getelementptr i8, ptr %258, i16 -4
  %333 = load i16, ptr %332
  %334 = icmp ult i16 %331, %333
  br i1 %334, label %b44, label %b12, !prof !30

b42:
  store i16 0, ptr %77, !tbaa !2
  br label %b43

b43:
  %335 = load i16, ptr %77, !tbaa !2
  %336 = add i16 %335, 1
  %337 = getelementptr i8, ptr %257, i16 4
  store i16 %336, ptr %337
  %338 = load ptr, ptr %91, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %338)
  br label %b4

b44:
  %339 = mul i16 %331, 6
  %340 = getelementptr inbounds i8, ptr %258, i16 %339
  %341 = getelementptr i8, ptr %340, i16 4
  %342 = load i16, ptr %341
  store i16 %342, ptr %77, !tbaa !2
  br label %b43

b45:
  %343 = getelementptr i8, ptr %148, i16 -4
  %344 = load i16, ptr %343
  %345 = sub i16 %344, 1
  store i16 %345, ptr %71, !tbaa !2
  %346 = load i16, ptr %74, !tbaa !2
  %347 = load i16, ptr %71, !tbaa !2
  %348 = and i16 %346, %347
  store i16 %348, ptr %73, !tbaa !2
  br label %b48

b46:
  br label %b47

b47:
  %349 = load i8, ptr %72, !tbaa !2, !range !12
  %350 = icmp ne i8 %349, 0
  br i1 %350, label %b59, label %b58, !prof !30

b48:
  %351 = load i16, ptr %73, !tbaa !2
  %352 = getelementptr i8, ptr %148, i16 -4
  %353 = load i16, ptr %352
  %354 = icmp ult i16 %351, %353
  br i1 %354, label %b51, label %b12, !prof !30

b49:
  %355 = load i16, ptr %73, !tbaa !2
  %356 = getelementptr i8, ptr %148, i16 -4
  %357 = load i16, ptr %356
  %358 = icmp ult i16 %355, %357
  br i1 %358, label %b56, label %b12, !prof !30

b50:
  br label %b47

b51:
  %359 = mul i16 %351, 6
  %360 = getelementptr inbounds i8, ptr %148, i16 %359
  %361 = load i16, ptr %360
  %362 = icmp ne i16 %361, 0
  br i1 %362, label %b49, label %b50

b52:
  store i8 1, ptr %72, !tbaa !2
  br label %b50

b53:
  br label %b54

b54:
  %363 = load i16, ptr %73, !tbaa !2
  %364 = add i16 %363, 1
  %365 = load i16, ptr %71, !tbaa !2
  %366 = and i16 %364, %365
  store i16 %366, ptr %73, !tbaa !2
  br label %b48

b55:
  %367 = load i16, ptr %73, !tbaa !2
  %368 = getelementptr i8, ptr %148, i16 -4
  %369 = load i16, ptr %368
  %370 = icmp ult i16 %367, %369
  br i1 %370, label %b57, label %b12, !prof !30

b56:
  %371 = mul i16 %355, 6
  %372 = getelementptr inbounds i8, ptr %148, i16 %371
  %373 = load i16, ptr %372
  %374 = load i16, ptr %74, !tbaa !2
  %375 = icmp eq i16 %373, %374
  br i1 %375, label %b55, label %b53

b57:
  %376 = mul i16 %367, 6
  %377 = getelementptr inbounds i8, ptr %148, i16 %376
  %378 = getelementptr i8, ptr %377, i16 2
  %379 = load ptr, ptr %378
  %380 = getelementptr i8, ptr %379, i16 -4
  %381 = load i16, ptr %380
  %382 = addrspacecast ptr %379 to ptr addrspace(1)
  store i16 %381, ptr %70, !tbaa !2
  %383 = getelementptr inbounds i8, ptr %70, i16 2
  store i16 %381, ptr %383, !tbaa !2
  %384 = getelementptr inbounds i8, ptr %70, i16 4
  store ptr addrspace(1) %382, ptr %384, !tbaa !2
  %385 = addrspacecast ptr %70 to ptr addrspace(1)
  %386 = load i16, ptr addrspace(1) %385, !tbaa !2
  %387 = getelementptr i8, ptr addrspace(1) %385, i16 2
  %388 = load i16, ptr addrspace(1) %387, !tbaa !2
  %389 = getelementptr i8, ptr addrspace(1) %385, i16 4
  %390 = load ptr addrspace(1), ptr addrspace(1) %389, !tbaa !2
  %391 = load ptr, ptr %76, !tbaa !2
  %392 = getelementptr i8, ptr %391, i16 -4
  %393 = load i16, ptr %392
  %394 = addrspacecast ptr %391 to ptr addrspace(1)
  store i16 %393, ptr %69, !tbaa !2
  %395 = getelementptr inbounds i8, ptr %69, i16 2
  store i16 %393, ptr %395, !tbaa !2
  %396 = getelementptr inbounds i8, ptr %69, i16 4
  store ptr addrspace(1) %394, ptr %396, !tbaa !2
  %397 = addrspacecast ptr %69 to ptr addrspace(1)
  %398 = load i16, ptr addrspace(1) %397, !tbaa !2
  %399 = getelementptr i8, ptr addrspace(1) %397, i16 2
  %400 = load i16, ptr addrspace(1) %399, !tbaa !2
  %401 = getelementptr i8, ptr addrspace(1) %397, i16 4
  %402 = load ptr addrspace(1), ptr addrspace(1) %401, !tbaa !2
  %403 = call cc 1005 addrspace(1) i8 @string.eq(i16 %386, i16 %388, ptr addrspace(1) %390, i16 %398, i16 %400, ptr addrspace(1) %402)
  %404 = icmp ne i8 %403, 0
  br i1 %404, label %b52, label %b53

b58:
  call cc 1005 addrspace(1) void @N$EKEY()
  unreachable

b59:
  %405 = load i16, ptr %73, !tbaa !2
  %406 = getelementptr i8, ptr %148, i16 -4
  %407 = load i16, ptr %406
  %408 = icmp ult i16 %405, %407
  br i1 %408, label %b60, label %b12, !prof !30

b60:
  %409 = mul i16 %405, 6
  %410 = getelementptr inbounds i8, ptr %148, i16 %409
  %411 = getelementptr i8, ptr %410, i16 4
  %412 = load i16, ptr %411
  store i16 %412, ptr %68, !tbaa !2
  %413 = load ptr, ptr %93, !tbaa !2
  %414 = getelementptr i8, ptr %413, i16 -2
  %415 = load i16, ptr %414
  store i16 %415, ptr %67, !tbaa !2
  %416 = load i16, ptr %68, !tbaa !2
  store i16 %416, ptr %66, !tbaa !2
  %417 = load ptr, ptr %93, !tbaa !2
  %418 = getelementptr i8, ptr @$str8, i16 6
  store ptr %418, ptr %65, !tbaa !2
  %419 = load ptr, ptr %65, !tbaa !2
  %420 = getelementptr i8, ptr %419, i16 -4
  %421 = load i16, ptr %420
  %422 = addrspacecast ptr %419 to ptr addrspace(1)
  store i16 %421, ptr %64, !tbaa !2
  %423 = getelementptr inbounds i8, ptr %64, i16 2
  store i16 %421, ptr %423, !tbaa !2
  %424 = getelementptr inbounds i8, ptr %64, i16 4
  store ptr addrspace(1) %422, ptr %424, !tbaa !2
  %425 = addrspacecast ptr %64 to ptr addrspace(1)
  %426 = load i16, ptr addrspace(1) %425, !tbaa !2
  %427 = getelementptr i8, ptr addrspace(1) %425, i16 2
  %428 = load i16, ptr addrspace(1) %427, !tbaa !2
  %429 = getelementptr i8, ptr addrspace(1) %425, i16 4
  %430 = load ptr addrspace(1), ptr addrspace(1) %429, !tbaa !2
  %431 = call cc 1005 addrspace(1) i16 @string.hash(i16 %426, i16 %428, ptr addrspace(1) %430)
  %432 = or i16 %431, 1
  store i16 %432, ptr %63, !tbaa !2
  store i16 0, ptr %62, !tbaa !2
  store i8 0, ptr %61, !tbaa !2
  %433 = getelementptr i8, ptr %417, i16 -4
  %434 = load i16, ptr %433
  %435 = icmp ne i16 %434, 0
  br i1 %435, label %b61, label %b62

b61:
  %436 = getelementptr i8, ptr %417, i16 -4
  %437 = load i16, ptr %436
  %438 = sub i16 %437, 1
  store i16 %438, ptr %60, !tbaa !2
  %439 = load i16, ptr %63, !tbaa !2
  %440 = load i16, ptr %60, !tbaa !2
  %441 = and i16 %439, %440
  store i16 %441, ptr %62, !tbaa !2
  br label %b64

b62:
  br label %b63

b63:
  %442 = load i8, ptr %61, !tbaa !2, !range !13
  %443 = icmp ne i8 %442, 0
  br i1 %443, label %b74, label %b75

b64:
  %444 = load i16, ptr %62, !tbaa !2
  %445 = getelementptr i8, ptr %417, i16 -4
  %446 = load i16, ptr %445
  %447 = icmp ult i16 %444, %446
  br i1 %447, label %b67, label %b12, !prof !30

b65:
  %448 = load i16, ptr %62, !tbaa !2
  %449 = getelementptr i8, ptr %417, i16 -4
  %450 = load i16, ptr %449
  %451 = icmp ult i16 %448, %450
  br i1 %451, label %b72, label %b12, !prof !30

b66:
  br label %b63

b67:
  %452 = mul i16 %444, 6
  %453 = getelementptr inbounds i8, ptr %417, i16 %452
  %454 = load i16, ptr %453
  %455 = icmp ne i16 %454, 0
  br i1 %455, label %b65, label %b66

b68:
  store i8 1, ptr %61, !tbaa !2
  br label %b66

b69:
  br label %b70

b70:
  %456 = load i16, ptr %62, !tbaa !2
  %457 = add i16 %456, 1
  %458 = load i16, ptr %60, !tbaa !2
  %459 = and i16 %457, %458
  store i16 %459, ptr %62, !tbaa !2
  br label %b64

b71:
  %460 = load i16, ptr %62, !tbaa !2
  %461 = getelementptr i8, ptr %417, i16 -4
  %462 = load i16, ptr %461
  %463 = icmp ult i16 %460, %462
  br i1 %463, label %b73, label %b12, !prof !30

b72:
  %464 = mul i16 %448, 6
  %465 = getelementptr inbounds i8, ptr %417, i16 %464
  %466 = load i16, ptr %465
  %467 = load i16, ptr %63, !tbaa !2
  %468 = icmp eq i16 %466, %467
  br i1 %468, label %b71, label %b69

b73:
  %469 = mul i16 %460, 6
  %470 = getelementptr inbounds i8, ptr %417, i16 %469
  %471 = getelementptr i8, ptr %470, i16 2
  %472 = load ptr, ptr %471
  %473 = getelementptr i8, ptr %472, i16 -4
  %474 = load i16, ptr %473
  %475 = addrspacecast ptr %472 to ptr addrspace(1)
  store i16 %474, ptr %59, !tbaa !2
  %476 = getelementptr inbounds i8, ptr %59, i16 2
  store i16 %474, ptr %476, !tbaa !2
  %477 = getelementptr inbounds i8, ptr %59, i16 4
  store ptr addrspace(1) %475, ptr %477, !tbaa !2
  %478 = addrspacecast ptr %59 to ptr addrspace(1)
  %479 = load i16, ptr addrspace(1) %478, !tbaa !2
  %480 = getelementptr i8, ptr addrspace(1) %478, i16 2
  %481 = load i16, ptr addrspace(1) %480, !tbaa !2
  %482 = getelementptr i8, ptr addrspace(1) %478, i16 4
  %483 = load ptr addrspace(1), ptr addrspace(1) %482, !tbaa !2
  %484 = load ptr, ptr %65, !tbaa !2
  %485 = getelementptr i8, ptr %484, i16 -4
  %486 = load i16, ptr %485
  %487 = addrspacecast ptr %484 to ptr addrspace(1)
  store i16 %486, ptr %58, !tbaa !2
  %488 = getelementptr inbounds i8, ptr %58, i16 2
  store i16 %486, ptr %488, !tbaa !2
  %489 = getelementptr inbounds i8, ptr %58, i16 4
  store ptr addrspace(1) %487, ptr %489, !tbaa !2
  %490 = addrspacecast ptr %58 to ptr addrspace(1)
  %491 = load i16, ptr addrspace(1) %490, !tbaa !2
  %492 = getelementptr i8, ptr addrspace(1) %490, i16 2
  %493 = load i16, ptr addrspace(1) %492, !tbaa !2
  %494 = getelementptr i8, ptr addrspace(1) %490, i16 4
  %495 = load ptr addrspace(1), ptr addrspace(1) %494, !tbaa !2
  %496 = call cc 1005 addrspace(1) i8 @string.eq(i16 %479, i16 %481, ptr addrspace(1) %483, i16 %491, i16 %493, ptr addrspace(1) %495)
  %497 = icmp ne i8 %496, 0
  br i1 %497, label %b68, label %b69

b74:
  %498 = load i16, ptr %62, !tbaa !2
  %499 = getelementptr i8, ptr %417, i16 -4
  %500 = load i16, ptr %499
  %501 = icmp ult i16 %498, %500
  br i1 %501, label %b77, label %b12, !prof !30

b75:
  store i16 0, ptr %57, !tbaa !2
  br label %b76

b76:
  %502 = load i16, ptr %57, !tbaa !2
  store i16 %502, ptr %56, !tbaa !2
  %503 = load i16, ptr %67, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %503)
  %504 = getelementptr i8, ptr @$str9, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %504)
  %505 = load i16, ptr %66, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %505)
  %506 = getelementptr i8, ptr @$str10, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %506)
  %507 = load i16, ptr %56, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %507)
  call cc 1005 addrspace(1) void @N$PN()
  %508 = getelementptr i8, ptr @$str1, i16 6
  %509 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %508, i16 3, i16 2)
  %510 = getelementptr inbounds i8, ptr %509, i16 0
  store i8 12, ptr %510
  %511 = getelementptr i8, ptr %510, i16 1
  store i8 0, ptr %511
  %512 = getelementptr inbounds i8, ptr %509, i16 2
  store i8 3, ptr %512
  %513 = getelementptr i8, ptr %512, i16 1
  store i8 1, ptr %513
  %514 = getelementptr inbounds i8, ptr %509, i16 4
  store i8 12, ptr %514
  %515 = getelementptr i8, ptr %514, i16 1
  store i8 0, ptr %515
  store ptr %509, ptr %55, !tbaa !2
  %516 = getelementptr i8, ptr @$str1, i16 6
  store ptr %516, ptr %54, !tbaa !2
  %517 = load ptr, ptr %54, !tbaa !2
  %518 = call cc 1005 addrspace(1) ptr @N$DRES(ptr %517, i16 6)
  store ptr %518, ptr %54, !tbaa !2
  store i8 0, ptr %53, !tbaa !2
  %519 = load i8, ptr %53, !tbaa !2
  %520 = call cc 1005 addrspace(1) i16 @Suit.hash(i8 zeroext %519)
  %521 = or i16 %520, 1
  store i16 %521, ptr %52, !tbaa !2
  store i16 0, ptr %51, !tbaa !2
  store i8 0, ptr %50, !tbaa !2
  %522 = getelementptr i8, ptr %518, i16 -4
  %523 = load i16, ptr %522
  %524 = icmp ne i16 %523, 0
  br i1 %524, label %b78, label %b79

b77:
  %525 = mul i16 %498, 6
  %526 = getelementptr inbounds i8, ptr %417, i16 %525
  %527 = getelementptr i8, ptr %526, i16 4
  %528 = load i16, ptr %527
  store i16 %528, ptr %57, !tbaa !2
  br label %b76

b78:
  %529 = getelementptr i8, ptr %518, i16 -4
  %530 = load i16, ptr %529
  %531 = sub i16 %530, 1
  store i16 %531, ptr %49, !tbaa !2
  %532 = load i16, ptr %52, !tbaa !2
  %533 = load i16, ptr %49, !tbaa !2
  %534 = and i16 %532, %533
  store i16 %534, ptr %51, !tbaa !2
  br label %b81

b79:
  br label %b80

b80:
  %535 = load i8, ptr %50, !tbaa !2, !range !14
  %536 = icmp ne i8 %535, 0
  br i1 %536, label %b92, label %b91

b81:
  %537 = load i16, ptr %51, !tbaa !2
  %538 = getelementptr i8, ptr %518, i16 -4
  %539 = load i16, ptr %538
  %540 = icmp ult i16 %537, %539
  br i1 %540, label %b84, label %b12, !prof !30

b82:
  %541 = load i16, ptr %51, !tbaa !2
  %542 = getelementptr i8, ptr %518, i16 -4
  %543 = load i16, ptr %542
  %544 = icmp ult i16 %541, %543
  br i1 %544, label %b89, label %b12, !prof !30

b83:
  br label %b80

b84:
  %545 = mul i16 %537, 6
  %546 = getelementptr inbounds i8, ptr %518, i16 %545
  %547 = load i16, ptr %546
  %548 = icmp ne i16 %547, 0
  br i1 %548, label %b82, label %b83

b85:
  store i8 1, ptr %50, !tbaa !2
  br label %b83

b86:
  br label %b87

b87:
  %549 = load i16, ptr %51, !tbaa !2
  %550 = add i16 %549, 1
  %551 = load i16, ptr %49, !tbaa !2
  %552 = and i16 %550, %551
  store i16 %552, ptr %51, !tbaa !2
  br label %b81

b88:
  %553 = load i16, ptr %51, !tbaa !2
  %554 = getelementptr i8, ptr %518, i16 -4
  %555 = load i16, ptr %554
  %556 = icmp ult i16 %553, %555
  br i1 %556, label %b90, label %b12, !prof !30

b89:
  %557 = mul i16 %541, 6
  %558 = getelementptr inbounds i8, ptr %518, i16 %557
  %559 = load i16, ptr %558
  %560 = load i16, ptr %52, !tbaa !2
  %561 = icmp eq i16 %559, %560
  br i1 %561, label %b88, label %b86

b90:
  %562 = mul i16 %553, 6
  %563 = getelementptr inbounds i8, ptr %518, i16 %562
  %564 = getelementptr i8, ptr %563, i16 2
  %565 = load i8, ptr %564
  %566 = load i8, ptr %53, !tbaa !2
  %567 = call cc 1005 addrspace(1) i8 @Suit.eq(i8 zeroext %565, i8 zeroext %566)
  %568 = icmp ne i8 %567, 0
  br i1 %568, label %b85, label %b86

b91:
  %569 = load i16, ptr %51, !tbaa !2
  %570 = getelementptr i8, ptr %518, i16 -4
  %571 = load i16, ptr %570
  %572 = icmp ult i16 %569, %571
  br i1 %572, label %b94, label %b12, !prof !30

b92:
  br label %b93

b93:
  %573 = load i8, ptr %50, !tbaa !2, !range !15
  %574 = icmp ne i8 %573, 0
  br i1 %574, label %b97, label %b96

b94:
  %575 = mul i16 %569, 6
  %576 = getelementptr inbounds i8, ptr %518, i16 %575
  %577 = load i16, ptr %52, !tbaa !2
  store i16 %577, ptr %576
  %578 = load i16, ptr %51, !tbaa !2
  %579 = getelementptr i8, ptr %518, i16 -4
  %580 = load i16, ptr %579
  %581 = icmp ult i16 %578, %580
  br i1 %581, label %b95, label %b12, !prof !30

b95:
  %582 = mul i16 %578, 6
  %583 = getelementptr inbounds i8, ptr %518, i16 %582
  %584 = load i8, ptr %53, !tbaa !2
  %585 = getelementptr i8, ptr %583, i16 2
  store i8 %584, ptr %585
  br label %b93

b96:
  %586 = getelementptr i8, ptr %518, i16 -2
  %587 = load i16, ptr %586
  %588 = add i16 %587, 1
  %589 = getelementptr i8, ptr %518, i16 -2
  store i16 %588, ptr %589
  br label %b97

b97:
  %590 = load i16, ptr %51, !tbaa !2
  %591 = getelementptr i8, ptr %518, i16 -4
  %592 = load i16, ptr %591
  %593 = icmp ult i16 %590, %592
  br i1 %593, label %b98, label %b12, !prof !30

b98:
  %594 = mul i16 %590, 6
  %595 = getelementptr inbounds i8, ptr %518, i16 %594
  %596 = getelementptr i8, ptr %595, i16 4
  store i16 0, ptr %596
  %597 = load ptr, ptr %54, !tbaa !2
  %598 = call cc 1005 addrspace(1) ptr @N$DRES(ptr %597, i16 6)
  store ptr %598, ptr %54, !tbaa !2
  store i8 1, ptr %48, !tbaa !2
  %599 = load i8, ptr %48, !tbaa !2
  %600 = call cc 1005 addrspace(1) i16 @Suit.hash(i8 zeroext %599)
  %601 = or i16 %600, 1
  store i16 %601, ptr %47, !tbaa !2
  store i16 0, ptr %46, !tbaa !2
  store i8 0, ptr %45, !tbaa !2
  %602 = getelementptr i8, ptr %598, i16 -4
  %603 = load i16, ptr %602
  %604 = icmp ne i16 %603, 0
  br i1 %604, label %b99, label %b100

b99:
  %605 = getelementptr i8, ptr %598, i16 -4
  %606 = load i16, ptr %605
  %607 = sub i16 %606, 1
  store i16 %607, ptr %44, !tbaa !2
  %608 = load i16, ptr %47, !tbaa !2
  %609 = load i16, ptr %44, !tbaa !2
  %610 = and i16 %608, %609
  store i16 %610, ptr %46, !tbaa !2
  br label %b102

b100:
  br label %b101

b101:
  %611 = load i8, ptr %45, !tbaa !2, !range !16
  %612 = icmp ne i8 %611, 0
  br i1 %612, label %b113, label %b112

b102:
  %613 = load i16, ptr %46, !tbaa !2
  %614 = getelementptr i8, ptr %598, i16 -4
  %615 = load i16, ptr %614
  %616 = icmp ult i16 %613, %615
  br i1 %616, label %b105, label %b12, !prof !30

b103:
  %617 = load i16, ptr %46, !tbaa !2
  %618 = getelementptr i8, ptr %598, i16 -4
  %619 = load i16, ptr %618
  %620 = icmp ult i16 %617, %619
  br i1 %620, label %b110, label %b12, !prof !30

b104:
  br label %b101

b105:
  %621 = mul i16 %613, 6
  %622 = getelementptr inbounds i8, ptr %598, i16 %621
  %623 = load i16, ptr %622
  %624 = icmp ne i16 %623, 0
  br i1 %624, label %b103, label %b104

b106:
  store i8 1, ptr %45, !tbaa !2
  br label %b104

b107:
  br label %b108

b108:
  %625 = load i16, ptr %46, !tbaa !2
  %626 = add i16 %625, 1
  %627 = load i16, ptr %44, !tbaa !2
  %628 = and i16 %626, %627
  store i16 %628, ptr %46, !tbaa !2
  br label %b102

b109:
  %629 = load i16, ptr %46, !tbaa !2
  %630 = getelementptr i8, ptr %598, i16 -4
  %631 = load i16, ptr %630
  %632 = icmp ult i16 %629, %631
  br i1 %632, label %b111, label %b12, !prof !30

b110:
  %633 = mul i16 %617, 6
  %634 = getelementptr inbounds i8, ptr %598, i16 %633
  %635 = load i16, ptr %634
  %636 = load i16, ptr %47, !tbaa !2
  %637 = icmp eq i16 %635, %636
  br i1 %637, label %b109, label %b107

b111:
  %638 = mul i16 %629, 6
  %639 = getelementptr inbounds i8, ptr %598, i16 %638
  %640 = getelementptr i8, ptr %639, i16 2
  %641 = load i8, ptr %640
  %642 = load i8, ptr %48, !tbaa !2
  %643 = call cc 1005 addrspace(1) i8 @Suit.eq(i8 zeroext %641, i8 zeroext %642)
  %644 = icmp ne i8 %643, 0
  br i1 %644, label %b106, label %b107

b112:
  %645 = load i16, ptr %46, !tbaa !2
  %646 = getelementptr i8, ptr %598, i16 -4
  %647 = load i16, ptr %646
  %648 = icmp ult i16 %645, %647
  br i1 %648, label %b115, label %b12, !prof !30

b113:
  br label %b114

b114:
  %649 = load i8, ptr %45, !tbaa !2, !range !17
  %650 = icmp ne i8 %649, 0
  br i1 %650, label %b118, label %b117

b115:
  %651 = mul i16 %645, 6
  %652 = getelementptr inbounds i8, ptr %598, i16 %651
  %653 = load i16, ptr %47, !tbaa !2
  store i16 %653, ptr %652
  %654 = load i16, ptr %46, !tbaa !2
  %655 = getelementptr i8, ptr %598, i16 -4
  %656 = load i16, ptr %655
  %657 = icmp ult i16 %654, %656
  br i1 %657, label %b116, label %b12, !prof !30

b116:
  %658 = mul i16 %654, 6
  %659 = getelementptr inbounds i8, ptr %598, i16 %658
  %660 = load i8, ptr %48, !tbaa !2
  %661 = getelementptr i8, ptr %659, i16 2
  store i8 %660, ptr %661
  br label %b114

b117:
  %662 = getelementptr i8, ptr %598, i16 -2
  %663 = load i16, ptr %662
  %664 = add i16 %663, 1
  %665 = getelementptr i8, ptr %598, i16 -2
  store i16 %664, ptr %665
  br label %b118

b118:
  %666 = load i16, ptr %46, !tbaa !2
  %667 = getelementptr i8, ptr %598, i16 -4
  %668 = load i16, ptr %667
  %669 = icmp ult i16 %666, %668
  br i1 %669, label %b119, label %b12, !prof !30

b119:
  %670 = mul i16 %666, 6
  %671 = getelementptr inbounds i8, ptr %598, i16 %670
  %672 = getelementptr i8, ptr %671, i16 4
  store i16 0, ptr %672
  %673 = load ptr, ptr %54, !tbaa !2
  store ptr null, ptr %54, !tbaa !2
  store ptr %673, ptr %43, !tbaa !2
  %674 = getelementptr i8, ptr @$str1, i16 6
  store ptr %674, ptr %42, !tbaa !2
  %675 = load ptr, ptr %42, !tbaa !2
  store ptr null, ptr %42, !tbaa !2
  store ptr %675, ptr %41, !tbaa !2
  %676 = load ptr, ptr %55, !tbaa !2
  %677 = getelementptr i8, ptr %676, i16 -4
  %678 = load i16, ptr %677
  store i16 0, ptr %40, !tbaa !2
  br label %b120

b120:
  %679 = load i16, ptr %40, !tbaa !2
  %680 = icmp ult i16 %679, %678
  br i1 %680, label %b121, label %b123

b121:
  %681 = mul i16 %679, 2
  %682 = getelementptr inbounds i8, ptr %676, i16 %681
  %683 = load ptr, ptr %43, !tbaa !2
  %684 = call cc 1005 addrspace(1) ptr @N$DRES(ptr %683, i16 6)
  store ptr %684, ptr %43, !tbaa !2
  %685 = getelementptr i8, ptr %682, i16 1
  %686 = load i8, ptr %685
  store i8 %686, ptr %39, !tbaa !2
  %687 = load i8, ptr %39, !tbaa !2
  %688 = call cc 1005 addrspace(1) i16 @Suit.hash(i8 zeroext %687)
  %689 = or i16 %688, 1
  store i16 %689, ptr %38, !tbaa !2
  store i16 0, ptr %37, !tbaa !2
  store i8 0, ptr %36, !tbaa !2
  %690 = getelementptr i8, ptr %684, i16 -4
  %691 = load i16, ptr %690
  %692 = icmp ne i16 %691, 0
  br i1 %692, label %b124, label %b125

b122:
  %693 = load i16, ptr %40, !tbaa !2
  %694 = add i16 %693, 1
  store i16 %694, ptr %40, !tbaa !2
  br label %b120

b123:
  %695 = load ptr, ptr %43, !tbaa !2
  store i8 0, ptr %29, !tbaa !2
  %696 = load i8, ptr %29, !tbaa !2
  %697 = call cc 1005 addrspace(1) i16 @Suit.hash(i8 zeroext %696)
  %698 = or i16 %697, 1
  store i16 %698, ptr %28, !tbaa !2
  store i16 0, ptr %27, !tbaa !2
  store i8 0, ptr %26, !tbaa !2
  %699 = getelementptr i8, ptr %695, i16 -4
  %700 = load i16, ptr %699
  %701 = icmp ne i16 %700, 0
  br i1 %701, label %b166, label %b167

b124:
  %702 = getelementptr i8, ptr %684, i16 -4
  %703 = load i16, ptr %702
  %704 = sub i16 %703, 1
  store i16 %704, ptr %35, !tbaa !2
  %705 = load i16, ptr %38, !tbaa !2
  %706 = load i16, ptr %35, !tbaa !2
  %707 = and i16 %705, %706
  store i16 %707, ptr %37, !tbaa !2
  br label %b127

b125:
  br label %b126

b126:
  %708 = load i8, ptr %36, !tbaa !2, !range !18
  %709 = icmp ne i8 %708, 0
  br i1 %709, label %b138, label %b137

b127:
  %710 = load i16, ptr %37, !tbaa !2
  %711 = getelementptr i8, ptr %684, i16 -4
  %712 = load i16, ptr %711
  %713 = icmp ult i16 %710, %712
  br i1 %713, label %b130, label %b12, !prof !30

b128:
  %714 = load i16, ptr %37, !tbaa !2
  %715 = getelementptr i8, ptr %684, i16 -4
  %716 = load i16, ptr %715
  %717 = icmp ult i16 %714, %716
  br i1 %717, label %b135, label %b12, !prof !30

b129:
  br label %b126

b130:
  %718 = mul i16 %710, 6
  %719 = getelementptr inbounds i8, ptr %684, i16 %718
  %720 = load i16, ptr %719
  %721 = icmp ne i16 %720, 0
  br i1 %721, label %b128, label %b129

b131:
  store i8 1, ptr %36, !tbaa !2
  br label %b129

b132:
  br label %b133

b133:
  %722 = load i16, ptr %37, !tbaa !2
  %723 = add i16 %722, 1
  %724 = load i16, ptr %35, !tbaa !2
  %725 = and i16 %723, %724
  store i16 %725, ptr %37, !tbaa !2
  br label %b127

b134:
  %726 = load i16, ptr %37, !tbaa !2
  %727 = getelementptr i8, ptr %684, i16 -4
  %728 = load i16, ptr %727
  %729 = icmp ult i16 %726, %728
  br i1 %729, label %b136, label %b12, !prof !30

b135:
  %730 = mul i16 %714, 6
  %731 = getelementptr inbounds i8, ptr %684, i16 %730
  %732 = load i16, ptr %731
  %733 = load i16, ptr %38, !tbaa !2
  %734 = icmp eq i16 %732, %733
  br i1 %734, label %b134, label %b132

b136:
  %735 = mul i16 %726, 6
  %736 = getelementptr inbounds i8, ptr %684, i16 %735
  %737 = getelementptr i8, ptr %736, i16 2
  %738 = load i8, ptr %737
  %739 = load i8, ptr %39, !tbaa !2
  %740 = call cc 1005 addrspace(1) i8 @Suit.eq(i8 zeroext %738, i8 zeroext %739)
  %741 = icmp ne i8 %740, 0
  br i1 %741, label %b131, label %b132

b137:
  %742 = load i16, ptr %37, !tbaa !2
  %743 = getelementptr i8, ptr %684, i16 -4
  %744 = load i16, ptr %743
  %745 = icmp ult i16 %742, %744
  br i1 %745, label %b140, label %b12, !prof !30

b138:
  br label %b139

b139:
  %746 = load i8, ptr %36, !tbaa !2, !range !19
  %747 = icmp ne i8 %746, 0
  br i1 %747, label %b143, label %b142

b140:
  %748 = mul i16 %742, 6
  %749 = getelementptr inbounds i8, ptr %684, i16 %748
  %750 = load i16, ptr %38, !tbaa !2
  store i16 %750, ptr %749
  %751 = load i16, ptr %37, !tbaa !2
  %752 = getelementptr i8, ptr %684, i16 -4
  %753 = load i16, ptr %752
  %754 = icmp ult i16 %751, %753
  br i1 %754, label %b141, label %b12, !prof !30

b141:
  %755 = mul i16 %751, 6
  %756 = getelementptr inbounds i8, ptr %684, i16 %755
  %757 = load i8, ptr %39, !tbaa !2
  %758 = getelementptr i8, ptr %756, i16 2
  store i8 %757, ptr %758
  br label %b139

b142:
  %759 = getelementptr i8, ptr %684, i16 -2
  %760 = load i16, ptr %759
  %761 = add i16 %760, 1
  %762 = getelementptr i8, ptr %684, i16 -2
  store i16 %761, ptr %762
  br label %b143

b143:
  %763 = load i16, ptr %37, !tbaa !2
  %764 = getelementptr i8, ptr %684, i16 -4
  %765 = load i16, ptr %764
  %766 = icmp ult i16 %763, %765
  br i1 %766, label %b144, label %b12, !prof !30

b144:
  %767 = mul i16 %763, 6
  %768 = getelementptr inbounds i8, ptr %684, i16 %767
  %769 = getelementptr i8, ptr %768, i16 4
  %770 = load i16, ptr %769
  %771 = add i16 %770, 1
  %772 = getelementptr i8, ptr %768, i16 4
  store i16 %771, ptr %772
  %773 = load ptr, ptr %41, !tbaa !2
  %774 = call cc 1005 addrspace(1) ptr @N$DRES(ptr %773, i16 6)
  store ptr %774, ptr %41, !tbaa !2
  call void @llvm.memcpy.p0.p0.i16(ptr %34, ptr %682, i16 2, i1 false)
  %775 = addrspacecast ptr %34 to ptr addrspace(1)
  %776 = call cc 1005 addrspace(1) i16 @Card.hash(ptr addrspace(1) %775)
  %777 = or i16 %776, 1
  store i16 %777, ptr %33, !tbaa !2
  store i16 0, ptr %32, !tbaa !2
  store i8 0, ptr %31, !tbaa !2
  %778 = getelementptr i8, ptr %774, i16 -4
  %779 = load i16, ptr %778
  %780 = icmp ne i16 %779, 0
  br i1 %780, label %b145, label %b146

b145:
  %781 = getelementptr i8, ptr %774, i16 -4
  %782 = load i16, ptr %781
  %783 = sub i16 %782, 1
  store i16 %783, ptr %30, !tbaa !2
  %784 = load i16, ptr %33, !tbaa !2
  %785 = load i16, ptr %30, !tbaa !2
  %786 = and i16 %784, %785
  store i16 %786, ptr %32, !tbaa !2
  br label %b148

b146:
  br label %b147

b147:
  %787 = load i8, ptr %31, !tbaa !2, !range !20
  %788 = icmp ne i8 %787, 0
  br i1 %788, label %b159, label %b158

b148:
  %789 = load i16, ptr %32, !tbaa !2
  %790 = getelementptr i8, ptr %774, i16 -4
  %791 = load i16, ptr %790
  %792 = icmp ult i16 %789, %791
  br i1 %792, label %b151, label %b12, !prof !30

b149:
  %793 = load i16, ptr %32, !tbaa !2
  %794 = getelementptr i8, ptr %774, i16 -4
  %795 = load i16, ptr %794
  %796 = icmp ult i16 %793, %795
  br i1 %796, label %b156, label %b12, !prof !30

b150:
  br label %b147

b151:
  %797 = mul i16 %789, 6
  %798 = getelementptr inbounds i8, ptr %774, i16 %797
  %799 = load i16, ptr %798
  %800 = icmp ne i16 %799, 0
  br i1 %800, label %b149, label %b150

b152:
  store i8 1, ptr %31, !tbaa !2
  br label %b150

b153:
  br label %b154

b154:
  %801 = load i16, ptr %32, !tbaa !2
  %802 = add i16 %801, 1
  %803 = load i16, ptr %30, !tbaa !2
  %804 = and i16 %802, %803
  store i16 %804, ptr %32, !tbaa !2
  br label %b148

b155:
  %805 = load i16, ptr %32, !tbaa !2
  %806 = getelementptr i8, ptr %774, i16 -4
  %807 = load i16, ptr %806
  %808 = icmp ult i16 %805, %807
  br i1 %808, label %b157, label %b12, !prof !30

b156:
  %809 = mul i16 %793, 6
  %810 = getelementptr inbounds i8, ptr %774, i16 %809
  %811 = load i16, ptr %810
  %812 = load i16, ptr %33, !tbaa !2
  %813 = icmp eq i16 %811, %812
  br i1 %813, label %b155, label %b153

b157:
  %814 = mul i16 %805, 6
  %815 = getelementptr inbounds i8, ptr %774, i16 %814
  %816 = getelementptr i8, ptr %815, i16 2
  %817 = addrspacecast ptr %816 to ptr addrspace(1)
  %818 = addrspacecast ptr %34 to ptr addrspace(1)
  %819 = call cc 1005 addrspace(1) i8 @Card.eq(ptr addrspace(1) %817, ptr addrspace(1) %818)
  %820 = icmp ne i8 %819, 0
  br i1 %820, label %b152, label %b153

b158:
  %821 = load i16, ptr %32, !tbaa !2
  %822 = getelementptr i8, ptr %774, i16 -4
  %823 = load i16, ptr %822
  %824 = icmp ult i16 %821, %823
  br i1 %824, label %b161, label %b12, !prof !30

b159:
  br label %b160

b160:
  %825 = load i8, ptr %31, !tbaa !2, !range !21
  %826 = icmp ne i8 %825, 0
  br i1 %826, label %b164, label %b163

b161:
  %827 = mul i16 %821, 6
  %828 = getelementptr inbounds i8, ptr %774, i16 %827
  %829 = load i16, ptr %33, !tbaa !2
  store i16 %829, ptr %828
  %830 = load i16, ptr %32, !tbaa !2
  %831 = getelementptr i8, ptr %774, i16 -4
  %832 = load i16, ptr %831
  %833 = icmp ult i16 %830, %832
  br i1 %833, label %b162, label %b12, !prof !30

b162:
  %834 = mul i16 %830, 6
  %835 = getelementptr inbounds i8, ptr %774, i16 %834
  %836 = getelementptr i8, ptr %835, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %836, ptr %34, i16 2, i1 false)
  br label %b160

b163:
  %837 = getelementptr i8, ptr %774, i16 -2
  %838 = load i16, ptr %837
  %839 = add i16 %838, 1
  %840 = getelementptr i8, ptr %774, i16 -2
  store i16 %839, ptr %840
  br label %b164

b164:
  %841 = load i16, ptr %32, !tbaa !2
  %842 = getelementptr i8, ptr %774, i16 -4
  %843 = load i16, ptr %842
  %844 = icmp ult i16 %841, %843
  br i1 %844, label %b165, label %b12, !prof !30

b165:
  %845 = mul i16 %841, 6
  %846 = getelementptr inbounds i8, ptr %774, i16 %845
  %847 = getelementptr i8, ptr %846, i16 4
  store i8 1, ptr %847
  br label %b122

b166:
  %848 = getelementptr i8, ptr %695, i16 -4
  %849 = load i16, ptr %848
  %850 = sub i16 %849, 1
  store i16 %850, ptr %25, !tbaa !2
  %851 = load i16, ptr %28, !tbaa !2
  %852 = load i16, ptr %25, !tbaa !2
  %853 = and i16 %851, %852
  store i16 %853, ptr %27, !tbaa !2
  br label %b169

b167:
  br label %b168

b168:
  %854 = load i8, ptr %26, !tbaa !2, !range !22
  %855 = icmp ne i8 %854, 0
  br i1 %855, label %b179, label %b58, !prof !30

b169:
  %856 = load i16, ptr %27, !tbaa !2
  %857 = getelementptr i8, ptr %695, i16 -4
  %858 = load i16, ptr %857
  %859 = icmp ult i16 %856, %858
  br i1 %859, label %b172, label %b12, !prof !30

b170:
  %860 = load i16, ptr %27, !tbaa !2
  %861 = getelementptr i8, ptr %695, i16 -4
  %862 = load i16, ptr %861
  %863 = icmp ult i16 %860, %862
  br i1 %863, label %b177, label %b12, !prof !30

b171:
  br label %b168

b172:
  %864 = mul i16 %856, 6
  %865 = getelementptr inbounds i8, ptr %695, i16 %864
  %866 = load i16, ptr %865
  %867 = icmp ne i16 %866, 0
  br i1 %867, label %b170, label %b171

b173:
  store i8 1, ptr %26, !tbaa !2
  br label %b171

b174:
  br label %b175

b175:
  %868 = load i16, ptr %27, !tbaa !2
  %869 = add i16 %868, 1
  %870 = load i16, ptr %25, !tbaa !2
  %871 = and i16 %869, %870
  store i16 %871, ptr %27, !tbaa !2
  br label %b169

b176:
  %872 = load i16, ptr %27, !tbaa !2
  %873 = getelementptr i8, ptr %695, i16 -4
  %874 = load i16, ptr %873
  %875 = icmp ult i16 %872, %874
  br i1 %875, label %b178, label %b12, !prof !30

b177:
  %876 = mul i16 %860, 6
  %877 = getelementptr inbounds i8, ptr %695, i16 %876
  %878 = load i16, ptr %877
  %879 = load i16, ptr %28, !tbaa !2
  %880 = icmp eq i16 %878, %879
  br i1 %880, label %b176, label %b174

b178:
  %881 = mul i16 %872, 6
  %882 = getelementptr inbounds i8, ptr %695, i16 %881
  %883 = getelementptr i8, ptr %882, i16 2
  %884 = load i8, ptr %883
  %885 = load i8, ptr %29, !tbaa !2
  %886 = call cc 1005 addrspace(1) i8 @Suit.eq(i8 zeroext %884, i8 zeroext %885)
  %887 = icmp ne i8 %886, 0
  br i1 %887, label %b173, label %b174

b179:
  %888 = load i16, ptr %27, !tbaa !2
  %889 = getelementptr i8, ptr %695, i16 -4
  %890 = load i16, ptr %889
  %891 = icmp ult i16 %888, %890
  br i1 %891, label %b180, label %b12, !prof !30

b180:
  %892 = mul i16 %888, 6
  %893 = getelementptr inbounds i8, ptr %695, i16 %892
  %894 = getelementptr i8, ptr %893, i16 4
  %895 = load i16, ptr %894
  store i16 %895, ptr %24, !tbaa !2
  %896 = load ptr, ptr %41, !tbaa !2
  %897 = getelementptr i8, ptr %896, i16 -2
  %898 = load i16, ptr %897
  store i16 %898, ptr %23, !tbaa !2
  %899 = load ptr, ptr %41, !tbaa !2
  store i8 12, ptr %22, !tbaa !2
  %900 = getelementptr inbounds i8, ptr %22, i16 1
  store i8 0, ptr %900, !tbaa !2
  %901 = addrspacecast ptr %22 to ptr addrspace(1)
  %902 = call cc 1005 addrspace(1) i16 @Card.hash(ptr addrspace(1) %901)
  %903 = or i16 %902, 1
  store i16 %903, ptr %21, !tbaa !2
  store i16 0, ptr %20, !tbaa !2
  store i8 0, ptr %19, !tbaa !2
  %904 = getelementptr i8, ptr %899, i16 -4
  %905 = load i16, ptr %904
  %906 = icmp ne i16 %905, 0
  br i1 %906, label %b181, label %b182

b181:
  %907 = getelementptr i8, ptr %899, i16 -4
  %908 = load i16, ptr %907
  %909 = sub i16 %908, 1
  store i16 %909, ptr %18, !tbaa !2
  %910 = load i16, ptr %21, !tbaa !2
  %911 = load i16, ptr %18, !tbaa !2
  %912 = and i16 %910, %911
  store i16 %912, ptr %20, !tbaa !2
  br label %b184

b182:
  br label %b183

b183:
  %913 = load i8, ptr %19, !tbaa !2, !range !23
  store i8 %913, ptr %17, !tbaa !2
  %914 = getelementptr i8, ptr @$str11, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %914)
  %915 = load i16, ptr %24, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %915)
  %916 = getelementptr i8, ptr @$str12, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %916)
  %917 = load i16, ptr %23, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %917)
  %918 = getelementptr i8, ptr @$str13, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %918)
  %919 = load i8, ptr %17, !tbaa !2, !range !24
  call cc 1005 addrspace(1) void @N$PB(i8 %919)
  call cc 1005 addrspace(1) void @N$PN()
  %920 = getelementptr i8, ptr @$str1, i16 6
  store ptr %920, ptr %16, !tbaa !2
  store i16 0, ptr %15, !tbaa !2
  store i16 40, ptr %14, !tbaa !2
  br label %b194

b184:
  %921 = load i16, ptr %20, !tbaa !2
  %922 = getelementptr i8, ptr %899, i16 -4
  %923 = load i16, ptr %922
  %924 = icmp ult i16 %921, %923
  br i1 %924, label %b187, label %b12, !prof !30

b185:
  %925 = load i16, ptr %20, !tbaa !2
  %926 = getelementptr i8, ptr %899, i16 -4
  %927 = load i16, ptr %926
  %928 = icmp ult i16 %925, %927
  br i1 %928, label %b192, label %b12, !prof !30

b186:
  br label %b183

b187:
  %929 = mul i16 %921, 6
  %930 = getelementptr inbounds i8, ptr %899, i16 %929
  %931 = load i16, ptr %930
  %932 = icmp ne i16 %931, 0
  br i1 %932, label %b185, label %b186

b188:
  store i8 1, ptr %19, !tbaa !2
  br label %b186

b189:
  br label %b190

b190:
  %933 = load i16, ptr %20, !tbaa !2
  %934 = add i16 %933, 1
  %935 = load i16, ptr %18, !tbaa !2
  %936 = and i16 %934, %935
  store i16 %936, ptr %20, !tbaa !2
  br label %b184

b191:
  %937 = load i16, ptr %20, !tbaa !2
  %938 = getelementptr i8, ptr %899, i16 -4
  %939 = load i16, ptr %938
  %940 = icmp ult i16 %937, %939
  br i1 %940, label %b193, label %b12, !prof !30

b192:
  %941 = mul i16 %925, 6
  %942 = getelementptr inbounds i8, ptr %899, i16 %941
  %943 = load i16, ptr %942
  %944 = load i16, ptr %21, !tbaa !2
  %945 = icmp eq i16 %943, %944
  br i1 %945, label %b191, label %b189

b193:
  %946 = mul i16 %937, 6
  %947 = getelementptr inbounds i8, ptr %899, i16 %946
  %948 = getelementptr i8, ptr %947, i16 2
  %949 = addrspacecast ptr %948 to ptr addrspace(1)
  %950 = addrspacecast ptr %22 to ptr addrspace(1)
  %951 = call cc 1005 addrspace(1) i8 @Card.eq(ptr addrspace(1) %949, ptr addrspace(1) %950)
  %952 = icmp ne i8 %951, 0
  br i1 %952, label %b188, label %b189

b194:
  %953 = load i16, ptr %15, !tbaa !2
  %954 = load i16, ptr %14, !tbaa !2
  %955 = icmp slt i16 %953, %954
  br i1 %955, label %b195, label %b197

b195:
  %956 = load ptr, ptr %16, !tbaa !2
  %957 = call cc 1005 addrspace(1) ptr @N$DRES(ptr %956, i16 6)
  store ptr %957, ptr %16, !tbaa !2
  %958 = load i16, ptr %15, !tbaa !2
  store i16 %958, ptr %13, !tbaa !2
  %959 = load i16, ptr %13, !tbaa !2
  %960 = call cc 1005 addrspace(1) i16 @i16.hash(i16 %959)
  %961 = or i16 %960, 1
  store i16 %961, ptr %12, !tbaa !2
  store i16 0, ptr %11, !tbaa !2
  store i8 0, ptr %10, !tbaa !2
  %962 = getelementptr i8, ptr %957, i16 -4
  %963 = load i16, ptr %962
  %964 = icmp ne i16 %963, 0
  br i1 %964, label %b198, label %b199

b196:
  %965 = load i16, ptr %15, !tbaa !2
  %966 = add nsw i16 %965, 1
  store i16 %966, ptr %15, !tbaa !2
  br label %b194

b197:
  %967 = load ptr, ptr %16, !tbaa !2
  store ptr null, ptr %16, !tbaa !2
  store ptr %967, ptr %8, !tbaa !2
  store i16 37, ptr %7, !tbaa !2
  %968 = load ptr, ptr %8, !tbaa !2
  %969 = getelementptr i8, ptr %968, i16 -2
  %970 = load i16, ptr %969
  call cc 1005 addrspace(1) void @N$PU2(i16 %970)
  %971 = getelementptr i8, ptr @$str14, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %971)
  %972 = load i16, ptr %7, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %972)
  %973 = getelementptr i8, ptr @$str15, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %973)
  %974 = load ptr, ptr %8, !tbaa !2
  %975 = addrspacecast ptr %7 to ptr addrspace(1)
  %976 = load i16, ptr addrspace(1) %975, !tbaa !2
  %977 = call cc 1005 addrspace(1) i16 @i16.hash(i16 %976)
  %978 = or i16 %977, 1
  store i16 %978, ptr %6, !tbaa !2
  store i16 0, ptr %5, !tbaa !2
  store i8 0, ptr %4, !tbaa !2
  %979 = getelementptr i8, ptr %974, i16 -4
  %980 = load i16, ptr %979
  %981 = icmp ne i16 %980, 0
  br i1 %981, label %b219, label %b220

b198:
  %982 = getelementptr i8, ptr %957, i16 -4
  %983 = load i16, ptr %982
  %984 = sub i16 %983, 1
  store i16 %984, ptr %9, !tbaa !2
  %985 = load i16, ptr %12, !tbaa !2
  %986 = load i16, ptr %9, !tbaa !2
  %987 = and i16 %985, %986
  store i16 %987, ptr %11, !tbaa !2
  br label %b201

b199:
  br label %b200

b200:
  %988 = load i8, ptr %10, !tbaa !2, !range !25
  %989 = icmp ne i8 %988, 0
  br i1 %989, label %b212, label %b211

b201:
  %990 = load i16, ptr %11, !tbaa !2
  %991 = getelementptr i8, ptr %957, i16 -4
  %992 = load i16, ptr %991
  %993 = icmp ult i16 %990, %992
  br i1 %993, label %b204, label %b12, !prof !30

b202:
  %994 = load i16, ptr %11, !tbaa !2
  %995 = getelementptr i8, ptr %957, i16 -4
  %996 = load i16, ptr %995
  %997 = icmp ult i16 %994, %996
  br i1 %997, label %b209, label %b12, !prof !30

b203:
  br label %b200

b204:
  %998 = mul i16 %990, 6
  %999 = getelementptr inbounds i8, ptr %957, i16 %998
  %1000 = load i16, ptr %999
  %1001 = icmp ne i16 %1000, 0
  br i1 %1001, label %b202, label %b203

b205:
  store i8 1, ptr %10, !tbaa !2
  br label %b203

b206:
  br label %b207

b207:
  %1002 = load i16, ptr %11, !tbaa !2
  %1003 = add i16 %1002, 1
  %1004 = load i16, ptr %9, !tbaa !2
  %1005 = and i16 %1003, %1004
  store i16 %1005, ptr %11, !tbaa !2
  br label %b201

b208:
  %1006 = load i16, ptr %11, !tbaa !2
  %1007 = getelementptr i8, ptr %957, i16 -4
  %1008 = load i16, ptr %1007
  %1009 = icmp ult i16 %1006, %1008
  br i1 %1009, label %b210, label %b12, !prof !30

b209:
  %1010 = mul i16 %994, 6
  %1011 = getelementptr inbounds i8, ptr %957, i16 %1010
  %1012 = load i16, ptr %1011
  %1013 = load i16, ptr %12, !tbaa !2
  %1014 = icmp eq i16 %1012, %1013
  br i1 %1014, label %b208, label %b206

b210:
  %1015 = mul i16 %1006, 6
  %1016 = getelementptr inbounds i8, ptr %957, i16 %1015
  %1017 = getelementptr i8, ptr %1016, i16 2
  %1018 = load i16, ptr %1017
  %1019 = load i16, ptr %13, !tbaa !2
  %1020 = call cc 1005 addrspace(1) i8 @i16.eq(i16 %1018, i16 %1019)
  %1021 = icmp ne i8 %1020, 0
  br i1 %1021, label %b205, label %b206

b211:
  %1022 = load i16, ptr %11, !tbaa !2
  %1023 = getelementptr i8, ptr %957, i16 -4
  %1024 = load i16, ptr %1023
  %1025 = icmp ult i16 %1022, %1024
  br i1 %1025, label %b214, label %b12, !prof !30

b212:
  br label %b213

b213:
  %1026 = load i8, ptr %10, !tbaa !2, !range !26
  %1027 = icmp ne i8 %1026, 0
  br i1 %1027, label %b217, label %b216

b214:
  %1028 = mul i16 %1022, 6
  %1029 = getelementptr inbounds i8, ptr %957, i16 %1028
  %1030 = load i16, ptr %12, !tbaa !2
  store i16 %1030, ptr %1029
  %1031 = load i16, ptr %11, !tbaa !2
  %1032 = getelementptr i8, ptr %957, i16 -4
  %1033 = load i16, ptr %1032
  %1034 = icmp ult i16 %1031, %1033
  br i1 %1034, label %b215, label %b12, !prof !30

b215:
  %1035 = mul i16 %1031, 6
  %1036 = getelementptr inbounds i8, ptr %957, i16 %1035
  %1037 = load i16, ptr %13, !tbaa !2
  %1038 = getelementptr i8, ptr %1036, i16 2
  store i16 %1037, ptr %1038
  br label %b213

b216:
  %1039 = getelementptr i8, ptr %957, i16 -2
  %1040 = load i16, ptr %1039
  %1041 = add i16 %1040, 1
  %1042 = getelementptr i8, ptr %957, i16 -2
  store i16 %1041, ptr %1042
  br label %b217

b217:
  %1043 = load i16, ptr %11, !tbaa !2
  %1044 = getelementptr i8, ptr %957, i16 -4
  %1045 = load i16, ptr %1044
  %1046 = icmp ult i16 %1043, %1045
  br i1 %1046, label %b218, label %b12, !prof !30

b218:
  %1047 = mul i16 %1043, 6
  %1048 = getelementptr inbounds i8, ptr %957, i16 %1047
  %1049 = load i16, ptr %15, !tbaa !2
  %1050 = load i16, ptr %15, !tbaa !2
  %1051 = mul i16 %1049, %1050
  %1052 = getelementptr i8, ptr %1048, i16 4
  store i16 %1051, ptr %1052
  br label %b196

b219:
  %1053 = getelementptr i8, ptr %974, i16 -4
  %1054 = load i16, ptr %1053
  %1055 = sub i16 %1054, 1
  store i16 %1055, ptr %3, !tbaa !2
  %1056 = load i16, ptr %6, !tbaa !2
  %1057 = load i16, ptr %3, !tbaa !2
  %1058 = and i16 %1056, %1057
  store i16 %1058, ptr %5, !tbaa !2
  br label %b222

b220:
  br label %b221

b221:
  %1059 = load i8, ptr %4, !tbaa !2, !range !27
  %1060 = icmp ne i8 %1059, 0
  br i1 %1060, label %b232, label %b58, !prof !30

b222:
  %1061 = load i16, ptr %5, !tbaa !2
  %1062 = getelementptr i8, ptr %974, i16 -4
  %1063 = load i16, ptr %1062
  %1064 = icmp ult i16 %1061, %1063
  br i1 %1064, label %b225, label %b12, !prof !30

b223:
  %1065 = load i16, ptr %5, !tbaa !2
  %1066 = getelementptr i8, ptr %974, i16 -4
  %1067 = load i16, ptr %1066
  %1068 = icmp ult i16 %1065, %1067
  br i1 %1068, label %b230, label %b12, !prof !30

b224:
  br label %b221

b225:
  %1069 = mul i16 %1061, 6
  %1070 = getelementptr inbounds i8, ptr %974, i16 %1069
  %1071 = load i16, ptr %1070
  %1072 = icmp ne i16 %1071, 0
  br i1 %1072, label %b223, label %b224

b226:
  store i8 1, ptr %4, !tbaa !2
  br label %b224

b227:
  br label %b228

b228:
  %1073 = load i16, ptr %5, !tbaa !2
  %1074 = add i16 %1073, 1
  %1075 = load i16, ptr %3, !tbaa !2
  %1076 = and i16 %1074, %1075
  store i16 %1076, ptr %5, !tbaa !2
  br label %b222

b229:
  %1077 = load i16, ptr %5, !tbaa !2
  %1078 = getelementptr i8, ptr %974, i16 -4
  %1079 = load i16, ptr %1078
  %1080 = icmp ult i16 %1077, %1079
  br i1 %1080, label %b231, label %b12, !prof !30

b230:
  %1081 = mul i16 %1065, 6
  %1082 = getelementptr inbounds i8, ptr %974, i16 %1081
  %1083 = load i16, ptr %1082
  %1084 = load i16, ptr %6, !tbaa !2
  %1085 = icmp eq i16 %1083, %1084
  br i1 %1085, label %b229, label %b227

b231:
  %1086 = mul i16 %1077, 6
  %1087 = getelementptr inbounds i8, ptr %974, i16 %1086
  %1088 = getelementptr i8, ptr %1087, i16 2
  %1089 = load i16, ptr %1088
  %1090 = load i16, ptr addrspace(1) %975, !tbaa !2
  %1091 = call cc 1005 addrspace(1) i8 @i16.eq(i16 %1089, i16 %1090)
  %1092 = icmp ne i8 %1091, 0
  br i1 %1092, label %b226, label %b227

b232:
  %1093 = load i16, ptr %5, !tbaa !2
  %1094 = getelementptr i8, ptr %974, i16 -4
  %1095 = load i16, ptr %1094
  %1096 = icmp ult i16 %1093, %1095
  br i1 %1096, label %b233, label %b12, !prof !30

b233:
  %1097 = mul i16 %1093, 6
  %1098 = getelementptr inbounds i8, ptr %974, i16 %1097
  %1099 = getelementptr i8, ptr %1098, i16 4
  %1100 = load i16, ptr %1099
  call cc 1005 addrspace(1) void @N$PI2(i16 %1100)
  call cc 1005 addrspace(1) void @N$PN()
  %1101 = load ptr, ptr %8, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %1101)
  %1102 = load ptr, ptr %16, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %1102)
  %1103 = load ptr, ptr %41, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %1103)
  %1104 = load ptr, ptr %42, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %1104)
  %1105 = load ptr, ptr %43, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %1105)
  %1106 = load ptr, ptr %54, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %1106)
  %1107 = load ptr, ptr %55, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %1107)
  %1108 = load ptr, ptr %93, !tbaa !2
  %1109 = icmp ne ptr %1108, null
  br i1 %1109, label %b235, label %b234

b234:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %1108)
  %1110 = load ptr, ptr %94, !tbaa !2
  %1111 = icmp ne ptr %1110, null
  br i1 %1111, label %b240, label %b239

b235:
  %1112 = getelementptr i8, ptr %1108, i16 -4
  %1113 = load i16, ptr %1112
  store i16 0, ptr %2, !tbaa !2
  br label %b236

b236:
  %1114 = load i16, ptr %2, !tbaa !2
  %1115 = icmp ult i16 %1114, %1113
  br i1 %1115, label %b238, label %b237

b237:
  br label %b234

b238:
  %1116 = mul i16 %1114, 6
  %1117 = getelementptr inbounds i8, ptr %1108, i16 %1116
  %1118 = getelementptr i8, ptr %1117, i16 2
  %1119 = load ptr, ptr %1118
  call cc 1005 addrspace(1) void @N$BDRP(ptr %1119)
  %1120 = add i16 %1114, 1
  store i16 %1120, ptr %2, !tbaa !2
  br label %b236

b239:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %1110)
  %1121 = load ptr, ptr %95, !tbaa !2
  %1122 = icmp ne ptr %1121, null
  br i1 %1122, label %b245, label %b244

b240:
  %1123 = getelementptr i8, ptr %1110, i16 -4
  %1124 = load i16, ptr %1123
  store i16 0, ptr %1, !tbaa !2
  br label %b241

b241:
  %1125 = load i16, ptr %1, !tbaa !2
  %1126 = icmp ult i16 %1125, %1124
  br i1 %1126, label %b243, label %b242

b242:
  br label %b239

b243:
  %1127 = mul i16 %1125, 6
  %1128 = getelementptr inbounds i8, ptr %1110, i16 %1127
  %1129 = getelementptr i8, ptr %1128, i16 2
  %1130 = load ptr, ptr %1129
  call cc 1005 addrspace(1) void @N$BDRP(ptr %1130)
  %1131 = add i16 %1125, 1
  store i16 %1131, ptr %1, !tbaa !2
  br label %b241

b244:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %1121)
  ret i16 0

b245:
  %1132 = getelementptr i8, ptr %1121, i16 -4
  %1133 = load i16, ptr %1132
  store i16 0, ptr %0, !tbaa !2
  br label %b246

b246:
  %1134 = load i16, ptr %0, !tbaa !2
  %1135 = icmp ult i16 %1134, %1133
  br i1 %1135, label %b248, label %b247

b247:
  br label %b244

b248:
  %1136 = mul i16 %1134, 2
  %1137 = getelementptr inbounds i8, ptr %1121, i16 %1136
  %1138 = load ptr, ptr %1137
  call cc 1005 addrspace(1) void @N$BDRP(ptr %1138)
  %1139 = add i16 %1134, 1
  store i16 %1139, ptr %0, !tbaa !2
  br label %b246
}

define internal cc 1005 i8 @i16.eq(i16 %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = icmp eq i16 %0, %1
  %3 = zext i1 %2 to i8
  ret i8 %3
}

define internal cc 1005 i16 @i16.hash(i16 %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  ret i16 %0
}

define internal cc 1005 i8 @Card.eq(ptr addrspace(1) nonnull dereferenceable(2) readonly noalias nocapture %0, ptr addrspace(1) nonnull dereferenceable(2) readonly noalias nocapture %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca i8
  %3 = load i8, ptr addrspace(1) %0
  %4 = load i8, ptr addrspace(1) %1
  %5 = call cc 1005 addrspace(1) i8 @u8.eq(i8 zeroext %3, i8 zeroext %4)
  store i8 %5, ptr %2, !tbaa !2
  %6 = icmp ne i8 %5, 0
  br i1 %6, label %b2, label %b3

b2:
  %7 = getelementptr i8, ptr addrspace(1) %0, i16 1
  %8 = load i8, ptr addrspace(1) %7
  %9 = getelementptr i8, ptr addrspace(1) %1, i16 1
  %10 = load i8, ptr addrspace(1) %9
  %11 = call cc 1005 addrspace(1) i8 @Suit.eq(i8 zeroext %8, i8 zeroext %10)
  store i8 %11, ptr %2, !tbaa !2
  br label %b3

b3:
  %12 = load i8, ptr %2, !tbaa !2, !range !28
  ret i8 %12
}

define internal cc 1005 i8 @u8.eq(i8 %0, i8 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = zext i8 %0 to i16
  %3 = zext i8 %1 to i16
  %4 = icmp eq i16 %2, %3
  %5 = zext i1 %4 to i8
  ret i8 %5
}

define internal cc 1005 i16 @Card.hash(ptr addrspace(1) nonnull dereferenceable(2) readonly noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i16
  store i16 0, ptr %1, !tbaa !2
  %2 = load i16, ptr %1, !tbaa !2
  %3 = mul i16 %2, 31
  %4 = load i8, ptr addrspace(1) %0
  %5 = call cc 1005 addrspace(1) i16 @u8.hash(i8 zeroext %4)
  %6 = add i16 %3, %5
  store i16 %6, ptr %1, !tbaa !2
  %7 = load i16, ptr %1, !tbaa !2
  %8 = mul i16 %7, 31
  %9 = getelementptr i8, ptr addrspace(1) %0, i16 1
  %10 = load i8, ptr addrspace(1) %9
  %11 = call cc 1005 addrspace(1) i16 @Suit.hash(i8 zeroext %10)
  %12 = add i16 %8, %11
  store i16 %12, ptr %1, !tbaa !2
  %13 = load i16, ptr %1, !tbaa !2
  ret i16 %13
}

define internal cc 1005 i16 @u8.hash(i8 %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = zext i8 %0 to i16
  ret i16 %1
}

define internal cc 1005 i8 @Suit.eq(i8 %0, i8 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = icmp eq i8 %0, %1
  %3 = zext i1 %2 to i8
  ret i8 %3
}

define internal cc 1005 i16 @Suit.hash(i8 %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = zext i8 %0 to i16
  ret i16 %1
}

define internal cc 1005 i8 @string.eq(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2, i16 %3, i16 %4, ptr addrspace(1) noalias readonly nocapture %5) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %6 = alloca [8 x i8]
  %7 = alloca [8 x i8]
  store i16 %0, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %1, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %2, ptr %9, !tbaa !2
  %10 = addrspacecast ptr %7 to ptr addrspace(1)
  store i16 %3, ptr %6, !tbaa !2
  %11 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %4, ptr %11, !tbaa !2
  %12 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %5, ptr %12, !tbaa !2
  %13 = addrspacecast ptr %6 to ptr addrspace(1)
  %14 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %10, ptr addrspace(1) %13)
  %15 = icmp eq i8 %14, 0
  %16 = zext i1 %15 to i8
  ret i8 %16
}

define internal cc 1005 i16 @string.hash(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca [8 x i8]
  store i16 %0, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %1, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %2, ptr %7, !tbaa !2
  %8 = addrspacecast ptr %5 to ptr addrspace(1)
  store i16 5381, ptr %4, !tbaa !2
  %9 = load i16, ptr addrspace(1) %8
  store i16 0, ptr %3, !tbaa !2
  br label %b2

b2:
  %10 = load i16, ptr %3, !tbaa !2
  %11 = icmp ult i16 %10, %9
  br i1 %11, label %b3, label %b5

b3:
  %12 = getelementptr i8, ptr addrspace(1) %8, i16 4
  %13 = load ptr addrspace(1), ptr addrspace(1) %12, !tbaa !2
  %14 = getelementptr inbounds i8, ptr addrspace(1) %13, i16 %10
  %15 = load i16, ptr %4, !tbaa !2
  %16 = mul i16 %15, 33
  %17 = load i8, ptr addrspace(1) %14
  %18 = zext i8 %17 to i16
  %19 = xor i16 %16, %18
  store i16 %19, ptr %4, !tbaa !2
  br label %b4

b4:
  %20 = load i16, ptr %3, !tbaa !2
  %21 = add i16 %20, 1
  store i16 %21, ptr %3, !tbaa !2
  br label %b2

b5:
  %22 = load i16, ptr %4, !tbaa !2
  ret i16 %22
}

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 ptr @N$DRES(ptr, i16) addrspace(1)

declare cc 1005 ptr @N$BCLN(ptr, i16) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$EKEY() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PB(i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

!0 = !{!"llrm hir"}
!1 = !{!"place", !5, i64 0}
!2 = !{!1, !1, i64 0}
!3 = !{!"allocation", !5, i64 0}
!4 = !{!3, !3, i64 0}
!5 = !{!"referent", !0, i64 0}
!6 = !{!5, !5, i64 0}
!7 = !{!"absolute", !0, i64 0}
!8 = !{!7, !7, i64 0}
!9 = !{i8 0, i8 2}
!10 = !{i8 0, i8 2}
!11 = !{i8 0, i8 2}
!12 = !{i8 0, i8 2}
!13 = !{i8 0, i8 2}
!14 = !{i8 0, i8 2}
!15 = !{i8 0, i8 2}
!16 = !{i8 0, i8 2}
!17 = !{i8 0, i8 2}
!18 = !{i8 0, i8 2}
!19 = !{i8 0, i8 2}
!20 = !{i8 0, i8 2}
!21 = !{i8 0, i8 2}
!22 = !{i8 0, i8 2}
!23 = !{i8 0, i8 2}
!24 = !{i8 0, i8 2}
!25 = !{i8 0, i8 2}
!26 = !{i8 0, i8 2}
!27 = !{i8 0, i8 2}
!28 = !{i8 0, i8 2}
!29 = !{!"branch_weights", i32 1, i32 1048575}
!30 = !{!"branch_weights", i32 1048575, i32 1}
