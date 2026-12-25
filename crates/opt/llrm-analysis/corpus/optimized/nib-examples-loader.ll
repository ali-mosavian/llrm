target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [10 x i8] c"\08\00\03\00\03\00end\00"
@$str3 = internal constant [9 x i8] c"\08\00\02\00\02\00: \00"
@$str4 = internal constant [15 x i8] c"\08\00\08\00\08\00 entries\00"
@$str5 = internal constant [9 x i8] c"\08\00\02\00\02\00  \00"
@$str6 = internal constant [10 x i8] c"\08\00\03\00\03\00 = \00"
@$str7 = internal constant [14 x i8] c"\08\00\07\00\07\00: line \00"
@$str8 = internal constant [18 x i8] c"\08\00\0B\00\0B\00 has no '='\00"
@$str9 = internal constant [23 x i8] c"\08\00\10\00\10\00 is not a number\00"
@$str10 = internal constant [21 x i8] c"\08\00\0E\00\0E\00 repeats a key\00"
@$str11 = internal constant [12 x i8] c"\08\00\05\00\05\00video\00"
@$str12 = internal constant [35 x i8] c"\08\00\1C\00\1C\00width=320\0Aheight=200\0Adepth=8\00"
@$str13 = internal constant [12 x i8] c"\08\00\05\00\05\00early\00"
@$str14 = internal constant [22 x i8] c"\08\00\0F\00\0F\00a=1\0Ab=2\0Aend\0Ac=3\00"
@$str15 = internal constant [15 x i8] c"\08\00\08\00\08\00nonumber\00"
@$str16 = internal constant [18 x i8] c"\08\00\0B\00\0B\00a=1\0Ab=2\0Ac=x\00"
@$str17 = internal constant [15 x i8] c"\08\00\08\00\08\00noequals\00"
@$str18 = internal constant [12 x i8] c"\08\00\05\00\05\00a=1\0Ab\00"
@$str19 = internal constant [13 x i8] c"\08\00\06\00\06\00repeat\00"
@$str20 = internal constant [18 x i8] c"\08\00\0B\00\0B\00a=1\0Ab=2\0Aa=3\00"

define internal cc 1006 void @report(i16 range(i16 5, 9) %0, i16 range(i16 5, 9) %1, ptr %2, i16 range(i16 5, 29) %3, ptr %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %5 = addrspacecast ptr %2 to ptr addrspace(1)
  %6 = addrspacecast ptr %4 to ptr addrspace(1)
  %7 = alloca [8 x i8]
  %8 = alloca [8 x i8]
  %9 = alloca [8 x i8]
  %10 = alloca [8 x i8]
  %11 = alloca [8 x i8]
  %12 = alloca [8 x i8]
  %13 = alloca [8 x i8]
  store i16 %0, ptr %13, !tbaa !2
  %14 = getelementptr inbounds nuw i8, ptr %13, i16 2
  store i16 %1, ptr %14, !tbaa !2
  %15 = getelementptr inbounds nuw i8, ptr %13, i16 4
  store ptr addrspace(1) %5, ptr %15, !tbaa !2
  %16 = addrspacecast ptr %13 to ptr addrspace(1)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !54)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !56)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %12)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %11)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %10)
  store i16 %0, ptr %12, !tbaa !2, !noalias !57
  %17 = getelementptr inbounds nuw i8, ptr %12, i16 2
  store i16 %1, ptr %17, !tbaa !2, !noalias !57
  %18 = getelementptr inbounds nuw i8, ptr %12, i16 4
  store ptr addrspace(1) %5, ptr %18, !tbaa !2, !noalias !57
  %19 = addrspacecast ptr %12 to ptr addrspace(1)
  %20 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %19), !noalias !58
  %21 = addrspacecast ptr %11 to ptr addrspace(1)
  %22 = addrspacecast ptr %10 to ptr addrspace(1)
  %23 = addrspacecast ptr %9 to ptr addrspace(1)
  %24 = addrspacecast ptr %8 to ptr addrspace(1)
  %25 = addrspacecast ptr %7 to ptr addrspace(1)
  %26 = add nuw nsw i16 %3, 1
  br label %27

27:
  %28 = phi ptr [ %42, %35 ], [ %4, %b1 ]
  %29 = phi i16 [ %41, %35 ], [ 1, %b1 ]
  %30 = phi i16 [ 0, %b1 ], [ %39, %35 ]
  %31 = phi i16 [ 1, %b1 ], [ %38, %35 ]
  %32 = phi i16 [ 0, %b1 ], [ %36, %35 ]
  %33 = phi i16 [ ptrtoint (ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6) to i16), %b1 ], [ %37, %35 ]
  %34 = icmp samesign ult i16 %32, %3
  br i1 %34, label %46, label %43

35:
  %36 = phi i16 [ %51, %50 ], [ %145, %137 ]
  %37 = phi i16 [ %142, %137 ], [ %33, %50 ]
  %38 = phi i16 [ %31, %50 ], [ %146, %137 ]
  %39 = phi i16 [ %30, %50 ], [ %145, %137 ]
  %40 = ptrtoint ptr %20 to i16
  %41 = add nsw i16 %29, -1
  %42 = getelementptr i8, ptr %28, i16 1
  %exitcond3 = icmp eq i16 %36, %26
  br i1 %exitcond3, label %160, label %27

43:
  %44 = icmp ult i16 %32, %30
  br i1 %44, label %45, label %52, !prof !39

45:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

46:
  %47 = getelementptr inbounds nuw i8, ptr %4, i16 %32
  %48 = load i8, ptr %47, !noalias !59, !alias.scope !58
  %49 = icmp eq i8 %48, 10
  br i1 %49, label %43, label %50

50:
  %51 = add nuw nsw i16 %32, 1
  br label %35

52:
  %53 = ptrtoint ptr %20 to i16
  %54 = getelementptr inbounds nuw i8, ptr %4, i16 %30
  %55 = getelementptr inbounds nuw i8, ptr addrspace(1) %6, i16 %30
  %56 = sub nuw nsw i16 %32, %30
  store i16 %56, ptr %11, !tbaa !2, !noalias !57
  %57 = getelementptr inbounds i8, ptr %11, i16 2
  store i16 %56, ptr %57, !tbaa !2, !noalias !57
  %58 = getelementptr inbounds i8, ptr %11, i16 4
  store ptr addrspace(1) %55, ptr %58, !tbaa !2, !noalias !57
  store i32 196611, ptr %10, !noalias !57
  %59 = getelementptr inbounds i8, ptr %10, i16 4
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6) to ptr addrspace(1)), ptr %59, !tbaa !2, !noalias !57
  %60 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %21, ptr addrspace(1) %22)
  %61 = icmp eq i8 %60, 0
  br i1 %61, label %160, label %62

62:
  call void @llvm.experimental.noalias.scope.decl(metadata !40)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %9)
  %63 = icmp eq i16 %32, %30
  br i1 %63, label %91, label %64

64:
  %65 = add i16 %30, %29
  br label %68

66:
  %exitcond1 = icmp eq i16 %74, %56
  %67 = add i16 %69, 1
  br i1 %exitcond1, label %91, label %68

68:
  %69 = phi i16 [ %65, %64 ], [ %67, %66 ]
  %70 = phi i16 [ %74, %66 ], [ 0, %64 ]
  %71 = getelementptr inbounds i8, ptr %54, i16 %70
  %72 = load i8, ptr %71, !noalias !59, !alias.scope !60
  %73 = icmp eq i8 %72, 61
  %74 = add nuw i16 %70, 1
  br i1 %73, label %75, label %66

75:
  call void @llvm.experimental.noalias.scope.decl(metadata !42), !noalias !41
  %76 = icmp eq i16 %56, %74
  br i1 %76, label %91, label %77

77:
  br label %78

78:
  %79 = phi i16 [ %69, %77 ], [ %math, %85 ]
  %80 = phi i16 [ %89, %85 ], [ 0, %77 ]
  %81 = getelementptr i8, ptr %28, i16 %79
  %82 = load i8, ptr %81, !noalias !59, !alias.scope !61
  %83 = add i8 %82, -58
  %84 = icmp ult i8 %83, -10
  br i1 %84, label %91, label %85

85:
  %86 = mul i16 %80, 10
  %87 = zext nneg i8 %82 to i16
  %88 = add i16 %86, -48
  %89 = add i16 %88, %87
  %90 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %79, i16 1)
  %math = extractvalue { i16, i1 } %90, 0
  %ov = extractvalue { i16, i1 } %90, 1
  br i1 %ov, label %94, label %78

91:
  %.ph = phi i16 [ 1, %78 ], [ 0, %66 ], [ 0, %62 ], [ 1, %75 ]
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %9)
  %92 = inttoptr i16 %33 to ptr
  %93 = icmp eq i16 %33, 0
  br i1 %93, label %160, label %124

94:
  store i16 %70, ptr %9, !tbaa !2, !noalias !62
  %95 = getelementptr inbounds i8, ptr %9, i16 2
  store i16 %70, ptr %95, !tbaa !2, !noalias !62
  %96 = getelementptr inbounds i8, ptr %9, i16 4
  store ptr addrspace(1) %55, ptr %96, !tbaa !2, !noalias !62
  %97 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %23)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %9)
  %98 = getelementptr i8, ptr %97, i16 -4
  %99 = load i16, ptr %98
  %100 = addrspacecast ptr %97 to ptr addrspace(1)
  %101 = inttoptr i16 %33 to ptr
  call void @llvm.experimental.noalias.scope.decl(metadata !44)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %8)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %7)
  store i16 %99, ptr %8, !tbaa !2, !noalias !63
  %102 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 %99, ptr %102, !tbaa !2, !noalias !63
  %103 = getelementptr inbounds i8, ptr %8, i16 4
  store ptr addrspace(1) %100, ptr %103, !tbaa !2, !noalias !63
  %104 = getelementptr i8, ptr %101, i16 -4
  %105 = load i16, ptr %104, !noalias !45
  %106 = icmp eq i16 %105, 0
  br i1 %106, label %137, label %107

107:
  br label %111

108:
  %109 = add i16 %113, 4
  %110 = add i16 %112, -1
  %exitcond = icmp eq i16 %110, 0
  br i1 %exitcond, label %137, label %111

111:
  %112 = phi i16 [ %105, %107 ], [ %110, %108 ]
  %113 = phi i16 [ 0, %107 ], [ %109, %108 ]
  %114 = inttoptr i16 %33 to ptr
  %115 = getelementptr i8, ptr %114, i16 %113
  %116 = load ptr, ptr %115, !noalias !45
  %117 = getelementptr i8, ptr %116, i16 -4
  %118 = load i16, ptr %117
  %119 = addrspacecast ptr %116 to ptr addrspace(1)
  store i16 %118, ptr %7, !tbaa !2, !noalias !63
  %120 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %118, ptr %120, !tbaa !2, !noalias !63
  %121 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %119, ptr %121, !tbaa !2, !noalias !63
  %122 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %25, ptr addrspace(1) %24)
  %123 = icmp eq i8 %122, 0
  br i1 %123, label %147, label %108

124:
  %125 = inttoptr i16 %33 to ptr
  %126 = getelementptr i8, ptr %125, i16 -4
  %127 = load i16, ptr %126
  %128 = icmp eq i16 %127, 0
  br i1 %128, label %160, label %129

129:
  br label %130

130:
  %131 = phi i16 [ %136, %130 ], [ 0, %129 ]
  %132 = inttoptr i16 %33 to ptr
  %133 = shl i16 %131, 2
  %134 = getelementptr inbounds i8, ptr %132, i16 %133
  %135 = load ptr, ptr %134
  call cc 1005 addrspace(1) void @N$BDRP(ptr %135)
  %136 = add nuw i16 %131, 1
  %exitcond5 = icmp eq i16 %136, %127
  br i1 %exitcond5, label %160, label %130

137:
  %138 = inttoptr i16 %33 to ptr
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %7)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %8)
  %139 = getelementptr i8, ptr %101, i16 -4
  %140 = load i16, ptr %139
  %141 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr nonnull %138, i16 1, i16 4)
  %142 = ptrtoint ptr %141 to i16
  %143 = shl i16 %140, 2
  %144 = getelementptr inbounds i8, ptr %141, i16 %143
  store ptr %97, ptr %144, align 1
  %sroa_idx1 = getelementptr inbounds nuw i8, ptr %144, i16 2
  store i16 %89, ptr %sroa_idx1, align 1
  %145 = add nuw nsw i16 %32, 1
  %146 = add i16 %31, 1
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  br label %35

147:
  %148 = inttoptr i16 %33 to ptr
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %7)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %8)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %97)
  %149 = getelementptr i8, ptr %101, i16 -4
  %150 = load i16, ptr %149
  %151 = icmp eq i16 %150, 0
  br i1 %151, label %160, label %152

152:
  br label %153

153:
  %154 = phi i16 [ %159, %153 ], [ 0, %152 ]
  %155 = inttoptr i16 %33 to ptr
  %156 = shl i16 %154, 2
  %157 = getelementptr inbounds i8, ptr %155, i16 %156
  %158 = load ptr, ptr %157
  call cc 1005 addrspace(1) void @N$BDRP(ptr %158)
  %159 = add nuw i16 %154, 1
  %exitcond4 = icmp eq i16 %159, %150
  br i1 %exitcond4, label %160, label %153

160:
  %161 = phi i16 [ %31, %91 ], [ %31, %124 ], [ %31, %147 ], [ %31, %130 ], [ %31, %153 ], [ %33, %52 ], [ %37, %35 ]
  %162 = phi i16 [ %.ph, %91 ], [ %.ph, %124 ], [ 2, %147 ], [ %.ph, %130 ], [ 2, %153 ], [ %53, %52 ], [ %40, %35 ]
  %163 = phi i1 [ false, %91 ], [ false, %124 ], [ false, %147 ], [ false, %130 ], [ false, %153 ], [ true, %52 ], [ true, %35 ]
  %sink4 = phi ptr [ %92, %91 ], [ %125, %124 ], [ %148, %147 ], [ %132, %130 ], [ %155, %153 ], [ null, %52 ], [ null, %35 ]
  %sink3 = phi ptr [ %20, %91 ], [ %20, %124 ], [ %20, %147 ], [ %20, %130 ], [ %20, %153 ], [ null, %52 ], [ null, %35 ]
  call cc 1005 addrspace(1) void @N$BDRP(ptr %sink4)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %sink3)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %10)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %11)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %12)
  br i1 %163, label %b4, label %b3

b2:
  ret void

b3:
  %extract.trunc = trunc i16 %162 to i8
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %16)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  call cc 1005 addrspace(1) void @N$PU2(i16 %161)
  switch i8 %extract.trunc, label %b17 [
    i8 0, label %b16
    i8 1, label %b19
  ]

b4:
  %164 = inttoptr i16 %162 to ptr
  %165 = inttoptr i16 %161 to ptr
  call cc 1005 addrspace(1) void @N$PS(ptr %164)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  %166 = getelementptr i8, ptr %165, i16 -4
  %167 = load i16, ptr %166
  call cc 1005 addrspace(1) void @N$PU2(i16 %167)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  %168 = load i16, ptr %166
  %169 = icmp eq i16 %168, 0
  br i1 %169, label %b8, label %170

170:
  %171 = inttoptr i16 %161 to ptr
  %172 = getelementptr i8, ptr %171, i16 2
  br label %b6

b6:
  %173 = phi ptr [ %172, %170 ], [ %179, %b6 ]
  %174 = phi i16 [ %168, %170 ], [ %178, %b6 ]
  %175 = getelementptr i8, ptr %173, i16 -2
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  %176 = load ptr, ptr %175
  call cc 1005 addrspace(1) void @N$PS(ptr %176)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  %177 = load i16, ptr %173
  call cc 1005 addrspace(1) void @N$PI2(i16 %177)
  call cc 1005 addrspace(1) void @N$PN()
  %178 = add i16 %174, -1
  %179 = getelementptr i8, ptr %173, i16 4
  %exitcond6 = icmp eq i16 %178, 0
  br i1 %exitcond6, label %b8, label %b6

b8:
  %180 = icmp eq i16 %161, 0
  br i1 %180, label %b9, label %b10

b9:
  %181 = inttoptr i16 %161 to ptr
  %182 = inttoptr i16 %162 to ptr
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %181)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %182)
  br label %b2

b10:
  %183 = getelementptr i8, ptr %165, i16 -4
  %184 = load i16, ptr %183
  %185 = icmp eq i16 %184, 0
  br i1 %185, label %b9, label %186

186:
  %187 = inttoptr i16 %161 to ptr
  br label %b13

b13:
  %188 = phi ptr [ %187, %186 ], [ %192, %b13 ]
  %189 = phi i16 [ %184, %186 ], [ %191, %b13 ]
  %190 = load ptr, ptr %188
  call cc 1005 addrspace(1) void @N$BDRP(ptr %190)
  %191 = add i16 %189, -1
  %192 = getelementptr i8, ptr %188, i16 4
  %exitcond7 = icmp eq i16 %191, 0
  br i1 %exitcond7, label %b9, label %b13

b16:
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b17:
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str10, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b19:
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2
}

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1006 addrspace(1) void @report(i16 5, i16 5, ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6), i16 28, ptr getelementptr inbounds nuw (i8, ptr @$str12, i16 6))
  tail call cc 1006 addrspace(1) void @report(i16 5, i16 5, ptr getelementptr inbounds nuw (i8, ptr @$str13, i16 6), i16 15, ptr getelementptr inbounds nuw (i8, ptr @$str14, i16 6))
  tail call cc 1006 addrspace(1) void @report(i16 8, i16 8, ptr getelementptr inbounds nuw (i8, ptr @$str15, i16 6), i16 11, ptr getelementptr inbounds nuw (i8, ptr @$str16, i16 6))
  tail call cc 1006 addrspace(1) void @report(i16 8, i16 8, ptr getelementptr inbounds nuw (i8, ptr @$str17, i16 6), i16 5, ptr getelementptr inbounds nuw (i8, ptr @$str18, i16 6))
  tail call cc 1006 addrspace(1) void @report(i16 6, i16 6, ptr getelementptr inbounds nuw (i8, ptr @$str19, i16 6), i16 11, ptr getelementptr inbounds nuw (i8, ptr @$str20, i16 6))
  ret i16 0
}

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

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
!9 = !{!"branch_weights", i32 1, i32 1048575}
!10 = !{!"branch_weights", i32 1048575, i32 1}
!11 = !{i8 0, i8 2}
!12 = !{i8 0, i8 2}
!13 = !{i8 0, i8 2}
!14 = !{i8 0, i8 3}
!15 = !{!"branch_weights", i32 -8192, i32 8191}
!16 = !{!"branch_weights", i32 -8192, i32 8191}
!17 = !{!"branch_weights", i32 -8192, i32 8191}
!18 = !{!"branch_weights", i32 -8192, i32 8191}
!19 = !{!"branch_weights", i32 8191, i32 -8192}
!20 = !{!"branch_weights", i32 1, i32 1048575}
!21 = distinct !{!21, !"inlined"}
!22 = distinct !{!22, !21, !"inlined: argument 0"}
!23 = !{!22}
!24 = !{!22}
!25 = !{!"branch_weights", i32 -8192, i32 8191}
!26 = distinct !{!26, !"inlined"}
!27 = distinct !{!27, !26, !"inlined: argument 0"}
!28 = !{!27}
!29 = !{!27}
!30 = !{!32}
!31 = !{!32}
!32 = distinct !{!32, !33, !"inlined: argument 0"}
!33 = distinct !{!33, !"inlined"}
!34 = distinct !{!34, !"inlined"}
!35 = distinct !{!35, !34, !"inlined: argument 0"}
!36 = !{!35}
!37 = !{!35}
!38 = !{!32, !35}
!39 = !{!"branch_weights", i32 8191, i32 -8192}
!40 = !{!49}
!41 = !{!49}
!42 = !{!48}
!43 = !{!48, !49}
!44 = !{!46}
!45 = !{!46}
!46 = distinct !{!46, !47, !"inlined: argument 0"}
!47 = distinct !{!47, !"inlined"}
!48 = distinct !{!48, !51, !"inlined: argument 0"}
!49 = distinct !{!49, !50, !"inlined: argument 0"}
!50 = distinct !{!50, !"inlined"}
!51 = distinct !{!51, !"inlined"}
!52 = distinct !{!52, !"inlined"}
!53 = distinct !{!53, !52, !"inlined: argument 0"}
!54 = !{!53}
!55 = distinct !{!55, !52, !"inlined: argument 1"}
!56 = !{!55}
!57 = !{!53, !55}
!58 = !{!55}
!59 = !{!53}
!60 = !{!49, !55}
!61 = !{!48, !49, !55}
!62 = !{!49, !53, !55}
!63 = !{!46, !53, !55}
