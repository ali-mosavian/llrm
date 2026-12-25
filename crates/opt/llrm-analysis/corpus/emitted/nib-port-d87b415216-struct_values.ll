target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 i16 @calculate() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [4 x i8]
  %1 = alloca [4 x i8]
  store i16 1, ptr %1, !tbaa !2
  %2 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 2, ptr %2, !tbaa !2
  call void @llvm.memcpy.p0.p0.i16(ptr %0, ptr %1, i16 4, i1 false)
  %3 = getelementptr inbounds i8, ptr %1, i16 2
  %4 = load i16, ptr %3, !tbaa !2
  %5 = load i16, ptr %1, !tbaa !2
  store i16 %4, ptr %1, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 %5, ptr %6, !tbaa !2
  %7 = load i16, ptr %1, !tbaa !2
  %8 = load i16, ptr %0, !tbaa !2
  %9 = add i16 %7, %8
  store i16 %9, ptr %1, !tbaa !2
  %10 = load i16, ptr %1, !tbaa !2
  %11 = mul i16 %10, 10
  %12 = getelementptr inbounds i8, ptr %1, i16 2
  %13 = load i16, ptr %12, !tbaa !2
  %14 = add i16 %11, %13
  ret i16 %14
}

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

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
