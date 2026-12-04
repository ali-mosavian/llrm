; ModuleID = 'r.c'
source_filename = "r.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

%struct.G = type { ptr, i32, ptr }
%struct.Edge = type { i32, i32 }

; Function Attrs: nounwind uwtable
define dso_local i32 @unreached(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  store ptr %0, ptr %4, align 8, !tbaa !16
  store i32 %1, ptr %5, align 4, !tbaa !18
  call void @llvm.lifetime.start.p0(ptr %6) #2
  store i32 0, ptr %6, align 4, !tbaa !18
  br label %9

9:                                                ; preds = %21, %2
  %10 = load i32, ptr %6, align 4, !tbaa !18
  %11 = load i32, ptr %5, align 4, !tbaa !18
  %12 = icmp ult i32 %10, %11
  br i1 %12, label %14, label %13

13:                                               ; preds = %9
  call void @llvm.lifetime.end.p0(ptr %6) #2
  br label %24

14:                                               ; preds = %9
  %15 = load i32, ptr %6, align 4, !tbaa !18
  %16 = icmp ne i32 %15, 0
  br i1 %16, label %20, label %17

17:                                               ; preds = %14
  %18 = load ptr, ptr %4, align 8, !tbaa !16
  %19 = load i32, ptr %6, align 4, !tbaa !18
  call void @reach(ptr noundef %18, i32 noundef %19)
  br label %20

20:                                               ; preds = %17, %14
  br label %21

21:                                               ; preds = %20
  %22 = load i32, ptr %6, align 4, !tbaa !18
  %23 = add i32 %22, 1
  store i32 %23, ptr %6, align 4, !tbaa !18
  br label %9, !llvm.loop !19

24:                                               ; preds = %13
  call void @llvm.lifetime.start.p0(ptr %7) #2
  store i32 1, ptr %7, align 4, !tbaa !18
  br label %25

25:                                               ; preds = %42, %24
  %26 = load i32, ptr %7, align 4, !tbaa !18
  %27 = load i32, ptr %5, align 4, !tbaa !18
  %28 = icmp ult i32 %26, %27
  br i1 %28, label %30, label %29

29:                                               ; preds = %25
  store i32 5, ptr %8, align 4
  br label %45

30:                                               ; preds = %25
  %31 = load ptr, ptr %4, align 8, !tbaa !16
  %32 = getelementptr inbounds nuw %struct.G, ptr %31, i32 0, i32 2
  %33 = load ptr, ptr %32, align 8, !tbaa !22
  %34 = load i32, ptr %7, align 4, !tbaa !18
  %35 = zext i32 %34 to i64
  %36 = getelementptr inbounds nuw i8, ptr %33, i64 %35
  %37 = load i8, ptr %36, align 1, !tbaa !25
  %38 = icmp ne i8 %37, 0
  br i1 %38, label %41, label %39

39:                                               ; preds = %30
  %40 = load i32, ptr %7, align 4, !tbaa !18
  store i32 %40, ptr %3, align 4
  store i32 1, ptr %8, align 4
  br label %45

41:                                               ; preds = %30
  br label %42

42:                                               ; preds = %41
  %43 = load i32, ptr %7, align 4, !tbaa !18
  %44 = add i32 %43, 1
  store i32 %44, ptr %7, align 4, !tbaa !18
  br label %25, !llvm.loop !26

45:                                               ; preds = %39, %29
  call void @llvm.lifetime.end.p0(ptr %7) #2
  %46 = load i32, ptr %8, align 4
  switch i32 %46, label %50 [
    i32 5, label %47
    i32 1, label %48
  ]

47:                                               ; preds = %45
  store i32 0, ptr %3, align 4
  br label %48

48:                                               ; preds = %47, %45
  %49 = load i32, ptr %3, align 4
  ret i32 %49

50:                                               ; preds = %45
  unreachable
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1

; Function Attrs: nounwind uwtable
define internal void @reach(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !16
  store i32 %1, ptr %4, align 4, !tbaa !18
  %6 = load ptr, ptr %3, align 8, !tbaa !16
  %7 = getelementptr inbounds nuw %struct.G, ptr %6, i32 0, i32 2
  %8 = load ptr, ptr %7, align 8, !tbaa !22
  %9 = load i32, ptr %4, align 4, !tbaa !18
  %10 = zext i32 %9 to i64
  %11 = getelementptr inbounds nuw i8, ptr %8, i64 %10
  %12 = load i8, ptr %11, align 1, !tbaa !25
  %13 = icmp ne i8 %12, 0
  br i1 %13, label %14, label %15

14:                                               ; preds = %2
  br label %54

15:                                               ; preds = %2
  %16 = load ptr, ptr %3, align 8, !tbaa !16
  %17 = getelementptr inbounds nuw %struct.G, ptr %16, i32 0, i32 2
  %18 = load ptr, ptr %17, align 8, !tbaa !22
  %19 = load i32, ptr %4, align 4, !tbaa !18
  %20 = zext i32 %19 to i64
  %21 = getelementptr inbounds nuw i8, ptr %18, i64 %20
  store i8 1, ptr %21, align 1, !tbaa !25
  call void @llvm.lifetime.start.p0(ptr %5) #2
  store i32 0, ptr %5, align 4, !tbaa !18
  br label %22

22:                                               ; preds = %51, %15
  %23 = load i32, ptr %5, align 4, !tbaa !18
  %24 = load ptr, ptr %3, align 8, !tbaa !16
  %25 = getelementptr inbounds nuw %struct.G, ptr %24, i32 0, i32 1
  %26 = load i32, ptr %25, align 8, !tbaa !27
  %27 = icmp ult i32 %23, %26
  br i1 %27, label %29, label %28

28:                                               ; preds = %22
  call void @llvm.lifetime.end.p0(ptr %5) #2
  br label %54

29:                                               ; preds = %22
  %30 = load ptr, ptr %3, align 8, !tbaa !16
  %31 = getelementptr inbounds nuw %struct.G, ptr %30, i32 0, i32 0
  %32 = load ptr, ptr %31, align 8, !tbaa !28
  %33 = load i32, ptr %5, align 4, !tbaa !18
  %34 = zext i32 %33 to i64
  %35 = getelementptr inbounds nuw %struct.Edge, ptr %32, i64 %34
  %36 = getelementptr inbounds nuw %struct.Edge, ptr %35, i32 0, i32 1
  %37 = load i32, ptr %36, align 4, !tbaa !29
  %38 = load i32, ptr %4, align 4, !tbaa !18
  %39 = icmp eq i32 %37, %38
  br i1 %39, label %40, label %50

40:                                               ; preds = %29
  %41 = load ptr, ptr %3, align 8, !tbaa !16
  %42 = load ptr, ptr %3, align 8, !tbaa !16
  %43 = getelementptr inbounds nuw %struct.G, ptr %42, i32 0, i32 0
  %44 = load ptr, ptr %43, align 8, !tbaa !28
  %45 = load i32, ptr %5, align 4, !tbaa !18
  %46 = zext i32 %45 to i64
  %47 = getelementptr inbounds nuw %struct.Edge, ptr %44, i64 %46
  %48 = getelementptr inbounds nuw %struct.Edge, ptr %47, i32 0, i32 0
  %49 = load i32, ptr %48, align 4, !tbaa !31
  call void @reach(ptr noundef %41, i32 noundef %49)
  br label %50

50:                                               ; preds = %40, %29
  br label %51

51:                                               ; preds = %50
  %52 = load i32, ptr %5, align 4, !tbaa !18
  %53 = add i32 %52, 1
  store i32 %53, ptr %5, align 4, !tbaa !18
  br label %22, !llvm.loop !32

54:                                               ; preds = %14, %28
  ret void
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1

attributes #0 = { nounwind uwtable "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { nounwind }

!llvm.module.flags = !{!0, !1, !2, !3, !4, !5, !6, !7, !8, !9}
!llvm.ident = !{!10}
!llvm.errno.tbaa = !{!11}

!0 = !{i32 1, !"ptrauth-elf-got", i32 0}
!1 = !{i32 1, !"ptrauth-init-fini", i32 0}
!2 = !{i32 1, !"ptrauth-init-fini-address-discrimination", i32 0}
!3 = !{i32 1, !"ptrauth-sign-personality", i32 0}
!4 = !{i32 1, !"aarch64-elf-pauthabi-platform", i32 268435458}
!5 = !{i32 1, !"aarch64-elf-pauthabi-version", i32 0}
!6 = !{i32 8, !"PIC Level", i32 2}
!7 = !{i32 7, !"PIE Level", i32 2}
!8 = !{i32 7, !"uwtable", i32 2}
!9 = !{i32 7, !"frame-pointer", i32 4}
!10 = !{!"clang version 24.0.0git (https://github.com/llvm/llvm-project.git d1106deb71cc81016406a1917d0508d2df296266)"}
!11 = !{!12, !13, i64 0}
!12 = !{!"__libc_errno", !13, i64 0}
!13 = !{!"int", !14, i64 0}
!14 = !{!"omnipotent char", !15, i64 0}
!15 = !{!"Simple C/C++ TBAA"}
!16 = !{!17, !17, i64 0}
!17 = !{!"any pointer", !14, i64 0}
!18 = !{!13, !13, i64 0}
!19 = distinct !{!19, !20, !21}
!20 = !{!"llvm.loop.mustprogress"}
!21 = !{!"llvm.loop.unroll.disable"}
!22 = !{!23, !24, i64 16}
!23 = !{!"", !17, i64 0, !13, i64 8, !24, i64 16}
!24 = !{!"p1 omnipotent char", !17, i64 0}
!25 = !{!14, !14, i64 0}
!26 = distinct !{!26, !20, !21}
!27 = !{!23, !13, i64 8}
!28 = !{!23, !17, i64 0}
!29 = !{!30, !13, i64 4}
!30 = !{!"", !13, i64 0, !13, i64 4}
!31 = !{!30, !13, i64 0}
!32 = distinct !{!32, !20, !21}
