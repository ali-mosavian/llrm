target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [15 x i8] c"\08\00\08\00\08\00matmul: \00"
@$str2 = internal constant [19 x i8] c"\08\00\0C\00\0C\00matmul: bad \00"

define cc 1005 range(i16 0, 2) i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [256 x i8]
  %1 = alloca [256 x i8]
  %2 = alloca [256 x i8]
  call void @llvm.lifetime.start.p0(i64 256, ptr nonnull %2)
  call void @llvm.lifetime.start.p0(i64 256, ptr nonnull %1)
  call void @llvm.lifetime.start.p0(i64 256, ptr nonnull %0)
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %2, i8 0, i16 256, i1 false)
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %1, i8 0, i16 256, i1 false)
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %0, i8 0, i16 256, i1 false)
  br label %3

3:
  %4 = phi i16 [ %22, %18 ], [ 0, %b1 ]
  %5 = phi i32 [ %21, %18 ], [ 2, %b1 ]
  %6 = phi i32 [ %20, %18 ], [ 0, %b1 ]
  %7 = phi i32 [ %19, %18 ], [ 0, %b1 ]
  br label %8

8:
  %9 = phi i16 [ %28, %24 ], [ %4, %3 ]
  %10 = phi i32 [ %math, %24 ], [ -8, %3 ]
  %11 = phi i32 [ %26, %24 ], [ %7, %3 ]
  %12 = urem i32 %11, 3
  %13 = add i32 %6, %10
  %14 = add i32 %5, %10
  %15 = add i32 %14, 8
  %16 = getelementptr i8, ptr %2, i16 %9
  store i32 %15, ptr %16, !tbaa !2
  %17 = icmp eq i32 %13, -8
  br i1 %17, label %24, label %29

18:
  %19 = add nuw nsw i32 %7, 1
  %20 = add nsw i32 %6, -1
  %21 = add nuw nsw i32 %5, 3
  %22 = add nuw nsw i16 %4, 32
  %exitcond1 = icmp eq i32 %19, 8
  br i1 %exitcond1, label %23, label %3

23:
  br label %30

24:
  %sink = phi i32 [ %12, %29 ], [ 2, %8 ]
  %25 = getelementptr i8, ptr %1, i16 %9
  store i32 %sink, ptr %25, !tbaa !2
  %26 = add nuw nsw i32 %11, 1
  %27 = call { i32, i1 } @llvm.uadd.with.overflow.i32(i32 %10, i32 1)
  %math = extractvalue { i32, i1 } %27, 0
  %ov = extractvalue { i32, i1 } %27, 1
  %28 = add nuw nsw i16 %9, 4
  br i1 %ov, label %18, label %8

29:
  br label %24

30:
  %31 = phi i16 [ 0, %23 ], [ %39, %37 ]
  %32 = phi i32 [ %38, %37 ], [ 0, %23 ]
  %33 = shl nuw nsw i32 %32, 3
  br label %34

34:
  %35 = phi i16 [ %60, %55 ], [ 0, %30 ]
  %36 = phi i32 [ 0, %30 ], [ %59, %55 ]
  br label %41

37:
  %38 = add nuw nsw i32 %32, 1
  %39 = add nuw nsw i16 %31, 32
  %exitcond4 = icmp eq i32 %38, 8
  br i1 %exitcond4, label %40, label %30

40:
  br label %61

41:
  %42 = phi i16 [ %54, %41 ], [ %31, %34 ]
  %43 = phi i16 [ %53, %41 ], [ %35, %34 ]
  %44 = phi i32 [ %52, %41 ], [ 8, %34 ]
  %45 = phi i32 [ 0, %34 ], [ %51, %41 ]
  %46 = getelementptr i8, ptr %2, i16 %42
  %47 = load i32, ptr %46, !tbaa !2
  %48 = getelementptr i8, ptr %1, i16 %43
  %49 = load i32, ptr %48, !tbaa !2
  %50 = mul i32 %49, %47
  %51 = add i32 %50, %45
  %52 = add nsw i32 %44, -1
  %53 = add nuw nsw i16 %43, 32
  %54 = add nuw nsw i16 %42, 4
  %exitcond2 = icmp eq i32 %52, 0
  br i1 %exitcond2, label %55, label %41

55:
  %56 = add nuw nsw i32 %36, %33
  %57 = trunc nuw nsw i32 %56 to i16
  %58 = getelementptr inbounds nuw [4 x i8], ptr %0, i16 %57
  store i32 %51, ptr %58, !tbaa !2
  %59 = add nuw nsw i32 %36, 1
  %60 = add nuw nsw i16 %35, 4
  %exitcond3 = icmp eq i32 %59, 8
  br i1 %exitcond3, label %37, label %34

61:
  %62 = phi i16 [ 0, %40 ], [ %81, %78 ]
  %63 = phi i32 [ 1, %40 ], [ %80, %78 ]
  %64 = phi i32 [ %79, %78 ], [ 0, %40 ]
  %65 = phi i32 [ %75, %78 ], [ 0, %40 ]
  br label %66

66:
  %67 = phi i16 [ %77, %66 ], [ %62, %61 ]
  %68 = phi i32 [ %math1, %66 ], [ -8, %61 ]
  %69 = phi i32 [ %65, %61 ], [ %75, %66 ]
  %70 = getelementptr i8, ptr %0, i16 %67
  %71 = load i32, ptr %70, !tbaa !2
  %72 = add i32 %63, %68
  %73 = add i32 %72, 8
  %74 = mul i32 %71, %73
  %75 = add i32 %74, %69
  %76 = call { i32, i1 } @llvm.uadd.with.overflow.i32(i32 %68, i32 1)
  %math1 = extractvalue { i32, i1 } %76, 0
  %ov1 = extractvalue { i32, i1 } %76, 1
  %77 = add nuw nsw i16 %67, 4
  br i1 %ov1, label %78, label %66

78:
  %79 = add nuw nsw i32 %64, 1
  %80 = add nuw nsw i32 %63, 8
  %81 = add nuw nsw i16 %62, 32
  %exitcond6 = icmp eq i32 %79, 8
  br i1 %exitcond6, label %82, label %61

82:
  call void @llvm.lifetime.end.p0(i64 256, ptr nonnull %0)
  call void @llvm.lifetime.end.p0(i64 256, ptr nonnull %1)
  call void @llvm.lifetime.end.p0(i64 256, ptr nonnull %2)
  %83 = icmp ne i32 %75, 372432
  %84 = select i1 %83, ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6), ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6)
  %85 = zext i1 %83 to i16
  tail call cc 1005 addrspace(1) void @N$PS(ptr %84)
  tail call cc 1005 addrspace(1) void @N$PI4(i32 %75)
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 %85
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PI4(i32) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare { i32, i1 } @llvm.uadd.with.overflow.i32(i32, i32) nocallback nofree nosync nounwind speculatable willreturn memory(none)

!0 = !{!"llrm hir"}
!1 = !{!"place", !5, i64 0}
!2 = !{!1, !1, i64 0}
!3 = !{!"allocation", !5, i64 0}
!4 = !{!3, !3, i64 0}
!5 = !{!"referent", !0, i64 0}
!6 = !{!5, !5, i64 0}
!7 = !{!"absolute", !0, i64 0}
!8 = !{!7, !7, i64 0}
!9 = !{!"branch_weights", i32 1, i32 1048575}
!10 = !{!"branch_weights", i32 1048575, i32 1}
