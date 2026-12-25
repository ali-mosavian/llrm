target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 i16 @at(i16 %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3, i8 %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca [10 x i8]
  store i16 %0, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %1, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %5, i16 4
  store i16 %2, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %5, i16 6
  store ptr addrspace(1) %3, ptr %8, !tbaa !2
  %9 = addrspacecast ptr %5 to ptr addrspace(1)
  %10 = load i16, ptr addrspace(1) %9, !tbaa !2, !range !9
  %11 = zext i8 %4 to i16
  %12 = icmp ult i16 %11, %10
  br i1 %12, label %b3, label %b2, !prof !12

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %13 = getelementptr i8, ptr addrspace(1) %9, i16 2
  %14 = load i16, ptr addrspace(1) %13, !tbaa !2, !range !10
  %15 = icmp ult i16 1, %14
  br i1 %15, label %b4, label %b2, !prof !12

b4:
  %16 = getelementptr i8, ptr addrspace(1) %9, i16 2
  %17 = load i16, ptr addrspace(1) %16, !tbaa !2
  %18 = mul i16 %17, 1
  %19 = zext i8 %4 to i16
  %20 = mul i16 %19, %18
  %21 = add i16 %20, 1
  %22 = getelementptr i8, ptr addrspace(1) %9, i16 6
  %23 = load ptr addrspace(1), ptr addrspace(1) %22, !tbaa !2
  %24 = mul i16 %21, 2
  %25 = getelementptr inbounds i8, ptr addrspace(1) %23, i16 %24
  %26 = load i16, ptr addrspace(1) %25
  ret i16 %26
}

define internal cc 1005 i16 @value() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [10 x i8]
  %1 = alloca i8
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca [800 x i8]
  %10 = alloca i16
  store i16 0, ptr %10, !tbaa !2
  store i16 20, ptr %6, !tbaa !2
  store i16 20, ptr %7, !tbaa !2
  store i16 400, ptr %8, !tbaa !2
  store i16 0, ptr %5, !tbaa !2
  store i16 20, ptr %4, !tbaa !2
  br label %b2

b2:
  %11 = load i16, ptr %5, !tbaa !2
  %12 = load i16, ptr %4, !tbaa !2
  %13 = icmp slt i16 %11, %12
  br i1 %13, label %b3, label %b5

b3:
  store i16 0, ptr %3, !tbaa !2
  store i16 20, ptr %2, !tbaa !2
  br label %b6

b4:
  %14 = load i16, ptr %5, !tbaa !2
  %15 = add nsw i16 %14, 1
  store i16 %15, ptr %5, !tbaa !2
  br label %b2

b5:
  %16 = getelementptr inbounds i16, ptr %9, i16 381
  store i16 7, ptr %16, !tbaa !2
  store i8 19, ptr %1, !tbaa !2
  %17 = addrspacecast ptr %9 to ptr addrspace(1)
  store i16 20, ptr %0, !tbaa !2
  %18 = getelementptr inbounds i8, ptr %0, i16 2
  store i16 20, ptr %18, !tbaa !2
  %19 = getelementptr inbounds i8, ptr %0, i16 4
  store i16 400, ptr %19, !tbaa !2
  %20 = getelementptr inbounds i8, ptr %0, i16 6
  store ptr addrspace(1) %17, ptr %20, !tbaa !2
  %21 = addrspacecast ptr %0 to ptr addrspace(1)
  %22 = load i16, ptr addrspace(1) %21, !tbaa !2
  %23 = getelementptr i8, ptr addrspace(1) %21, i16 2
  %24 = load i16, ptr addrspace(1) %23, !tbaa !2
  %25 = getelementptr i8, ptr addrspace(1) %21, i16 4
  %26 = load i16, ptr addrspace(1) %25, !tbaa !2
  %27 = getelementptr i8, ptr addrspace(1) %21, i16 6
  %28 = load ptr addrspace(1), ptr addrspace(1) %27, !tbaa !2
  %29 = load i8, ptr %1, !tbaa !2
  %30 = call cc 1005 addrspace(1) i16 @at(i16 %22, i16 %24, i16 %26, ptr addrspace(1) %28, i8 zeroext %29)
  ret i16 %30

b6:
  %31 = load i16, ptr %3, !tbaa !2
  %32 = load i16, ptr %2, !tbaa !2
  %33 = icmp slt i16 %31, %32
  br i1 %33, label %b7, label %b9

b7:
  %34 = load i16, ptr %5, !tbaa !2
  %35 = load i16, ptr %3, !tbaa !2
  %36 = load i16, ptr %10, !tbaa !2
  %37 = sub i16 %34, 0
  %38 = sub i16 %35, 0
  %39 = mul i16 %37, 20
  %40 = add i16 %39, %38
  %41 = getelementptr inbounds i16, ptr %9, i16 %40
  store i16 %36, ptr %41, !tbaa !2
  br label %b8

b8:
  %42 = load i16, ptr %3, !tbaa !2
  %43 = add nsw i16 %42, 1
  store i16 %43, ptr %3, !tbaa !2
  br label %b6

b9:
  br label %b4
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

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
!11 = !{!"branch_weights", i32 1, i32 1048575}
!12 = !{!"branch_weights", i32 1048575, i32 1}
