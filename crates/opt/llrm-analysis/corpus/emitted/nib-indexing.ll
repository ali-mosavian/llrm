target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [10 x i8] c"\08\00\03\00\03\00abc\00"

define internal cc 1005 i16 @arr(i16 %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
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
  %8 = icmp ult i16 %0, 4
  br i1 %8, label %b3, label %b2, !prof !12

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %9 = sub i16 %0, 0
  %10 = getelementptr inbounds i16, ptr %3, i16 %9
  store i16 9, ptr %10, !tbaa !2
  %11 = icmp ult i16 %0, 4
  br i1 %11, label %b4, label %b2, !prof !12

b4:
  %12 = sub i16 %0, 0
  %13 = getelementptr inbounds i16, ptr %3, i16 %12
  %14 = load i16, ptr %13, !tbaa !2
  ret i16 %14
}

define internal cc 1005 i16 @vecx(ptr addrspace(1) nocapture %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = load ptr, ptr addrspace(1) %0
  %3 = getelementptr i8, ptr %2, i16 -4
  %4 = load i16, ptr %3
  %5 = icmp ult i16 %1, %4
  br i1 %5, label %b3, label %b2, !prof !12

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %6 = mul i16 %1, 2
  %7 = getelementptr inbounds i8, ptr %2, i16 %6
  store i16 5, ptr %7
  %8 = load ptr, ptr addrspace(1) %0
  %9 = getelementptr i8, ptr %8, i16 -4
  %10 = load i16, ptr %9
  %11 = icmp ult i16 %1, %10
  br i1 %11, label %b4, label %b2, !prof !12

b4:
  %12 = mul i16 %1, 2
  %13 = getelementptr inbounds i8, ptr %8, i16 %12
  %14 = load i16, ptr %13
  ret i16 %14
}

define internal cc 1005 i8 @text(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2, i16 %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca [8 x i8]
  store i16 %0, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %1, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %2, ptr %6, !tbaa !2
  %7 = addrspacecast ptr %4 to ptr addrspace(1)
  %8 = load i16, ptr addrspace(1) %7, !tbaa !2
  %9 = icmp ult i16 %3, %8
  br i1 %9, label %b3, label %b2, !prof !12

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %10 = getelementptr i8, ptr addrspace(1) %7, i16 4
  %11 = load ptr addrspace(1), ptr addrspace(1) %10, !tbaa !2
  %12 = getelementptr inbounds i8, ptr addrspace(1) %11, i16 %3
  %13 = load i8, ptr addrspace(1) %12
  ret i8 %13
}

define internal cc 1005 i16 @field(ptr addrspace(1) nonnull dereferenceable(8) noalias nocapture %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = icmp ult i16 %1, 4
  br i1 %2, label %b3, label %b2, !prof !12

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %3 = mul i16 %1, 2
  %4 = getelementptr inbounds i8, ptr addrspace(1) %0, i16 %3
  store i16 7, ptr addrspace(1) %4
  %5 = icmp ult i16 %1, 4
  br i1 %5, label %b4, label %b2, !prof !12

b4:
  %6 = mul i16 %1, 2
  %7 = getelementptr inbounds i8, ptr addrspace(1) %0, i16 %6
  %8 = load i16, ptr addrspace(1) %7
  ret i16 %8
}

define internal cc 1005 i16 @grid(ptr addrspace(1) nonnull dereferenceable(12) noalias nocapture %0, i16 %1, i16 %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = icmp ult i16 %1, 2
  br i1 %3, label %b3, label %b2, !prof !12

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %4 = icmp ult i16 %2, 3
  br i1 %4, label %b4, label %b2, !prof !12

b4:
  %5 = mul i16 %1, 3
  %6 = mul i16 %2, 1
  %7 = add i16 %5, %6
  %8 = mul i16 %7, 2
  %9 = getelementptr inbounds i8, ptr addrspace(1) %0, i16 %8
  store i16 3, ptr addrspace(1) %9
  %10 = icmp ult i16 %1, 2
  br i1 %10, label %b5, label %b2, !prof !12

b5:
  %11 = icmp ult i16 %2, 3
  br i1 %11, label %b6, label %b2, !prof !12

b6:
  %12 = mul i16 %1, 3
  %13 = mul i16 %2, 1
  %14 = add i16 %12, %13
  %15 = mul i16 %14, 2
  %16 = getelementptr inbounds i8, ptr addrspace(1) %0, i16 %15
  %17 = load i16, ptr addrspace(1) %16
  ret i16 %17
}

define internal cc 1005 i16 @view(i16 %0, i16 %1, ptr addrspace(1) noalias nocapture %2, i16 %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca [8 x i8]
  store i16 %0, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %1, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %2, ptr %6, !tbaa !2
  %7 = addrspacecast ptr %4 to ptr addrspace(1)
  %8 = load i16, ptr addrspace(1) %7, !tbaa !2, !range !9
  %9 = icmp ult i16 %3, %8
  br i1 %9, label %b3, label %b2, !prof !12

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %10 = getelementptr i8, ptr addrspace(1) %7, i16 4
  %11 = load ptr addrspace(1), ptr addrspace(1) %10, !tbaa !2
  %12 = mul i16 %3, 2
  %13 = getelementptr inbounds i8, ptr addrspace(1) %11, i16 %12
  store i16 1, ptr addrspace(1) %13
  %14 = load i16, ptr addrspace(1) %7, !tbaa !2, !range !10
  %15 = icmp ult i16 %3, %14
  br i1 %15, label %b4, label %b2, !prof !12

b4:
  %16 = getelementptr i8, ptr addrspace(1) %7, i16 4
  %17 = load ptr addrspace(1), ptr addrspace(1) %16, !tbaa !2
  %18 = mul i16 %3, 2
  %19 = getelementptr inbounds i8, ptr addrspace(1) %17, i16 %18
  %20 = load i16, ptr addrspace(1) %19
  ret i16 %20
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i8
  %1 = alloca [8 x i8]
  %2 = alloca i16
  %3 = alloca [8 x i8]
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca [6 x i8]
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca i16
  %10 = alloca [12 x i8]
  %11 = alloca [8 x i8]
  %12 = alloca ptr
  %13 = getelementptr i8, ptr @$str1, i16 6
  %14 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %13, i16 3, i16 2)
  %15 = getelementptr inbounds i8, ptr %14, i16 0
  store i16 1, ptr %15
  %16 = getelementptr inbounds i8, ptr %14, i16 2
  store i16 2, ptr %16
  %17 = getelementptr inbounds i8, ptr %14, i16 4
  store i16 3, ptr %17
  store ptr %14, ptr %12, !tbaa !2
  store i16 1, ptr %11, !tbaa !2
  %18 = getelementptr inbounds i8, ptr %11, i16 2
  store i16 2, ptr %18, !tbaa !2
  %19 = getelementptr inbounds i8, ptr %11, i16 4
  store i16 3, ptr %19, !tbaa !2
  %20 = getelementptr inbounds i8, ptr %11, i16 6
  store i16 4, ptr %20, !tbaa !2
  store i16 2, ptr %7, !tbaa !2
  store i16 3, ptr %8, !tbaa !2
  store i16 6, ptr %9, !tbaa !2
  %21 = getelementptr inbounds i16, ptr %10, i16 0
  store i16 1, ptr %21, !tbaa !2
  %22 = getelementptr inbounds i16, ptr %10, i16 1
  store i16 2, ptr %22, !tbaa !2
  %23 = getelementptr inbounds i16, ptr %10, i16 2
  store i16 3, ptr %23, !tbaa !2
  %24 = getelementptr inbounds i16, ptr %10, i16 3
  store i16 4, ptr %24, !tbaa !2
  %25 = getelementptr inbounds i16, ptr %10, i16 4
  store i16 5, ptr %25, !tbaa !2
  %26 = getelementptr inbounds i16, ptr %10, i16 5
  store i16 6, ptr %26, !tbaa !2
  store i16 3, ptr %4, !tbaa !2
  store i16 3, ptr %5, !tbaa !2
  %27 = getelementptr inbounds i16, ptr %6, i16 0
  store i16 1, ptr %27, !tbaa !2
  %28 = getelementptr inbounds i16, ptr %6, i16 1
  store i16 2, ptr %28, !tbaa !2
  %29 = getelementptr inbounds i16, ptr %6, i16 2
  store i16 3, ptr %29, !tbaa !2
  %30 = call cc 1005 addrspace(1) i16 @arr(i16 1)
  %31 = addrspacecast ptr %12 to ptr addrspace(1)
  %32 = call cc 1005 addrspace(1) i16 @vecx(ptr addrspace(1) %31, i16 1)
  %33 = add i16 %30, %32
  %34 = addrspacecast ptr %11 to ptr addrspace(1)
  %35 = call cc 1005 addrspace(1) i16 @field(ptr addrspace(1) %34, i16 1)
  %36 = add i16 %33, %35
  %37 = addrspacecast ptr %10 to ptr addrspace(1)
  %38 = call cc 1005 addrspace(1) i16 @grid(ptr addrspace(1) %37, i16 1, i16 2)
  %39 = add i16 %36, %38
  %40 = addrspacecast ptr %6 to ptr addrspace(1)
  store i16 3, ptr %3, !tbaa !2
  %41 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 3, ptr %41, !tbaa !2
  %42 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %40, ptr %42, !tbaa !2
  %43 = addrspacecast ptr %3 to ptr addrspace(1)
  %44 = load i16, ptr addrspace(1) %43, !tbaa !2
  %45 = getelementptr i8, ptr addrspace(1) %43, i16 2
  %46 = load i16, ptr addrspace(1) %45, !tbaa !2
  %47 = getelementptr i8, ptr addrspace(1) %43, i16 4
  %48 = load ptr addrspace(1), ptr addrspace(1) %47, !tbaa !2
  %49 = call cc 1005 addrspace(1) i16 @view(i16 %44, i16 %46, ptr addrspace(1) %48, i16 1)
  %50 = add i16 %39, %49
  store i16 %50, ptr %2, !tbaa !2
  %51 = load i16, ptr %2, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %51)
  call cc 1005 addrspace(1) void @N$PN()
  %52 = getelementptr i8, ptr @$str2, i16 6
  %53 = getelementptr i8, ptr %52, i16 -4
  %54 = load i16, ptr %53
  %55 = addrspacecast ptr %52 to ptr addrspace(1)
  store i16 %54, ptr %1, !tbaa !2
  %56 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 %54, ptr %56, !tbaa !2
  %57 = getelementptr inbounds i8, ptr %1, i16 4
  store ptr addrspace(1) %55, ptr %57, !tbaa !2
  %58 = addrspacecast ptr %1 to ptr addrspace(1)
  %59 = load i16, ptr addrspace(1) %58, !tbaa !2
  %60 = getelementptr i8, ptr addrspace(1) %58, i16 2
  %61 = load i16, ptr addrspace(1) %60, !tbaa !2
  %62 = getelementptr i8, ptr addrspace(1) %58, i16 4
  %63 = load ptr addrspace(1), ptr addrspace(1) %62, !tbaa !2
  %64 = call cc 1005 addrspace(1) i8 @text(i16 %59, i16 %61, ptr addrspace(1) %63, i16 1)
  store i8 %64, ptr %0, !tbaa !2
  %65 = load i8, ptr %0, !tbaa !2
  call cc 1005 addrspace(1) void @N$PC(i8 zeroext %65)
  call cc 1005 addrspace(1) void @N$PN()
  %66 = load ptr, ptr %12, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %66)
  ret i16 0
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PC(i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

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
