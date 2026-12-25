target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [9 x i8] c"\08\00\02\00\02\00 (\00"
@$str2 = internal constant [8 x i8] c"\08\00\01\00\01\00)\00"
@$str3 = internal constant [13 x i8] c"\08\00\06\00\06\00master\00"
@$str4 = internal constant [13 x i8] c"\08\00\06\00\06\00expert\00"
@$str5 = internal constant [11 x i8] c"\08\00\04\00\04\00club\00"
@$str6 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str7 = internal constant [10 x i8] c"\08\00\03\00\03\00ada\00"
@$str8 = internal constant [10 x i8] c"\08\00\03\00\03\00bob\00"
@$str9 = internal constant [9 x i8] c"\08\00\02\00\02\00cy\00"
@$str10 = internal constant [10 x i8] c"\08\00\03\00\03\00dee\00"
@$str11 = internal constant [17 x i8] c"\08\00\0A\00\0A\00signed dee\00"
@$str12 = internal constant [22 x i8] c"\08\00\0F\00\0F\00refused rating \00"
@$str13 = internal constant [9 x i8] c"\08\00\02\00\02\00 *\00"
@$str14 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"
@$str15 = internal constant [26 x i8] c"\08\00\13\00\13\00 above 1500, first \00"
@$str16 = internal constant [11 x i8] c"\08\00\04\00\04\00 at \00"

define internal cc 1005 void @Player.new(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3, i16 %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca [8 x i8]
  store i16 %1, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %2, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %3, ptr %7, !tbaa !2
  %8 = addrspacecast ptr %5 to ptr addrspace(1)
  %9 = icmp slt i16 %4, 0
  br i1 %9, label %b2, label %b3

b2:
  store i8 1, ptr addrspace(1) %0
  %10 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 0, ptr addrspace(1) %10
  %11 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store i16 %4, ptr addrspace(1) %11
  ret void

b3:
  br label %b4

b4:
  %12 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %8)
  store i8 0, ptr addrspace(1) %0
  %13 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %12, ptr addrspace(1) %13
  %14 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store i16 %4, ptr addrspace(1) %14
  ret void
}

define internal cc 1005 ptr @Player.display(ptr addrspace(1) nonnull dereferenceable(4) readonly noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  call cc 1005 addrspace(1) void @N$PBEG()
  %1 = load ptr, ptr addrspace(1) %0
  call cc 1005 addrspace(1) void @N$PS(ptr %1)
  %2 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %2)
  %3 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %4 = load i16, ptr addrspace(1) %3
  call cc 1005 addrspace(1) void @N$PI2(i16 %4)
  %5 = getelementptr i8, ptr @$str2, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %5)
  %6 = call cc 1005 addrspace(1) ptr @N$PEND()
  ret ptr %6
}

define internal cc 1005 ptr @Player.grade(ptr addrspace(1) nonnull dereferenceable(4) readonly noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %2 = load i16, ptr addrspace(1) %1
  %3 = icmp sge i16 %2, 2000
  br i1 %3, label %b2, label %b3

b2:
  %4 = getelementptr i8, ptr @$str3, i16 6
  ret ptr %4

b3:
  %5 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %6 = load i16, ptr addrspace(1) %5
  %7 = icmp sge i16 %6, 1500
  br i1 %7, label %b5, label %b6

b5:
  %8 = getelementptr i8, ptr @$str4, i16 6
  ret ptr %8

b6:
  %9 = getelementptr i8, ptr @$str5, i16 6
  ret ptr %9
}

define internal cc 1005 ptr addrspace(1) @best(ptr addrspace(1) %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca i16
  store i16 0, ptr %3, !tbaa !2
  %4 = load ptr, ptr addrspace(1) %0
  %5 = getelementptr i8, ptr %4, i16 -4
  %6 = load i16, ptr %5
  store i16 0, ptr %2, !tbaa !2
  store i16 %6, ptr %1, !tbaa !2
  br label %b2

b2:
  %7 = load i16, ptr %2, !tbaa !2
  %8 = load i16, ptr %1, !tbaa !2
  %9 = icmp ult i16 %7, %8
  br i1 %9, label %b3, label %b5

b3:
  %10 = load ptr, ptr addrspace(1) %0
  %11 = load i16, ptr %2, !tbaa !2
  %12 = getelementptr i8, ptr %10, i16 -4
  %13 = load i16, ptr %12
  %14 = icmp ult i16 %11, %13
  br i1 %14, label %b10, label %b9, !prof !10

b4:
  %15 = load i16, ptr %2, !tbaa !2
  %16 = add nuw i16 %15, 1
  store i16 %16, ptr %2, !tbaa !2
  br label %b2

b5:
  %17 = load ptr, ptr addrspace(1) %0
  %18 = load i16, ptr %3, !tbaa !2
  %19 = getelementptr i8, ptr %17, i16 -4
  %20 = load i16, ptr %19
  %21 = icmp ult i16 %18, %20
  br i1 %21, label %b12, label %b9, !prof !10

b6:
  %22 = load i16, ptr %2, !tbaa !2
  store i16 %22, ptr %3, !tbaa !2
  br label %b8

b7:
  br label %b8

b8:
  br label %b4

b9:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b10:
  %23 = mul i16 %11, 4
  %24 = getelementptr inbounds i8, ptr %10, i16 %23
  %25 = getelementptr i8, ptr %24, i16 2
  %26 = load i16, ptr %25
  %27 = load ptr, ptr addrspace(1) %0
  %28 = load i16, ptr %3, !tbaa !2
  %29 = getelementptr i8, ptr %27, i16 -4
  %30 = load i16, ptr %29
  %31 = icmp ult i16 %28, %30
  br i1 %31, label %b11, label %b9, !prof !10

b11:
  %32 = mul i16 %28, 4
  %33 = getelementptr inbounds i8, ptr %27, i16 %32
  %34 = getelementptr i8, ptr %33, i16 2
  %35 = load i16, ptr %34
  %36 = icmp sgt i16 %26, %35
  br i1 %36, label %b6, label %b7

b12:
  %37 = mul i16 %18, 4
  %38 = getelementptr inbounds i8, ptr %17, i16 %37
  %39 = addrspacecast ptr %38 to ptr addrspace(1)
  ret ptr addrspace(1) %39
}

define internal cc 1005 void @sign_up(ptr addrspace(1) %0, ptr addrspace(1) nocapture %1, i16 %2, i16 %3, ptr addrspace(1) noalias readonly nocapture %4, i16 %5) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %6 = alloca [6 x i8]
  %7 = alloca [4 x i8]
  %8 = alloca [8 x i8]
  store i16 %2, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 %3, ptr %9, !tbaa !2
  %10 = getelementptr inbounds i8, ptr %8, i16 4
  store ptr addrspace(1) %4, ptr %10, !tbaa !2
  %11 = addrspacecast ptr %8 to ptr addrspace(1)
  %12 = addrspacecast ptr %6 to ptr addrspace(1)
  %13 = load i16, ptr addrspace(1) %11, !tbaa !2
  %14 = getelementptr i8, ptr addrspace(1) %11, i16 2
  %15 = load i16, ptr addrspace(1) %14, !tbaa !2
  %16 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %17 = load ptr addrspace(1), ptr addrspace(1) %16, !tbaa !2
  call cc 1005 addrspace(1) void @Player.new(ptr addrspace(1) %12, i16 %13, i16 %15, ptr addrspace(1) %17, i16 %5)
  %18 = load i8, ptr %6, !tbaa !2, !range !11
  %19 = icmp eq i8 %18, 1
  br i1 %19, label %b2, label %b3

b2:
  store i8 1, ptr addrspace(1) %0
  %20 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %21 = getelementptr inbounds i8, ptr %6, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %20, ptr %21, i16 4, i1 false)
  ret void

b3:
  %22 = getelementptr inbounds i8, ptr %6, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %7, ptr %22, i16 4, i1 false)
  %23 = load ptr, ptr addrspace(1) %1
  %24 = getelementptr i8, ptr %23, i16 -4
  %25 = load i16, ptr %24
  %26 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %23, i16 1, i16 4)
  store ptr %26, ptr addrspace(1) %1
  %27 = mul i16 %25, 4
  %28 = getelementptr inbounds i8, ptr %26, i16 %27
  call void @llvm.memcpy.p0.p0.i16(ptr %28, ptr %7, i16 4, i1 false)
  store ptr null, ptr %7, !tbaa !2
  %29 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 0, ptr %29, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  %30 = load ptr, ptr %7, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %30)
  ret void
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca ptr
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca ptr
  %5 = alloca ptr
  %6 = alloca ptr
  %7 = alloca ptr
  %8 = alloca ptr
  %9 = alloca i16
  %10 = alloca i16
  %11 = alloca [8 x i8]
  %12 = alloca [6 x i8]
  %13 = alloca i16
  %14 = alloca [8 x i8]
  %15 = alloca [6 x i8]
  %16 = alloca i16
  %17 = alloca ptr
  %18 = alloca ptr
  %19 = getelementptr i8, ptr @$str6, i16 6
  store ptr %19, ptr %18, !tbaa !2
  %20 = getelementptr i8, ptr @$str6, i16 6
  %21 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %20, i16 3, i16 4)
  %22 = getelementptr inbounds i8, ptr %21, i16 0
  %23 = getelementptr i8, ptr @$str7, i16 6
  store ptr %23, ptr %22
  %24 = getelementptr i8, ptr %22, i16 2
  store i16 2150, ptr %24
  %25 = getelementptr inbounds i8, ptr %21, i16 4
  %26 = getelementptr i8, ptr @$str8, i16 6
  store ptr %26, ptr %25
  %27 = getelementptr i8, ptr %25, i16 2
  store i16 1480, ptr %27
  %28 = getelementptr inbounds i8, ptr %21, i16 8
  %29 = getelementptr i8, ptr @$str9, i16 6
  store ptr %29, ptr %28
  %30 = getelementptr i8, ptr %28, i16 2
  store i16 1620, ptr %30
  store ptr %21, ptr %17, !tbaa !2
  %31 = load ptr, ptr %17, !tbaa !2
  %32 = getelementptr i8, ptr %31, i16 -4
  %33 = load i16, ptr %32
  store i16 0, ptr %16, !tbaa !2
  br label %b2

b2:
  %34 = load i16, ptr %16, !tbaa !2
  %35 = icmp ult i16 %34, %33
  br i1 %35, label %b3, label %b5

b3:
  %36 = mul i16 %34, 4
  %37 = getelementptr inbounds i8, ptr %31, i16 %36
  %38 = load ptr, ptr %37
  %39 = getelementptr i8, ptr %37, i16 2
  %40 = load i16, ptr %39
  %41 = getelementptr i8, ptr %37, i16 2
  %42 = addrspacecast ptr %41 to ptr addrspace(1)
  %43 = addrspacecast ptr %15 to ptr addrspace(1)
  %44 = addrspacecast ptr %18 to ptr addrspace(1)
  %45 = load ptr, ptr %37
  %46 = getelementptr i8, ptr %45, i16 -4
  %47 = load i16, ptr %46
  %48 = addrspacecast ptr %45 to ptr addrspace(1)
  store i16 %47, ptr %14, !tbaa !2
  %49 = getelementptr inbounds i8, ptr %14, i16 2
  store i16 %47, ptr %49, !tbaa !2
  %50 = getelementptr inbounds i8, ptr %14, i16 4
  store ptr addrspace(1) %48, ptr %50, !tbaa !2
  %51 = addrspacecast ptr %14 to ptr addrspace(1)
  %52 = load i16, ptr addrspace(1) %51, !tbaa !2
  %53 = getelementptr i8, ptr addrspace(1) %51, i16 2
  %54 = load i16, ptr addrspace(1) %53, !tbaa !2
  %55 = getelementptr i8, ptr addrspace(1) %51, i16 4
  %56 = load ptr addrspace(1), ptr addrspace(1) %55, !tbaa !2
  %57 = load i16, ptr addrspace(1) %42
  call cc 1005 addrspace(1) void @sign_up(ptr addrspace(1) %43, ptr addrspace(1) %44, i16 %52, i16 %54, ptr addrspace(1) %56, i16 %57)
  br label %b4

b4:
  %58 = load i16, ptr %16, !tbaa !2
  %59 = add i16 %58, 1
  store i16 %59, ptr %16, !tbaa !2
  br label %b2

b5:
  %60 = load ptr, ptr %17, !tbaa !2
  %61 = icmp ne ptr %60, null
  br i1 %61, label %b7, label %b6

b6:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %60)
  %62 = addrspacecast ptr %12 to ptr addrspace(1)
  %63 = addrspacecast ptr %18 to ptr addrspace(1)
  %64 = getelementptr i8, ptr @$str10, i16 6
  %65 = getelementptr i8, ptr %64, i16 -4
  %66 = load i16, ptr %65
  %67 = addrspacecast ptr %64 to ptr addrspace(1)
  store i16 %66, ptr %11, !tbaa !2
  %68 = getelementptr inbounds i8, ptr %11, i16 2
  store i16 %66, ptr %68, !tbaa !2
  %69 = getelementptr inbounds i8, ptr %11, i16 4
  store ptr addrspace(1) %67, ptr %69, !tbaa !2
  %70 = addrspacecast ptr %11 to ptr addrspace(1)
  %71 = load i16, ptr addrspace(1) %70, !tbaa !2
  %72 = getelementptr i8, ptr addrspace(1) %70, i16 2
  %73 = load i16, ptr addrspace(1) %72, !tbaa !2
  %74 = getelementptr i8, ptr addrspace(1) %70, i16 4
  %75 = load ptr addrspace(1), ptr addrspace(1) %74, !tbaa !2
  call cc 1005 addrspace(1) void @sign_up(ptr addrspace(1) %62, ptr addrspace(1) %63, i16 %71, i16 %73, ptr addrspace(1) %75, i16 -3)
  %76 = load i8, ptr %12, !tbaa !2, !range !12
  %77 = icmp eq i8 %76, 0
  br i1 %77, label %b13, label %b12

b7:
  %78 = getelementptr i8, ptr %60, i16 -4
  %79 = load i16, ptr %78
  store i16 0, ptr %13, !tbaa !2
  br label %b8

b8:
  %80 = load i16, ptr %13, !tbaa !2
  %81 = icmp ult i16 %80, %79
  br i1 %81, label %b10, label %b9

b9:
  br label %b6

b10:
  %82 = mul i16 %80, 4
  %83 = getelementptr inbounds i8, ptr %60, i16 %82
  %84 = load ptr, ptr %83
  call cc 1005 addrspace(1) void @N$BDRP(ptr %84)
  %85 = add i16 %80, 1
  store i16 %85, ptr %13, !tbaa !2
  br label %b8

b11:
  %86 = load ptr, ptr %18, !tbaa !2
  %87 = getelementptr i8, ptr %86, i16 -4
  %88 = load i16, ptr %87
  %89 = icmp ult i16 1, %88
  br i1 %89, label %b16, label %b15, !prof !10

b12:
  %90 = getelementptr inbounds i8, ptr %12, i16 4
  %91 = load i16, ptr %90, !tbaa !2
  store i16 %91, ptr %10, !tbaa !2
  %92 = getelementptr i8, ptr @$str12, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %92)
  %93 = load i16, ptr %10, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %93)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b11

b13:
  %94 = getelementptr i8, ptr @$str11, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %94)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b11

b15:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b16:
  %95 = getelementptr inbounds i8, ptr %86, i16 4
  %96 = getelementptr i8, ptr %95, i16 2
  %97 = load i16, ptr %96
  %98 = add i16 %97, 25
  %99 = getelementptr i8, ptr %95, i16 2
  store i16 %98, ptr %99
  %100 = addrspacecast ptr %18 to ptr addrspace(1)
  %101 = call cc 1005 addrspace(1) ptr addrspace(1) @best(ptr addrspace(1) %100)
  %102 = load ptr, ptr %18, !tbaa !2
  %103 = getelementptr i8, ptr %102, i16 -4
  %104 = load i16, ptr %103
  store i16 0, ptr %9, !tbaa !2
  br label %b17

b17:
  %105 = load i16, ptr %9, !tbaa !2
  %106 = icmp ult i16 %105, %104
  br i1 %106, label %b18, label %b20

b18:
  %107 = mul i16 %105, 4
  %108 = getelementptr inbounds i8, ptr %102, i16 %107
  %109 = addrspacecast ptr %108 to ptr addrspace(1)
  %110 = icmp eq ptr addrspace(1) %109, %101
  br i1 %110, label %b21, label %b22

b19:
  %111 = load i16, ptr %9, !tbaa !2
  %112 = add i16 %111, 1
  store i16 %112, ptr %9, !tbaa !2
  br label %b17

b20:
  %113 = getelementptr i8, ptr @$str6, i16 6
  store ptr %113, ptr %4, !tbaa !2
  %114 = load ptr, ptr %18, !tbaa !2
  %115 = getelementptr i8, ptr %114, i16 -4
  %116 = load i16, ptr %115
  store i16 0, ptr %3, !tbaa !2
  store i16 %116, ptr %2, !tbaa !2
  br label %b24

b21:
  %117 = getelementptr i8, ptr @$str13, i16 6
  store ptr %117, ptr %8, !tbaa !2
  br label %b23

b22:
  %118 = getelementptr i8, ptr @$str6, i16 6
  store ptr %118, ptr %8, !tbaa !2
  br label %b23

b23:
  %119 = load ptr, ptr %8, !tbaa !2
  store ptr %119, ptr %7, !tbaa !2
  %120 = addrspacecast ptr %108 to ptr addrspace(1)
  %121 = call cc 1005 addrspace(1) ptr @Player.display(ptr addrspace(1) %120)
  store ptr %121, ptr %6, !tbaa !2
  %122 = addrspacecast ptr %108 to ptr addrspace(1)
  %123 = call cc 1005 addrspace(1) ptr @Player.grade(ptr addrspace(1) %122)
  store ptr %123, ptr %5, !tbaa !2
  %124 = load ptr, ptr %6, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr %124)
  %125 = getelementptr i8, ptr @$str14, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %125)
  %126 = load ptr, ptr %5, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr %126)
  %127 = load ptr, ptr %7, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr %127)
  call cc 1005 addrspace(1) void @N$PN()
  %128 = load ptr, ptr %5, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %128)
  %129 = load ptr, ptr %6, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %129)
  br label %b19

b24:
  %130 = load i16, ptr %3, !tbaa !2
  %131 = load i16, ptr %2, !tbaa !2
  %132 = icmp ult i16 %130, %131
  br i1 %132, label %b25, label %b27

b25:
  %133 = load ptr, ptr %18, !tbaa !2
  %134 = load i16, ptr %3, !tbaa !2
  %135 = getelementptr i8, ptr %133, i16 -4
  %136 = load i16, ptr %135
  %137 = icmp ult i16 %134, %136
  br i1 %137, label %b31, label %b15, !prof !10

b26:
  %138 = load i16, ptr %3, !tbaa !2
  %139 = add nuw i16 %138, 1
  store i16 %139, ptr %3, !tbaa !2
  br label %b24

b27:
  %140 = load ptr, ptr %4, !tbaa !2
  store ptr null, ptr %4, !tbaa !2
  store ptr %140, ptr %1, !tbaa !2
  %141 = load ptr, ptr %1, !tbaa !2
  %142 = getelementptr i8, ptr %141, i16 -4
  %143 = load i16, ptr %142
  %144 = icmp ult i16 0, %143
  br i1 %144, label %b33, label %b15, !prof !10

b28:
  %145 = load ptr, ptr %4, !tbaa !2
  %146 = getelementptr i8, ptr %145, i16 -4
  %147 = load i16, ptr %146
  %148 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %145, i16 1, i16 4)
  store ptr %148, ptr %4, !tbaa !2
  %149 = mul i16 %147, 4
  %150 = getelementptr inbounds i8, ptr %148, i16 %149
  %151 = load ptr, ptr %18, !tbaa !2
  %152 = load i16, ptr %3, !tbaa !2
  %153 = getelementptr i8, ptr %151, i16 -4
  %154 = load i16, ptr %153
  %155 = icmp ult i16 %152, %154
  br i1 %155, label %b32, label %b15, !prof !10

b29:
  br label %b30

b30:
  br label %b26

b31:
  %156 = mul i16 %134, 4
  %157 = getelementptr inbounds i8, ptr %133, i16 %156
  %158 = getelementptr i8, ptr %157, i16 2
  %159 = load i16, ptr %158
  %160 = icmp sgt i16 %159, 1500
  br i1 %160, label %b28, label %b29

b32:
  %161 = mul i16 %152, 4
  %162 = getelementptr inbounds i8, ptr %151, i16 %161
  %163 = getelementptr i8, ptr %162, i16 2
  %164 = load i16, ptr %163
  %165 = load i16, ptr %3, !tbaa !2
  store i16 %164, ptr %150
  %166 = getelementptr i8, ptr %150, i16 2
  store i16 %165, ptr %166
  br label %b30

b33:
  %167 = getelementptr inbounds i8, ptr %141, i16 0
  %168 = load i16, ptr %167
  %169 = getelementptr i8, ptr %167, i16 2
  %170 = load i16, ptr %169
  %171 = getelementptr i8, ptr %167, i16 2
  %172 = addrspacecast ptr %171 to ptr addrspace(1)
  %173 = load ptr, ptr %1, !tbaa !2
  %174 = getelementptr i8, ptr %173, i16 -4
  %175 = load i16, ptr %174
  call cc 1005 addrspace(1) void @N$PU2(i16 %175)
  %176 = getelementptr i8, ptr @$str15, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %176)
  %177 = load ptr, ptr %18, !tbaa !2
  %178 = load i16, ptr addrspace(1) %172
  %179 = getelementptr i8, ptr %177, i16 -4
  %180 = load i16, ptr %179
  %181 = icmp ult i16 %178, %180
  br i1 %181, label %b34, label %b15, !prof !10

b34:
  %182 = mul i16 %178, 4
  %183 = getelementptr inbounds i8, ptr %177, i16 %182
  %184 = load ptr, ptr %183
  call cc 1005 addrspace(1) void @N$PS(ptr %184)
  %185 = getelementptr i8, ptr @$str16, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %185)
  %186 = load i16, ptr %167
  call cc 1005 addrspace(1) void @N$PI2(i16 %186)
  call cc 1005 addrspace(1) void @N$PN()
  %187 = load ptr, ptr %1, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %187)
  %188 = load ptr, ptr %4, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %188)
  %189 = load ptr, ptr %18, !tbaa !2
  %190 = icmp ne ptr %189, null
  br i1 %190, label %b36, label %b35

b35:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %189)
  ret i16 0

b36:
  %191 = getelementptr i8, ptr %189, i16 -4
  %192 = load i16, ptr %191
  store i16 0, ptr %0, !tbaa !2
  br label %b37

b37:
  %193 = load i16, ptr %0, !tbaa !2
  %194 = icmp ult i16 %193, %192
  br i1 %194, label %b39, label %b38

b38:
  br label %b35

b39:
  %195 = mul i16 %193, 4
  %196 = getelementptr inbounds i8, ptr %189, i16 %195
  %197 = load ptr, ptr %196
  call cc 1005 addrspace(1) void @N$BDRP(ptr %197)
  %198 = add i16 %193, 1
  store i16 %198, ptr %0, !tbaa !2
  br label %b37
}

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PBEG() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$PEND() addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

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
!11 = !{i8 0, i8 2}
!12 = !{i8 0, i8 2}
