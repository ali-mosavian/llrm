target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 i16 @last(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode noipa runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca [8 x i8]
  store i16 %0, ptr %3, !tbaa !2
  %4 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %1, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %2, ptr %5, !tbaa !2
  %6 = addrspacecast ptr %3 to ptr addrspace(1)
  %7 = load i16, ptr addrspace(1) %6, !tbaa !2, !range !9
  %8 = icmp ult i16 31999, %7
  br i1 %8, label %b3, label %b2, !prof !11

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %9 = getelementptr i8, ptr addrspace(1) %6, i16 4
  %10 = load ptr addrspace(1), ptr addrspace(1) %9, !tbaa !2
  %11 = getelementptr inbounds i8, ptr addrspace(1) %10, i16 -1538
  %12 = load i16, ptr addrspace(1) %11
  ret i16 %12
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca [8 x i8]
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca [64000 x i8]
  %9 = alloca i16
  store i16 0, ptr %9, !tbaa !2
  store i16 32000, ptr %6, !tbaa !2
  store i16 32000, ptr %7, !tbaa !2
  store i16 0, ptr %5, !tbaa !2
  store i16 32000, ptr %4, !tbaa !2
  br label %b2

b2:
  %10 = load i16, ptr %5, !tbaa !2
  %11 = load i16, ptr %4, !tbaa !2
  %12 = icmp slt i16 %10, %11
  br i1 %12, label %b3, label %b5

b3:
  %13 = load i16, ptr %5, !tbaa !2
  %14 = load i16, ptr %9, !tbaa !2
  %15 = sub i16 %13, 0
  %16 = getelementptr inbounds i16, ptr %8, i16 %15
  store i16 %14, ptr %16, !tbaa !2
  br label %b4

b4:
  %17 = load i16, ptr %5, !tbaa !2
  %18 = add nsw i16 %17, 1
  store i16 %18, ptr %5, !tbaa !2
  br label %b2

b5:
  store i16 0, ptr %3, !tbaa !2
  store i16 32000, ptr %2, !tbaa !2
  br label %b6

b6:
  %19 = load i16, ptr %3, !tbaa !2
  %20 = load i16, ptr %2, !tbaa !2
  %21 = icmp slt i16 %19, %20
  br i1 %21, label %b7, label %b9

b7:
  %22 = load i16, ptr %3, !tbaa !2
  %23 = icmp ult i16 %22, 32000
  br i1 %23, label %b11, label %b10, !prof !11

b8:
  %24 = load i16, ptr %3, !tbaa !2
  %25 = add nsw i16 %24, 1
  store i16 %25, ptr %3, !tbaa !2
  br label %b6

b9:
  %26 = addrspacecast ptr %8 to ptr addrspace(1)
  store i16 32000, ptr %1, !tbaa !2
  %27 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 32000, ptr %27, !tbaa !2
  %28 = getelementptr inbounds i8, ptr %1, i16 4
  store ptr addrspace(1) %26, ptr %28, !tbaa !2
  %29 = addrspacecast ptr %1 to ptr addrspace(1)
  %30 = load i16, ptr addrspace(1) %29, !tbaa !2
  %31 = getelementptr i8, ptr addrspace(1) %29, i16 2
  %32 = load i16, ptr addrspace(1) %31, !tbaa !2
  %33 = getelementptr i8, ptr addrspace(1) %29, i16 4
  %34 = load ptr addrspace(1), ptr addrspace(1) %33, !tbaa !2
  %35 = call cc 1005 addrspace(1) i16 @last(i16 %30, i16 %32, ptr addrspace(1) %34)
  store i16 %35, ptr %0, !tbaa !2
  %36 = load i16, ptr %0, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %36)
  call cc 1005 addrspace(1) void @N$PN()
  ret i16 0

b10:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b11:
  %37 = load i16, ptr %3, !tbaa !2
  %38 = sub i16 %22, 0
  %39 = getelementptr inbounds i16, ptr %8, i16 %38
  store i16 %37, ptr %39, !tbaa !2
  br label %b8
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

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
