target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [12 x i8] c"\08\00\05\00\05\00metal\00"
@$str2 = internal constant [22 x i8] c"\08\00\0F\00\0F\00descriptors: ok\00"
@$str3 = internal constant [23 x i8] c"\08\00\10\00\10\00descriptors: bad\00"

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

define internal cc 1005 i8 @first(ptr %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i16
  %2 = alloca ptr
  store ptr %0, ptr %2, !tbaa !2
  %3 = load ptr, ptr %2, !tbaa !2
  %4 = getelementptr i8, ptr %3, i16 -4
  %5 = load i16, ptr %4
  store i16 0, ptr %1, !tbaa !2
  br label %b2

b2:
  %6 = load i16, ptr %1, !tbaa !2
  %7 = icmp ult i16 %6, %5
  br i1 %7, label %b3, label %b5

b3:
  %8 = getelementptr inbounds i8, ptr %3, i16 %6
  %9 = load i8, ptr %8
  %10 = load ptr, ptr %2, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %10)
  ret i8 %9

b5:
  %11 = load ptr, ptr %2, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %11)
  ret i8 0
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca [8 x i8]
  %2 = alloca ptr
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca [10 x i8]
  store i16 5, ptr %3, !tbaa !2
  store i16 5, ptr %4, !tbaa !2
  %6 = getelementptr inbounds i16, ptr %5, i16 0
  store i16 1, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i16, ptr %5, i16 1
  store i16 2, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i16, ptr %5, i16 2
  store i16 4, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i16, ptr %5, i16 3
  store i16 8, ptr %9, !tbaa !2
  %10 = getelementptr inbounds i16, ptr %5, i16 4
  store i16 16, ptr %10, !tbaa !2
  %11 = getelementptr i8, ptr @$str1, i16 6
  store ptr %11, ptr %2, !tbaa !2
  %12 = addrspacecast ptr %5 to ptr addrspace(1)
  %13 = getelementptr inbounds i8, ptr addrspace(1) %12, i16 2
  store i16 3, ptr %1, !tbaa !2
  %14 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 3, ptr %14, !tbaa !2
  %15 = getelementptr inbounds i8, ptr %1, i16 4
  store ptr addrspace(1) %13, ptr %15, !tbaa !2
  %16 = addrspacecast ptr %1 to ptr addrspace(1)
  %17 = load i16, ptr addrspace(1) %16, !tbaa !2
  %18 = getelementptr i8, ptr addrspace(1) %16, i16 2
  %19 = load i16, ptr addrspace(1) %18, !tbaa !2
  %20 = getelementptr i8, ptr addrspace(1) %16, i16 4
  %21 = load ptr addrspace(1), ptr addrspace(1) %20, !tbaa !2
  %22 = call cc 1005 addrspace(1) i16 @sum(i16 %17, i16 %19, ptr addrspace(1) %21)
  store i16 %22, ptr %0, !tbaa !2
  br i1 true, label %b2, label %b3

b2:
  br i1 true, label %b5, label %b6

b3:
  br label %b4

b4:
  %23 = getelementptr i8, ptr @$str3, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %23)
  call cc 1005 addrspace(1) void @N$PN()
  ret i16 1

b5:
  %24 = load i16, ptr %0, !tbaa !2
  %25 = icmp eq i16 %24, 14
  br i1 %25, label %b8, label %b9

b6:
  br label %b7

b7:
  br label %b4

b8:
  %26 = load ptr, ptr %2, !tbaa !2
  %27 = getelementptr i8, ptr %26, i16 -4
  %28 = load i16, ptr %27
  %29 = icmp eq i16 %28, 5
  br i1 %29, label %b11, label %b12

b9:
  br label %b10

b10:
  br label %b7

b11:
  %30 = load ptr, ptr %2, !tbaa !2
  %31 = getelementptr i8, ptr %30, i16 -2
  %32 = load i16, ptr %31
  %33 = icmp eq i16 %32, 5
  br i1 %33, label %b14, label %b15

b12:
  br label %b13

b13:
  br label %b10

b14:
  %34 = load ptr, ptr %2, !tbaa !2
  store ptr null, ptr %2, !tbaa !2
  %35 = call cc 1005 addrspace(1) i8 @first(ptr %34)
  %36 = icmp eq i8 %35, 109
  br i1 %36, label %b17, label %b18

b15:
  br label %b16

b16:
  br label %b13

b17:
  %37 = getelementptr i8, ptr @$str2, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %37)
  call cc 1005 addrspace(1) void @N$PN()
  ret i16 0

b18:
  br label %b19

b19:
  br label %b16
}

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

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
