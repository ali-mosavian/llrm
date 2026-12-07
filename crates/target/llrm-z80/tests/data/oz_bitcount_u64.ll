target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
; ModuleID = 'tests/run/c/bitcount_u64.c'
source_filename = "tests/run/c/bitcount_u64.c"
target triple = "msp430"

@main.input = internal constant [8 x i64] [i64 1, i64 -9223372036854775808, i64 17592186044416, i64 -1, i64 1311768467463790320, i64 4294967296, i64 2779096485, i64 -6510615558205997056], align 2

; Function Attrs: minsize noinline nounwind optsize
define dso_local i16 @lead(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !7
  %3 = load i64, ptr %2, align 2, !tbaa !7
  %4 = call i64 @llvm.ctlz.i64(i64 %3, i1 true)
  %5 = trunc i64 %4 to i16
  ret i16 %5
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.ctlz.i64(i64, i1 immarg) #1

; Function Attrs: minsize noinline nounwind optsize
define dso_local i16 @trail(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !7
  %3 = load i64, ptr %2, align 2, !tbaa !7
  %4 = call i64 @llvm.cttz.i64(i64 %3, i1 true)
  %5 = trunc i64 %4 to i16
  ret i16 %5
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.cttz.i64(i64, i1 immarg) #1

; Function Attrs: minsize noinline nounwind optsize
define dso_local i16 @ones(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !7
  %3 = load i64, ptr %2, align 2, !tbaa !7
  %4 = call i64 @llvm.ctpop.i64(i64 %3)
  %5 = trunc i64 %4 to i16
  ret i16 %5
}

; Function Attrs: nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.ctpop.i64(i64) #2

; Function Attrs: minsize noinline nounwind optsize
define dso_local i16 @lead0(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !7
  %3 = load i64, ptr %2, align 2, !tbaa !7
  %4 = icmp ne i64 %3, 0
  br i1 %4, label %5, label %9

5:                                                ; preds = %1
  %6 = load i64, ptr %2, align 2, !tbaa !7
  %7 = call i64 @llvm.ctlz.i64(i64 %6, i1 true)
  %8 = trunc i64 %7 to i16
  br label %10

9:                                                ; preds = %1
  br label %10

10:                                               ; preds = %9, %5
  %11 = phi i16 [ %8, %5 ], [ 64, %9 ]
  ret i16 %11
}

; Function Attrs: minsize noinline nounwind optsize
define dso_local i16 @trail0(i64 noundef %0) #0 {
  %2 = alloca i64, align 2
  store i64 %0, ptr %2, align 2, !tbaa !7
  %3 = load i64, ptr %2, align 2, !tbaa !7
  %4 = icmp ne i64 %3, 0
  br i1 %4, label %5, label %9

5:                                                ; preds = %1
  %6 = load i64, ptr %2, align 2, !tbaa !7
  %7 = call i64 @llvm.cttz.i64(i64 %6, i1 true)
  %8 = trunc i64 %7 to i16
  br label %10

9:                                                ; preds = %1
  br label %10

10:                                               ; preds = %9, %5
  %11 = phi i16 [ %8, %5 ], [ 64, %9 ]
  ret i16 %11
}

; Function Attrs: minsize nounwind optsize
define dso_local i16 @main() #3 {
  %1 = alloca i16, align 2
  %2 = alloca i16, align 2
  %3 = alloca i64, align 2
  %4 = alloca i64, align 2
  store i16 0, ptr %1, align 2
  call void @llvm.lifetime.start.p0(ptr %2) #6
  store i16 0, ptr %2, align 2, !tbaa !9
  br label %5

5:                                                ; preds = %28, %0
  %6 = load i16, ptr %2, align 2, !tbaa !9
  %7 = icmp ult i16 %6, 8
  br i1 %7, label %9, label %8

8:                                                ; preds = %5
  call void @llvm.lifetime.end.p0(ptr %2) #6
  br label %31

9:                                                ; preds = %5
  call void @llvm.lifetime.start.p0(ptr %3) #6
  %10 = load i16, ptr %2, align 2, !tbaa !9
  %11 = getelementptr inbounds nuw [8 x i64], ptr @main.input, i16 0, i16 %10
  %12 = load i64, ptr %11, align 2, !tbaa !7
  store volatile i64 %12, ptr %3, align 2, !tbaa !7
  %13 = load volatile i64, ptr %3, align 2, !tbaa !7
  %14 = call i16 @lead(i64 noundef %13) #7
  %15 = sext i16 %14 to i32
  call void @report(i32 noundef %15) #7
  %16 = load volatile i64, ptr %3, align 2, !tbaa !7
  %17 = call i16 @trail(i64 noundef %16) #7
  %18 = sext i16 %17 to i32
  call void @report(i32 noundef %18) #7
  %19 = load volatile i64, ptr %3, align 2, !tbaa !7
  %20 = call i16 @ones(i64 noundef %19) #7
  %21 = sext i16 %20 to i32
  call void @report(i32 noundef %21) #7
  %22 = load volatile i64, ptr %3, align 2, !tbaa !7
  %23 = call i16 @lead0(i64 noundef %22) #7
  %24 = sext i16 %23 to i32
  call void @report(i32 noundef %24) #7
  %25 = load volatile i64, ptr %3, align 2, !tbaa !7
  %26 = call i16 @trail0(i64 noundef %25) #7
  %27 = sext i16 %26 to i32
  call void @report(i32 noundef %27) #7
  call void @llvm.lifetime.end.p0(ptr %3) #6
  br label %28

28:                                               ; preds = %9
  %29 = load i16, ptr %2, align 2, !tbaa !9
  %30 = add i16 %29, 1
  store i16 %30, ptr %2, align 2, !tbaa !9
  br label %5, !llvm.loop !10

31:                                               ; preds = %8
  call void @llvm.lifetime.start.p0(ptr %4) #6
  store volatile i64 0, ptr %4, align 2, !tbaa !7
  %32 = load volatile i64, ptr %4, align 2, !tbaa !7
  %33 = call i16 @ones(i64 noundef %32) #7
  %34 = sext i16 %33 to i32
  call void @report(i32 noundef %34) #7
  %35 = load volatile i64, ptr %4, align 2, !tbaa !7
  %36 = call i16 @lead0(i64 noundef %35) #7
  %37 = sext i16 %36 to i32
  call void @report(i32 noundef %37) #7
  %38 = load volatile i64, ptr %4, align 2, !tbaa !7
  %39 = call i16 @trail0(i64 noundef %38) #7
  %40 = sext i16 %39 to i32
  call void @report(i32 noundef %40) #7
  call void @llvm.lifetime.end.p0(ptr %4) #6
  ret i16 0
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #4

; Function Attrs: minsize optsize
declare dso_local void @report(i32 noundef) #5

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #4

attributes #0 = { minsize noinline nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nocreateundeforpoison nofree nosync nounwind speculatable willreturn memory(none) }
attributes #3 = { minsize nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #4 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #5 = { minsize optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #6 = { nounwind }
attributes #7 = { minsize optsize }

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
!8 = !{!"long long", !5, i64 0}
!9 = !{!4, !4, i64 0}
!10 = distinct !{!10, !11}
!11 = !{!"llvm.loop.mustprogress"}
