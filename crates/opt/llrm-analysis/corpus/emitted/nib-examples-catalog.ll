target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [11 x i8] c"\08\00\04\00\04\00bolt\00"
@$str3 = internal constant [11 x i8] c"\08\00\04\00\04\00gear\00"
@$str4 = internal constant [10 x i8] c"\08\00\03\00\03\00cog\00"
@$str5 = internal constant [10 x i8] c"\08\00\03\00\03\00pin\00"
@$str6 = internal constant [9 x i8] c"\08\00\02\00\02\00: \00"
@$str7 = internal constant [11 x i8] c"\08\00\04\00\04\00 at \00"
@$str8 = internal constant [13 x i8] c"\08\00\06\00\06\00no pin\00"
@$str9 = internal constant [21 x i8] c"\08\00\0E\00\0E\00cheapest gear \00"
@$str10 = internal constant [14 x i8] c"\08\00\07\00\07\00no gear\00"
@$str11 = internal constant [24 x i8] c"\08\00\11\00\11\00 under 20, first \00"
@$str12 = internal constant [12 x i8] c"\08\00\05\00\05\00low: \00"
@$str13 = internal constant [9 x i8] c"\08\00\02\00\02\00 (\00"
@$str14 = internal constant [8 x i8] c"\08\00\01\00\01\00)\00"
@$str15 = internal constant [10 x i8] c"\08\00\03\00\03\00nut\00"
@$str16 = internal constant [13 x i8] c"\08\00\06\00\06\00 parts\00"

define internal cc 1005 void @Catalog.add(ptr addrspace(1) nonnull dereferenceable(2) noalias nocapture %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3, i16 %4, i16 %5) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %6 = alloca [8 x i8]
  store i16 %1, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %2, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %3, ptr %8, !tbaa !2
  %9 = addrspacecast ptr %6 to ptr addrspace(1)
  %10 = load ptr, ptr addrspace(1) %0
  %11 = getelementptr i8, ptr %10, i16 -4
  %12 = load i16, ptr %11
  %13 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %10, i16 1, i16 6)
  store ptr %13, ptr addrspace(1) %0
  %14 = mul i16 %12, 6
  %15 = getelementptr inbounds i8, ptr %13, i16 %14
  %16 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %9)
  store ptr %16, ptr %15
  %17 = getelementptr i8, ptr %15, i16 2
  store i16 %4, ptr %17
  %18 = getelementptr i8, ptr %15, i16 4
  store i16 %5, ptr %18
  ret void
}

define internal cc 1005 void @north(ptr addrspace(1) %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i16
  %2 = alloca [8 x i8]
  %3 = alloca [8 x i8]
  %4 = alloca [8 x i8]
  %5 = alloca [2 x i8]
  %6 = getelementptr i8, ptr @$str1, i16 6
  store ptr %6, ptr %5, !tbaa !2
  %7 = addrspacecast ptr %5 to ptr addrspace(1)
  %8 = getelementptr i8, ptr @$str2, i16 6
  %9 = getelementptr i8, ptr %8, i16 -4
  %10 = load i16, ptr %9
  %11 = addrspacecast ptr %8 to ptr addrspace(1)
  store i16 %10, ptr %4, !tbaa !2
  %12 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %10, ptr %12, !tbaa !2
  %13 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %11, ptr %13, !tbaa !2
  %14 = addrspacecast ptr %4 to ptr addrspace(1)
  %15 = load i16, ptr addrspace(1) %14, !tbaa !2
  %16 = getelementptr i8, ptr addrspace(1) %14, i16 2
  %17 = load i16, ptr addrspace(1) %16, !tbaa !2
  %18 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %19 = load ptr addrspace(1), ptr addrspace(1) %18, !tbaa !2
  call cc 1005 addrspace(1) void @Catalog.add(ptr addrspace(1) %7, i16 %15, i16 %17, ptr addrspace(1) %19, i16 5, i16 40)
  %20 = addrspacecast ptr %5 to ptr addrspace(1)
  %21 = getelementptr i8, ptr @$str3, i16 6
  %22 = getelementptr i8, ptr %21, i16 -4
  %23 = load i16, ptr %22
  %24 = addrspacecast ptr %21 to ptr addrspace(1)
  store i16 %23, ptr %3, !tbaa !2
  %25 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %23, ptr %25, !tbaa !2
  %26 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %24, ptr %26, !tbaa !2
  %27 = addrspacecast ptr %3 to ptr addrspace(1)
  %28 = load i16, ptr addrspace(1) %27, !tbaa !2
  %29 = getelementptr i8, ptr addrspace(1) %27, i16 2
  %30 = load i16, ptr addrspace(1) %29, !tbaa !2
  %31 = getelementptr i8, ptr addrspace(1) %27, i16 4
  %32 = load ptr addrspace(1), ptr addrspace(1) %31, !tbaa !2
  call cc 1005 addrspace(1) void @Catalog.add(ptr addrspace(1) %20, i16 %28, i16 %30, ptr addrspace(1) %32, i16 30, i16 3)
  %33 = addrspacecast ptr %5 to ptr addrspace(1)
  %34 = getelementptr i8, ptr @$str4, i16 6
  %35 = getelementptr i8, ptr %34, i16 -4
  %36 = load i16, ptr %35
  %37 = addrspacecast ptr %34 to ptr addrspace(1)
  store i16 %36, ptr %2, !tbaa !2
  %38 = getelementptr inbounds i8, ptr %2, i16 2
  store i16 %36, ptr %38, !tbaa !2
  %39 = getelementptr inbounds i8, ptr %2, i16 4
  store ptr addrspace(1) %37, ptr %39, !tbaa !2
  %40 = addrspacecast ptr %2 to ptr addrspace(1)
  %41 = load i16, ptr addrspace(1) %40, !tbaa !2
  %42 = getelementptr i8, ptr addrspace(1) %40, i16 2
  %43 = load i16, ptr addrspace(1) %42, !tbaa !2
  %44 = getelementptr i8, ptr addrspace(1) %40, i16 4
  %45 = load ptr addrspace(1), ptr addrspace(1) %44, !tbaa !2
  call cc 1005 addrspace(1) void @Catalog.add(ptr addrspace(1) %33, i16 %41, i16 %43, ptr addrspace(1) %45, i16 12, i16 0)
  %46 = load ptr, ptr %5, !tbaa !2
  store ptr %46, ptr addrspace(1) %0
  store ptr null, ptr %5, !tbaa !2
  %47 = load ptr, ptr %5, !tbaa !2
  %48 = icmp ne ptr %47, null
  br i1 %48, label %b3, label %b2

b2:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %47)
  ret void

b3:
  %49 = getelementptr i8, ptr %47, i16 -4
  %50 = load i16, ptr %49
  store i16 0, ptr %1, !tbaa !2
  br label %b4

b4:
  %51 = load i16, ptr %1, !tbaa !2
  %52 = icmp ult i16 %51, %50
  br i1 %52, label %b6, label %b5

b5:
  br label %b2

b6:
  %53 = mul i16 %51, 6
  %54 = getelementptr inbounds i8, ptr %47, i16 %53
  %55 = load ptr, ptr %54
  call cc 1005 addrspace(1) void @N$BDRP(ptr %55)
  %56 = add i16 %51, 1
  store i16 %56, ptr %1, !tbaa !2
  br label %b4
}

define internal cc 1005 void @south(ptr addrspace(1) %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i16
  %2 = alloca [8 x i8]
  %3 = alloca [8 x i8]
  %4 = alloca [2 x i8]
  %5 = getelementptr i8, ptr @$str1, i16 6
  store ptr %5, ptr %4, !tbaa !2
  %6 = addrspacecast ptr %4 to ptr addrspace(1)
  %7 = getelementptr i8, ptr @$str3, i16 6
  %8 = getelementptr i8, ptr %7, i16 -4
  %9 = load i16, ptr %8
  %10 = addrspacecast ptr %7 to ptr addrspace(1)
  store i16 %9, ptr %3, !tbaa !2
  %11 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %9, ptr %11, !tbaa !2
  %12 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %10, ptr %12, !tbaa !2
  %13 = addrspacecast ptr %3 to ptr addrspace(1)
  %14 = load i16, ptr addrspace(1) %13, !tbaa !2
  %15 = getelementptr i8, ptr addrspace(1) %13, i16 2
  %16 = load i16, ptr addrspace(1) %15, !tbaa !2
  %17 = getelementptr i8, ptr addrspace(1) %13, i16 4
  %18 = load ptr addrspace(1), ptr addrspace(1) %17, !tbaa !2
  call cc 1005 addrspace(1) void @Catalog.add(ptr addrspace(1) %6, i16 %14, i16 %16, ptr addrspace(1) %18, i16 28, i16 9)
  %19 = addrspacecast ptr %4 to ptr addrspace(1)
  %20 = getelementptr i8, ptr @$str5, i16 6
  %21 = getelementptr i8, ptr %20, i16 -4
  %22 = load i16, ptr %21
  %23 = addrspacecast ptr %20 to ptr addrspace(1)
  store i16 %22, ptr %2, !tbaa !2
  %24 = getelementptr inbounds i8, ptr %2, i16 2
  store i16 %22, ptr %24, !tbaa !2
  %25 = getelementptr inbounds i8, ptr %2, i16 4
  store ptr addrspace(1) %23, ptr %25, !tbaa !2
  %26 = addrspacecast ptr %2 to ptr addrspace(1)
  %27 = load i16, ptr addrspace(1) %26, !tbaa !2
  %28 = getelementptr i8, ptr addrspace(1) %26, i16 2
  %29 = load i16, ptr addrspace(1) %28, !tbaa !2
  %30 = getelementptr i8, ptr addrspace(1) %26, i16 4
  %31 = load ptr addrspace(1), ptr addrspace(1) %30, !tbaa !2
  call cc 1005 addrspace(1) void @Catalog.add(ptr addrspace(1) %19, i16 %27, i16 %29, ptr addrspace(1) %31, i16 2, i16 100)
  %32 = load ptr, ptr %4, !tbaa !2
  store ptr %32, ptr addrspace(1) %0
  store ptr null, ptr %4, !tbaa !2
  %33 = load ptr, ptr %4, !tbaa !2
  %34 = icmp ne ptr %33, null
  br i1 %34, label %b3, label %b2

b2:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %33)
  ret void

b3:
  %35 = getelementptr i8, ptr %33, i16 -4
  %36 = load i16, ptr %35
  store i16 0, ptr %1, !tbaa !2
  br label %b4

b4:
  %37 = load i16, ptr %1, !tbaa !2
  %38 = icmp ult i16 %37, %36
  br i1 %38, label %b6, label %b5

b5:
  br label %b2

b6:
  %39 = mul i16 %37, 6
  %40 = getelementptr inbounds i8, ptr %33, i16 %39
  %41 = load ptr, ptr %40
  call cc 1005 addrspace(1) void @N$BDRP(ptr %41)
  %42 = add i16 %37, 1
  store i16 %42, ptr %1, !tbaa !2
  br label %b4
}

define internal cc 1005 void @find(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(2) readonly noalias %1, ptr addrspace(1) nonnull dereferenceable(2) readonly noalias %2, i16 %3, i16 %4, ptr addrspace(1) noalias readonly nocapture %5) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %6 = alloca [8 x i8]
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca [8 x i8]
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca [8 x i8]
  store i16 %3, ptr %12, !tbaa !2
  %13 = getelementptr inbounds i8, ptr %12, i16 2
  store i16 %4, ptr %13, !tbaa !2
  %14 = getelementptr inbounds i8, ptr %12, i16 4
  store ptr addrspace(1) %5, ptr %14, !tbaa !2
  %15 = addrspacecast ptr %12 to ptr addrspace(1)
  %16 = load ptr, ptr addrspace(1) %1
  %17 = getelementptr i8, ptr %16, i16 -4
  %18 = load i16, ptr %17
  store i16 0, ptr %11, !tbaa !2
  store i16 %18, ptr %10, !tbaa !2
  br label %b2

b2:
  %19 = load i16, ptr %11, !tbaa !2
  %20 = load i16, ptr %10, !tbaa !2
  %21 = icmp ult i16 %19, %20
  br i1 %21, label %b3, label %b5

b3:
  %22 = load ptr, ptr addrspace(1) %1
  %23 = load i16, ptr %11, !tbaa !2
  %24 = getelementptr i8, ptr %22, i16 -4
  %25 = load i16, ptr %24
  %26 = icmp ult i16 %23, %25
  br i1 %26, label %b10, label %b9, !prof !11

b4:
  %27 = load i16, ptr %11, !tbaa !2
  %28 = add nuw i16 %27, 1
  store i16 %28, ptr %11, !tbaa !2
  br label %b2

b5:
  %29 = load ptr, ptr addrspace(1) %2
  %30 = getelementptr i8, ptr %29, i16 -4
  %31 = load i16, ptr %30
  store i16 0, ptr %8, !tbaa !2
  store i16 %31, ptr %7, !tbaa !2
  br label %b12

b6:
  %32 = load ptr, ptr addrspace(1) %1
  %33 = load i16, ptr %11, !tbaa !2
  %34 = getelementptr i8, ptr %32, i16 -4
  %35 = load i16, ptr %34
  %36 = icmp ult i16 %33, %35
  br i1 %36, label %b11, label %b9, !prof !11

b7:
  br label %b8

b8:
  br label %b4

b9:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b10:
  %37 = mul i16 %23, 6
  %38 = getelementptr inbounds i8, ptr %22, i16 %37
  %39 = load ptr, ptr %38
  %40 = getelementptr i8, ptr %39, i16 -4
  %41 = load i16, ptr %40
  %42 = addrspacecast ptr %39 to ptr addrspace(1)
  store i16 %41, ptr %9, !tbaa !2
  %43 = getelementptr inbounds i8, ptr %9, i16 2
  store i16 %41, ptr %43, !tbaa !2
  %44 = getelementptr inbounds i8, ptr %9, i16 4
  store ptr addrspace(1) %42, ptr %44, !tbaa !2
  %45 = addrspacecast ptr %9 to ptr addrspace(1)
  %46 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %45, ptr addrspace(1) %15)
  %47 = icmp eq i8 %46, 0
  br i1 %47, label %b6, label %b7

b11:
  %48 = mul i16 %33, 6
  %49 = getelementptr inbounds i8, ptr %32, i16 %48
  %50 = addrspacecast ptr %49 to ptr addrspace(1)
  store i8 0, ptr addrspace(1) %0
  %51 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr addrspace(1) %50, ptr addrspace(1) %51
  ret void

b12:
  %52 = load i16, ptr %8, !tbaa !2
  %53 = load i16, ptr %7, !tbaa !2
  %54 = icmp ult i16 %52, %53
  br i1 %54, label %b13, label %b15

b13:
  %55 = load ptr, ptr addrspace(1) %2
  %56 = load i16, ptr %8, !tbaa !2
  %57 = getelementptr i8, ptr %55, i16 -4
  %58 = load i16, ptr %57
  %59 = icmp ult i16 %56, %58
  br i1 %59, label %b19, label %b9, !prof !11

b14:
  %60 = load i16, ptr %8, !tbaa !2
  %61 = add nuw i16 %60, 1
  store i16 %61, ptr %8, !tbaa !2
  br label %b12

b15:
  store i8 1, ptr addrspace(1) %0
  ret void

b16:
  %62 = load ptr, ptr addrspace(1) %2
  %63 = load i16, ptr %8, !tbaa !2
  %64 = getelementptr i8, ptr %62, i16 -4
  %65 = load i16, ptr %64
  %66 = icmp ult i16 %63, %65
  br i1 %66, label %b20, label %b9, !prof !11

b17:
  br label %b18

b18:
  br label %b14

b19:
  %67 = mul i16 %56, 6
  %68 = getelementptr inbounds i8, ptr %55, i16 %67
  %69 = load ptr, ptr %68
  %70 = getelementptr i8, ptr %69, i16 -4
  %71 = load i16, ptr %70
  %72 = addrspacecast ptr %69 to ptr addrspace(1)
  store i16 %71, ptr %6, !tbaa !2
  %73 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %71, ptr %73, !tbaa !2
  %74 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %72, ptr %74, !tbaa !2
  %75 = addrspacecast ptr %6 to ptr addrspace(1)
  %76 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %75, ptr addrspace(1) %15)
  %77 = icmp eq i8 %76, 0
  br i1 %77, label %b16, label %b17

b20:
  %78 = mul i16 %63, 6
  %79 = getelementptr inbounds i8, ptr %62, i16 %78
  %80 = addrspacecast ptr %79 to ptr addrspace(1)
  store i8 0, ptr addrspace(1) %0
  %81 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr addrspace(1) %80, ptr addrspace(1) %81
  ret void
}

define internal cc 1005 ptr addrspace(1) @cheaper(ptr addrspace(1) nonnull dereferenceable(6) readonly noalias %0, ptr addrspace(1) nonnull dereferenceable(6) readonly noalias %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca ptr addrspace(1)
  %3 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %4 = load i16, ptr addrspace(1) %3
  %5 = getelementptr i8, ptr addrspace(1) %1, i16 2
  %6 = load i16, ptr addrspace(1) %5
  %7 = icmp ule i16 %4, %6
  br i1 %7, label %b2, label %b3

b2:
  store ptr addrspace(1) %0, ptr %2, !tbaa !2
  br label %b4

b3:
  store ptr addrspace(1) %1, ptr %2, !tbaa !2
  br label %b4

b4:
  %8 = load ptr addrspace(1), ptr %2, !tbaa !2
  ret ptr addrspace(1) %8
}

define internal cc 1005 void @affordable(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(2) readonly noalias %1, i16 %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca [8 x i8]
  %4 = alloca i16
  store i16 0, ptr %4, !tbaa !2
  br label %b2

b2:
  %5 = load i16, ptr %4, !tbaa !2
  %6 = load ptr, ptr addrspace(1) %1
  %7 = getelementptr i8, ptr %6, i16 -4
  %8 = load i16, ptr %7
  %9 = icmp ult i16 %5, %8
  br i1 %9, label %b5, label %b4

b3:
  %10 = load i16, ptr %4, !tbaa !2
  %11 = add i16 %10, 1
  store i16 %11, ptr %4, !tbaa !2
  br label %b2

b4:
  %12 = load ptr, ptr addrspace(1) %1
  %13 = getelementptr i8, ptr %12, i16 -4
  %14 = load i16, ptr %13
  %15 = addrspacecast ptr %12 to ptr addrspace(1)
  %16 = load i16, ptr %4, !tbaa !2
  %17 = icmp ule i16 %16, %14
  br i1 %17, label %b8, label %b6, !prof !11

b5:
  %18 = load ptr, ptr addrspace(1) %1
  %19 = load i16, ptr %4, !tbaa !2
  %20 = getelementptr i8, ptr %18, i16 -4
  %21 = load i16, ptr %20
  %22 = icmp ult i16 %19, %21
  br i1 %22, label %b7, label %b6, !prof !11

b6:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b7:
  %23 = mul i16 %19, 6
  %24 = getelementptr inbounds i8, ptr %18, i16 %23
  %25 = getelementptr i8, ptr %24, i16 2
  %26 = load i16, ptr %25
  %27 = icmp ule i16 %26, %2
  br i1 %27, label %b3, label %b4

b8:
  %28 = icmp ule i16 0, %16
  br i1 %28, label %b9, label %b6, !prof !11

b9:
  store i16 %16, ptr %3, !tbaa !2
  %29 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %16, ptr %29, !tbaa !2
  %30 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %15, ptr %30, !tbaa !2
  %31 = addrspacecast ptr %3 to ptr addrspace(1)
  %32 = load i16, ptr addrspace(1) %31, !tbaa !2
  store i16 %32, ptr addrspace(1) %0
  %33 = getelementptr i8, ptr addrspace(1) %31, i16 2
  %34 = load i16, ptr addrspace(1) %33, !tbaa !2
  %35 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %34, ptr addrspace(1) %35
  %36 = getelementptr i8, ptr addrspace(1) %31, i16 4
  %37 = load ptr addrspace(1), ptr addrspace(1) %36, !tbaa !2
  %38 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr addrspace(1) %37, ptr addrspace(1) %38
  ret void
}

define internal cc 1005 void @initial(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(6) readonly noalias %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca [8 x i8]
  %3 = load ptr, ptr addrspace(1) %1
  %4 = getelementptr i8, ptr %3, i16 -4
  %5 = load i16, ptr %4
  %6 = addrspacecast ptr %3 to ptr addrspace(1)
  %7 = icmp ule i16 1, %5
  br i1 %7, label %b3, label %b2, !prof !11

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  store i16 1, ptr %2, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %2, i16 2
  store i16 1, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %2, i16 4
  store ptr addrspace(1) %6, ptr %9, !tbaa !2
  %10 = addrspacecast ptr %2 to ptr addrspace(1)
  %11 = load i16, ptr addrspace(1) %10, !tbaa !2
  store i16 %11, ptr addrspace(1) %0
  %12 = getelementptr i8, ptr addrspace(1) %10, i16 2
  %13 = load i16, ptr addrspace(1) %12, !tbaa !2
  %14 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %13, ptr addrspace(1) %14
  %15 = getelementptr i8, ptr addrspace(1) %10, i16 4
  %16 = load ptr addrspace(1), ptr addrspace(1) %15, !tbaa !2
  %17 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr addrspace(1) %16, ptr addrspace(1) %17
  ret void
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca i16
  %2 = alloca [8 x i8]
  %3 = alloca i16
  %4 = alloca [8 x i8]
  %5 = alloca [8 x i8]
  %6 = alloca i16
  %7 = alloca [8 x i8]
  %8 = alloca [8 x i8]
  %9 = alloca [6 x i8]
  %10 = alloca [8 x i8]
  %11 = alloca [6 x i8]
  %12 = alloca [12 x i8]
  %13 = alloca [8 x i8]
  %14 = alloca [6 x i8]
  %15 = alloca [2 x i8]
  %16 = alloca [2 x i8]
  %17 = alloca [2 x i8]
  %18 = alloca [2 x i8]
  %19 = addrspacecast ptr %17 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @north(ptr addrspace(1) %19)
  %20 = load ptr, ptr %17, !tbaa !2
  store ptr %20, ptr %18, !tbaa !2
  %21 = addrspacecast ptr %15 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @south(ptr addrspace(1) %21)
  %22 = load ptr, ptr %15, !tbaa !2
  store ptr %22, ptr %16, !tbaa !2
  %23 = addrspacecast ptr %14 to ptr addrspace(1)
  %24 = addrspacecast ptr %18 to ptr addrspace(1)
  %25 = addrspacecast ptr %16 to ptr addrspace(1)
  %26 = getelementptr i8, ptr @$str5, i16 6
  %27 = getelementptr i8, ptr %26, i16 -4
  %28 = load i16, ptr %27
  %29 = addrspacecast ptr %26 to ptr addrspace(1)
  store i16 %28, ptr %13, !tbaa !2
  %30 = getelementptr inbounds i8, ptr %13, i16 2
  store i16 %28, ptr %30, !tbaa !2
  %31 = getelementptr inbounds i8, ptr %13, i16 4
  store ptr addrspace(1) %29, ptr %31, !tbaa !2
  %32 = addrspacecast ptr %13 to ptr addrspace(1)
  %33 = load i16, ptr addrspace(1) %32, !tbaa !2
  %34 = getelementptr i8, ptr addrspace(1) %32, i16 2
  %35 = load i16, ptr addrspace(1) %34, !tbaa !2
  %36 = getelementptr i8, ptr addrspace(1) %32, i16 4
  %37 = load ptr addrspace(1), ptr addrspace(1) %36, !tbaa !2
  call cc 1005 addrspace(1) void @find(ptr addrspace(1) %23, ptr addrspace(1) %24, ptr addrspace(1) %25, i16 %33, i16 %35, ptr addrspace(1) %37)
  %38 = load i8, ptr %14, !tbaa !2, !range !12
  %39 = icmp eq i8 %38, 0
  br i1 %39, label %b4, label %b3

b2:
  %40 = addrspacecast ptr %11 to ptr addrspace(1)
  %41 = addrspacecast ptr %18 to ptr addrspace(1)
  %42 = addrspacecast ptr %16 to ptr addrspace(1)
  %43 = getelementptr i8, ptr @$str3, i16 6
  %44 = getelementptr i8, ptr %43, i16 -4
  %45 = load i16, ptr %44
  %46 = addrspacecast ptr %43 to ptr addrspace(1)
  store i16 %45, ptr %10, !tbaa !2
  %47 = getelementptr inbounds i8, ptr %10, i16 2
  store i16 %45, ptr %47, !tbaa !2
  %48 = getelementptr inbounds i8, ptr %10, i16 4
  store ptr addrspace(1) %46, ptr %48, !tbaa !2
  %49 = addrspacecast ptr %10 to ptr addrspace(1)
  %50 = load i16, ptr addrspace(1) %49, !tbaa !2
  %51 = getelementptr i8, ptr addrspace(1) %49, i16 2
  %52 = load i16, ptr addrspace(1) %51, !tbaa !2
  %53 = getelementptr i8, ptr addrspace(1) %49, i16 4
  %54 = load ptr addrspace(1), ptr addrspace(1) %53, !tbaa !2
  call cc 1005 addrspace(1) void @find(ptr addrspace(1) %40, ptr addrspace(1) %41, ptr addrspace(1) %42, i16 %50, i16 %52, ptr addrspace(1) %54)
  %55 = addrspacecast ptr %9 to ptr addrspace(1)
  %56 = addrspacecast ptr %16 to ptr addrspace(1)
  %57 = addrspacecast ptr %18 to ptr addrspace(1)
  %58 = getelementptr i8, ptr @$str3, i16 6
  %59 = getelementptr i8, ptr %58, i16 -4
  %60 = load i16, ptr %59
  %61 = addrspacecast ptr %58 to ptr addrspace(1)
  store i16 %60, ptr %8, !tbaa !2
  %62 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 %60, ptr %62, !tbaa !2
  %63 = getelementptr inbounds i8, ptr %8, i16 4
  store ptr addrspace(1) %61, ptr %63, !tbaa !2
  %64 = addrspacecast ptr %8 to ptr addrspace(1)
  %65 = load i16, ptr addrspace(1) %64, !tbaa !2
  %66 = getelementptr i8, ptr addrspace(1) %64, i16 2
  %67 = load i16, ptr addrspace(1) %66, !tbaa !2
  %68 = getelementptr i8, ptr addrspace(1) %64, i16 4
  %69 = load ptr addrspace(1), ptr addrspace(1) %68, !tbaa !2
  call cc 1005 addrspace(1) void @find(ptr addrspace(1) %55, ptr addrspace(1) %56, ptr addrspace(1) %57, i16 %65, i16 %67, ptr addrspace(1) %69)
  call void @llvm.memcpy.p0.p0.i16(ptr %12, ptr %11, i16 6, i1 false)
  %70 = getelementptr inbounds i8, ptr %12, i16 6
  call void @llvm.memcpy.p0.p0.i16(ptr %70, ptr %9, i16 6, i1 false)
  %71 = load i8, ptr %12, !tbaa !2, !range !12
  %72 = icmp eq i8 %71, 0
  br i1 %72, label %b8, label %b7

b3:
  %73 = getelementptr i8, ptr @$str8, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %73)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b4:
  %74 = getelementptr inbounds i8, ptr %14, i16 2
  %75 = load ptr addrspace(1), ptr %74, !tbaa !2
  %76 = getelementptr inbounds i8, ptr %14, i16 2
  %77 = load ptr addrspace(1), ptr %76, !tbaa !2
  %78 = load ptr, ptr addrspace(1) %77
  call cc 1005 addrspace(1) void @N$PS(ptr %78)
  %79 = getelementptr i8, ptr @$str6, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %79)
  %80 = getelementptr i8, ptr addrspace(1) %77, i16 4
  %81 = load i16, ptr addrspace(1) %80
  call cc 1005 addrspace(1) void @N$PU2(i16 %81)
  %82 = getelementptr i8, ptr @$str7, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %82)
  %83 = getelementptr i8, ptr addrspace(1) %77, i16 2
  %84 = load i16, ptr addrspace(1) %83
  call cc 1005 addrspace(1) void @N$PU2(i16 %84)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b6:
  %85 = addrspacecast ptr %7 to ptr addrspace(1)
  %86 = addrspacecast ptr %18 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @affordable(ptr addrspace(1) %85, ptr addrspace(1) %86, i16 20)
  %87 = load i16, ptr addrspace(1) %85
  store i16 %87, ptr %6, !tbaa !2
  %88 = addrspacecast ptr %5 to ptr addrspace(1)
  %89 = load i16, ptr addrspace(1) %85, !tbaa !2, !range !9
  %90 = icmp ult i16 0, %89
  br i1 %90, label %b12, label %b11, !prof !11

b7:
  %91 = getelementptr i8, ptr @$str10, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %91)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b6

b8:
  %92 = getelementptr inbounds i8, ptr %12, i16 2
  %93 = load ptr addrspace(1), ptr %92, !tbaa !2
  %94 = getelementptr inbounds i8, ptr %12, i16 6
  %95 = load i8, ptr %94, !tbaa !2, !range !12
  %96 = icmp eq i8 %95, 0
  br i1 %96, label %b9, label %b7

b9:
  %97 = getelementptr inbounds i8, ptr %12, i16 8
  %98 = load ptr addrspace(1), ptr %97, !tbaa !2
  %99 = getelementptr inbounds i8, ptr %12, i16 2
  %100 = load ptr addrspace(1), ptr %99, !tbaa !2
  %101 = getelementptr inbounds i8, ptr %12, i16 8
  %102 = load ptr addrspace(1), ptr %101, !tbaa !2
  %103 = call cc 1005 addrspace(1) ptr addrspace(1) @cheaper(ptr addrspace(1) %100, ptr addrspace(1) %102)
  %104 = getelementptr i8, ptr @$str9, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %104)
  %105 = getelementptr i8, ptr addrspace(1) %103, i16 2
  %106 = load i16, ptr addrspace(1) %105
  call cc 1005 addrspace(1) void @N$PU2(i16 %106)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b6

b11:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b12:
  %107 = getelementptr i8, ptr addrspace(1) %85, i16 4
  %108 = load ptr addrspace(1), ptr addrspace(1) %107, !tbaa !2
  %109 = getelementptr inbounds i8, ptr addrspace(1) %108, i16 0
  call cc 1005 addrspace(1) void @initial(ptr addrspace(1) %88, ptr addrspace(1) %109)
  %110 = load i16, ptr %6, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %110)
  %111 = getelementptr i8, ptr @$str11, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %111)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %88)
  call cc 1005 addrspace(1) void @N$PN()
  %112 = load ptr, ptr %18, !tbaa !2
  %113 = getelementptr i8, ptr %112, i16 -4
  %114 = load i16, ptr %113
  %115 = addrspacecast ptr %112 to ptr addrspace(1)
  store i16 %114, ptr %4, !tbaa !2
  %116 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %114, ptr %116, !tbaa !2
  %117 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %115, ptr %117, !tbaa !2
  %118 = addrspacecast ptr %4 to ptr addrspace(1)
  %119 = load i16, ptr addrspace(1) %118
  store i16 0, ptr %3, !tbaa !2
  br label %b14

b13:
  %120 = addrspacecast ptr %18 to ptr addrspace(1)
  %121 = getelementptr i8, ptr @$str15, i16 6
  %122 = getelementptr i8, ptr %121, i16 -4
  %123 = load i16, ptr %122
  %124 = addrspacecast ptr %121 to ptr addrspace(1)
  store i16 %123, ptr %2, !tbaa !2
  %125 = getelementptr inbounds i8, ptr %2, i16 2
  store i16 %123, ptr %125, !tbaa !2
  %126 = getelementptr inbounds i8, ptr %2, i16 4
  store ptr addrspace(1) %124, ptr %126, !tbaa !2
  %127 = addrspacecast ptr %2 to ptr addrspace(1)
  %128 = load i16, ptr addrspace(1) %127, !tbaa !2
  %129 = getelementptr i8, ptr addrspace(1) %127, i16 2
  %130 = load i16, ptr addrspace(1) %129, !tbaa !2
  %131 = getelementptr i8, ptr addrspace(1) %127, i16 4
  %132 = load ptr addrspace(1), ptr addrspace(1) %131, !tbaa !2
  call cc 1005 addrspace(1) void @Catalog.add(ptr addrspace(1) %120, i16 %128, i16 %130, ptr addrspace(1) %132, i16 1, i16 500)
  %133 = load ptr, ptr %18, !tbaa !2
  %134 = getelementptr i8, ptr %133, i16 -4
  %135 = load i16, ptr %134
  call cc 1005 addrspace(1) void @N$PU2(i16 %135)
  %136 = getelementptr i8, ptr @$str16, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %136)
  call cc 1005 addrspace(1) void @N$PN()
  %137 = load ptr, ptr %16, !tbaa !2
  %138 = icmp ne ptr %137, null
  br i1 %138, label %b23, label %b22

b14:
  %139 = load i16, ptr %3, !tbaa !2
  %140 = icmp ult i16 %139, %119
  br i1 %140, label %b15, label %b17

b15:
  %141 = getelementptr i8, ptr addrspace(1) %118, i16 4
  %142 = load ptr addrspace(1), ptr addrspace(1) %141, !tbaa !2
  %143 = mul i16 %139, 6
  %144 = getelementptr inbounds i8, ptr addrspace(1) %142, i16 %143
  %145 = getelementptr i8, ptr addrspace(1) %144, i16 4
  %146 = load i16, ptr addrspace(1) %145
  %147 = icmp ult i16 %146, 5
  br i1 %147, label %b18, label %b19

b16:
  %148 = load i16, ptr %3, !tbaa !2
  %149 = add i16 %148, 1
  store i16 %149, ptr %3, !tbaa !2
  br label %b14

b17:
  br label %b13

b18:
  %150 = getelementptr i8, ptr @$str12, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %150)
  %151 = load ptr, ptr addrspace(1) %144
  call cc 1005 addrspace(1) void @N$PS(ptr %151)
  %152 = getelementptr i8, ptr @$str13, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %152)
  %153 = getelementptr i8, ptr addrspace(1) %144, i16 4
  %154 = load i16, ptr addrspace(1) %153
  call cc 1005 addrspace(1) void @N$PU2(i16 %154)
  %155 = getelementptr i8, ptr @$str14, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %155)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b21

b19:
  br label %b20

b20:
  br label %b16

b21:
  br label %b20

b22:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %137)
  %156 = load ptr, ptr %18, !tbaa !2
  %157 = icmp ne ptr %156, null
  br i1 %157, label %b28, label %b27

b23:
  %158 = getelementptr i8, ptr %137, i16 -4
  %159 = load i16, ptr %158
  store i16 0, ptr %1, !tbaa !2
  br label %b24

b24:
  %160 = load i16, ptr %1, !tbaa !2
  %161 = icmp ult i16 %160, %159
  br i1 %161, label %b26, label %b25

b25:
  br label %b22

b26:
  %162 = mul i16 %160, 6
  %163 = getelementptr inbounds i8, ptr %137, i16 %162
  %164 = load ptr, ptr %163
  call cc 1005 addrspace(1) void @N$BDRP(ptr %164)
  %165 = add i16 %160, 1
  store i16 %165, ptr %1, !tbaa !2
  br label %b24

b27:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %156)
  ret i16 0

b28:
  %166 = getelementptr i8, ptr %156, i16 -4
  %167 = load i16, ptr %166
  store i16 0, ptr %0, !tbaa !2
  br label %b29

b29:
  %168 = load i16, ptr %0, !tbaa !2
  %169 = icmp ult i16 %168, %167
  br i1 %169, label %b31, label %b30

b30:
  br label %b27

b31:
  %170 = mul i16 %168, 6
  %171 = getelementptr inbounds i8, ptr %156, i16 %170
  %172 = load ptr, ptr %171
  call cc 1005 addrspace(1) void @N$BDRP(ptr %172)
  %173 = add i16 %168, 1
  store i16 %173, ptr %0, !tbaa !2
  br label %b29
}

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

!0 = !{!"llrm hir"}
!1 = !{!"place", !5, i64 0}
!2 = !{!1, !1, i64 0}
!3 = !{!"allocation", !5, i64 0}
!4 = !{!3, !3, i64 0}
!5 = !{!"referent", !0, i64 0}
!6 = !{!5, !5, i64 0}
!7 = !{!"absolute", !0, i64 0}
!8 = !{!7, !7, i64 0}
!9 = !{i16 0, i16 10923}
!10 = !{!"branch_weights", i32 1, i32 1048575}
!11 = !{!"branch_weights", i32 1048575, i32 1}
!12 = !{i8 0, i8 2}
