; ModuleID = 'realign.c'
source_filename = "realign.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

@seen_a = internal unnamed_addr global i64 0, align 8
@seen_p = internal unnamed_addr global i64 0, align 8
@got = internal unnamed_addr global [32 x i64] zeroinitializer, align 8
@count = internal unnamed_addr global i64 0, align 8
@seen_m = internal unnamed_addr global i64 0, align 8

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(write, inaccessiblemem: none, target_mem: none) uwtable
define dso_local void @use(ptr noundef %0, ptr noundef %1) local_unnamed_addr #0 {
  %3 = ptrtoint ptr %0 to i64
  store i64 %3, ptr @seen_a, align 8, !tbaa !15
  %4 = ptrtoint ptr %1 to i64
  store i64 %4, ptr @seen_p, align 8, !tbaa !15
  store i32 1, ptr %0, align 4, !tbaa !17
  store i32 2, ptr %1, align 4, !tbaa !17
  ret void
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(write, inaccessiblemem: none, target_mem: none) uwtable
define dso_local void @with_alloca(i32 noundef %0) local_unnamed_addr #0 {
  %2 = alloca [4 x i32], align 64
  call void @llvm.lifetime.start.p0(ptr nonnull %2) #7
  %3 = sext i32 %0 to i64
  %4 = alloca i8, i64 %3, align 16
  call void @use(ptr noundef nonnull %2, ptr noundef nonnull %4)
  call void @llvm.lifetime.end.p0(ptr nonnull %2) #7
  ret void
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(readwrite, argmem: none, inaccessiblemem: none, target_mem: none) uwtable
define dso_local void @report(i64 noundef %0) local_unnamed_addr #2 {
  %2 = load i64, ptr @count, align 8, !tbaa !15
  %3 = add nsw i64 %2, 1
  store i64 %3, ptr @count, align 8, !tbaa !15
  %4 = getelementptr inbounds [8 x i8], ptr @got, i64 %2
  store i64 %0, ptr %4, align 8, !tbaa !15
  ret void
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(none) uwtable
define dso_local range(i64 -9223372036854775808, 9223372036854775807) i64 @twice(i64 noundef %0) local_unnamed_addr #3 {
  %2 = shl nsw i64 %0, 1
  ret i64 %2
}

; Function Attrs: nofree noinline norecurse nosync nounwind memory(readwrite, inaccessiblemem: none, target_mem: none) uwtable
define dso_local i64 @cells(i64 noundef %0, i64 noundef %1, i64 noundef %2) local_unnamed_addr #4 {
  %4 = alloca [8 x i64], align 32
  call void @llvm.lifetime.start.p0(ptr nonnull %4) #7
  %5 = tail call i64 @twice(i64 noundef %0)
  br label %6

6:                                                ; preds = %3, %6
  %7 = phi i64 [ 0, %3 ], [ %10, %6 ]
  %8 = mul nsw i64 %5, %7
  %9 = getelementptr inbounds nuw [8 x i8], ptr %4, i64 %7
  store i64 %8, ptr %9, align 8, !tbaa !15
  %10 = add nuw nsw i64 %7, 1
  %11 = icmp eq i64 %10, 8
  br i1 %11, label %17, label %6, !llvm.loop !18

12:                                               ; preds = %17
  %13 = tail call i64 @twice(i64 noundef %2)
  %14 = tail call i64 @twice(i64 noundef %1)
  %15 = add i64 %13, %5
  %16 = add i64 %15, %14
  call void @llvm.lifetime.end.p0(ptr nonnull %4) #7
  ret i64 %16

17:                                               ; preds = %6, %17
  %18 = phi i64 [ %21, %17 ], [ 0, %6 ]
  %19 = getelementptr inbounds nuw [8 x i8], ptr %4, i64 %18
  %20 = load i64, ptr %19, align 8, !tbaa !15
  tail call void @report(i64 noundef %20)
  %21 = add nuw nsw i64 %18, 1
  %22 = icmp eq i64 %21, 8
  br i1 %22, label %12, label %17, !llvm.loop !21
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(write, argmem: none, inaccessiblemem: none, target_mem: none) uwtable
define dso_local void @note(ptr noundef %0) local_unnamed_addr #5 {
  %2 = ptrtoint ptr %0 to i64
  store i64 %2, ptr @seen_m, align 8, !tbaa !15
  ret void
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(write, inaccessiblemem: none, target_mem: none) uwtable
define dso_local i64 @stacked(i64 noundef %0, i64 noundef %1, i64 noundef %2, i64 noundef %3, i64 noundef %4, i64 noundef %5, i64 noundef %6, i64 noundef %7, i64 noundef %8, i64 noundef %9) local_unnamed_addr #0 {
  %11 = alloca [2 x i64], align 128
  call void @llvm.lifetime.start.p0(ptr nonnull %11) #7
  %12 = add nsw i64 %1, %0
  %13 = add nsw i64 %12, %2
  %14 = add nsw i64 %13, %3
  store i64 %14, ptr %11, align 128, !tbaa !15
  %15 = add nsw i64 %5, %4
  %16 = add nsw i64 %15, %6
  %17 = add nsw i64 %16, %7
  %18 = getelementptr inbounds nuw i8, ptr %11, i64 8
  store i64 %17, ptr %18, align 8, !tbaa !15
  call void @note(ptr noundef nonnull %11)
  %19 = load i64, ptr %11, align 128, !tbaa !15
  %20 = load i64, ptr %18, align 8, !tbaa !15
  %21 = mul nsw i64 %8, 100
  %22 = mul nsw i64 %9, 1000
  %23 = add i64 %22, %21
  %24 = add i64 %23, %19
  %25 = add i64 %24, %20
  call void @llvm.lifetime.end.p0(ptr nonnull %11) #7
  ret i64 %25
}

; Function Attrs: nofree norecurse nosync nounwind memory(readwrite, inaccessiblemem: none, target_mem: none) uwtable
define dso_local range(i32 0, 7) i32 @main() local_unnamed_addr #6 {
  br label %1

1:                                                ; preds = %0, %10
  %2 = phi i32 [ 1, %0 ], [ %12, %10 ]
  tail call void @with_alloca(i32 noundef %2)
  %3 = load i64, ptr @seen_a, align 8, !tbaa !15
  %4 = and i64 %3, 63
  %5 = icmp eq i64 %4, 0
  br i1 %5, label %6, label %14

6:                                                ; preds = %1
  %7 = load i64, ptr @seen_p, align 8, !tbaa !15
  %8 = and i64 %7, 15
  %9 = icmp eq i64 %8, 0
  br i1 %9, label %10, label %14

10:                                               ; preds = %6
  %11 = mul nsw i32 %2, 3
  %12 = add nsw i32 %11, 1
  %13 = icmp sgt i32 %2, 1666
  br i1 %13, label %14, label %1, !llvm.loop !22

14:                                               ; preds = %6, %1, %10
  %15 = phi i1 [ false, %6 ], [ false, %1 ], [ true, %10 ]
  %16 = phi i32 [ 2, %6 ], [ 1, %1 ], [ 0, %10 ]
  br i1 %15, label %17, label %39

17:                                               ; preds = %14
  %18 = tail call i64 @cells(i64 noundef 1, i64 noundef 2, i64 noundef 3)
  %19 = icmp eq i64 %18, 12
  br i1 %19, label %23, label %39

20:                                               ; preds = %23
  %21 = add nuw nsw i64 %24, 1
  %22 = icmp eq i64 %21, 8
  br i1 %22, label %29, label %23, !llvm.loop !23

23:                                               ; preds = %17, %20
  %24 = phi i64 [ %21, %20 ], [ 0, %17 ]
  %25 = getelementptr inbounds nuw [8 x i8], ptr @got, i64 %24
  %26 = load i64, ptr %25, align 8, !tbaa !15
  %27 = shl nuw nsw i64 %24, 1
  %28 = icmp eq i64 %26, %27
  br i1 %28, label %20, label %29

29:                                               ; preds = %23, %20
  %30 = phi i32 [ 4, %23 ], [ %16, %20 ]
  br i1 %28, label %31, label %39

31:                                               ; preds = %29
  store i64 0, ptr @count, align 8, !tbaa !15
  %32 = tail call i64 @stacked(i64 noundef 1, i64 noundef 2, i64 noundef 3, i64 noundef 4, i64 noundef 5, i64 noundef 6, i64 noundef 7, i64 noundef 8, i64 noundef 9, i64 noundef 10)
  %33 = icmp eq i64 %32, 10936
  br i1 %33, label %34, label %39

34:                                               ; preds = %31
  %35 = load i64, ptr @seen_m, align 8, !tbaa !15
  %36 = and i64 %35, 127
  %37 = icmp eq i64 %36, 0
  %38 = select i1 %37, i32 0, i32 6
  br label %39

39:                                               ; preds = %34, %31, %29, %17, %14
  %40 = phi i32 [ %16, %14 ], [ 3, %17 ], [ %38, %34 ], [ 5, %31 ], [ %30, %29 ]
  ret i32 %40
}

attributes #0 = { mustprogress nofree noinline norecurse nosync nounwind willreturn memory(write, inaccessiblemem: none, target_mem: none) uwtable "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #1 = { mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { mustprogress nofree noinline norecurse nosync nounwind willreturn memory(readwrite, argmem: none, inaccessiblemem: none, target_mem: none) uwtable "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #3 = { mustprogress nofree noinline norecurse nosync nounwind willreturn memory(none) uwtable "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #4 = { nofree noinline norecurse nosync nounwind memory(readwrite, inaccessiblemem: none, target_mem: none) uwtable "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #5 = { mustprogress nofree noinline norecurse nosync nounwind willreturn memory(write, argmem: none, inaccessiblemem: none, target_mem: none) uwtable "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #6 = { nofree norecurse nosync nounwind memory(readwrite, inaccessiblemem: none, target_mem: none) uwtable "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #7 = { nounwind }

!llvm.module.flags = !{!0, !1, !2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}
!llvm.errno.tbaa = !{!10}

!0 = !{i32 1, !"ptrauth-elf-got", i32 0}
!1 = !{i32 1, !"ptrauth-init-fini", i32 0}
!2 = !{i32 1, !"ptrauth-init-fini-address-discrimination", i32 0}
!3 = !{i32 1, !"ptrauth-sign-personality", i32 0}
!4 = !{i32 1, !"aarch64-elf-pauthabi-platform", i32 268435458}
!5 = !{i32 1, !"aarch64-elf-pauthabi-version", i32 0}
!6 = !{i32 8, !"PIC Level", i32 2}
!7 = !{i32 7, !"PIE Level", i32 2}
!8 = !{i32 7, !"uwtable", i32 2}
!9 = !{!"clang version 24.0.0git (https://github.com/llvm/llvm-project.git d1106deb71cc81016406a1917d0508d2df296266)"}
!10 = !{!11, !12, i64 0}
!11 = !{!"__libc_errno", !12, i64 0}
!12 = !{!"int", !13, i64 0}
!13 = !{!"omnipotent char", !14, i64 0}
!14 = !{!"Simple C/C++ TBAA"}
!15 = !{!16, !16, i64 0}
!16 = !{!"long", !13, i64 0}
!17 = !{!12, !12, i64 0}
!18 = distinct !{!18, !19, !20}
!19 = !{!"llvm.loop.mustprogress"}
!20 = !{!"llvm.loop.unroll.disable"}
!21 = distinct !{!21, !19, !20}
!22 = distinct !{!22, !19, !20}
!23 = distinct !{!23, !19, !20}
