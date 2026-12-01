; tests/run/c/switch_table_holes.c at -Os, as llrm-cc hands it to llc: two loops over one global table (buf).
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

@buf = internal unnamed_addr global [256 x i8] zeroinitializer, align 1

; Function Attrs: nounwind optsize
define dso_local noundef i32 @main() local_unnamed_addr #0 {
  br label %1

1:                                                ; preds = %0, %15
  %2 = phi i64 [ 0, %0 ], [ %17, %15 ]
  %3 = phi i32 [ 0, %0 ], [ %5, %15 ]
  %4 = mul nsw i64 %2, 31
  %5 = add nuw nsw i32 %3, 1
  switch i32 %3, label %15 [
    i32 7, label %9
    i32 8, label %6
    i32 16, label %7
    i32 20, label %8
  ]

6:                                                ; preds = %1
  br label %9

7:                                                ; preds = %1
  br label %9

8:                                                ; preds = %1
  br label %9

9:                                                ; preds = %8, %7, %6, %1
  %10 = phi i64 [ 116, %8 ], [ 124, %6 ], [ 128, %7 ], [ 120, %1 ]
  %11 = getelementptr inbounds nuw i8, ptr @buf, i64 %10
  %12 = load i8, ptr %11, align 1, !tbaa !15
  %13 = trunc nuw nsw i32 %5 to i8
  %14 = add i8 %12, %13
  store i8 %14, ptr %11, align 1, !tbaa !15
  br label %15

15:                                               ; preds = %1, %9
  %16 = phi i64 [ 1, %9 ], [ 0, %1 ]
  %17 = add nsw i64 %16, %4
  %18 = icmp eq i32 %5, 24
  br i1 %18, label %19, label %1, !llvm.loop !16

19:                                               ; preds = %15, %19
  %20 = phi i64 [ %27, %19 ], [ 0, %15 ]
  %21 = phi i64 [ %26, %19 ], [ %17, %15 ]
  %22 = mul nsw i64 %21, 7
  %23 = getelementptr inbounds nuw i8, ptr @buf, i64 %20
  %24 = load i8, ptr %23, align 1, !tbaa !15
  %25 = zext i8 %24 to i64
  %26 = add nsw i64 %22, %25
  %27 = add nuw nsw i64 %20, 1
  %28 = icmp eq i64 %27, 256
  br i1 %28, label %29, label %19, !llvm.loop !18

29:                                               ; preds = %19
  tail call void @report(i64 noundef %26) #2
  ret i32 0
}

; Function Attrs: optsize
declare void @report(i64 noundef) local_unnamed_addr #1

attributes #0 = { nounwind optsize "frame-pointer"="non-leaf-no-reserve" "no-builtins" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #1 = { optsize "frame-pointer"="non-leaf-no-reserve" "no-builtins" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #2 = { nobuiltin nounwind optsize "no-builtins" }

!llvm.module.flags = !{!0, !1, !2, !3, !4, !5, !6, !7, !8}
!llvm.errno.tbaa = !{!10}

!0 = !{i32 1, !"ptrauth-elf-got", i32 0}
!1 = !{i32 1, !"ptrauth-init-fini", i32 0}
!2 = !{i32 1, !"ptrauth-init-fini-address-discrimination", i32 0}
!3 = !{i32 1, !"ptrauth-sign-personality", i32 0}
!4 = !{i32 1, !"aarch64-elf-pauthabi-platform", i32 268435458}
!5 = !{i32 1, !"aarch64-elf-pauthabi-version", i32 0}
!6 = !{i32 8, !"PIC Level", i32 2}
!7 = !{i32 7, !"PIE Level", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 4}
!9 = !{!"clang version 24.0.0git (https://github.com/llvm/llvm-project.git d1106deb71cc81016406a1917d0508d2df296266)"}
!10 = !{!11, !12, i64 0}
!11 = !{!"__libc_errno", !12, i64 0}
!12 = !{!"int", !13, i64 0}
!13 = !{!"omnipotent char", !14, i64 0}
!14 = !{!"Simple C/C++ TBAA"}
!15 = !{!13, !13, i64 0}
!16 = distinct !{!16, !17}
!17 = !{!"llvm.loop.mustprogress"}
!18 = distinct !{!18, !17}
