target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [14 x i8] c"\08\00\07\00\07\00closed \00"
@$str2 = internal constant [35 x i8] c"\08\00\1C\00\1C\0012 15 x 11 30 28 err 27 9 10\00"
@$str3 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str4 = internal constant [15 x i8] c"\08\00\08\00\08\00skipped \00"
@$str5 = internal constant [11 x i8] c"\08\00\04\00\04\00feed\00"
@$str6 = internal constant [12 x i8] c"\08\00\05\00\05\00mean \00"
@$str7 = internal constant [12 x i8] c"\08\00\05\00\05\00alarm\00"
@$str8 = internal constant [16 x i8] c"\08\00\09\00\09\00alarm at \00"
@$str9 = internal constant [11 x i8] c"\08\00\04\00\04\00done\00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [54 x i8]
  %1 = alloca [54 x i8]
  store i32 0, ptr %1
  %sroa_idx1 = getelementptr inbounds nuw i8, ptr %1, i16 4
  store i16 0, ptr %sroa_idx1, align 2
  %sroa_idx2 = getelementptr inbounds nuw i8, ptr %1, i16 6
  store ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6), ptr %sroa_idx2, align 2
  %sroa_idx3 = getelementptr inbounds nuw i8, ptr %1, i16 8
  store i32 1835036, ptr %sroa_idx3
  %sroa_idx5 = getelementptr inbounds nuw i8, ptr %1, i16 12
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6) to ptr addrspace(1)), ptr %sroa_idx5, align 2
  %sroa_idx6 = getelementptr inbounds nuw i8, ptr %1, i16 16
  %sroa_idx16 = getelementptr inbounds nuw i8, ptr %1, i16 36
  store ptr null, ptr %sroa_idx16, align 2
  %sroa_idx17 = getelementptr inbounds nuw i8, ptr %1, i16 38
  store i16 0, ptr %sroa_idx17, align 2
  %sroa_idx18 = getelementptr inbounds nuw i8, ptr %1, i16 40
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %sroa_idx6, i8 0, i16 19, i1 false)
  store i8 1, ptr %sroa_idx18, align 2
  %2 = getelementptr inbounds nuw i8, ptr %1, i16 42
  %sroa_idx24 = getelementptr inbounds nuw i8, ptr %1, i16 52
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %2, i8 0, i16 10, i1 false)
  store i8 1, ptr %sroa_idx24, align 2
  %3 = addrspacecast ptr %1 to ptr addrspace(5)
  %4 = call cc 1005 addrspace(1) i32 @$state3.next(ptr addrspace(5) %3)
  %5 = trunc i32 %4 to i8
  %6 = icmp eq i8 %5, 0
  br i1 %6, label %7, label %b14

7:
  br label %b15

b14:
  %8 = getelementptr inbounds i8, ptr %1, i16 52
  %9 = load i8, ptr %8, align 2, !range !10
  %10 = icmp eq i8 %9, 0
  br i1 %10, label %b17, label %b20

b15:
  %11 = phi i32 [ %12, %b15 ], [ %4, %7 ]
  %extract.shift1 = lshr i32 %11, 16
  %extract.trunc2 = trunc nuw i32 %extract.shift1 to i16
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %extract.trunc2)
  tail call cc 1005 addrspace(1) void @N$PN()
  %12 = call cc 1005 addrspace(1) i32 @$state3.next(ptr addrspace(5) %3)
  %extract.trunc = trunc i32 %12 to i8
  %13 = icmp eq i8 %extract.trunc, 0
  br i1 %13, label %b15, label %b14

b17:
  store i32 0, ptr %0
  %sroa_idx29 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store i16 0, ptr %sroa_idx29, align 2
  %sroa_idx30 = getelementptr inbounds nuw i8, ptr %0, i16 6
  store ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6), ptr %sroa_idx30, align 2
  %sroa_idx31 = getelementptr inbounds nuw i8, ptr %0, i16 8
  store i32 1835036, ptr %sroa_idx31
  %sroa_idx33 = getelementptr inbounds nuw i8, ptr %0, i16 12
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6) to ptr addrspace(1)), ptr %sroa_idx33, align 2
  %sroa_idx34 = getelementptr inbounds nuw i8, ptr %0, i16 16
  %sroa_idx44 = getelementptr inbounds nuw i8, ptr %0, i16 36
  store ptr null, ptr %sroa_idx44, align 2
  %sroa_idx45 = getelementptr inbounds nuw i8, ptr %0, i16 38
  store i16 0, ptr %sroa_idx45, align 2
  %sroa_idx46 = getelementptr inbounds nuw i8, ptr %0, i16 40
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %sroa_idx34, i8 0, i16 19, i1 false)
  store i8 1, ptr %sroa_idx46, align 2
  %14 = getelementptr inbounds nuw i8, ptr %0, i16 42
  %sroa_idx52 = getelementptr inbounds nuw i8, ptr %0, i16 52
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %14, i8 0, i16 10, i1 false)
  store i8 1, ptr %sroa_idx52, align 2
  %15 = addrspacecast ptr %0 to ptr addrspace(5)
  br label %b33

b20:
  %16 = getelementptr inbounds i8, ptr %1, i16 36
  %17 = load ptr, ptr %16, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %17)
  %18 = getelementptr inbounds i8, ptr %1, i16 40
  %19 = load i8, ptr %18, align 2, !tbaa !2, !range !11
  %20 = icmp eq i8 %19, 0
  br i1 %20, label %b17, label %b22

b22:
  %21 = getelementptr inbounds i8, ptr %1, i16 6
  %22 = load ptr, ptr %21, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %22)
  %23 = getelementptr inbounds i8, ptr %1, i16 34
  %24 = load i8, ptr %23, align 2, !tbaa !2, !range !12
  %25 = icmp eq i8 %24, 0
  br i1 %25, label %b23, label %b24

b23:
  %26 = getelementptr inbounds i8, ptr %1, i16 28
  %27 = load ptr, ptr %26, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %27)
  %28 = getelementptr inbounds i8, ptr %1, i16 32
  %29 = load ptr, ptr %28, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %29)
  br label %b17

b24:
  %30 = getelementptr inbounds i8, ptr %1, i16 16
  %31 = addrspacecast ptr %30 to ptr addrspace(5)
  %32 = load ptr, ptr addrspace(5) %31
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %32)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %32)
  br label %b23

b33:
  %33 = call cc 1005 addrspace(1) i32 @$state3.next(ptr addrspace(5) %15)
  %extract.trunc3 = trunc i32 %33 to i8
  %34 = icmp eq i8 %extract.trunc3, 0
  br i1 %34, label %b38, label %b35

b35:
  %35 = getelementptr inbounds i8, ptr %0, i16 52
  %36 = load i8, ptr %35, align 2, !range !15
  %37 = icmp eq i8 %36, 0
  br i1 %37, label %b43, label %b46

b38:
  %extract.shift3 = lshr i32 %33, 16
  %extract.trunc5 = trunc nuw i32 %extract.shift3 to i16
  %38 = icmp sgt i16 %extract.trunc5, 20
  br i1 %38, label %b39, label %b33

b39:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %extract.trunc5)
  tail call cc 1005 addrspace(1) void @N$PN()
  br label %b35

b43:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 0

b46:
  %39 = getelementptr inbounds i8, ptr %0, i16 36
  %40 = load ptr, ptr %39, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %40)
  %41 = getelementptr inbounds i8, ptr %0, i16 40
  %42 = load i8, ptr %41, align 2, !tbaa !2, !range !16
  %43 = icmp eq i8 %42, 0
  br i1 %43, label %b43, label %b48

b48:
  %44 = getelementptr inbounds i8, ptr %0, i16 6
  %45 = load ptr, ptr %44, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %45)
  %46 = getelementptr inbounds i8, ptr %0, i16 34
  %47 = load i8, ptr %46, align 2, !tbaa !2, !range !17
  %48 = icmp eq i8 %47, 0
  br i1 %48, label %b49, label %b50

b49:
  %49 = getelementptr inbounds i8, ptr %0, i16 28
  %50 = load ptr, ptr %49, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %50)
  %51 = getelementptr inbounds i8, ptr %0, i16 32
  %52 = load ptr, ptr %51, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %52)
  br label %b43

b50:
  %53 = getelementptr inbounds i8, ptr %0, i16 16
  %54 = addrspacecast ptr %53 to ptr addrspace(5)
  %55 = load ptr, ptr addrspace(5) %54
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %55)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %55)
  br label %b49
}

define internal cc 1005 range(i32 0, -65535) i32 @$state3.next(ptr addrspace(5) nocapture nofree %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b2:
  %1 = addrspacecast ptr addrspace(5) %0 to ptr addrspace(1)
  %2 = load i16, ptr addrspace(5) %0
  %3 = getelementptr inbounds nuw i8, ptr addrspace(1) %1, i16 36
  %4 = getelementptr inbounds nuw i8, ptr addrspace(1) %1, i16 2
  %5 = getelementptr inbounds nuw i8, ptr addrspace(1) %1, i16 4
  %6 = getelementptr inbounds nuw i8, ptr addrspace(1) %1, i16 18
  switch i16 %2, label %b35 [
    i16 0, label %b7
    i16 2, label %15
    i16 3, label %7
    i16 4, label %b22
    i16 5, label %b30
    i16 6, label %b2.jt2
    i16 7, label %b2.jt2
    i16 8, label %b2.jt2
  ]

7:
  %8 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 50
  %9 = load i16, ptr addrspace(5) %8
  br label %b17

b2.jt1:
  %10 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 52
  store i8 0, ptr addrspace(5) %10, align 2
  tail call void @llvm.memset.p1.i16(ptr addrspace(1) nonnull align 2 %4, i8 0, i16 33, i1 false)
  tail call void @llvm.memset.p1.i16(ptr addrspace(1) nonnull align 2 %3, i8 0, i16 5, i1 false)
  br label %b35

b2.jt3:
  %11 = phi i16 [ %274, %272 ], [ %55, %54 ]
  %12 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 2
  store i16 7, ptr addrspace(5) %12, !alias.scope !70
  %13 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 50
  store i16 %11, ptr addrspace(5) %13
  store i16 3, ptr addrspace(5) %0
  br label %b17

b2.jt2:
  store i16 2, ptr addrspace(5) %0
  br label %15

b7:
  %14 = getelementptr inbounds nuw i8, ptr addrspace(1) %1, i16 42
  tail call void @llvm.memset.p1.i16(ptr addrspace(1) nonnull align 2 %14, i8 0, i16 8, i1 false)
  br label %b2.jt2

15:
  tail call void @llvm.experimental.noalias.scope.decl(metadata !69)
  %16 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 28
  %17 = load ptr, ptr addrspace(5) %16, align 2
  %18 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 36
  %19 = load ptr, ptr addrspace(5) %18, align 2
  %20 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 32
  %21 = load ptr, ptr addrspace(5) %20, align 2
  %22 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 30
  %23 = load i16, ptr addrspace(5) %22, align 2
  %24 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 2
  %25 = load i16, ptr addrspace(5) %24, align 2
  %26 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 18
  %27 = load i16, ptr addrspace(5) %26, align 2
  %28 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 4
  %29 = load i16, ptr addrspace(5) %28, align 2
  %30 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 6
  %31 = load ptr, ptr addrspace(5) %30, align 2
  %32 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 34
  %33 = load i8, ptr addrspace(5) %32, align 2
  %34 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 16
  %35 = load ptr, ptr addrspace(5) %34, align 2
  %36 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 20
  %37 = load i16, ptr addrspace(5) %36, align 2
  %38 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 24
  %39 = load ptr addrspace(1), ptr addrspace(5) %38, align 2
  %40 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 8
  %41 = load i16, ptr addrspace(5) %40, !alias.scope !71
  %42 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 10
  %43 = load i16, ptr addrspace(5) %42, !alias.scope !71
  %44 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 12
  %45 = load ptr addrspace(1), ptr addrspace(5) %44, !alias.scope !71
  switch i16 %25, label %b22 [
    i16 0, label %57
    i16 2, label %57
    i16 3, label %198
    i16 4, label %229
    i16 5, label %247
    i16 6, label %272
    i16 7, label %247
    i16 8, label %46
  ]

46:
  br label %260

47:
  %48 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 4
  store i16 5, ptr addrspace(5) %48, !alias.scope !71
  %49 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 32
  store ptr null, ptr addrspace(5) %49, !alias.scope !71
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %68), !noalias !70
  %50 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 36
  store ptr %77, ptr addrspace(5) %50, !alias.scope !70
  %51 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 2
  store i16 3, ptr addrspace(5) %51, !alias.scope !70
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null), !noalias !70
  br label %198

52:
  %53 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 40
  store i8 0, ptr addrspace(5) %53, align 2, !alias.scope !70
  tail call void @llvm.memset.p1.i16(ptr addrspace(1) nonnull align 2 %5, i8 0, i16 31, i1 false)
  br label %b22

54:
  %55 = phi i16 [ 0, %198 ], [ %227, %223 ]
  %56 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 38
  store i16 %55, ptr addrspace(5) %56, !alias.scope !70
  br label %b2.jt3

57:
  %58 = phi ptr [ %17, %15 ], [ %248, %247 ], [ %17, %15 ]
  %59 = phi ptr [ %21, %15 ], [ %250, %247 ], [ %21, %15 ]
  %60 = phi i16 [ %23, %15 ], [ %251, %247 ], [ %23, %15 ]
  %61 = phi i16 [ %27, %15 ], [ %252, %247 ], [ %27, %15 ]
  %62 = phi i16 [ %29, %15 ], [ %253, %247 ], [ %29, %15 ]
  %63 = phi ptr [ %31, %15 ], [ %254, %247 ], [ %31, %15 ]
  %64 = phi i8 [ %33, %15 ], [ %255, %247 ], [ %33, %15 ]
  %65 = phi ptr [ %35, %15 ], [ %256, %247 ], [ %35, %15 ]
  %66 = phi i16 [ %37, %15 ], [ %257, %247 ], [ %37, %15 ]
  %67 = phi ptr addrspace(1) [ %39, %15 ], [ %258, %247 ], [ %39, %15 ]
  %68 = phi ptr [ %19, %15 ], [ null, %247 ], [ %19, %15 ]
  tail call void @llvm.experimental.noalias.scope.decl(metadata !55), !noalias !70
  br label %69

69:
  %70 = phi ptr addrspace(1) [ %106, %182 ], [ %67, %57 ]
  %71 = phi i16 [ %107, %182 ], [ %66, %57 ]
  %72 = phi ptr [ %108, %182 ], [ %65, %57 ]
  %73 = phi i8 [ %109, %182 ], [ %64, %57 ]
  %74 = phi ptr [ %110, %182 ], [ %63, %57 ]
  %75 = phi i16 [ %storemerge, %182 ], [ %61, %57 ]
  %76 = phi i16 [ %122, %182 ], [ %60, %57 ]
  %77 = phi ptr [ %125, %182 ], [ %59, %57 ]
  %78 = phi ptr [ null, %182 ], [ %58, %57 ]
  %79 = phi ptr addrspace(1) [ %112, %182 ], [ %67, %57 ]
  %80 = phi i16 [ %113, %182 ], [ %66, %57 ]
  %81 = phi ptr [ %114, %182 ], [ %65, %57 ]
  %82 = phi i8 [ %115, %182 ], [ %64, %57 ]
  %83 = phi ptr [ %116, %182 ], [ %63, %57 ]
  %84 = phi i16 [ 3, %182 ], [ %62, %57 ]
  %85 = phi i16 [ %123, %182 ], [ %60, %57 ]
  switch i16 %84, label %229 [
    i16 0, label %93
    i16 2, label %105
    i16 3, label %47
    i16 4, label %187
    i16 5, label %196
  ]

86:
  %87 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 16
  store ptr null, ptr addrspace(5) %87, !alias.scope !71
  %88 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 34
  store i8 0, ptr addrspace(5) %88, align 2, !alias.scope !71
  %89 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 6
  %90 = load ptr, ptr addrspace(5) %89, !alias.scope !71
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %90)
  store ptr null, ptr addrspace(5) %89, !alias.scope !71
  br label %229

91:
  %92 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 4
  store i16 4, ptr addrspace(5) %92, !alias.scope !71
  br label %187

93:
  %94 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 6
  store ptr null, ptr addrspace(5) %94, !alias.scope !71
  %95 = icmp eq i8 %82, 0
  br i1 %95, label %96, label %104

96:
  %97 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 16
  store ptr %83, ptr addrspace(5) %97, !alias.scope !71
  %98 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 34
  store i8 1, ptr addrspace(5) %98, align 2, !alias.scope !71
  %99 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 20
  store i16 %41, ptr addrspace(5) %99, !alias.scope !71
  %100 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 22
  store i16 %43, ptr addrspace(5) %100, !alias.scope !71
  %101 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 24
  store ptr addrspace(1) %45, ptr addrspace(5) %101, !alias.scope !71
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %78), !noalias !71
  %102 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 28
  store ptr null, ptr addrspace(5) %102, !alias.scope !71
  %103 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 30
  store i16 0, ptr addrspace(5) %103, !alias.scope !71
  br label %105

104:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6)), !noalias !71
  tail call cc 1005 addrspace(1) void @N$PS(ptr %81), !noalias !71
  tail call cc 1005 addrspace(1) void @N$PN(), !noalias !71
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %81), !noalias !71
  br label %96

105:
  %106 = phi ptr addrspace(1) [ %70, %196 ], [ %45, %96 ], [ %70, %69 ]
  %107 = phi i16 [ %71, %196 ], [ %41, %96 ], [ %71, %69 ]
  %108 = phi ptr [ %72, %196 ], [ %83, %96 ], [ %72, %69 ]
  %109 = phi i8 [ %73, %196 ], [ 1, %96 ], [ %73, %69 ]
  %110 = phi ptr [ %74, %196 ], [ null, %96 ], [ %74, %69 ]
  %111 = phi i16 [ %76, %196 ], [ 0, %96 ], [ %76, %69 ]
  %112 = phi ptr addrspace(1) [ %79, %69 ], [ %79, %196 ], [ %45, %96 ]
  %113 = phi i16 [ %80, %69 ], [ %80, %196 ], [ %41, %96 ]
  %114 = phi ptr [ %81, %69 ], [ %81, %196 ], [ %83, %96 ]
  %115 = phi i8 [ %82, %69 ], [ %82, %196 ], [ 1, %96 ]
  %116 = phi ptr [ %83, %69 ], [ %83, %196 ], [ null, %96 ]
  %117 = phi ptr [ %77, %69 ], [ null, %196 ], [ %77, %96 ]
  %118 = phi i16 [ %85, %69 ], [ %85, %196 ], [ 0, %96 ]
  %119 = phi i16 [ %75, %69 ], [ %75, %196 ], [ 0, %96 ]
  %120 = phi ptr [ %78, %69 ], [ %78, %196 ], [ null, %96 ]
  tail call void @llvm.experimental.noalias.scope.decl(metadata !57), !noalias !71
  br label %121

121:
  %122 = phi i16 [ %175, %174 ], [ %111, %105 ]
  %123 = phi i16 [ %176, %174 ], [ %118, %105 ]
  %124 = phi i16 [ %177, %174 ], [ %118, %105 ]
  %125 = phi ptr [ %178, %174 ], [ %120, %105 ]
  %126 = phi i16 [ %119, %105 ], [ %sink, %174 ]
  switch i16 %126, label %91 [
    i16 0, label %127
    i16 2, label %130
    i16 3, label %133
    i16 4, label %141
    i16 5, label %144
    i16 6, label %149
    i16 7, label %154
    i16 8, label %174
    i16 9, label %181
    i16 10, label %167
    i16 11, label %168
    i16 12, label %169
    i16 13, label %180
    i16 14, label %171
    i16 15, label %172
    i16 16, label %171
  ]

127:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %125), !noalias !72
  %128 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 28
  store ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6), ptr addrspace(5) %128, !alias.scope !72
  %129 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 30
  store i16 0, ptr addrspace(5) %129, !alias.scope !72
  br label %174

130:
  %131 = icmp ult i16 %124, %113
  %132 = select i1 %131, i16 3, i16 5
  br label %174

133:
  %134 = icmp ult i16 %124, %113
  br i1 %134, label %136, label %135, !prof !33

135:
  tail call cc 1005 addrspace(1) void @N$EBND(), !noalias !72
  unreachable

136:
  %137 = getelementptr inbounds i8, ptr addrspace(1) %112, i16 %124
  %138 = load i8, ptr addrspace(1) %137, !noalias !72
  %139 = icmp eq i8 %138, 32
  %140 = select i1 %139, i16 6, i16 7
  br label %174

141:
  %142 = add i16 %124, 1
  %143 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 30
  store i16 %142, ptr addrspace(5) %143, !alias.scope !72
  br label %174

144:
  %145 = getelementptr i8, ptr %125, i16 -4
  %146 = load i16, ptr %145, !noalias !72
  %147 = icmp eq i16 %146, 0
  %148 = select i1 %147, i16 14, i16 13
  br label %174

149:
  %150 = getelementptr i8, ptr %125, i16 -4
  %151 = load i16, ptr %150, !noalias !72
  %152 = icmp eq i16 %151, 0
  %153 = select i1 %152, i16 10, i16 9
  br label %174

154:
  %155 = getelementptr i8, ptr %125, i16 -4
  %156 = load i16, ptr %155, !noalias !72
  %157 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr %125, i16 1, i16 1), !noalias !72
  %158 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 28
  store ptr %157, ptr addrspace(5) %158, !alias.scope !72
  %159 = icmp ult i16 %124, %113
  br i1 %159, label %160, label %135, !prof !33

160:
  %161 = getelementptr inbounds i8, ptr %157, i16 %156
  %162 = getelementptr inbounds i8, ptr addrspace(1) %112, i16 %124
  %163 = load i8, ptr addrspace(1) %162, !noalias !72
  store i8 %163, ptr %161, !noalias !72
  %164 = getelementptr i8, ptr %157, i16 -4
  %165 = load i16, ptr %164, !noalias !72
  %166 = getelementptr inbounds i8, ptr %157, i16 %165
  store i8 0, ptr %166, !noalias !72
  br label %174

167:
  br label %174

168:
  br label %174

169:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %125), !noalias !72
  %170 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 28
  store ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6), ptr addrspace(5) %170, !alias.scope !72
  br label %174

171:
  br label %174

172:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %125), !noalias !72
  %173 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 28
  store ptr null, ptr addrspace(5) %173, !alias.scope !72
  br label %174

174:
  %175 = phi i16 [ %122, %172 ], [ %122, %171 ], [ %122, %169 ], [ %122, %168 ], [ %122, %167 ], [ %122, %160 ], [ %122, %149 ], [ %122, %144 ], [ %142, %141 ], [ %122, %136 ], [ %122, %130 ], [ 0, %127 ], [ %122, %121 ]
  %176 = phi i16 [ %123, %172 ], [ %123, %171 ], [ %123, %169 ], [ %123, %168 ], [ %123, %167 ], [ %123, %160 ], [ %123, %149 ], [ %123, %144 ], [ %142, %141 ], [ %123, %136 ], [ %123, %130 ], [ 0, %127 ], [ %123, %121 ]
  %sink = phi i16 [ 4, %121 ], [ 1, %172 ], [ 15, %171 ], [ 11, %169 ], [ 8, %168 ], [ 11, %167 ], [ 8, %160 ], [ %132, %130 ], [ %153, %149 ], [ %140, %136 ], [ %148, %144 ], [ 2, %141 ], [ 2, %127 ]
  %177 = phi i16 [ %124, %121 ], [ %124, %172 ], [ %124, %171 ], [ %124, %169 ], [ %124, %168 ], [ %124, %167 ], [ %124, %160 ], [ %124, %130 ], [ %124, %149 ], [ %124, %136 ], [ %124, %144 ], [ %142, %141 ], [ 0, %127 ]
  %178 = phi ptr [ %125, %121 ], [ null, %172 ], [ %125, %171 ], [ getelementptr inbounds nuw (i8, ptr @$str3, i16 6), %169 ], [ %125, %168 ], [ %125, %167 ], [ %157, %160 ], [ %125, %130 ], [ %125, %149 ], [ %125, %136 ], [ %125, %144 ], [ %125, %141 ], [ getelementptr inbounds nuw (i8, ptr @$str3, i16 6), %127 ]
  %179 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 18
  store i16 %sink, ptr addrspace(5) %179, !alias.scope !72
  br label %121

180:
  br label %182

181:
  br label %182

182:
  %storemerge = phi i16 [ 16, %180 ], [ 12, %181 ]
  %183 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 18
  store i16 %storemerge, ptr addrspace(5) %183, !alias.scope !71
  %184 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 28
  store ptr null, ptr addrspace(5) %184, !alias.scope !71
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %117), !noalias !71
  %185 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 32
  store ptr %125, ptr addrspace(5) %185, !alias.scope !71
  %186 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 4
  store i16 3, ptr addrspace(5) %186, !alias.scope !71
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null), !noalias !71
  br label %69

187:
  %188 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 28
  %189 = load ptr, ptr addrspace(5) %188, !alias.scope !71
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %189), !noalias !71
  tail call void @llvm.memset.p1.i16(ptr addrspace(1) nonnull align 2 %6, i8 0, i16 14, i1 false)
  %190 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 34
  %191 = load i8, ptr addrspace(5) %190, align 2, !range !31, !alias.scope !71
  %192 = icmp eq i8 %191, 0
  br i1 %192, label %86, label %193

193:
  %194 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 16
  %195 = load ptr, ptr addrspace(5) %194, !alias.scope !71
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %195)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %195)
  br label %86

196:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %77), !noalias !71
  %197 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 32
  store ptr null, ptr addrspace(5) %197, !alias.scope !71
  br label %105

198:
  %199 = phi ptr [ %78, %47 ], [ %17, %15 ]
  %200 = phi ptr [ %77, %47 ], [ %19, %15 ]
  %201 = phi ptr [ null, %47 ], [ %21, %15 ]
  %202 = phi i16 [ %76, %47 ], [ %23, %15 ]
  %203 = phi i16 [ %75, %47 ], [ %27, %15 ]
  %204 = phi i16 [ 5, %47 ], [ %29, %15 ]
  %205 = phi ptr [ %74, %47 ], [ %31, %15 ]
  %206 = phi i8 [ %73, %47 ], [ %33, %15 ]
  %207 = phi ptr [ %72, %47 ], [ %35, %15 ]
  %208 = phi i16 [ %71, %47 ], [ %37, %15 ]
  %209 = phi ptr addrspace(1) [ %70, %47 ], [ %39, %15 ]
  %210 = getelementptr i8, ptr %200, i16 -4
  %211 = load i16, ptr %210, !noalias !70
  tail call void @llvm.experimental.noalias.scope.decl(metadata !59), !noalias !70
  %212 = icmp eq i16 %211, 0
  br i1 %212, label %54, label %213

213:
  %214 = sub i16 0, %211
  %215 = getelementptr i8, ptr %200, i16 %211
  br label %216

216:
  %217 = phi i16 [ %214, %213 ], [ %math, %223 ]
  %218 = phi i16 [ %227, %223 ], [ 0, %213 ]
  %219 = getelementptr i8, ptr %215, i16 %217
  %220 = load i8, ptr %219, !alias.scope !60, !noalias !70
  %221 = add i8 %220, -58
  %222 = icmp ult i8 %221, -10
  br i1 %222, label %260, label %223

223:
  %224 = mul i16 %218, 10
  %225 = zext nneg i8 %220 to i16
  %226 = add i16 %224, -48
  %227 = add i16 %226, %225
  %228 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %217, i16 1)
  %math = extractvalue { i16, i1 } %228, 0
  %ov = extractvalue { i16, i1 } %228, 1
  br i1 %ov, label %54, label %216

229:
  %230 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 40
  %231 = load i8, ptr addrspace(5) %230, align 2, !range !28, !alias.scope !70
  %232 = icmp eq i8 %231, 0
  br i1 %232, label %52, label %233

233:
  %234 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 6
  %235 = load ptr, ptr addrspace(5) %234, !alias.scope !70
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %235)
  %236 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 34
  %237 = load i8, ptr addrspace(5) %236, align 2, !range !29, !alias.scope !70
  %238 = icmp eq i8 %237, 0
  br i1 %238, label %239, label %244

239:
  %240 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 28
  %241 = load ptr, ptr addrspace(5) %240, !alias.scope !70
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %241)
  %242 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 32
  %243 = load ptr, ptr addrspace(5) %242, !alias.scope !70
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %243)
  br label %52

244:
  %245 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 16
  %246 = load ptr, ptr addrspace(5) %245, !alias.scope !70
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %246)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %246)
  br label %239

247:
  %248 = phi ptr [ %261, %260 ], [ %17, %15 ], [ %17, %15 ]
  %249 = phi ptr [ %262, %260 ], [ %19, %15 ], [ %19, %15 ]
  %250 = phi ptr [ %263, %260 ], [ %21, %15 ], [ %21, %15 ]
  %251 = phi i16 [ %264, %260 ], [ %23, %15 ], [ %23, %15 ]
  %252 = phi i16 [ %265, %260 ], [ %27, %15 ], [ %27, %15 ]
  %253 = phi i16 [ %266, %260 ], [ %29, %15 ], [ %29, %15 ]
  %254 = phi ptr [ %267, %260 ], [ %31, %15 ], [ %31, %15 ]
  %255 = phi i8 [ %268, %260 ], [ %33, %15 ], [ %33, %15 ]
  %256 = phi ptr [ %269, %260 ], [ %35, %15 ], [ %35, %15 ]
  %257 = phi i16 [ %270, %260 ], [ %37, %15 ], [ %37, %15 ]
  %258 = phi ptr addrspace(1) [ %271, %260 ], [ %39, %15 ], [ %39, %15 ]
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %249), !noalias !70
  %259 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 36
  store ptr null, ptr addrspace(5) %259, !alias.scope !70
  br label %57

260:
  %261 = phi ptr [ %17, %46 ], [ %199, %216 ]
  %262 = phi ptr [ %19, %46 ], [ %200, %216 ]
  %263 = phi ptr [ %21, %46 ], [ %201, %216 ]
  %264 = phi i16 [ %23, %46 ], [ %202, %216 ]
  %265 = phi i16 [ %27, %46 ], [ %203, %216 ]
  %266 = phi i16 [ %29, %46 ], [ %204, %216 ]
  %267 = phi ptr [ %31, %46 ], [ %205, %216 ]
  %268 = phi i8 [ %33, %46 ], [ %206, %216 ]
  %269 = phi ptr [ %35, %46 ], [ %207, %216 ]
  %270 = phi i16 [ %37, %46 ], [ %208, %216 ]
  %271 = phi ptr addrspace(1) [ %39, %46 ], [ %209, %216 ]
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6)), !noalias !70
  tail call cc 1005 addrspace(1) void @N$PS(ptr %262), !noalias !70
  tail call cc 1005 addrspace(1) void @N$PN(), !noalias !70
  br label %247

272:
  %273 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 38
  %274 = load i16, ptr addrspace(5) %273, !alias.scope !70
  br label %b2.jt3

b17:
  %275 = phi i16 [ %9, %7 ], [ %11, %b2.jt3 ]
  %276 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 48
  %277 = load i16, ptr addrspace(5) %276
  %278 = urem i16 %277, 3
  %279 = shl nuw nsw i16 %278, 1
  %280 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 %279
  %281 = getelementptr inbounds i8, ptr addrspace(5) %280, i16 42
  store i16 %275, ptr addrspace(5) %281
  %282 = load i16, ptr addrspace(5) %276
  %283 = add i16 %282, 1
  store i16 %283, ptr addrspace(5) %276
  %284 = icmp ugt i16 %283, 2
  br i1 %284, label %b30, label %b2.jt2

b22:
  %285 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 52
  %286 = load i8, ptr addrspace(5) %285, align 2, !range !25
  %287 = icmp eq i8 %286, 0
  br i1 %287, label %b2.jt1, label %b24

b24:
  %288 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 36
  %289 = load ptr, ptr addrspace(5) %288
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %289)
  %290 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 40
  %291 = load i8, ptr addrspace(5) %290, align 2, !range !26
  %292 = icmp eq i8 %291, 0
  br i1 %292, label %b2.jt1, label %b26

b26:
  %293 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 6
  %294 = load ptr, ptr addrspace(5) %293
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %294)
  %295 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 34
  %296 = load i8, ptr addrspace(5) %295, align 2, !range !27
  %297 = icmp eq i8 %296, 0
  br i1 %297, label %b27, label %b28

b27:
  %298 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 28
  %299 = load ptr, ptr addrspace(5) %298
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %299)
  %300 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 32
  %301 = load ptr, ptr addrspace(5) %300
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %301)
  br label %b2.jt1

b28:
  %302 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 16
  %303 = load ptr, ptr addrspace(5) %302
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %303)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %303)
  br label %b27

common.ret:
  %common.op = phi i32 [ %insert.shift1, %b30 ], [ 1, %b35 ]
  ret i32 %common.op

b30:
  store i16 8, ptr addrspace(5) %0
  %304 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 42
  %305 = load i16, ptr addrspace(5) %304
  %306 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 44
  %307 = load i16, ptr addrspace(5) %306
  %308 = add i16 %307, %305
  %309 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 46
  %310 = load i16, ptr addrspace(5) %309
  %311 = add i16 %308, %310
  %312 = sdiv i16 %311, 3
  %313 = srem i16 %311, 3
  %314 = ashr i16 %313, 15
  %315 = add nsw i16 %314, %312
  %insert.ext3 = zext i16 %315 to i32
  %insert.shift1 = shl nuw i32 %insert.ext3, 16
  br label %common.ret

b35:
  store i16 1, ptr addrspace(5) %0
  br label %common.ret
}

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

declare void @llvm.memset.p1.i16(ptr addrspace(1) nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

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
!29 = !{i8 0, i8 2}
!30 = !{i8 0, i8 2}
!31 = !{i8 0, i8 2}
!32 = !{!"branch_weights", i32 1, i32 1048575}
!33 = !{!"branch_weights", i32 1048575, i32 1}
!34 = !{i8 0, i8 2}
!35 = !{i8 0, i8 2}
!36 = !{i8 0, i8 2}
!37 = !{i8 0, i8 2}
!38 = distinct !{!38, !"inlined"}
!39 = distinct !{!39, !38, !"inlined: argument 0"}
!40 = !{!39}
!41 = !{!39}
!42 = distinct !{!42, !"inlined"}
!43 = distinct !{!43, !42, !"inlined: argument 0"}
!44 = !{!43}
!45 = !{!43}
!46 = !{!48}
!47 = !{!48}
!48 = distinct !{!48, !49, !"inlined: argument 0"}
!49 = distinct !{!49, !"inlined"}
!50 = distinct !{!50, !"inlined"}
!51 = distinct !{!51, !50, !"inlined: argument 0"}
!52 = !{!51}
!53 = !{!51}
!54 = !{!48, !51}
!55 = !{!64}
!56 = !{!64}
!57 = !{!63}
!58 = !{!63, !64}
!59 = !{!61}
!60 = !{!61}
!61 = distinct !{!61, !62, !"inlined: argument 0"}
!62 = distinct !{!62, !"inlined"}
!63 = distinct !{!63, !66, !"inlined: argument 0"}
!64 = distinct !{!64, !65, !"inlined: argument 0"}
!65 = distinct !{!65, !"inlined"}
!66 = distinct !{!66, !"inlined"}
!67 = distinct !{!67, !"inlined"}
!68 = distinct !{!68, !67, !"inlined: argument 0"}
!69 = !{!68}
!70 = !{!68}
!71 = !{!64, !68}
!72 = !{!63, !64, !68}
