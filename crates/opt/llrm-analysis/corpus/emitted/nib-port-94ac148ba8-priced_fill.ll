target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 i32 @value(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca i16
  %10 = alloca [256 x i8]
  %11 = alloca i32
  %12 = alloca [8 x i8]
  store i16 %0, ptr %12, !tbaa !2
  %13 = getelementptr inbounds i8, ptr %12, i16 2
  store i16 %1, ptr %13, !tbaa !2
  %14 = getelementptr inbounds i8, ptr %12, i16 4
  store ptr addrspace(1) %2, ptr %14, !tbaa !2
  %15 = addrspacecast ptr %12 to ptr addrspace(1)
  store i32 0, ptr %11, !tbaa !2
  store i16 64, ptr %8, !tbaa !2
  store i16 64, ptr %9, !tbaa !2
  store i16 0, ptr %7, !tbaa !2
  store i16 64, ptr %6, !tbaa !2
  br label %b2

b2:
  %16 = load i16, ptr %7, !tbaa !2
  %17 = load i16, ptr %6, !tbaa !2
  %18 = icmp slt i16 %16, %17
  br i1 %18, label %b3, label %b5

b3:
  %19 = load i16, ptr %7, !tbaa !2
  %20 = load i32, ptr %11, !tbaa !2
  %21 = sub i16 %19, 0
  %22 = getelementptr inbounds i32, ptr %10, i16 %21
  store i32 %20, ptr %22, !tbaa !2
  br label %b4

b4:
  %23 = load i16, ptr %7, !tbaa !2
  %24 = add nsw i16 %23, 1
  store i16 %24, ptr %7, !tbaa !2
  br label %b2

b5:
  store i16 0, ptr %5, !tbaa !2
  store i16 0, ptr %4, !tbaa !2
  store i16 4, ptr %3, !tbaa !2
  br label %b6

b6:
  %25 = load i16, ptr %4, !tbaa !2
  %26 = load i16, ptr %3, !tbaa !2
  %27 = icmp slt i16 %25, %26
  br i1 %27, label %b7, label %b9

b7:
  %28 = load i16, ptr %5, !tbaa !2
  %29 = load i16, ptr %4, !tbaa !2
  %30 = load i16, ptr addrspace(1) %15, !tbaa !2, !range !9
  %31 = icmp ult i16 %29, %30
  br i1 %31, label %b11, label %b10, !prof !11

b8:
  %32 = load i16, ptr %4, !tbaa !2
  %33 = add nsw i16 %32, 1
  store i16 %33, ptr %4, !tbaa !2
  br label %b6

b9:
  %34 = load i16, ptr %5, !tbaa !2
  %35 = icmp ult i16 %34, 64
  br i1 %35, label %b12, label %b10, !prof !11

b10:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b11:
  %36 = getelementptr i8, ptr addrspace(1) %15, i16 4
  %37 = load ptr addrspace(1), ptr addrspace(1) %36, !tbaa !2
  %38 = mul i16 %29, 2
  %39 = getelementptr inbounds i8, ptr addrspace(1) %37, i16 %38
  %40 = load i16, ptr addrspace(1) %39
  %41 = add i16 %28, %40
  store i16 %41, ptr %5, !tbaa !2
  br label %b8

b12:
  %42 = sub i16 %34, 0
  %43 = getelementptr inbounds i32, ptr %10, i16 %42
  store i32 5, ptr %43, !tbaa !2
  %44 = getelementptr inbounds i32, ptr %10, i16 1
  %45 = load i32, ptr %44, !tbaa !2
  ret i32 %45
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca [8 x i8]
  store i16 4, ptr %1, !tbaa !2
  store i16 4, ptr %2, !tbaa !2
  %4 = getelementptr inbounds i16, ptr %3, i16 0
  store i16 1, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i16, ptr %3, i16 1
  store i16 2, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i16, ptr %3, i16 2
  store i16 3, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i16, ptr %3, i16 3
  store i16 4, ptr %7, !tbaa !2
  %8 = addrspacecast ptr %3 to ptr addrspace(1)
  store i16 4, ptr %0, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %0, i16 2
  store i16 4, ptr %9, !tbaa !2
  %10 = getelementptr inbounds i8, ptr %0, i16 4
  store ptr addrspace(1) %8, ptr %10, !tbaa !2
  %11 = addrspacecast ptr %0 to ptr addrspace(1)
  %12 = load i16, ptr addrspace(1) %11, !tbaa !2
  %13 = getelementptr i8, ptr addrspace(1) %11, i16 2
  %14 = load i16, ptr addrspace(1) %13, !tbaa !2
  %15 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %16 = load ptr addrspace(1), ptr addrspace(1) %15, !tbaa !2
  %17 = call cc 1005 addrspace(1) i32 @value(i16 %12, i16 %14, ptr addrspace(1) %16)
  %18 = trunc i32 %17 to i16
  ret i16 %18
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
!10 = !{!"branch_weights", i32 1, i32 1048575}
!11 = !{!"branch_weights", i32 1048575, i32 1}
