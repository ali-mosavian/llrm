target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [10 x i8] c"\08\00\03\00\03\00ada\00"
@$str2 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str3 = internal constant [9 x i8] c"\08\00\02\00\02\00: \00"
@$str4 = internal constant [21 x i8] c"\08\00\0E\00\0E\00 marks, first \00"
@$str5 = internal constant [14 x i8] c"\08\00\07\00\07\00recent \00"
@$str6 = internal constant [17 x i8] c"\08\00\0A\00\0A\00, average \00"
@$str7 = internal constant [12 x i8] c"\08\00\05\00\05\00best \00"
@$str8 = internal constant [21 x i8] c"\08\00\0E\00\0E\00week 2 day 2: \00"
@$str9 = internal constant [20 x i8] c"\08\00\0D\00\0D\00, week 1 has \00"

define internal cc 1005 void @curve(ptr addrspace(1) nocapture %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca i16
  %3 = alloca i16
  %4 = load ptr, ptr addrspace(1) %0
  %5 = getelementptr i8, ptr %4, i16 -4
  %6 = load i16, ptr %5
  store i16 0, ptr %3, !tbaa !2
  store i16 %6, ptr %2, !tbaa !2
  br label %b2

b2:
  %7 = load i16, ptr %3, !tbaa !2
  %8 = load i16, ptr %2, !tbaa !2
  %9 = icmp ult i16 %7, %8
  br i1 %9, label %b3, label %b5

b3:
  %10 = load ptr, ptr addrspace(1) %0
  %11 = load i16, ptr %3, !tbaa !2
  %12 = getelementptr i8, ptr %10, i16 -4
  %13 = load i16, ptr %12
  %14 = icmp ult i16 %11, %13
  br i1 %14, label %b7, label %b6, !prof !10

b4:
  %15 = load i16, ptr %3, !tbaa !2
  %16 = add nuw i16 %15, 1
  store i16 %16, ptr %3, !tbaa !2
  br label %b2

b5:
  %17 = load ptr, ptr addrspace(1) %0
  %18 = getelementptr i8, ptr %17, i16 -4
  %19 = load i16, ptr %18
  %20 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %17, i16 1, i16 2)
  store ptr %20, ptr addrspace(1) %0
  %21 = mul i16 %19, 2
  %22 = getelementptr inbounds i8, ptr %20, i16 %21
  store i16 %1, ptr %22
  ret void

b6:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b7:
  %23 = mul i16 %11, 2
  %24 = getelementptr inbounds i8, ptr %10, i16 %23
  %25 = load i16, ptr %24
  %26 = add i16 %25, %1
  store i16 %26, ptr %24
  br label %b4
}

define internal cc 1005 i16 @average(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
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
  %22 = load i16, ptr addrspace(1) %8
  %23 = sdiv i16 %21, %22
  %24 = srem i16 %21, %22
  %25 = icmp ne i16 %24, 0
  %26 = zext i1 %25 to i8
  %27 = xor i16 %24, %22
  %28 = icmp slt i16 %27, 0
  %29 = zext i1 %28 to i8
  %30 = and i8 %26, %29
  %31 = zext i8 %30 to i16
  %32 = and i16 %31, 1
  %33 = sub i16 %23, %32
  ret i16 %33
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca ptr
  %2 = alloca i16
  %3 = alloca [8 x i8]
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca [8 x i8]
  %8 = alloca [4 x i8]
  %9 = getelementptr i8, ptr @$str1, i16 6
  %10 = getelementptr i8, ptr @$str2, i16 6
  store ptr %9, ptr %8, !tbaa !2
  %11 = getelementptr inbounds i8, ptr %8, i16 2
  store ptr %10, ptr %11, !tbaa !2
  %12 = getelementptr inbounds i8, ptr %8, i16 2
  %13 = load ptr, ptr %12, !tbaa !2
  %14 = getelementptr i8, ptr %13, i16 -4
  %15 = load i16, ptr %14
  %16 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %13, i16 1, i16 2)
  %17 = getelementptr inbounds i8, ptr %8, i16 2
  store ptr %16, ptr %17, !tbaa !2
  %18 = mul i16 %15, 2
  %19 = getelementptr inbounds i8, ptr %16, i16 %18
  store i16 71, ptr %19
  %20 = getelementptr inbounds i8, ptr %8, i16 2
  %21 = load ptr, ptr %20, !tbaa !2
  %22 = getelementptr i8, ptr %21, i16 -4
  %23 = load i16, ptr %22
  %24 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %21, i16 1, i16 2)
  %25 = getelementptr inbounds i8, ptr %8, i16 2
  store ptr %24, ptr %25, !tbaa !2
  %26 = mul i16 %23, 2
  %27 = getelementptr inbounds i8, ptr %24, i16 %26
  store i16 64, ptr %27
  %28 = getelementptr inbounds i8, ptr %8, i16 2
  %29 = load ptr, ptr %28, !tbaa !2
  %30 = getelementptr i8, ptr %29, i16 -4
  %31 = load i16, ptr %30
  %32 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %29, i16 1, i16 2)
  %33 = getelementptr inbounds i8, ptr %8, i16 2
  store ptr %32, ptr %33, !tbaa !2
  %34 = mul i16 %31, 2
  %35 = getelementptr inbounds i8, ptr %32, i16 %34
  store i16 80, ptr %35
  %36 = load ptr, ptr %8, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr %36)
  %37 = getelementptr i8, ptr @$str3, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %37)
  %38 = getelementptr inbounds i8, ptr %8, i16 2
  %39 = load ptr, ptr %38, !tbaa !2
  %40 = getelementptr i8, ptr %39, i16 -4
  %41 = load i16, ptr %40
  call cc 1005 addrspace(1) void @N$PU2(i16 %41)
  %42 = getelementptr i8, ptr @$str4, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %42)
  %43 = getelementptr inbounds i8, ptr %8, i16 2
  %44 = load ptr, ptr %43, !tbaa !2
  %45 = getelementptr i8, ptr %44, i16 -4
  %46 = load i16, ptr %45
  %47 = icmp ult i16 0, %46
  br i1 %47, label %b3, label %b2, !prof !10

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %48 = getelementptr inbounds i8, ptr %44, i16 0
  %49 = load i16, ptr %48
  call cc 1005 addrspace(1) void @N$PI2(i16 %49)
  call cc 1005 addrspace(1) void @N$PN()
  %50 = getelementptr inbounds i8, ptr %8, i16 2
  %51 = addrspacecast ptr %50 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @curve(ptr addrspace(1) %51, i16 5)
  %52 = getelementptr inbounds i8, ptr %8, i16 2
  %53 = load ptr, ptr %52, !tbaa !2
  %54 = getelementptr i8, ptr %53, i16 -4
  %55 = load i16, ptr %54
  %56 = addrspacecast ptr %53 to ptr addrspace(1)
  %57 = icmp ule i16 1, %55
  br i1 %57, label %b4, label %b2, !prof !10

b4:
  %58 = getelementptr inbounds i8, ptr addrspace(1) %56, i16 2
  %59 = sub i16 %55, 1
  store i16 %59, ptr %7, !tbaa !2
  %60 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %59, ptr %60, !tbaa !2
  %61 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %58, ptr %61, !tbaa !2
  %62 = addrspacecast ptr %7 to ptr addrspace(1)
  %63 = load i16, ptr addrspace(1) %62
  store i16 %63, ptr %6, !tbaa !2
  %64 = load i16, ptr addrspace(1) %62, !tbaa !2
  %65 = getelementptr i8, ptr addrspace(1) %62, i16 2
  %66 = load i16, ptr addrspace(1) %65, !tbaa !2
  %67 = getelementptr i8, ptr addrspace(1) %62, i16 4
  %68 = load ptr addrspace(1), ptr addrspace(1) %67, !tbaa !2
  %69 = call cc 1005 addrspace(1) i16 @average(i16 %64, i16 %66, ptr addrspace(1) %68)
  store i16 %69, ptr %5, !tbaa !2
  %70 = getelementptr i8, ptr @$str5, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %70)
  %71 = load i16, ptr %6, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %71)
  %72 = getelementptr i8, ptr @$str6, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %72)
  %73 = load i16, ptr %5, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %73)
  call cc 1005 addrspace(1) void @N$PN()
  store i16 0, ptr %4, !tbaa !2
  %74 = getelementptr inbounds i8, ptr %8, i16 2
  %75 = load ptr, ptr %74, !tbaa !2
  %76 = getelementptr i8, ptr %75, i16 -4
  %77 = load i16, ptr %76
  %78 = addrspacecast ptr %75 to ptr addrspace(1)
  store i16 %77, ptr %3, !tbaa !2
  %79 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %77, ptr %79, !tbaa !2
  %80 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %78, ptr %80, !tbaa !2
  %81 = addrspacecast ptr %3 to ptr addrspace(1)
  %82 = load i16, ptr addrspace(1) %81
  store i16 0, ptr %2, !tbaa !2
  br label %b5

b5:
  %83 = load i16, ptr %2, !tbaa !2
  %84 = icmp ult i16 %83, %82
  br i1 %84, label %b6, label %b8

b6:
  %85 = getelementptr i8, ptr addrspace(1) %81, i16 4
  %86 = load ptr addrspace(1), ptr addrspace(1) %85, !tbaa !2
  %87 = mul i16 %83, 2
  %88 = getelementptr inbounds i8, ptr addrspace(1) %86, i16 %87
  %89 = load i16, ptr addrspace(1) %88
  %90 = load i16, ptr %4, !tbaa !2
  %91 = icmp sgt i16 %89, %90
  br i1 %91, label %b9, label %b10

b7:
  %92 = load i16, ptr %2, !tbaa !2
  %93 = add i16 %92, 1
  store i16 %93, ptr %2, !tbaa !2
  br label %b5

b8:
  %94 = getelementptr i8, ptr @$str7, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %94)
  %95 = load i16, ptr %4, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %95)
  call cc 1005 addrspace(1) void @N$PN()
  %96 = getelementptr i8, ptr @$str2, i16 6
  store ptr %96, ptr %1, !tbaa !2
  %97 = load ptr, ptr %1, !tbaa !2
  %98 = getelementptr i8, ptr %97, i16 -4
  %99 = load i16, ptr %98
  %100 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %97, i16 1, i16 2)
  store ptr %100, ptr %1, !tbaa !2
  %101 = mul i16 %99, 2
  %102 = getelementptr inbounds i8, ptr %100, i16 %101
  %103 = getelementptr i8, ptr @$str2, i16 6
  %104 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %103, i16 3, i16 2)
  %105 = getelementptr inbounds i8, ptr %104, i16 0
  store i16 1, ptr %105
  %106 = getelementptr inbounds i8, ptr %104, i16 2
  store i16 2, ptr %106
  %107 = getelementptr inbounds i8, ptr %104, i16 4
  store i16 3, ptr %107
  store ptr %104, ptr %102
  %108 = load ptr, ptr %1, !tbaa !2
  %109 = getelementptr i8, ptr %108, i16 -4
  %110 = load i16, ptr %109
  %111 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %108, i16 1, i16 2)
  store ptr %111, ptr %1, !tbaa !2
  %112 = mul i16 %110, 2
  %113 = getelementptr inbounds i8, ptr %111, i16 %112
  %114 = getelementptr i8, ptr @$str2, i16 6
  %115 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %114, i16 2, i16 2)
  %116 = getelementptr inbounds i8, ptr %115, i16 0
  store i16 4, ptr %116
  %117 = getelementptr inbounds i8, ptr %115, i16 2
  store i16 5, ptr %117
  store ptr %115, ptr %113
  %118 = getelementptr i8, ptr @$str8, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %118)
  %119 = load ptr, ptr %1, !tbaa !2
  %120 = getelementptr i8, ptr %119, i16 -4
  %121 = load i16, ptr %120
  %122 = icmp ult i16 1, %121
  br i1 %122, label %b12, label %b2, !prof !10

b9:
  %123 = load i16, ptr addrspace(1) %88
  store i16 %123, ptr %4, !tbaa !2
  br label %b11

b10:
  br label %b11

b11:
  br label %b7

b12:
  %124 = getelementptr inbounds i8, ptr %119, i16 2
  %125 = load ptr, ptr %124
  %126 = getelementptr i8, ptr %125, i16 -4
  %127 = load i16, ptr %126
  %128 = icmp ult i16 1, %127
  br i1 %128, label %b13, label %b2, !prof !10

b13:
  %129 = getelementptr inbounds i8, ptr %125, i16 2
  %130 = load i16, ptr %129
  call cc 1005 addrspace(1) void @N$PI2(i16 %130)
  %131 = getelementptr i8, ptr @$str9, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %131)
  %132 = load ptr, ptr %1, !tbaa !2
  %133 = getelementptr i8, ptr %132, i16 -4
  %134 = load i16, ptr %133
  %135 = icmp ult i16 0, %134
  br i1 %135, label %b14, label %b2, !prof !10

b14:
  %136 = getelementptr inbounds i8, ptr %132, i16 0
  %137 = load ptr, ptr %136
  %138 = getelementptr i8, ptr %137, i16 -4
  %139 = load i16, ptr %138
  call cc 1005 addrspace(1) void @N$PU2(i16 %139)
  call cc 1005 addrspace(1) void @N$PN()
  %140 = load ptr, ptr %1, !tbaa !2
  %141 = icmp ne ptr %140, null
  br i1 %141, label %b16, label %b15

b15:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %140)
  %142 = getelementptr inbounds i8, ptr %8, i16 2
  %143 = load ptr, ptr %142, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %143)
  %144 = load ptr, ptr %8, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %144)
  ret i16 0

b16:
  %145 = getelementptr i8, ptr %140, i16 -4
  %146 = load i16, ptr %145
  store i16 0, ptr %0, !tbaa !2
  br label %b17

b17:
  %147 = load i16, ptr %0, !tbaa !2
  %148 = icmp ult i16 %147, %146
  br i1 %148, label %b19, label %b18

b18:
  br label %b15

b19:
  %149 = mul i16 %147, 2
  %150 = getelementptr inbounds i8, ptr %140, i16 %149
  %151 = load ptr, ptr %150
  call cc 1005 addrspace(1) void @N$BDRP(ptr %151)
  %152 = add i16 %147, 1
  store i16 %152, ptr %0, !tbaa !2
  br label %b17
}

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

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
