target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [14 x i8] c"\08\00\07\00\07\00closed \00"
@$str3 = internal constant [14 x i8] c"\08\00\07\00\07\00 after \00"
@$str4 = internal constant [13 x i8] c"\08\00\06\00\06\00 steps\00"
@$str5 = internal constant [14 x i8] c"\08\00\07\00\07\00printer\00"
@$str6 = internal constant [13 x i8] c"\08\00\06\00\06\00unplug\00"
@$str7 = internal constant [13 x i8] c"\08\00\06\00\06\00replug\00"
@$str8 = internal constant [12 x i8] c"\08\00\05\00\05\00login\00"
@$str9 = internal constant [12 x i8] c"\08\00\05\00\05\00reset\00"
@$str10 = internal constant [12 x i8] c"\08\00\05\00\05\00retry\00"
@$str11 = internal constant [11 x i8] c"\08\00\04\00\04\00wifi\00"
@$str12 = internal constant [13 x i8] c"\08\00\06\00\06\00reboot\00"
@$str13 = internal constant [15 x i8] c"\08\00\08\00\08\00call isp\00"
@$str14 = internal constant [22 x i8] c"\08\00\0F\00\0F\00no login ticket\00"
@$str15 = internal constant [12 x i8] c"\08\00\05\00\05\00email\00"
@$str16 = internal constant [22 x i8] c"\08\00\0F\00\0F\00no email ticket\00"
@$str17 = internal constant [17 x i8] c"\08\00\0A\00\0A\00 waiting, \00"
@$str18 = internal constant [14 x i8] c"\08\00\07\00\07\00 closed\00"
@$str19 = internal constant [9 x i8] c"\08\00\02\00\02\00  \00"

define internal cc 1005 void @Ticket.new(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3, i16 %4, i16 %5, ptr addrspace(1) noalias readonly nocapture %6, i16 %7, i16 %8, ptr addrspace(1) noalias readonly nocapture %9) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %10 = alloca i16
  %11 = alloca ptr
  %12 = alloca ptr
  %13 = alloca [8 x i8]
  %14 = alloca [8 x i8]
  %15 = alloca [8 x i8]
  store i16 %1, ptr %15, !tbaa !2
  %16 = getelementptr inbounds i8, ptr %15, i16 2
  store i16 %2, ptr %16, !tbaa !2
  %17 = getelementptr inbounds i8, ptr %15, i16 4
  store ptr addrspace(1) %3, ptr %17, !tbaa !2
  %18 = addrspacecast ptr %15 to ptr addrspace(1)
  store i16 %4, ptr %14, !tbaa !2
  %19 = getelementptr inbounds i8, ptr %14, i16 2
  store i16 %5, ptr %19, !tbaa !2
  %20 = getelementptr inbounds i8, ptr %14, i16 4
  store ptr addrspace(1) %6, ptr %20, !tbaa !2
  %21 = addrspacecast ptr %14 to ptr addrspace(1)
  store i16 %7, ptr %13, !tbaa !2
  %22 = getelementptr inbounds i8, ptr %13, i16 2
  store i16 %8, ptr %22, !tbaa !2
  %23 = getelementptr inbounds i8, ptr %13, i16 4
  store ptr addrspace(1) %9, ptr %23, !tbaa !2
  %24 = addrspacecast ptr %13 to ptr addrspace(1)
  %25 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %18)
  store ptr %25, ptr %12, !tbaa !2
  %26 = getelementptr i8, ptr @$str1, i16 6
  store ptr %26, ptr %11, !tbaa !2
  %27 = load ptr, ptr %11, !tbaa !2
  %28 = getelementptr i8, ptr %27, i16 -4
  %29 = load i16, ptr %28
  %30 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %27, i16 1, i16 2)
  store ptr %30, ptr %11, !tbaa !2
  %31 = mul i16 %29, 2
  %32 = getelementptr inbounds i8, ptr %30, i16 %31
  %33 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %21)
  store ptr %33, ptr %32
  %34 = load ptr, ptr %11, !tbaa !2
  %35 = getelementptr i8, ptr %34, i16 -4
  %36 = load i16, ptr %35
  %37 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %34, i16 1, i16 2)
  store ptr %37, ptr %11, !tbaa !2
  %38 = mul i16 %36, 2
  %39 = getelementptr inbounds i8, ptr %37, i16 %38
  %40 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %24)
  store ptr %40, ptr %39
  %41 = load ptr, ptr %12, !tbaa !2
  store ptr null, ptr %12, !tbaa !2
  %42 = load ptr, ptr %11, !tbaa !2
  store ptr null, ptr %11, !tbaa !2
  store ptr %41, ptr addrspace(1) %0
  %43 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %42, ptr addrspace(1) %43
  %44 = load ptr, ptr %11, !tbaa !2
  %45 = icmp ne ptr %44, null
  br i1 %45, label %b3, label %b2

b2:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %44)
  %46 = load ptr, ptr %12, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %46)
  ret void

b3:
  %47 = getelementptr i8, ptr %44, i16 -4
  %48 = load i16, ptr %47
  store i16 0, ptr %10, !tbaa !2
  br label %b4

b4:
  %49 = load i16, ptr %10, !tbaa !2
  %50 = icmp ult i16 %49, %48
  br i1 %50, label %b6, label %b5

b5:
  br label %b2

b6:
  %51 = mul i16 %49, 2
  %52 = getelementptr inbounds i8, ptr %44, i16 %51
  %53 = load ptr, ptr %52
  call cc 1005 addrspace(1) void @N$BDRP(ptr %53)
  %54 = add i16 %49, 1
  store i16 %54, ptr %10, !tbaa !2
  br label %b4
}

define internal cc 1005 void @Desk.open(ptr addrspace(1) nonnull dereferenceable(4) noalias nocapture %0, ptr addrspace(1) noalias %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca i16
  %3 = load ptr, ptr addrspace(1) %0
  %4 = getelementptr i8, ptr %3, i16 -4
  %5 = load i16, ptr %4
  %6 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %3, i16 1, i16 4)
  store ptr %6, ptr addrspace(1) %0
  %7 = mul i16 %5, 4
  %8 = getelementptr inbounds i8, ptr %6, i16 %7
  call void @llvm.memcpy.p0.p1.i16(ptr %8, ptr addrspace(1) %1, i16 4, i1 false)
  store ptr null, ptr addrspace(1) %1
  %9 = getelementptr i8, ptr addrspace(1) %1, i16 2
  store ptr null, ptr addrspace(1) %9
  %10 = getelementptr i8, ptr addrspace(1) %1, i16 2
  %11 = load ptr, ptr addrspace(1) %10
  %12 = icmp ne ptr %11, null
  br i1 %12, label %b3, label %b2

b2:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %11)
  %13 = load ptr, ptr addrspace(1) %1
  call cc 1005 addrspace(1) void @N$BDRP(ptr %13)
  ret void

b3:
  %14 = getelementptr i8, ptr %11, i16 -4
  %15 = load i16, ptr %14
  store i16 0, ptr %2, !tbaa !2
  br label %b4

b4:
  %16 = load i16, ptr %2, !tbaa !2
  %17 = icmp ult i16 %16, %15
  br i1 %17, label %b6, label %b5

b5:
  br label %b2

b6:
  %18 = mul i16 %16, 2
  %19 = getelementptr inbounds i8, ptr %11, i16 %18
  %20 = load ptr, ptr %19
  call cc 1005 addrspace(1) void @N$BDRP(ptr %20)
  %21 = add i16 %16, 1
  store i16 %21, ptr %2, !tbaa !2
  br label %b4
}

define internal cc 1005 void @Desk.next(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(4) noalias nocapture %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca [4 x i8]
  %3 = load ptr, ptr addrspace(1) %1
  %4 = getelementptr i8, ptr %3, i16 -4
  %5 = load i16, ptr %4
  %6 = icmp eq i16 %5, 0
  br i1 %6, label %b2, label %b3

b2:
  store i8 1, ptr addrspace(1) %0
  ret void

b3:
  br label %b4

b4:
  %7 = load ptr, ptr addrspace(1) %1
  %8 = call cc 1005 addrspace(1) i16 @N$BSHR(ptr %7, i16 1)
  %9 = mul i16 %8, 4
  %10 = getelementptr inbounds i8, ptr %7, i16 %9
  call void @llvm.memcpy.p0.p0.i16(ptr %2, ptr %10, i16 4, i1 false)
  store i8 0, ptr addrspace(1) %0
  %11 = getelementptr i8, ptr addrspace(1) %0, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %11, ptr %2, i16 4, i1 false)
  ret void
}

define internal cc 1005 void @Desk.claim(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(4) noalias nocapture %1, i16 %2, i16 %3, ptr addrspace(1) noalias readonly nocapture %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca [4 x i8]
  %9 = alloca i16
  %10 = alloca i16
  %11 = alloca [8 x i8]
  %12 = alloca [4 x i8]
  %13 = alloca [4 x i8]
  %14 = alloca ptr
  %15 = alloca [6 x i8]
  %16 = alloca [8 x i8]
  store i16 %2, ptr %16, !tbaa !2
  %17 = getelementptr inbounds i8, ptr %16, i16 2
  store i16 %3, ptr %17, !tbaa !2
  %18 = getelementptr inbounds i8, ptr %16, i16 4
  store ptr addrspace(1) %4, ptr %18, !tbaa !2
  %19 = addrspacecast ptr %16 to ptr addrspace(1)
  store i8 1, ptr %15, !tbaa !2
  %20 = getelementptr i8, ptr @$str1, i16 6
  store ptr %20, ptr %14, !tbaa !2
  br label %b2

b2:
  %21 = load ptr, ptr addrspace(1) %1
  %22 = getelementptr i8, ptr %21, i16 -4
  %23 = load i16, ptr %22
  %24 = icmp ugt i16 %23, 0
  br i1 %24, label %b3, label %b4

b3:
  %25 = load ptr, ptr addrspace(1) %1
  %26 = call cc 1005 addrspace(1) i16 @N$BSHR(ptr %25, i16 1)
  %27 = mul i16 %26, 4
  %28 = getelementptr inbounds i8, ptr %25, i16 %27
  call void @llvm.memcpy.p0.p0.i16(ptr %12, ptr %28, i16 4, i1 false)
  call void @llvm.memcpy.p0.p0.i16(ptr %13, ptr %12, i16 4, i1 false)
  %29 = load ptr, ptr %13, !tbaa !2
  %30 = getelementptr i8, ptr %29, i16 -4
  %31 = load i16, ptr %30
  %32 = addrspacecast ptr %29 to ptr addrspace(1)
  store i16 %31, ptr %11, !tbaa !2
  %33 = getelementptr inbounds i8, ptr %11, i16 2
  store i16 %31, ptr %33, !tbaa !2
  %34 = getelementptr inbounds i8, ptr %11, i16 4
  store ptr addrspace(1) %32, ptr %34, !tbaa !2
  %35 = addrspacecast ptr %11 to ptr addrspace(1)
  %36 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %35, ptr addrspace(1) %19)
  %37 = icmp eq i8 %36, 0
  br i1 %37, label %b5, label %b6

b4:
  br label %b20

b5:
  %38 = load i8, ptr %15, !tbaa !2, !range !11
  %39 = icmp eq i8 %38, 0
  br i1 %39, label %b9, label %b8

b6:
  %40 = load ptr, ptr %14, !tbaa !2
  %41 = getelementptr i8, ptr %40, i16 -4
  %42 = load i16, ptr %41
  %43 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %40, i16 1, i16 4)
  store ptr %43, ptr %14, !tbaa !2
  %44 = mul i16 %42, 4
  %45 = getelementptr inbounds i8, ptr %43, i16 %44
  call void @llvm.memcpy.p0.p0.i16(ptr %45, ptr %13, i16 4, i1 false)
  store ptr null, ptr %13, !tbaa !2
  %46 = getelementptr inbounds i8, ptr %13, i16 2
  store ptr null, ptr %46, !tbaa !2
  br label %b7

b7:
  %47 = getelementptr inbounds i8, ptr %13, i16 2
  %48 = load ptr, ptr %47, !tbaa !2
  %49 = icmp ne ptr %48, null
  br i1 %49, label %b16, label %b15

b8:
  store i8 0, ptr %15, !tbaa !2
  %50 = getelementptr inbounds i8, ptr %15, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %50, ptr %13, i16 4, i1 false)
  store ptr null, ptr %13, !tbaa !2
  %51 = getelementptr inbounds i8, ptr %13, i16 2
  store ptr null, ptr %51, !tbaa !2
  br label %b7

b9:
  %52 = getelementptr inbounds i8, ptr %15, i16 4
  %53 = load ptr, ptr %52, !tbaa !2
  %54 = icmp ne ptr %53, null
  br i1 %54, label %b11, label %b10

b10:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %53)
  %55 = getelementptr inbounds i8, ptr %15, i16 2
  %56 = load ptr, ptr %55, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %56)
  br label %b8

b11:
  %57 = getelementptr i8, ptr %53, i16 -4
  %58 = load i16, ptr %57
  store i16 0, ptr %10, !tbaa !2
  br label %b12

b12:
  %59 = load i16, ptr %10, !tbaa !2
  %60 = icmp ult i16 %59, %58
  br i1 %60, label %b14, label %b13

b13:
  br label %b10

b14:
  %61 = mul i16 %59, 2
  %62 = getelementptr inbounds i8, ptr %53, i16 %61
  %63 = load ptr, ptr %62
  call cc 1005 addrspace(1) void @N$BDRP(ptr %63)
  %64 = add i16 %59, 1
  store i16 %64, ptr %10, !tbaa !2
  br label %b12

b15:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %48)
  %65 = load ptr, ptr %13, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %65)
  br label %b2

b16:
  %66 = getelementptr i8, ptr %48, i16 -4
  %67 = load i16, ptr %66
  store i16 0, ptr %9, !tbaa !2
  br label %b17

b17:
  %68 = load i16, ptr %9, !tbaa !2
  %69 = icmp ult i16 %68, %67
  br i1 %69, label %b19, label %b18

b18:
  br label %b15

b19:
  %70 = mul i16 %68, 2
  %71 = getelementptr inbounds i8, ptr %48, i16 %70
  %72 = load ptr, ptr %71
  call cc 1005 addrspace(1) void @N$BDRP(ptr %72)
  %73 = add i16 %68, 1
  store i16 %73, ptr %9, !tbaa !2
  br label %b17

b20:
  %74 = load ptr, ptr %14, !tbaa !2
  %75 = getelementptr i8, ptr %74, i16 -4
  %76 = load i16, ptr %75
  %77 = icmp ugt i16 %76, 0
  br i1 %77, label %b21, label %b22

b21:
  %78 = load ptr, ptr addrspace(1) %1
  %79 = getelementptr i8, ptr %78, i16 -4
  %80 = load i16, ptr %79
  %81 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %78, i16 1, i16 4)
  store ptr %81, ptr addrspace(1) %1
  %82 = mul i16 %80, 4
  %83 = getelementptr inbounds i8, ptr %81, i16 %82
  %84 = load ptr, ptr %14, !tbaa !2
  %85 = call cc 1005 addrspace(1) i16 @N$BSHR(ptr %84, i16 1)
  %86 = mul i16 %85, 4
  %87 = getelementptr inbounds i8, ptr %84, i16 %86
  call void @llvm.memcpy.p0.p0.i16(ptr %8, ptr %87, i16 4, i1 false)
  call void @llvm.memcpy.p0.p0.i16(ptr %83, ptr %8, i16 4, i1 false)
  br label %b20

b22:
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %0, ptr %15, i16 6, i1 false)
  store i16 0, ptr %15, !tbaa !2
  %88 = getelementptr inbounds i8, ptr %15, i16 2
  store i16 0, ptr %88, !tbaa !2
  %89 = getelementptr inbounds i8, ptr %15, i16 4
  store i16 0, ptr %89, !tbaa !2
  %90 = load ptr, ptr %14, !tbaa !2
  %91 = icmp ne ptr %90, null
  br i1 %91, label %b24, label %b23

b23:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %90)
  %92 = load i8, ptr %15, !tbaa !2, !range !11
  %93 = icmp eq i8 %92, 0
  br i1 %93, label %b34, label %b33

b24:
  %94 = getelementptr i8, ptr %90, i16 -4
  %95 = load i16, ptr %94
  store i16 0, ptr %7, !tbaa !2
  br label %b25

b25:
  %96 = load i16, ptr %7, !tbaa !2
  %97 = icmp ult i16 %96, %95
  br i1 %97, label %b27, label %b26

b26:
  br label %b23

b27:
  %98 = mul i16 %96, 4
  %99 = getelementptr inbounds i8, ptr %90, i16 %98
  %100 = getelementptr i8, ptr %99, i16 2
  %101 = load ptr, ptr %100
  %102 = icmp ne ptr %101, null
  br i1 %102, label %b29, label %b28

b28:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %101)
  %103 = load ptr, ptr %99
  call cc 1005 addrspace(1) void @N$BDRP(ptr %103)
  %104 = add i16 %96, 1
  store i16 %104, ptr %7, !tbaa !2
  br label %b25

b29:
  %105 = getelementptr i8, ptr %101, i16 -4
  %106 = load i16, ptr %105
  store i16 0, ptr %6, !tbaa !2
  br label %b30

b30:
  %107 = load i16, ptr %6, !tbaa !2
  %108 = icmp ult i16 %107, %106
  br i1 %108, label %b32, label %b31

b31:
  br label %b28

b32:
  %109 = mul i16 %107, 2
  %110 = getelementptr inbounds i8, ptr %101, i16 %109
  %111 = load ptr, ptr %110
  call cc 1005 addrspace(1) void @N$BDRP(ptr %111)
  %112 = add i16 %107, 1
  store i16 %112, ptr %6, !tbaa !2
  br label %b30

b33:
  ret void

b34:
  %113 = getelementptr inbounds i8, ptr %15, i16 4
  %114 = load ptr, ptr %113, !tbaa !2
  %115 = icmp ne ptr %114, null
  br i1 %115, label %b36, label %b35

b35:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %114)
  %116 = getelementptr inbounds i8, ptr %15, i16 2
  %117 = load ptr, ptr %116, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %117)
  br label %b33

b36:
  %118 = getelementptr i8, ptr %114, i16 -4
  %119 = load i16, ptr %118
  store i16 0, ptr %5, !tbaa !2
  br label %b37

b37:
  %120 = load i16, ptr %5, !tbaa !2
  %121 = icmp ult i16 %120, %119
  br i1 %121, label %b39, label %b38

b38:
  br label %b35

b39:
  %122 = mul i16 %120, 2
  %123 = getelementptr inbounds i8, ptr %114, i16 %122
  %124 = load ptr, ptr %123
  call cc 1005 addrspace(1) void @N$BDRP(ptr %124)
  %125 = add i16 %120, 1
  store i16 %125, ptr %5, !tbaa !2
  br label %b37
}

define internal cc 1005 void @Desk.close(ptr addrspace(1) nonnull dereferenceable(4) noalias nocapture %0, ptr addrspace(1) noalias %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca i16
  %3 = getelementptr i8, ptr @$str2, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %3)
  %4 = load ptr, ptr addrspace(1) %1
  call cc 1005 addrspace(1) void @N$PS(ptr %4)
  %5 = getelementptr i8, ptr @$str3, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %5)
  %6 = getelementptr i8, ptr addrspace(1) %1, i16 2
  %7 = load ptr, ptr addrspace(1) %6
  %8 = getelementptr i8, ptr %7, i16 -4
  %9 = load i16, ptr %8
  call cc 1005 addrspace(1) void @N$PU2(i16 %9)
  %10 = getelementptr i8, ptr @$str4, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %10)
  call cc 1005 addrspace(1) void @N$PN()
  %11 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %12 = load ptr, ptr addrspace(1) %11
  %13 = getelementptr i8, ptr %12, i16 -4
  %14 = load i16, ptr %13
  %15 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %12, i16 1, i16 4)
  %16 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %15, ptr addrspace(1) %16
  %17 = mul i16 %14, 4
  %18 = getelementptr inbounds i8, ptr %15, i16 %17
  call void @llvm.memcpy.p0.p1.i16(ptr %18, ptr addrspace(1) %1, i16 4, i1 false)
  store ptr null, ptr addrspace(1) %1
  %19 = getelementptr i8, ptr addrspace(1) %1, i16 2
  store ptr null, ptr addrspace(1) %19
  %20 = getelementptr i8, ptr addrspace(1) %1, i16 2
  %21 = load ptr, ptr addrspace(1) %20
  %22 = icmp ne ptr %21, null
  br i1 %22, label %b3, label %b2

b2:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %21)
  %23 = load ptr, ptr addrspace(1) %1
  call cc 1005 addrspace(1) void @N$BDRP(ptr %23)
  ret void

b3:
  %24 = getelementptr i8, ptr %21, i16 -4
  %25 = load i16, ptr %24
  store i16 0, ptr %2, !tbaa !2
  br label %b4

b4:
  %26 = load i16, ptr %2, !tbaa !2
  %27 = icmp ult i16 %26, %25
  br i1 %27, label %b6, label %b5

b5:
  br label %b2

b6:
  %28 = mul i16 %26, 2
  %29 = getelementptr inbounds i8, ptr %21, i16 %28
  %30 = load ptr, ptr %29
  call cc 1005 addrspace(1) void @N$BDRP(ptr %30)
  %31 = add i16 %26, 1
  store i16 %31, ptr %2, !tbaa !2
  br label %b4
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca [8 x i8]
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca [4 x i8]
  %9 = alloca [4 x i8]
  %10 = alloca [6 x i8]
  %11 = alloca i16
  %12 = alloca i16
  %13 = alloca [4 x i8]
  %14 = alloca [4 x i8]
  %15 = alloca [8 x i8]
  %16 = alloca [6 x i8]
  %17 = alloca i16
  %18 = alloca i16
  %19 = alloca [4 x i8]
  %20 = alloca [4 x i8]
  %21 = alloca [8 x i8]
  %22 = alloca [6 x i8]
  %23 = alloca [8 x i8]
  %24 = alloca [8 x i8]
  %25 = alloca [8 x i8]
  %26 = alloca [4 x i8]
  %27 = alloca [4 x i8]
  %28 = alloca [8 x i8]
  %29 = alloca [8 x i8]
  %30 = alloca [8 x i8]
  %31 = alloca [4 x i8]
  %32 = alloca [4 x i8]
  %33 = alloca [8 x i8]
  %34 = alloca [8 x i8]
  %35 = alloca [8 x i8]
  %36 = alloca [4 x i8]
  %37 = alloca [4 x i8]
  %38 = alloca [4 x i8]
  %39 = getelementptr i8, ptr @$str1, i16 6
  %40 = getelementptr i8, ptr @$str1, i16 6
  store ptr %39, ptr %38, !tbaa !2
  %41 = getelementptr inbounds i8, ptr %38, i16 2
  store ptr %40, ptr %41, !tbaa !2
  %42 = addrspacecast ptr %38 to ptr addrspace(1)
  %43 = addrspacecast ptr %36 to ptr addrspace(1)
  %44 = getelementptr i8, ptr @$str5, i16 6
  %45 = getelementptr i8, ptr %44, i16 -4
  %46 = load i16, ptr %45
  %47 = addrspacecast ptr %44 to ptr addrspace(1)
  store i16 %46, ptr %35, !tbaa !2
  %48 = getelementptr inbounds i8, ptr %35, i16 2
  store i16 %46, ptr %48, !tbaa !2
  %49 = getelementptr inbounds i8, ptr %35, i16 4
  store ptr addrspace(1) %47, ptr %49, !tbaa !2
  %50 = addrspacecast ptr %35 to ptr addrspace(1)
  %51 = load i16, ptr addrspace(1) %50, !tbaa !2
  %52 = getelementptr i8, ptr addrspace(1) %50, i16 2
  %53 = load i16, ptr addrspace(1) %52, !tbaa !2
  %54 = getelementptr i8, ptr addrspace(1) %50, i16 4
  %55 = load ptr addrspace(1), ptr addrspace(1) %54, !tbaa !2
  %56 = getelementptr i8, ptr @$str6, i16 6
  %57 = getelementptr i8, ptr %56, i16 -4
  %58 = load i16, ptr %57
  %59 = addrspacecast ptr %56 to ptr addrspace(1)
  store i16 %58, ptr %34, !tbaa !2
  %60 = getelementptr inbounds i8, ptr %34, i16 2
  store i16 %58, ptr %60, !tbaa !2
  %61 = getelementptr inbounds i8, ptr %34, i16 4
  store ptr addrspace(1) %59, ptr %61, !tbaa !2
  %62 = addrspacecast ptr %34 to ptr addrspace(1)
  %63 = load i16, ptr addrspace(1) %62, !tbaa !2
  %64 = getelementptr i8, ptr addrspace(1) %62, i16 2
  %65 = load i16, ptr addrspace(1) %64, !tbaa !2
  %66 = getelementptr i8, ptr addrspace(1) %62, i16 4
  %67 = load ptr addrspace(1), ptr addrspace(1) %66, !tbaa !2
  %68 = getelementptr i8, ptr @$str7, i16 6
  %69 = getelementptr i8, ptr %68, i16 -4
  %70 = load i16, ptr %69
  %71 = addrspacecast ptr %68 to ptr addrspace(1)
  store i16 %70, ptr %33, !tbaa !2
  %72 = getelementptr inbounds i8, ptr %33, i16 2
  store i16 %70, ptr %72, !tbaa !2
  %73 = getelementptr inbounds i8, ptr %33, i16 4
  store ptr addrspace(1) %71, ptr %73, !tbaa !2
  %74 = addrspacecast ptr %33 to ptr addrspace(1)
  %75 = load i16, ptr addrspace(1) %74, !tbaa !2
  %76 = getelementptr i8, ptr addrspace(1) %74, i16 2
  %77 = load i16, ptr addrspace(1) %76, !tbaa !2
  %78 = getelementptr i8, ptr addrspace(1) %74, i16 4
  %79 = load ptr addrspace(1), ptr addrspace(1) %78, !tbaa !2
  call cc 1005 addrspace(1) void @Ticket.new(ptr addrspace(1) %43, i16 %51, i16 %53, ptr addrspace(1) %55, i16 %63, i16 %65, ptr addrspace(1) %67, i16 %75, i16 %77, ptr addrspace(1) %79)
  call void @llvm.memcpy.p0.p0.i16(ptr %37, ptr %36, i16 4, i1 false)
  %80 = addrspacecast ptr %37 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Desk.open(ptr addrspace(1) %42, ptr addrspace(1) %80)
  %81 = addrspacecast ptr %38 to ptr addrspace(1)
  %82 = addrspacecast ptr %31 to ptr addrspace(1)
  %83 = getelementptr i8, ptr @$str8, i16 6
  %84 = getelementptr i8, ptr %83, i16 -4
  %85 = load i16, ptr %84
  %86 = addrspacecast ptr %83 to ptr addrspace(1)
  store i16 %85, ptr %30, !tbaa !2
  %87 = getelementptr inbounds i8, ptr %30, i16 2
  store i16 %85, ptr %87, !tbaa !2
  %88 = getelementptr inbounds i8, ptr %30, i16 4
  store ptr addrspace(1) %86, ptr %88, !tbaa !2
  %89 = addrspacecast ptr %30 to ptr addrspace(1)
  %90 = load i16, ptr addrspace(1) %89, !tbaa !2
  %91 = getelementptr i8, ptr addrspace(1) %89, i16 2
  %92 = load i16, ptr addrspace(1) %91, !tbaa !2
  %93 = getelementptr i8, ptr addrspace(1) %89, i16 4
  %94 = load ptr addrspace(1), ptr addrspace(1) %93, !tbaa !2
  %95 = getelementptr i8, ptr @$str9, i16 6
  %96 = getelementptr i8, ptr %95, i16 -4
  %97 = load i16, ptr %96
  %98 = addrspacecast ptr %95 to ptr addrspace(1)
  store i16 %97, ptr %29, !tbaa !2
  %99 = getelementptr inbounds i8, ptr %29, i16 2
  store i16 %97, ptr %99, !tbaa !2
  %100 = getelementptr inbounds i8, ptr %29, i16 4
  store ptr addrspace(1) %98, ptr %100, !tbaa !2
  %101 = addrspacecast ptr %29 to ptr addrspace(1)
  %102 = load i16, ptr addrspace(1) %101, !tbaa !2
  %103 = getelementptr i8, ptr addrspace(1) %101, i16 2
  %104 = load i16, ptr addrspace(1) %103, !tbaa !2
  %105 = getelementptr i8, ptr addrspace(1) %101, i16 4
  %106 = load ptr addrspace(1), ptr addrspace(1) %105, !tbaa !2
  %107 = getelementptr i8, ptr @$str10, i16 6
  %108 = getelementptr i8, ptr %107, i16 -4
  %109 = load i16, ptr %108
  %110 = addrspacecast ptr %107 to ptr addrspace(1)
  store i16 %109, ptr %28, !tbaa !2
  %111 = getelementptr inbounds i8, ptr %28, i16 2
  store i16 %109, ptr %111, !tbaa !2
  %112 = getelementptr inbounds i8, ptr %28, i16 4
  store ptr addrspace(1) %110, ptr %112, !tbaa !2
  %113 = addrspacecast ptr %28 to ptr addrspace(1)
  %114 = load i16, ptr addrspace(1) %113, !tbaa !2
  %115 = getelementptr i8, ptr addrspace(1) %113, i16 2
  %116 = load i16, ptr addrspace(1) %115, !tbaa !2
  %117 = getelementptr i8, ptr addrspace(1) %113, i16 4
  %118 = load ptr addrspace(1), ptr addrspace(1) %117, !tbaa !2
  call cc 1005 addrspace(1) void @Ticket.new(ptr addrspace(1) %82, i16 %90, i16 %92, ptr addrspace(1) %94, i16 %102, i16 %104, ptr addrspace(1) %106, i16 %114, i16 %116, ptr addrspace(1) %118)
  call void @llvm.memcpy.p0.p0.i16(ptr %32, ptr %31, i16 4, i1 false)
  %119 = addrspacecast ptr %32 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Desk.open(ptr addrspace(1) %81, ptr addrspace(1) %119)
  %120 = addrspacecast ptr %38 to ptr addrspace(1)
  %121 = addrspacecast ptr %26 to ptr addrspace(1)
  %122 = getelementptr i8, ptr @$str11, i16 6
  %123 = getelementptr i8, ptr %122, i16 -4
  %124 = load i16, ptr %123
  %125 = addrspacecast ptr %122 to ptr addrspace(1)
  store i16 %124, ptr %25, !tbaa !2
  %126 = getelementptr inbounds i8, ptr %25, i16 2
  store i16 %124, ptr %126, !tbaa !2
  %127 = getelementptr inbounds i8, ptr %25, i16 4
  store ptr addrspace(1) %125, ptr %127, !tbaa !2
  %128 = addrspacecast ptr %25 to ptr addrspace(1)
  %129 = load i16, ptr addrspace(1) %128, !tbaa !2
  %130 = getelementptr i8, ptr addrspace(1) %128, i16 2
  %131 = load i16, ptr addrspace(1) %130, !tbaa !2
  %132 = getelementptr i8, ptr addrspace(1) %128, i16 4
  %133 = load ptr addrspace(1), ptr addrspace(1) %132, !tbaa !2
  %134 = getelementptr i8, ptr @$str12, i16 6
  %135 = getelementptr i8, ptr %134, i16 -4
  %136 = load i16, ptr %135
  %137 = addrspacecast ptr %134 to ptr addrspace(1)
  store i16 %136, ptr %24, !tbaa !2
  %138 = getelementptr inbounds i8, ptr %24, i16 2
  store i16 %136, ptr %138, !tbaa !2
  %139 = getelementptr inbounds i8, ptr %24, i16 4
  store ptr addrspace(1) %137, ptr %139, !tbaa !2
  %140 = addrspacecast ptr %24 to ptr addrspace(1)
  %141 = load i16, ptr addrspace(1) %140, !tbaa !2
  %142 = getelementptr i8, ptr addrspace(1) %140, i16 2
  %143 = load i16, ptr addrspace(1) %142, !tbaa !2
  %144 = getelementptr i8, ptr addrspace(1) %140, i16 4
  %145 = load ptr addrspace(1), ptr addrspace(1) %144, !tbaa !2
  %146 = getelementptr i8, ptr @$str13, i16 6
  %147 = getelementptr i8, ptr %146, i16 -4
  %148 = load i16, ptr %147
  %149 = addrspacecast ptr %146 to ptr addrspace(1)
  store i16 %148, ptr %23, !tbaa !2
  %150 = getelementptr inbounds i8, ptr %23, i16 2
  store i16 %148, ptr %150, !tbaa !2
  %151 = getelementptr inbounds i8, ptr %23, i16 4
  store ptr addrspace(1) %149, ptr %151, !tbaa !2
  %152 = addrspacecast ptr %23 to ptr addrspace(1)
  %153 = load i16, ptr addrspace(1) %152, !tbaa !2
  %154 = getelementptr i8, ptr addrspace(1) %152, i16 2
  %155 = load i16, ptr addrspace(1) %154, !tbaa !2
  %156 = getelementptr i8, ptr addrspace(1) %152, i16 4
  %157 = load ptr addrspace(1), ptr addrspace(1) %156, !tbaa !2
  call cc 1005 addrspace(1) void @Ticket.new(ptr addrspace(1) %121, i16 %129, i16 %131, ptr addrspace(1) %133, i16 %141, i16 %143, ptr addrspace(1) %145, i16 %153, i16 %155, ptr addrspace(1) %157)
  call void @llvm.memcpy.p0.p0.i16(ptr %27, ptr %26, i16 4, i1 false)
  %158 = addrspacecast ptr %27 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Desk.open(ptr addrspace(1) %120, ptr addrspace(1) %158)
  %159 = addrspacecast ptr %22 to ptr addrspace(1)
  %160 = addrspacecast ptr %38 to ptr addrspace(1)
  %161 = getelementptr i8, ptr @$str8, i16 6
  %162 = getelementptr i8, ptr %161, i16 -4
  %163 = load i16, ptr %162
  %164 = addrspacecast ptr %161 to ptr addrspace(1)
  store i16 %163, ptr %21, !tbaa !2
  %165 = getelementptr inbounds i8, ptr %21, i16 2
  store i16 %163, ptr %165, !tbaa !2
  %166 = getelementptr inbounds i8, ptr %21, i16 4
  store ptr addrspace(1) %164, ptr %166, !tbaa !2
  %167 = addrspacecast ptr %21 to ptr addrspace(1)
  %168 = load i16, ptr addrspace(1) %167, !tbaa !2
  %169 = getelementptr i8, ptr addrspace(1) %167, i16 2
  %170 = load i16, ptr addrspace(1) %169, !tbaa !2
  %171 = getelementptr i8, ptr addrspace(1) %167, i16 4
  %172 = load ptr addrspace(1), ptr addrspace(1) %171, !tbaa !2
  call cc 1005 addrspace(1) void @Desk.claim(ptr addrspace(1) %159, ptr addrspace(1) %160, i16 %168, i16 %170, ptr addrspace(1) %172)
  %173 = load i8, ptr %22, !tbaa !2, !range !12
  %174 = icmp eq i8 %173, 0
  br i1 %174, label %b4, label %b3

b2:
  %175 = addrspacecast ptr %16 to ptr addrspace(1)
  %176 = addrspacecast ptr %38 to ptr addrspace(1)
  %177 = getelementptr i8, ptr @$str15, i16 6
  %178 = getelementptr i8, ptr %177, i16 -4
  %179 = load i16, ptr %178
  %180 = addrspacecast ptr %177 to ptr addrspace(1)
  store i16 %179, ptr %15, !tbaa !2
  %181 = getelementptr inbounds i8, ptr %15, i16 2
  store i16 %179, ptr %181, !tbaa !2
  %182 = getelementptr inbounds i8, ptr %15, i16 4
  store ptr addrspace(1) %180, ptr %182, !tbaa !2
  %183 = addrspacecast ptr %15 to ptr addrspace(1)
  %184 = load i16, ptr addrspace(1) %183, !tbaa !2
  %185 = getelementptr i8, ptr addrspace(1) %183, i16 2
  %186 = load i16, ptr addrspace(1) %185, !tbaa !2
  %187 = getelementptr i8, ptr addrspace(1) %183, i16 4
  %188 = load ptr addrspace(1), ptr addrspace(1) %187, !tbaa !2
  call cc 1005 addrspace(1) void @Desk.claim(ptr addrspace(1) %175, ptr addrspace(1) %176, i16 %184, i16 %186, ptr addrspace(1) %188)
  %189 = load i8, ptr %16, !tbaa !2, !range !12
  %190 = icmp eq i8 %189, 0
  br i1 %190, label %b20, label %b19

b3:
  %191 = getelementptr i8, ptr @$str14, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %191)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b4:
  %192 = getelementptr inbounds i8, ptr %22, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %20, ptr %192, i16 4, i1 false)
  %193 = addrspacecast ptr %38 to ptr addrspace(1)
  call void @llvm.memcpy.p0.p0.i16(ptr %19, ptr %20, i16 4, i1 false)
  store ptr null, ptr %20, !tbaa !2
  %194 = getelementptr inbounds i8, ptr %20, i16 2
  store ptr null, ptr %194, !tbaa !2
  %195 = addrspacecast ptr %19 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Desk.close(ptr addrspace(1) %193, ptr addrspace(1) %195)
  %196 = getelementptr inbounds i8, ptr %20, i16 2
  %197 = load ptr, ptr %196, !tbaa !2
  %198 = icmp ne ptr %197, null
  br i1 %198, label %b6, label %b5

b5:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %197)
  %199 = load ptr, ptr %20, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %199)
  br label %b2

b6:
  %200 = getelementptr i8, ptr %197, i16 -4
  %201 = load i16, ptr %200
  store i16 0, ptr %18, !tbaa !2
  br label %b7

b7:
  %202 = load i16, ptr %18, !tbaa !2
  %203 = icmp ult i16 %202, %201
  br i1 %203, label %b9, label %b8

b8:
  br label %b5

b9:
  %204 = mul i16 %202, 2
  %205 = getelementptr inbounds i8, ptr %197, i16 %204
  %206 = load ptr, ptr %205
  call cc 1005 addrspace(1) void @N$BDRP(ptr %206)
  %207 = add i16 %202, 1
  store i16 %207, ptr %18, !tbaa !2
  br label %b7

b18:
  br label %b34

b19:
  %208 = getelementptr i8, ptr @$str16, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %208)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b18

b20:
  %209 = getelementptr inbounds i8, ptr %16, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %14, ptr %209, i16 4, i1 false)
  %210 = addrspacecast ptr %38 to ptr addrspace(1)
  call void @llvm.memcpy.p0.p0.i16(ptr %13, ptr %14, i16 4, i1 false)
  store ptr null, ptr %14, !tbaa !2
  %211 = getelementptr inbounds i8, ptr %14, i16 2
  store ptr null, ptr %211, !tbaa !2
  %212 = addrspacecast ptr %13 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Desk.close(ptr addrspace(1) %210, ptr addrspace(1) %212)
  %213 = getelementptr inbounds i8, ptr %14, i16 2
  %214 = load ptr, ptr %213, !tbaa !2
  %215 = icmp ne ptr %214, null
  br i1 %215, label %b22, label %b21

b21:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %214)
  %216 = load ptr, ptr %14, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %216)
  br label %b18

b22:
  %217 = getelementptr i8, ptr %214, i16 -4
  %218 = load i16, ptr %217
  store i16 0, ptr %12, !tbaa !2
  br label %b23

b23:
  %219 = load i16, ptr %12, !tbaa !2
  %220 = icmp ult i16 %219, %218
  br i1 %220, label %b25, label %b24

b24:
  br label %b21

b25:
  %221 = mul i16 %219, 2
  %222 = getelementptr inbounds i8, ptr %214, i16 %221
  %223 = load ptr, ptr %222
  call cc 1005 addrspace(1) void @N$BDRP(ptr %223)
  %224 = add i16 %219, 1
  store i16 %224, ptr %12, !tbaa !2
  br label %b23

b34:
  br label %b35

b35:
  %225 = addrspacecast ptr %10 to ptr addrspace(1)
  %226 = addrspacecast ptr %38 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Desk.next(ptr addrspace(1) %225, ptr addrspace(1) %226)
  %227 = load i8, ptr %10, !tbaa !2, !range !12
  %228 = icmp eq i8 %227, 0
  br i1 %228, label %b39, label %b38

b36:
  %229 = load ptr, ptr %38, !tbaa !2
  %230 = getelementptr i8, ptr %229, i16 -4
  %231 = load i16, ptr %230
  call cc 1005 addrspace(1) void @N$PU2(i16 %231)
  %232 = getelementptr i8, ptr @$str17, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %232)
  %233 = getelementptr inbounds i8, ptr %38, i16 2
  %234 = load ptr, ptr %233, !tbaa !2
  %235 = getelementptr i8, ptr %234, i16 -4
  %236 = load i16, ptr %235
  call cc 1005 addrspace(1) void @N$PU2(i16 %236)
  %237 = getelementptr i8, ptr @$str18, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %237)
  call cc 1005 addrspace(1) void @N$PN()
  %238 = getelementptr inbounds i8, ptr %38, i16 2
  %239 = load ptr, ptr %238, !tbaa !2
  %240 = getelementptr i8, ptr %239, i16 -4
  %241 = load i16, ptr %240
  %242 = addrspacecast ptr %239 to ptr addrspace(1)
  store i16 %241, ptr %5, !tbaa !2
  %243 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %241, ptr %243, !tbaa !2
  %244 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %242, ptr %244, !tbaa !2
  %245 = addrspacecast ptr %5 to ptr addrspace(1)
  %246 = load i16, ptr addrspace(1) %245
  store i16 0, ptr %4, !tbaa !2
  br label %b53

b37:
  br label %b34

b38:
  br label %b36

b39:
  %247 = getelementptr inbounds i8, ptr %10, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %9, ptr %247, i16 4, i1 false)
  %248 = addrspacecast ptr %38 to ptr addrspace(1)
  call void @llvm.memcpy.p0.p0.i16(ptr %8, ptr %9, i16 4, i1 false)
  store ptr null, ptr %9, !tbaa !2
  %249 = getelementptr inbounds i8, ptr %9, i16 2
  store ptr null, ptr %249, !tbaa !2
  %250 = addrspacecast ptr %8 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Desk.close(ptr addrspace(1) %248, ptr addrspace(1) %250)
  %251 = getelementptr inbounds i8, ptr %9, i16 2
  %252 = load ptr, ptr %251, !tbaa !2
  %253 = icmp ne ptr %252, null
  br i1 %253, label %b41, label %b40

b40:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %252)
  %254 = load ptr, ptr %9, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %254)
  br label %b37

b41:
  %255 = getelementptr i8, ptr %252, i16 -4
  %256 = load i16, ptr %255
  store i16 0, ptr %7, !tbaa !2
  br label %b42

b42:
  %257 = load i16, ptr %7, !tbaa !2
  %258 = icmp ult i16 %257, %256
  br i1 %258, label %b44, label %b43

b43:
  br label %b40

b44:
  %259 = mul i16 %257, 2
  %260 = getelementptr inbounds i8, ptr %252, i16 %259
  %261 = load ptr, ptr %260
  call cc 1005 addrspace(1) void @N$BDRP(ptr %261)
  %262 = add i16 %257, 1
  store i16 %262, ptr %7, !tbaa !2
  br label %b42

b53:
  %263 = load i16, ptr %4, !tbaa !2
  %264 = icmp ult i16 %263, %246
  br i1 %264, label %b54, label %b56

b54:
  %265 = getelementptr i8, ptr addrspace(1) %245, i16 4
  %266 = load ptr addrspace(1), ptr addrspace(1) %265, !tbaa !2
  %267 = mul i16 %263, 4
  %268 = getelementptr inbounds i8, ptr addrspace(1) %266, i16 %267
  %269 = getelementptr i8, ptr @$str19, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %269)
  %270 = load ptr, ptr addrspace(1) %268
  call cc 1005 addrspace(1) void @N$PS(ptr %270)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b55

b55:
  %271 = load i16, ptr %4, !tbaa !2
  %272 = add i16 %271, 1
  store i16 %272, ptr %4, !tbaa !2
  br label %b53

b56:
  %273 = getelementptr inbounds i8, ptr %38, i16 2
  %274 = load ptr, ptr %273, !tbaa !2
  %275 = icmp ne ptr %274, null
  br i1 %275, label %b58, label %b57

b57:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %274)
  %276 = load ptr, ptr %38, !tbaa !2
  %277 = icmp ne ptr %276, null
  br i1 %277, label %b68, label %b67

b58:
  %278 = getelementptr i8, ptr %274, i16 -4
  %279 = load i16, ptr %278
  store i16 0, ptr %3, !tbaa !2
  br label %b59

b59:
  %280 = load i16, ptr %3, !tbaa !2
  %281 = icmp ult i16 %280, %279
  br i1 %281, label %b61, label %b60

b60:
  br label %b57

b61:
  %282 = mul i16 %280, 4
  %283 = getelementptr inbounds i8, ptr %274, i16 %282
  %284 = getelementptr i8, ptr %283, i16 2
  %285 = load ptr, ptr %284
  %286 = icmp ne ptr %285, null
  br i1 %286, label %b63, label %b62

b62:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %285)
  %287 = load ptr, ptr %283
  call cc 1005 addrspace(1) void @N$BDRP(ptr %287)
  %288 = add i16 %280, 1
  store i16 %288, ptr %3, !tbaa !2
  br label %b59

b63:
  %289 = getelementptr i8, ptr %285, i16 -4
  %290 = load i16, ptr %289
  store i16 0, ptr %2, !tbaa !2
  br label %b64

b64:
  %291 = load i16, ptr %2, !tbaa !2
  %292 = icmp ult i16 %291, %290
  br i1 %292, label %b66, label %b65

b65:
  br label %b62

b66:
  %293 = mul i16 %291, 2
  %294 = getelementptr inbounds i8, ptr %285, i16 %293
  %295 = load ptr, ptr %294
  call cc 1005 addrspace(1) void @N$BDRP(ptr %295)
  %296 = add i16 %291, 1
  store i16 %296, ptr %2, !tbaa !2
  br label %b64

b67:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %276)
  ret i16 0

b68:
  %297 = getelementptr i8, ptr %276, i16 -4
  %298 = load i16, ptr %297
  store i16 0, ptr %1, !tbaa !2
  br label %b69

b69:
  %299 = load i16, ptr %1, !tbaa !2
  %300 = icmp ult i16 %299, %298
  br i1 %300, label %b71, label %b70

b70:
  br label %b67

b71:
  %301 = mul i16 %299, 4
  %302 = getelementptr inbounds i8, ptr %276, i16 %301
  %303 = getelementptr i8, ptr %302, i16 2
  %304 = load ptr, ptr %303
  %305 = icmp ne ptr %304, null
  br i1 %305, label %b73, label %b72

b72:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %304)
  %306 = load ptr, ptr %302
  call cc 1005 addrspace(1) void @N$BDRP(ptr %306)
  %307 = add i16 %299, 1
  store i16 %307, ptr %1, !tbaa !2
  br label %b69

b73:
  %308 = getelementptr i8, ptr %304, i16 -4
  %309 = load i16, ptr %308
  store i16 0, ptr %0, !tbaa !2
  br label %b74

b74:
  %310 = load i16, ptr %0, !tbaa !2
  %311 = icmp ult i16 %310, %309
  br i1 %311, label %b76, label %b75

b75:
  br label %b72

b76:
  %312 = mul i16 %310, 2
  %313 = getelementptr inbounds i8, ptr %304, i16 %312
  %314 = load ptr, ptr %313
  call cc 1005 addrspace(1) void @N$BDRP(ptr %314)
  %315 = add i16 %310, 1
  store i16 %315, ptr %0, !tbaa !2
  br label %b74
}

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare void @llvm.memcpy.p0.p1.i16(ptr noalias nocapture writeonly, ptr addrspace(1) noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 i16 @N$BSHR(ptr, i16) addrspace(1)

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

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
!11 = !{i8 0, i8 2}
!12 = !{i8 0, i8 2}
