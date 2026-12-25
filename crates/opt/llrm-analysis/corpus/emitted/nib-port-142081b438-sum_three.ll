target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [20 x i8] c"\08\00\0D\00\0D\00sum_three: ok\00"
@$str2 = internal constant [21 x i8] c"\08\00\0E\00\0E\00sum_three: bad\00"

define internal cc 1005 i16 @sum_three(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2, i16 %3, i16 %4, ptr addrspace(1) noalias readonly nocapture %5, i16 %6, i16 %7, ptr addrspace(1) noalias readonly nocapture %8) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %9 = alloca i16
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca [8 x i8]
  %13 = alloca [8 x i8]
  %14 = alloca [8 x i8]
  store i16 %0, ptr %14, !tbaa !2
  %15 = getelementptr inbounds i8, ptr %14, i16 2
  store i16 %1, ptr %15, !tbaa !2
  %16 = getelementptr inbounds i8, ptr %14, i16 4
  store ptr addrspace(1) %2, ptr %16, !tbaa !2
  %17 = addrspacecast ptr %14 to ptr addrspace(1)
  store i16 %3, ptr %13, !tbaa !2
  %18 = getelementptr inbounds i8, ptr %13, i16 2
  store i16 %4, ptr %18, !tbaa !2
  %19 = getelementptr inbounds i8, ptr %13, i16 4
  store ptr addrspace(1) %5, ptr %19, !tbaa !2
  %20 = addrspacecast ptr %13 to ptr addrspace(1)
  store i16 %6, ptr %12, !tbaa !2
  %21 = getelementptr inbounds i8, ptr %12, i16 2
  store i16 %7, ptr %21, !tbaa !2
  %22 = getelementptr inbounds i8, ptr %12, i16 4
  store ptr addrspace(1) %8, ptr %22, !tbaa !2
  %23 = addrspacecast ptr %12 to ptr addrspace(1)
  store i16 0, ptr %11, !tbaa !2
  %24 = load i16, ptr addrspace(1) %17
  store i16 0, ptr %10, !tbaa !2
  store i16 %24, ptr %9, !tbaa !2
  br label %b2

b2:
  %25 = load i16, ptr %10, !tbaa !2
  %26 = load i16, ptr %9, !tbaa !2
  %27 = icmp ult i16 %25, %26
  br i1 %27, label %b3, label %b5

b3:
  %28 = load i16, ptr %11, !tbaa !2
  %29 = load i16, ptr %10, !tbaa !2
  %30 = load i16, ptr addrspace(1) %17, !tbaa !2, !range !9
  %31 = icmp ult i16 %29, %30
  br i1 %31, label %b7, label %b6, !prof !13

b4:
  %32 = load i16, ptr %10, !tbaa !2
  %33 = add nuw i16 %32, 1
  store i16 %33, ptr %10, !tbaa !2
  br label %b2

b5:
  %34 = load i16, ptr %11, !tbaa !2
  ret i16 %34

b6:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b7:
  %35 = getelementptr i8, ptr addrspace(1) %17, i16 4
  %36 = load ptr addrspace(1), ptr addrspace(1) %35, !tbaa !2
  %37 = mul i16 %29, 2
  %38 = getelementptr inbounds i8, ptr addrspace(1) %36, i16 %37
  %39 = load i16, ptr addrspace(1) %38
  %40 = add i16 %28, %39
  store i16 %40, ptr %11, !tbaa !2
  %41 = load i16, ptr %11, !tbaa !2
  %42 = load i16, ptr %10, !tbaa !2
  %43 = load i16, ptr addrspace(1) %20, !tbaa !2, !range !10
  %44 = icmp ult i16 %42, %43
  br i1 %44, label %b8, label %b6, !prof !13

b8:
  %45 = getelementptr i8, ptr addrspace(1) %20, i16 4
  %46 = load ptr addrspace(1), ptr addrspace(1) %45, !tbaa !2
  %47 = mul i16 %42, 2
  %48 = getelementptr inbounds i8, ptr addrspace(1) %46, i16 %47
  %49 = load i16, ptr addrspace(1) %48
  %50 = add i16 %41, %49
  store i16 %50, ptr %11, !tbaa !2
  %51 = load i16, ptr %11, !tbaa !2
  %52 = load i16, ptr %10, !tbaa !2
  %53 = load i16, ptr addrspace(1) %23, !tbaa !2, !range !11
  %54 = icmp ult i16 %52, %53
  br i1 %54, label %b9, label %b6, !prof !13

b9:
  %55 = getelementptr i8, ptr addrspace(1) %23, i16 4
  %56 = load ptr addrspace(1), ptr addrspace(1) %55, !tbaa !2
  %57 = mul i16 %52, 2
  %58 = getelementptr inbounds i8, ptr addrspace(1) %56, i16 %57
  %59 = load i16, ptr addrspace(1) %58
  %60 = add i16 %51, %59
  store i16 %60, ptr %11, !tbaa !2
  br label %b4
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca [8 x i8]
  %2 = alloca [8 x i8]
  %3 = alloca [8 x i8]
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca [8 x i8]
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca [8 x i8]
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca [8 x i8]
  store i16 4, ptr %10, !tbaa !2
  store i16 4, ptr %11, !tbaa !2
  %13 = getelementptr inbounds i16, ptr %12, i16 0
  store i16 1, ptr %13, !tbaa !2
  %14 = getelementptr inbounds i16, ptr %12, i16 1
  store i16 2, ptr %14, !tbaa !2
  %15 = getelementptr inbounds i16, ptr %12, i16 2
  store i16 3, ptr %15, !tbaa !2
  %16 = getelementptr inbounds i16, ptr %12, i16 3
  store i16 4, ptr %16, !tbaa !2
  store i16 4, ptr %7, !tbaa !2
  store i16 4, ptr %8, !tbaa !2
  %17 = getelementptr inbounds i16, ptr %9, i16 0
  store i16 10, ptr %17, !tbaa !2
  %18 = getelementptr inbounds i16, ptr %9, i16 1
  store i16 20, ptr %18, !tbaa !2
  %19 = getelementptr inbounds i16, ptr %9, i16 2
  store i16 30, ptr %19, !tbaa !2
  %20 = getelementptr inbounds i16, ptr %9, i16 3
  store i16 40, ptr %20, !tbaa !2
  store i16 4, ptr %4, !tbaa !2
  store i16 4, ptr %5, !tbaa !2
  %21 = getelementptr inbounds i16, ptr %6, i16 0
  store i16 100, ptr %21, !tbaa !2
  %22 = getelementptr inbounds i16, ptr %6, i16 1
  store i16 200, ptr %22, !tbaa !2
  %23 = getelementptr inbounds i16, ptr %6, i16 2
  store i16 300, ptr %23, !tbaa !2
  %24 = getelementptr inbounds i16, ptr %6, i16 3
  store i16 400, ptr %24, !tbaa !2
  %25 = addrspacecast ptr %12 to ptr addrspace(1)
  store i16 4, ptr %3, !tbaa !2
  %26 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 4, ptr %26, !tbaa !2
  %27 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %25, ptr %27, !tbaa !2
  %28 = addrspacecast ptr %3 to ptr addrspace(1)
  %29 = load i16, ptr addrspace(1) %28, !tbaa !2
  %30 = getelementptr i8, ptr addrspace(1) %28, i16 2
  %31 = load i16, ptr addrspace(1) %30, !tbaa !2
  %32 = getelementptr i8, ptr addrspace(1) %28, i16 4
  %33 = load ptr addrspace(1), ptr addrspace(1) %32, !tbaa !2
  %34 = addrspacecast ptr %9 to ptr addrspace(1)
  store i16 4, ptr %2, !tbaa !2
  %35 = getelementptr inbounds i8, ptr %2, i16 2
  store i16 4, ptr %35, !tbaa !2
  %36 = getelementptr inbounds i8, ptr %2, i16 4
  store ptr addrspace(1) %34, ptr %36, !tbaa !2
  %37 = addrspacecast ptr %2 to ptr addrspace(1)
  %38 = load i16, ptr addrspace(1) %37, !tbaa !2
  %39 = getelementptr i8, ptr addrspace(1) %37, i16 2
  %40 = load i16, ptr addrspace(1) %39, !tbaa !2
  %41 = getelementptr i8, ptr addrspace(1) %37, i16 4
  %42 = load ptr addrspace(1), ptr addrspace(1) %41, !tbaa !2
  %43 = addrspacecast ptr %6 to ptr addrspace(1)
  store i16 4, ptr %1, !tbaa !2
  %44 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 4, ptr %44, !tbaa !2
  %45 = getelementptr inbounds i8, ptr %1, i16 4
  store ptr addrspace(1) %43, ptr %45, !tbaa !2
  %46 = addrspacecast ptr %1 to ptr addrspace(1)
  %47 = load i16, ptr addrspace(1) %46, !tbaa !2
  %48 = getelementptr i8, ptr addrspace(1) %46, i16 2
  %49 = load i16, ptr addrspace(1) %48, !tbaa !2
  %50 = getelementptr i8, ptr addrspace(1) %46, i16 4
  %51 = load ptr addrspace(1), ptr addrspace(1) %50, !tbaa !2
  %52 = call cc 1005 addrspace(1) i16 @sum_three(i16 %29, i16 %31, ptr addrspace(1) %33, i16 %38, i16 %40, ptr addrspace(1) %42, i16 %47, i16 %49, ptr addrspace(1) %51)
  store i16 %52, ptr %0, !tbaa !2
  %53 = load i16, ptr %0, !tbaa !2
  %54 = icmp eq i16 %53, 1110
  br i1 %54, label %b2, label %b3

b2:
  %55 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %55)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b4

b3:
  %56 = getelementptr i8, ptr @$str2, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %56)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b4

b4:
  %57 = load i16, ptr %0, !tbaa !2
  ret i16 %57
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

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
!9 = !{i16 0, i16 -32768}
!10 = !{i16 0, i16 -32768}
!11 = !{i16 0, i16 -32768}
!12 = !{!"branch_weights", i32 1, i32 1048575}
!13 = !{!"branch_weights", i32 1048575, i32 1}
