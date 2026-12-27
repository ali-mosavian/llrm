target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 i32 @total(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca i16
  %4 = alloca i32
  %5 = alloca [8 x i8]
  store i16 %0, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %1, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %2, ptr %7, !tbaa !2
  %8 = addrspacecast ptr %5 to ptr addrspace(1)
  store i32 0, ptr %4, !tbaa !2
  %9 = load i16, ptr addrspace(1) %8
  store i16 0, ptr %3, !tbaa !2
  br label %b2

b2:
  %10 = load i16, ptr %3, !tbaa !2
  %11 = icmp ult i16 %10, %9
  br i1 %11, label %b3, label %b5

b3:
  %12 = getelementptr i8, ptr addrspace(1) %8, i16 4
  %13 = load ptr addrspace(1), ptr addrspace(1) %12, !tbaa !2
  %14 = mul i16 %10, 10
  %15 = getelementptr inbounds i8, ptr addrspace(1) %13, i16 %14
  %16 = load i32, ptr %4, !tbaa !2
  %17 = getelementptr i8, ptr addrspace(1) %15, i16 2
  %18 = load i32, ptr addrspace(1) %17
  %19 = add i32 %16, %18
  store i32 %19, ptr %4, !tbaa !2
  br label %b4

b4:
  %20 = load i16, ptr %3, !tbaa !2
  %21 = add i16 %20, 1
  store i16 %21, ptr %3, !tbaa !2
  br label %b2

b5:
  %22 = load i32, ptr %4, !tbaa !2
  ret i32 %22
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca [20 x i8]
  store i16 2, ptr %1, !tbaa !2
  store i16 2, ptr %2, !tbaa !2
  %4 = getelementptr inbounds [10 x i8], ptr %3, i16 0
  store i16 0, ptr %4, !tbaa !2
  %5 = getelementptr inbounds [10 x i8], ptr %3, i16 0
  %6 = getelementptr inbounds i8, ptr %5, i16 2
  store i32 1, ptr %6, !tbaa !2
  %7 = getelementptr inbounds [10 x i8], ptr %3, i16 0
  %8 = getelementptr inbounds i8, ptr %7, i16 6
  store i32 2, ptr %8, !tbaa !2
  %9 = getelementptr inbounds [10 x i8], ptr %3, i16 1
  store i16 0, ptr %9, !tbaa !2
  %10 = getelementptr inbounds [10 x i8], ptr %3, i16 1
  %11 = getelementptr inbounds i8, ptr %10, i16 2
  store i32 2, ptr %11, !tbaa !2
  %12 = getelementptr inbounds [10 x i8], ptr %3, i16 1
  %13 = getelementptr inbounds i8, ptr %12, i16 6
  store i32 3, ptr %13, !tbaa !2
  %14 = addrspacecast ptr %3 to ptr addrspace(1)
  store i16 2, ptr %0, !tbaa !2
  %15 = getelementptr inbounds i8, ptr %0, i16 2
  store i16 2, ptr %15, !tbaa !2
  %16 = getelementptr inbounds i8, ptr %0, i16 4
  store ptr addrspace(1) %14, ptr %16, !tbaa !2
  %17 = addrspacecast ptr %0 to ptr addrspace(1)
  %18 = load i16, ptr addrspace(1) %17, !tbaa !2
  %19 = getelementptr i8, ptr addrspace(1) %17, i16 2
  %20 = load i16, ptr addrspace(1) %19, !tbaa !2
  %21 = getelementptr i8, ptr addrspace(1) %17, i16 4
  %22 = load ptr addrspace(1), ptr addrspace(1) %21, !tbaa !2
  %23 = call cc 1005 addrspace(1) i32 @total(i16 %18, i16 %20, ptr addrspace(1) %22)
  %24 = trunc i32 %23 to i16
  ret i16 %24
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
