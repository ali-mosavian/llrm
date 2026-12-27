target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [15 x i8] c"\08\00\08\00\08\00matmul: \00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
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
  %4 = phi i16 [ %18, %15 ], [ 0, %b1 ]
  %5 = phi i32 [ %17, %15 ], [ 128, %b1 ]
  %6 = phi i16 [ %16, %15 ], [ 0, %b1 ]
  br label %7

7:
  %8 = phi i16 [ %25, %20 ], [ %4, %3 ]
  %9 = phi i32 [ %24, %20 ], [ %5, %3 ]
  %10 = phi i16 [ %23, %20 ], [ 8, %3 ]
  %11 = phi i16 [ %22, %20 ], [ %6, %3 ]
  %12 = add i16 %6, %10
  %13 = getelementptr i8, ptr %2, i16 %8
  store i32 %9, ptr %13, !tbaa !2
  %14 = icmp eq i16 %12, 8
  br i1 %14, label %20, label %26

15:
  %16 = add nuw nsw i16 %6, 1
  %17 = add nuw nsw i32 %5, 192
  %18 = add nuw nsw i16 %4, 32
  %exitcond1 = icmp eq i16 %16, 8
  br i1 %exitcond1, label %19, label %3

19:
  br label %30

20:
  %sink = phi i32 [ %29, %26 ], [ 512, %7 ]
  %21 = getelementptr i8, ptr %1, i16 %8
  store i32 %sink, ptr %21, !tbaa !2
  %22 = add nuw nsw i16 %11, 1
  %23 = add nsw i16 %10, -1
  %24 = add nuw nsw i32 %9, 64
  %25 = add nuw nsw i16 %8, 4
  %exitcond = icmp eq i16 %23, 0
  br i1 %exitcond, label %15, label %7

26:
  %27 = urem i16 %11, 3
  %28 = shl nuw nsw i16 %27, 7
  %29 = zext nneg i16 %28 to i32
  br label %20

30:
  %31 = phi i16 [ 0, %19 ], [ %39, %37 ]
  %32 = phi i16 [ %38, %37 ], [ 0, %19 ]
  %33 = shl nuw nsw i16 %32, 5
  %invariant.gep2 = getelementptr inbounds nuw i8, ptr %0, i16 %33
  br label %34

34:
  %35 = phi ptr [ %56, %54 ], [ %1, %30 ]
  %36 = phi i16 [ 0, %30 ], [ %55, %54 ]
  br label %41

37:
  %38 = add nuw nsw i16 %32, 1
  %39 = add nuw nsw i16 %31, 32
  %exitcond4 = icmp eq i16 %38, 8
  br i1 %exitcond4, label %40, label %30

40:
  br label %57

41:
  %42 = phi i16 [ %53, %41 ], [ %31, %34 ]
  %43 = phi i16 [ %52, %41 ], [ -256, %34 ]
  %44 = phi i32 [ 0, %34 ], [ %51, %41 ]
  %45 = getelementptr i8, ptr %2, i16 %42
  %46 = load i32, ptr %45, !tbaa !2
  %47 = getelementptr i8, ptr %35, i16 %43
  %48 = getelementptr i8, ptr %47, i16 256
  %49 = load i32, ptr %48, !tbaa !2
  %50 = tail call i32 @llvm.smul.fix.i32(i32 %46, i32 %49, i32 8)
  %51 = add i32 %50, %44
  %52 = add nsw i16 %43, 32
  %53 = add nuw nsw i16 %42, 4
  %exitcond2 = icmp eq i16 %52, 0
  br i1 %exitcond2, label %54, label %41

54:
  %gep2 = getelementptr inbounds nuw [4 x i8], ptr %invariant.gep2, i16 %36
  store i32 %51, ptr %gep2, !tbaa !2
  %55 = add nuw nsw i16 %36, 1
  %56 = getelementptr i8, ptr %35, i16 4
  %exitcond3 = icmp eq i16 %55, 8
  br i1 %exitcond3, label %37, label %34

57:
  %58 = phi ptr [ %0, %40 ], [ %76, %73 ]
  %59 = phi i32 [ 256, %40 ], [ %75, %73 ]
  %60 = phi i16 [ %74, %73 ], [ 0, %40 ]
  %61 = phi i32 [ %70, %73 ], [ 0, %40 ]
  br label %62

62:
  %63 = phi i32 [ %72, %62 ], [ %59, %57 ]
  %64 = phi i16 [ %71, %62 ], [ -32, %57 ]
  %65 = phi i32 [ %61, %57 ], [ %70, %62 ]
  %66 = getelementptr i8, ptr %58, i16 %64
  %67 = getelementptr i8, ptr %66, i16 32
  %68 = load i32, ptr %67, !tbaa !2
  %69 = tail call i32 @llvm.smul.fix.i32(i32 %68, i32 %63, i32 8)
  %70 = add i32 %69, %65
  %71 = add nsw i16 %64, 4
  %72 = add nuw nsw i32 %63, 256
  %exitcond5 = icmp eq i16 %71, 0
  br i1 %exitcond5, label %73, label %62

73:
  %74 = add nuw nsw i16 %60, 1
  %75 = add nuw nsw i32 %59, 2048
  %76 = getelementptr i8, ptr %58, i16 32
  %exitcond6 = icmp eq i16 %74, 8
  br i1 %exitcond6, label %77, label %57

77:
  call void @llvm.lifetime.end.p0(i64 256, ptr nonnull %0)
  call void @llvm.lifetime.end.p0(i64 256, ptr nonnull %1)
  call void @llvm.lifetime.end.p0(i64 256, ptr nonnull %2)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PQ4(i32 %70, i8 zeroext 8)
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 0
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare i32 @llvm.sdiv.fix.i32(i32, i32, i32 immarg) nocallback nofree nosync nounwind willreturn memory(none)

declare i32 @llvm.smul.fix.i32(i32, i32, i32 immarg) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PQ4(i32, i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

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
