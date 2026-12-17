; ModuleID = 'tests/run/c/byval_struct.c'
source_filename = "tests/run/c/byval_struct.c"
target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-f80:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

%struct.big = type { [10 x i32] }
%struct.odd = type { [41 x i8] }

; Function Attrs: nounwind optsize
define dso_local i32 @main() #0 {
  %1 = alloca i32, align 2
  %2 = alloca %struct.big, align 2
  %3 = alloca %struct.odd, align 1
  %4 = alloca i32, align 2
  store i32 0, ptr %1, align 2
  store i32 0, ptr %4, align 2, !tbaa !8
  br label %5

5:                                                ; preds = %14, %0
  %6 = load i32, ptr %4, align 2, !tbaa !8
  %7 = icmp slt i32 %6, 10
  br i1 %7, label %8, label %17

8:                                                ; preds = %5
  %9 = load i32, ptr %4, align 2, !tbaa !8
  %10 = add nsw i32 %9, 1
  %11 = getelementptr inbounds nuw %struct.big, ptr %2, i32 0, i32 0
  %12 = load i32, ptr %4, align 2, !tbaa !8
  %13 = getelementptr inbounds [10 x i32], ptr %11, i32 0, i32 %12
  store i32 %10, ptr %13, align 2, !tbaa !9
  br label %14

14:                                               ; preds = %8
  %15 = load i32, ptr %4, align 2, !tbaa !8
  %16 = add nsw i32 %15, 1
  store i32 %16, ptr %4, align 2, !tbaa !8
  br label %5, !llvm.loop !11

17:                                               ; preds = %5
  store i32 0, ptr %4, align 2, !tbaa !8
  br label %18

18:                                               ; preds = %27, %17
  %19 = load i32, ptr %4, align 2, !tbaa !8
  %20 = icmp slt i32 %19, 41
  br i1 %20, label %21, label %30

21:                                               ; preds = %18
  %22 = load i32, ptr %4, align 2, !tbaa !8
  %23 = trunc i32 %22 to i8
  %24 = getelementptr inbounds nuw %struct.odd, ptr %3, i32 0, i32 0
  %25 = load i32, ptr %4, align 2, !tbaa !8
  %26 = getelementptr inbounds [41 x i8], ptr %24, i32 0, i32 %25
  store i8 %23, ptr %26, align 1, !tbaa !13
  br label %27

27:                                               ; preds = %21
  %28 = load i32, ptr %4, align 2, !tbaa !8
  %29 = add nsw i32 %28, 1
  store i32 %29, ptr %4, align 2, !tbaa !8
  br label %18, !llvm.loop !14

30:                                               ; preds = %18
  %31 = call i32 @sum(ptr noundef byval(%struct.big) align 2 %2, i32 noundef 100) #2
  call void @report(i32 noundef %31) #2
  %32 = getelementptr inbounds nuw %struct.big, ptr %2, i32 0, i32 0
  %33 = getelementptr inbounds [10 x i32], ptr %32, i32 0, i32 0
  %34 = load i32, ptr %33, align 2, !tbaa !9
  call void @report(i32 noundef %34) #2
  %35 = call i32 @again(i32 noundef 1000, ptr noundef byval(%struct.big) align 2 %2, ptr noundef byval(%struct.odd) align 1 %3, i32 noundef 7) #2
  call void @report(i32 noundef %35) #2
  ret i32 0
}

; Function Attrs: optsize
declare void @report(i32 noundef) #1

; Function Attrs: nounwind optsize
define internal i32 @sum(ptr noundef byval(%struct.big) align 2 %0, i32 noundef %1) #0 {
  %3 = alloca i32, align 2
  %4 = alloca i32, align 2
  %5 = alloca i32, align 2
  store i32 %1, ptr %3, align 2, !tbaa !9
  %6 = load i32, ptr %3, align 2, !tbaa !9
  store i32 %6, ptr %4, align 2, !tbaa !9
  store i32 0, ptr %5, align 2, !tbaa !8
  br label %7

7:                                                ; preds = %17, %2
  %8 = load i32, ptr %5, align 2, !tbaa !8
  %9 = icmp slt i32 %8, 10
  br i1 %9, label %10, label %20

10:                                               ; preds = %7
  %11 = getelementptr inbounds nuw %struct.big, ptr %0, i32 0, i32 0
  %12 = load i32, ptr %5, align 2, !tbaa !8
  %13 = getelementptr inbounds [10 x i32], ptr %11, i32 0, i32 %12
  %14 = load i32, ptr %13, align 2, !tbaa !9
  %15 = load i32, ptr %4, align 2, !tbaa !9
  %16 = add nsw i32 %15, %14
  store i32 %16, ptr %4, align 2, !tbaa !9
  br label %17

17:                                               ; preds = %10
  %18 = load i32, ptr %5, align 2, !tbaa !8
  %19 = add nsw i32 %18, 1
  store i32 %19, ptr %5, align 2, !tbaa !8
  br label %7, !llvm.loop !15

20:                                               ; preds = %7
  %21 = getelementptr inbounds nuw %struct.big, ptr %0, i32 0, i32 0
  %22 = getelementptr inbounds [10 x i32], ptr %21, i32 0, i32 0
  store i32 99, ptr %22, align 2, !tbaa !9
  %23 = load i32, ptr %4, align 2, !tbaa !9
  %24 = getelementptr inbounds nuw %struct.big, ptr %0, i32 0, i32 0
  %25 = getelementptr inbounds [10 x i32], ptr %24, i32 0, i32 0
  %26 = load i32, ptr %25, align 2, !tbaa !9
  %27 = add nsw i32 %23, %26
  ret i32 %27
}

; Function Attrs: nounwind optsize
define internal i32 @again(i32 noundef %0, ptr noundef byval(%struct.big) align 2 %1, ptr noundef byval(%struct.odd) align 1 %2, i32 noundef %3) #0 {
  %5 = alloca i32, align 2
  %6 = alloca i32, align 2
  store i32 %0, ptr %5, align 2, !tbaa !9
  store i32 %3, ptr %6, align 2, !tbaa !9
  %7 = load i32, ptr %5, align 2, !tbaa !9
  %8 = call i32 @sum(ptr noundef byval(%struct.big) align 2 %1, i32 noundef %7) #2
  %9 = getelementptr inbounds nuw %struct.odd, ptr %2, i32 0, i32 0
  %10 = getelementptr inbounds [41 x i8], ptr %9, i32 0, i32 40
  %11 = load i8, ptr %10, align 1, !tbaa !13
  %12 = sext i8 %11 to i32
  %13 = add nsw i32 %8, %12
  %14 = load i32, ptr %6, align 2, !tbaa !9
  %15 = add nsw i32 %13, %14
  ret i32 %15
}

attributes #0 = { nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68000" }
attributes #1 = { optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68000" }
attributes #2 = { optsize }

!llvm.module.flags = !{!0, !1}
!llvm.ident = !{!2}
!llvm.errno.tbaa = !{!3}

!0 = !{i32 8, !"PIC Level", i32 2}
!1 = !{i32 7, !"PIE Level", i32 2}
!2 = !{!"clang version 24.0.0git (/tmp/tmp.0BjDFlVxSs/clang 0a5317cedaa0ec24e1f4e206ef2e1a0e4103d738)"}
!3 = !{!4, !5, i64 0}
!4 = !{!"__libc_errno", !5, i64 0}
!5 = !{!"int", !6, i64 0}
!6 = !{!"omnipotent char", !7, i64 0}
!7 = !{!"Simple C/C++ TBAA"}
!8 = !{!5, !5, i64 0}
!9 = !{!10, !10, i64 0}
!10 = !{!"long", !6, i64 0}
!11 = distinct !{!11, !12}
!12 = !{!"llvm.loop.mustprogress"}
!13 = !{!6, !6, i64 0}
!14 = distinct !{!14, !12}
!15 = distinct !{!15, !12}
