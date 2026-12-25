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
  %0 = alloca i8
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca [800 x i8]
  %9 = alloca i16
  store i16 0, ptr %9, !tbaa !2
  store i16 20, ptr %5, !tbaa !2
  store i16 20, ptr %6, !tbaa !2
  store i16 400, ptr %7, !tbaa !2
  store i16 0, ptr %4, !tbaa !2
  store i16 20, ptr %3, !tbaa !2
  br label %b2

b2:
  %10 = load i16, ptr %4, !tbaa !2
  %11 = load i16, ptr %3, !tbaa !2
  %12 = icmp slt i16 %10, %11
  br i1 %12, label %b3, label %b5

b3:
  store i16 0, ptr %2, !tbaa !2
  store i16 20, ptr %1, !tbaa !2
  br label %b6

b4:
  %13 = load i16, ptr %4, !tbaa !2
  %14 = add nsw i16 %13, 1
  store i16 %14, ptr %4, !tbaa !2
  br label %b2

b5:
  %15 = getelementptr inbounds i16, ptr %8, i16 381
  store i16 7, ptr %15, !tbaa !2
  store i8 19, ptr %0, !tbaa !2
  %16 = load i8, ptr %0, !tbaa !2
  %17 = zext i8 %16 to i16
  %18 = icmp ult i16 %17, 20
  br i1 %18, label %b11, label %b10, !prof !12

b6:
  %19 = load i16, ptr %2, !tbaa !2
  %20 = load i16, ptr %1, !tbaa !2
  %21 = icmp slt i16 %19, %20
  br i1 %21, label %b7, label %b9

b7:
  %22 = load i16, ptr %4, !tbaa !2
  %23 = load i16, ptr %2, !tbaa !2
  %24 = load i16, ptr %9, !tbaa !2
  %25 = sub i16 %22, 0
  %26 = sub i16 %23, 0
  %27 = mul i16 %25, 20
  %28 = add i16 %27, %26
  %29 = getelementptr inbounds i16, ptr %8, i16 %28
  store i16 %24, ptr %29, !tbaa !2
  br label %b8

b8:
  %30 = load i16, ptr %2, !tbaa !2
  %31 = add nsw i16 %30, 1
  store i16 %31, ptr %2, !tbaa !2
  br label %b6

b9:
  br label %b4

b10:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b11:
  %32 = zext i8 %16 to i16
  %33 = sub i16 %32, 0
  %34 = mul i16 %33, 20
  %35 = add i16 %34, 1
  %36 = getelementptr inbounds i16, ptr %8, i16 %35
  %37 = load i16, ptr %36, !tbaa !2
  ret i16 %37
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
