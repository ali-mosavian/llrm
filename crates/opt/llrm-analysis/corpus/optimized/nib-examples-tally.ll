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

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca [8 x i8]
  %2 = alloca [8 x i8]
  %3 = alloca [8 x i8]
  %4 = alloca [8 x i8]
  %5 = alloca [8 x i8]
  %6 = alloca [8 x i8]
  %7 = alloca [8 x i8]
  %8 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 9, i16 2)
  store ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6), ptr %8
  %9 = getelementptr inbounds nuw i8, ptr %8, i16 2
  store ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6), ptr %9
  %10 = getelementptr inbounds nuw i8, ptr %8, i16 4
  store ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6), ptr %10
  %11 = getelementptr inbounds nuw i8, ptr %8, i16 6
  store ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6), ptr %11
  %12 = getelementptr inbounds nuw i8, ptr %8, i16 8
  store ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6), ptr %12
  %13 = getelementptr inbounds nuw i8, ptr %8, i16 10
  store ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6), ptr %13
  %14 = getelementptr inbounds nuw i8, ptr %8, i16 12
  store ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6), ptr %14
  %15 = getelementptr inbounds nuw i8, ptr %8, i16 14
  store ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6), ptr %15
  %16 = getelementptr inbounds nuw i8, ptr %8, i16 16
  store ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6), ptr %16
  %17 = getelementptr i8, ptr %8, i16 -4
  %18 = load i16, ptr %17
  %19 = icmp eq i16 %18, 0
  br i1 %19, label %25, label %20

20:
  %21 = addrspacecast ptr %7 to ptr addrspace(1)
  %22 = addrspacecast ptr %6 to ptr addrspace(1)
  %23 = addrspacecast ptr %5 to ptr addrspace(1)
  %24 = addrspacecast ptr %4 to ptr addrspace(1)
  br label %b3

25:
  %26 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %b1 ], [ %34, %b43 ]
  %27 = getelementptr i8, ptr %26, i16 -4
  %28 = load i16, ptr %27
  %29 = icmp eq i16 %28, 0
  br i1 %29, label %b58, label %165

b3:
  %30 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %20 ], [ %34, %b43 ]
  %31 = phi i16 [ 0, %20 ], [ %161, %b43 ]
  %32 = shl i16 %31, 1
  %33 = getelementptr inbounds i8, ptr %8, i16 %32
  %34 = call cc 1005 addrspace(1) ptr @N$DRES(ptr nonnull %30, i16 6)
  %35 = load ptr, ptr %33
  %36 = call cc 1005 addrspace(1) ptr @N$BCLN(ptr %35, i16 1)
  %37 = getelementptr i8, ptr %36, i16 -4
  %38 = load i16, ptr %37
  %39 = addrspacecast ptr %36 to ptr addrspace(1)
  call void @llvm.experimental.noalias.scope.decl(metadata !64)
  %40 = icmp eq i16 %38, 0
  br i1 %40, label %55, label %41

41:
  %42 = mul i16 %38, -1
  %43 = getelementptr i8, ptr %36, i16 %38
  br label %44

44:
  %45 = phi i16 [ %42, %41 ], [ %math, %44 ]
  %46 = phi i16 [ %51, %44 ], [ 5381, %41 ]
  %47 = getelementptr i8, ptr %43, i16 %45
  %48 = mul i16 %46, 33
  %49 = load i8, ptr %47, !alias.scope !65
  %50 = zext i8 %49 to i16
  %51 = xor i16 %48, %50
  %52 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %45, i16 1)
  %math = extractvalue { i16, i1 } %52, 0
  %ov = extractvalue { i16, i1 } %52, 1
  br i1 %ov, label %53, label %44

53:
  %54 = or i16 %51, 1
  br label %55

55:
  %56 = phi i16 [ 5381, %b3 ], [ %54, %53 ]
  %57 = getelementptr i8, ptr %34, i16 -4
  %58 = load i16, ptr %57
  %59 = icmp eq i16 %58, 0
  br i1 %59, label %b12, label %60

60:
  %61 = add i16 %58, -1
  %62 = and i16 %56, %61
  br label %b13

b12:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b13:
  %63 = phi i16 [ %69, %b16 ], [ %58, %60 ]
  %64 = phi i16 [ %71, %b16 ], [ %62, %60 ]
  %65 = mul i16 %64, 6
  %66 = getelementptr inbounds i8, ptr %34, i16 %65
  %67 = load i16, ptr %66
  %68 = icmp eq i16 %67, 0
  br i1 %68, label %b20, label %b18

b16:
  %69 = phi i16 [ %90, %88 ], [ %63, %b18 ]
  %70 = add nuw i16 %64, 1
  %71 = and i16 %70, %61
  %72 = icmp ult i16 %71, %69
  br i1 %72, label %b13, label %b12, !prof !66

b18:
  %73 = icmp eq i16 %67, %56
  br i1 %73, label %b19, label %b16

b19:
  %74 = getelementptr i8, ptr %34, i16 %65
  %75 = getelementptr i8, ptr %74, i16 2
  %76 = load ptr, ptr %75
  %77 = getelementptr i8, ptr %76, i16 -4
  %78 = load i16, ptr %77
  %79 = addrspacecast ptr %76 to ptr addrspace(1)
  %80 = getelementptr i8, ptr %36, i16 -4
  %81 = load i16, ptr %80
  call void @llvm.experimental.noalias.scope.decl(metadata !58)
  call void @llvm.experimental.noalias.scope.decl(metadata !60)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %7)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %6)
  store i16 %78, ptr %7, !tbaa !2, !noalias !61
  %82 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %78, ptr %82, !tbaa !2, !noalias !61
  %83 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %79, ptr %83, !tbaa !2, !noalias !61
  store i16 %81, ptr %6, !tbaa !2, !noalias !61
  %84 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %81, ptr %84, !tbaa !2, !noalias !61
  %85 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %39, ptr %85, !tbaa !2, !noalias !61
  %86 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %21, ptr addrspace(1) %22)
  %87 = icmp eq i8 %86, 0
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %6)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %7)
  br i1 %87, label %b26, label %88

88:
  %89 = getelementptr i8, ptr %34, i16 -4
  %90 = load i16, ptr %89
  br label %b16

b20:
  %91 = icmp ult i16 %64, %63
  br i1 %91, label %b23, label %b12, !prof !30

b23:
  %92 = mul i16 %64, 6
  %93 = getelementptr inbounds i8, ptr %34, i16 %92
  store i16 %56, ptr %93
  %94 = getelementptr i8, ptr %34, i16 -4
  %95 = load i16, ptr %94
  %96 = icmp ult i16 %64, %95
  br i1 %96, label %b25, label %b12, !prof !30

b25:
  %97 = getelementptr i8, ptr %34, i16 %92
  %98 = getelementptr i8, ptr %97, i16 2
  %99 = load ptr, ptr %98
  call cc 1005 addrspace(1) void @N$BDRP(ptr %99)
  store ptr %36, ptr %98
  %100 = getelementptr i8, ptr %34, i16 -2
  %101 = load i16, ptr %100
  %102 = add i16 %101, 1
  store i16 %102, ptr %100
  br label %b26

b26:
  %103 = phi ptr [ null, %b25 ], [ %36, %b19 ]
  %104 = getelementptr i8, ptr %34, i16 -4
  %105 = load i16, ptr %104
  %106 = icmp ult i16 %64, %105
  br i1 %106, label %b27, label %b12, !prof !30

b27:
  %107 = mul i16 %64, 6
  %108 = getelementptr inbounds i8, ptr %8, i16 %32
  %109 = load ptr, ptr %108
  %110 = getelementptr i8, ptr %109, i16 -4
  %111 = load i16, ptr %110
  %112 = addrspacecast ptr %109 to ptr addrspace(1)
  call void @llvm.experimental.noalias.scope.decl(metadata !54)
  %113 = icmp eq i16 %111, 0
  br i1 %113, label %128, label %114

114:
  %115 = mul i16 %111, -1
  %116 = getelementptr i8, ptr %109, i16 %111
  br label %117

117:
  %118 = phi i16 [ %115, %114 ], [ %math1, %117 ]
  %119 = phi i16 [ %124, %117 ], [ 5381, %114 ]
  %120 = getelementptr i8, ptr %116, i16 %118
  %121 = mul i16 %119, 33
  %122 = load i8, ptr %120, !alias.scope !55
  %123 = zext i8 %122 to i16
  %124 = xor i16 %121, %123
  %125 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %118, i16 1)
  %math1 = extractvalue { i16, i1 } %125, 0
  %ov1 = extractvalue { i16, i1 } %125, 1
  br i1 %ov1, label %126, label %117

126:
  %127 = or i16 %124, 1
  br label %128

128:
  %129 = phi i16 [ 5381, %b27 ], [ %127, %126 ]
  %130 = add i16 %105, -1
  %131 = and i16 %129, %130
  br label %b34

b34:
  %132 = phi i16 [ %138, %b37 ], [ %105, %128 ]
  %133 = phi i16 [ %140, %b37 ], [ %131, %128 ]
  %134 = mul i16 %133, 6
  %135 = getelementptr inbounds i8, ptr %34, i16 %134
  %136 = load i16, ptr %135
  %137 = icmp eq i16 %136, 0
  br i1 %137, label %b43, label %b39

b37:
  %138 = phi i16 [ %156, %b40 ], [ %132, %b39 ]
  %139 = add nuw i16 %133, 1
  %140 = and i16 %139, %130
  %141 = icmp ult i16 %140, %138
  br i1 %141, label %b34, label %b12, !prof !68

b39:
  %142 = icmp eq i16 %136, %129
  br i1 %142, label %b40, label %b37

b40:
  %143 = getelementptr i8, ptr %34, i16 %134
  %144 = getelementptr i8, ptr %143, i16 2
  %145 = load ptr, ptr %144
  %146 = getelementptr i8, ptr %145, i16 -4
  %147 = load i16, ptr %146
  %148 = addrspacecast ptr %145 to ptr addrspace(1)
  call void @llvm.experimental.noalias.scope.decl(metadata !48)
  call void @llvm.experimental.noalias.scope.decl(metadata !50)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %5)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %4)
  store i16 %147, ptr %5, !tbaa !2, !noalias !51
  %149 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %147, ptr %149, !tbaa !2, !noalias !51
  %150 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %148, ptr %150, !tbaa !2, !noalias !51
  store i16 %111, ptr %4, !tbaa !2, !noalias !51
  %151 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %111, ptr %151, !tbaa !2, !noalias !51
  %152 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %112, ptr %152, !tbaa !2, !noalias !51
  %153 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %23, ptr addrspace(1) %24)
  %154 = icmp eq i8 %153, 0
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %4)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %5)
  %155 = getelementptr i8, ptr %34, i16 -4
  %156 = load i16, ptr %155
  br i1 %154, label %b41, label %b37

b41:
  %157 = icmp ult i16 %133, %156
  br i1 %157, label %b44, label %b12, !prof !30

b43:
  %158 = phi i16 [ %164, %b44 ], [ 1, %b34 ]
  %159 = getelementptr i8, ptr %34, i16 %107
  %160 = getelementptr i8, ptr %159, i16 4
  store i16 %158, ptr %160
  call cc 1005 addrspace(1) void @N$BDRP(ptr %103)
  %161 = add nuw i16 %31, 1
  %exitcond4 = icmp eq i16 %161, %18
  br i1 %exitcond4, label %25, label %b3

b44:
  %162 = getelementptr i8, ptr %135, i16 4
  %163 = load i16, ptr %162
  %164 = add i16 %163, 1
  br label %b43

165:
  %166 = add i16 %28, -1
  %167 = and i16 %166, 25309
  %168 = addrspacecast ptr %3 to ptr addrspace(1)
  %169 = addrspacecast ptr %2 to ptr addrspace(1)
  br label %b51

b51:
  %170 = phi i16 [ %28, %165 ], [ %175, %b54 ]
  %171 = phi i16 [ %167, %165 ], [ %177, %b54 ]
  %172 = mul i16 %171, 6
  %173 = getelementptr inbounds i8, ptr %26, i16 %172
  %174 = load i16, ptr %173
  switch i16 %174, label %b54 [
    i16 0, label %b58
    i16 25309, label %b57
  ]

b54:
  %175 = phi i16 [ %191, %b57 ], [ %170, %b51 ]
  %176 = add nuw i16 %171, 1
  %177 = and i16 %176, %166
  %178 = icmp ult i16 %177, %175
  br i1 %178, label %b51, label %b12, !prof !70

b57:
  %179 = getelementptr i8, ptr %26, i16 %172
  %180 = getelementptr i8, ptr %179, i16 2
  %181 = load ptr, ptr %180
  %182 = getelementptr i8, ptr %181, i16 -4
  %183 = load i16, ptr %182
  %184 = addrspacecast ptr %181 to ptr addrspace(1)
  call void @llvm.experimental.noalias.scope.decl(metadata !42)
  call void @llvm.experimental.noalias.scope.decl(metadata !44)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %3)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %2)
  store i16 %183, ptr %3, !tbaa !2, !noalias !45
  %185 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %183, ptr %185, !tbaa !2, !noalias !45
  %186 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %184, ptr %186, !tbaa !2, !noalias !45
  store i32 196611, ptr %2
  %187 = getelementptr inbounds i8, ptr %2, i16 4
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6) to ptr addrspace(1)), ptr %187, !tbaa !2, !noalias !45
  %188 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %168, ptr addrspace(1) %169)
  %189 = icmp eq i8 %188, 0
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %2)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %3)
  %190 = getelementptr i8, ptr %26, i16 -4
  %191 = load i16, ptr %190
  br i1 %189, label %b59, label %b54

b58:
  call cc 1005 addrspace(1) void @N$EKEY()
  unreachable

b59:
  %192 = icmp ult i16 %171, %191
  br i1 %192, label %193, label %b12, !prof !30

193:
  %194 = getelementptr i8, ptr %173, i16 4
  %195 = load i16, ptr %194
  %196 = getelementptr i8, ptr %26, i16 -2
  %197 = load i16, ptr %196
  %198 = add i16 %191, -1
  %199 = and i16 %198, 24433
  %200 = addrspacecast ptr %1 to ptr addrspace(1)
  %201 = addrspacecast ptr %0 to ptr addrspace(1)
  br label %b67

b67:
  %202 = phi i16 [ %191, %193 ], [ %207, %b70 ]
  %203 = phi i16 [ %199, %193 ], [ %209, %b70 ]
  %204 = mul i16 %203, 6
  %205 = getelementptr inbounds i8, ptr %26, i16 %204
  %206 = load i16, ptr %205
  switch i16 %206, label %b70 [
    i16 0, label %225
    i16 24433, label %b73
  ]

b70:
  %207 = phi i16 [ %223, %b73 ], [ %202, %b67 ]
  %208 = add nuw i16 %203, 1
  %209 = and i16 %208, %198
  %210 = icmp ult i16 %209, %207
  br i1 %210, label %b67, label %b12, !prof !72

b73:
  %211 = getelementptr i8, ptr %26, i16 %204
  %212 = getelementptr i8, ptr %211, i16 2
  %213 = load ptr, ptr %212
  %214 = getelementptr i8, ptr %213, i16 -4
  %215 = load i16, ptr %214
  %216 = addrspacecast ptr %213 to ptr addrspace(1)
  call void @llvm.experimental.noalias.scope.decl(metadata !36)
  call void @llvm.experimental.noalias.scope.decl(metadata !38)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %1)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %0)
  store i16 %215, ptr %1, !tbaa !2, !noalias !39
  %217 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 %215, ptr %217, !tbaa !2, !noalias !39
  %218 = getelementptr inbounds i8, ptr %1, i16 4
  store ptr addrspace(1) %216, ptr %218, !tbaa !2, !noalias !39
  store i32 196611, ptr %0
  %219 = getelementptr inbounds i8, ptr %0, i16 4
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6) to ptr addrspace(1)), ptr %219, !tbaa !2, !noalias !39
  %220 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %200, ptr addrspace(1) %201)
  %221 = icmp eq i8 %220, 0
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %0)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %1)
  %222 = getelementptr i8, ptr %26, i16 -4
  %223 = load i16, ptr %222
  br i1 %221, label %b74, label %b70

b74:
  %224 = icmp ult i16 %203, %223
  br i1 %224, label %b77, label %b12, !prof !30

225:
  br label %b76

b76:
  %226 = phi i16 [ %238, %b77 ], [ %206, %225 ]
  call cc 1005 addrspace(1) void @N$PU2(i16 %197)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6))
  call cc 1005 addrspace(1) void @N$PI2(i16 %195)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str10, i16 6))
  call cc 1005 addrspace(1) void @N$PI2(i16 %226)
  call cc 1005 addrspace(1) void @N$PN()
  %227 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 3, i16 2)
  store i8 12, ptr %227
  %228 = getelementptr i8, ptr %227, i16 1
  store i8 0, ptr %228
  %229 = getelementptr inbounds nuw i8, ptr %227, i16 2
  store i8 3, ptr %229
  %230 = getelementptr i8, ptr %227, i16 3
  store i8 1, ptr %230
  %231 = getelementptr inbounds nuw i8, ptr %227, i16 4
  store i8 12, ptr %231
  %232 = getelementptr i8, ptr %227, i16 5
  store i8 0, ptr %232
  %233 = call cc 1005 addrspace(1) ptr @N$DRES(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 6)
  %234 = getelementptr i8, ptr %233, i16 -4
  %235 = load i16, ptr %234
  %236 = icmp eq i16 %235, 0
  br i1 %236, label %b91, label %b78

b77:
  %237 = getelementptr i8, ptr %205, i16 4
  %238 = load i16, ptr %237
  br label %b76

b78:
  %239 = add i16 %235, -1
  br label %b81

b81:
  %240 = phi i16 [ 1, %b78 ], [ %245, %b87 ]
  %241 = and i16 %240, %239
  %242 = mul i16 %241, 6
  %243 = getelementptr inbounds i8, ptr %233, i16 %242
  %244 = load i16, ptr %243
  switch i16 %244, label %b87 [
    i16 0, label %250
    i16 1, label %b90
  ]

b87:
  %245 = add nuw i16 %241, 1
  br label %b81

b90:
  %246 = getelementptr i8, ptr %233, i16 %242
  %247 = getelementptr i8, ptr %246, i16 2
  %248 = load i8, ptr %247, align 2
  %249 = icmp eq i8 %248, 0
  br i1 %249, label %b97, label %b87

250:
  br label %b91

b91:
  %.ph6 = phi i16 [ 0, %b76 ], [ %241, %250 ]
  %251 = icmp ult i16 %.ph6, %235
  br i1 %251, label %b94, label %b12, !prof !30

b94:
  %252 = mul i16 %.ph6, 6
  %253 = getelementptr inbounds i8, ptr %233, i16 %252
  store i16 1, ptr %253
  %254 = getelementptr i8, ptr %233, i16 -4
  %255 = load i16, ptr %254
  %256 = icmp ult i16 %.ph6, %255
  br i1 %256, label %b96, label %b12, !prof !30

b96:
  %257 = getelementptr i8, ptr %233, i16 %252
  %258 = getelementptr i8, ptr %257, i16 2
  store i8 0, ptr %258, align 2
  %259 = getelementptr i8, ptr %233, i16 -2
  %260 = load i16, ptr %259
  %261 = add i16 %260, 1
  store i16 %261, ptr %259
  %262 = getelementptr i8, ptr %233, i16 -4
  %263 = load i16, ptr %262
  br label %b97

b97:
  %264 = phi i16 [ %263, %b96 ], [ %235, %b90 ]
  %265 = phi i16 [ %.ph6, %b96 ], [ %241, %b90 ]
  %266 = icmp ult i16 %265, %264
  br i1 %266, label %b98, label %b12, !prof !30

b98:
  %267 = mul i16 %265, 6
  %268 = getelementptr inbounds i8, ptr %233, i16 %267
  %269 = getelementptr i8, ptr %268, i16 4
  store i16 0, ptr %269
  %270 = call cc 1005 addrspace(1) ptr @N$DRES(ptr nonnull %233, i16 6)
  %271 = getelementptr i8, ptr %270, i16 -4
  %272 = load i16, ptr %271
  %273 = icmp eq i16 %272, 0
  br i1 %273, label %b112, label %b99

b99:
  %274 = add i16 %272, -1
  br label %b102

b102:
  %275 = phi i16 [ 1, %b99 ], [ %280, %b108 ]
  %276 = and i16 %275, %274
  %277 = mul i16 %276, 6
  %278 = getelementptr inbounds i8, ptr %270, i16 %277
  %279 = load i16, ptr %278
  switch i16 %279, label %b108 [
    i16 0, label %285
    i16 1, label %b111
  ]

b108:
  %280 = add nuw i16 %276, 1
  br label %b102

b111:
  %281 = getelementptr i8, ptr %270, i16 %277
  %282 = getelementptr i8, ptr %281, i16 2
  %283 = load i8, ptr %282, align 2
  %284 = icmp eq i8 %283, 1
  br i1 %284, label %b118, label %b108

285:
  br label %b112

b112:
  %.ph7 = phi i16 [ 0, %b98 ], [ %276, %285 ]
  %286 = icmp ult i16 %.ph7, %272
  br i1 %286, label %b115, label %b12, !prof !30

b115:
  %287 = mul i16 %.ph7, 6
  %288 = getelementptr inbounds i8, ptr %270, i16 %287
  store i16 1, ptr %288
  %289 = getelementptr i8, ptr %270, i16 -4
  %290 = load i16, ptr %289
  %291 = icmp ult i16 %.ph7, %290
  br i1 %291, label %b117, label %b12, !prof !30

b117:
  %292 = getelementptr i8, ptr %270, i16 %287
  %293 = getelementptr i8, ptr %292, i16 2
  store i8 1, ptr %293, align 2
  %294 = getelementptr i8, ptr %270, i16 -2
  %295 = load i16, ptr %294
  %296 = add i16 %295, 1
  store i16 %296, ptr %294
  %297 = getelementptr i8, ptr %270, i16 -4
  %298 = load i16, ptr %297
  br label %b118

b118:
  %299 = phi i16 [ %298, %b117 ], [ %272, %b111 ]
  %300 = phi i16 [ %.ph7, %b117 ], [ %276, %b111 ]
  %301 = icmp ult i16 %300, %299
  br i1 %301, label %b119, label %b12, !prof !30

b119:
  %302 = mul i16 %300, 6
  %303 = getelementptr inbounds i8, ptr %270, i16 %302
  %304 = getelementptr i8, ptr %303, i16 4
  store i16 0, ptr %304
  %305 = getelementptr i8, ptr %227, i16 -4
  %306 = load i16, ptr %305
  %307 = icmp eq i16 %306, 0
  br i1 %307, label %b123, label %308

308:
  br label %b121

b121:
  %309 = phi i16 [ %423, %b165 ], [ 0, %308 ]
  %310 = phi ptr [ %369, %b165 ], [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %308 ]
  %311 = phi ptr [ %314, %b165 ], [ %270, %308 ]
  %312 = shl i16 %309, 1
  %313 = getelementptr inbounds i8, ptr %227, i16 %312
  %314 = call cc 1005 addrspace(1) ptr @N$DRES(ptr %311, i16 6)
  %315 = getelementptr i8, ptr %313, i16 1
  %316 = load i8, ptr %315
  %317 = zext i8 %316 to i16
  %318 = or i16 %317, 1
  %319 = getelementptr i8, ptr %314, i16 -4
  %320 = load i16, ptr %319
  %321 = icmp eq i16 %320, 0
  br i1 %321, label %b137, label %b124

b123:
  %322 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %b119 ], [ %369, %b165 ]
  %323 = phi ptr [ %270, %b119 ], [ %314, %b165 ]
  %324 = getelementptr i8, ptr %323, i16 -4
  %325 = load i16, ptr %324
  %326 = icmp eq i16 %325, 0
  br i1 %326, label %b58, label %b166

b124:
  %327 = add i16 %320, -1
  %328 = and i16 %327, %318
  %329 = mul nuw nsw i16 %328, 6
  %330 = getelementptr inbounds nuw i8, ptr %314, i16 %329
  %331 = load i16, ptr %330
  %332 = icmp eq i16 %331, 0
  br i1 %332, label %b137, label %333

333:
  br label %b135

b133:
  %334 = add i16 %342, 1
  %335 = and i16 %334, %327
  %336 = mul i16 %335, 6
  %337 = getelementptr inbounds i8, ptr %314, i16 %336
  %338 = load i16, ptr %337
  %339 = icmp eq i16 %338, 0
  br i1 %339, label %b137, label %b135

b135:
  %340 = phi i16 [ %338, %b133 ], [ %331, %333 ]
  %341 = phi i16 [ %336, %b133 ], [ %329, %333 ]
  %342 = phi i16 [ %335, %b133 ], [ %328, %333 ]
  %343 = icmp eq i16 %340, %318
  br i1 %343, label %b136, label %b133

b136:
  %344 = getelementptr inbounds i8, ptr %314, i16 %341
  %345 = getelementptr i8, ptr %344, i16 2
  %346 = load i8, ptr %345
  %347 = icmp eq i8 %346, %316
  br i1 %347, label %b143, label %b133

b137:
  %.ph8 = phi i16 [ 0, %b121 ], [ %328, %b124 ], [ %335, %b133 ]
  %348 = icmp ult i16 %.ph8, %320
  br i1 %348, label %b140, label %b12, !prof !30

b140:
  %349 = mul i16 %.ph8, 6
  %350 = getelementptr inbounds i8, ptr %314, i16 %349
  store i16 %318, ptr %350
  %351 = getelementptr i8, ptr %314, i16 -4
  %352 = load i16, ptr %351
  %353 = icmp ult i16 %.ph8, %352
  br i1 %353, label %b142, label %b12, !prof !30

b142:
  %354 = getelementptr i8, ptr %314, i16 %349
  %355 = getelementptr i8, ptr %354, i16 2
  store i8 %316, ptr %355, align 2
  %356 = getelementptr i8, ptr %314, i16 -2
  %357 = load i16, ptr %356
  %358 = add i16 %357, 1
  store i16 %358, ptr %356
  %359 = getelementptr i8, ptr %314, i16 -4
  %360 = load i16, ptr %359
  br label %b143

b143:
  %361 = phi i16 [ %360, %b142 ], [ %320, %b136 ]
  %362 = phi i16 [ %.ph8, %b142 ], [ %342, %b136 ]
  %363 = icmp ult i16 %362, %361
  br i1 %363, label %b144, label %b12, !prof !30

b144:
  %364 = mul i16 %362, 6
  %365 = getelementptr inbounds i8, ptr %314, i16 %364
  %366 = getelementptr i8, ptr %365, i16 4
  %367 = load i16, ptr %366
  %368 = add i16 %367, 1
  store i16 %368, ptr %366
  %369 = call cc 1005 addrspace(1) ptr @N$DRES(ptr %310, i16 6)
  %370 = getelementptr inbounds i8, ptr %227, i16 %312
  %371 = load i16, ptr %370, align 1
  %extract.trunc = trunc i16 %371 to i8
  %extract.shift = lshr i16 %371, 8
  %extract.trunc1 = trunc nuw i16 %extract.shift to i8
  %372 = and i16 %371, 255
  %373 = mul nuw nsw i16 %372, 31
  %374 = add nuw nsw i16 %373, %extract.shift
  %375 = or i16 %374, 1
  %376 = getelementptr i8, ptr %369, i16 -4
  %377 = load i16, ptr %376
  %378 = icmp eq i16 %377, 0
  br i1 %378, label %b158, label %b145

b145:
  %379 = add i16 %377, -1
  %380 = and i16 %375, %379
  %381 = mul nuw i16 %380, 6
  %382 = getelementptr inbounds i8, ptr %369, i16 %381
  %383 = load i16, ptr %382
  %384 = icmp eq i16 %383, 0
  br i1 %384, label %b158, label %385

385:
  br label %b156

b154:
  %386 = add i16 %394, 1
  %387 = and i16 %386, %379
  %388 = mul i16 %387, 6
  %389 = getelementptr inbounds i8, ptr %369, i16 %388
  %390 = load i16, ptr %389
  %391 = icmp eq i16 %390, 0
  br i1 %391, label %b158, label %b156

b156:
  %392 = phi i16 [ %390, %b154 ], [ %383, %385 ]
  %393 = phi i16 [ %388, %b154 ], [ %381, %385 ]
  %394 = phi i16 [ %387, %b154 ], [ %380, %385 ]
  %395 = icmp eq i16 %392, %375
  br i1 %395, label %b157, label %b154

b157:
  %396 = getelementptr inbounds i8, ptr %369, i16 %393
  %397 = getelementptr i8, ptr %396, i16 2
  %398 = load i8, ptr %397
  %399 = getelementptr i8, ptr %396, i16 3
  %400 = load i8, ptr %399
  %401 = icmp ne i8 %398, %extract.trunc
  %402 = icmp ne i8 %400, %extract.trunc1
  %403 = select i1 %401, i1 true, i1 %402
  br i1 %403, label %b154, label %b164

b158:
  %.ph9 = phi i16 [ 0, %b144 ], [ %380, %b145 ], [ %387, %b154 ]
  %404 = icmp ult i16 %.ph9, %377
  br i1 %404, label %b161, label %b12, !prof !30

b161:
  %405 = mul i16 %.ph9, 6
  %406 = getelementptr inbounds i8, ptr %369, i16 %405
  store i16 %375, ptr %406
  %407 = getelementptr i8, ptr %369, i16 -4
  %408 = load i16, ptr %407
  %409 = icmp ult i16 %.ph9, %408
  br i1 %409, label %b163, label %b12, !prof !30

b163:
  %410 = getelementptr i8, ptr %369, i16 %405
  %411 = getelementptr i8, ptr %410, i16 2
  store i16 %371, ptr %411, align 2
  %412 = getelementptr i8, ptr %369, i16 -2
  %413 = load i16, ptr %412
  %414 = add i16 %413, 1
  store i16 %414, ptr %412
  %415 = getelementptr i8, ptr %369, i16 -4
  %416 = load i16, ptr %415
  br label %b164

b164:
  %417 = phi i16 [ %416, %b163 ], [ %377, %b157 ]
  %418 = phi i16 [ %.ph9, %b163 ], [ %394, %b157 ]
  %419 = icmp ult i16 %418, %417
  br i1 %419, label %b165, label %b12, !prof !30

b165:
  %420 = mul i16 %418, 6
  %421 = getelementptr inbounds i8, ptr %369, i16 %420
  %422 = getelementptr i8, ptr %421, i16 4
  store i8 1, ptr %422
  %423 = add nuw i16 %309, 1
  %exitcond5 = icmp eq i16 %423, %306
  br i1 %exitcond5, label %b123, label %b121

b166:
  %424 = add i16 %325, -1
  br label %b169

b169:
  %425 = phi i16 [ 1, %b166 ], [ %430, %b175 ]
  %426 = and i16 %425, %424
  %427 = mul i16 %426, 6
  %428 = getelementptr inbounds i8, ptr %323, i16 %427
  %429 = load i16, ptr %428
  switch i16 %429, label %b175 [
    i16 0, label %b58
    i16 1, label %b178
  ]

b175:
  %430 = add nuw i16 %426, 1
  br label %b169

b178:
  %431 = getelementptr i8, ptr %323, i16 %427
  %432 = getelementptr i8, ptr %431, i16 2
  %433 = load i8, ptr %432, align 2
  %434 = icmp eq i8 %433, 0
  br i1 %434, label %b180, label %b175

b180:
  %435 = getelementptr i8, ptr %428, i16 4
  %436 = load i16, ptr %435
  %437 = getelementptr i8, ptr %322, i16 -2
  %438 = load i16, ptr %437
  %439 = getelementptr i8, ptr %322, i16 -4
  %440 = load i16, ptr %439
  %441 = icmp eq i16 %440, 0
  br i1 %441, label %b183, label %b181

b181:
  %442 = add i16 %440, -1
  br label %b184

b183:
  %443 = phi i8 [ 0, %b180 ], [ 0, %b184 ], [ 1, %b193 ]
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6))
  call cc 1005 addrspace(1) void @N$PI2(i16 %436)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str12, i16 6))
  call cc 1005 addrspace(1) void @N$PU2(i16 %438)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str13, i16 6))
  call cc 1005 addrspace(1) void @N$PB(i8 %443)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b195

b184:
  %444 = phi i16 [ 373, %b181 ], [ %449, %b190 ]
  %445 = and i16 %444, %442
  %446 = mul i16 %445, 6
  %447 = getelementptr inbounds i8, ptr %322, i16 %446
  %448 = load i16, ptr %447
  switch i16 %448, label %b190 [
    i16 0, label %b183
    i16 373, label %b193
  ]

b190:
  %449 = add nuw i16 %445, 1
  br label %b184

b193:
  %450 = getelementptr i8, ptr %322, i16 %446
  %451 = getelementptr i8, ptr %450, i16 2
  %452 = load i8, ptr %451, align 2
  %453 = getelementptr i8, ptr %322, i16 %446
  %454 = getelementptr i8, ptr %453, i16 3
  %455 = load i8, ptr %454
  %456 = icmp ne i8 %452, 12
  %457 = icmp ne i8 %455, 0
  %458 = select i1 %456, i1 true, i1 %457
  br i1 %458, label %b190, label %b183

b195:
  %459 = phi i16 [ 0, %b183 ], [ %512, %b218 ]
  %460 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %b183 ], [ %461, %b218 ]
  %461 = call cc 1005 addrspace(1) ptr @N$DRES(ptr nonnull %460, i16 6)
  %462 = or i16 %459, 1
  %463 = getelementptr i8, ptr %461, i16 -4
  %464 = load i16, ptr %463
  %465 = icmp eq i16 %464, 0
  br i1 %465, label %b211, label %b198

b197:
  %466 = getelementptr i8, ptr %461, i16 -2
  %467 = load i16, ptr %466
  call cc 1005 addrspace(1) void @N$PU2(i16 %467)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str14, i16 6))
  call cc 1005 addrspace(1) void @N$PI2(i16 37)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str15, i16 6))
  %468 = getelementptr i8, ptr %461, i16 -4
  %469 = load i16, ptr %468
  %470 = icmp eq i16 %469, 0
  br i1 %470, label %b58, label %b219

b198:
  %471 = add i16 %464, -1
  %472 = and i16 %462, %471
  %473 = mul nuw nsw i16 %472, 6
  %474 = getelementptr inbounds nuw i8, ptr %461, i16 %473
  %475 = load i16, ptr %474
  %476 = icmp eq i16 %475, 0
  br i1 %476, label %b211, label %477

477:
  br label %b209

b207:
  %478 = add nuw i16 %486, 1
  %479 = and i16 %478, %471
  %480 = mul i16 %479, 6
  %481 = getelementptr inbounds i8, ptr %461, i16 %480
  %482 = load i16, ptr %481
  %483 = icmp eq i16 %482, 0
  br i1 %483, label %b211, label %b209

b209:
  %484 = phi i16 [ %482, %b207 ], [ %475, %477 ]
  %485 = phi i16 [ %480, %b207 ], [ %473, %477 ]
  %486 = phi i16 [ %479, %b207 ], [ %472, %477 ]
  %487 = icmp eq i16 %484, %462
  br i1 %487, label %b210, label %b207

b210:
  %488 = getelementptr inbounds i8, ptr %461, i16 %485
  %489 = getelementptr i8, ptr %488, i16 2
  %490 = load i16, ptr %489
  %491 = icmp eq i16 %490, %459
  br i1 %491, label %b217, label %b207

b211:
  %.ph10 = phi i16 [ 0, %b195 ], [ %472, %b198 ], [ %479, %b207 ]
  %492 = icmp ult i16 %.ph10, %464
  br i1 %492, label %b214, label %b12, !prof !30

b214:
  %493 = mul i16 %.ph10, 6
  %494 = getelementptr inbounds i8, ptr %461, i16 %493
  store i16 %462, ptr %494
  %495 = getelementptr i8, ptr %461, i16 -4
  %496 = load i16, ptr %495
  %497 = icmp ult i16 %.ph10, %496
  br i1 %497, label %b216, label %b12, !prof !30

b216:
  %498 = getelementptr i8, ptr %461, i16 %493
  %499 = getelementptr i8, ptr %498, i16 2
  store i16 %459, ptr %499
  %500 = getelementptr i8, ptr %461, i16 -2
  %501 = load i16, ptr %500
  %502 = add i16 %501, 1
  store i16 %502, ptr %500
  %503 = getelementptr i8, ptr %461, i16 -4
  %504 = load i16, ptr %503
  br label %b217

b217:
  %505 = phi i16 [ %504, %b216 ], [ %464, %b210 ]
  %506 = phi i16 [ %.ph10, %b216 ], [ %486, %b210 ]
  %507 = icmp ult i16 %506, %505
  br i1 %507, label %b218, label %b12, !prof !30

b218:
  %508 = mul i16 %506, 6
  %509 = getelementptr inbounds i8, ptr %461, i16 %508
  %510 = mul nuw i16 %459, %459
  %511 = getelementptr i8, ptr %509, i16 4
  store i16 %510, ptr %511
  %512 = add nuw nsw i16 %459, 1
  %exitcond6 = icmp eq i16 %512, 40
  br i1 %exitcond6, label %b197, label %b195

b219:
  %513 = add i16 %469, -1
  br label %b222

b222:
  %514 = phi i16 [ 37, %b219 ], [ %519, %b228 ]
  %515 = and i16 %514, %513
  %516 = mul i16 %515, 6
  %517 = getelementptr inbounds i8, ptr %461, i16 %516
  %518 = load i16, ptr %517
  switch i16 %518, label %b228 [
    i16 0, label %b58
    i16 37, label %b231
  ]

b228:
  %519 = add nuw i16 %515, 1
  br label %b222

b231:
  %520 = getelementptr i8, ptr %461, i16 %516
  %521 = getelementptr i8, ptr %520, i16 2
  %522 = load i16, ptr %521
  %523 = icmp eq i16 %522, 37
  br i1 %523, label %b233, label %b228

b233:
  %524 = getelementptr i8, ptr %517, i16 4
  %525 = load i16, ptr %524
  call cc 1005 addrspace(1) void @N$PI2(i16 %525)
  call cc 1005 addrspace(1) void @N$PN()
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %461)
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %322)
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %323)
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %227)
  %526 = icmp eq ptr %26, null
  br i1 %526, label %b234, label %b235

b234:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %26)
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  %527 = icmp eq ptr %8, null
  br i1 %527, label %b244, label %b245

b235:
  %528 = getelementptr i8, ptr %26, i16 -4
  %529 = load i16, ptr %528
  %530 = icmp eq i16 %529, 0
  br i1 %530, label %b234, label %531

531:
  %532 = getelementptr i8, ptr %26, i16 2
  br label %b238

b238:
  %533 = phi ptr [ %532, %531 ], [ %537, %b238 ]
  %534 = phi i16 [ %529, %531 ], [ %536, %b238 ]
  %535 = load ptr, ptr %533
  call cc 1005 addrspace(1) void @N$BDRP(ptr %535)
  %536 = add i16 %534, -1
  %537 = getelementptr i8, ptr %533, i16 6
  %exitcond7 = icmp eq i16 %536, 0
  br i1 %exitcond7, label %b234, label %b238

b244:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %8)
  ret i16 0

b245:
  %538 = getelementptr i8, ptr %8, i16 -4
  %539 = load i16, ptr %538
  %540 = icmp eq i16 %539, 0
  br i1 %540, label %b244, label %541

541:
  br label %b248

b248:
  %542 = phi ptr [ %8, %541 ], [ %546, %b248 ]
  %543 = phi i16 [ %539, %541 ], [ %545, %b248 ]
  %544 = load ptr, ptr %542
  call cc 1005 addrspace(1) void @N$BDRP(ptr %544)
  %545 = add i16 %543, -1
  %546 = getelementptr i8, ptr %542, i16 2
  %exitcond8 = icmp eq i16 %545, 0
  br i1 %exitcond8, label %b244, label %b248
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

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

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
!31 = !{!"branch_weights", i32 1, i32 1048575}
!32 = !{!"branch_weights", i32 1, i32 1048575}
!33 = !{!"branch_weights", i32 1, i32 1048575}
!34 = distinct !{!34, !"inlined"}
!35 = distinct !{!35, !34, !"inlined: argument 0"}
!36 = !{!35}
!37 = distinct !{!37, !34, !"inlined: argument 1"}
!38 = !{!37}
!39 = !{!35, !37}
!40 = distinct !{!40, !"inlined"}
!41 = distinct !{!41, !40, !"inlined: argument 0"}
!42 = !{!41}
!43 = distinct !{!43, !40, !"inlined: argument 1"}
!44 = !{!43}
!45 = !{!41, !43}
!46 = distinct !{!46, !"inlined"}
!47 = distinct !{!47, !46, !"inlined: argument 0"}
!48 = !{!47}
!49 = distinct !{!49, !46, !"inlined: argument 1"}
!50 = !{!49}
!51 = !{!47, !49}
!52 = distinct !{!52, !"inlined"}
!53 = distinct !{!53, !52, !"inlined: argument 0"}
!54 = !{!53}
!55 = !{!53}
!56 = distinct !{!56, !"inlined"}
!57 = distinct !{!57, !56, !"inlined: argument 0"}
!58 = !{!57}
!59 = distinct !{!59, !56, !"inlined: argument 1"}
!60 = !{!59}
!61 = !{!57, !59}
!62 = distinct !{!62, !"inlined"}
!63 = distinct !{!63, !62, !"inlined: argument 0"}
!64 = !{!63}
!65 = !{!63}
!66 = !{!"branch_weights", i32 134217473, i32 127}
!67 = !{!"branch_weights", i32 127, i32 1}
!68 = !{!"branch_weights", i32 134217473, i32 127}
!69 = !{!"branch_weights", i32 127, i32 1}
!70 = !{!"branch_weights", i32 134217473, i32 127}
!71 = !{!"branch_weights", i32 127, i32 1}
!72 = !{!"branch_weights", i32 134217473, i32 127}
!73 = !{!"branch_weights", i32 127, i32 1}
