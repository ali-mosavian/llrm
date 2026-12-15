; ModuleID = 'r4.c'
source_filename = "r4.c"
target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-f80:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

@want = internal global [70100 x i8] zeroinitializer, align 1
@move = internal global ptr null, align 2
@got = internal global [70100 x i8] zeroinitializer, align 1

; Function Attrs: nounwind
define dso_local i32 @main() #0 {
  %1 = alloca i32, align 2
  %2 = alloca i32, align 2
  %3 = alloca i32, align 2
  %4 = alloca i32, align 2
  %5 = alloca i32, align 2
  %6 = alloca i32, align 2
  %7 = alloca i32, align 2
  store i32 0, ptr %1, align 2
  call void @llvm.lifetime.start.p0(ptr %2) #3
  store i32 0, ptr %2, align 2, !tbaa !8
  call void @llvm.lifetime.start.p0(ptr %3) #3
  call void @llvm.lifetime.start.p0(ptr %4) #3
  call void @llvm.lifetime.start.p0(ptr %5) #3
  call void @llvm.lifetime.start.p0(ptr %6) #3
  store i32 70000, ptr %6, align 2, !tbaa !8
  call void @llvm.lifetime.start.p0(ptr %7) #3
  store i32 0, ptr %7, align 2, !tbaa !10
  br label %8

8:                                                ; preds = %58, %0
  %9 = load i32, ptr %7, align 2, !tbaa !10
  %10 = icmp slt i32 %9, 2
  br i1 %10, label %11, label %61

11:                                               ; preds = %8
  store i32 0, ptr %3, align 2, !tbaa !8
  br label %12

12:                                               ; preds = %54, %11
  %13 = load i32, ptr %3, align 2, !tbaa !8
  %14 = icmp ule i32 %13, 5
  br i1 %14, label %15, label %57

15:                                               ; preds = %12
  %16 = load i32, ptr %7, align 2, !tbaa !10
  %17 = icmp ne i32 %16, 0
  br i1 %17, label %18, label %21

18:                                               ; preds = %15
  %19 = load i32, ptr %3, align 2, !tbaa !8
  %20 = add i32 8, %19
  br label %22

21:                                               ; preds = %15
  br label %22

22:                                               ; preds = %21, %18
  %23 = phi i32 [ %20, %18 ], [ 8, %21 ]
  store i32 %23, ptr %4, align 2, !tbaa !8
  %24 = load i32, ptr %7, align 2, !tbaa !10
  %25 = icmp ne i32 %24, 0
  br i1 %25, label %26, label %27

26:                                               ; preds = %22
  br label %30

27:                                               ; preds = %22
  %28 = load i32, ptr %3, align 2, !tbaa !8
  %29 = add i32 8, %28
  br label %30

30:                                               ; preds = %27, %26
  %31 = phi i32 [ 8, %26 ], [ %29, %27 ]
  store i32 %31, ptr %5, align 2, !tbaa !8
  call void @pattern()
  %32 = load i32, ptr %4, align 2, !tbaa !8
  %33 = getelementptr inbounds nuw i8, ptr @want, i32 %32
  %34 = load i32, ptr %5, align 2, !tbaa !8
  %35 = getelementptr inbounds nuw i8, ptr @want, i32 %34
  %36 = load i32, ptr %6, align 2, !tbaa !8
  call void @reference_move(ptr noundef %33, ptr noundef %35, i32 noundef %36)
  %37 = load volatile ptr, ptr @move, align 2, !tbaa !11
  %38 = load i32, ptr %4, align 2, !tbaa !8
  %39 = getelementptr inbounds nuw i8, ptr @got, i32 %38
  %40 = load i32, ptr %5, align 2, !tbaa !8
  %41 = getelementptr inbounds nuw i8, ptr @got, i32 %40
  %42 = load i32, ptr %6, align 2, !tbaa !8
  %43 = call ptr %37(ptr noundef %39, ptr noundef %41, i32 noundef %42)
  %44 = load i32, ptr %4, align 2, !tbaa !8
  %45 = getelementptr inbounds nuw i8, ptr @got, i32 %44
  %46 = icmp ne ptr %43, %45
  br i1 %46, label %50, label %47

47:                                               ; preds = %30
  %48 = call i32 @same()
  %49 = icmp ne i32 %48, 0
  br i1 %49, label %53, label %50

50:                                               ; preds = %47, %30
  %51 = load i32, ptr %2, align 2, !tbaa !8
  %52 = add nsw i32 %51, 1
  store i32 %52, ptr %2, align 2, !tbaa !8
  br label %53

53:                                               ; preds = %50, %47
  br label %54

54:                                               ; preds = %53
  %55 = load i32, ptr %3, align 2, !tbaa !8
  %56 = add i32 %55, 1
  store i32 %56, ptr %3, align 2, !tbaa !8
  br label %12, !llvm.loop !13

57:                                               ; preds = %12
  br label %58

58:                                               ; preds = %57
  %59 = load i32, ptr %7, align 2, !tbaa !10
  %60 = add nsw i32 %59, 1
  store i32 %60, ptr %7, align 2, !tbaa !10
  br label %8, !llvm.loop !15

61:                                               ; preds = %8
  %62 = load i32, ptr %2, align 2, !tbaa !8
  call void @report(i32 noundef %62)
  call void @llvm.lifetime.end.p0(ptr %7) #3
  call void @llvm.lifetime.end.p0(ptr %6) #3
  call void @llvm.lifetime.end.p0(ptr %5) #3
  call void @llvm.lifetime.end.p0(ptr %4) #3
  call void @llvm.lifetime.end.p0(ptr %3) #3
  call void @llvm.lifetime.end.p0(ptr %2) #3
  ret i32 0
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1

; Function Attrs: nounwind
define internal void @pattern() #0 {
  %1 = alloca i32, align 2
  call void @llvm.lifetime.start.p0(ptr %1) #3
  store i32 0, ptr %1, align 2, !tbaa !8
  br label %2

2:                                                ; preds = %14, %0
  %3 = load i32, ptr %1, align 2, !tbaa !8
  %4 = icmp ult i32 %3, 70100
  br i1 %4, label %5, label %17

5:                                                ; preds = %2
  %6 = load i32, ptr %1, align 2, !tbaa !8
  %7 = mul i32 %6, 13
  %8 = add i32 %7, 5
  %9 = trunc i32 %8 to i8
  %10 = load i32, ptr %1, align 2, !tbaa !8
  %11 = getelementptr inbounds nuw [70100 x i8], ptr @want, i32 0, i32 %10
  store i8 %9, ptr %11, align 1, !tbaa !16
  %12 = load i32, ptr %1, align 2, !tbaa !8
  %13 = getelementptr inbounds nuw [70100 x i8], ptr @got, i32 0, i32 %12
  store i8 %9, ptr %13, align 1, !tbaa !16
  br label %14

14:                                               ; preds = %5
  %15 = load i32, ptr %1, align 2, !tbaa !8
  %16 = add i32 %15, 1
  store i32 %16, ptr %1, align 2, !tbaa !8
  br label %2, !llvm.loop !17

17:                                               ; preds = %2
  call void @llvm.lifetime.end.p0(ptr %1) #3
  ret void
}

; Function Attrs: nounwind
define internal void @reference_move(ptr noundef %0, ptr noundef %1, i32 noundef %2) #0 {
  %4 = alloca ptr, align 2
  %5 = alloca ptr, align 2
  %6 = alloca i32, align 2
  %7 = alloca i32, align 2
  store ptr %0, ptr %4, align 2, !tbaa !18
  store ptr %1, ptr %5, align 2, !tbaa !18
  store i32 %2, ptr %6, align 2, !tbaa !8
  call void @llvm.lifetime.start.p0(ptr %7) #3
  %8 = load ptr, ptr %4, align 2, !tbaa !18
  %9 = load ptr, ptr %5, align 2, !tbaa !18
  %10 = icmp ule ptr %8, %9
  br i1 %10, label %17, label %11

11:                                               ; preds = %3
  %12 = load ptr, ptr %4, align 2, !tbaa !18
  %13 = load ptr, ptr %5, align 2, !tbaa !18
  %14 = load i32, ptr %6, align 2, !tbaa !8
  %15 = getelementptr inbounds nuw i8, ptr %13, i32 %14
  %16 = icmp uge ptr %12, %15
  br i1 %16, label %17, label %34

17:                                               ; preds = %11, %3
  store i32 0, ptr %7, align 2, !tbaa !8
  br label %18

18:                                               ; preds = %30, %17
  %19 = load i32, ptr %7, align 2, !tbaa !8
  %20 = load i32, ptr %6, align 2, !tbaa !8
  %21 = icmp ult i32 %19, %20
  br i1 %21, label %22, label %33

22:                                               ; preds = %18
  %23 = load ptr, ptr %5, align 2, !tbaa !18
  %24 = load i32, ptr %7, align 2, !tbaa !8
  %25 = getelementptr inbounds nuw i8, ptr %23, i32 %24
  %26 = load i8, ptr %25, align 1, !tbaa !16
  %27 = load ptr, ptr %4, align 2, !tbaa !18
  %28 = load i32, ptr %7, align 2, !tbaa !8
  %29 = getelementptr inbounds nuw i8, ptr %27, i32 %28
  store i8 %26, ptr %29, align 1, !tbaa !16
  br label %30

30:                                               ; preds = %22
  %31 = load i32, ptr %7, align 2, !tbaa !8
  %32 = add i32 %31, 1
  store i32 %32, ptr %7, align 2, !tbaa !8
  br label %18, !llvm.loop !20

33:                                               ; preds = %18
  br label %53

34:                                               ; preds = %11
  %35 = load i32, ptr %6, align 2, !tbaa !8
  store i32 %35, ptr %7, align 2, !tbaa !8
  br label %36

36:                                               ; preds = %49, %34
  %37 = load i32, ptr %7, align 2, !tbaa !8
  %38 = icmp ugt i32 %37, 0
  br i1 %38, label %39, label %52

39:                                               ; preds = %36
  %40 = load ptr, ptr %5, align 2, !tbaa !18
  %41 = load i32, ptr %7, align 2, !tbaa !8
  %42 = sub i32 %41, 1
  %43 = getelementptr inbounds nuw i8, ptr %40, i32 %42
  %44 = load i8, ptr %43, align 1, !tbaa !16
  %45 = load ptr, ptr %4, align 2, !tbaa !18
  %46 = load i32, ptr %7, align 2, !tbaa !8
  %47 = sub i32 %46, 1
  %48 = getelementptr inbounds nuw i8, ptr %45, i32 %47
  store i8 %44, ptr %48, align 1, !tbaa !16
  br label %49

49:                                               ; preds = %39
  %50 = load i32, ptr %7, align 2, !tbaa !8
  %51 = add i32 %50, -1
  store i32 %51, ptr %7, align 2, !tbaa !8
  br label %36, !llvm.loop !21

52:                                               ; preds = %36
  br label %53

53:                                               ; preds = %52, %33
  call void @llvm.lifetime.end.p0(ptr %7) #3
  ret void
}

; Function Attrs: nounwind
define internal i32 @same() #0 {
  %1 = alloca i32, align 2
  %2 = alloca i32, align 2
  %3 = alloca i32, align 4
  call void @llvm.lifetime.start.p0(ptr %2) #3
  store i32 0, ptr %2, align 2, !tbaa !8
  br label %4

4:                                                ; preds = %19, %0
  %5 = load i32, ptr %2, align 2, !tbaa !8
  %6 = icmp ult i32 %5, 70100
  br i1 %6, label %7, label %22

7:                                                ; preds = %4
  %8 = load i32, ptr %2, align 2, !tbaa !8
  %9 = getelementptr inbounds nuw [70100 x i8], ptr @got, i32 0, i32 %8
  %10 = load i8, ptr %9, align 1, !tbaa !16
  %11 = zext i8 %10 to i32
  %12 = load i32, ptr %2, align 2, !tbaa !8
  %13 = getelementptr inbounds nuw [70100 x i8], ptr @want, i32 0, i32 %12
  %14 = load i8, ptr %13, align 1, !tbaa !16
  %15 = zext i8 %14 to i32
  %16 = icmp ne i32 %11, %15
  br i1 %16, label %17, label %18

17:                                               ; preds = %7
  store i32 0, ptr %1, align 2
  store i32 1, ptr %3, align 4
  br label %23

18:                                               ; preds = %7
  br label %19

19:                                               ; preds = %18
  %20 = load i32, ptr %2, align 2, !tbaa !8
  %21 = add i32 %20, 1
  store i32 %21, ptr %2, align 2, !tbaa !8
  br label %4, !llvm.loop !22

22:                                               ; preds = %4
  store i32 1, ptr %1, align 2
  store i32 1, ptr %3, align 4
  br label %23

23:                                               ; preds = %22, %17
  call void @llvm.lifetime.end.p0(ptr %2) #3
  %24 = load i32, ptr %1, align 2
  ret i32 %24
}

declare void @report(i32 noundef) #2

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1

attributes #0 = { nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68000" }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68000" }
attributes #3 = { nounwind }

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
!8 = !{!9, !9, i64 0}
!9 = !{!"long", !6, i64 0}
!10 = !{!5, !5, i64 0}
!11 = !{!12, !12, i64 0}
!12 = !{!"any pointer", !6, i64 0}
!13 = distinct !{!13, !14}
!14 = !{!"llvm.loop.mustprogress"}
!15 = distinct !{!15, !14}
!16 = !{!6, !6, i64 0}
!17 = distinct !{!17, !14}
!18 = !{!19, !19, i64 0}
!19 = !{!"p1 omnipotent char", !12, i64 0}
!20 = distinct !{!20, !14}
!21 = distinct !{!21, !14}
!22 = distinct !{!22, !14}
