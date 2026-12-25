target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [17 x i8] c"\08\00\0A\00\0A\00VALUES.DAT\00"
@$str3 = internal constant [17 x i8] c"\08\00\0A\00\0A\00no entries\00"
@$str4 = internal constant [13 x i8] c"\08\00\06\00\06\00first=\00"
@$str5 = internal constant [19 x i8] c"\08\00\0C\00\0C\00, remaining=\00"
@$str6 = internal constant [24 x i8] c"\08\00\11\00\11\00 positive, width=\00"
@$str7 = internal constant [12 x i8] c"\08\00\05\00\05\00width\00"

define internal cc 1005 i16 @std.io.handle_of(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2, i8 %3, i8 %4) addrspace(1) nearcode noipa runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %5 = alloca [80 x i8]
  call void @llvm.memset.p0.i16(ptr nonnull align 1 %5, i8 0, i16 80, i1 false)
  %6 = addrspacecast ptr %5 to ptr addrspace(5)
  %7 = addrspacecast ptr %5 to ptr addrspace(1)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !30)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !32)
  %8 = icmp eq i16 %0, 0
  br i1 %8, label %28, label %9

9:
  %10 = getelementptr i8, ptr addrspace(1) %2, i16 %0
  %11 = sub i16 0, %0
  br label %12

12:
  %13 = phi i16 [ %11, %9 ], [ %math, %18 ]
  %14 = phi i16 [ %19, %18 ], [ 0, %9 ]
  %15 = icmp ult i16 %14, 79
  br i1 %15, label %22, label %18

16:
  %17 = icmp ult i16 %19, 80
  br i1 %17, label %28, label %21, !prof !21

18:
  %19 = phi i16 [ %27, %22 ], [ %14, %12 ]
  %20 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %13, i16 1)
  %math = extractvalue { i16, i1 } %20, 0
  %ov = extractvalue { i16, i1 } %20, 1
  br i1 %ov, label %16, label %12

21:
  tail call cc 1005 addrspace(1) void @N$EBND(), !noalias !33
  unreachable

22:
  %23 = getelementptr i8, ptr addrspace(1) %10, i16 %13
  %24 = load i8, ptr addrspace(1) %23, !noalias !34, !alias.scope !35
  %25 = getelementptr inbounds i8, ptr %5, i16 %14
  %26 = addrspacecast ptr %25 to ptr addrspace(5)
  store i8 %24, ptr addrspace(5) %26, !noalias !35, !alias.scope !34
  %27 = add nuw nsw i16 %14, 1
  br label %18

28:
  %29 = phi i16 [ %19, %16 ], [ 0, %b1 ]
  %30 = getelementptr inbounds nuw i8, ptr addrspace(5) %6, i16 %29
  store i8 0, ptr addrspace(5) %30, !noalias !35, !alias.scope !34
  %31 = icmp eq i8 %4, 0
  br i1 %31, label %b7, label %b6

b6:
  %32 = call addrspace(1) i16 @LL$CREATE(ptr addrspace(1) %7)
  br label %b8

b7:
  %33 = call addrspace(1) i16 @LL$OPEN(ptr addrspace(1) %7, i8 zeroext %3)
  br label %b8

b8:
  %34 = phi i16 [ %32, %b6 ], [ %33, %b7 ]
  ret i16 %34
}

define cc 1005 range(i16 0, 2) i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca [8 x i8]
  %2 = alloca [8 x i8]
  %3 = alloca [8 x i8]
  %4 = alloca [8 x i8]
  %5 = alloca [136 x i8], align 2
  call void @llvm.lifetime.start.p0(i64 134, ptr nonnull %5)
  %6 = tail call cc 1005 addrspace(1) i16 @std.io.handle_of(i16 10, i16 10, ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6) to ptr addrspace(1)), i8 zeroext 0, i8 0)
  %7 = icmp slt i16 %6, 0
  br i1 %7, label %140, label %8

8:
  %insert.ext1 = zext nneg i16 %6 to i32
  store i32 %insert.ext1, ptr %5, align 2
  %sroa_idx7 = getelementptr inbounds nuw i8, ptr %5, i16 4
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %sroa_idx7, i8 0, i16 132, i1 false)
  %9 = addrspacecast ptr %5 to ptr addrspace(5)
  %10 = addrspacecast ptr %5 to ptr addrspace(1)
  %11 = getelementptr inbounds nuw i8, ptr addrspace(1) %10, i16 2
  %12 = addrspacecast ptr %4 to ptr addrspace(1)
  br label %13

13:
  %14 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %8 ], [ %112, %111 ]
  call void @llvm.experimental.noalias.scope.decl(metadata !72)
  br label %15

15:
  %16 = phi i1 [ false, %51 ], [ true, %13 ]
  %17 = phi ptr [ %54, %51 ], [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %13 ]
  br label %18

18:
  %19 = phi i1 [ false, %43 ], [ %16, %15 ]
  %20 = getelementptr inbounds i8, ptr %5, i16 130
  %21 = addrspacecast ptr %20 to ptr addrspace(5)
  %22 = load i16, ptr addrspace(5) %21, !alias.scope !73
  %23 = getelementptr inbounds i8, ptr %5, i16 132
  %24 = addrspacecast ptr %23 to ptr addrspace(5)
  %25 = load i16, ptr addrspace(5) %24, !alias.scope !73
  %26 = icmp eq i16 %22, %25
  br i1 %26, label %27, label %32

27:
  %28 = addrspacecast ptr %5 to ptr addrspace(5)
  %29 = load i16, ptr addrspace(5) %28, !alias.scope !73
  %30 = call addrspace(1) i32 @LL$READ(i16 %29, ptr addrspace(1) nonnull %11, i16 128)
  %31 = icmp slt i32 %30, 0
  br i1 %31, label %59, label %34

32:
  %33 = icmp ult i16 %22, 128
  br i1 %33, label %43, label %42, !prof !21

34:
  %35 = icmp eq i32 %30, 0
  br i1 %35, label %60, label %36

36:
  %37 = getelementptr inbounds i8, ptr %5, i16 130
  %38 = addrspacecast ptr %37 to ptr addrspace(5)
  store i16 0, ptr addrspace(5) %38, !alias.scope !73
  %39 = trunc i32 %30 to i16
  %40 = getelementptr inbounds i8, ptr %5, i16 132
  %41 = addrspacecast ptr %40 to ptr addrspace(5)
  store i16 %39, ptr addrspace(5) %41, !alias.scope !73
  br label %43

42:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

43:
  %44 = phi i16 [ 0, %36 ], [ %22, %32 ]
  %45 = getelementptr inbounds i8, ptr addrspace(5) %9, i16 %44
  %46 = getelementptr inbounds i8, ptr addrspace(5) %45, i16 2
  %47 = load i8, ptr addrspace(5) %46, !alias.scope !73
  %48 = add nuw nsw i16 %44, 1
  %49 = getelementptr inbounds i8, ptr addrspace(5) %9, i16 130
  store i16 %48, ptr addrspace(5) %49, !alias.scope !73
  switch i8 %47, label %51 [
    i8 10, label %50
    i8 13, label %18
  ]

50:
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  br label %62

51:
  %52 = getelementptr i8, ptr %17, i16 -4
  %53 = load i16, ptr %52
  %54 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %17, i16 1, i16 1)
  %55 = getelementptr inbounds i8, ptr %54, i16 %53
  store i8 %47, ptr %55
  %56 = getelementptr i8, ptr %54, i16 -4
  %57 = load i16, ptr %56
  %58 = getelementptr inbounds i8, ptr %54, i16 %57
  store i8 0, ptr %58
  br label %15

59:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %17)
  br label %141

60:
  %61 = select i1 %19, ptr %17, ptr null
  call cc 1005 addrspace(1) void @N$BDRP(ptr %61)
  br i1 %19, label %141, label %62

62:
  %63 = getelementptr i8, ptr %17, i16 -4
  %64 = load i16, ptr %63
  %65 = icmp eq i16 %64, 0
  br i1 %65, label %111, label %66

66:
  call void @llvm.experimental.noalias.scope.decl(metadata !74)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %4)
  br label %75

67:
  %68 = add nuw i16 %76, 1
  %exitcond2 = icmp eq i16 %68, %64
  br i1 %exitcond2, label %69, label %75

69:
  %70 = phi i16 [ %64, %67 ], [ %76, %75 ]
  %71 = addrspacecast ptr %17 to ptr addrspace(1)
  %72 = add i16 %70, 1
  %73 = icmp ult i16 %72, %64
  br i1 %73, label %80, label %87

74:
  call cc 1005 addrspace(1) void @N$EBND(), !noalias !75
  unreachable

75:
  %76 = phi i16 [ 0, %66 ], [ %68, %67 ]
  %77 = getelementptr inbounds i8, ptr %17, i16 %76
  %78 = load i8, ptr %77, !alias.scope !75
  %79 = icmp eq i8 %78, 61
  br i1 %79, label %69, label %67

80:
  %81 = getelementptr inbounds i8, ptr %17, i16 %72
  %82 = load i8, ptr %81, !alias.scope !75
  %83 = freeze i8 %82
  %84 = icmp eq i8 %83, 45
  %85 = add i16 %70, 2
  %86 = select i1 %84, i16 %85, i16 %72
  br label %87

87:
  %88 = phi i1 [ %84, %80 ], [ false, %69 ]
  %89 = phi i16 [ %86, %80 ], [ %72, %69 ]
  %90 = icmp ne i16 %70, 0
  %91 = icmp ult i16 %89, %64
  %92 = and i1 %90, %91
  br i1 %92, label %93, label %113

93:
  %94 = sub i16 %89, %64
  %95 = getelementptr i8, ptr %17, i16 %64
  br label %98

96:
  %97 = icmp ugt i16 %70, %64
  br i1 %97, label %74, label %115, !prof !26

98:
  %99 = phi i16 [ %94, %93 ], [ %math, %105 ]
  %100 = phi i16 [ %109, %105 ], [ 0, %93 ]
  %101 = getelementptr i8, ptr %95, i16 %99
  %102 = load i8, ptr %101, !alias.scope !75
  %103 = add i8 %102, -58
  %104 = icmp ult i8 %103, -10
  br i1 %104, label %113, label %105

105:
  %106 = mul i16 %100, 10
  %107 = zext nneg i8 %102 to i16
  %108 = add i16 %106, -48
  %109 = add i16 %108, %107
  %110 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %99, i16 1)
  %math = extractvalue { i16, i1 } %110, 0
  %ov = extractvalue { i16, i1 } %110, 1
  br i1 %ov, label %96, label %98

111:
  %112 = phi ptr [ %14, %62 ], [ %123, %115 ]
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %17)
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  br label %13

113:
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %4)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %17)
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  %114 = icmp eq ptr %14, null
  br i1 %114, label %126, label %129

115:
  store i16 %70, ptr %4, !tbaa !2, !noalias !75
  %116 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %70, ptr %116, !tbaa !2, !noalias !75
  %117 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %71, ptr %117, !tbaa !2, !noalias !75
  %118 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %12)
  %119 = sub i16 0, %109
  %120 = select i1 %88, i16 %119, i16 %109
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %4)
  %121 = getelementptr i8, ptr %14, i16 -4
  %122 = load i16, ptr %121
  %123 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %14, i16 1, i16 4)
  %124 = shl i16 %122, 2
  %125 = getelementptr inbounds i8, ptr %123, i16 %124
  store ptr %118, ptr %125, align 1
  %sroa_idx1 = getelementptr inbounds nuw i8, ptr %125, i16 2
  store i16 %120, ptr %sroa_idx1, align 1
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  br label %111

126:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %14)
  %127 = load i16, ptr addrspace(5) %9
  %128 = call addrspace(1) i16 @LL$CLOSE(i16 %127)
  br label %140

129:
  %130 = getelementptr i8, ptr %14, i16 -4
  %131 = load i16, ptr %130
  %132 = icmp eq i16 %131, 0
  br i1 %132, label %126, label %133

133:
  br label %134

134:
  %135 = phi ptr [ %14, %133 ], [ %139, %134 ]
  %136 = phi i16 [ %131, %133 ], [ %138, %134 ]
  %137 = load ptr, ptr %135
  call cc 1005 addrspace(1) void @N$BDRP(ptr %137)
  %138 = add i16 %136, -1
  %139 = getelementptr i8, ptr %135, i16 4
  %exitcond21 = icmp eq i16 %138, 0
  br i1 %exitcond21, label %126, label %134

140:
  call void @llvm.lifetime.end.p0(i64 134, ptr nonnull %5)
  br label %320

141:
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  %142 = load i16, ptr addrspace(5) %9
  %143 = call addrspace(1) i16 @LL$CLOSE(i16 %142)
  call void @llvm.lifetime.end.p0(i64 134, ptr nonnull %5)
  %144 = getelementptr i8, ptr %14, i16 -4
  %145 = load i16, ptr %144
  %146 = icmp eq i16 %145, 0
  br i1 %146, label %261, label %147

147:
  %148 = addrspacecast ptr %3 to ptr addrspace(1)
  %149 = addrspacecast ptr %2 to ptr addrspace(1)
  br label %150

150:
  %151 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %147 ], [ %191, %190 ]
  %152 = phi i16 [ 0, %147 ], [ %192, %190 ]
  %153 = shl i16 %152, 2
  %154 = getelementptr inbounds i8, ptr %14, i16 %153
  %155 = getelementptr i8, ptr %154, i16 2
  %156 = load i16, ptr %155
  %157 = icmp sgt i16 %156, 0
  br i1 %157, label %162, label %190

158:
  %159 = getelementptr i8, ptr %14, i16 -4
  %160 = load i16, ptr %159
  %161 = icmp eq i16 %160, 0
  br i1 %161, label %261, label %258

162:
  %163 = call cc 1005 addrspace(1) ptr @N$DRES(ptr %151, i16 6)
  %164 = getelementptr inbounds i8, ptr %14, i16 %153
  %165 = load ptr, ptr %164
  %166 = call cc 1005 addrspace(1) ptr @N$BCLN(ptr %165, i16 1)
  %167 = getelementptr i8, ptr %166, i16 -4
  %168 = load i16, ptr %167
  %169 = addrspacecast ptr %166 to ptr addrspace(1)
  call void @llvm.experimental.noalias.scope.decl(metadata !76)
  %170 = icmp eq i16 %168, 0
  br i1 %170, label %185, label %171

171:
  %172 = mul i16 %168, -1
  %173 = getelementptr i8, ptr %166, i16 %168
  br label %174

174:
  %175 = phi i16 [ %172, %171 ], [ %math1, %174 ]
  %176 = phi i16 [ %181, %174 ], [ 5381, %171 ]
  %177 = getelementptr i8, ptr %173, i16 %175
  %178 = mul i16 %176, 33
  %179 = load i8, ptr %177, !alias.scope !77
  %180 = zext i8 %179 to i16
  %181 = xor i16 %178, %180
  %182 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %175, i16 1)
  %math1 = extractvalue { i16, i1 } %182, 0
  %ov1 = extractvalue { i16, i1 } %182, 1
  br i1 %ov1, label %183, label %174

183:
  %184 = or i16 %181, 1
  br label %185

185:
  %186 = phi i16 [ 5381, %162 ], [ %184, %183 ]
  %187 = getelementptr i8, ptr %163, i16 -4
  %188 = load i16, ptr %187
  %189 = icmp eq i16 %188, 0
  br i1 %189, label %196, label %193

190:
  %191 = phi ptr [ %163, %246 ], [ %151, %150 ]
  %192 = add nuw i16 %152, 1
  %exitcond3 = icmp eq i16 %192, %145
  br i1 %exitcond3, label %158, label %150

193:
  %194 = add i16 %188, -1
  %195 = and i16 %194, %186
  br label %197

196:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

197:
  %198 = phi i16 [ %205, %204 ], [ %188, %193 ]
  %199 = phi i16 [ %207, %204 ], [ %195, %193 ]
  %200 = mul i16 %199, 6
  %201 = getelementptr inbounds i8, ptr %163, i16 %200
  %202 = load i16, ptr %201
  %203 = icmp eq i16 %202, 0
  br i1 %203, label %229, label %209

204:
  %205 = phi i16 [ %228, %226 ], [ %198, %209 ]
  %206 = add nuw i16 %199, 1
  %207 = and i16 %206, %194
  %208 = icmp ult i16 %207, %205
  br i1 %208, label %197, label %196, !prof !68

209:
  %210 = icmp eq i16 %202, %186
  br i1 %210, label %211, label %204

211:
  %212 = getelementptr i8, ptr %163, i16 %200
  %213 = getelementptr i8, ptr %212, i16 2
  %214 = load ptr, ptr %213
  %215 = getelementptr i8, ptr %214, i16 -4
  %216 = load i16, ptr %215
  %217 = addrspacecast ptr %214 to ptr addrspace(1)
  %218 = getelementptr i8, ptr %166, i16 -4
  %219 = load i16, ptr %218
  call void @llvm.experimental.noalias.scope.decl(metadata !78)
  call void @llvm.experimental.noalias.scope.decl(metadata !79)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %3)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %2)
  store i16 %216, ptr %3, !tbaa !2, !noalias !80
  %220 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %216, ptr %220, !tbaa !2, !noalias !80
  %221 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %217, ptr %221, !tbaa !2, !noalias !80
  store i16 %219, ptr %2, !tbaa !2, !noalias !80
  %222 = getelementptr inbounds i8, ptr %2, i16 2
  store i16 %219, ptr %222, !tbaa !2, !noalias !80
  %223 = getelementptr inbounds i8, ptr %2, i16 4
  store ptr addrspace(1) %169, ptr %223, !tbaa !2, !noalias !80
  %224 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %148, ptr addrspace(1) %149)
  %225 = icmp eq i8 %224, 0
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %2)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %3)
  br i1 %225, label %241, label %226

226:
  %227 = getelementptr i8, ptr %163, i16 -4
  %228 = load i16, ptr %227
  br label %204

229:
  %230 = icmp ult i16 %199, %198
  br i1 %230, label %231, label %196, !prof !21

231:
  store i16 %186, ptr %201
  %232 = getelementptr i8, ptr %163, i16 -4
  %233 = load i16, ptr %232
  %234 = icmp ult i16 %199, %233
  br i1 %234, label %235, label %196, !prof !21

235:
  %236 = getelementptr i8, ptr %201, i16 2
  %237 = load ptr, ptr %236
  call cc 1005 addrspace(1) void @N$BDRP(ptr %237)
  store ptr %166, ptr %236
  %238 = getelementptr i8, ptr %163, i16 -2
  %239 = load i16, ptr %238
  %240 = add i16 %239, 1
  store i16 %240, ptr %238
  br label %241

241:
  %242 = phi ptr [ null, %235 ], [ %166, %211 ]
  %243 = getelementptr i8, ptr %163, i16 -4
  %244 = load i16, ptr %243
  %245 = icmp ult i16 %199, %244
  br i1 %245, label %246, label %196, !prof !21

246:
  %247 = getelementptr i8, ptr %14, i16 %153
  %248 = getelementptr i8, ptr %247, i16 2
  %249 = load i16, ptr %248
  %250 = getelementptr i8, ptr %201, i16 4
  store i16 %249, ptr %250
  call cc 1005 addrspace(1) void @N$BDRP(ptr %242)
  br label %190

251:
  %252 = phi ptr [ %262, %261 ], [ %191, %258 ]
  call cc 1005 addrspace(1) void @N$PN()
  %253 = getelementptr i8, ptr %252, i16 -2
  %254 = load i16, ptr %253
  call cc 1005 addrspace(1) void @N$PU2(i16 %254)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  %255 = getelementptr i8, ptr %252, i16 -4
  %256 = load i16, ptr %255
  %257 = icmp eq i16 %256, 0
  br i1 %257, label %268, label %263

258:
  %259 = add i16 %160, -1
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  %260 = load ptr, ptr %14
  call cc 1005 addrspace(1) void @N$PS(ptr %260)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  call cc 1005 addrspace(1) void @N$PU2(i16 %259)
  br label %251

261:
  %262 = phi ptr [ %191, %158 ], [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %141 ]
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  br label %251

263:
  %264 = add i16 %256, -1
  %265 = and i16 %264, 29987
  %266 = addrspacecast ptr %1 to ptr addrspace(1)
  %267 = addrspacecast ptr %0 to ptr addrspace(1)
  br label %269

268:
  call cc 1005 addrspace(1) void @N$EKEY()
  unreachable

269:
  %270 = phi i16 [ %256, %263 ], [ %276, %275 ]
  %271 = phi i16 [ %265, %263 ], [ %278, %275 ]
  %272 = mul i16 %271, 6
  %273 = getelementptr inbounds i8, ptr %252, i16 %272
  %274 = load i16, ptr %273
  switch i16 %274, label %275 [
    i16 0, label %268
    i16 29987, label %280
  ]

275:
  %276 = phi i16 [ %293, %280 ], [ %270, %269 ]
  %277 = add nuw i16 %271, 1
  %278 = and i16 %277, %264
  %279 = icmp ult i16 %278, %276
  br i1 %279, label %269, label %196, !prof !70

280:
  %281 = getelementptr i8, ptr %252, i16 %272
  %282 = getelementptr i8, ptr %281, i16 2
  %283 = load ptr, ptr %282
  %284 = getelementptr i8, ptr %283, i16 -4
  %285 = load i16, ptr %284
  %286 = addrspacecast ptr %283 to ptr addrspace(1)
  call void @llvm.experimental.noalias.scope.decl(metadata !81)
  call void @llvm.experimental.noalias.scope.decl(metadata !82)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %1)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %0)
  store i16 %285, ptr %1, !tbaa !2, !noalias !83
  %287 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 %285, ptr %287, !tbaa !2, !noalias !83
  %288 = getelementptr inbounds i8, ptr %1, i16 4
  store ptr addrspace(1) %286, ptr %288, !tbaa !2, !noalias !83
  store i32 327685, ptr %0
  %289 = getelementptr inbounds i8, ptr %0, i16 4
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6) to ptr addrspace(1)), ptr %289, !tbaa !2, !noalias !83
  %290 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %266, ptr addrspace(1) %267)
  %291 = icmp eq i8 %290, 0
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %0)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %1)
  %292 = getelementptr i8, ptr %252, i16 -4
  %293 = load i16, ptr %292
  br i1 %291, label %294, label %275

294:
  %295 = icmp ult i16 %271, %293
  br i1 %295, label %298, label %196, !prof !21

296:
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %252)
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  %297 = icmp eq ptr %14, null
  br i1 %297, label %308, label %309

298:
  %299 = getelementptr i8, ptr %273, i16 4
  %300 = load i16, ptr %299
  call cc 1005 addrspace(1) void @N$PI2(i16 %300)
  call cc 1005 addrspace(1) void @N$PN()
  br label %301

301:
  %302 = phi i16 [ %307, %301 ], [ 0, %298 ]
  %303 = mul i16 %302, 6
  %304 = getelementptr inbounds i8, ptr %252, i16 %303
  %305 = getelementptr i8, ptr %304, i16 2
  %306 = load ptr, ptr %305
  call cc 1005 addrspace(1) void @N$BDRP(ptr %306)
  %307 = add nuw i16 %302, 1
  %exitcond4 = icmp eq i16 %307, %293
  br i1 %exitcond4, label %296, label %301

308:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %14)
  br label %320

309:
  %310 = getelementptr i8, ptr %14, i16 -4
  %311 = load i16, ptr %310
  %312 = icmp eq i16 %311, 0
  br i1 %312, label %308, label %313

313:
  br label %314

314:
  %315 = phi ptr [ %14, %313 ], [ %319, %314 ]
  %316 = phi i16 [ %311, %313 ], [ %318, %314 ]
  %317 = load ptr, ptr %315
  call cc 1005 addrspace(1) void @N$BDRP(ptr %317)
  %318 = add i16 %316, -1
  %319 = getelementptr i8, ptr %315, i16 4
  %exitcond5 = icmp eq i16 %318, 0
  br i1 %exitcond5, label %308, label %314

320:
  %321 = phi i16 [ 1, %140 ], [ 0, %308 ]
  ret i16 %321
}

declare i32 @LL$WRITE_FILE(i16, ptr addrspace(1), i16) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare i16 @LL$CREATE(ptr addrspace(1)) addrspace(1)

declare i16 @LL$OPEN(ptr addrspace(1), i8) addrspace(1)

declare i32 @LL$READ(i16, ptr addrspace(1), i16) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare i16 @LL$CLOSE(i16) addrspace(1)

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 ptr @N$DRES(ptr, i16) addrspace(1)

declare cc 1005 ptr @N$BCLN(ptr, i16) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$EKEY() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

declare void @llvm.memset.p1.i16(ptr addrspace(1) nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare { i16, i1 } @llvm.uadd.with.overflow.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
!20 = !{!"branch_weights", i32 1, i32 1048575}
!21 = !{!"branch_weights", i32 1048575, i32 1}
!22 = !{i8 0, i8 2}
!23 = !{i8 0, i8 3}
!24 = !{i8 0, i8 2}
!25 = !{i8 0, i8 2}
!26 = !{!"branch_weights", i32 1, i32 1048575}
!27 = !{!"branch_weights", i32 1, i32 1048575}
!28 = distinct !{!28, !"inlined"}
!29 = distinct !{!29, !28, !"inlined: argument 0"}
!30 = !{!29}
!31 = distinct !{!31, !28, !"inlined: argument 1"}
!32 = !{!31}
!33 = !{!29, !31}
!34 = !{!31}
!35 = !{!29}
!36 = distinct !{!36, !"inlined"}
!37 = distinct !{!37, !36, !"inlined: argument 0"}
!38 = !{!37}
!39 = !{!37}
!40 = distinct !{!40, !"inlined"}
!41 = distinct !{!41, !40, !"inlined: argument 0"}
!42 = !{!41}
!43 = !{!41}
!44 = distinct !{!44, !"inlined"}
!45 = distinct !{!45, !44, !"inlined: argument 0"}
!46 = !{!45}
!47 = distinct !{!47, !44, !"inlined: argument 1"}
!48 = !{!47}
!49 = !{!45, !47}
!50 = distinct !{!50, !"inlined"}
!51 = distinct !{!51, !50, !"inlined: argument 0"}
!52 = !{!51}
!53 = distinct !{!53, !50, !"inlined: argument 1"}
!54 = !{!53}
!55 = !{!51, !53}
!56 = distinct !{!56, !"inlined"}
!57 = distinct !{!57, !56, !"inlined: argument 0"}
!58 = !{!57}
!59 = !{!57}
!60 = !{!66}
!61 = !{!66}
!62 = !{!64}
!63 = !{!64}
!64 = distinct !{!64, !65, !"inlined: argument 0"}
!65 = distinct !{!65, !"inlined"}
!66 = distinct !{!66, !67, !"inlined: argument 0"}
!67 = distinct !{!67, !"inlined"}
!68 = !{!"branch_weights", i32 134217473, i32 127}
!69 = !{!"branch_weights", i32 127, i32 1}
!70 = !{!"branch_weights", i32 134217473, i32 127}
!71 = !{!"branch_weights", i32 127, i32 1}
!72 = !{!94}
!73 = !{!94}
!74 = !{!92}
!75 = !{!92}
!76 = !{!90}
!77 = !{!90}
!78 = !{!87}
!79 = !{!88}
!80 = !{!87, !88}
!81 = !{!84}
!82 = !{!85}
!83 = !{!84, !85}
!84 = distinct !{!84, !86, !"inlined: argument 0"}
!85 = distinct !{!85, !86, !"inlined: argument 1"}
!86 = distinct !{!86, !"inlined"}
!87 = distinct !{!87, !89, !"inlined: argument 0"}
!88 = distinct !{!88, !89, !"inlined: argument 1"}
!89 = distinct !{!89, !"inlined"}
!90 = distinct !{!90, !91, !"inlined: argument 0"}
!91 = distinct !{!91, !"inlined"}
!92 = distinct !{!92, !93, !"inlined: argument 0"}
!93 = distinct !{!93, !"inlined"}
!94 = distinct !{!94, !95, !"inlined: argument 0"}
!95 = distinct !{!95, !"inlined"}
