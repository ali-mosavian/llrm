target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [12 x i8] c"\08\00\05\00\05\00north\00"
@$str2 = internal constant [11 x i8] c"\08\00\04\00\04\00east\00"
@$str3 = internal constant [16 x i8] c"\08\00\09\00\09\00southwest\00"
@$str4 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"

define internal cc 1005 void @longer(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly %3, i16 %4, i16 %5, ptr addrspace(1) noalias readonly %6) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %7 = alloca [8 x i8]
  %8 = alloca [8 x i8]
  store i16 %1, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 %2, ptr %9, !tbaa !2
  %10 = getelementptr inbounds i8, ptr %8, i16 4
  store ptr addrspace(1) %3, ptr %10, !tbaa !2
  %11 = addrspacecast ptr %8 to ptr addrspace(1)
  store i16 %4, ptr %7, !tbaa !2
  %12 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %5, ptr %12, !tbaa !2
  %13 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %6, ptr %13, !tbaa !2
  %14 = addrspacecast ptr %7 to ptr addrspace(1)
  %15 = load i16, ptr addrspace(1) %11
  %16 = load i16, ptr addrspace(1) %14
  %17 = icmp uge i16 %15, %16
  br i1 %17, label %b2, label %b3

b2:
  %18 = load i16, ptr addrspace(1) %11, !tbaa !2
  store i16 %18, ptr addrspace(1) %0
  %19 = getelementptr i8, ptr addrspace(1) %11, i16 2
  %20 = load i16, ptr addrspace(1) %19, !tbaa !2
  %21 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %20, ptr addrspace(1) %21
  %22 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %23 = load ptr addrspace(1), ptr addrspace(1) %22, !tbaa !2
  %24 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr addrspace(1) %23, ptr addrspace(1) %24
  ret void

b3:
  br label %b4

b4:
  %25 = load i16, ptr addrspace(1) %14, !tbaa !2
  store i16 %25, ptr addrspace(1) %0
  %26 = getelementptr i8, ptr addrspace(1) %14, i16 2
  %27 = load i16, ptr addrspace(1) %26, !tbaa !2
  %28 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %27, ptr addrspace(1) %28
  %29 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %30 = load ptr addrspace(1), ptr addrspace(1) %29, !tbaa !2
  %31 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr addrspace(1) %30, ptr addrspace(1) %31
  ret void
}

define internal cc 1005 void @add_into(ptr addrspace(1) nonnull dereferenceable(2) noalias nocapture %0, ptr addrspace(1) nonnull dereferenceable(2) readonly noalias nocapture %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = load i16, ptr addrspace(1) %0
  %3 = load i16, ptr addrspace(1) %1
  %4 = add i16 %2, %3
  store i16 %4, ptr addrspace(1) %0
  ret void
}

define internal cc 1005 void @Bag.tally(ptr addrspace(1) nonnull dereferenceable(4) noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i16
  %2 = alloca [8 x i8]
  %3 = load ptr, ptr addrspace(1) %0
  %4 = getelementptr i8, ptr %3, i16 -4
  %5 = load i16, ptr %4
  %6 = addrspacecast ptr %3 to ptr addrspace(1)
  store i16 %5, ptr %2, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %2, i16 2
  store i16 %5, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %2, i16 4
  store ptr addrspace(1) %6, ptr %8, !tbaa !2
  %9 = addrspacecast ptr %2 to ptr addrspace(1)
  %10 = load i16, ptr addrspace(1) %9
  store i16 0, ptr %1, !tbaa !2
  br label %b2

b2:
  %11 = load i16, ptr %1, !tbaa !2
  %12 = icmp ult i16 %11, %10
  br i1 %12, label %b3, label %b5

b3:
  %13 = getelementptr i8, ptr addrspace(1) %9, i16 4
  %14 = load ptr addrspace(1), ptr addrspace(1) %13, !tbaa !2
  %15 = mul i16 %11, 2
  %16 = getelementptr inbounds i8, ptr addrspace(1) %14, i16 %15
  %17 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %18 = load i16, ptr addrspace(1) %17
  %19 = load i16, ptr addrspace(1) %16
  %20 = add i16 %18, %19
  %21 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %20, ptr addrspace(1) %21
  br label %b4

b4:
  %22 = load i16, ptr %1, !tbaa !2
  %23 = add i16 %22, 1
  store i16 %23, ptr %1, !tbaa !2
  br label %b2

b5:
  ret void
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca ptr
  %4 = alloca [4 x i8]
  %5 = alloca [4 x i8]
  %6 = alloca [8 x i8]
  %7 = alloca [8 x i8]
  %8 = alloca [8 x i8]
  %9 = alloca [8 x i8]
  %10 = alloca [8 x i8]
  %11 = alloca ptr
  %12 = alloca ptr
  %13 = alloca ptr
  %14 = getelementptr i8, ptr @$str1, i16 6
  store ptr %14, ptr %13, !tbaa !2
  %15 = getelementptr i8, ptr @$str2, i16 6
  store ptr %15, ptr %12, !tbaa !2
  %16 = getelementptr i8, ptr @$str3, i16 6
  store ptr %16, ptr %11, !tbaa !2
  %17 = addrspacecast ptr %10 to ptr addrspace(1)
  %18 = addrspacecast ptr %9 to ptr addrspace(1)
  %19 = load ptr, ptr %13, !tbaa !2
  %20 = getelementptr i8, ptr %19, i16 -4
  %21 = load i16, ptr %20
  %22 = addrspacecast ptr %19 to ptr addrspace(1)
  store i16 %21, ptr %8, !tbaa !2
  %23 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 %21, ptr %23, !tbaa !2
  %24 = getelementptr inbounds i8, ptr %8, i16 4
  store ptr addrspace(1) %22, ptr %24, !tbaa !2
  %25 = addrspacecast ptr %8 to ptr addrspace(1)
  %26 = load i16, ptr addrspace(1) %25, !tbaa !2
  %27 = getelementptr i8, ptr addrspace(1) %25, i16 2
  %28 = load i16, ptr addrspace(1) %27, !tbaa !2
  %29 = getelementptr i8, ptr addrspace(1) %25, i16 4
  %30 = load ptr addrspace(1), ptr addrspace(1) %29, !tbaa !2
  %31 = load ptr, ptr %12, !tbaa !2
  %32 = getelementptr i8, ptr %31, i16 -4
  %33 = load i16, ptr %32
  %34 = addrspacecast ptr %31 to ptr addrspace(1)
  store i16 %33, ptr %7, !tbaa !2
  %35 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %33, ptr %35, !tbaa !2
  %36 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %34, ptr %36, !tbaa !2
  %37 = addrspacecast ptr %7 to ptr addrspace(1)
  %38 = load i16, ptr addrspace(1) %37, !tbaa !2
  %39 = getelementptr i8, ptr addrspace(1) %37, i16 2
  %40 = load i16, ptr addrspace(1) %39, !tbaa !2
  %41 = getelementptr i8, ptr addrspace(1) %37, i16 4
  %42 = load ptr addrspace(1), ptr addrspace(1) %41, !tbaa !2
  call cc 1005 addrspace(1) void @longer(ptr addrspace(1) %18, i16 %26, i16 %28, ptr addrspace(1) %30, i16 %38, i16 %40, ptr addrspace(1) %42)
  %43 = load i16, ptr addrspace(1) %18, !tbaa !2
  %44 = getelementptr i8, ptr addrspace(1) %18, i16 2
  %45 = load i16, ptr addrspace(1) %44, !tbaa !2
  %46 = getelementptr i8, ptr addrspace(1) %18, i16 4
  %47 = load ptr addrspace(1), ptr addrspace(1) %46, !tbaa !2
  %48 = load ptr, ptr %11, !tbaa !2
  %49 = getelementptr i8, ptr %48, i16 -4
  %50 = load i16, ptr %49
  %51 = addrspacecast ptr %48 to ptr addrspace(1)
  store i16 %50, ptr %6, !tbaa !2
  %52 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %50, ptr %52, !tbaa !2
  %53 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %51, ptr %53, !tbaa !2
  %54 = addrspacecast ptr %6 to ptr addrspace(1)
  %55 = load i16, ptr addrspace(1) %54, !tbaa !2
  %56 = getelementptr i8, ptr addrspace(1) %54, i16 2
  %57 = load i16, ptr addrspace(1) %56, !tbaa !2
  %58 = getelementptr i8, ptr addrspace(1) %54, i16 4
  %59 = load ptr addrspace(1), ptr addrspace(1) %58, !tbaa !2
  call cc 1005 addrspace(1) void @longer(ptr addrspace(1) %17, i16 %43, i16 %45, ptr addrspace(1) %47, i16 %55, i16 %57, ptr addrspace(1) %59)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %17)
  call cc 1005 addrspace(1) void @N$PN()
  store i16 1, ptr %5, !tbaa !2
  %60 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 2, ptr %60, !tbaa !2
  %61 = addrspacecast ptr %5 to ptr addrspace(1)
  %62 = getelementptr inbounds i8, ptr %5, i16 2
  %63 = addrspacecast ptr %62 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @add_into(ptr addrspace(1) %61, ptr addrspace(1) %63)
  %64 = load i16, ptr %5, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %64)
  call cc 1005 addrspace(1) void @N$PN()
  %65 = getelementptr i8, ptr @$str4, i16 6
  %66 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %65, i16 3, i16 2)
  %67 = getelementptr inbounds i8, ptr %66, i16 0
  store i16 1, ptr %67
  %68 = getelementptr inbounds i8, ptr %66, i16 2
  store i16 2, ptr %68
  %69 = getelementptr inbounds i8, ptr %66, i16 4
  store i16 3, ptr %69
  store ptr %66, ptr %4, !tbaa !2
  %70 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 0, ptr %70, !tbaa !2
  %71 = addrspacecast ptr %4 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Bag.tally(ptr addrspace(1) %71)
  %72 = getelementptr inbounds i8, ptr %4, i16 2
  %73 = load i16, ptr %72, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %73)
  call cc 1005 addrspace(1) void @N$PN()
  %74 = getelementptr i8, ptr @$str4, i16 6
  %75 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %74, i16 4, i16 2)
  %76 = getelementptr inbounds i8, ptr %75, i16 0
  store i16 1, ptr %76
  %77 = getelementptr inbounds i8, ptr %75, i16 2
  store i16 2, ptr %77
  %78 = getelementptr inbounds i8, ptr %75, i16 4
  store i16 3, ptr %78
  %79 = getelementptr inbounds i8, ptr %75, i16 6
  store i16 4, ptr %79
  store ptr %75, ptr %3, !tbaa !2
  store i16 0, ptr %2, !tbaa !2
  %80 = addrspacecast ptr %3 to ptr addrspace(1)
  %81 = load ptr, ptr addrspace(1) %80, !tbaa !2
  %82 = getelementptr i8, ptr %81, i16 -4
  %83 = load i16, ptr %82
  store i16 0, ptr %1, !tbaa !2
  br label %b3

b2:
  %84 = load ptr, ptr %3, !tbaa !2
  %85 = getelementptr i8, ptr %84, i16 -4
  %86 = load i16, ptr %85
  %87 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %84, i16 1, i16 2)
  store ptr %87, ptr %3, !tbaa !2
  %88 = mul i16 %86, 2
  %89 = getelementptr inbounds i8, ptr %87, i16 %88
  %90 = load i16, ptr %2, !tbaa !2
  store i16 %90, ptr %89
  %91 = load ptr, ptr %3, !tbaa !2
  %92 = getelementptr i8, ptr %91, i16 -4
  %93 = load i16, ptr %92
  %94 = icmp ult i16 4, %93
  br i1 %94, label %b12, label %b11, !prof !10

b3:
  %95 = load i16, ptr %1, !tbaa !2
  %96 = icmp ult i16 %95, %83
  br i1 %96, label %b4, label %b6

b4:
  %97 = mul i16 %95, 2
  %98 = getelementptr inbounds i8, ptr %81, i16 %97
  %99 = load i16, ptr %98
  %100 = srem i16 %99, 2
  %101 = icmp eq i16 %100, 0
  br i1 %101, label %b7, label %b8

b5:
  %102 = load i16, ptr %1, !tbaa !2
  %103 = add i16 %102, 1
  store i16 %103, ptr %1, !tbaa !2
  br label %b3

b6:
  br label %b2

b7:
  %104 = load i16, ptr %98
  store i16 %104, ptr %0, !tbaa !2
  %105 = load i16, ptr %2, !tbaa !2
  %106 = load i16, ptr %0, !tbaa !2
  %107 = add i16 %105, %106
  store i16 %107, ptr %2, !tbaa !2
  br label %b10

b8:
  br label %b9

b9:
  br label %b5

b10:
  br label %b9

b11:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b12:
  %108 = getelementptr inbounds i8, ptr %91, i16 8
  %109 = load i16, ptr %108
  call cc 1005 addrspace(1) void @N$PI2(i16 %109)
  call cc 1005 addrspace(1) void @N$PN()
  %110 = load ptr, ptr %3, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %110)
  %111 = load ptr, ptr %4, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %111)
  ret i16 0
}

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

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
!9 = !{!"branch_weights", i32 1, i32 1048575}
!10 = !{!"branch_weights", i32 1048575, i32 1}
