; ModuleID = 'cxn.c'
source_filename = "cxn.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define dso_local i8 @cas8(ptr nofree noundef captures(none) %0, i8 noundef %1, i8 noundef %2) local_unnamed_addr #0 {
  %4 = cmpxchg ptr %0, i8 %1, i8 %2 seq_cst seq_cst, align 1
  %5 = extractvalue { i8, i1 } %4, 0
  ret i8 %5
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define dso_local i16 @cas16(ptr nofree noundef captures(none) %0, i16 noundef %1, i16 noundef %2) local_unnamed_addr #0 {
  %4 = cmpxchg ptr %0, i16 %1, i16 %2 seq_cst seq_cst, align 2
  %5 = extractvalue { i16, i1 } %4, 0
  ret i16 %5
}

; Function Attrs: mustprogress norecurse nounwind willreturn uwtable
define dso_local range(i32 0, 5) i32 @main() local_unnamed_addr #1 {
  %1 = alloca i8, align 4
  %2 = alloca i16, align 4
  call void @llvm.lifetime.start.p0(ptr nonnull %1) #3
  store i8 -112, ptr %1, align 4, !tbaa !16
  %3 = call i8 @cas8(ptr noundef nonnull %1, i8 noundef -112, i8 noundef -15)
  %4 = icmp ne i8 %3, -112
  %5 = load i8, ptr %1, align 4
  %6 = icmp ne i8 %5, -15
  %7 = select i1 %4, i1 true, i1 %6
  br i1 %7, label %29, label %8

8:                                                ; preds = %0
  %9 = call i8 @cas8(ptr noundef nonnull %1, i8 noundef -112, i8 noundef 1)
  %10 = icmp ne i8 %9, -15
  %11 = load i8, ptr %1, align 4
  %12 = icmp ne i8 %11, -15
  %13 = select i1 %10, i1 true, i1 %12
  br i1 %13, label %29, label %14

14:                                               ; preds = %8
  call void @llvm.lifetime.start.p0(ptr nonnull %2) #3
  store i16 -28672, ptr %2, align 4, !tbaa !17
  %15 = call i16 @cas16(ptr noundef nonnull %2, i16 noundef -28672, i16 noundef -3805)
  %16 = icmp ne i16 %15, -28672
  %17 = load i16, ptr %2, align 4
  %18 = icmp ne i16 %17, -3805
  %19 = select i1 %16, i1 true, i1 %18
  br i1 %19, label %27, label %20

20:                                               ; preds = %14
  %21 = call i16 @cas16(ptr noundef nonnull %2, i16 noundef -28672, i16 noundef 1)
  %22 = icmp ne i16 %21, -3805
  %23 = load i16, ptr %2, align 4
  %24 = icmp ne i16 %23, -3805
  %25 = select i1 %22, i1 true, i1 %24
  %26 = select i1 %25, i32 4, i32 0
  br label %27

27:                                               ; preds = %20, %14
  %28 = phi i32 [ 3, %14 ], [ %26, %20 ]
  call void @llvm.lifetime.end.p0(ptr nonnull %2) #3
  br label %29

29:                                               ; preds = %8, %0, %27
  %30 = phi i32 [ %28, %27 ], [ 1, %0 ], [ 2, %8 ]
  call void @llvm.lifetime.end.p0(ptr nonnull %1) #3
  ret i32 %30
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #2

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #2

attributes #0 = { mustprogress noinline norecurse nounwind willreturn uwtable "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #1 = { mustprogress norecurse nounwind willreturn uwtable "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #2 = { mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #3 = { nounwind }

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
!16 = !{!14, !14, i64 0}
!17 = !{!18, !18, i64 0}
!18 = !{!"short", !14, i64 0}
