; ModuleID = 'tests/run/c/computed_goto.c'
source_filename = "tests/run/c/computed_goto.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@run.table = internal constant [7 x ptr] [ptr blockaddress(@run, %14), ptr blockaddress(@run, %27), ptr blockaddress(@run, %43), ptr blockaddress(@run, %59), ptr blockaddress(@run, %84), ptr blockaddress(@run, %73), ptr blockaddress(@run, %106)], align 16
@__const.main.program = private unnamed_addr constant [11 x i32] [i32 0, i32 3, i32 0, i32 4, i32 1, i32 0, i32 6, i32 5, i32 4, i32 7, i32 6], align 16
@__const.main.second = private unnamed_addr constant [8 x i32] [i32 0, i32 5, i32 3, i32 2, i32 0, i32 2, i32 1, i32 6], align 16

; Function Attrs: noinline nounwind optsize uwtable
define dso_local i64 @run(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca [16 x i64], align 16
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !9
  %6 = getelementptr inbounds [16 x i64], ptr %3, i64 0, i64 0
  store ptr %6, ptr %4, align 8, !tbaa !12
  %7 = load ptr, ptr %2, align 8, !tbaa !9
  store ptr %7, ptr %5, align 8, !tbaa !9
  %8 = load ptr, ptr %5, align 8, !tbaa !9
  %9 = getelementptr inbounds nuw i32, ptr %8, i32 1
  store ptr %9, ptr %5, align 8, !tbaa !9
  %10 = load i32, ptr %8, align 4, !tbaa !14
  %11 = sext i32 %10 to i64
  %12 = getelementptr inbounds [7 x ptr], ptr @run.table, i64 0, i64 %11
  %13 = load ptr, ptr %12, align 8, !tbaa !15
  br label %110

14:                                               ; preds = %110
  %15 = load ptr, ptr %5, align 8, !tbaa !9
  %16 = getelementptr inbounds nuw i32, ptr %15, i32 1
  store ptr %16, ptr %5, align 8, !tbaa !9
  %17 = load i32, ptr %15, align 4, !tbaa !14
  %18 = sext i32 %17 to i64
  %19 = load ptr, ptr %4, align 8, !tbaa !12
  %20 = getelementptr inbounds nuw i64, ptr %19, i32 1
  store ptr %20, ptr %4, align 8, !tbaa !12
  store i64 %18, ptr %19, align 8, !tbaa !16
  %21 = load ptr, ptr %5, align 8, !tbaa !9
  %22 = getelementptr inbounds nuw i32, ptr %21, i32 1
  store ptr %22, ptr %5, align 8, !tbaa !9
  %23 = load i32, ptr %21, align 4, !tbaa !14
  %24 = sext i32 %23 to i64
  %25 = getelementptr inbounds [7 x ptr], ptr @run.table, i64 0, i64 %24
  %26 = load ptr, ptr %25, align 8, !tbaa !15
  br label %110

27:                                               ; preds = %110
  %28 = load ptr, ptr %4, align 8, !tbaa !12
  %29 = getelementptr inbounds i64, ptr %28, i32 -1
  store ptr %29, ptr %4, align 8, !tbaa !12
  %30 = load ptr, ptr %4, align 8, !tbaa !12
  %31 = getelementptr inbounds i64, ptr %30, i64 0
  %32 = load i64, ptr %31, align 8, !tbaa !16
  %33 = load ptr, ptr %4, align 8, !tbaa !12
  %34 = getelementptr inbounds i64, ptr %33, i64 -1
  %35 = load i64, ptr %34, align 8, !tbaa !16
  %36 = add nsw i64 %35, %32
  store i64 %36, ptr %34, align 8, !tbaa !16
  %37 = load ptr, ptr %5, align 8, !tbaa !9
  %38 = getelementptr inbounds nuw i32, ptr %37, i32 1
  store ptr %38, ptr %5, align 8, !tbaa !9
  %39 = load i32, ptr %37, align 4, !tbaa !14
  %40 = sext i32 %39 to i64
  %41 = getelementptr inbounds [7 x ptr], ptr @run.table, i64 0, i64 %40
  %42 = load ptr, ptr %41, align 8, !tbaa !15
  br label %110

43:                                               ; preds = %110
  %44 = load ptr, ptr %4, align 8, !tbaa !12
  %45 = getelementptr inbounds i64, ptr %44, i32 -1
  store ptr %45, ptr %4, align 8, !tbaa !12
  %46 = load ptr, ptr %4, align 8, !tbaa !12
  %47 = getelementptr inbounds i64, ptr %46, i64 0
  %48 = load i64, ptr %47, align 8, !tbaa !16
  %49 = load ptr, ptr %4, align 8, !tbaa !12
  %50 = getelementptr inbounds i64, ptr %49, i64 -1
  %51 = load i64, ptr %50, align 8, !tbaa !16
  %52 = mul nsw i64 %51, %48
  store i64 %52, ptr %50, align 8, !tbaa !16
  %53 = load ptr, ptr %5, align 8, !tbaa !9
  %54 = getelementptr inbounds nuw i32, ptr %53, i32 1
  store ptr %54, ptr %5, align 8, !tbaa !9
  %55 = load i32, ptr %53, align 4, !tbaa !14
  %56 = sext i32 %55 to i64
  %57 = getelementptr inbounds [7 x ptr], ptr @run.table, i64 0, i64 %56
  %58 = load ptr, ptr %57, align 8, !tbaa !15
  br label %110

59:                                               ; preds = %110
  %60 = load ptr, ptr %4, align 8, !tbaa !12
  %61 = getelementptr inbounds i64, ptr %60, i64 -1
  %62 = load i64, ptr %61, align 8, !tbaa !16
  %63 = load ptr, ptr %4, align 8, !tbaa !12
  %64 = getelementptr inbounds i64, ptr %63, i64 0
  store i64 %62, ptr %64, align 8, !tbaa !16
  %65 = load ptr, ptr %4, align 8, !tbaa !12
  %66 = getelementptr inbounds nuw i64, ptr %65, i32 1
  store ptr %66, ptr %4, align 8, !tbaa !12
  %67 = load ptr, ptr %5, align 8, !tbaa !9
  %68 = getelementptr inbounds nuw i32, ptr %67, i32 1
  store ptr %68, ptr %5, align 8, !tbaa !9
  %69 = load i32, ptr %67, align 4, !tbaa !14
  %70 = sext i32 %69 to i64
  %71 = getelementptr inbounds [7 x ptr], ptr @run.table, i64 0, i64 %70
  %72 = load ptr, ptr %71, align 8, !tbaa !15
  br label %110

73:                                               ; preds = %110
  %74 = load ptr, ptr %4, align 8, !tbaa !12
  %75 = getelementptr inbounds i64, ptr %74, i64 -1
  %76 = load i64, ptr %75, align 8, !tbaa !16
  %77 = sub nsw i64 %76, 1
  store i64 %77, ptr %75, align 8, !tbaa !16
  %78 = load ptr, ptr %5, align 8, !tbaa !9
  %79 = getelementptr inbounds nuw i32, ptr %78, i32 1
  store ptr %79, ptr %5, align 8, !tbaa !9
  %80 = load i32, ptr %78, align 4, !tbaa !14
  %81 = sext i32 %80 to i64
  %82 = getelementptr inbounds [7 x ptr], ptr @run.table, i64 0, i64 %81
  %83 = load ptr, ptr %82, align 8, !tbaa !15
  br label %110

84:                                               ; preds = %110
  %85 = load ptr, ptr %4, align 8, !tbaa !12
  %86 = getelementptr inbounds i64, ptr %85, i64 -1
  %87 = load i64, ptr %86, align 8, !tbaa !16
  %88 = icmp ne i64 %87, 0
  br i1 %88, label %89, label %95

89:                                               ; preds = %84
  %90 = load ptr, ptr %2, align 8, !tbaa !9
  %91 = load ptr, ptr %5, align 8, !tbaa !9
  %92 = load i32, ptr %91, align 4, !tbaa !14
  %93 = sext i32 %92 to i64
  %94 = getelementptr inbounds i32, ptr %90, i64 %93
  br label %98

95:                                               ; preds = %84
  %96 = load ptr, ptr %5, align 8, !tbaa !9
  %97 = getelementptr inbounds i32, ptr %96, i64 1
  br label %98

98:                                               ; preds = %95, %89
  %99 = phi ptr [ %94, %89 ], [ %97, %95 ]
  store ptr %99, ptr %5, align 8, !tbaa !9
  %100 = load ptr, ptr %5, align 8, !tbaa !9
  %101 = getelementptr inbounds nuw i32, ptr %100, i32 1
  store ptr %101, ptr %5, align 8, !tbaa !9
  %102 = load i32, ptr %100, align 4, !tbaa !14
  %103 = sext i32 %102 to i64
  %104 = getelementptr inbounds [7 x ptr], ptr @run.table, i64 0, i64 %103
  %105 = load ptr, ptr %104, align 8, !tbaa !15
  br label %110

106:                                              ; preds = %110
  %107 = load ptr, ptr %4, align 8, !tbaa !12
  %108 = getelementptr inbounds i64, ptr %107, i64 -1
  %109 = load i64, ptr %108, align 8, !tbaa !16
  ret i64 %109

110:                                              ; preds = %98, %73, %59, %43, %27, %14, %1
  %111 = phi ptr [ %13, %1 ], [ %26, %14 ], [ %42, %27 ], [ %58, %43 ], [ %72, %59 ], [ %83, %73 ], [ %105, %98 ]
  indirectbr ptr %111, [label %14, label %27, label %43, label %59, label %84, label %73, label %106]
}

; Function Attrs: noinline nounwind optsize uwtable
define dso_local i32 @jump_to(i32 noundef %0, i32 noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  store i32 %0, ptr %4, align 4, !tbaa !14
  store i32 %1, ptr %5, align 4, !tbaa !14
  %7 = load i32, ptr %4, align 4, !tbaa !14
  %8 = icmp ne i32 %7, 0
  %9 = zext i1 %8 to i64
  %10 = select i1 %8, ptr blockaddress(@jump_to, %12), ptr blockaddress(@jump_to, %15)
  store ptr %10, ptr %6, align 8, !tbaa !15
  %11 = load ptr, ptr %6, align 8, !tbaa !15
  br label %20

12:                                               ; preds = %20
  %13 = load i32, ptr %5, align 4, !tbaa !14
  %14 = add nsw i32 %13, 1
  store i32 %14, ptr %3, align 4
  br label %18

15:                                               ; preds = %20
  %16 = load i32, ptr %5, align 4, !tbaa !14
  %17 = mul nsw i32 %16, 2
  store i32 %17, ptr %3, align 4
  br label %18

18:                                               ; preds = %15, %12
  %19 = load i32, ptr %3, align 4
  ret i32 %19

20:                                               ; preds = %2
  %21 = phi ptr [ %11, %2 ]
  indirectbr ptr %21, [label %12, label %15]
}

; Function Attrs: nounwind optsize uwtable
define dso_local i32 @main() #1 {
  %1 = alloca i32, align 4
  %2 = alloca [11 x i32], align 16
  %3 = alloca [8 x i32], align 16
  store i32 0, ptr %1, align 4
  call void @llvm.lifetime.start.p0(ptr %2) #4
  call void @llvm.memcpy.p0.p0.i64(ptr align 16 %2, ptr align 16 @__const.main.program, i64 44, i1 false)
  %4 = getelementptr inbounds [11 x i32], ptr %2, i64 0, i64 0
  %5 = call i64 @run(ptr noundef %4) #5
  call void @report(i64 noundef %5) #5
  call void @llvm.lifetime.start.p0(ptr %3) #4
  call void @llvm.memcpy.p0.p0.i64(ptr align 16 %3, ptr align 16 @__const.main.second, i64 32, i1 false)
  %6 = getelementptr inbounds [8 x i32], ptr %3, i64 0, i64 0
  %7 = call i64 @run(ptr noundef %6) #5
  call void @report(i64 noundef %7) #5
  %8 = call i32 @jump_to(i32 noundef 1, i32 noundef 10) #5
  %9 = sext i32 %8 to i64
  call void @report(i64 noundef %9) #5
  %10 = call i32 @jump_to(i32 noundef 0, i32 noundef 10) #5
  %11 = sext i32 %10 to i64
  call void @report(i64 noundef %11) #5
  call void @llvm.lifetime.end.p0(ptr %3) #4
  call void @llvm.lifetime.end.p0(ptr %2) #4
  ret i32 0
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #2

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #2

; Function Attrs: optsize
declare void @report(i64 noundef) #3

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #2

attributes #0 = { noinline nounwind optsize uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #1 = { nounwind optsize uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #2 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #3 = { optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #4 = { nounwind }
attributes #5 = { optsize }

!llvm.module.flags = !{!0, !1, !2}
!llvm.ident = !{!3}
!llvm.errno.tbaa = !{!4}

!0 = !{i32 8, !"PIC Level", i32 2}
!1 = !{i32 7, !"PIE Level", i32 2}
!2 = !{i32 7, !"uwtable", i32 2}
!3 = !{!"clang version 24.0.0git (https://github.com/llvm/llvm-project.git d1106deb71cc81016406a1917d0508d2df296266)"}
!4 = !{!5, !6, i64 0}
!5 = !{!"__libc_errno", !6, i64 0}
!6 = !{!"int", !7, i64 0}
!7 = !{!"omnipotent char", !8, i64 0}
!8 = !{!"Simple C/C++ TBAA"}
!9 = !{!10, !10, i64 0}
!10 = !{!"p1 int", !11, i64 0}
!11 = !{!"any pointer", !7, i64 0}
!12 = !{!13, !13, i64 0}
!13 = !{!"p1 long", !11, i64 0}
!14 = !{!6, !6, i64 0}
!15 = !{!11, !11, i64 0}
!16 = !{!17, !17, i64 0}
!17 = !{!"long", !7, i64 0}
