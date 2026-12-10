target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
target triple = "msp430"
@sink = dso_local global [4 x i32] zeroinitializer, align 2
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1
declare dso_local i32 @add3(i32 noundef, i32 noundef, i32 noundef)

define dso_local i32 @framed(i32 noundef %0, i32 noundef %1, i32 noundef %2) #0 {
  %4 = alloca i32, align 2
  %5 = alloca i32, align 2
  %6 = alloca i32, align 2
  %7 = alloca [6 x i32], align 2
  %8 = alloca i32, align 2
  store i32 %0, ptr %4, align 2, !tbaa !7
  store i32 %1, ptr %5, align 2, !tbaa !7
  store i32 %2, ptr %6, align 2, !tbaa !7
  call void @llvm.lifetime.start.p0(ptr %7) #4
  call void @llvm.lifetime.start.p0(ptr %8) #4
  store i32 0, ptr %8, align 2, !tbaa !7
  br label %9

9:                                                ; preds = %21, %3
  %10 = load i32, ptr %8, align 2, !tbaa !7
  %11 = icmp slt i32 %10, 6
  br i1 %11, label %12, label %24

12:                                               ; preds = %9
  %13 = load i32, ptr %4, align 2, !tbaa !7
  %14 = load i32, ptr %8, align 2, !tbaa !7
  %15 = mul nsw i32 %13, %14
  %16 = load i32, ptr %5, align 2, !tbaa !7
  %17 = add nsw i32 %15, %16
  %18 = load i32, ptr %8, align 2, !tbaa !7
  %19 = trunc i32 %18 to i16
  %20 = getelementptr inbounds [6 x i32], ptr %7, i16 0, i16 %19
  store i32 %17, ptr %20, align 2, !tbaa !7
  br label %21

21:                                               ; preds = %12
  %22 = load i32, ptr %8, align 2, !tbaa !7
  %23 = add nsw i32 %22, 1
  store i32 %23, ptr %8, align 2, !tbaa !7
  br label %9, !llvm.loop !9

24:                                               ; preds = %9
  %25 = getelementptr inbounds [6 x i32], ptr %7, i16 0, i16 3
  %26 = load i32, ptr %25, align 2, !tbaa !7
  %27 = getelementptr inbounds [6 x i32], ptr %7, i16 0, i16 5
  %28 = load i32, ptr %27, align 2, !tbaa !7
  %29 = add nsw i32 %26, %28
  store volatile i32 %29, ptr @sink, align 2, !tbaa !7
  %30 = load i32, ptr %4, align 2, !tbaa !7
  %31 = load i32, ptr %5, align 2, !tbaa !7
  %32 = load i32, ptr %6, align 2, !tbaa !7
  %33 = call i32 @add3(i32 noundef %30, i32 noundef %31, i32 noundef %32) #3
  call void @llvm.lifetime.end.p0(ptr %8) #4
  call void @llvm.lifetime.end.p0(ptr %7) #4
  ret i32 %33
}

attributes #0 = { noinline nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #3 = { optsize }
attributes #4 = { nounwind }
!llvm.module.flags = !{!0}
!0 = !{i32 1, !"wchar_size", i32 2}
!3 = !{!"__libc_errno", !4, i64 0}
!4 = !{!"int", !5, i64 0}
!5 = !{!"omnipotent char", !6, i64 0}
!6 = !{!"Simple C/C++ TBAA"}
!7 = !{!8, !8, i64 0}
!8 = !{!"long", !5, i64 0}
!9 = distinct !{!9, !10}
!10 = !{!"llvm.loop.mustprogress"}
