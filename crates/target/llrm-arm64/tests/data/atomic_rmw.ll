; ModuleID = 'rmw.c'
source_filename = "rmw.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

@__const.main.tests = private unnamed_addr constant [14 x ptr] [ptr @t_nand32, ptr @t_nand8, ptr @t_nand16, ptr @t_nand64, ptr @max_neg, ptr @max_keep, ptr @umax_big, ptr @min_neg, ptr @umin_small, ptr @max8, ptr @umin8, ptr @min16, ptr @max64, ptr @umax64], align 8
@t_nand32.cell = internal global i32 0, align 4
@t_nand8.cell = internal global i8 0, align 4
@t_nand16.cell = internal global i16 0, align 4
@t_nand64.cell = internal global i64 0, align 8
@max_neg.cell = internal global i32 0, align 4
@max_keep.cell = internal global i32 0, align 4
@umax_big.cell = internal global i32 0, align 4
@min_neg.cell = internal global i32 0, align 4
@umin_small.cell = internal global i32 0, align 4
@max8.cell = internal global i8 0, align 4
@umin8.cell = internal global i8 0, align 4
@min16.cell = internal global i16 0, align 4
@max64.cell = internal global i64 0, align 8
@umax64.cell = internal global i64 0, align 8

; Function Attrs: nounwind uwtable
define dso_local range(i32 -2147483647, 15) i32 @main() local_unnamed_addr #0 {
  br label %1

1:                                                ; preds = %0, %10
  %2 = phi i64 [ 0, %0 ], [ %11, %10 ]
  %3 = getelementptr inbounds nuw [8 x i8], ptr @__const.main.tests, i64 %2
  %4 = load ptr, ptr %3, align 8, !tbaa !16
  %5 = tail call i32 %4() #2
  %6 = icmp eq i32 %5, 0
  br i1 %6, label %7, label %10

7:                                                ; preds = %1
  %8 = trunc nuw nsw i64 %2 to i32
  %9 = add nuw nsw i32 %8, 1
  br label %13

10:                                               ; preds = %1
  %11 = add nuw nsw i64 %2, 1
  %12 = icmp eq i64 %11, 14
  br i1 %12, label %13, label %1, !llvm.loop !18

13:                                               ; preds = %10, %7
  %14 = phi i32 [ %9, %7 ], [ 0, %10 ]
  ret i32 %14
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define internal range(i32 0, 2) i32 @t_nand32() #1 {
  store i32 16711935, ptr @t_nand32.cell, align 4, !tbaa !21
  %1 = atomicrmw nand ptr @t_nand32.cell, i32 267390960 seq_cst, align 4
  %2 = icmp eq i32 %1, 16711935
  %3 = load i32, ptr @t_nand32.cell, align 4
  %4 = icmp eq i32 %3, -15728881
  %5 = select i1 %2, i1 %4, i1 false
  %6 = zext i1 %5 to i32
  ret i32 %6
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define internal range(i32 0, 2) i32 @t_nand8() #1 {
  store i8 -16, ptr @t_nand8.cell, align 4, !tbaa !22
  %1 = atomicrmw nand ptr @t_nand8.cell, i8 60 seq_cst, align 1
  %2 = icmp eq i8 %1, -16
  %3 = load i8, ptr @t_nand8.cell, align 4
  %4 = icmp eq i8 %3, -49
  %5 = select i1 %2, i1 %4, i1 false
  %6 = zext i1 %5 to i32
  ret i32 %6
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define internal range(i32 0, 2) i32 @t_nand16() #1 {
  store i16 4660, ptr @t_nand16.cell, align 4, !tbaa !23
  %1 = atomicrmw nand ptr @t_nand16.cell, i16 4080 seq_cst, align 2
  %2 = icmp eq i16 %1, 4660
  %3 = load i16, ptr @t_nand16.cell, align 4
  %4 = icmp eq i16 %3, -561
  %5 = select i1 %2, i1 %4, i1 false
  %6 = zext i1 %5 to i32
  ret i32 %6
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define internal range(i32 0, 2) i32 @t_nand64() #1 {
  store i64 71777214294589695, ptr @t_nand64.cell, align 8, !tbaa !25
  %1 = atomicrmw nand ptr @t_nand64.cell, i64 1148435428713435120 seq_cst, align 8
  %2 = icmp eq i64 %1, 71777214294589695
  %3 = load i64, ptr @t_nand64.cell, align 8
  %4 = icmp eq i64 %3, -67555025218437361
  %5 = select i1 %2, i1 %4, i1 false
  %6 = zext i1 %5 to i32
  ret i32 %6
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define internal range(i32 0, 2) i32 @max_neg() #1 {
  store i32 -5, ptr @max_neg.cell, align 4, !tbaa !21
  %1 = atomicrmw max ptr @max_neg.cell, i32 3 seq_cst, align 4
  %2 = icmp eq i32 %1, -5
  %3 = load i32, ptr @max_neg.cell, align 4
  %4 = icmp eq i32 %3, 3
  %5 = select i1 %2, i1 %4, i1 false
  %6 = zext i1 %5 to i32
  ret i32 %6
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define internal range(i32 0, 2) i32 @max_keep() #1 {
  store i32 7, ptr @max_keep.cell, align 4, !tbaa !21
  %1 = atomicrmw max ptr @max_keep.cell, i32 -3 seq_cst, align 4
  %2 = icmp eq i32 %1, 7
  %3 = load i32, ptr @max_keep.cell, align 4
  %4 = icmp eq i32 %3, 7
  %5 = select i1 %2, i1 %4, i1 false
  %6 = zext i1 %5 to i32
  ret i32 %6
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define internal range(i32 0, 2) i32 @umax_big() #1 {
  store i32 5, ptr @umax_big.cell, align 4, !tbaa !21
  %1 = atomicrmw umax ptr @umax_big.cell, i32 -2147483648 seq_cst, align 4
  %2 = icmp eq i32 %1, 5
  %3 = load i32, ptr @umax_big.cell, align 4
  %4 = icmp eq i32 %3, -2147483648
  %5 = select i1 %2, i1 %4, i1 false
  %6 = zext i1 %5 to i32
  ret i32 %6
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define internal range(i32 0, 2) i32 @min_neg() #1 {
  store i32 4, ptr @min_neg.cell, align 4, !tbaa !21
  %1 = atomicrmw min ptr @min_neg.cell, i32 -9 seq_cst, align 4
  %2 = icmp eq i32 %1, 4
  %3 = load i32, ptr @min_neg.cell, align 4
  %4 = icmp eq i32 %3, -9
  %5 = select i1 %2, i1 %4, i1 false
  %6 = zext i1 %5 to i32
  ret i32 %6
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define internal range(i32 0, 2) i32 @umin_small() #1 {
  store i32 -2147483648, ptr @umin_small.cell, align 4, !tbaa !21
  %1 = atomicrmw umin ptr @umin_small.cell, i32 5 seq_cst, align 4
  %2 = icmp eq i32 %1, -2147483648
  %3 = load i32, ptr @umin_small.cell, align 4
  %4 = icmp eq i32 %3, 5
  %5 = select i1 %2, i1 %4, i1 false
  %6 = zext i1 %5 to i32
  ret i32 %6
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define internal range(i32 0, 2) i32 @max8() #1 {
  store i8 -1, ptr @max8.cell, align 4, !tbaa !22
  %1 = atomicrmw max ptr @max8.cell, i8 1 seq_cst, align 1
  %2 = icmp eq i8 %1, -1
  %3 = load i8, ptr @max8.cell, align 4
  %4 = icmp eq i8 %3, 1
  %5 = select i1 %2, i1 %4, i1 false
  %6 = zext i1 %5 to i32
  ret i32 %6
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define internal range(i32 0, 2) i32 @umin8() #1 {
  store i8 -56, ptr @umin8.cell, align 4, !tbaa !22
  %1 = atomicrmw umin ptr @umin8.cell, i8 100 seq_cst, align 1
  %2 = icmp eq i8 %1, -56
  %3 = load i8, ptr @umin8.cell, align 4
  %4 = icmp eq i8 %3, 100
  %5 = select i1 %2, i1 %4, i1 false
  %6 = zext i1 %5 to i32
  ret i32 %6
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define internal range(i32 0, 2) i32 @min16() #1 {
  store i16 100, ptr @min16.cell, align 4, !tbaa !23
  %1 = atomicrmw min ptr @min16.cell, i16 -300 seq_cst, align 2
  %2 = icmp eq i16 %1, 100
  %3 = load i16, ptr @min16.cell, align 4
  %4 = icmp eq i16 %3, -300
  %5 = select i1 %2, i1 %4, i1 false
  %6 = zext i1 %5 to i32
  ret i32 %6
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define internal range(i32 0, 2) i32 @max64() #1 {
  store i64 -1099511627776, ptr @max64.cell, align 8, !tbaa !25
  %1 = atomicrmw max ptr @max64.cell, i64 5 seq_cst, align 8
  %2 = icmp eq i64 %1, -1099511627776
  %3 = load i64, ptr @max64.cell, align 8
  %4 = icmp eq i64 %3, 5
  %5 = select i1 %2, i1 %4, i1 false
  %6 = zext i1 %5 to i32
  ret i32 %6
}

; Function Attrs: mustprogress noinline norecurse nounwind willreturn uwtable
define internal range(i32 0, 2) i32 @umax64() #1 {
  store i64 5, ptr @umax64.cell, align 8, !tbaa !25
  %1 = atomicrmw xchg ptr @umax64.cell, i64 -1 seq_cst, align 8
  %2 = icmp eq i64 %1, 5
  %3 = load i64, ptr @umax64.cell, align 8
  %4 = icmp eq i64 %3, -1
  %5 = select i1 %2, i1 %4, i1 false
  %6 = zext i1 %5 to i32
  ret i32 %6
}

attributes #0 = { nounwind uwtable "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #1 = { mustprogress noinline norecurse nounwind willreturn uwtable "frame-pointer"="non-leaf-no-reserve" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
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
!18 = distinct !{!18, !19, !20}
!19 = !{!"llvm.loop.mustprogress"}
!20 = !{!"llvm.loop.unroll.disable"}
!21 = !{!13, !13, i64 0}
!22 = !{!14, !14, i64 0}
!23 = !{!24, !24, i64 0}
!24 = !{!"short", !14, i64 0}
!25 = !{!26, !26, i64 0}
!26 = !{!"long", !14, i64 0}
