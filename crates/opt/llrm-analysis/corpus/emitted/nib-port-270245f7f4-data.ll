target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 ptr addrspace(1) @data(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca [8 x i8]
  store i16 %0, ptr %3, !tbaa !2
  %4 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %1, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %2, ptr %5, !tbaa !2
  %6 = addrspacecast ptr %3 to ptr addrspace(1)
  %7 = getelementptr i8, ptr addrspace(1) %6, i16 4
  %8 = load ptr addrspace(1), ptr addrspace(1) %7, !tbaa !2
  ret ptr addrspace(1) %8
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca [4 x i8]
  store i16 2, ptr %1, !tbaa !2
  store i16 2, ptr %2, !tbaa !2
  %4 = getelementptr inbounds i16, ptr %3, i16 0
  store i16 4, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i16, ptr %3, i16 1
  store i16 9, ptr %5, !tbaa !2
  %6 = addrspacecast ptr %3 to ptr addrspace(1)
  store i16 2, ptr %0, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %0, i16 2
  store i16 2, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %0, i16 4
  store ptr addrspace(1) %6, ptr %8, !tbaa !2
  %9 = addrspacecast ptr %0 to ptr addrspace(1)
  %10 = load i16, ptr addrspace(1) %9, !tbaa !2
  %11 = getelementptr i8, ptr addrspace(1) %9, i16 2
  %12 = load i16, ptr addrspace(1) %11, !tbaa !2
  %13 = getelementptr i8, ptr addrspace(1) %9, i16 4
  %14 = load ptr addrspace(1), ptr addrspace(1) %13, !tbaa !2
  %15 = call cc 1005 addrspace(1) ptr addrspace(1) @data(i16 %10, i16 %12, ptr addrspace(1) %14)
  ret i16 0
}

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
