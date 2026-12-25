target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [9 x i8] c"\08\00\02\00\02\00= \00"
@$str2 = internal constant [12 x i8] c"\08\00\05\00\05\00level\00"
@$str3 = internal constant [31 x i8] c"\08\00\18\00\18\00          twice that is \00"
@$str4 = internal constant [34 x i8] c"\08\00\1B\00\1B\00name=Ada;role=pilot;level=7\00"
@$str5 = internal constant [23 x i8] c"\08\00\10\00\10\00 settings, kept \00"

define internal cc 1005 i16 @digits(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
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
  %14 = getelementptr inbounds i8, ptr addrspace(1) %13, i16 %10
  %15 = load i16, ptr %4, !tbaa !2
  %16 = mul i16 %15, 10
  %17 = load i8, ptr addrspace(1) %14
  %18 = zext i8 %17 to i16
  %19 = add i16 %16, %18
  %20 = sub i16 %19, 48
  store i16 %20, ptr %4, !tbaa !2
  br label %b4

b4:
  %21 = load i16, ptr %3, !tbaa !2
  %22 = add i16 %21, 1
  store i16 %22, ptr %3, !tbaa !2
  br label %b2

b5:
  %23 = load i16, ptr %4, !tbaa !2
  ret i16 %23
}

define internal cc 1005 void @show(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2, i16 %3, i16 %4, ptr addrspace(1) noalias readonly nocapture %5) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %6 = alloca i16
  %7 = alloca [8 x i8]
  %8 = alloca [8 x i8]
  %9 = alloca [8 x i8]
  store i16 %0, ptr %9, !tbaa !2
  %10 = getelementptr inbounds i8, ptr %9, i16 2
  store i16 %1, ptr %10, !tbaa !2
  %11 = getelementptr inbounds i8, ptr %9, i16 4
  store ptr addrspace(1) %2, ptr %11, !tbaa !2
  %12 = addrspacecast ptr %9 to ptr addrspace(1)
  store i16 %3, ptr %8, !tbaa !2
  %13 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 %4, ptr %13, !tbaa !2
  %14 = getelementptr inbounds i8, ptr %8, i16 4
  store ptr addrspace(1) %5, ptr %14, !tbaa !2
  %15 = addrspacecast ptr %8 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @N$PFLD(i8 zeroext 8, i8 zeroext 10, i8 zeroext 32, i8 zeroext 1)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %12)
  %16 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %16)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %15)
  call cc 1005 addrspace(1) void @N$PN()
  %17 = getelementptr i8, ptr @$str2, i16 6
  %18 = getelementptr i8, ptr %17, i16 -4
  %19 = load i16, ptr %18
  %20 = addrspacecast ptr %17 to ptr addrspace(1)
  store i16 %19, ptr %7, !tbaa !2
  %21 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %19, ptr %21, !tbaa !2
  %22 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %20, ptr %22, !tbaa !2
  %23 = addrspacecast ptr %7 to ptr addrspace(1)
  %24 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %12, ptr addrspace(1) %23)
  %25 = icmp eq i8 %24, 0
  br i1 %25, label %b2, label %b3

b2:
  %26 = load i16, ptr addrspace(1) %15, !tbaa !2
  %27 = getelementptr i8, ptr addrspace(1) %15, i16 2
  %28 = load i16, ptr addrspace(1) %27, !tbaa !2
  %29 = getelementptr i8, ptr addrspace(1) %15, i16 4
  %30 = load ptr addrspace(1), ptr addrspace(1) %29, !tbaa !2
  %31 = call cc 1005 addrspace(1) i16 @digits(i16 %26, i16 %28, ptr addrspace(1) %30)
  %32 = mul i16 %31, 2
  store i16 %32, ptr %6, !tbaa !2
  %33 = getelementptr i8, ptr @$str3, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %33)
  %34 = load i16, ptr %6, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %34)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b4

b3:
  br label %b4

b4:
  ret void
}

define internal cc 1005 ptr @keep(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca [8 x i8]
  store i16 %0, ptr %3, !tbaa !2
  %4 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %1, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %2, ptr %5, !tbaa !2
  %6 = addrspacecast ptr %3 to ptr addrspace(1)
  %7 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %6)
  ret ptr %7
}

define internal cc 1005 i16 @each_setting(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca [8 x i8]
  %4 = alloca [8 x i8]
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca [8 x i8]
  store i16 %0, ptr %9, !tbaa !2
  %10 = getelementptr inbounds i8, ptr %9, i16 2
  store i16 %1, ptr %10, !tbaa !2
  %11 = getelementptr inbounds i8, ptr %9, i16 4
  store ptr addrspace(1) %2, ptr %11, !tbaa !2
  %12 = addrspacecast ptr %9 to ptr addrspace(1)
  store i16 0, ptr %8, !tbaa !2
  store i16 0, ptr %7, !tbaa !2
  store i16 0, ptr %6, !tbaa !2
  br label %b2

b2:
  %13 = load i16, ptr %6, !tbaa !2
  %14 = load i16, ptr addrspace(1) %12
  %15 = icmp ule i16 %13, %14
  br i1 %15, label %b3, label %b4

b3:
  %16 = load i16, ptr %6, !tbaa !2
  %17 = load i16, ptr addrspace(1) %12
  %18 = icmp eq i16 %16, %17
  br i1 %18, label %b5, label %b8

b4:
  %19 = load i16, ptr %8, !tbaa !2
  ret i16 %19

b5:
  %20 = load i16, ptr %7, !tbaa !2
  store i16 %20, ptr %5, !tbaa !2
  br label %b11

b6:
  br label %b7

b7:
  %21 = load i16, ptr %6, !tbaa !2
  %22 = add i16 %21, 1
  store i16 %22, ptr %6, !tbaa !2
  br label %b2

b8:
  %23 = load i16, ptr %6, !tbaa !2
  %24 = load i16, ptr addrspace(1) %12, !tbaa !2
  %25 = icmp ult i16 %23, %24
  br i1 %25, label %b10, label %b9, !prof !10

b9:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b10:
  %26 = getelementptr i8, ptr addrspace(1) %12, i16 4
  %27 = load ptr addrspace(1), ptr addrspace(1) %26, !tbaa !2
  %28 = getelementptr inbounds i8, ptr addrspace(1) %27, i16 %23
  %29 = load i8, ptr addrspace(1) %28
  %30 = icmp eq i8 %29, 59
  br i1 %30, label %b5, label %b6

b11:
  %31 = load i16, ptr %5, !tbaa !2
  %32 = load i16, ptr %6, !tbaa !2
  %33 = icmp ult i16 %31, %32
  br i1 %33, label %b14, label %b13

b12:
  %34 = load i16, ptr %5, !tbaa !2
  %35 = add i16 %34, 1
  store i16 %35, ptr %5, !tbaa !2
  br label %b11

b13:
  %36 = getelementptr i8, ptr addrspace(1) %12, i16 4
  %37 = load ptr addrspace(1), ptr addrspace(1) %36, !tbaa !2
  %38 = load i16, ptr addrspace(1) %12, !tbaa !2
  %39 = load i16, ptr %7, !tbaa !2
  %40 = load i16, ptr %5, !tbaa !2
  %41 = icmp ule i16 %40, %38
  br i1 %41, label %b16, label %b9, !prof !10

b14:
  %42 = load i16, ptr %5, !tbaa !2
  %43 = load i16, ptr addrspace(1) %12, !tbaa !2
  %44 = icmp ult i16 %42, %43
  br i1 %44, label %b15, label %b9, !prof !10

b15:
  %45 = getelementptr i8, ptr addrspace(1) %12, i16 4
  %46 = load ptr addrspace(1), ptr addrspace(1) %45, !tbaa !2
  %47 = getelementptr inbounds i8, ptr addrspace(1) %46, i16 %42
  %48 = load i8, ptr addrspace(1) %47
  %49 = icmp ne i8 %48, 61
  br i1 %49, label %b12, label %b13

b16:
  %50 = icmp ule i16 %39, %40
  br i1 %50, label %b17, label %b9, !prof !10

b17:
  %51 = getelementptr inbounds i8, ptr addrspace(1) %37, i16 %39
  %52 = sub i16 %40, %39
  store i16 %52, ptr %4, !tbaa !2
  %53 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %52, ptr %53, !tbaa !2
  %54 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %51, ptr %54, !tbaa !2
  %55 = addrspacecast ptr %4 to ptr addrspace(1)
  %56 = load i16, ptr addrspace(1) %55, !tbaa !2
  %57 = getelementptr i8, ptr addrspace(1) %55, i16 2
  %58 = load i16, ptr addrspace(1) %57, !tbaa !2
  %59 = getelementptr i8, ptr addrspace(1) %55, i16 4
  %60 = load ptr addrspace(1), ptr addrspace(1) %59, !tbaa !2
  %61 = getelementptr i8, ptr addrspace(1) %12, i16 4
  %62 = load ptr addrspace(1), ptr addrspace(1) %61, !tbaa !2
  %63 = load i16, ptr addrspace(1) %12, !tbaa !2
  %64 = load i16, ptr %5, !tbaa !2
  %65 = add i16 %64, 1
  %66 = load i16, ptr %6, !tbaa !2
  %67 = icmp ule i16 %66, %63
  br i1 %67, label %b18, label %b9, !prof !10

b18:
  %68 = icmp ule i16 %65, %66
  br i1 %68, label %b19, label %b9, !prof !10

b19:
  %69 = getelementptr inbounds i8, ptr addrspace(1) %62, i16 %65
  %70 = sub i16 %66, %65
  store i16 %70, ptr %3, !tbaa !2
  %71 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %70, ptr %71, !tbaa !2
  %72 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %69, ptr %72, !tbaa !2
  %73 = addrspacecast ptr %3 to ptr addrspace(1)
  %74 = load i16, ptr addrspace(1) %73, !tbaa !2
  %75 = getelementptr i8, ptr addrspace(1) %73, i16 2
  %76 = load i16, ptr addrspace(1) %75, !tbaa !2
  %77 = getelementptr i8, ptr addrspace(1) %73, i16 4
  %78 = load ptr addrspace(1), ptr addrspace(1) %77, !tbaa !2
  call cc 1005 addrspace(1) void @show(i16 %56, i16 %58, ptr addrspace(1) %60, i16 %74, i16 %76, ptr addrspace(1) %78)
  %79 = load i16, ptr %8, !tbaa !2
  %80 = add i16 %79, 1
  store i16 %80, ptr %8, !tbaa !2
  %81 = load i16, ptr %6, !tbaa !2
  %82 = add i16 %81, 1
  store i16 %82, ptr %7, !tbaa !2
  br label %b7
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca ptr
  %1 = alloca [8 x i8]
  %2 = alloca i16
  %3 = alloca [8 x i8]
  %4 = alloca ptr
  %5 = getelementptr i8, ptr @$str4, i16 6
  store ptr %5, ptr %4, !tbaa !2
  %6 = load ptr, ptr %4, !tbaa !2
  %7 = getelementptr i8, ptr %6, i16 -4
  %8 = load i16, ptr %7
  %9 = addrspacecast ptr %6 to ptr addrspace(1)
  store i16 %8, ptr %3, !tbaa !2
  %10 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %8, ptr %10, !tbaa !2
  %11 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %9, ptr %11, !tbaa !2
  %12 = addrspacecast ptr %3 to ptr addrspace(1)
  %13 = load i16, ptr addrspace(1) %12, !tbaa !2
  %14 = getelementptr i8, ptr addrspace(1) %12, i16 2
  %15 = load i16, ptr addrspace(1) %14, !tbaa !2
  %16 = getelementptr i8, ptr addrspace(1) %12, i16 4
  %17 = load ptr addrspace(1), ptr addrspace(1) %16, !tbaa !2
  %18 = call cc 1005 addrspace(1) i16 @each_setting(i16 %13, i16 %15, ptr addrspace(1) %17)
  store i16 %18, ptr %2, !tbaa !2
  %19 = load ptr, ptr %4, !tbaa !2
  %20 = getelementptr i8, ptr %19, i16 -4
  %21 = load i16, ptr %20
  %22 = addrspacecast ptr %19 to ptr addrspace(1)
  %23 = icmp ule i16 8, %21
  br i1 %23, label %b3, label %b2, !prof !10

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %24 = getelementptr inbounds i8, ptr addrspace(1) %22, i16 5
  store i16 3, ptr %1, !tbaa !2
  %25 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 3, ptr %25, !tbaa !2
  %26 = getelementptr inbounds i8, ptr %1, i16 4
  store ptr addrspace(1) %24, ptr %26, !tbaa !2
  %27 = addrspacecast ptr %1 to ptr addrspace(1)
  %28 = load i16, ptr addrspace(1) %27, !tbaa !2
  %29 = getelementptr i8, ptr addrspace(1) %27, i16 2
  %30 = load i16, ptr addrspace(1) %29, !tbaa !2
  %31 = getelementptr i8, ptr addrspace(1) %27, i16 4
  %32 = load ptr addrspace(1), ptr addrspace(1) %31, !tbaa !2
  %33 = call cc 1005 addrspace(1) ptr @keep(i16 %28, i16 %30, ptr addrspace(1) %32)
  store ptr %33, ptr %0, !tbaa !2
  %34 = load i16, ptr %2, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %34)
  %35 = getelementptr i8, ptr @$str5, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %35)
  %36 = load ptr, ptr %0, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr %36)
  call cc 1005 addrspace(1) void @N$PN()
  %37 = load ptr, ptr %0, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %37)
  ret i16 0
}

declare cc 1005 void @N$PFLD(i8, i8, i8, i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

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
