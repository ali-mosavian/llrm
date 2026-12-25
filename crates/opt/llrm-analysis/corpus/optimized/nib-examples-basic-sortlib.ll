target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$var_abi.qb45.result = internal global [4 x i8] zeroinitializer

define cc 1000 void @SORTSCORES(ptr nocapture nofree readonly "llrm.reads"="0:4" "llrm.writes"="" %0, ptr nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %1) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" memory(readwrite, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  %2 = load ptr addrspace(1), ptr %0
  %3 = load i16, ptr %1
  %4 = icmp ugt i16 %3, 1
  br i1 %4, label %5, label %b4

5:
  br label %6

6:
  %7 = phi i16 [ %17, %b7 ], [ 1, %5 ]
  %8 = shl i16 %7, 1
  %9 = getelementptr inbounds i8, ptr addrspace(1) %2, i16 %8
  %10 = load i16, ptr addrspace(1) %9
  br label %b8

b4:
  ret void

b6:
  %11 = shl i16 %18, 1
  %12 = getelementptr inbounds i8, ptr addrspace(1) %2, i16 %11
  store i16 %22, ptr addrspace(1) %12
  %13 = icmp eq i16 %19, 0
  br i1 %13, label %b7, label %b8

b7:
  %14 = phi i16 [ %18, %b8 ], [ 0, %b6 ]
  %15 = shl i16 %14, 1
  %16 = getelementptr inbounds i8, ptr addrspace(1) %2, i16 %15
  store i16 %10, ptr addrspace(1) %16
  %17 = add nuw i16 %7, 1
  %exitcond = icmp eq i16 %17, %3
  br i1 %exitcond, label %b4, label %6

b8:
  %18 = phi i16 [ %19, %b6 ], [ %7, %6 ]
  %19 = add i16 %18, -1
  %20 = shl i16 %19, 1
  %21 = getelementptr inbounds i8, ptr addrspace(1) %2, i16 %20
  %22 = load i16, ptr addrspace(1) %21
  %23 = icmp slt i16 %22, %10
  br i1 %23, label %b6, label %b7
}

define cc 1000 void @UPPER(ptr nocapture nofree readonly "llrm.reads"="0:4" "llrm.writes"="" %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" memory(readwrite, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  %1 = getelementptr i8, ptr %0, i16 2
  %2 = load ptr, ptr %1
  %3 = load i16, ptr %0
  %4 = icmp eq i16 %3, 0
  br i1 %4, label %b4, label %5

5:
  %6 = sub i16 0, %3
  %7 = getelementptr i8, ptr %2, i16 %3
  br label %b3

b3:
  %8 = phi i16 [ %6, %5 ], [ %math, %b7 ]
  %9 = getelementptr i8, ptr %7, i16 %8
  %10 = load i8, ptr %9
  %11 = add i8 %10, -97
  %12 = icmp ult i8 %11, 26
  br i1 %12, label %b5, label %b7

b4:
  ret void

b5:
  %13 = add nsw i8 %10, -32
  store i8 %13, ptr %9
  br label %b7

b7:
  %14 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %8, i16 1)
  %math = extractvalue { i16, i1 } %14, 0
  %ov = extractvalue { i16, i1 } %14, 1
  br i1 %ov, label %b4, label %b3
}

define cc 1000 ptr @AVERAGE(ptr nocapture nofree readonly "llrm.reads"="0:4" "llrm.writes"="" %0, ptr nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %1, ptr returned nofree writeonly %2) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %3 = alloca double
  %4 = alloca i16
  %5 = alloca i16
  %6 = load ptr addrspace(1), ptr %0
  store i16 0, ptr %5, !tbaa !2
  %7 = load i16, ptr %1
  store i16 %7, ptr %4, !tbaa !2
  %8 = icmp eq i16 %7, 0
  br i1 %8, label %b4, label %9

9:
  br label %b3

b3:
  %10 = phi ptr addrspace(1) [ %6, %9 ], [ %16, %b3 ]
  %11 = phi i16 [ %7, %9 ], [ %15, %b3 ]
  %12 = phi i16 [ %14, %b3 ], [ 0, %9 ]
  %13 = load i16, ptr addrspace(1) %10
  %14 = add i16 %13, %12
  %15 = add i16 %11, -1
  %16 = getelementptr i8, ptr addrspace(1) %10, i16 2
  %exitcond = icmp eq i16 %15, 0
  br i1 %exitcond, label %17, label %b3

17:
  store i16 %14, ptr %5, align 2, !tbaa !2
  br label %b4

b4:
  %18 = call cc 1000 addrspace(1) ptr @MEAN(ptr nonnull %5, ptr nonnull %4, ptr nonnull %3)
  %19 = load double, ptr %18
  store double %19, ptr %2
  ret ptr %2
}

define cc 1000 i16 @ROWTOTAL(ptr nocapture nofree readonly "llrm.reads"="0:4,14:16,18:20" "llrm.writes"="" %0, ptr nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %1) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" memory(read, inaccessiblemem: none) nounwind nofree nosync norecurse {
b1:
  %2 = load ptr addrspace(1), ptr %0
  %3 = getelementptr i8, ptr %0, i16 14
  %4 = load i16, ptr %3
  %5 = getelementptr i8, ptr %0, i16 18
  %6 = load i16, ptr %5
  %7 = icmp eq i16 %4, 0
  br i1 %7, label %b4, label %8

8:
  %9 = load i16, ptr %1
  %10 = shl i16 %9, 1
  %11 = getelementptr i8, ptr addrspace(1) %2, i16 %10
  %12 = shl i16 %6, 1
  br label %b3

b3:
  %13 = phi ptr addrspace(1) [ %19, %b3 ], [ %11, %8 ]
  %14 = phi i16 [ %18, %b3 ], [ %4, %8 ]
  %15 = phi i16 [ 0, %8 ], [ %17, %b3 ]
  %16 = load i16, ptr addrspace(1) %13
  %17 = add i16 %16, %15
  %18 = add i16 %14, -1
  %19 = getelementptr i8, ptr addrspace(1) %13, i16 %12
  %exitcond = icmp eq i16 %18, 0
  br i1 %exitcond, label %b4, label %b3

b4:
  %20 = phi i16 [ 0, %b1 ], [ %17, %b3 ]
  ret i16 %20
}

define cc 1000 ptr @INITIALS(ptr nocapture nofree readonly "llrm.reads"="0:4" "llrm.writes"="" %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %1 = alloca [2 x i8]
  %2 = getelementptr i8, ptr %0, i16 2
  %3 = load ptr, ptr %2
  %4 = load i16, ptr %0
  call void @llvm.memset.p0.i16(ptr nonnull align 1 %1, i8 63, i16 2, i1 false)
  %5 = icmp eq i16 %4, 0
  br i1 %5, label %b9, label %6

6:
  %7 = sub i16 0, %4
  %8 = getelementptr i8, ptr %3, i16 %4
  br label %b7

b7:
  %9 = phi i16 [ %7, %6 ], [ %math, %b12 ]
  %10 = phi i8 [ %23, %b12 ], [ 1, %6 ]
  %11 = phi i16 [ %22, %b12 ], [ 0, %6 ]
  %12 = getelementptr i8, ptr %8, i16 %9
  %13 = load i8, ptr %12
  %14 = icmp eq i8 %13, 32
  br i1 %14, label %b12, label %b11

b9:
  %15 = addrspacecast ptr %1 to ptr addrspace(1)
  store i16 2, ptr @$var_abi.qb45.result, !tbaa !2
  %16 = ptrtoint ptr addrspace(1) %15 to i32
  %17 = trunc i32 %16 to i16
  %18 = inttoptr i16 %17 to ptr
  store ptr %18, ptr getelementptr inbounds nuw (i8, ptr @$var_abi.qb45.result, i16 2), !tbaa !2
  %19 = call cc 1000 addrspace(1) ptr @B$SCPY(ptr @$var_abi.qb45.result)
  ret ptr %19

b11:
  %20 = icmp ne i8 %10, 0
  %21 = icmp ult i16 %11, 2
  %or.cond = select i1 %20, i1 %21, i1 false
  br i1 %or.cond, label %b13, label %b12

b12:
  %22 = phi i16 [ %11, %b7 ], [ %26, %b13 ], [ %11, %b11 ]
  %23 = phi i8 [ 1, %b7 ], [ 0, %b11 ], [ 0, %b13 ]
  %24 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %9, i16 1)
  %math = extractvalue { i16, i1 } %24, 0
  %ov = extractvalue { i16, i1 } %24, 1
  br i1 %ov, label %b9, label %b7

b13:
  %25 = getelementptr inbounds nuw i8, ptr %1, i16 %11
  store i8 %13, ptr %25, !tbaa !2
  %26 = add nuw nsw i16 %11, 1
  br label %b12
}

declare cc 1000 ptr @B$SCPY(ptr) addrspace(1)

declare cc 1000 ptr @MEAN(ptr, ptr, ptr) addrspace(1)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare { i16, i1 } @llvm.uadd.with.overflow.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

!0 = !{!"llrm hir"}
!1 = !{!"place", !5, i64 0}
!2 = !{!1, !1, i64 0}
!3 = !{!"allocation", !5, i64 0}
!4 = !{!3, !3, i64 0}
!5 = !{!"referent", !0, i64 0}
!6 = !{!5, !5, i64 0}
!7 = !{!"absolute", !0, i64 0}
!8 = !{!7, !7, i64 0}
!9 = !{i8 0, i8 2}
!10 = !{i8 0, i8 2}
!11 = !{!"branch_weights", i32 1, i32 1048575}
!12 = !{!"branch_weights", i32 1048575, i32 1}
