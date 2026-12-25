target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(none) nounwind nofree nosync norecurse {
b1:
  %0 = alloca [20 x i8]
  store i16 0, ptr %0, !tbaa !2
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 2
  store i32 1, ptr %1, !tbaa !2
  %2 = getelementptr inbounds nuw i8, ptr %0, i16 6
  store i32 2, ptr %2, !tbaa !2
  %3 = getelementptr inbounds nuw i8, ptr %0, i16 10
  store i16 0, ptr %3, !tbaa !2
  %4 = getelementptr inbounds nuw i8, ptr %0, i16 12
  store i32 2, ptr %4, !tbaa !2
  %5 = getelementptr inbounds nuw i8, ptr %0, i16 16
  store i32 3, ptr %5, !tbaa !2
  tail call void @llvm.experimental.noalias.scope.decl(metadata !13)
  br label %6

6:
  %7 = phi i16 [ 0, %b1 ], [ 1, %6 ]
  %8 = phi i32 [ 0, %b1 ], [ %14, %6 ]
  %9 = mul nuw nsw i16 %7, 10
  %10 = getelementptr i8, ptr %0, i16 %9
  %11 = getelementptr i8, ptr %10, i16 2
  %12 = addrspacecast ptr %11 to ptr addrspace(5)
  %13 = load i32, ptr addrspace(5) %12, !alias.scope !14
  %14 = add i32 %13, %8
  %15 = icmp eq i16 %7, 0
  br i1 %15, label %6, label %16

16:
  %17 = trunc i32 %14 to i16
  ret i16 %17
}

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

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
!11 = distinct !{!11, !"inlined"}
!12 = distinct !{!12, !11, !"inlined: argument 0"}
!13 = !{!12}
!14 = !{!12}
