target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 void @sort(i16 %0, i16 %1, ptr addrspace(1) noalias nocapture %2, i16 %3, i16 %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca i16
  %10 = alloca i16
  %11 = alloca [8 x i8]
  store i16 %0, ptr %11, !tbaa !2
  %12 = getelementptr inbounds i8, ptr %11, i16 2
  store i16 %1, ptr %12, !tbaa !2
  %13 = getelementptr inbounds i8, ptr %11, i16 4
  store ptr addrspace(1) %2, ptr %13, !tbaa !2
  %14 = addrspacecast ptr %11 to ptr addrspace(1)
  %15 = icmp sge i16 %3, %4
  br i1 %15, label %b2, label %b3

b2:
  ret void

b3:
  br label %b4

b4:
  %16 = load i16, ptr addrspace(1) %14, !tbaa !2, !range !9
  %17 = icmp ult i16 %4, %16
  br i1 %17, label %b6, label %b5, !prof !20

b5:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b6:
  %18 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %19 = load ptr addrspace(1), ptr addrspace(1) %18, !tbaa !2
  %20 = mul i16 %4, 2
  %21 = getelementptr inbounds i8, ptr addrspace(1) %19, i16 %20
  %22 = load i16, ptr addrspace(1) %21
  store i16 %22, ptr %10, !tbaa !2
  store i16 %3, ptr %9, !tbaa !2
  store i16 %3, ptr %8, !tbaa !2
  store i16 %4, ptr %7, !tbaa !2
  br label %b7

b7:
  %23 = load i16, ptr %8, !tbaa !2
  %24 = load i16, ptr %7, !tbaa !2
  %25 = icmp slt i16 %23, %24
  br i1 %25, label %b8, label %b10

b8:
  %26 = load i16, ptr %8, !tbaa !2
  %27 = load i16, ptr addrspace(1) %14, !tbaa !2, !range !10
  %28 = icmp ult i16 %26, %27
  br i1 %28, label %b14, label %b5, !prof !20

b9:
  %29 = load i16, ptr %8, !tbaa !2
  %30 = add nsw i16 %29, 1
  store i16 %30, ptr %8, !tbaa !2
  br label %b7

b10:
  %31 = load i16, ptr %9, !tbaa !2
  %32 = load i16, ptr addrspace(1) %14, !tbaa !2, !range !15
  %33 = icmp ult i16 %31, %32
  br i1 %33, label %b19, label %b5, !prof !20

b11:
  %34 = load i16, ptr %9, !tbaa !2
  %35 = load i16, ptr addrspace(1) %14, !tbaa !2, !range !11
  %36 = icmp ult i16 %34, %35
  br i1 %36, label %b15, label %b5, !prof !20

b12:
  br label %b13

b13:
  br label %b9

b14:
  %37 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %38 = load ptr addrspace(1), ptr addrspace(1) %37, !tbaa !2
  %39 = mul i16 %26, 2
  %40 = getelementptr inbounds i8, ptr addrspace(1) %38, i16 %39
  %41 = load i16, ptr addrspace(1) %40
  %42 = load i16, ptr %10, !tbaa !2
  %43 = icmp slt i16 %41, %42
  br i1 %43, label %b11, label %b12

b15:
  %44 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %45 = load ptr addrspace(1), ptr addrspace(1) %44, !tbaa !2
  %46 = mul i16 %34, 2
  %47 = getelementptr inbounds i8, ptr addrspace(1) %45, i16 %46
  %48 = load i16, ptr addrspace(1) %47
  store i16 %48, ptr %6, !tbaa !2
  %49 = load i16, ptr %9, !tbaa !2
  %50 = load i16, ptr addrspace(1) %14, !tbaa !2, !range !12
  %51 = icmp ult i16 %49, %50
  br i1 %51, label %b16, label %b5, !prof !20

b16:
  %52 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %53 = load ptr addrspace(1), ptr addrspace(1) %52, !tbaa !2
  %54 = mul i16 %49, 2
  %55 = getelementptr inbounds i8, ptr addrspace(1) %53, i16 %54
  %56 = load i16, ptr %8, !tbaa !2
  %57 = load i16, ptr addrspace(1) %14, !tbaa !2, !range !13
  %58 = icmp ult i16 %56, %57
  br i1 %58, label %b17, label %b5, !prof !20

b17:
  %59 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %60 = load ptr addrspace(1), ptr addrspace(1) %59, !tbaa !2
  %61 = mul i16 %56, 2
  %62 = getelementptr inbounds i8, ptr addrspace(1) %60, i16 %61
  %63 = load i16, ptr addrspace(1) %62
  store i16 %63, ptr addrspace(1) %55
  %64 = load i16, ptr %8, !tbaa !2
  %65 = load i16, ptr addrspace(1) %14, !tbaa !2, !range !14
  %66 = icmp ult i16 %64, %65
  br i1 %66, label %b18, label %b5, !prof !20

b18:
  %67 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %68 = load ptr addrspace(1), ptr addrspace(1) %67, !tbaa !2
  %69 = mul i16 %64, 2
  %70 = getelementptr inbounds i8, ptr addrspace(1) %68, i16 %69
  %71 = load i16, ptr %6, !tbaa !2
  store i16 %71, ptr addrspace(1) %70
  %72 = load i16, ptr %9, !tbaa !2
  %73 = add i16 %72, 1
  store i16 %73, ptr %9, !tbaa !2
  br label %b13

b19:
  %74 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %75 = load ptr addrspace(1), ptr addrspace(1) %74, !tbaa !2
  %76 = mul i16 %31, 2
  %77 = getelementptr inbounds i8, ptr addrspace(1) %75, i16 %76
  %78 = load i16, ptr addrspace(1) %77
  store i16 %78, ptr %5, !tbaa !2
  %79 = load i16, ptr %9, !tbaa !2
  %80 = load i16, ptr addrspace(1) %14, !tbaa !2, !range !16
  %81 = icmp ult i16 %79, %80
  br i1 %81, label %b20, label %b5, !prof !20

b20:
  %82 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %83 = load ptr addrspace(1), ptr addrspace(1) %82, !tbaa !2
  %84 = mul i16 %79, 2
  %85 = getelementptr inbounds i8, ptr addrspace(1) %83, i16 %84
  %86 = load i16, ptr addrspace(1) %14, !tbaa !2, !range !17
  %87 = icmp ult i16 %4, %86
  br i1 %87, label %b21, label %b5, !prof !20

b21:
  %88 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %89 = load ptr addrspace(1), ptr addrspace(1) %88, !tbaa !2
  %90 = mul i16 %4, 2
  %91 = getelementptr inbounds i8, ptr addrspace(1) %89, i16 %90
  %92 = load i16, ptr addrspace(1) %91
  store i16 %92, ptr addrspace(1) %85
  %93 = load i16, ptr addrspace(1) %14, !tbaa !2, !range !18
  %94 = icmp ult i16 %4, %93
  br i1 %94, label %b22, label %b5, !prof !20

b22:
  %95 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %96 = load ptr addrspace(1), ptr addrspace(1) %95, !tbaa !2
  %97 = mul i16 %4, 2
  %98 = getelementptr inbounds i8, ptr addrspace(1) %96, i16 %97
  %99 = load i16, ptr %5, !tbaa !2
  store i16 %99, ptr addrspace(1) %98
  %100 = load i16, ptr addrspace(1) %14, !tbaa !2
  %101 = getelementptr i8, ptr addrspace(1) %14, i16 2
  %102 = load i16, ptr addrspace(1) %101, !tbaa !2
  %103 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %104 = load ptr addrspace(1), ptr addrspace(1) %103, !tbaa !2
  %105 = load i16, ptr %9, !tbaa !2
  %106 = sub i16 %105, 1
  call cc 1005 addrspace(1) void @sort(i16 %100, i16 %102, ptr addrspace(1) %104, i16 %3, i16 %106)
  %107 = load i16, ptr addrspace(1) %14, !tbaa !2
  %108 = getelementptr i8, ptr addrspace(1) %14, i16 2
  %109 = load i16, ptr addrspace(1) %108, !tbaa !2
  %110 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %111 = load ptr addrspace(1), ptr addrspace(1) %110, !tbaa !2
  %112 = load i16, ptr %9, !tbaa !2
  %113 = add i16 %112, 1
  call cc 1005 addrspace(1) void @sort(i16 %107, i16 %109, ptr addrspace(1) %111, i16 %113, i16 %4)
  ret void
}

define internal cc 1005 i32 @bench_quicksort(i16 %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca [8 x i8]
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i32
  %9 = alloca i32
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca i16
  %13 = alloca i16
  %14 = alloca [2048 x i8]
  %15 = alloca i16
  store i16 0, ptr %15, !tbaa !2
  store i16 1024, ptr %12, !tbaa !2
  store i16 1024, ptr %13, !tbaa !2
  store i16 0, ptr %11, !tbaa !2
  store i16 1024, ptr %10, !tbaa !2
  br label %b2

b2:
  %16 = load i16, ptr %11, !tbaa !2
  %17 = load i16, ptr %10, !tbaa !2
  %18 = icmp slt i16 %16, %17
  br i1 %18, label %b3, label %b5

b3:
  %19 = load i16, ptr %11, !tbaa !2
  %20 = load i16, ptr %15, !tbaa !2
  %21 = sub i16 %19, 0
  %22 = getelementptr inbounds i16, ptr %14, i16 %21
  store i16 %20, ptr %22, !tbaa !2
  br label %b4

b4:
  %23 = load i16, ptr %11, !tbaa !2
  %24 = add nsw i16 %23, 1
  store i16 %24, ptr %11, !tbaa !2
  br label %b2

b5:
  %25 = zext i16 %0 to i32
  store i32 %25, ptr %9, !tbaa !2
  store i32 0, ptr %8, !tbaa !2
  store i16 0, ptr %7, !tbaa !2
  store i16 1024, ptr %6, !tbaa !2
  br label %b6

b6:
  %26 = load i16, ptr %7, !tbaa !2
  %27 = load i16, ptr %6, !tbaa !2
  %28 = icmp slt i16 %26, %27
  br i1 %28, label %b7, label %b9

b7:
  %29 = load i32, ptr %9, !tbaa !2
  %30 = mul i32 %29, 25173
  %31 = add i32 %30, 13849
  %32 = and i32 %31, 65535
  store i32 %32, ptr %9, !tbaa !2
  %33 = load i16, ptr %7, !tbaa !2
  %34 = icmp ult i16 %33, 1024
  br i1 %34, label %b11, label %b10, !prof !20

b8:
  %35 = load i16, ptr %7, !tbaa !2
  %36 = add nsw i16 %35, 1
  store i16 %36, ptr %7, !tbaa !2
  br label %b6

b9:
  %37 = addrspacecast ptr %14 to ptr addrspace(1)
  store i16 1024, ptr %5, !tbaa !2
  %38 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 1024, ptr %38, !tbaa !2
  %39 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %37, ptr %39, !tbaa !2
  %40 = addrspacecast ptr %5 to ptr addrspace(1)
  %41 = load i16, ptr addrspace(1) %40, !tbaa !2
  %42 = getelementptr i8, ptr addrspace(1) %40, i16 2
  %43 = load i16, ptr addrspace(1) %42, !tbaa !2
  %44 = getelementptr i8, ptr addrspace(1) %40, i16 4
  %45 = load ptr addrspace(1), ptr addrspace(1) %44, !tbaa !2
  call cc 1005 addrspace(1) void @sort(i16 %41, i16 %43, ptr addrspace(1) %45, i16 0, i16 1023)
  store i16 1, ptr %4, !tbaa !2
  store i16 1024, ptr %3, !tbaa !2
  br label %b12

b10:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b11:
  %46 = load i32, ptr %9, !tbaa !2
  %47 = and i32 %46, 32767
  %48 = trunc i32 %47 to i16
  %49 = sub i16 %33, 0
  %50 = getelementptr inbounds i16, ptr %14, i16 %49
  store i16 %48, ptr %50, !tbaa !2
  br label %b8

b12:
  %51 = load i16, ptr %4, !tbaa !2
  %52 = load i16, ptr %3, !tbaa !2
  %53 = icmp slt i16 %51, %52
  br i1 %53, label %b13, label %b15

b13:
  %54 = load i16, ptr %4, !tbaa !2
  %55 = sub i16 %54, 1
  %56 = icmp ult i16 %55, 1024
  br i1 %56, label %b19, label %b10, !prof !20

b14:
  %57 = load i16, ptr %4, !tbaa !2
  %58 = add nsw i16 %57, 1
  store i16 %58, ptr %4, !tbaa !2
  br label %b12

b15:
  store i16 0, ptr %2, !tbaa !2
  store i16 1024, ptr %1, !tbaa !2
  br label %b21

b16:
  ret i32 -1

b17:
  br label %b18

b18:
  br label %b14

b19:
  %59 = sub i16 %55, 0
  %60 = getelementptr inbounds i16, ptr %14, i16 %59
  %61 = load i16, ptr %60, !tbaa !2
  %62 = load i16, ptr %4, !tbaa !2
  %63 = icmp ult i16 %62, 1024
  br i1 %63, label %b20, label %b10, !prof !20

b20:
  %64 = sub i16 %62, 0
  %65 = getelementptr inbounds i16, ptr %14, i16 %64
  %66 = load i16, ptr %65, !tbaa !2
  %67 = icmp sgt i16 %61, %66
  br i1 %67, label %b16, label %b17

b21:
  %68 = load i16, ptr %2, !tbaa !2
  %69 = load i16, ptr %1, !tbaa !2
  %70 = icmp slt i16 %68, %69
  br i1 %70, label %b22, label %b24

b22:
  %71 = load i32, ptr %8, !tbaa !2
  %72 = load i16, ptr %2, !tbaa !2
  %73 = icmp ult i16 %72, 1024
  br i1 %73, label %b25, label %b10, !prof !20

b23:
  %74 = load i16, ptr %2, !tbaa !2
  %75 = add nsw i16 %74, 1
  store i16 %75, ptr %2, !tbaa !2
  br label %b21

b24:
  %76 = load i32, ptr %8, !tbaa !2
  ret i32 %76

b25:
  %77 = sub i16 %72, 0
  %78 = getelementptr inbounds i16, ptr %14, i16 %77
  %79 = load i16, ptr %78, !tbaa !2
  %80 = sext i16 %79 to i32
  %81 = load i16, ptr %2, !tbaa !2
  %82 = and i16 %81, 15
  %83 = add i16 %82, 1
  %84 = sext i16 %83 to i32
  %85 = mul i32 %80, %84
  %86 = add i32 %71, %85
  store i32 %86, ptr %8, !tbaa !2
  br label %b23
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i32
  %1 = call cc 1005 addrspace(1) i32 @bench_quicksort(i16 1)
  store i32 %1, ptr %0, !tbaa !2
  %2 = load i32, ptr %0, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI4(i32 %2)
  call cc 1005 addrspace(1) void @N$PN()
  ret i16 0
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI4(i32) addrspace(1) memory(inaccessiblemem: readwrite)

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
!12 = !{i16 0, i16 -32768}
!13 = !{i16 0, i16 -32768}
!14 = !{i16 0, i16 -32768}
!15 = !{i16 0, i16 -32768}
!16 = !{i16 0, i16 -32768}
!17 = !{i16 0, i16 -32768}
!18 = !{i16 0, i16 -32768}
!19 = !{!"branch_weights", i32 1, i32 1048575}
!20 = !{!"branch_weights", i32 1048575, i32 1}
