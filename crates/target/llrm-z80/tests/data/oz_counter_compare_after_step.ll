target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
; ModuleID = 'tests/run/c/counter_compare_after_step.c'
source_filename = "tests/run/c/counter_compare_after_step.c"
target triple = "msp430"

; Function Attrs: minsize noinline nounwind optsize
define dso_local i16 @main() #0 {
  %1 = alloca i16, align 2
  store i16 0, ptr %1, align 2
  %2 = call i32 @c() #3
  call void @report(i32 noundef %2) #3
  ret i16 0
}

; Function Attrs: minsize optsize
declare dso_local void @report(i32 noundef) #1

; Function Attrs: minsize noinline nounwind optsize
define internal i32 @c() #0 {
  %1 = alloca i16, align 2
  %2 = alloca i16, align 2
  %3 = alloca i16, align 2
  %4 = alloca i16, align 2
  %5 = alloca i32, align 2
  %6 = alloca i32, align 2
  %7 = alloca i16, align 2
  call void @llvm.lifetime.start.p0(ptr %1) #4
  store volatile i16 3, ptr %1, align 2, !tbaa !7
  call void @llvm.lifetime.start.p0(ptr %2) #4
  call void @llvm.lifetime.start.p0(ptr %3) #4
  call void @llvm.lifetime.start.p0(ptr %4) #4
  call void @llvm.lifetime.start.p0(ptr %5) #4
  store i32 0, ptr %5, align 2, !tbaa !9
  call void @llvm.lifetime.start.p0(ptr %6) #4
  store i32 0, ptr %6, align 2, !tbaa !9
  br label %8

8:                                                ; preds = %90, %0
  %9 = load i32, ptr %6, align 2, !tbaa !9
  %10 = icmp slt i32 %9, 12
  br i1 %10, label %11, label %93

11:                                               ; preds = %8
  call void @llvm.lifetime.start.p0(ptr %7) #4
  store i16 16383, ptr %7, align 2, !tbaa !7
  %12 = load i32, ptr %6, align 2, !tbaa !9
  %13 = icmp slt i32 %12, 2
  br i1 %13, label %14, label %16

14:                                               ; preds = %11
  %15 = load i32, ptr %6, align 2, !tbaa !9
  br label %68

16:                                               ; preds = %11
  %17 = load i32, ptr %6, align 2, !tbaa !9
  %18 = icmp slt i32 %17, 4
  br i1 %18, label %19, label %25

19:                                               ; preds = %16
  %20 = load i16, ptr %7, align 2, !tbaa !7
  %21 = sext i16 %20 to i32
  %22 = load i32, ptr %6, align 2, !tbaa !9
  %23 = sub nsw i32 %22, 2
  %24 = sub nsw i32 %21, %23
  br label %66

25:                                               ; preds = %16
  %26 = load i32, ptr %6, align 2, !tbaa !9
  %27 = icmp slt i32 %26, 6
  br i1 %27, label %28, label %32

28:                                               ; preds = %25
  %29 = load i32, ptr %6, align 2, !tbaa !9
  %30 = sub nsw i32 %29, 5
  %31 = add nsw i32 3, %30
  br label %64

32:                                               ; preds = %25
  %33 = load i32, ptr %6, align 2, !tbaa !9
  %34 = icmp slt i32 %33, 8
  br i1 %34, label %35, label %43

35:                                               ; preds = %32
  %36 = load i16, ptr %7, align 2, !tbaa !7
  %37 = sdiv i16 %36, 3
  %38 = mul nsw i16 %37, 3
  %39 = sext i16 %38 to i32
  %40 = load i32, ptr %6, align 2, !tbaa !9
  %41 = sub nsw i32 %40, 6
  %42 = sub nsw i32 %39, %41
  br label %62

43:                                               ; preds = %32
  %44 = load i32, ptr %6, align 2, !tbaa !9
  %45 = icmp slt i32 %44, 10
  br i1 %45, label %46, label %54

46:                                               ; preds = %43
  %47 = load i16, ptr %7, align 2, !tbaa !7
  %48 = sub nsw i16 %47, 3
  %49 = sext i16 %48 to i32
  %50 = load i32, ptr %6, align 2, !tbaa !9
  %51 = sub nsw i32 %50, 8
  %52 = add nsw i32 %49, %51
  %53 = trunc i32 %52 to i16
  br label %59

54:                                               ; preds = %43
  %55 = load i32, ptr %6, align 2, !tbaa !9
  %56 = sub nsw i32 %55, 10
  %57 = sub nsw i32 6, %56
  %58 = trunc i32 %57 to i16
  br label %59

59:                                               ; preds = %54, %46
  %60 = phi i16 [ %53, %46 ], [ %58, %54 ]
  %61 = sext i16 %60 to i32
  br label %62

62:                                               ; preds = %59, %35
  %63 = phi i32 [ %42, %35 ], [ %61, %59 ]
  br label %64

64:                                               ; preds = %62, %28
  %65 = phi i32 [ %31, %28 ], [ %63, %62 ]
  br label %66

66:                                               ; preds = %64, %19
  %67 = phi i32 [ %24, %19 ], [ %65, %64 ]
  br label %68

68:                                               ; preds = %66, %14
  %69 = phi i32 [ %15, %14 ], [ %67, %66 ]
  %70 = trunc i32 %69 to i16
  store i16 %70, ptr %2, align 2, !tbaa !7
  %71 = load i16, ptr %2, align 2, !tbaa !7
  %72 = sdiv i16 %71, 3
  store i16 %72, ptr %3, align 2, !tbaa !7
  %73 = load i16, ptr %2, align 2, !tbaa !7
  %74 = srem i16 %73, 3
  store i16 %74, ptr %4, align 2, !tbaa !7
  %75 = load i16, ptr %3, align 2, !tbaa !7
  %76 = load i16, ptr %2, align 2, !tbaa !7
  %77 = load volatile i16, ptr %1, align 2, !tbaa !7
  %78 = sdiv i16 %76, %77
  %79 = icmp ne i16 %75, %78
  br i1 %79, label %86, label %80

80:                                               ; preds = %68
  %81 = load i16, ptr %4, align 2, !tbaa !7
  %82 = load i16, ptr %2, align 2, !tbaa !7
  %83 = load volatile i16, ptr %1, align 2, !tbaa !7
  %84 = srem i16 %82, %83
  %85 = icmp ne i16 %81, %84
  br i1 %85, label %86, label %89

86:                                               ; preds = %80, %68
  %87 = load i32, ptr %5, align 2, !tbaa !9
  %88 = add nsw i32 %87, 1
  store i32 %88, ptr %5, align 2, !tbaa !9
  br label %89

89:                                               ; preds = %86, %80
  call void @llvm.lifetime.end.p0(ptr %7) #4
  br label %90

90:                                               ; preds = %89
  %91 = load i32, ptr %6, align 2, !tbaa !9
  %92 = add nsw i32 %91, 1
  store i32 %92, ptr %6, align 2, !tbaa !9
  br label %8, !llvm.loop !11

93:                                               ; preds = %8
  %94 = load i32, ptr %5, align 2, !tbaa !9
  call void @llvm.lifetime.end.p0(ptr %6) #4
  call void @llvm.lifetime.end.p0(ptr %5) #4
  call void @llvm.lifetime.end.p0(ptr %4) #4
  call void @llvm.lifetime.end.p0(ptr %3) #4
  call void @llvm.lifetime.end.p0(ptr %2) #4
  call void @llvm.lifetime.end.p0(ptr %1) #4
  ret i32 %94
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #2

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #2

attributes #0 = { minsize noinline nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #1 = { minsize optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #2 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #3 = { minsize optsize }
attributes #4 = { nounwind }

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
!8 = !{!"short", !5, i64 0}
!9 = !{!10, !10, i64 0}
!10 = !{!"long", !5, i64 0}
!11 = distinct !{!11, !12}
!12 = !{!"llvm.loop.mustprogress"}
