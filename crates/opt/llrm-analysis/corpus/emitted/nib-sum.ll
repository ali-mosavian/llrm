target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [9 x i8] c"\08\00\02\00\02\00ok\00"
@$str2 = internal constant [10 x i8] c"\08\00\03\00\03\00bad\00"

define internal cc 1005 i16 @sum(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca [8 x i8]
  store i16 %0, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %1, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %2, ptr %7, !tbaa !2
  %8 = addrspacecast ptr %5 to ptr addrspace(1)
  store i16 0, ptr %4, !tbaa !2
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
  %14 = mul i16 %10, 2
  %15 = getelementptr inbounds i8, ptr addrspace(1) %13, i16 %14
  %16 = load i16, ptr %4, !tbaa !2
  %17 = load i16, ptr addrspace(1) %15
  %18 = add i16 %16, %17
  store i16 %18, ptr %4, !tbaa !2
  br label %b4

b4:
  %19 = load i16, ptr %3, !tbaa !2
  %20 = add i16 %19, 1
  store i16 %20, ptr %3, !tbaa !2
  br label %b2

b5:
  %21 = load i16, ptr %4, !tbaa !2
  ret i16 %21
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca [8 x i8]
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca [12 x i8]
  store i16 6, ptr %2, !tbaa !2
  store i16 6, ptr %3, !tbaa !2
  %5 = getelementptr inbounds i16, ptr %4, i16 0
  store i16 1, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i16, ptr %4, i16 1
  store i16 2, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i16, ptr %4, i16 2
  store i16 3, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i16, ptr %4, i16 3
  store i16 4, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i16, ptr %4, i16 4
  store i16 5, ptr %9, !tbaa !2
  %10 = getelementptr inbounds i16, ptr %4, i16 5
  store i16 6, ptr %10, !tbaa !2
  %11 = addrspacecast ptr %4 to ptr addrspace(1)
  store i16 6, ptr %1, !tbaa !2
  %12 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 6, ptr %12, !tbaa !2
  %13 = getelementptr inbounds i8, ptr %1, i16 4
  store ptr addrspace(1) %11, ptr %13, !tbaa !2
  %14 = addrspacecast ptr %1 to ptr addrspace(1)
  %15 = load i16, ptr addrspace(1) %14, !tbaa !2
  %16 = getelementptr i8, ptr addrspace(1) %14, i16 2
  %17 = load i16, ptr addrspace(1) %16, !tbaa !2
  %18 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %19 = load ptr addrspace(1), ptr addrspace(1) %18, !tbaa !2
  %20 = call cc 1005 addrspace(1) i16 @sum(i16 %15, i16 %17, ptr addrspace(1) %19)
  store i16 %20, ptr %0, !tbaa !2
  %21 = load i16, ptr %0, !tbaa !2
  %22 = icmp eq i16 %21, 21
  br i1 %22, label %b2, label %b3

b2:
  %23 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %23)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b4

b3:
  %24 = getelementptr i8, ptr @$str2, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %24)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b4

b4:
  %25 = load i16, ptr %0, !tbaa !2
  ret i16 %25
}

declare cc 1005 void @N$PS(ptr) addrspace(1)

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
!9 = !{!"branch_weights", i32 1, i32 1048575}
!10 = !{!"branch_weights", i32 1048575, i32 1}
