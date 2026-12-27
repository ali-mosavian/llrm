target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"

@cosine = internal constant [8 x [8 x float]] [[8 x float] [float 3.500000e-01, float 4.900000e-01, float 4.600000e-01, float 4.100000e-01, float 3.500000e-01, float 2.700000e-01, float 1.900000e-01, float 9.000000e-02], [8 x float] [float 3.500000e-01, float 4.100000e-01, float 1.900000e-01, float -9.000000e-02, float -3.500000e-01, float -4.900000e-01, float -4.600000e-01, float -2.700000e-01], [8 x float] [float 3.500000e-01, float 2.700000e-01, float -1.900000e-01, float -4.900000e-01, float -3.500000e-01, float 9.000000e-02, float 4.600000e-01, float 4.100000e-01], [8 x float] [float 3.500000e-01, float 9.000000e-02, float -4.600000e-01, float -2.700000e-01, float 3.500000e-01, float 4.100000e-01, float -1.900000e-01, float -4.900000e-01], [8 x float] [float 3.500000e-01, float -9.000000e-02, float -4.600000e-01, float 2.700000e-01, float 3.500000e-01, float -4.100000e-01, float -1.900000e-01, float 4.900000e-01], [8 x float] [float 3.500000e-01, float -2.700000e-01, float -1.900000e-01, float 4.900000e-01, float -3.500000e-01, float -9.000000e-02, float 4.600000e-01, float -4.100000e-01], [8 x float] [float 3.500000e-01, float -4.100000e-01, float 1.900000e-01, float 9.000000e-02, float -3.500000e-01, float 4.900000e-01, float -4.600000e-01, float 2.700000e-01], [8 x float] [float 3.500000e-01, float -4.900000e-01, float 4.600000e-01, float -4.100000e-01, float 3.500000e-01, float -2.700000e-01, float 1.900000e-01, float -9.000000e-02]], align 1
@tmp = dso_local global [64 x float] zeroinitializer, align 1
@plane = dso_local global [64 x i8] zeroinitializer, align 1

; Function Attrs: nounwind
define dso_local void @columns() #0 {
  %1 = alloca i16, align 1
  %2 = alloca i16, align 1
  %3 = alloca i16, align 1
  %4 = alloca float, align 1
  call void @llvm.lifetime.start.p0(ptr %1) #3
  call void @llvm.lifetime.start.p0(ptr %2) #3
  call void @llvm.lifetime.start.p0(ptr %3) #3
  call void @llvm.lifetime.start.p0(ptr %4) #3
  store i16 0, ptr %2, align 1, !tbaa !7
  br label %5

5:                                                ; preds = %46, %0
  %6 = load i16, ptr %2, align 1, !tbaa !7
  %7 = icmp slt i16 %6, 8
  br i1 %7, label %8, label %49

8:                                                ; preds = %5
  store i16 0, ptr %1, align 1, !tbaa !7
  br label %9

9:                                                ; preds = %42, %8
  %10 = load i16, ptr %1, align 1, !tbaa !7
  %11 = icmp slt i16 %10, 8
  br i1 %11, label %12, label %45

12:                                               ; preds = %9
  store float 0.000000e+00, ptr %4, align 1, !tbaa !8
  store i16 0, ptr %3, align 1, !tbaa !7
  br label %13

13:                                               ; preds = %30, %12
  %14 = load i16, ptr %3, align 1, !tbaa !7
  %15 = icmp slt i16 %14, 8
  br i1 %15, label %16, label %33

16:                                               ; preds = %13
  %17 = load float, ptr %4, align 1, !tbaa !8
  %18 = load i16, ptr %2, align 1, !tbaa !7
  %19 = getelementptr inbounds [8 x [8 x float]], ptr @cosine, i16 0, i16 %18
  %20 = load i16, ptr %3, align 1, !tbaa !7
  %21 = getelementptr inbounds [8 x float], ptr %19, i16 0, i16 %20
  %22 = load float, ptr %21, align 1, !tbaa !8
  %23 = load i16, ptr %3, align 1, !tbaa !7
  %24 = mul nsw i16 %23, 8
  %25 = load i16, ptr %1, align 1, !tbaa !7
  %26 = add nsw i16 %24, %25
  %27 = getelementptr inbounds [64 x float], ptr @tmp, i16 0, i16 %26
  %28 = load float, ptr %27, align 1, !tbaa !8
  %29 = call float @llvm.fmuladd.f32(float %22, float %28, float %17)
  store float %29, ptr %4, align 1, !tbaa !8
  br label %30

30:                                               ; preds = %16
  %31 = load i16, ptr %3, align 1, !tbaa !7
  %32 = add nsw i16 %31, 1
  store i16 %32, ptr %3, align 1, !tbaa !7
  br label %13, !llvm.loop !10

33:                                               ; preds = %13
  %34 = load float, ptr %4, align 1, !tbaa !8
  %35 = fptosi float %34 to i16
  %36 = trunc i16 %35 to i8
  %37 = load i16, ptr %2, align 1, !tbaa !7
  %38 = mul nsw i16 %37, 8
  %39 = load i16, ptr %1, align 1, !tbaa !7
  %40 = add nsw i16 %38, %39
  %41 = getelementptr inbounds [64 x i8], ptr @plane, i16 0, i16 %40
  store i8 %36, ptr %41, align 1, !tbaa !12
  br label %42

42:                                               ; preds = %33
  %43 = load i16, ptr %1, align 1, !tbaa !7
  %44 = add nsw i16 %43, 1
  store i16 %44, ptr %1, align 1, !tbaa !7
  br label %9, !llvm.loop !13

45:                                               ; preds = %9
  br label %46

46:                                               ; preds = %45
  %47 = load i16, ptr %2, align 1, !tbaa !7
  %48 = add nsw i16 %47, 1
  store i16 %48, ptr %2, align 1, !tbaa !7
  br label %5, !llvm.loop !14

49:                                               ; preds = %5
  call void @llvm.lifetime.end.p0(ptr %4) #3
  call void @llvm.lifetime.end.p0(ptr %3) #3
  call void @llvm.lifetime.end.p0(ptr %2) #3
  call void @llvm.lifetime.end.p0(ptr %1) #3
  ret void
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare float @llvm.fmuladd.f32(float, float, float) #2

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1

attributes #0 = { nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
attributes #3 = { nounwind }

!llvm.module.flags = !{!0}
!llvm.errno.tbaa = !{!2}

!0 = !{i32 1, !"wchar_size", i32 2}
!2 = !{!3, !4, i64 0}
!3 = !{!"__libc_errno", !4, i64 0}
!4 = !{!"int", !5, i64 0}
!5 = !{!"omnipotent char", !6, i64 0}
!6 = !{!"Simple C/C++ TBAA"}
!7 = !{!4, !4, i64 0}
!8 = !{!9, !9, i64 0}
!9 = !{!"float", !5, i64 0}
!10 = distinct !{!10, !11}
!11 = !{!"llvm.loop.mustprogress"}
!12 = !{!5, !5, i64 0}
!13 = distinct !{!13, !11}
!14 = distinct !{!14, !11}
