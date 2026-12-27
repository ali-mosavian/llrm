target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [16 x i8] c"\08\00\09\00\09\00LEVEL.DAT\00"
@$str3 = internal constant [15 x i8] c"\08\00\08\00\08\00 planes \00"
@$str4 = internal constant [14 x i8] c"\08\00\07\00\07\00 nodes \00"
@$str5 = internal constant [15 x i8] c"\08\00\08\00\08\00 faces, \00"
@$str6 = internal constant [13 x i8] c"\08\00\06\00\06\00 bytes\00"
@$str7 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"
@$str8 = internal constant [8 x i8] c"\08\00\01\00\01\00(\00"
@$str9 = internal constant [8 x i8] c"\08\00\01\00\01\00,\00"
@$str10 = internal constant [14 x i8] c"\08\00\07\00\07\00) leaf \00"
@$str11 = internal constant [13 x i8] c"\08\00\06\00\06\00 node \00"
@$str12 = internal constant [8 x i8] c"\08\00\01\00\01\00:\00"
@$str13 = internal constant [37 x i8] c"\08\00\1E\00\1E\00cannot read or write LEVEL.DAT\00"
@$str14 = internal constant [31 x i8] c"\08\00\18\00\18\00LEVEL.DAT is not a level\00"
@$str15 = internal constant [20 x i8] c"\08\00\0D\00\0D\00LEVEL.DAT is \00"
@$str16 = internal constant [19 x i8] c"\08\00\0C\00\0C\00 bytes short\00"

define internal cc 1005 void @std.io.opened(ptr addrspace(5) nocapture nofree writeonly %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" nounwind nofree nosync norecurse willreturn memory(argmem: write) {
b1:
  %2 = icmp slt i16 %1, 0
  br i1 %2, label %b2, label %b4

common.ret:
  ret void

b2:
  switch i16 %1, label %4 [
    i16 -2, label %7
    i16 -3, label %7
    i16 -5, label %3
  ]

3:
  br label %7

4:
  %5 = sub i16 0, %1
  %insert.ext3 = zext i16 %5 to i32
  %insert.shift = shl nuw i32 %insert.ext3, 16
  %6 = or disjoint i32 %insert.shift, 2
  br label %7

7:
  %common.op = phi i32 [ 1, %3 ], [ %6, %4 ], [ 0, %b2 ], [ 0, %b2 ]
  store i8 1, ptr addrspace(5) %0
  %8 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i32 %common.op, ptr addrspace(5) %8, align 1
  br label %common.ret

b4:
  %9 = addrspacecast ptr addrspace(5) %0 to ptr addrspace(1)
  store i8 0, ptr addrspace(5) %0
  %10 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i16 %1, ptr addrspace(5) %10
  %11 = getelementptr i8, ptr addrspace(1) %9, i16 4
  tail call void @llvm.memset.p1.i16(ptr addrspace(1) align 2 %11, i8 0, i16 132, i1 false)
  ret void
}

define internal cc 1005 i16 @std.io.handle_of(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2, i8 %3, i8 %4) addrspace(1) nearcode noipa runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %5 = alloca [80 x i8]
  call void @llvm.memset.p0.i16(ptr nonnull align 1 %5, i8 0, i16 80, i1 false)
  %6 = addrspacecast ptr %5 to ptr addrspace(5)
  %7 = addrspacecast ptr %5 to ptr addrspace(1)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !37)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !39)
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
  br i1 %17, label %28, label %21, !prof !22

18:
  %19 = phi i16 [ %27, %22 ], [ %14, %12 ]
  %20 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %13, i16 1)
  %math = extractvalue { i16, i1 } %20, 0
  %ov = extractvalue { i16, i1 } %20, 1
  br i1 %ov, label %16, label %12

21:
  tail call cc 1005 addrspace(1) void @N$EBND(), !noalias !40
  unreachable

22:
  %23 = getelementptr i8, ptr addrspace(1) %10, i16 %13
  %24 = load i8, ptr addrspace(1) %23, !noalias !41, !alias.scope !42
  %25 = getelementptr inbounds i8, ptr %5, i16 %14
  %26 = addrspacecast ptr %25 to ptr addrspace(5)
  store i8 %24, ptr addrspace(5) %26, !noalias !42, !alias.scope !41
  %27 = add nuw nsw i16 %14, 1
  br label %18

28:
  %29 = phi i16 [ %19, %16 ], [ 0, %b1 ]
  %30 = getelementptr inbounds nuw i8, ptr addrspace(5) %6, i16 %29
  store i8 0, ptr addrspace(5) %30, !noalias !42, !alias.scope !41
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

define internal cc 1006 void @std.io.File.write_raw(ptr addrspace(5) nocapture nofree writeonly initializes((0, 1), (2, 4)) "llrm.reads"="" "llrm.writes"="0:1,2:6" %0, i16 %1, ptr addrspace(1) %2, i16 %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = tail call addrspace(1) i32 @LL$WRITE_FILE(i16 %1, ptr addrspace(1) %2, i16 %3)
  %5 = icmp slt i32 %4, 0
  %6 = trunc i32 %4 to i16
  br i1 %5, label %b2, label %b4

common.ret:
  ret void

b2:
  switch i16 %6, label %8 [
    i16 -2, label %11
    i16 -3, label %11
    i16 -5, label %7
  ]

7:
  br label %11

8:
  %9 = mul i32 %4, -65536
  %10 = or disjoint i32 %9, 2
  br label %11

11:
  %common.op = phi i32 [ 1, %7 ], [ %10, %8 ], [ 0, %b2 ], [ 0, %b2 ]
  store i8 1, ptr addrspace(5) %0
  %12 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i32 %common.op, ptr addrspace(5) %12, align 1
  br label %common.ret

b4:
  store i8 0, ptr addrspace(5) %0
  %13 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i16 %6, ptr addrspace(5) %13
  br label %common.ret
}

define internal cc 1006 void @read_exact(ptr addrspace(5) nocapture nofree writeonly "llrm.reads"="" "llrm.writes"="0:1,2:3,4:8" %0, ptr addrspace(1) nonnull dereferenceable(134) noalias nocapture nofree %1, ptr addrspace(5) %2, i16 range(i16 3, 10) %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = addrspacecast ptr addrspace(5) %2 to ptr addrspace(1)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !45)
  %5 = getelementptr inbounds nuw i8, ptr addrspace(1) %1, i16 130
  %6 = getelementptr inbounds nuw i8, ptr addrspace(1) %1, i16 132
  %7 = load i16, ptr addrspace(1) %6, !alias.scope !46
  %8 = load i16, ptr addrspace(1) %5, align 2, !alias.scope !46
  %9 = tail call i16 @llvm.usub.sat.i16(i16 %7, i16 %8), !noalias !46
  br label %18

10:
  %11 = getelementptr i8, ptr addrspace(5) %2, i16 %20
  %12 = getelementptr inbounds i8, ptr addrspace(1) %1, i16 %19
  %13 = getelementptr inbounds i8, ptr addrspace(1) %12, i16 2
  %14 = load i8, ptr addrspace(1) %13, !alias.scope !46
  store i8 %14, ptr addrspace(5) %11, !noalias !46
  %15 = add nuw i16 %19, 1
  %16 = getelementptr inbounds i8, ptr addrspace(1) %1, i16 130
  store i16 %15, ptr addrspace(1) %16, !alias.scope !46
  %17 = add nuw nsw i16 %20, 1
  %exitcond1 = icmp eq i16 %17, %3
  br i1 %exitcond1, label %b3, label %18

18:
  %19 = phi i16 [ %8, %b1 ], [ %15, %10 ]
  %20 = phi i16 [ 0, %b1 ], [ %17, %10 ]
  %exitcond = icmp eq i16 %20, %9
  br i1 %exitcond, label %21, label %10

21:
  %22 = load i16, ptr addrspace(1) %1, !alias.scope !46
  %23 = getelementptr i8, ptr addrspace(1) %4, i16 %20
  %24 = sub nuw nsw i16 %3, %20
  %25 = tail call addrspace(1) i32 @LL$READ(i16 %22, ptr addrspace(1) %23, i16 %24), !noalias !46
  %26 = icmp slt i32 %25, 0
  %27 = trunc i32 %25 to i16
  br i1 %26, label %28, label %33

28:
  switch i16 %27, label %30 [
    i16 -2, label %b2
    i16 -3, label %b2
    i16 -5, label %29
  ]

29:
  br label %b2

30:
  %31 = mul i32 %25, -65536
  %32 = or disjoint i32 %31, 2
  br label %b2

33:
  %34 = add i16 %20, %27
  br label %b3

common.ret:
  ret void

b2:
  %common.op = phi i32 [ 1, %29 ], [ %32, %30 ], [ 0, %28 ], [ 0, %28 ]
  store i8 1, ptr addrspace(5) %0
  %35 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i8 0, ptr addrspace(5) %35
  %36 = getelementptr i8, ptr addrspace(5) %0, i16 4
  store i32 %common.op, ptr addrspace(5) %36, align 1
  br label %common.ret

b3:
  %.ph = phi i16 [ %34, %33 ], [ %17, %10 ]
  %37 = icmp ugt i16 %3, %.ph
  br i1 %37, label %b4, label %b6

b4:
  %38 = sub nuw nsw i16 %3, %.ph
  store i8 1, ptr addrspace(5) %0
  %39 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i8 2, ptr addrspace(5) %39
  %40 = getelementptr i8, ptr addrspace(5) %0, i16 4
  store i16 %38, ptr addrspace(5) %40
  br label %common.ret

b6:
  store i8 0, ptr addrspace(5) %0
  br label %common.ret
}

define cc 1005 range(i16 0, 2) i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca [9 x i8]
  %2 = alloca [8 x i8]
  %3 = alloca [4 x i8], align 2
  %4 = alloca [136 x i8], align 1
  %5 = alloca [3 x i8]
  %6 = alloca [8 x i8]
  %7 = alloca [8 x i8]
  %8 = alloca [8 x i8]
  %9 = alloca [134 x i8], align 2
  %10 = alloca [6 x i8]
  %11 = alloca [6 x i8]
  %12 = alloca [136 x i8]
  %13 = alloca [8 x i8]
  %14 = alloca [6 x i8]
  %15 = alloca [8 x i8]
  %16 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 3, i16 4)
  store i8 1, ptr %16
  %17 = getelementptr i8, ptr %16, i16 1
  store i8 0, ptr %17
  %18 = getelementptr i8, ptr %16, i16 2
  store i16 32, ptr %18
  %19 = getelementptr inbounds nuw i8, ptr %16, i16 4
  store i8 0, ptr %19, align 2
  %20 = getelementptr i8, ptr %16, i16 5
  store i8 1, ptr %20
  %21 = getelementptr i8, ptr %16, i16 6
  store i16 32, ptr %21
  %22 = getelementptr inbounds nuw i8, ptr %16, i16 8
  store i8 0, ptr %22, align 2
  %23 = getelementptr i8, ptr %16, i16 9
  store i8 1, ptr %23
  %24 = getelementptr i8, ptr %16, i16 10
  store i16 16, ptr %24
  %25 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 3, i16 9)
  store i16 0, ptr %25
  %26 = getelementptr i8, ptr %25, i16 2
  store i16 1, ptr %26
  %27 = getelementptr i8, ptr %25, i16 4
  store i16 2, ptr %27
  %28 = getelementptr i8, ptr %25, i16 6
  store i16 0, ptr %28
  %29 = getelementptr i8, ptr %25, i16 8
  store i8 1, ptr %29, align 2
  %30 = getelementptr inbounds nuw i8, ptr %25, i16 9
  store i16 1, ptr %30
  %31 = getelementptr i8, ptr %25, i16 11
  store i16 -1, ptr %31
  %32 = getelementptr i8, ptr %25, i16 13
  store i16 -2, ptr %32
  %33 = getelementptr i8, ptr %25, i16 15
  store i16 1, ptr %33
  %34 = getelementptr i8, ptr %25, i16 17
  store i8 2, ptr %34
  %35 = getelementptr inbounds nuw i8, ptr %25, i16 18
  store i16 2, ptr %35
  %36 = getelementptr i8, ptr %25, i16 20
  store i16 -3, ptr %36
  %37 = getelementptr i8, ptr %25, i16 22
  store i16 -4, ptr %37
  %38 = getelementptr i8, ptr %25, i16 24
  store i16 3, ptr %38
  %39 = getelementptr i8, ptr %25, i16 26
  store i8 2, ptr %39, align 2
  %40 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 5, i16 3)
  store i16 0, ptr %40
  %41 = getelementptr i8, ptr %40, i16 2
  store i8 2, ptr %41, align 2
  %42 = getelementptr inbounds nuw i8, ptr %40, i16 3
  store i16 1, ptr %42
  %43 = getelementptr i8, ptr %40, i16 5
  store i8 4, ptr %43
  %44 = getelementptr inbounds nuw i8, ptr %40, i16 6
  store i16 1, ptr %44
  %45 = getelementptr i8, ptr %40, i16 8
  store i8 5, ptr %45, align 2
  %46 = getelementptr inbounds nuw i8, ptr %40, i16 9
  store i16 2, ptr %46
  %47 = getelementptr i8, ptr %40, i16 11
  store i8 6, ptr %47
  %48 = getelementptr inbounds nuw i8, ptr %40, i16 12
  store i16 2, ptr %48
  %49 = getelementptr i8, ptr %40, i16 14
  store i8 9, ptr %49, align 2
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !72)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %15)
  call void @llvm.lifetime.start.p0(i64 6, ptr nonnull %14)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %13)
  call void @llvm.lifetime.start.p0(i64 136, ptr nonnull %12), !noalias !73
  %50 = addrspacecast ptr %12 to ptr addrspace(5)
  %51 = tail call cc 1005 addrspace(1) i16 @std.io.handle_of(i16 9, i16 9, ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6) to ptr addrspace(1)), i8 zeroext 1, i8 1), !noalias !73
  call cc 1005 addrspace(1) void @std.io.opened(ptr addrspace(5) %50, i16 %51), !noalias !73
  %copyload1 = load i8, ptr %12, align 1, !noalias !73
  %sroa_idx2 = getelementptr inbounds nuw i8, ptr %12, i16 2
  %copyload3 = load i32, ptr %sroa_idx2, align 1, !noalias !73
  %extract.trunc2 = trunc i32 %copyload3 to i16
  call void @llvm.lifetime.end.p0(i64 136, ptr nonnull %12), !noalias !73
  %52 = icmp eq i8 %copyload1, 0
  br i1 %52, label %53, label %104

53:
  %54 = getelementptr i8, ptr %16, i16 -4
  %55 = load i16, ptr %54, !noalias !73
  %56 = getelementptr i8, ptr %25, i16 -4
  %57 = load i16, ptr %56, !noalias !73
  %58 = getelementptr i8, ptr %40, i16 -4
  %59 = load i16, ptr %58, !noalias !73
  store i16 22092, ptr %15, !tbaa !2, !noalias !73
  %60 = getelementptr inbounds nuw i8, ptr %15, i16 2
  store i16 %55, ptr %60, !tbaa !2, !noalias !73
  %61 = getelementptr inbounds nuw i8, ptr %15, i16 4
  store i16 %57, ptr %61, !tbaa !2, !noalias !73
  %62 = getelementptr inbounds nuw i8, ptr %15, i16 6
  store i16 %59, ptr %62, !tbaa !2, !noalias !73
  %63 = addrspacecast ptr %15 to ptr addrspace(1)
  %64 = addrspacecast ptr %14 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @std.io.File.write_raw(ptr addrspace(5) %64, i16 %extract.trunc2, ptr addrspace(1) %63, i16 8), !noalias !73
  %65 = load i8, ptr %14, !tbaa !2, !range !24, !noalias !73
  %66 = icmp eq i8 %65, 0
  br i1 %66, label %70, label %67

67:
  %68 = getelementptr inbounds nuw i8, ptr %14, i16 2
  %69 = load i32, ptr %68, align 1, !noalias !73
  br label %101

70:
  call void @llvm.lifetime.start.p0(i64 6, ptr nonnull %11), !noalias !73
  %71 = addrspacecast ptr %16 to ptr addrspace(1)
  %72 = addrspacecast ptr %11 to ptr addrspace(5)
  %73 = getelementptr i8, ptr %16, i16 -4
  %74 = load i16, ptr %73, !noalias !73
  %75 = shl i16 %74, 2
  call cc 1006 addrspace(1) void @std.io.File.write_raw(ptr addrspace(5) %72, i16 %extract.trunc2, ptr addrspace(1) %71, i16 %75), !noalias !73
  %76 = load i8, ptr %11, !tbaa !2, !range !34, !noalias !73
  %77 = icmp eq i8 %76, 0
  br i1 %77, label %81, label %78

78:
  %79 = getelementptr inbounds nuw i8, ptr %11, i16 2
  %80 = load i32, ptr %79, align 1, !noalias !73
  call void @llvm.lifetime.end.p0(i64 6, ptr nonnull %11), !noalias !73
  br label %101

81:
  call void @llvm.lifetime.end.p0(i64 6, ptr nonnull %11), !noalias !73
  call void @llvm.lifetime.start.p0(i64 6, ptr nonnull %10), !noalias !73
  %82 = addrspacecast ptr %25 to ptr addrspace(1)
  %83 = addrspacecast ptr %10 to ptr addrspace(5)
  %84 = getelementptr i8, ptr %25, i16 -4
  %85 = load i16, ptr %84, !noalias !73
  %86 = mul i16 %85, 9
  call cc 1006 addrspace(1) void @std.io.File.write_raw(ptr addrspace(5) %83, i16 %extract.trunc2, ptr addrspace(1) %82, i16 %86), !noalias !73
  %87 = load i8, ptr %10, !tbaa !2, !range !33, !noalias !73
  %88 = icmp eq i8 %87, 0
  br i1 %88, label %92, label %89

89:
  %90 = getelementptr inbounds nuw i8, ptr %10, i16 2
  %91 = load i32, ptr %90, align 1, !noalias !73
  call void @llvm.lifetime.end.p0(i64 6, ptr nonnull %10), !noalias !73
  br label %101

92:
  call void @llvm.lifetime.end.p0(i64 6, ptr nonnull %10), !noalias !73
  %93 = addrspacecast ptr %13 to ptr addrspace(5)
  call cc 1005 addrspace(1) void @"written[Face]"(ptr addrspace(5) %93, i16 %extract.trunc2, ptr nonnull %40), !noalias !73
  %94 = load i8, ptr %13, !tbaa !2, !range !24, !noalias !73
  %95 = icmp eq i8 %94, 0
  br i1 %95, label %106, label %96

96:
  %97 = getelementptr inbounds nuw i8, ptr %13, i16 2
  %98 = load i16, ptr %97, align 1
  %99 = getelementptr inbounds nuw i8, ptr %13, i16 4
  %copyload12 = load i32, ptr %99, align 1, !noalias !73
  %100 = inttoptr i16 %98 to ptr
  br label %101

101:
  %.ph2.ph = phi i32 [ %copyload12, %96 ], [ %91, %89 ], [ %80, %78 ], [ %69, %67 ]
  %102 = phi ptr [ %100, %96 ], [ null, %89 ], [ null, %78 ], [ null, %67 ]
  %103 = call addrspace(1) i16 @LL$CLOSE(i16 %extract.trunc2), !noalias !73
  %extract.trunc1.pre = trunc i32 %.ph2.ph to i16
  br label %104

104:
  %extract.trunc1.pre-phi = phi i16 [ %extract.trunc1.pre, %101 ], [ %extract.trunc2, %b1 ]
  %105 = phi ptr [ %102, %101 ], [ null, %b1 ]
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %13)
  call void @llvm.lifetime.end.p0(i64 6, ptr nonnull %14)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %15)
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %40)
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %25)
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %16)
  br label %b3

106:
  %107 = call addrspace(1) i16 @LL$CLOSE(i16 %extract.trunc2), !noalias !73
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %13)
  call void @llvm.lifetime.end.p0(i64 6, ptr nonnull %14)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %15)
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %40)
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %25)
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %16)
  call void @llvm.lifetime.start.p0(i64 134, ptr nonnull %9)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %8)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %7)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %6)
  call void @llvm.lifetime.start.p0(i64 3, ptr nonnull %5)
  call void @llvm.lifetime.start.p0(i64 136, ptr nonnull %4)
  %108 = addrspacecast ptr %4 to ptr addrspace(5)
  %109 = call cc 1005 addrspace(1) i16 @std.io.handle_of(i16 9, i16 9, ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6) to ptr addrspace(1)), i8 zeroext 0, i8 0)
  call cc 1005 addrspace(1) void @std.io.opened(ptr addrspace(5) %108, i16 %109)
  %copyload = load i8, ptr %4, align 1
  %sroa_idx1 = getelementptr inbounds nuw i8, ptr %4, i16 2
  %copyload21 = load i16, ptr %sroa_idx1, align 1
  %110 = icmp eq i8 %copyload, 0
  br i1 %110, label %111, label %185

111:
  %112 = getelementptr inbounds i8, ptr %4, i16 2
  %copyload2 = load i32, ptr %112, align 1
  %113 = getelementptr inbounds nuw i8, ptr %4, i16 6
  store i32 %copyload2, ptr %9, align 2
  %sroa_idx3 = getelementptr inbounds nuw i8, ptr %9, i16 4
  call void @llvm.memcpy.p0.p0.i16(ptr nonnull align 2 %sroa_idx3, ptr nonnull align 1 %113, i16 130, i1 false)
  %114 = addrspacecast ptr %8 to ptr addrspace(5)
  %115 = addrspacecast ptr %7 to ptr addrspace(5)
  %116 = addrspacecast ptr %9 to ptr addrspace(5)
  %117 = addrspacecast ptr %9 to ptr addrspace(1)
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %8, i8 0, i16 8, i1 false)
  call cc 1006 addrspace(1) void @read_exact(ptr addrspace(5) %115, ptr addrspace(1) %117, ptr addrspace(5) %114, i16 8)
  %118 = load i8, ptr %7, !tbaa !2, !range !25
  %119 = icmp eq i8 %118, 0
  br i1 %119, label %123, label %120

120:
  %121 = getelementptr inbounds nuw i8, ptr %7, i16 2
  %copyload17 = load ptr, ptr %121, align 1
  %122 = getelementptr inbounds nuw i8, ptr %7, i16 4
  %copyload20 = load i16, ptr %122, align 1
  br label %182

123:
  %124 = load i16, ptr %8, !tbaa !2
  %125 = icmp eq i16 %124, 22092
  br i1 %125, label %126, label %182

126:
  %127 = getelementptr inbounds i8, ptr %8, i16 2
  %128 = load i16, ptr %127, !tbaa !2
  call void @llvm.experimental.noalias.scope.decl(metadata !74)
  call void @llvm.lifetime.start.p0(i64 4, ptr nonnull %3)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %2)
  store i32 0, ptr %3, align 2, !noalias !75
  %129 = icmp eq i16 %128, 0
  br i1 %129, label %149, label %130

130:
  %131 = addrspacecast ptr %3 to ptr addrspace(5)
  %132 = addrspacecast ptr %2 to ptr addrspace(5)
  br label %133

133:
  %134 = phi i16 [ %145, %138 ], [ %128, %130 ]
  %135 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %130 ], [ %141, %138 ]
  call cc 1006 addrspace(1) void @read_exact(ptr addrspace(5) %132, ptr addrspace(1) %117, ptr addrspace(5) %131, i16 4)
  %136 = load i8, ptr %2, !tbaa !2, !range !31, !noalias !75
  %137 = icmp eq i8 %136, 0
  br i1 %137, label %138, label %146

138:
  %139 = getelementptr i8, ptr %135, i16 -4
  %140 = load i16, ptr %139
  %141 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %135, i16 1, i16 4)
  %142 = shl i16 %140, 2
  %143 = getelementptr inbounds i8, ptr %141, i16 %142
  %144 = load i32, ptr %3, align 2, !noalias !75
  store i32 %144, ptr %143, align 1
  %145 = add i16 %134, -1
  %exitcond1 = icmp eq i16 %145, 0
  br i1 %exitcond1, label %149, label %133

146:
  %147 = getelementptr inbounds nuw i8, ptr %2, i16 2
  %copyload4 = load ptr, ptr %147, align 1
  %148 = getelementptr inbounds nuw i8, ptr %2, i16 4
  %copyload61 = load i16, ptr %148, align 1
  call cc 1005 addrspace(1) void @N$BDRP(ptr %135)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %2)
  call void @llvm.lifetime.end.p0(i64 4, ptr nonnull %3)
  br label %182

149:
  %.ph = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %126 ], [ %141, %138 ]
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %2)
  call void @llvm.lifetime.end.p0(i64 4, ptr nonnull %3)
  %150 = getelementptr inbounds i8, ptr %8, i16 4
  %151 = load i16, ptr %150, !tbaa !2
  call void @llvm.experimental.noalias.scope.decl(metadata !76)
  call void @llvm.experimental.noalias.scope.decl(metadata !77)
  call void @llvm.lifetime.start.p0(i64 9, ptr nonnull %1)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %0)
  %152 = icmp eq i16 %151, 0
  call void @llvm.memset.p0.i16(ptr nonnull align 1 %1, i8 0, i16 9, i1 false)
  br i1 %152, label %171, label %153

153:
  %154 = addrspacecast ptr %1 to ptr addrspace(5)
  %155 = addrspacecast ptr %0 to ptr addrspace(5)
  br label %156

156:
  %157 = phi i16 [ %167, %161 ], [ %151, %153 ]
  %158 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %153 ], [ %164, %161 ]
  call cc 1006 addrspace(1) void @read_exact(ptr addrspace(5) %155, ptr addrspace(1) %117, ptr addrspace(5) %154, i16 9)
  %159 = load i8, ptr %0, !tbaa !2, !range !30, !noalias !78
  %160 = icmp eq i8 %159, 0
  br i1 %160, label %161, label %168

161:
  %162 = getelementptr i8, ptr %158, i16 -4
  %163 = load i16, ptr %162
  %164 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %158, i16 1, i16 9)
  %165 = mul i16 %163, 9
  %166 = getelementptr inbounds i8, ptr %164, i16 %165
  call void @llvm.memcpy.p0.p0.i16(ptr %166, ptr nonnull %1, i16 9, i1 false)
  %167 = add i16 %157, -1
  %exitcond = icmp eq i16 %167, 0
  br i1 %exitcond, label %171, label %156

168:
  %169 = getelementptr inbounds nuw i8, ptr %0, i16 2
  %copyload8 = load ptr, ptr %169, align 1
  %170 = getelementptr inbounds nuw i8, ptr %0, i16 4
  %copyload101 = load i16, ptr %170, align 1
  call cc 1005 addrspace(1) void @N$BDRP(ptr %158)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %0)
  call void @llvm.lifetime.end.p0(i64 9, ptr nonnull %1)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %.ph)
  br label %182

171:
  %.ph1 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %149 ], [ %164, %161 ]
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %0)
  call void @llvm.lifetime.end.p0(i64 9, ptr nonnull %1)
  %172 = addrspacecast ptr %6 to ptr addrspace(5)
  %173 = getelementptr inbounds i8, ptr %8, i16 6
  %174 = load i16, ptr %173, !tbaa !2
  store i16 0, ptr %5, !tbaa !2
  %175 = getelementptr inbounds nuw i8, ptr %5, i16 2
  store i8 0, ptr %175, align 2, !tbaa !2
  %176 = addrspacecast ptr %5 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @"records[Face]"(ptr addrspace(5) %172, ptr addrspace(5) %116, i16 %174, ptr addrspace(5) %176)
  %177 = load i8, ptr %6, !tbaa !2, !range !25
  %178 = icmp eq i8 %177, 0
  br i1 %178, label %186, label %179

179:
  %180 = getelementptr inbounds i8, ptr %6, i16 2
  %copyload18 = load ptr, ptr %180, align 1
  %181 = getelementptr inbounds nuw i8, ptr %6, i16 4
  %copyload23 = load i16, ptr %181, align 1
  call cc 1005 addrspace(1) void @N$BDRP(ptr %.ph1)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %.ph)
  br label %182

182:
  %.ph5.ph = phi i16 [ %copyload23, %179 ], [ %copyload101, %168 ], [ %copyload61, %146 ], [ %copyload20, %120 ], [ undef, %123 ]
  %.ph7.ph = phi ptr [ %copyload18, %179 ], [ %copyload8, %168 ], [ %copyload4, %146 ], [ %copyload17, %120 ], [ inttoptr (i16 1 to ptr), %123 ]
  %183 = load i16, ptr addrspace(5) %116
  %184 = call addrspace(1) i16 @LL$CLOSE(i16 %183)
  br label %185

185:
  %.ph5 = phi i16 [ %copyload21, %106 ], [ %.ph5.ph, %182 ]
  %.ph7 = phi ptr [ null, %106 ], [ %.ph7.ph, %182 ]
  call void @llvm.lifetime.end.p0(i64 136, ptr nonnull %4)
  call void @llvm.lifetime.end.p0(i64 3, ptr nonnull %5)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %6)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %7)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %8)
  call void @llvm.lifetime.end.p0(i64 134, ptr nonnull %9)
  br label %b3

186:
  %187 = getelementptr inbounds i8, ptr %6, i16 2
  %188 = load ptr, ptr %187, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  %189 = load i16, ptr addrspace(5) %116
  %190 = call addrspace(1) i16 @LL$CLOSE(i16 %189)
  call void @llvm.lifetime.end.p0(i64 136, ptr nonnull %4)
  call void @llvm.lifetime.end.p0(i64 3, ptr nonnull %5)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %6)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %7)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %8)
  call void @llvm.lifetime.end.p0(i64 134, ptr nonnull %9)
  %191 = getelementptr i8, ptr %.ph, i16 -4
  %192 = load i16, ptr %191
  %193 = getelementptr i8, ptr %.ph1, i16 -4
  %194 = load i16, ptr %193
  %195 = getelementptr i8, ptr %188, i16 -4
  %196 = load i16, ptr %195
  %197 = shl i16 %192, 2
  %198 = add i16 %197, 8
  %199 = mul i16 %194, 9
  %200 = add i16 %198, %199
  %201 = mul i16 %196, 3
  %202 = add i16 %200, %201
  call cc 1005 addrspace(1) void @N$PU2(i16 %192)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  call cc 1005 addrspace(1) void @N$PU2(i16 %194)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  call cc 1005 addrspace(1) void @N$PU2(i16 %196)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  call cc 1005 addrspace(1) void @N$PU2(i16 %202)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  %203 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 4, i16 4)
  store i16 40, ptr %203
  %204 = getelementptr i8, ptr %203, i16 2
  store i16 50, ptr %204
  %205 = getelementptr inbounds nuw i8, ptr %203, i16 4
  store i16 40, ptr %205
  %206 = getelementptr i8, ptr %203, i16 6
  store i16 10, ptr %206
  %207 = getelementptr inbounds nuw i8, ptr %203, i16 8
  store i16 8, ptr %207
  %208 = getelementptr i8, ptr %203, i16 10
  store i16 20, ptr %208
  %209 = getelementptr inbounds nuw i8, ptr %203, i16 12
  store i16 8, ptr %209
  %210 = getelementptr i8, ptr %203, i16 14
  store i16 4, ptr %210
  %211 = getelementptr i8, ptr %203, i16 -4
  %212 = load i16, ptr %211
  %213 = icmp eq i16 %212, 0
  br i1 %213, label %300, label %214

214:
  %215 = getelementptr i8, ptr %188, i16 2
  br label %216

216:
  %217 = phi i16 [ %288, %281 ], [ 0, %214 ]
  %218 = shl i16 %217, 2
  %219 = getelementptr inbounds i8, ptr %203, i16 %218
  %220 = getelementptr i8, ptr %219, i16 2
  %221 = load i16, ptr %219
  %222 = load i16, ptr %220
  %223 = getelementptr i8, ptr %.ph1, i16 -4
  %224 = load i16, ptr %223
  br label %225

225:
  %226 = phi i16 [ 0, %216 ], [ %254, %236 ]
  %227 = icmp ult i16 %226, %224
  br i1 %227, label %229, label %228, !prof !22

228:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

229:
  %230 = mul i16 %226, 9
  %231 = getelementptr inbounds i8, ptr %.ph1, i16 %230
  %232 = load i16, ptr %231
  %233 = getelementptr i8, ptr %.ph, i16 -4
  %234 = load i16, ptr %233
  %235 = icmp ult i16 %232, %234
  br i1 %235, label %236, label %228, !prof !22

236:
  %237 = shl i16 %232, 2
  %238 = getelementptr inbounds i8, ptr %.ph, i16 %237
  %239 = load i8, ptr %238
  %240 = sext i8 %239 to i16
  %241 = mul i16 %221, %240
  %242 = getelementptr inbounds nuw i8, ptr %238, i16 1
  %243 = load i8, ptr %242
  %244 = sext i8 %243 to i16
  %245 = mul i16 %222, %244
  %246 = getelementptr i8, ptr %238, i16 2
  %247 = load i16, ptr %246
  %248 = sub i16 %241, %247
  %249 = add i16 %248, %245
  %250 = getelementptr i8, ptr %231, i16 2
  %251 = lshr i16 %249, 14
  %252 = and i16 %251, 2
  %253 = getelementptr inbounds nuw i8, ptr %250, i16 %252
  %254 = load i16, ptr %253
  %255 = icmp sgt i16 %254, -1
  br i1 %255, label %225, label %257

256:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

257:
  %258 = xor i16 %254, -1
  %259 = getelementptr i8, ptr %.ph1, i16 %230
  %260 = getelementptr i8, ptr %259, i16 6
  %261 = load i16, ptr %260
  %262 = getelementptr i8, ptr %.ph1, i16 %230
  %263 = getelementptr i8, ptr %262, i16 8
  %264 = load i8, ptr %263, align 2
  %265 = zext i8 %264 to i16
  %266 = add i16 %261, %265
  %267 = icmp ult i16 %261, %266
  br i1 %267, label %268, label %281

268:
  %269 = mul nsw i16 %265, -3
  %270 = mul i16 %261, 3
  %271 = mul nuw nsw i16 %265, 3
  %272 = add i16 %270, %271
  %273 = getelementptr i8, ptr %215, i16 %272
  br label %274

274:
  %275 = phi i16 [ %269, %268 ], [ %299, %289 ]
  %276 = phi i16 [ %298, %289 ], [ %261, %268 ]
  %277 = phi ptr [ %297, %289 ], [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %268 ]
  %278 = getelementptr i8, ptr %188, i16 -4
  %279 = load i16, ptr %278
  %280 = icmp ult i16 %276, %279
  br i1 %280, label %289, label %256, !prof !22

281:
  %282 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %257 ], [ %297, %289 ]
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6))
  %283 = getelementptr inbounds i8, ptr %203, i16 %218
  %284 = load i16, ptr %283
  call cc 1005 addrspace(1) void @N$PI2(i16 %284)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6))
  %285 = getelementptr i8, ptr %203, i16 %218
  %286 = getelementptr i8, ptr %285, i16 2
  %287 = load i16, ptr %286
  call cc 1005 addrspace(1) void @N$PI2(i16 %287)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str10, i16 6))
  call cc 1005 addrspace(1) void @N$PU2(i16 %258)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6))
  call cc 1005 addrspace(1) void @N$PU2(i16 %226)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str12, i16 6))
  call cc 1005 addrspace(1) void @N$PS(ptr %282)
  call cc 1005 addrspace(1) void @N$PN()
  call cc 1005 addrspace(1) void @N$BDRP(ptr %282)
  %288 = add nuw i16 %217, 1
  %exitcond3 = icmp eq i16 %288, %212
  br i1 %exitcond3, label %300, label %216

289:
  call cc 1005 addrspace(1) void @N$PBEG()
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  %290 = getelementptr i8, ptr %273, i16 %275
  %291 = load i8, ptr %290
  %292 = and i8 %291, 1
  %293 = icmp eq i8 %292, 0
  %294 = select i1 %293, i8 102, i8 98
  call cc 1005 addrspace(1) void @N$PC(i8 zeroext %294)
  %295 = lshr i8 %291, 1
  call cc 1005 addrspace(1) void @N$PU1(i8 zeroext %295)
  %296 = call cc 1005 addrspace(1) ptr @N$PEND()
  %297 = call cc 1005 addrspace(1) ptr @N$TCAT(ptr %277, ptr %296)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %277)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %296)
  %298 = add nuw i16 %276, 1
  %299 = add i16 %275, 3
  %exitcond2 = icmp eq i16 %299, 0
  br i1 %exitcond2, label %281, label %274

300:
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %203)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %188)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %.ph1)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %.ph)
  br label %common.ret

common.ret:
  %common.op = phi i16 [ 1, %b7 ], [ 1, %b10 ], [ 1, %b8 ], [ 0, %300 ]
  ret i16 %common.op

b3:
  %.ph8 = phi i16 [ %.ph5, %185 ], [ %extract.trunc1.pre-phi, %104 ]
  %.ph9 = phi ptr [ %.ph7, %185 ], [ %105, %104 ]
  %301 = ptrtoint ptr %.ph9 to i16
  %extract.trunc = trunc i16 %301 to i8
  switch i8 %extract.trunc, label %b8 [
    i8 0, label %b7
    i8 1, label %b10
  ]

b7:
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str13, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  br label %common.ret

b8:
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str15, i16 6))
  call cc 1005 addrspace(1) void @N$PU2(i16 %.ph8)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str16, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  br label %common.ret

b10:
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str14, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  br label %common.ret
}

define internal cc 1006 void @"records[Face]"(ptr addrspace(5) nocapture nofree writeonly %0, ptr addrspace(5) nocapture nofree %1, i16 %2, ptr addrspace(5) nocapture nofree readonly %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = addrspacecast ptr addrspace(5) %0 to ptr addrspace(1)
  %5 = addrspacecast ptr addrspace(5) %1 to ptr addrspace(1)
  %6 = addrspacecast ptr addrspace(5) %3 to ptr addrspace(1)
  %7 = alloca [8 x i8]
  %8 = alloca [3 x i8]
  call void @llvm.memcpy.p0.p1.i16(ptr nonnull %8, ptr addrspace(1) %6, i16 3, i1 false)
  %9 = icmp eq i16 %2, 0
  br i1 %9, label %b5, label %10

10:
  %11 = addrspacecast ptr %8 to ptr addrspace(5)
  %12 = addrspacecast ptr %7 to ptr addrspace(5)
  br label %b3

b3:
  %13 = phi i16 [ %26, %b7 ], [ %2, %10 ]
  %14 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %10 ], [ %23, %b7 ]
  call cc 1006 addrspace(1) void @read_exact(ptr addrspace(5) %12, ptr addrspace(1) %5, ptr addrspace(5) %11, i16 3)
  %15 = load i8, ptr %7, !tbaa !2, !range !29
  %16 = icmp eq i8 %15, 0
  br i1 %16, label %b7, label %b6

common.ret:
  %sink = phi ptr [ %14, %b6 ], [ null, %b5 ]
  call cc 1005 addrspace(1) void @N$BDRP(ptr %sink)
  ret void

b5:
  %17 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %b1 ], [ %23, %b7 ]
  store i8 0, ptr addrspace(5) %0
  %18 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store ptr %17, ptr addrspace(5) %18
  br label %common.ret

b6:
  store i8 1, ptr addrspace(5) %0
  %19 = getelementptr i8, ptr addrspace(1) %4, i16 2
  %20 = getelementptr inbounds nuw i8, ptr %7, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %19, ptr nonnull %20, i16 6, i1 false)
  br label %common.ret

b7:
  %21 = getelementptr i8, ptr %14, i16 -4
  %22 = load i16, ptr %21
  %23 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %14, i16 1, i16 3)
  %24 = mul i16 %22, 3
  %25 = getelementptr inbounds i8, ptr %23, i16 %24
  call void @llvm.memcpy.p0.p0.i16(ptr %25, ptr nonnull %8, i16 3, i1 false)
  %26 = add i16 %13, -1
  %exitcond = icmp eq i16 %26, 0
  br i1 %exitcond, label %b5, label %b3
}

define internal cc 1005 void @"written[Face]"(ptr addrspace(5) nocapture nofree writeonly initializes((0, 1)) "llrm.reads"="" "llrm.writes"="0:1,2:3,4:8" %0, i16 %1, ptr %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca [6 x i8]
  %4 = addrspacecast ptr %2 to ptr addrspace(1)
  %5 = addrspacecast ptr %3 to ptr addrspace(5)
  %6 = getelementptr i8, ptr %2, i16 -4
  %7 = load i16, ptr %6
  %8 = mul i16 %7, 3
  call cc 1006 addrspace(1) void @std.io.File.write_raw(ptr addrspace(5) %5, i16 %1, ptr addrspace(1) %4, i16 %8)
  %9 = load i8, ptr %3, !tbaa !2, !range !32
  %10 = icmp eq i8 %9, 0
  br i1 %10, label %common.ret, label %b2

common.ret:
  %sink = phi i8 [ 1, %b2 ], [ 0, %b1 ]
  store i8 %sink, ptr addrspace(5) %0
  ret void

b2:
  %11 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i8 0, ptr addrspace(5) %11
  %12 = getelementptr i8, ptr addrspace(5) %0, i16 4
  %13 = getelementptr inbounds nuw i8, ptr %3, i16 2
  %14 = load i32, ptr %13, align 1
  store i32 %14, ptr addrspace(5) %12, align 1
  br label %common.ret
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

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PBEG() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PC(i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU1(i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$PEND() addrspace(1)

declare cc 1005 ptr @N$TCAT(ptr, ptr) addrspace(1)

declare void @llvm.memcpy.p0.p1.i16(ptr noalias nocapture writeonly, ptr addrspace(1) noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.memset.p1.i16(ptr addrspace(1) nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare i16 @llvm.umax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.usub.sat.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
!21 = !{!"branch_weights", i32 1, i32 1048575}
!22 = !{!"branch_weights", i32 1048575, i32 1}
!23 = !{i8 0, i8 2}
!24 = !{i8 0, i8 2}
!25 = !{i8 0, i8 2}
!26 = !{i8 0, i8 2}
!27 = !{i8 0, i8 2}
!28 = !{i8 0, i8 3}
!29 = !{i8 0, i8 2}
!30 = !{i8 0, i8 2}
!31 = !{i8 0, i8 2}
!32 = !{i8 0, i8 2}
!33 = !{i8 0, i8 2}
!34 = !{i8 0, i8 2}
!35 = distinct !{!35, !"inlined"}
!36 = distinct !{!36, !35, !"inlined: argument 0"}
!37 = !{!36}
!38 = distinct !{!38, !35, !"inlined: argument 1"}
!39 = !{!38}
!40 = !{!36, !38}
!41 = !{!38}
!42 = !{!36}
!43 = distinct !{!43, !"inlined"}
!44 = distinct !{!44, !43, !"inlined: argument 0"}
!45 = !{!44}
!46 = !{!44}
!47 = distinct !{!47, !"inlined"}
!48 = distinct !{!48, !47, !"inlined: argument 0"}
!49 = !{!48}
!50 = distinct !{!50, !47, !"inlined: argument 1"}
!51 = !{!50}
!52 = !{!48}
!53 = !{!48, !50}
!54 = distinct !{!54, !"inlined"}
!55 = distinct !{!55, !54, !"inlined: argument 0"}
!56 = !{!55}
!57 = !{!55}
!58 = !{!66}
!59 = !{!66}
!60 = !{!63}
!61 = !{!64}
!62 = !{!63, !64}
!63 = distinct !{!63, !65, !"inlined: argument 0"}
!64 = distinct !{!64, !65, !"inlined: argument 1"}
!65 = distinct !{!65, !"inlined"}
!66 = distinct !{!66, !67, !"inlined: argument 0"}
!67 = distinct !{!67, !"inlined"}
!68 = distinct !{!68, !"inlined"}
!69 = distinct !{!69, !68, !"inlined: argument 0"}
!70 = !{!69}
!71 = !{!69}
!72 = !{!84}
!73 = !{!84}
!74 = !{!82}
!75 = !{!82}
!76 = !{!79}
!77 = !{!80}
!78 = !{!79, !80}
!79 = distinct !{!79, !81, !"inlined: argument 0"}
!80 = distinct !{!80, !81, !"inlined: argument 1"}
!81 = distinct !{!81, !"inlined"}
!82 = distinct !{!82, !83, !"inlined: argument 0"}
!83 = distinct !{!83, !"inlined"}
!84 = distinct !{!84, !85, !"inlined: argument 0"}
!85 = distinct !{!85, !"inlined"}
