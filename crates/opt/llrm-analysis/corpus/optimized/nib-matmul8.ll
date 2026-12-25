target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [15 x i8] c"\08\00\08\00\08\00matmul: \00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [256 x i8]
  %1 = alloca [256 x i8]
  %2 = alloca [256 x i8]
  br label %3

3:
  %4 = phi i16 [ %7, %3 ], [ -256, %b1 ]
  %5 = getelementptr i8, ptr %2, i16 %4
  %6 = getelementptr i8, ptr %5, i16 256
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %6, i8 0, i16 32, i1 false)
  %7 = add nsw i16 %4, 32
  %exitcond3 = icmp eq i16 %7, 0
  br i1 %exitcond3, label %8, label %3

8:
  br label %9

9:
  %10 = phi i16 [ -256, %8 ], [ %13, %9 ]
  %11 = getelementptr i8, ptr %1, i16 %10
  %12 = getelementptr i8, ptr %11, i16 256
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %12, i8 0, i16 32, i1 false)
  %13 = add nsw i16 %10, 32
  %exitcond4 = icmp eq i16 %13, 0
  br i1 %exitcond4, label %14, label %9

14:
  br label %15

15:
  %16 = phi i16 [ -256, %14 ], [ %19, %15 ]
  %17 = getelementptr i8, ptr %0, i16 %16
  %18 = getelementptr i8, ptr %17, i16 256
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %18, i8 0, i16 32, i1 false)
  %19 = add nsw i16 %16, 32
  %exitcond5 = icmp eq i16 %19, 0
  br i1 %exitcond5, label %20, label %15

20:
  br label %21

21:
  %22 = phi i32 [ 128, %20 ], [ %59, %b33 ]
  %23 = phi i16 [ 0, %20 ], [ %58, %b33 ]
  %24 = phi i16 [ %57, %b33 ], [ 0, %20 ]
  br label %b36

b29:
  %25 = addrspacecast ptr %2 to ptr addrspace(5)
  %26 = addrspacecast ptr %1 to ptr addrspace(5)
  %27 = addrspacecast ptr %0 to ptr addrspace(5)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !27)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !29)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !31)
  br label %28

28:
  %29 = phi ptr addrspace(5) [ %39, %37 ], [ %25, %b29 ]
  %30 = phi i16 [ 0, %b29 ], [ %38, %37 ]
  %31 = shl nuw nsw i16 %30, 5
  %32 = getelementptr inbounds nuw i8, ptr addrspace(5) %27, i16 %31
  br label %33

33:
  %34 = phi ptr addrspace(5) [ %56, %53 ], [ %26, %28 ]
  %35 = phi i16 [ 0, %28 ], [ %55, %53 ]
  %36 = shl nuw nsw i16 %35, 2
  br label %41

37:
  %38 = add nuw nsw i16 %30, 1
  %39 = getelementptr i8, ptr addrspace(5) %29, i16 32
  %exitcond2 = icmp eq i16 %38, 8
  br i1 %exitcond2, label %40, label %28

40:
  br label %75

41:
  %42 = phi ptr addrspace(5) [ %52, %41 ], [ %29, %33 ]
  %43 = phi i16 [ %51, %41 ], [ -256, %33 ]
  %44 = phi i32 [ 0, %33 ], [ %50, %41 ]
  %45 = load i32, ptr addrspace(5) %42, !noalias !32, !alias.scope !33
  %46 = getelementptr i8, ptr addrspace(5) %34, i16 %43
  %47 = getelementptr i8, ptr addrspace(5) %46, i16 256
  %48 = load i32, ptr addrspace(5) %47, !noalias !34, !alias.scope !35
  %49 = tail call i32 @llvm.smul.fix.i32(i32 %45, i32 %48, i32 8)
  %50 = add i32 %49, %44
  %51 = add nsw i16 %43, 32
  %52 = getelementptr i8, ptr addrspace(5) %42, i16 4
  %exitcond = icmp eq i16 %51, 0
  br i1 %exitcond, label %53, label %41

53:
  %54 = getelementptr inbounds nuw i8, ptr addrspace(5) %32, i16 %36
  store i32 %50, ptr addrspace(5) %54, !noalias !36, !alias.scope !37
  %55 = add nuw nsw i16 %35, 1
  %56 = getelementptr i8, ptr addrspace(5) %34, i16 4
  %exitcond1 = icmp eq i16 %55, 8
  br i1 %exitcond1, label %37, label %33

b33:
  %57 = add nuw nsw i16 %24, 1
  %58 = add nuw nsw i16 %23, 32
  %59 = add nuw nsw i32 %22, 192
  %exitcond7 = icmp eq i16 %57, 8
  br i1 %exitcond7, label %b29, label %21

b36:
  %60 = phi i32 [ %71, %b39 ], [ %22, %21 ]
  %61 = phi i16 [ %70, %b39 ], [ %23, %21 ]
  %62 = phi i16 [ %69, %b39 ], [ 8, %21 ]
  %63 = phi i16 [ %68, %b39 ], [ %24, %21 ]
  %64 = add i16 %24, %62
  %65 = getelementptr i8, ptr %2, i16 %61
  store i32 %60, ptr %65, !tbaa !2
  %66 = icmp eq i16 %64, 8
  br i1 %66, label %b39, label %b43

b39:
  %sink = phi i32 [ %74, %b43 ], [ 512, %b36 ]
  %67 = getelementptr i8, ptr %1, i16 %61
  store i32 %sink, ptr %67, !tbaa !2
  %68 = add nuw nsw i16 %63, 1
  %69 = add nsw i16 %62, -1
  %70 = add nuw nsw i16 %61, 4
  %71 = add nuw nsw i32 %60, 64
  %exitcond6 = icmp eq i16 %69, 0
  br i1 %exitcond6, label %b33, label %b36

b43:
  %72 = urem i16 %63, 3
  %73 = shl nuw nsw i16 %72, 7
  %74 = zext nneg i16 %73 to i32
  br label %b39

75:
  %76 = phi ptr [ %0, %40 ], [ %82, %b51 ]
  %77 = phi i32 [ 256, %40 ], [ %81, %b51 ]
  %78 = phi i16 [ %80, %b51 ], [ 0, %40 ]
  %79 = phi i32 [ %90, %b51 ], [ 0, %40 ]
  br label %b53

b47:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PQ4(i32 %90, i8 zeroext 8)
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 0

b51:
  %80 = add nuw nsw i16 %78, 1
  %81 = add nuw nsw i32 %77, 2048
  %82 = getelementptr i8, ptr %76, i16 32
  %exitcond9 = icmp eq i16 %80, 8
  br i1 %exitcond9, label %b47, label %75

b53:
  %83 = phi i32 [ %92, %b53 ], [ %77, %75 ]
  %84 = phi i16 [ %91, %b53 ], [ -32, %75 ]
  %85 = phi i32 [ %79, %75 ], [ %90, %b53 ]
  %86 = getelementptr i8, ptr %76, i16 %84
  %87 = getelementptr i8, ptr %86, i16 32
  %88 = load i32, ptr %87, !tbaa !2
  %89 = tail call i32 @llvm.smul.fix.i32(i32 %88, i32 %83, i32 8)
  %90 = add i32 %89, %85
  %91 = add nsw i16 %84, 4
  %92 = add nuw nsw i32 %83, 256
  %exitcond8 = icmp eq i16 %91, 0
  br i1 %exitcond8, label %b51, label %b53
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare i32 @llvm.smul.fix.i32(i32, i32, i32 immarg) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i32 @llvm.sdiv.fix.i32(i32, i32, i32 immarg) nocallback nofree nosync nounwind willreturn memory(none)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PQ4(i32, i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

!0 = !{!"llrm hir"}
!1 = !{!"place", !5, i64 0}
!2 = !{!1, !1, i64 0}
!3 = !{!"allocation", !5, i64 0}
!4 = !{!3, !3, i64 0}
!5 = !{!"referent", !0, i64 0}
!6 = !{!5, !5, i64 0}
!7 = !{!"absolute", !0, i64 0}
!8 = !{!7, !7, i64 0}
!9 = !{i16 0, i16 16384}
!10 = !{i16 0, i16 16384}
!11 = !{i16 0, i16 16384}
!12 = !{i16 0, i16 16384}
!13 = !{i16 0, i16 16384}
!14 = !{i16 0, i16 16384}
!15 = !{!"branch_weights", i32 1, i32 1048575}
!16 = !{!"branch_weights", i32 1048575, i32 1}
!17 = !{!"branch_weights", i32 -8192, i32 8191}
!18 = !{!"branch_weights", i32 -8192, i32 8191}
!19 = !{!"branch_weights", i32 -8192, i32 8191}
!20 = !{!"branch_weights", i32 -8192, i32 8191}
!21 = !{!"branch_weights", i32 -8192, i32 8191}
!22 = !{!"branch_weights", i32 -8192, i32 8191}
!23 = !{!"branch_weights", i32 -8192, i32 8191}
!24 = !{!"branch_weights", i32 -8192, i32 8191}
!25 = distinct !{!25, !"inlined"}
!26 = distinct !{!26, !25, !"inlined: argument 0"}
!27 = !{!26}
!28 = distinct !{!28, !25, !"inlined: argument 1"}
!29 = !{!28}
!30 = distinct !{!30, !25, !"inlined: argument 2"}
!31 = !{!30}
!32 = !{!28, !30}
!33 = !{!26}
!34 = !{!26, !30}
!35 = !{!28}
!36 = !{!26, !28}
!37 = !{!30}
