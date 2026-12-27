target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(none) nounwind nofree nosync norecurse {
b1:
  %0 = alloca [8 x i8]
  store i32 131073, ptr %0
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store i32 262147, ptr %1
  tail call void @llvm.experimental.noalias.scope.decl(metadata !13)
  br label %2

2:
  %3 = phi i16 [ 0, %b1 ], [ 1, %2 ]
  %4 = phi i16 [ 0, %b1 ], [ %10, %2 ]
  %5 = shl nuw nsw i16 %3, 1
  %6 = getelementptr inbounds i8, ptr %0, i16 %5
  %7 = getelementptr inbounds i8, ptr %6, i16 2
  %8 = addrspacecast ptr %7 to ptr addrspace(5)
  %9 = load i16, ptr addrspace(5) %8, !alias.scope !14
  %10 = add i16 %9, %4
  %11 = icmp eq i16 %3, 0
  br i1 %11, label %2, label %12

12:
  ret i16 %10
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
