target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
; ModuleID = 'tests/run/c/ssub_sat_i64_loop.c'
source_filename = "tests/run/c/ssub_sat_i64_loop.c"
target triple = "msp430"

@qa = dso_local global [3 x i64] [i64 8070450532247928832, i64 -8070450532247928832, i64 3000000000], align 2

; Function Attrs: minsize nounwind optsize
define dso_local i16 @main() #0 {
  %1 = alloca i16, align 2
  %2 = alloca ptr, align 2
  %3 = alloca i16, align 2
  %4 = alloca i16, align 2
  %5 = alloca i64, align 2
  store i16 0, ptr %1, align 2
  call void @llvm.lifetime.start.p0(ptr %2) #4
  store ptr @qa, ptr %2, align 2, !tbaa !7
  call void @llvm.lifetime.start.p0(ptr %3) #4
  call void @llvm.lifetime.start.p0(ptr %4) #4
  store i16 0, ptr %3, align 2, !tbaa !10
  br label %6

6:                                                ; preds = %35, %0
  %7 = load i16, ptr %3, align 2, !tbaa !10
  %8 = icmp slt i16 %7, 1
  br i1 %8, label %9, label %38

9:                                                ; preds = %6
  store i16 0, ptr %4, align 2, !tbaa !10
  br label %10

10:                                               ; preds = %31, %9
  %11 = load i16, ptr %4, align 2, !tbaa !10
  %12 = icmp slt i16 %11, 3
  br i1 %12, label %13, label %34

13:                                               ; preds = %10
  br label %14

14:                                               ; preds = %13
  call void @llvm.lifetime.start.p0(ptr %5) #4
  %15 = load ptr, ptr %2, align 2, !tbaa !7
  %16 = load i16, ptr %3, align 2, !tbaa !10
  %17 = getelementptr inbounds i64, ptr %15, i16 %16
  %18 = load volatile i64, ptr %17, align 2, !tbaa !11
  %19 = load ptr, ptr %2, align 2, !tbaa !7
  %20 = load i16, ptr %4, align 2, !tbaa !10
  %21 = getelementptr inbounds i64, ptr %19, i16 %20
  %22 = load volatile i64, ptr %21, align 2, !tbaa !11
  %23 = call i64 @llvm.ssub.sat.i64(i64 %18, i64 %22)
  store i64 %23, ptr %5, align 2, !tbaa !11
  %24 = load i64, ptr %5, align 2, !tbaa !11
  %25 = trunc i64 %24 to i32
  call void @report(i32 noundef %25) #5
  %26 = load i64, ptr %5, align 2, !tbaa !11
  %27 = sdiv i64 %26, 256
  %28 = trunc i64 %27 to i32
  call void @report(i32 noundef %28) #5
  call void @llvm.lifetime.end.p0(ptr %5) #4
  br label %29

29:                                               ; preds = %14
  br label %30

30:                                               ; preds = %29
  br label %31

31:                                               ; preds = %30
  %32 = load i16, ptr %4, align 2, !tbaa !10
  %33 = add nsw i16 %32, 1
  store i16 %33, ptr %4, align 2, !tbaa !10
  br label %10, !llvm.loop !13

34:                                               ; preds = %10
  br label %35

35:                                               ; preds = %34
  %36 = load i16, ptr %3, align 2, !tbaa !10
  %37 = add nsw i16 %36, 1
  store i16 %37, ptr %3, align 2, !tbaa !10
  br label %6, !llvm.loop !15

38:                                               ; preds = %6
  call void @llvm.lifetime.end.p0(ptr %4) #4
  call void @llvm.lifetime.end.p0(ptr %3) #4
  call void @llvm.lifetime.end.p0(ptr %2) #4
  ret i16 0
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.ssub.sat.i64(i64, i64) #2

; Function Attrs: minsize optsize
declare dso_local void @report(i32 noundef) #3

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1

attributes #0 = { minsize nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
attributes #3 = { minsize optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #4 = { nounwind }
attributes #5 = { minsize optsize }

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
!8 = !{!"p1 long long", !9, i64 0}
!9 = !{!"any pointer", !5, i64 0}
!10 = !{!4, !4, i64 0}
!11 = !{!12, !12, i64 0}
!12 = !{!"long long", !5, i64 0}
!13 = distinct !{!13, !14}
!14 = !{!"llvm.loop.mustprogress"}
!15 = distinct !{!15, !14}
