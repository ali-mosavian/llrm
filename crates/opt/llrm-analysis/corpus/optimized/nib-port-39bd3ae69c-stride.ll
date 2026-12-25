target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  %0 = alloca [50 x i8]
  tail call void @llvm.experimental.noalias.scope.decl(metadata !23)
  call void @llvm.lifetime.start.p0(i64 50, ptr nonnull %0)
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 2
  store i32 1, ptr %1, !tbaa !2, !noalias !24
  %2 = getelementptr inbounds nuw i8, ptr %0, i16 6
  store i32 2, ptr %2, !tbaa !2, !noalias !24
  %3 = getelementptr inbounds nuw i8, ptr %0, i16 10
  store i16 0, ptr %3, !tbaa !2, !noalias !24
  %4 = getelementptr inbounds nuw i8, ptr %0, i16 12
  store i32 2, ptr %4, !tbaa !2, !noalias !24
  %5 = getelementptr inbounds nuw i8, ptr %0, i16 16
  store i32 3, ptr %5, !tbaa !2, !noalias !24
  %6 = getelementptr inbounds nuw i8, ptr %0, i16 20
  store i16 0, ptr %6, !tbaa !2, !noalias !24
  %7 = getelementptr inbounds nuw i8, ptr %0, i16 22
  store i32 3, ptr %7, !tbaa !2, !noalias !24
  %8 = getelementptr inbounds nuw i8, ptr %0, i16 26
  store i32 4, ptr %8, !tbaa !2, !noalias !24
  %9 = getelementptr inbounds nuw i8, ptr %0, i16 30
  store i16 0, ptr %9, !tbaa !2, !noalias !24
  %10 = getelementptr inbounds nuw i8, ptr %0, i16 32
  store i32 4, ptr %10, !tbaa !2, !noalias !24
  %11 = getelementptr inbounds nuw i8, ptr %0, i16 36
  store i32 5, ptr %11, !tbaa !2, !noalias !24
  %12 = getelementptr inbounds nuw i8, ptr %0, i16 40
  store i16 0, ptr %12, !tbaa !2, !noalias !24
  %13 = getelementptr inbounds nuw i8, ptr %0, i16 42
  store i32 5, ptr %13, !tbaa !2, !noalias !24
  %14 = getelementptr inbounds nuw i8, ptr %0, i16 46
  store i32 6, ptr %14, !tbaa !2, !noalias !24
  br label %15

15:
  %16 = phi i16 [ %24, %15 ], [ -50, %b1 ]
  %17 = getelementptr i8, ptr %0, i16 %16
  %18 = getelementptr i8, ptr %17, i16 52
  %19 = load i32, ptr %18, !tbaa !2, !noalias !24
  %20 = getelementptr i8, ptr %0, i16 %16
  %21 = getelementptr i8, ptr %20, i16 56
  %22 = load i32, ptr %21, !tbaa !2, !noalias !24
  %23 = add i32 %22, %19
  store i32 %23, ptr %18, !tbaa !2, !noalias !24
  %24 = add nsw i16 %16, 10
  %exitcond = icmp eq i16 %24, 0
  br i1 %exitcond, label %25, label %15

25:
  call void @llvm.lifetime.end.p0(i64 50, ptr nonnull %0)
  ret i16 0
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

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
!9 = !{i16 0, i16 16384}
!10 = !{i16 0, i16 16384}
!11 = !{i16 0, i16 16384}
!12 = !{i16 0, i16 16384}
!13 = !{i16 0, i16 16384}
!14 = !{i16 0, i16 16384}
!15 = !{i16 0, i16 16384}
!16 = !{i16 0, i16 16384}
!17 = !{i16 0, i16 16384}
!18 = !{i16 0, i16 16384}
!19 = !{!"branch_weights", i32 1, i32 1048575}
!20 = !{!"branch_weights", i32 1048575, i32 1}
!21 = distinct !{!21, !"inlined"}
!22 = distinct !{!22, !21, !"inlined: argument 0"}
!23 = !{!22}
!24 = !{!22}
