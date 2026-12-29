target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 i32 @total(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca i16
  %4 = alloca i32
  %5 = alloca [8 x i8]
  store i16 %0, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %1, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %2, ptr %7, !tbaa !2
  %8 = addrspacecast ptr %5 to ptr addrspace(1)
  store i32 0, ptr %4, !tbaa !2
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
  %14 = mul i16 %10, 10
  %15 = getelementptr inbounds i8, ptr addrspace(1) %13, i16 %14
  %16 = load i32, ptr %4, !tbaa !2
  %17 = getelementptr i8, ptr addrspace(1) %15, i16 2
  %18 = load i32, ptr addrspace(1) %17
  %19 = add i32 %16, %18
  store i32 %19, ptr %4, !tbaa !2
  br label %b4

b4:
  %20 = load i16, ptr %3, !tbaa !2
  %21 = add i16 %20, 1
  store i16 %21, ptr %3, !tbaa !2
  br label %b2

b5:
  %22 = load i32, ptr %4, !tbaa !2
  ret i32 %22
}

define internal cc 1005 i32 @update(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca [8 x i8]
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca [50 x i8]
  %8 = alloca [8 x i8]
  store i16 %0, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 %1, ptr %9, !tbaa !2
  %10 = getelementptr inbounds i8, ptr %8, i16 4
  store ptr addrspace(1) %2, ptr %10, !tbaa !2
  %11 = addrspacecast ptr %8 to ptr addrspace(1)
  store i16 5, ptr %5, !tbaa !2
  store i16 5, ptr %6, !tbaa !2
  %12 = load i16, ptr addrspace(1) %11, !tbaa !2, !range !9
  %13 = icmp ult i16 0, %12
  br i1 %13, label %b3, label %b2, !prof !20

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %14 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %15 = load ptr addrspace(1), ptr addrspace(1) %14, !tbaa !2
  %16 = getelementptr inbounds i8, ptr addrspace(1) %15, i16 0
  %17 = load i32, ptr addrspace(1) %16
  %18 = load i16, ptr addrspace(1) %11, !tbaa !2, !range !10
  %19 = icmp ult i16 1, %18
  br i1 %19, label %b4, label %b2, !prof !20

b4:
  %20 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %21 = load ptr addrspace(1), ptr addrspace(1) %20, !tbaa !2
  %22 = getelementptr inbounds i8, ptr addrspace(1) %21, i16 4
  %23 = load i32, ptr addrspace(1) %22
  %24 = getelementptr inbounds [10 x i8], ptr %7, i16 0
  store i16 0, ptr %24, !tbaa !2
  %25 = getelementptr inbounds [10 x i8], ptr %7, i16 0
  %26 = getelementptr inbounds i8, ptr %25, i16 2
  store i32 %17, ptr %26, !tbaa !2
  %27 = getelementptr inbounds [10 x i8], ptr %7, i16 0
  %28 = getelementptr inbounds i8, ptr %27, i16 6
  store i32 %23, ptr %28, !tbaa !2
  %29 = load i16, ptr addrspace(1) %11, !tbaa !2, !range !11
  %30 = icmp ult i16 1, %29
  br i1 %30, label %b5, label %b2, !prof !20

b5:
  %31 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %32 = load ptr addrspace(1), ptr addrspace(1) %31, !tbaa !2
  %33 = getelementptr inbounds i8, ptr addrspace(1) %32, i16 4
  %34 = load i32, ptr addrspace(1) %33
  %35 = load i16, ptr addrspace(1) %11, !tbaa !2, !range !12
  %36 = icmp ult i16 2, %35
  br i1 %36, label %b6, label %b2, !prof !20

b6:
  %37 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %38 = load ptr addrspace(1), ptr addrspace(1) %37, !tbaa !2
  %39 = getelementptr inbounds i8, ptr addrspace(1) %38, i16 8
  %40 = load i32, ptr addrspace(1) %39
  %41 = getelementptr inbounds [10 x i8], ptr %7, i16 1
  store i16 0, ptr %41, !tbaa !2
  %42 = getelementptr inbounds [10 x i8], ptr %7, i16 1
  %43 = getelementptr inbounds i8, ptr %42, i16 2
  store i32 %34, ptr %43, !tbaa !2
  %44 = getelementptr inbounds [10 x i8], ptr %7, i16 1
  %45 = getelementptr inbounds i8, ptr %44, i16 6
  store i32 %40, ptr %45, !tbaa !2
  %46 = load i16, ptr addrspace(1) %11, !tbaa !2, !range !13
  %47 = icmp ult i16 2, %46
  br i1 %47, label %b7, label %b2, !prof !20

b7:
  %48 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %49 = load ptr addrspace(1), ptr addrspace(1) %48, !tbaa !2
  %50 = getelementptr inbounds i8, ptr addrspace(1) %49, i16 8
  %51 = load i32, ptr addrspace(1) %50
  %52 = load i16, ptr addrspace(1) %11, !tbaa !2, !range !14
  %53 = icmp ult i16 3, %52
  br i1 %53, label %b8, label %b2, !prof !20

b8:
  %54 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %55 = load ptr addrspace(1), ptr addrspace(1) %54, !tbaa !2
  %56 = getelementptr inbounds i8, ptr addrspace(1) %55, i16 12
  %57 = load i32, ptr addrspace(1) %56
  %58 = getelementptr inbounds [10 x i8], ptr %7, i16 2
  store i16 0, ptr %58, !tbaa !2
  %59 = getelementptr inbounds [10 x i8], ptr %7, i16 2
  %60 = getelementptr inbounds i8, ptr %59, i16 2
  store i32 %51, ptr %60, !tbaa !2
  %61 = getelementptr inbounds [10 x i8], ptr %7, i16 2
  %62 = getelementptr inbounds i8, ptr %61, i16 6
  store i32 %57, ptr %62, !tbaa !2
  %63 = load i16, ptr addrspace(1) %11, !tbaa !2, !range !15
  %64 = icmp ult i16 3, %63
  br i1 %64, label %b9, label %b2, !prof !20

b9:
  %65 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %66 = load ptr addrspace(1), ptr addrspace(1) %65, !tbaa !2
  %67 = getelementptr inbounds i8, ptr addrspace(1) %66, i16 12
  %68 = load i32, ptr addrspace(1) %67
  %69 = load i16, ptr addrspace(1) %11, !tbaa !2, !range !16
  %70 = icmp ult i16 4, %69
  br i1 %70, label %b10, label %b2, !prof !20

b10:
  %71 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %72 = load ptr addrspace(1), ptr addrspace(1) %71, !tbaa !2
  %73 = getelementptr inbounds i8, ptr addrspace(1) %72, i16 16
  %74 = load i32, ptr addrspace(1) %73
  %75 = getelementptr inbounds [10 x i8], ptr %7, i16 3
  store i16 0, ptr %75, !tbaa !2
  %76 = getelementptr inbounds [10 x i8], ptr %7, i16 3
  %77 = getelementptr inbounds i8, ptr %76, i16 2
  store i32 %68, ptr %77, !tbaa !2
  %78 = getelementptr inbounds [10 x i8], ptr %7, i16 3
  %79 = getelementptr inbounds i8, ptr %78, i16 6
  store i32 %74, ptr %79, !tbaa !2
  %80 = load i16, ptr addrspace(1) %11, !tbaa !2, !range !17
  %81 = icmp ult i16 4, %80
  br i1 %81, label %b11, label %b2, !prof !20

b11:
  %82 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %83 = load ptr addrspace(1), ptr addrspace(1) %82, !tbaa !2
  %84 = getelementptr inbounds i8, ptr addrspace(1) %83, i16 16
  %85 = load i32, ptr addrspace(1) %84
  %86 = load i16, ptr addrspace(1) %11, !tbaa !2, !range !18
  %87 = icmp ult i16 5, %86
  br i1 %87, label %b12, label %b2, !prof !20

b12:
  %88 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %89 = load ptr addrspace(1), ptr addrspace(1) %88, !tbaa !2
  %90 = getelementptr inbounds i8, ptr addrspace(1) %89, i16 20
  %91 = load i32, ptr addrspace(1) %90
  %92 = getelementptr inbounds [10 x i8], ptr %7, i16 4
  store i16 0, ptr %92, !tbaa !2
  %93 = getelementptr inbounds [10 x i8], ptr %7, i16 4
  %94 = getelementptr inbounds i8, ptr %93, i16 2
  store i32 %85, ptr %94, !tbaa !2
  %95 = getelementptr inbounds [10 x i8], ptr %7, i16 4
  %96 = getelementptr inbounds i8, ptr %95, i16 6
  store i32 %91, ptr %96, !tbaa !2
  store i16 0, ptr %4, !tbaa !2
  br label %b13

b13:
  %97 = load i16, ptr %4, !tbaa !2
  %98 = icmp ult i16 %97, 5
  br i1 %98, label %b14, label %b16

b14:
  %99 = sub i16 %97, 0
  %100 = getelementptr inbounds [10 x i8], ptr %7, i16 %99
  %101 = getelementptr inbounds i8, ptr %100, i16 2
  %102 = load i32, ptr %101, !tbaa !2
  %103 = sub i16 %97, 0
  %104 = getelementptr inbounds [10 x i8], ptr %7, i16 %103
  %105 = getelementptr inbounds i8, ptr %104, i16 6
  %106 = load i32, ptr %105, !tbaa !2
  %107 = add i32 %102, %106
  %108 = sub i16 %97, 0
  %109 = getelementptr inbounds [10 x i8], ptr %7, i16 %108
  %110 = getelementptr inbounds i8, ptr %109, i16 2
  store i32 %107, ptr %110, !tbaa !2
  br label %b15

b15:
  %111 = load i16, ptr %4, !tbaa !2
  %112 = add i16 %111, 1
  store i16 %112, ptr %4, !tbaa !2
  br label %b13

b16:
  %113 = addrspacecast ptr %7 to ptr addrspace(1)
  store i16 5, ptr %3, !tbaa !2
  %114 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 5, ptr %114, !tbaa !2
  %115 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %113, ptr %115, !tbaa !2
  %116 = addrspacecast ptr %3 to ptr addrspace(1)
  %117 = load i16, ptr addrspace(1) %116, !tbaa !2
  %118 = getelementptr i8, ptr addrspace(1) %116, i16 2
  %119 = load i16, ptr addrspace(1) %118, !tbaa !2
  %120 = getelementptr i8, ptr addrspace(1) %116, i16 4
  %121 = load ptr addrspace(1), ptr addrspace(1) %120, !tbaa !2
  %122 = call cc 1005 addrspace(1) i32 @total(i16 %117, i16 %119, ptr addrspace(1) %121)
  ret i32 %122
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca [24 x i8]
  store i16 6, ptr %1, !tbaa !2
  store i16 6, ptr %2, !tbaa !2
  %4 = getelementptr inbounds i32, ptr %3, i16 0
  store i32 1, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i32, ptr %3, i16 1
  store i32 2, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i32, ptr %3, i16 2
  store i32 3, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i32, ptr %3, i16 3
  store i32 4, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i32, ptr %3, i16 4
  store i32 5, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i32, ptr %3, i16 5
  store i32 6, ptr %9, !tbaa !2
  %10 = addrspacecast ptr %3 to ptr addrspace(1)
  store i16 6, ptr %0, !tbaa !2
  %11 = getelementptr inbounds i8, ptr %0, i16 2
  store i16 6, ptr %11, !tbaa !2
  %12 = getelementptr inbounds i8, ptr %0, i16 4
  store ptr addrspace(1) %10, ptr %12, !tbaa !2
  %13 = addrspacecast ptr %0 to ptr addrspace(1)
  %14 = load i16, ptr addrspace(1) %13, !tbaa !2
  %15 = getelementptr i8, ptr addrspace(1) %13, i16 2
  %16 = load i16, ptr addrspace(1) %15, !tbaa !2
  %17 = getelementptr i8, ptr addrspace(1) %13, i16 4
  %18 = load ptr addrspace(1), ptr addrspace(1) %17, !tbaa !2
  %19 = call cc 1005 addrspace(1) i32 @update(i16 %14, i16 %16, ptr addrspace(1) %18)
  ret i16 0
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
!9 = !{i16 0, i16 16384}
!10 = !{i16 0, i16 16384}
!11 = !{i16 0, i16 16384}
!12 = !{i16 0, i16 16384}
!13 = !{i16 0, i16 16384}
!14 = !{i16 0, i16 16384}
!15 = !{i16 0, i16 16384}
!16 = !{i16 0, i16 16384}
!17 = !{i16 0, i16 16384}
!18 = !{i16 0, i16 16384}
!19 = !{!"branch_weights", i32 1, i32 1048575}
!20 = !{!"branch_weights", i32 1048575, i32 1}
