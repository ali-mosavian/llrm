target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
; ModuleID = 'bench/matmul/matmul.c'
source_filename = "bench/matmul/matmul.c"
target triple = "msp430"

; Function Attrs: nounwind
define dso_local i32 @bench_matmul(i16 noundef zeroext %0) #0 {
  %2 = alloca i16, align 2
  %3 = alloca [8 x [8 x i16]], align 2
  %4 = alloca [8 x [8 x i16]], align 2
  %5 = alloca [8 x [8 x i32]], align 2
  %6 = alloca i16, align 2
  %7 = alloca i16, align 2
  %8 = alloca i16, align 2
  %9 = alloca i32, align 2
  %10 = alloca i32, align 2
  store i16 %0, ptr %2, align 2, !tbaa !7
  call void @llvm.lifetime.start.p0(ptr %3) #3
  call void @llvm.lifetime.start.p0(ptr %4) #3
  call void @llvm.lifetime.start.p0(ptr %5) #3
  call void @llvm.lifetime.start.p0(ptr %6) #3
  call void @llvm.lifetime.start.p0(ptr %7) #3
  call void @llvm.lifetime.start.p0(ptr %8) #3
  call void @llvm.lifetime.start.p0(ptr %9) #3
  store i32 0, ptr %9, align 2, !tbaa !9
  store i16 0, ptr %6, align 2, !tbaa !7
  br label %11

11:                                               ; preds = %49, %1
  %12 = load i16, ptr %6, align 2, !tbaa !7
  %13 = icmp ult i16 %12, 8
  br i1 %13, label %14, label %52

14:                                               ; preds = %11
  store i16 0, ptr %7, align 2, !tbaa !7
  br label %15

15:                                               ; preds = %45, %14
  %16 = load i16, ptr %7, align 2, !tbaa !7
  %17 = icmp ult i16 %16, 8
  br i1 %17, label %18, label %48

18:                                               ; preds = %15
  %19 = load i16, ptr %6, align 2, !tbaa !7
  %20 = mul i16 %19, 3
  %21 = load i16, ptr %7, align 2, !tbaa !7
  %22 = add i16 %20, %21
  %23 = add i16 %22, 1
  %24 = load i16, ptr %2, align 2, !tbaa !7
  %25 = add i16 %23, %24
  %26 = load i16, ptr %6, align 2, !tbaa !7
  %27 = getelementptr inbounds nuw [8 x [8 x i16]], ptr %3, i16 0, i16 %26
  %28 = load i16, ptr %7, align 2, !tbaa !7
  %29 = getelementptr inbounds nuw [8 x i16], ptr %27, i16 0, i16 %28
  store i16 %25, ptr %29, align 2, !tbaa !7
  %30 = load i16, ptr %6, align 2, !tbaa !7
  %31 = load i16, ptr %7, align 2, !tbaa !7
  %32 = icmp eq i16 %30, %31
  br i1 %32, label %33, label %34

33:                                               ; preds = %18
  br label %39

34:                                               ; preds = %18
  %35 = load i16, ptr %6, align 2, !tbaa !7
  %36 = load i16, ptr %7, align 2, !tbaa !7
  %37 = add i16 %35, %36
  %38 = urem i16 %37, 3
  br label %39

39:                                               ; preds = %34, %33
  %40 = phi i16 [ 2, %33 ], [ %38, %34 ]
  %41 = load i16, ptr %6, align 2, !tbaa !7
  %42 = getelementptr inbounds nuw [8 x [8 x i16]], ptr %4, i16 0, i16 %41
  %43 = load i16, ptr %7, align 2, !tbaa !7
  %44 = getelementptr inbounds nuw [8 x i16], ptr %42, i16 0, i16 %43
  store i16 %40, ptr %44, align 2, !tbaa !7
  br label %45

45:                                               ; preds = %39
  %46 = load i16, ptr %7, align 2, !tbaa !7
  %47 = add i16 %46, 1
  store i16 %47, ptr %7, align 2, !tbaa !7
  br label %15, !llvm.loop !11

48:                                               ; preds = %15
  br label %49

49:                                               ; preds = %48
  %50 = load i16, ptr %6, align 2, !tbaa !7
  %51 = add i16 %50, 1
  store i16 %51, ptr %6, align 2, !tbaa !7
  br label %11, !llvm.loop !13

52:                                               ; preds = %11
  store i16 0, ptr %6, align 2, !tbaa !7
  br label %53

53:                                               ; preds = %93, %52
  %54 = load i16, ptr %6, align 2, !tbaa !7
  %55 = icmp ult i16 %54, 8
  br i1 %55, label %56, label %96

56:                                               ; preds = %53
  store i16 0, ptr %7, align 2, !tbaa !7
  br label %57

57:                                               ; preds = %89, %56
  %58 = load i16, ptr %7, align 2, !tbaa !7
  %59 = icmp ult i16 %58, 8
  br i1 %59, label %60, label %92

60:                                               ; preds = %57
  call void @llvm.lifetime.start.p0(ptr %10) #3
  store i32 0, ptr %10, align 2, !tbaa !9
  store i16 0, ptr %8, align 2, !tbaa !7
  br label %61

61:                                               ; preds = %80, %60
  %62 = load i16, ptr %8, align 2, !tbaa !7
  %63 = icmp ult i16 %62, 8
  br i1 %63, label %64, label %83

64:                                               ; preds = %61
  %65 = load i16, ptr %6, align 2, !tbaa !7
  %66 = getelementptr inbounds nuw [8 x [8 x i16]], ptr %3, i16 0, i16 %65
  %67 = load i16, ptr %8, align 2, !tbaa !7
  %68 = getelementptr inbounds nuw [8 x i16], ptr %66, i16 0, i16 %67
  %69 = load i16, ptr %68, align 2, !tbaa !7
  %70 = sext i16 %69 to i32
  %71 = load i16, ptr %8, align 2, !tbaa !7
  %72 = getelementptr inbounds nuw [8 x [8 x i16]], ptr %4, i16 0, i16 %71
  %73 = load i16, ptr %7, align 2, !tbaa !7
  %74 = getelementptr inbounds nuw [8 x i16], ptr %72, i16 0, i16 %73
  %75 = load i16, ptr %74, align 2, !tbaa !7
  %76 = sext i16 %75 to i32
  %77 = mul nsw i32 %70, %76
  %78 = load i32, ptr %10, align 2, !tbaa !9
  %79 = add nsw i32 %78, %77
  store i32 %79, ptr %10, align 2, !tbaa !9
  br label %80

80:                                               ; preds = %64
  %81 = load i16, ptr %8, align 2, !tbaa !7
  %82 = add i16 %81, 1
  store i16 %82, ptr %8, align 2, !tbaa !7
  br label %61, !llvm.loop !14

83:                                               ; preds = %61
  %84 = load i32, ptr %10, align 2, !tbaa !9
  %85 = load i16, ptr %6, align 2, !tbaa !7
  %86 = getelementptr inbounds nuw [8 x [8 x i32]], ptr %5, i16 0, i16 %85
  %87 = load i16, ptr %7, align 2, !tbaa !7
  %88 = getelementptr inbounds nuw [8 x i32], ptr %86, i16 0, i16 %87
  store i32 %84, ptr %88, align 2, !tbaa !9
  call void @llvm.lifetime.end.p0(ptr %10) #3
  br label %89

89:                                               ; preds = %83
  %90 = load i16, ptr %7, align 2, !tbaa !7
  %91 = add i16 %90, 1
  store i16 %91, ptr %7, align 2, !tbaa !7
  br label %57, !llvm.loop !15

92:                                               ; preds = %57
  br label %93

93:                                               ; preds = %92
  %94 = load i16, ptr %6, align 2, !tbaa !7
  %95 = add i16 %94, 1
  store i16 %95, ptr %6, align 2, !tbaa !7
  br label %53, !llvm.loop !16

96:                                               ; preds = %53
  store i16 0, ptr %6, align 2, !tbaa !7
  br label %97

97:                                               ; preds = %123, %96
  %98 = load i16, ptr %6, align 2, !tbaa !7
  %99 = icmp ult i16 %98, 8
  br i1 %99, label %100, label %126

100:                                              ; preds = %97
  store i16 0, ptr %7, align 2, !tbaa !7
  br label %101

101:                                              ; preds = %119, %100
  %102 = load i16, ptr %7, align 2, !tbaa !7
  %103 = icmp ult i16 %102, 8
  br i1 %103, label %104, label %122

104:                                              ; preds = %101
  %105 = load i16, ptr %6, align 2, !tbaa !7
  %106 = getelementptr inbounds nuw [8 x [8 x i32]], ptr %5, i16 0, i16 %105
  %107 = load i16, ptr %7, align 2, !tbaa !7
  %108 = getelementptr inbounds nuw [8 x i32], ptr %106, i16 0, i16 %107
  %109 = load i32, ptr %108, align 2, !tbaa !9
  %110 = load i16, ptr %6, align 2, !tbaa !7
  %111 = mul i16 %110, 8
  %112 = load i16, ptr %7, align 2, !tbaa !7
  %113 = add i16 %111, %112
  %114 = add i16 %113, 1
  %115 = zext i16 %114 to i32
  %116 = mul i32 %109, %115
  %117 = load i32, ptr %9, align 2, !tbaa !9
  %118 = add i32 %117, %116
  store i32 %118, ptr %9, align 2, !tbaa !9
  br label %119

119:                                              ; preds = %104
  %120 = load i16, ptr %7, align 2, !tbaa !7
  %121 = add i16 %120, 1
  store i16 %121, ptr %7, align 2, !tbaa !7
  br label %101, !llvm.loop !17

122:                                              ; preds = %101
  br label %123

123:                                              ; preds = %122
  %124 = load i16, ptr %6, align 2, !tbaa !7
  %125 = add i16 %124, 1
  store i16 %125, ptr %6, align 2, !tbaa !7
  br label %97, !llvm.loop !18

126:                                              ; preds = %97
  %127 = load i32, ptr %9, align 2, !tbaa !9
  call void @llvm.lifetime.end.p0(ptr %9) #3
  call void @llvm.lifetime.end.p0(ptr %8) #3
  call void @llvm.lifetime.end.p0(ptr %7) #3
  call void @llvm.lifetime.end.p0(ptr %6) #3
  call void @llvm.lifetime.end.p0(ptr %5) #3
  call void @llvm.lifetime.end.p0(ptr %4) #3
  call void @llvm.lifetime.end.p0(ptr %3) #3
  ret i32 %127
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1

; Function Attrs: nounwind
define dso_local i16 @main() #0 {
  %1 = alloca i16, align 2
  store i16 0, ptr %1, align 2
  %2 = call i32 @bench_matmul(i16 noundef zeroext 0)
  call void @report(i32 noundef %2)
  ret i16 0
}

declare dso_local void @report(i32 noundef) #2

attributes #0 = { nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #3 = { nounwind }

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
!13 = distinct !{!13, !12}
!14 = distinct !{!14, !12}
!15 = distinct !{!15, !12}
!16 = distinct !{!16, !12}
!17 = distinct !{!17, !12}
!18 = distinct !{!18, !12}
