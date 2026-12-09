target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
; ModuleID = 'tests/run/c/word_array_abs_x.c'
source_filename = "tests/run/c/word_array_abs_x.c"
target triple = "msp430"

@seed = dso_local global i8 7, align 1
@w = dso_local global [128 x i16] zeroinitializer, align 2
@l = dso_local global [64 x i32] zeroinitializer, align 2

; Function Attrs: nounwind optsize
define dso_local i16 @main() #0 {
  %1 = alloca i16, align 2
  %2 = alloca i16, align 2
  %3 = alloca i32, align 2
  %4 = alloca i32, align 2
  store i16 0, ptr %1, align 2
  call void @llvm.lifetime.start.p0(ptr %2) #3
  call void @llvm.lifetime.start.p0(ptr %3) #3
  store i32 0, ptr %3, align 2, !tbaa !7
  call void @llvm.lifetime.start.p0(ptr %4) #3
  store i32 0, ptr %4, align 2, !tbaa !7
  store i16 0, ptr %2, align 2, !tbaa !9
  br label %5

5:                                                ; preds = %22, %0
  %6 = load i16, ptr %2, align 2, !tbaa !9
  %7 = icmp slt i16 %6, 200
  br i1 %7, label %8, label %25

8:                                                ; preds = %5
  %9 = load i16, ptr %2, align 2, !tbaa !9
  %10 = load i16, ptr %2, align 2, !tbaa !9
  %11 = mul nsw i16 %10, 257
  %12 = load i8, ptr @seed, align 1, !tbaa !11
  %13 = zext i8 %12 to i16
  %14 = add nsw i16 %11, %13
  call void @put_w(i16 noundef signext %9, i16 noundef signext %14) #4
  %15 = load i16, ptr %2, align 2, !tbaa !9
  %16 = load i16, ptr %2, align 2, !tbaa !9
  %17 = sext i16 %16 to i32
  %18 = mul nsw i32 %17, 65539
  %19 = load i8, ptr @seed, align 1, !tbaa !11
  %20 = zext i8 %19 to i32
  %21 = sub nsw i32 %18, %20
  call void @put_l(i16 noundef signext %15, i32 noundef %21) #4
  br label %22

22:                                               ; preds = %8
  %23 = load i16, ptr %2, align 2, !tbaa !9
  %24 = add nsw i16 %23, 1
  store i16 %24, ptr %2, align 2, !tbaa !9
  br label %5, !llvm.loop !12

25:                                               ; preds = %5
  store i16 0, ptr %2, align 2, !tbaa !9
  br label %26

26:                                               ; preds = %39, %25
  %27 = load i16, ptr %2, align 2, !tbaa !9
  %28 = icmp slt i16 %27, 300
  br i1 %28, label %29, label %42

29:                                               ; preds = %26
  %30 = load i16, ptr %2, align 2, !tbaa !9
  %31 = call signext i16 @get_w(i16 noundef signext %30) #4
  %32 = sext i16 %31 to i32
  %33 = load i32, ptr %3, align 2, !tbaa !7
  %34 = add nsw i32 %33, %32
  store i32 %34, ptr %3, align 2, !tbaa !7
  %35 = load i16, ptr %2, align 2, !tbaa !9
  %36 = call i32 @get_l(i16 noundef signext %35) #4
  %37 = load i32, ptr %4, align 2, !tbaa !7
  %38 = add nsw i32 %37, %36
  store i32 %38, ptr %4, align 2, !tbaa !7
  br label %39

39:                                               ; preds = %29
  %40 = load i16, ptr %2, align 2, !tbaa !9
  %41 = add nsw i16 %40, 1
  store i16 %41, ptr %2, align 2, !tbaa !9
  br label %26, !llvm.loop !14

42:                                               ; preds = %26
  %43 = load i32, ptr %3, align 2, !tbaa !7
  call void @report(i32 noundef %43) #4
  %44 = load i32, ptr %4, align 2, !tbaa !7
  call void @report(i32 noundef %44) #4
  %45 = load i16, ptr getelementptr inbounds nuw (i8, ptr @w, i16 254), align 2, !tbaa !9
  %46 = sext i16 %45 to i32
  call void @report(i32 noundef %46) #4
  %47 = load i32, ptr getelementptr inbounds nuw (i8, ptr @l, i16 252), align 2, !tbaa !7
  call void @report(i32 noundef %47) #4
  call void @llvm.lifetime.end.p0(ptr %4) #3
  call void @llvm.lifetime.end.p0(ptr %3) #3
  call void @llvm.lifetime.end.p0(ptr %2) #3
  ret i16 0
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1

; Function Attrs: nounwind optsize
define internal void @put_w(i16 noundef signext %0, i16 noundef signext %1) #0 {
  %3 = alloca i16, align 2
  %4 = alloca i16, align 2
  store i16 %0, ptr %3, align 2, !tbaa !9
  store i16 %1, ptr %4, align 2, !tbaa !9
  %5 = load i16, ptr %4, align 2, !tbaa !9
  %6 = load i16, ptr %3, align 2, !tbaa !9
  %7 = mul nsw i16 %6, 3
  %8 = and i16 %7, 127
  %9 = getelementptr inbounds [128 x i16], ptr @w, i16 0, i16 %8
  store i16 %5, ptr %9, align 2, !tbaa !9
  ret void
}

; Function Attrs: nounwind optsize
define internal void @put_l(i16 noundef signext %0, i32 noundef %1) #0 {
  %3 = alloca i16, align 2
  %4 = alloca i32, align 2
  store i16 %0, ptr %3, align 2, !tbaa !9
  store i32 %1, ptr %4, align 2, !tbaa !7
  %5 = load i32, ptr %4, align 2, !tbaa !7
  %6 = load i16, ptr %3, align 2, !tbaa !9
  %7 = mul nsw i16 %6, 3
  %8 = and i16 %7, 63
  %9 = getelementptr inbounds [64 x i32], ptr @l, i16 0, i16 %8
  store i32 %5, ptr %9, align 2, !tbaa !7
  ret void
}

; Function Attrs: nounwind optsize
define internal signext i16 @get_w(i16 noundef signext %0) #0 {
  %2 = alloca i16, align 2
  store i16 %0, ptr %2, align 2, !tbaa !9
  %3 = load i16, ptr %2, align 2, !tbaa !9
  %4 = mul nsw i16 %3, 5
  %5 = add nsw i16 %4, 3
  %6 = and i16 %5, 127
  %7 = getelementptr inbounds [128 x i16], ptr @w, i16 0, i16 %6
  %8 = load i16, ptr %7, align 2, !tbaa !9
  ret i16 %8
}

; Function Attrs: nounwind optsize
define internal i32 @get_l(i16 noundef signext %0) #0 {
  %2 = alloca i16, align 2
  store i16 %0, ptr %2, align 2, !tbaa !9
  %3 = load i16, ptr %2, align 2, !tbaa !9
  %4 = mul nsw i16 %3, 5
  %5 = add nsw i16 %4, 3
  %6 = and i16 %5, 63
  %7 = getelementptr inbounds [64 x i32], ptr @l, i16 0, i16 %6
  %8 = load i32, ptr %7, align 2, !tbaa !7
  ret i32 %8
}

; Function Attrs: optsize
declare dso_local void @report(i32 noundef) #2

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1

attributes #0 = { nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #3 = { nounwind }
attributes #4 = { optsize }

!llvm.module.flags = !{!0}
!llvm.ident = !{!1}
!llvm.errno.tbaa = !{!2}

!0 = !{i32 1, !"wchar_size", i32 2}
!1 = !{!"clang version 24.0.0git (https://github.com/llvm/llvm-project.git d1106deb71cc81016406a1917d0508d2df296266)"}
!2 = !{!3, !4, i64 0}
!3 = !{!"__libc_errno", !4, i64 0}
!4 = !{!"int", !5, i64 0}
!5 = !{!"omnipotent char", !6, i64 0}
!6 = !{!"Simple C/C++ TBAA"}
!7 = !{!8, !8, i64 0}
!8 = !{!"long", !5, i64 0}
!9 = !{!10, !10, i64 0}
!10 = !{!"short", !5, i64 0}
!11 = !{!5, !5, i64 0}
!12 = distinct !{!12, !13}
!13 = !{!"llvm.loop.mustprogress"}
!14 = distinct !{!14, !13}
