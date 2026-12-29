target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(inaccessiblemem: readwrite) llrm-end-biased {
b1:
  %0 = alloca [256 x i8]
  %1 = alloca [8 x i8]
  store i32 131073, ptr %1
  %2 = getelementptr inbounds nuw i8, ptr %1, i16 4
  store i32 262147, ptr %2
  tail call void @llvm.experimental.noalias.scope.decl(metadata !14)
  call void @llvm.lifetime.start.p0(i64 256, ptr nonnull %0)
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %0, i8 0, i16 256, i1 false), !noalias !15
  br label %6

3:
  %4 = icmp ult i16 %13, 64
  br i1 %4, label %15, label %5, !prof !11

5:
  tail call cc 1005 addrspace(1) void @N$EBND(), !noalias !15
  unreachable

6:
  %7 = phi i16 [ %14, %6 ], [ -8, %b1 ]
  %8 = phi i16 [ %13, %6 ], [ 0, %b1 ]
  %9 = getelementptr i8, ptr %1, i16 %7
  %10 = getelementptr i8, ptr %9, i16 8
  %11 = addrspacecast ptr %10 to ptr addrspace(5)
  %12 = load i16, ptr addrspace(5) %11, !alias.scope !15
  %13 = add i16 %12, %8
  %14 = add nsw i16 %7, 2
  %exitcond = icmp eq i16 %14, 0
  br i1 %exitcond, label %3, label %6

15:
  %16 = getelementptr inbounds nuw [4 x i8], ptr %0, i16 %13
  store i32 5, ptr %16, !tbaa !2, !noalias !15
  %17 = getelementptr inbounds nuw i8, ptr %0, i16 4
  %18 = load i32, ptr %17, !tbaa !2, !noalias !15
  call void @llvm.lifetime.end.p0(i64 256, ptr nonnull %0)
  %19 = trunc i32 %18 to i16
  ret i16 %19
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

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
!9 = !{i16 0, i16 -32768}
!10 = !{!"branch_weights", i32 1, i32 1048575}
!11 = !{!"branch_weights", i32 1048575, i32 1}
!12 = distinct !{!12, !"inlined"}
!13 = distinct !{!13, !12, !"inlined: argument 0"}
!14 = !{!13}
!15 = !{!13}
