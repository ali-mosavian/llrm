target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 i32 @dot(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2, i16 %3, i16 %4, ptr addrspace(1) noalias readonly nocapture %5) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %6 = alloca [8 x i8]
  %7 = alloca i16
  %8 = alloca i32
  %9 = alloca [8 x i8]
  %10 = alloca [8 x i8]
  store i16 %0, ptr %10, !tbaa !2
  %11 = getelementptr inbounds i8, ptr %10, i16 2
  store i16 %1, ptr %11, !tbaa !2
  %12 = getelementptr inbounds i8, ptr %10, i16 4
  store ptr addrspace(1) %2, ptr %12, !tbaa !2
  %13 = addrspacecast ptr %10 to ptr addrspace(1)
  store i16 %3, ptr %9, !tbaa !2
  %14 = getelementptr inbounds i8, ptr %9, i16 2
  store i16 %4, ptr %14, !tbaa !2
  %15 = getelementptr inbounds i8, ptr %9, i16 4
  store ptr addrspace(1) %5, ptr %15, !tbaa !2
  %16 = addrspacecast ptr %9 to ptr addrspace(1)
  store i32 0, ptr %8, !tbaa !2
  store i16 0, ptr %7, !tbaa !2
  br label %b3

b2:
  %17 = load i32, ptr %8, !tbaa !2
  ret i32 %17

b3:
  %18 = load i16, ptr %7, !tbaa !2
  %19 = load i16, ptr addrspace(1) %13
  %20 = icmp ult i16 %18, %19
  br i1 %20, label %b6, label %b5

b4:
  %21 = load i16, ptr %7, !tbaa !2
  %22 = load i16, ptr addrspace(1) %13, !tbaa !2, !range !9
  %23 = icmp ult i16 %21, %22
  br i1 %23, label %b9, label %b8, !prof !12

b5:
  br label %b2

b6:
  %24 = load i16, ptr %7, !tbaa !2
  %25 = load i16, ptr addrspace(1) %16
  %26 = icmp ult i16 %24, %25
  br i1 %26, label %b4, label %b5

b7:
  %27 = load i16, ptr %7, !tbaa !2
  %28 = add i16 %27, 1
  store i16 %28, ptr %7, !tbaa !2
  br label %b3

b8:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b9:
  %29 = getelementptr i8, ptr addrspace(1) %13, i16 4
  %30 = load ptr addrspace(1), ptr addrspace(1) %29, !tbaa !2
  %31 = mul i16 %21, 2
  %32 = getelementptr inbounds i8, ptr addrspace(1) %30, i16 %31
  %33 = load i16, ptr %7, !tbaa !2
  %34 = load i16, ptr addrspace(1) %16, !tbaa !2, !range !10
  %35 = icmp ult i16 %33, %34
  br i1 %35, label %b10, label %b8, !prof !12

b10:
  %36 = getelementptr i8, ptr addrspace(1) %16, i16 4
  %37 = load ptr addrspace(1), ptr addrspace(1) %36, !tbaa !2
  %38 = mul i16 %33, 2
  %39 = getelementptr inbounds i8, ptr addrspace(1) %37, i16 %38
  store ptr addrspace(1) %32, ptr %6, !tbaa !2
  %40 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %39, ptr %40, !tbaa !2
  %41 = load ptr addrspace(1), ptr %6, !tbaa !2
  %42 = getelementptr inbounds i8, ptr %6, i16 4
  %43 = load ptr addrspace(1), ptr %42, !tbaa !2
  %44 = load i32, ptr %8, !tbaa !2
  %45 = load i16, ptr addrspace(1) %41
  %46 = sext i16 %45 to i32
  %47 = load i16, ptr addrspace(1) %43
  %48 = sext i16 %47 to i32
  %49 = mul i32 %46, %48
  %50 = add i32 %44, %49
  store i32 %50, ptr %8, !tbaa !2
  br label %b7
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
