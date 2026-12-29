target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 i16 @partition(i16 %0, i16 %1, ptr addrspace(1) noalias nocapture %2, i16 %3, i16 %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca i16
  %10 = alloca [8 x i8]
  store i16 %0, ptr %10, !tbaa !2
  %11 = getelementptr inbounds i8, ptr %10, i16 2
  store i16 %1, ptr %11, !tbaa !2
  %12 = getelementptr inbounds i8, ptr %10, i16 4
  store ptr addrspace(1) %2, ptr %12, !tbaa !2
  %13 = addrspacecast ptr %10 to ptr addrspace(1)
  %14 = load i16, ptr addrspace(1) %13, !tbaa !2, !range !9
  %15 = icmp ult i16 %4, %14
  br i1 %15, label %b3, label %b2, !prof !16

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %16 = getelementptr i8, ptr addrspace(1) %13, i16 4
  %17 = load ptr addrspace(1), ptr addrspace(1) %16, !tbaa !2
  %18 = mul i16 %4, 2
  %19 = getelementptr inbounds i8, ptr addrspace(1) %17, i16 %18
  %20 = load i16, ptr addrspace(1) %19
  store i16 %20, ptr %9, !tbaa !2
  store i16 %3, ptr %8, !tbaa !2
  store i16 %3, ptr %7, !tbaa !2
  store i16 %4, ptr %6, !tbaa !2
  br label %b4

b4:
  %21 = load i16, ptr %7, !tbaa !2
  %22 = load i16, ptr %6, !tbaa !2
  %23 = icmp slt i16 %21, %22
  br i1 %23, label %b5, label %b7

b5:
  %24 = load i16, ptr %7, !tbaa !2
  %25 = load i16, ptr addrspace(1) %13, !tbaa !2, !range !10
  %26 = icmp ult i16 %24, %25
  br i1 %26, label %b11, label %b2, !prof !16

b6:
  %27 = load i16, ptr %7, !tbaa !2
  %28 = add nsw i16 %27, 1
  store i16 %28, ptr %7, !tbaa !2
  br label %b4

b7:
  %29 = load i16, ptr %8, !tbaa !2
  ret i16 %29

b8:
  %30 = load i16, ptr %8, !tbaa !2
  %31 = load i16, ptr addrspace(1) %13, !tbaa !2, !range !11
  %32 = icmp ult i16 %30, %31
  br i1 %32, label %b12, label %b2, !prof !16

b9:
  br label %b10

b10:
  br label %b6

b11:
  %33 = getelementptr i8, ptr addrspace(1) %13, i16 4
  %34 = load ptr addrspace(1), ptr addrspace(1) %33, !tbaa !2
  %35 = mul i16 %24, 2
  %36 = getelementptr inbounds i8, ptr addrspace(1) %34, i16 %35
  %37 = load i16, ptr addrspace(1) %36
  %38 = load i16, ptr %9, !tbaa !2
  %39 = icmp slt i16 %37, %38
  br i1 %39, label %b8, label %b9

b12:
  %40 = getelementptr i8, ptr addrspace(1) %13, i16 4
  %41 = load ptr addrspace(1), ptr addrspace(1) %40, !tbaa !2
  %42 = mul i16 %30, 2
  %43 = getelementptr inbounds i8, ptr addrspace(1) %41, i16 %42
  %44 = load i16, ptr addrspace(1) %43
  store i16 %44, ptr %5, !tbaa !2
  %45 = load i16, ptr %8, !tbaa !2
  %46 = load i16, ptr addrspace(1) %13, !tbaa !2, !range !12
  %47 = icmp ult i16 %45, %46
  br i1 %47, label %b13, label %b2, !prof !16

b13:
  %48 = getelementptr i8, ptr addrspace(1) %13, i16 4
  %49 = load ptr addrspace(1), ptr addrspace(1) %48, !tbaa !2
  %50 = mul i16 %45, 2
  %51 = getelementptr inbounds i8, ptr addrspace(1) %49, i16 %50
  %52 = load i16, ptr %7, !tbaa !2
  %53 = load i16, ptr addrspace(1) %13, !tbaa !2, !range !13
  %54 = icmp ult i16 %52, %53
  br i1 %54, label %b14, label %b2, !prof !16

b14:
  %55 = getelementptr i8, ptr addrspace(1) %13, i16 4
  %56 = load ptr addrspace(1), ptr addrspace(1) %55, !tbaa !2
  %57 = mul i16 %52, 2
  %58 = getelementptr inbounds i8, ptr addrspace(1) %56, i16 %57
  %59 = load i16, ptr addrspace(1) %58
  store i16 %59, ptr addrspace(1) %51
  %60 = load i16, ptr %7, !tbaa !2
  %61 = load i16, ptr addrspace(1) %13, !tbaa !2, !range !14
  %62 = icmp ult i16 %60, %61
  br i1 %62, label %b15, label %b2, !prof !16

b15:
  %63 = getelementptr i8, ptr addrspace(1) %13, i16 4
  %64 = load ptr addrspace(1), ptr addrspace(1) %63, !tbaa !2
  %65 = mul i16 %60, 2
  %66 = getelementptr inbounds i8, ptr addrspace(1) %64, i16 %65
  %67 = load i16, ptr %5, !tbaa !2
  store i16 %67, ptr addrspace(1) %66
  %68 = load i16, ptr %8, !tbaa !2
  %69 = add i16 %68, 1
  store i16 %69, ptr %8, !tbaa !2
  br label %b10
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca [16 x i8]
  store i16 8, ptr %1, !tbaa !2
  store i16 8, ptr %2, !tbaa !2
  %4 = getelementptr inbounds i16, ptr %3, i16 0
  store i16 5, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i16, ptr %3, i16 1
  store i16 3, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i16, ptr %3, i16 2
  store i16 8, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i16, ptr %3, i16 3
  store i16 1, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i16, ptr %3, i16 4
  store i16 9, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i16, ptr %3, i16 5
  store i16 2, ptr %9, !tbaa !2
  %10 = getelementptr inbounds i16, ptr %3, i16 6
  store i16 7, ptr %10, !tbaa !2
  %11 = getelementptr inbounds i16, ptr %3, i16 7
  store i16 4, ptr %11, !tbaa !2
  %12 = addrspacecast ptr %3 to ptr addrspace(1)
  store i16 8, ptr %0, !tbaa !2
  %13 = getelementptr inbounds i8, ptr %0, i16 2
  store i16 8, ptr %13, !tbaa !2
  %14 = getelementptr inbounds i8, ptr %0, i16 4
  store ptr addrspace(1) %12, ptr %14, !tbaa !2
  %15 = addrspacecast ptr %0 to ptr addrspace(1)
  %16 = load i16, ptr addrspace(1) %15, !tbaa !2
  %17 = getelementptr i8, ptr addrspace(1) %15, i16 2
  %18 = load i16, ptr addrspace(1) %17, !tbaa !2
  %19 = getelementptr i8, ptr addrspace(1) %15, i16 4
  %20 = load ptr addrspace(1), ptr addrspace(1) %19, !tbaa !2
  %21 = call cc 1005 addrspace(1) i16 @partition(i16 %16, i16 %18, ptr addrspace(1) %20, i16 0, i16 7)
  ret i16 %21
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
!11 = !{i16 0, i16 -32768}
!12 = !{i16 0, i16 -32768}
!13 = !{i16 0, i16 -32768}
!14 = !{i16 0, i16 -32768}
!15 = !{!"branch_weights", i32 1, i32 1048575}
!16 = !{!"branch_weights", i32 1048575, i32 1}
