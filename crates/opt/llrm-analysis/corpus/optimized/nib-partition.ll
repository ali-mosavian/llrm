target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(inaccessiblemem: readwrite) llrm-end-biased {
b1:
  %0 = alloca [16 x i8]
  store i32 196613, ptr %0
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store i32 65544, ptr %1
  %2 = getelementptr inbounds nuw i8, ptr %0, i16 8
  store i32 131081, ptr %2
  %3 = getelementptr inbounds nuw i8, ptr %0, i16 12
  store i32 262151, ptr %3
  %4 = addrspacecast ptr %0 to ptr addrspace(5)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !19)
  %5 = getelementptr i8, ptr addrspace(5) %4, i16 0
  br label %13

6:
  tail call cc 1005 addrspace(1) void @N$EBND(), !noalias !20
  unreachable

7:
  %8 = icmp ult i16 %16, 8
  br i1 %8, label %21, label %6, !prof !16

9:
  %10 = phi ptr addrspace(5) [ %26, %21 ], [ %15, %13 ]
  %11 = phi i16 [ %25, %21 ], [ %16, %13 ]
  %12 = add nsw i16 %14, 2
  %exitcond = icmp eq i16 %12, 0
  br i1 %exitcond, label %27, label %13

13:
  %14 = phi i16 [ %12, %9 ], [ -14, %b1 ]
  %15 = phi ptr addrspace(5) [ %5, %b1 ], [ %10, %9 ]
  %16 = phi i16 [ 0, %b1 ], [ %11, %9 ]
  %17 = getelementptr i8, ptr addrspace(5) %4, i16 %14
  %18 = getelementptr i8, ptr addrspace(5) %17, i16 14
  %19 = load i16, ptr addrspace(5) %18, !alias.scope !20
  %20 = icmp slt i16 %19, 4
  br i1 %20, label %7, label %9

21:
  %22 = load i16, ptr addrspace(5) %15, !alias.scope !20
  store i16 %19, ptr addrspace(5) %15, !alias.scope !20
  %23 = getelementptr i8, ptr addrspace(5) %4, i16 %14
  %24 = getelementptr i8, ptr addrspace(5) %23, i16 14
  store i16 %22, ptr addrspace(5) %24, !alias.scope !20
  %25 = add nuw nsw i16 %16, 1
  %26 = getelementptr i8, ptr addrspace(5) %15, i16 2
  br label %9

27:
  ret i16 %11
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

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
!9 = !{i16 0, i16 -32768}
!10 = !{i16 0, i16 -32768}
!11 = !{i16 0, i16 -32768}
!12 = !{i16 0, i16 -32768}
!13 = !{i16 0, i16 -32768}
!14 = !{i16 0, i16 -32768}
!15 = !{!"branch_weights", i32 1, i32 1048575}
!16 = !{!"branch_weights", i32 1048575, i32 1}
!17 = distinct !{!17, !"inlined"}
!18 = distinct !{!18, !17, !"inlined: argument 0"}
!19 = !{!18}
!20 = !{!18}
