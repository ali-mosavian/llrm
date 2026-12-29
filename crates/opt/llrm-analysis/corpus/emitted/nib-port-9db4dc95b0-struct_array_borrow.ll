target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 void @nudge(ptr addrspace(1) nonnull dereferenceable(4) noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = load i16, ptr addrspace(1) %0
  %2 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %3 = load i16, ptr addrspace(1) %2
  %4 = add i16 %1, %3
  store i16 %4, ptr addrspace(1) %0
  ret void
}

define internal cc 1005 void @update(i16 %0, i16 %1, ptr addrspace(1) noalias nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca i16
  %4 = alloca [8 x i8]
  store i16 %0, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %1, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %2, ptr %6, !tbaa !2
  %7 = addrspacecast ptr %4 to ptr addrspace(1)
  %8 = load i16, ptr addrspace(1) %7
  store i16 0, ptr %3, !tbaa !2
  br label %b2

b2:
  %9 = load i16, ptr %3, !tbaa !2
  %10 = icmp ult i16 %9, %8
  br i1 %10, label %b3, label %b5

b3:
  %11 = getelementptr i8, ptr addrspace(1) %7, i16 4
  %12 = load ptr addrspace(1), ptr addrspace(1) %11, !tbaa !2
  %13 = mul i16 %9, 4
  %14 = getelementptr inbounds i8, ptr addrspace(1) %12, i16 %13
  call cc 1005 addrspace(1) void @nudge(ptr addrspace(1) %14)
  br label %b4

b4:
  %15 = load i16, ptr %3, !tbaa !2
  %16 = add i16 %15, 1
  store i16 %16, ptr %3, !tbaa !2
  br label %b2

b5:
  ret void
}

define internal cc 1005 i16 @calculate() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca [8 x i8]
  store i16 2, ptr %1, !tbaa !2
  store i16 2, ptr %2, !tbaa !2
  %4 = getelementptr inbounds [4 x i8], ptr %3, i16 0
  store i16 1, ptr %4, !tbaa !2
  %5 = getelementptr inbounds [4 x i8], ptr %3, i16 0
  %6 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 2, ptr %6, !tbaa !2
  %7 = getelementptr inbounds [4 x i8], ptr %3, i16 1
  store i16 10, ptr %7, !tbaa !2
  %8 = getelementptr inbounds [4 x i8], ptr %3, i16 1
  %9 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 20, ptr %9, !tbaa !2
  %10 = addrspacecast ptr %3 to ptr addrspace(1)
  store i16 2, ptr %0, !tbaa !2
  %11 = getelementptr inbounds i8, ptr %0, i16 2
  store i16 2, ptr %11, !tbaa !2
  %12 = getelementptr inbounds i8, ptr %0, i16 4
  store ptr addrspace(1) %10, ptr %12, !tbaa !2
  %13 = addrspacecast ptr %0 to ptr addrspace(1)
  %14 = load i16, ptr addrspace(1) %13, !tbaa !2
  %15 = getelementptr i8, ptr addrspace(1) %13, i16 2
  %16 = load i16, ptr addrspace(1) %15, !tbaa !2
  %17 = getelementptr i8, ptr addrspace(1) %13, i16 4
  %18 = load ptr addrspace(1), ptr addrspace(1) %17, !tbaa !2
  call cc 1005 addrspace(1) void @update(i16 %14, i16 %16, ptr addrspace(1) %18)
  %19 = getelementptr inbounds [4 x i8], ptr %3, i16 0
  %20 = load i16, ptr %19, !tbaa !2
  %21 = getelementptr inbounds [4 x i8], ptr %3, i16 1
  %22 = load i16, ptr %21, !tbaa !2
  %23 = add i16 %20, %22
  ret i16 %23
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
