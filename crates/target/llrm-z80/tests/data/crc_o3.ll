target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
; ModuleID = 'bench/crc/crc.c'
source_filename = "bench/crc/crc.c"
target triple = "msp430"

@bench_crc.data = internal constant [10 x i8] c"123456789\00", align 1

; Function Attrs: nounwind
define dso_local i32 @bench_crc(i32 noundef %0) #0 {
  %2 = alloca i32, align 2
  %3 = alloca i32, align 2
  %4 = alloca i16, align 2
  %5 = alloca i16, align 2
  store i32 %0, ptr %2, align 2, !tbaa !7
  call void @llvm.lifetime.start.p0(ptr %3) #3
  %6 = load i32, ptr %2, align 2, !tbaa !7
  %7 = xor i32 -1, %6
  store i32 %7, ptr %3, align 2, !tbaa !7
  call void @llvm.lifetime.start.p0(ptr %4) #3
  call void @llvm.lifetime.start.p0(ptr %5) #3
  store i16 0, ptr %4, align 2, !tbaa !9
  br label %8

8:                                                ; preds = %33, %1
  %9 = load i16, ptr %4, align 2, !tbaa !9
  %10 = icmp ult i16 %9, 9
  br i1 %10, label %11, label %36

11:                                               ; preds = %8
  %12 = load i16, ptr %4, align 2, !tbaa !9
  %13 = getelementptr inbounds nuw [10 x i8], ptr @bench_crc.data, i16 0, i16 %12
  %14 = load i8, ptr %13, align 1, !tbaa !11
  %15 = zext i8 %14 to i32
  %16 = load i32, ptr %3, align 2, !tbaa !7
  %17 = xor i32 %16, %15
  store i32 %17, ptr %3, align 2, !tbaa !7
  store i16 0, ptr %5, align 2, !tbaa !9
  br label %18

18:                                               ; preds = %29, %11
  %19 = load i16, ptr %5, align 2, !tbaa !9
  %20 = icmp ult i16 %19, 8
  br i1 %20, label %21, label %32

21:                                               ; preds = %18
  %22 = load i32, ptr %3, align 2, !tbaa !7
  %23 = lshr i32 %22, 1
  %24 = load i32, ptr %3, align 2, !tbaa !7
  %25 = and i32 %24, 1
  %26 = sub i32 0, %25
  %27 = and i32 -306674912, %26
  %28 = xor i32 %23, %27
  store i32 %28, ptr %3, align 2, !tbaa !7
  br label %29

29:                                               ; preds = %21
  %30 = load i16, ptr %5, align 2, !tbaa !9
  %31 = add i16 %30, 1
  store i16 %31, ptr %5, align 2, !tbaa !9
  br label %18, !llvm.loop !12

32:                                               ; preds = %18
  br label %33

33:                                               ; preds = %32
  %34 = load i16, ptr %4, align 2, !tbaa !9
  %35 = add i16 %34, 1
  store i16 %35, ptr %4, align 2, !tbaa !9
  br label %8, !llvm.loop !14

36:                                               ; preds = %8
  %37 = load i32, ptr %3, align 2, !tbaa !7
  %38 = xor i32 %37, -1
  call void @llvm.lifetime.end.p0(ptr %5) #3
  call void @llvm.lifetime.end.p0(ptr %4) #3
  call void @llvm.lifetime.end.p0(ptr %3) #3
  ret i32 %38
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1

; Function Attrs: nounwind
define dso_local i16 @main() #0 {
  %1 = alloca i16, align 2
  store i16 0, ptr %1, align 2
  %2 = call i32 @bench_crc(i32 noundef 0)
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
!8 = !{!"long", !5, i64 0}
!9 = !{!10, !10, i64 0}
!10 = !{!"short", !5, i64 0}
!11 = !{!5, !5, i64 0}
!12 = distinct !{!12, !13}
!13 = !{!"llvm.loop.mustprogress"}
!14 = distinct !{!14, !13}
