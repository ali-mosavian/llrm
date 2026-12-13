target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

%struct.Osc = type { %struct.Dev, i32, i32, i32, i32, i8, i32, [6 x i32], [6 x i32], [6 x i32], i32, i32, i32, i32, i32, i32, i32, [2 x i32], i32, i32, i32, i32, i32, i32, i32, [2 x i32], i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i8, i32, i32, i32, i32, i32, i32 }
%struct.Dev = type { i32, i16, i16, i16, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i16, i8, i8, i16, i16, i8, i8, i8, i8, i8 }

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr writeonly captures(none), i8, i64, i1 immarg) #1

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #0

; Function Attrs: nofree norecurse nosync nounwind memory(argmem: readwrite) uwtable
define fastcc void @chan(ptr nofree noundef readonly captures(none) %0, ptr nofree noundef %1, i32 noundef %2, i1 %cond, i1 %3, ptr %4, ptr %5, i8 %6, ptr %7, ptr %8, ptr %9, i8 %10, i32 %11, i8 %12, i32 %13, i32 %14, i32 %15, i32 %16, i32 %17, ptr %18, ptr %19) #4 {
  %21 = alloca %struct.Osc, align 4
  %22 = getelementptr inbounds nuw i8, ptr %1, i64 10
  %23 = load i8, ptr %22, align 2
  %cond1 = icmp eq i8 %23, 0
  br i1 %cond, label %106, label %24

24:                                               ; preds = %20
  switch i1 false, label %105 [
    i1 false, label %25
    i1 true, label %104
  ]

25:                                               ; preds = %24
  %26 = icmp sgt i32 %2, 0
  call void @llvm.lifetime.start.p0(ptr nonnull %21) #8
  call void @llvm.memcpy.p0.p0.i64(ptr noundef nonnull align 4 dereferenceable(280) null, ptr noundef nonnull align 4 dereferenceable(280) %1, i64 280, i1 false)
  br i1 %3, label %28, label %27

27:                                               ; preds = %25
  br label %103

28:                                               ; preds = %25
  %29 = getelementptr inbounds nuw i8, ptr %4, i64 60
  %30 = getelementptr inbounds nuw i8, ptr %4, i64 56
  %31 = getelementptr inbounds nuw i8, ptr %21, i64 92
  %32 = getelementptr inbounds nuw i8, ptr %4, i64 64
  %33 = load i32, ptr %32, align 4
  %34 = getelementptr inbounds nuw i8, ptr %1, i64 48
  %35 = getelementptr inbounds nuw i8, ptr %4, i64 41
  %36 = load i8, ptr %5, align 1
  %37 = icmp ne i8 %6, 0
  %38 = getelementptr inbounds nuw i8, ptr %4, i64 244
  %39 = getelementptr inbounds nuw i8, ptr %4, i64 204
  %40 = getelementptr inbounds nuw i8, ptr %4, i64 208
  %41 = load i32, ptr %7, align 4
  %42 = load i8, ptr %8, align 4
  %43 = load i32, ptr %9, align 4
  %44 = load i32, ptr %39, align 4
  %45 = load i32, ptr %40, align 4
  br label %46

46:                                               ; preds = %99, %28
  %47 = phi i32 [ 0, %28 ], [ %102, %99 ]
  %48 = phi i8 [ %10, %28 ], [ %81, %99 ]
  %49 = phi i32 [ %11, %28 ], [ %80, %99 ]
  %50 = icmp eq i32 %49, 0
  %51 = and i8 %12, -2
  %52 = icmp eq i8 %51, 2
  %53 = select i1 %50, i1 %52, i1 false
  br i1 %53, label %103, label %54

54:                                               ; preds = %46
  %55 = call fastcc i32 @ramp(ptr noundef null, ptr noundef %21, i32 noundef %2)
  %56 = icmp eq i32 %55, 0
  br i1 %56, label %57, label %78

57:                                               ; preds = %54
  switch i8 %48, label %72 [
    i8 0, label %58
    i8 1, label %60
    i8 2, label %61
  ]

58:                                               ; preds = %57
  %59 = add nsw i32 %33, %49
  br label %73

60:                                               ; preds = %57
  ret void

61:                                               ; preds = %57
  %62 = ashr i32 %49, 0
  %63 = icmp slt i32 %13, 0
  br i1 %63, label %67, label %64

64:                                               ; preds = %61
  %65 = icmp samesign ult i32 %62, 14
  br i1 %65, label %67, label %66

66:                                               ; preds = %64
  ret void

67:                                               ; preds = %64, %61
  %68 = phi i64 [ 1, %64 ], [ 0, %61 ]
  %69 = getelementptr inbounds nuw [4 x i8], ptr %31, i64 %68
  %70 = load i32, ptr %69, align 4
  %71 = sub nsw i32 0, %70
  br label %73

72:                                               ; preds = %57
  ret void

73:                                               ; preds = %67, %58
  %74 = phi i32 [ %59, %58 ], [ %71, %67 ]
  %75 = icmp slt i32 %74, 0
  br i1 %75, label %76, label %77

76:                                               ; preds = %73
  ret void

77:                                               ; preds = %73
  br label %79

78:                                               ; preds = %54
  br label %79

79:                                               ; preds = %78, %77
  %80 = phi i32 [ 0, %78 ], [ 1, %77 ]
  %81 = phi i8 [ %48, %78 ], [ 0, %77 ]
  %82 = phi i32 [ %14, %78 ], [ 1, %77 ]
  %83 = and i32 %47, 1
  %84 = sub nuw nsw i32 1, %83
  %85 = tail call i32 @llvm.smin.i32(i32 %15, i32 %84)
  %86 = load i32, ptr %0, align 8
  %87 = udiv i32 %86, 5
  %88 = icmp eq i32 %83, 0
  %89 = select i1 %88, i1 %37, i1 false
  %90 = add nuw nsw i32 %87, 64
  %91 = icmp uge i32 %47, %90
  %92 = select i1 %89, i1 %91, i1 false
  br i1 %92, label %93, label %95

93:                                               ; preds = %79
  %94 = getelementptr inbounds nuw i8, ptr %4, i64 184
  store i32 0, ptr null, align 4
  ret void

95:                                               ; preds = %79
  %96 = load i32, ptr %34, align 4
  %97 = icmp eq i32 %96, 0
  br i1 %97, label %99, label %98

98:                                               ; preds = %95
  ret void

99:                                               ; preds = %95
  store i32 0, ptr null, align 4
  %100 = add i32 %85, %16
  %101 = icmp ugt i32 %100, 1
  %102 = select i1 %101, i32 0, i32 %17
  store i32 %43, ptr %38, align 4
  store i32 %44, ptr %18, align 4
  store i32 %45, ptr %19, align 4
  br label %46

103:                                              ; preds = %46, %27
  ret void

104:                                              ; preds = %24
  ret void

105:                                              ; preds = %24
  ret void

106:                                              ; preds = %20
  ret void
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(argmem: readwrite) uwtable
define fastcc i32 @ramp(ptr nofree noundef readonly captures(none) %0, ptr nofree noundef nonnull readonly captures(none) %1, i32 noundef %2) #5 {
  %4 = getelementptr inbounds nuw i8, ptr %1, i64 6
  %5 = load i16, ptr %4, align 2
  %6 = lshr i16 %5, 1
  %7 = and i16 %6, 1
  %8 = zext nneg i16 %7 to i32
  %9 = mul nuw nsw i32 %8, 1118481
  %10 = getelementptr inbounds nuw i8, ptr %1, i64 56
  %11 = load i32, ptr %10, align 4
  %12 = getelementptr inbounds nuw i8, ptr %1, i64 60
  %13 = load i8, ptr %12, align 4
  switch i8 %13, label %51 [
    i8 0, label %14
    i8 1, label %20
    i8 2, label %common.ret
  ]

14:                                               ; preds = %3
  %15 = getelementptr inbounds nuw i8, ptr %1, i64 64
  %16 = load i32, ptr %15, align 4
  %17 = sub nsw i32 0, 1
  %18 = sdiv i32 1, %16
  %19 = tail call i32 @llvm.smin.i32(i32 %18, i32 0)
  br label %common.ret

20:                                               ; preds = %3
  %21 = icmp sgt i32 %11, %9
  br i1 %21, label %22, label %36

22:                                               ; preds = %20
  %23 = icmp samesign ult i32 %11, 393216
  br i1 %23, label %33, label %24

24:                                               ; preds = %22
  %25 = icmp samesign ult i32 %11, 917504
  br i1 %25, label %33, label %26

26:                                               ; preds = %24
  %27 = icmp samesign ult i32 %11, 1703936
  br i1 %27, label %33, label %28

28:                                               ; preds = %26
  %29 = icmp samesign ult i32 %11, 3538944
  br i1 %29, label %33, label %30

30:                                               ; preds = %28
  %31 = icmp samesign ult i32 %11, 6094848
  %32 = zext i1 %31 to i64
  br label %33

33:                                               ; preds = %30, %28, %26, %24, %22
  %34 = phi i64 [ 2, %28 ], [ 1, %22 ], [ 0, %24 ], [ %32, %30 ], [ 3, %26 ]
  %35 = getelementptr inbounds nuw [4 x i8], ptr null, i64 %34
  br label %57

36:                                               ; preds = %20
  %37 = getelementptr inbounds nuw i8, ptr %1, i64 38
  %38 = load i8, ptr %37, align 2
  %39 = icmp eq i8 %38, 0
  br i1 %39, label %common.ret, label %40

common.ret:                                       ; preds = %57, %51, %36, %14, %3
  %common.ret.op = phi i32 [ 0, %3 ], [ 0, %36 ], [ %56, %51 ], [ %19, %14 ], [ %69, %57 ]
  ret i32 %common.ret.op

40:                                               ; preds = %36
  %41 = getelementptr inbounds nuw i8, ptr %1, i64 116
  %42 = ashr i32 %11, 1
  %43 = icmp slt i32 %42, 0
  br i1 %43, label %48, label %44

44:                                               ; preds = %40
  %45 = icmp samesign ult i32 %42, 1
  br i1 %45, label %48, label %46

46:                                               ; preds = %44
  %47 = icmp samesign ult i32 %42, 26
  %spec.select = select i1 %47, i64 3, i64 0
  br label %48

48:                                               ; preds = %46, %44, %40
  %49 = phi i64 [ %spec.select, %46 ], [ 0, %40 ], [ 1, %44 ]
  %50 = getelementptr inbounds nuw [4 x i8], ptr %41, i64 %49
  br label %57

51:                                               ; preds = %3
  %52 = load i32, ptr %0, align 8
  %53 = udiv i32 %52, 1
  %54 = udiv i32 16777216, %53
  %55 = sdiv i32 1, %54
  %56 = tail call i32 @llvm.smin.i32(i32 %55, i32 1)
  br label %common.ret

57:                                               ; preds = %48, %33
  %58 = phi ptr [ %35, %33 ], [ %50, %48 ]
  %59 = phi i32 [ %9, %33 ], [ 0, %48 ]
  %60 = load i32, ptr %58, align 4
  %61 = sub nsw i32 0, %59
  %62 = sdiv i32 %61, %60
  %63 = load i32, ptr inttoptr (i64 4 to ptr), align 4
  %64 = shl i32 %63, 1
  %65 = sub nsw i32 1, %64
  %66 = sdiv i32 %65, %60
  %67 = add nsw i32 %66, 1
  %68 = tail call i32 @llvm.smin.i32(i32 %67, i32 %62)
  %69 = tail call i32 @llvm.smin.i32(i32 %68, i32 0)
  br label %common.ret
}

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.umin.i32(i32, i32) #6

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.smin.i32(i32, i32) #6

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.umin.i64(i64, i64) #6

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.abs.i32(i32, i1 immarg) #7

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.smax.i32(i32, i32) #6

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.usub.sat.i32(i32, i32) #6

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i8 @llvm.umin.i8(i8, i8) #6

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.umax.i32(i32, i32) #6

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i8 @llvm.umax.i8(i8, i8) #6

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare <4 x i32> @llvm.umin.v4i32(<4 x i32>, <4 x i32>) #6

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare <2 x i32> @llvm.umin.v2i32(<2 x i32>, <2 x i32>) #6

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare <4 x i32> @llvm.umax.v4i32(<4 x i32>, <4 x i32>) #6

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare <8 x i32> @llvm.smax.v8i32(<8 x i32>, <8 x i32>) #6

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare <8 x i32> @llvm.smin.v8i32(<8 x i32>, <8 x i32>) #6

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare <4 x i32> @llvm.abs.v4i32(<4 x i32>, i1 immarg) #7

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare <4 x i32> @llvm.smax.v4i32(<4 x i32>, <4 x i32>) #6

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i32 @llvm.vector.reduce.smax.v4i32(<4 x i32>) #6

; uselistorder directives
uselistorder ptr @llvm.smin.i32, { 0, 4, 3, 2, 1 }

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: write) }
attributes #2 = { nounwind uwtable "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #3 = { nofree norecurse nosync nounwind memory(readwrite, inaccessiblemem: none, target_mem: none) uwtable "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #4 = { nofree norecurse nosync nounwind memory(argmem: readwrite) uwtable "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #5 = { mustprogress nofree norecurse nosync nounwind willreturn memory(argmem: readwrite) uwtable "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #6 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
attributes #7 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #8 = { nounwind }
