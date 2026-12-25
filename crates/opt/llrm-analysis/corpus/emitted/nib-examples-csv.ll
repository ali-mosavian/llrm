target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [20 x i8] c"\08\00\0D\00\0D\00Ada, pilot, 7\00"
@$str3 = internal constant [26 x i8] c"\08\00\13\00\13\00Grace,  admiral , 9\00"
@$str4 = internal constant [19 x i8] c"\08\00\0C\00\0C\00Linus ,  , 3\00"
@$str5 = internal constant [18 x i8] c"\08\00\0B\00\0B\00| (no role)\00"
@$str6 = internal constant [9 x i8] c"\08\00\02\00\02\00| \00"
@$str7 = internal constant [17 x i8] c"\08\00\0A\00\0A\00 at level \00"
@$str8 = internal constant [12 x i8] c"\08\00\05\00\05\00Grace\00"
@$str9 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"

define internal cc 1005 void @trimmed(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca [8 x i8]
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca [8 x i8]
  store i16 %1, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %2, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %3, ptr %9, !tbaa !2
  %10 = addrspacecast ptr %7 to ptr addrspace(1)
  store i16 0, ptr %6, !tbaa !2
  %11 = load i16, ptr addrspace(1) %10
  store i16 %11, ptr %5, !tbaa !2
  br label %b2

b2:
  %12 = load i16, ptr %6, !tbaa !2
  %13 = load i16, ptr %5, !tbaa !2
  %14 = icmp ult i16 %12, %13
  br i1 %14, label %b5, label %b4

b3:
  %15 = load i16, ptr %6, !tbaa !2
  %16 = add i16 %15, 1
  store i16 %16, ptr %6, !tbaa !2
  br label %b2

b4:
  br label %b8

b5:
  %17 = load i16, ptr %6, !tbaa !2
  %18 = load i16, ptr addrspace(1) %10, !tbaa !2
  %19 = icmp ult i16 %17, %18
  br i1 %19, label %b7, label %b6, !prof !11

b6:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b7:
  %20 = getelementptr i8, ptr addrspace(1) %10, i16 4
  %21 = load ptr addrspace(1), ptr addrspace(1) %20, !tbaa !2
  %22 = getelementptr inbounds i8, ptr addrspace(1) %21, i16 %17
  %23 = load i8, ptr addrspace(1) %22
  %24 = icmp eq i8 %23, 32
  br i1 %24, label %b3, label %b4

b8:
  %25 = load i16, ptr %5, !tbaa !2
  %26 = load i16, ptr %6, !tbaa !2
  %27 = icmp ugt i16 %25, %26
  br i1 %27, label %b11, label %b10

b9:
  %28 = load i16, ptr %5, !tbaa !2
  %29 = sub i16 %28, 1
  store i16 %29, ptr %5, !tbaa !2
  br label %b8

b10:
  %30 = getelementptr i8, ptr addrspace(1) %10, i16 4
  %31 = load ptr addrspace(1), ptr addrspace(1) %30, !tbaa !2
  %32 = load i16, ptr addrspace(1) %10, !tbaa !2
  %33 = load i16, ptr %6, !tbaa !2
  %34 = load i16, ptr %5, !tbaa !2
  %35 = icmp ule i16 %34, %32
  br i1 %35, label %b13, label %b6, !prof !11

b11:
  %36 = load i16, ptr %5, !tbaa !2
  %37 = sub i16 %36, 1
  %38 = load i16, ptr addrspace(1) %10, !tbaa !2
  %39 = icmp ult i16 %37, %38
  br i1 %39, label %b12, label %b6, !prof !11

b12:
  %40 = getelementptr i8, ptr addrspace(1) %10, i16 4
  %41 = load ptr addrspace(1), ptr addrspace(1) %40, !tbaa !2
  %42 = getelementptr inbounds i8, ptr addrspace(1) %41, i16 %37
  %43 = load i8, ptr addrspace(1) %42
  %44 = icmp eq i8 %43, 32
  br i1 %44, label %b9, label %b10

b13:
  %45 = icmp ule i16 %33, %34
  br i1 %45, label %b14, label %b6, !prof !11

b14:
  %46 = getelementptr inbounds i8, ptr addrspace(1) %31, i16 %33
  %47 = sub i16 %34, %33
  store i16 %47, ptr %4, !tbaa !2
  %48 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %47, ptr %48, !tbaa !2
  %49 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %46, ptr %49, !tbaa !2
  %50 = addrspacecast ptr %4 to ptr addrspace(1)
  %51 = load i16, ptr addrspace(1) %50, !tbaa !2
  store i16 %51, ptr addrspace(1) %0
  %52 = getelementptr i8, ptr addrspace(1) %50, i16 2
  %53 = load i16, ptr addrspace(1) %52, !tbaa !2
  %54 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %53, ptr addrspace(1) %54
  %55 = getelementptr i8, ptr addrspace(1) %50, i16 4
  %56 = load ptr addrspace(1), ptr addrspace(1) %55, !tbaa !2
  %57 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr addrspace(1) %56, ptr addrspace(1) %57
  ret void
}

define internal cc 1005 void @field(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly %3, i16 %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca [8 x i8]
  %6 = alloca [8 x i8]
  %7 = alloca [8 x i8]
  %8 = alloca [8 x i8]
  %9 = alloca [8 x i8]
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca i16
  %13 = alloca i16
  %14 = alloca [8 x i8]
  store i16 %1, ptr %14, !tbaa !2
  %15 = getelementptr inbounds i8, ptr %14, i16 2
  store i16 %2, ptr %15, !tbaa !2
  %16 = getelementptr inbounds i8, ptr %14, i16 4
  store ptr addrspace(1) %3, ptr %16, !tbaa !2
  %17 = addrspacecast ptr %14 to ptr addrspace(1)
  store i16 0, ptr %13, !tbaa !2
  store i16 0, ptr %12, !tbaa !2
  %18 = load i16, ptr addrspace(1) %17
  store i16 0, ptr %11, !tbaa !2
  store i16 %18, ptr %10, !tbaa !2
  br label %b2

b2:
  %19 = load i16, ptr %11, !tbaa !2
  %20 = load i16, ptr %10, !tbaa !2
  %21 = icmp ult i16 %19, %20
  br i1 %21, label %b3, label %b5

b3:
  %22 = load i16, ptr %11, !tbaa !2
  %23 = load i16, ptr addrspace(1) %17, !tbaa !2
  %24 = icmp ult i16 %22, %23
  br i1 %24, label %b10, label %b9, !prof !11

b4:
  %25 = load i16, ptr %11, !tbaa !2
  %26 = add nuw i16 %25, 1
  store i16 %26, ptr %11, !tbaa !2
  br label %b2

b5:
  %27 = load i16, ptr %13, !tbaa !2
  %28 = icmp eq i16 %27, %4
  br i1 %28, label %b16, label %b17

b6:
  %29 = load i16, ptr %13, !tbaa !2
  %30 = icmp eq i16 %29, %4
  br i1 %30, label %b11, label %b12

b7:
  br label %b8

b8:
  br label %b4

b9:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b10:
  %31 = getelementptr i8, ptr addrspace(1) %17, i16 4
  %32 = load ptr addrspace(1), ptr addrspace(1) %31, !tbaa !2
  %33 = getelementptr inbounds i8, ptr addrspace(1) %32, i16 %22
  %34 = load i8, ptr addrspace(1) %33
  %35 = icmp eq i8 %34, 44
  br i1 %35, label %b6, label %b7

b11:
  %36 = addrspacecast ptr %9 to ptr addrspace(1)
  %37 = getelementptr i8, ptr addrspace(1) %17, i16 4
  %38 = load ptr addrspace(1), ptr addrspace(1) %37, !tbaa !2
  %39 = load i16, ptr addrspace(1) %17, !tbaa !2
  %40 = load i16, ptr %12, !tbaa !2
  %41 = load i16, ptr %11, !tbaa !2
  %42 = icmp ule i16 %41, %39
  br i1 %42, label %b14, label %b9, !prof !11

b12:
  br label %b13

b13:
  %43 = load i16, ptr %13, !tbaa !2
  %44 = add i16 %43, 1
  store i16 %44, ptr %13, !tbaa !2
  %45 = load i16, ptr %11, !tbaa !2
  %46 = add i16 %45, 1
  store i16 %46, ptr %12, !tbaa !2
  br label %b8

b14:
  %47 = icmp ule i16 %40, %41
  br i1 %47, label %b15, label %b9, !prof !11

b15:
  %48 = getelementptr inbounds i8, ptr addrspace(1) %38, i16 %40
  %49 = sub i16 %41, %40
  store i16 %49, ptr %8, !tbaa !2
  %50 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 %49, ptr %50, !tbaa !2
  %51 = getelementptr inbounds i8, ptr %8, i16 4
  store ptr addrspace(1) %48, ptr %51, !tbaa !2
  %52 = addrspacecast ptr %8 to ptr addrspace(1)
  %53 = load i16, ptr addrspace(1) %52, !tbaa !2
  %54 = getelementptr i8, ptr addrspace(1) %52, i16 2
  %55 = load i16, ptr addrspace(1) %54, !tbaa !2
  %56 = getelementptr i8, ptr addrspace(1) %52, i16 4
  %57 = load ptr addrspace(1), ptr addrspace(1) %56, !tbaa !2
  call cc 1005 addrspace(1) void @trimmed(ptr addrspace(1) %36, i16 %53, i16 %55, ptr addrspace(1) %57)
  %58 = load i16, ptr addrspace(1) %36, !tbaa !2
  store i16 %58, ptr addrspace(1) %0
  %59 = getelementptr i8, ptr addrspace(1) %36, i16 2
  %60 = load i16, ptr addrspace(1) %59, !tbaa !2
  %61 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %60, ptr addrspace(1) %61
  %62 = getelementptr i8, ptr addrspace(1) %36, i16 4
  %63 = load ptr addrspace(1), ptr addrspace(1) %62, !tbaa !2
  %64 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr addrspace(1) %63, ptr addrspace(1) %64
  ret void

b16:
  %65 = addrspacecast ptr %7 to ptr addrspace(1)
  %66 = getelementptr i8, ptr addrspace(1) %17, i16 4
  %67 = load ptr addrspace(1), ptr addrspace(1) %66, !tbaa !2
  %68 = load i16, ptr addrspace(1) %17, !tbaa !2
  %69 = load i16, ptr %12, !tbaa !2
  %70 = load i16, ptr addrspace(1) %17
  %71 = icmp ule i16 %70, %68
  br i1 %71, label %b19, label %b9, !prof !11

b17:
  br label %b18

b18:
  %72 = getelementptr i8, ptr addrspace(1) %17, i16 4
  %73 = load ptr addrspace(1), ptr addrspace(1) %72, !tbaa !2
  %74 = load i16, ptr addrspace(1) %17, !tbaa !2
  %75 = icmp ule i16 0, %74
  br i1 %75, label %b21, label %b9, !prof !11

b19:
  %76 = icmp ule i16 %69, %70
  br i1 %76, label %b20, label %b9, !prof !11

b20:
  %77 = getelementptr inbounds i8, ptr addrspace(1) %67, i16 %69
  %78 = sub i16 %70, %69
  store i16 %78, ptr %6, !tbaa !2
  %79 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %78, ptr %79, !tbaa !2
  %80 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %77, ptr %80, !tbaa !2
  %81 = addrspacecast ptr %6 to ptr addrspace(1)
  %82 = load i16, ptr addrspace(1) %81, !tbaa !2
  %83 = getelementptr i8, ptr addrspace(1) %81, i16 2
  %84 = load i16, ptr addrspace(1) %83, !tbaa !2
  %85 = getelementptr i8, ptr addrspace(1) %81, i16 4
  %86 = load ptr addrspace(1), ptr addrspace(1) %85, !tbaa !2
  call cc 1005 addrspace(1) void @trimmed(ptr addrspace(1) %65, i16 %82, i16 %84, ptr addrspace(1) %86)
  %87 = load i16, ptr addrspace(1) %65, !tbaa !2
  store i16 %87, ptr addrspace(1) %0
  %88 = getelementptr i8, ptr addrspace(1) %65, i16 2
  %89 = load i16, ptr addrspace(1) %88, !tbaa !2
  %90 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %89, ptr addrspace(1) %90
  %91 = getelementptr i8, ptr addrspace(1) %65, i16 4
  %92 = load ptr addrspace(1), ptr addrspace(1) %91, !tbaa !2
  %93 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr addrspace(1) %92, ptr addrspace(1) %93
  ret void

b21:
  store i16 0, ptr %5, !tbaa !2
  %94 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 0, ptr %94, !tbaa !2
  %95 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %73, ptr %95, !tbaa !2
  %96 = addrspacecast ptr %5 to ptr addrspace(1)
  %97 = load i16, ptr addrspace(1) %96, !tbaa !2
  store i16 %97, ptr addrspace(1) %0
  %98 = getelementptr i8, ptr addrspace(1) %96, i16 2
  %99 = load i16, ptr addrspace(1) %98, !tbaa !2
  %100 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %99, ptr addrspace(1) %100
  %101 = getelementptr i8, ptr addrspace(1) %96, i16 4
  %102 = load ptr addrspace(1), ptr addrspace(1) %101, !tbaa !2
  %103 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr addrspace(1) %102, ptr addrspace(1) %103
  ret void
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca ptr
  %2 = alloca i8
  %3 = alloca [8 x i8]
  %4 = alloca [8 x i8]
  %5 = alloca [8 x i8]
  %6 = alloca [8 x i8]
  %7 = alloca [8 x i8]
  %8 = alloca [8 x i8]
  %9 = alloca [8 x i8]
  %10 = alloca [8 x i8]
  %11 = alloca [8 x i8]
  %12 = alloca i16
  %13 = alloca ptr
  %14 = getelementptr i8, ptr @$str1, i16 6
  %15 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %14, i16 3, i16 2)
  %16 = getelementptr inbounds i8, ptr %15, i16 0
  %17 = getelementptr i8, ptr @$str2, i16 6
  store ptr %17, ptr %16
  %18 = getelementptr inbounds i8, ptr %15, i16 2
  %19 = getelementptr i8, ptr @$str3, i16 6
  store ptr %19, ptr %18
  %20 = getelementptr inbounds i8, ptr %15, i16 4
  %21 = getelementptr i8, ptr @$str4, i16 6
  store ptr %21, ptr %20
  store ptr %15, ptr %13, !tbaa !2
  %22 = load ptr, ptr %13, !tbaa !2
  %23 = getelementptr i8, ptr %22, i16 -4
  %24 = load i16, ptr %23
  store i16 0, ptr %12, !tbaa !2
  br label %b2

b2:
  %25 = load i16, ptr %12, !tbaa !2
  %26 = icmp ult i16 %25, %24
  br i1 %26, label %b3, label %b5

b3:
  %27 = mul i16 %25, 2
  %28 = getelementptr inbounds i8, ptr %22, i16 %27
  %29 = addrspacecast ptr %11 to ptr addrspace(1)
  %30 = load ptr, ptr %28
  %31 = getelementptr i8, ptr %30, i16 -4
  %32 = load i16, ptr %31
  %33 = addrspacecast ptr %30 to ptr addrspace(1)
  store i16 %32, ptr %10, !tbaa !2
  %34 = getelementptr inbounds i8, ptr %10, i16 2
  store i16 %32, ptr %34, !tbaa !2
  %35 = getelementptr inbounds i8, ptr %10, i16 4
  store ptr addrspace(1) %33, ptr %35, !tbaa !2
  %36 = addrspacecast ptr %10 to ptr addrspace(1)
  %37 = load i16, ptr addrspace(1) %36, !tbaa !2
  %38 = getelementptr i8, ptr addrspace(1) %36, i16 2
  %39 = load i16, ptr addrspace(1) %38, !tbaa !2
  %40 = getelementptr i8, ptr addrspace(1) %36, i16 4
  %41 = load ptr addrspace(1), ptr addrspace(1) %40, !tbaa !2
  call cc 1005 addrspace(1) void @field(ptr addrspace(1) %29, i16 %37, i16 %39, ptr addrspace(1) %41, i16 0)
  %42 = addrspacecast ptr %9 to ptr addrspace(1)
  %43 = load ptr, ptr %28
  %44 = getelementptr i8, ptr %43, i16 -4
  %45 = load i16, ptr %44
  %46 = addrspacecast ptr %43 to ptr addrspace(1)
  store i16 %45, ptr %8, !tbaa !2
  %47 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 %45, ptr %47, !tbaa !2
  %48 = getelementptr inbounds i8, ptr %8, i16 4
  store ptr addrspace(1) %46, ptr %48, !tbaa !2
  %49 = addrspacecast ptr %8 to ptr addrspace(1)
  %50 = load i16, ptr addrspace(1) %49, !tbaa !2
  %51 = getelementptr i8, ptr addrspace(1) %49, i16 2
  %52 = load i16, ptr addrspace(1) %51, !tbaa !2
  %53 = getelementptr i8, ptr addrspace(1) %49, i16 4
  %54 = load ptr addrspace(1), ptr addrspace(1) %53, !tbaa !2
  call cc 1005 addrspace(1) void @field(ptr addrspace(1) %42, i16 %50, i16 %52, ptr addrspace(1) %54, i16 1)
  %55 = load i16, ptr addrspace(1) %42
  %56 = icmp eq i16 %55, 0
  br i1 %56, label %b6, label %b7

b4:
  %57 = load i16, ptr %12, !tbaa !2
  %58 = add i16 %57, 1
  store i16 %58, ptr %12, !tbaa !2
  br label %b2

b5:
  %59 = addrspacecast ptr %5 to ptr addrspace(1)
  %60 = load ptr, ptr %13, !tbaa !2
  %61 = getelementptr i8, ptr %60, i16 -4
  %62 = load i16, ptr %61
  %63 = icmp ult i16 1, %62
  br i1 %63, label %b10, label %b9, !prof !11

b6:
  call cc 1005 addrspace(1) void @N$PFLD(i8 zeroext 6, i8 zeroext 10, i8 zeroext 32, i8 zeroext 1)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %29)
  %64 = getelementptr i8, ptr @$str5, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %64)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b8

b7:
  %65 = addrspacecast ptr %7 to ptr addrspace(1)
  %66 = load ptr, ptr %28
  %67 = getelementptr i8, ptr %66, i16 -4
  %68 = load i16, ptr %67
  %69 = addrspacecast ptr %66 to ptr addrspace(1)
  store i16 %68, ptr %6, !tbaa !2
  %70 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %68, ptr %70, !tbaa !2
  %71 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %69, ptr %71, !tbaa !2
  %72 = addrspacecast ptr %6 to ptr addrspace(1)
  %73 = load i16, ptr addrspace(1) %72, !tbaa !2
  %74 = getelementptr i8, ptr addrspace(1) %72, i16 2
  %75 = load i16, ptr addrspace(1) %74, !tbaa !2
  %76 = getelementptr i8, ptr addrspace(1) %72, i16 4
  %77 = load ptr addrspace(1), ptr addrspace(1) %76, !tbaa !2
  call cc 1005 addrspace(1) void @field(ptr addrspace(1) %65, i16 %73, i16 %75, ptr addrspace(1) %77, i16 2)
  call cc 1005 addrspace(1) void @N$PFLD(i8 zeroext 6, i8 zeroext 10, i8 zeroext 32, i8 zeroext 1)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %29)
  %78 = getelementptr i8, ptr @$str6, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %78)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %42)
  %79 = getelementptr i8, ptr @$str7, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %79)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %65)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b8

b8:
  br label %b4

b9:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b10:
  %80 = getelementptr inbounds i8, ptr %60, i16 2
  %81 = load ptr, ptr %80
  %82 = getelementptr i8, ptr %81, i16 -4
  %83 = load i16, ptr %82
  %84 = addrspacecast ptr %81 to ptr addrspace(1)
  store i16 %83, ptr %4, !tbaa !2
  %85 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %83, ptr %85, !tbaa !2
  %86 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %84, ptr %86, !tbaa !2
  %87 = addrspacecast ptr %4 to ptr addrspace(1)
  %88 = load i16, ptr addrspace(1) %87, !tbaa !2
  %89 = getelementptr i8, ptr addrspace(1) %87, i16 2
  %90 = load i16, ptr addrspace(1) %89, !tbaa !2
  %91 = getelementptr i8, ptr addrspace(1) %87, i16 4
  %92 = load ptr addrspace(1), ptr addrspace(1) %91, !tbaa !2
  call cc 1005 addrspace(1) void @field(ptr addrspace(1) %59, i16 %88, i16 %90, ptr addrspace(1) %92, i16 0)
  %93 = getelementptr i8, ptr @$str8, i16 6
  %94 = getelementptr i8, ptr %93, i16 -4
  %95 = load i16, ptr %94
  %96 = addrspacecast ptr %93 to ptr addrspace(1)
  store i16 %95, ptr %3, !tbaa !2
  %97 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %95, ptr %97, !tbaa !2
  %98 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %96, ptr %98, !tbaa !2
  %99 = addrspacecast ptr %3 to ptr addrspace(1)
  %100 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %59, ptr addrspace(1) %99)
  %101 = icmp eq i8 %100, 0
  %102 = zext i1 %101 to i8
  store i8 %102, ptr %2, !tbaa !2
  %103 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %59)
  store ptr %103, ptr %1, !tbaa !2
  %104 = load i8, ptr %2, !tbaa !2, !range !9
  call cc 1005 addrspace(1) void @N$PB(i8 %104)
  %105 = getelementptr i8, ptr @$str9, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %105)
  %106 = load ptr, ptr %1, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr %106)
  call cc 1005 addrspace(1) void @N$PN()
  %107 = load ptr, ptr %1, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %107)
  %108 = load ptr, ptr %13, !tbaa !2
  %109 = icmp ne ptr %108, null
  br i1 %109, label %b12, label %b11

b11:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %108)
  ret i16 0

b12:
  %110 = getelementptr i8, ptr %108, i16 -4
  %111 = load i16, ptr %110
  store i16 0, ptr %0, !tbaa !2
  br label %b13

b13:
  %112 = load i16, ptr %0, !tbaa !2
  %113 = icmp ult i16 %112, %111
  br i1 %113, label %b15, label %b14

b14:
  br label %b11

b15:
  %114 = mul i16 %112, 2
  %115 = getelementptr inbounds i8, ptr %108, i16 %114
  %116 = load ptr, ptr %115
  call cc 1005 addrspace(1) void @N$BDRP(ptr %116)
  %117 = add i16 %112, 1
  store i16 %117, ptr %0, !tbaa !2
  br label %b13
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$PFLD(i8, i8, i8, i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PB(i8) addrspace(1) memory(inaccessiblemem: readwrite)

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
!9 = !{i8 0, i8 2}
!10 = !{!"branch_weights", i32 1, i32 1048575}
!11 = !{!"branch_weights", i32 1048575, i32 1}
