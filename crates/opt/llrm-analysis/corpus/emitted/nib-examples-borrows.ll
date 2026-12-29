target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [13 x i8] c"\08\00\06\00\06\00nobody\00"
@$str2 = internal constant [10 x i8] c"\08\00\03\00\03\00ada\00"
@$str3 = internal constant [10 x i8] c"\08\00\03\00\03\00bob\00"
@$str4 = internal constant [14 x i8] c"\08\00\07\00\07\00leader \00"
@$str5 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str6 = internal constant [9 x i8] c"\08\00\02\00\02\00cy\00"
@$str7 = internal constant [9 x i8] c"\08\00\02\00\02\00di\00"
@$str8 = internal constant [9 x i8] c"\08\00\02\00\02\00ed\00"
@$str9 = internal constant [12 x i8] c"\08\00\05\00\05\00best \00"
@$str10 = internal constant [13 x i8] c"\08\00\06\00\06\00 with \00"
@$str11 = internal constant [14 x i8] c"\08\00\07\00\07\00no team\00"
@$str12 = internal constant [13 x i8] c"\08\00\06\00\06\00first \00"
@$str13 = internal constant [27 x i8] c"\08\00\14\00\14\00move north then east\00"
@$str14 = internal constant [8 x i8] c"\08\00\01\00\01\00[\00"
@$str15 = internal constant [8 x i8] c"\08\00\01\00\01\00]\00"

define internal cc 1005 ptr addrspace(1) @leader(ptr addrspace(1) nonnull dereferenceable(4) readonly noalias %0, ptr addrspace(1) nonnull dereferenceable(4) readonly noalias %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca ptr addrspace(1)
  %3 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %4 = load i16, ptr addrspace(1) %3
  %5 = getelementptr i8, ptr addrspace(1) %1, i16 2
  %6 = load i16, ptr addrspace(1) %5
  %7 = icmp sge i16 %4, %6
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

define internal cc 1005 void @best(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca [8 x i8]
  store i16 %1, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %2, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %3, ptr %9, !tbaa !2
  %10 = addrspacecast ptr %7 to ptr addrspace(1)
  %11 = load i16, ptr addrspace(1) %10
  %12 = icmp eq i16 %11, 0
  br i1 %12, label %b2, label %b3

b2:
  store i8 1, ptr addrspace(1) %0
  ret void

b3:
  br label %b4

b4:
  store i16 0, ptr %6, !tbaa !2
  %13 = load i16, ptr addrspace(1) %10
  store i16 1, ptr %5, !tbaa !2
  store i16 %13, ptr %4, !tbaa !2
  br label %b5

b5:
  %14 = load i16, ptr %5, !tbaa !2
  %15 = load i16, ptr %4, !tbaa !2
  %16 = icmp ult i16 %14, %15
  br i1 %16, label %b6, label %b8

b6:
  %17 = load i16, ptr %5, !tbaa !2
  %18 = load i16, ptr addrspace(1) %10, !tbaa !2, !range !9
  %19 = icmp ult i16 %17, %18
  br i1 %19, label %b13, label %b12, !prof !13

b7:
  %20 = load i16, ptr %5, !tbaa !2
  %21 = add nuw i16 %20, 1
  store i16 %21, ptr %5, !tbaa !2
  br label %b5

b8:
  %22 = load i16, ptr %6, !tbaa !2
  %23 = load i16, ptr addrspace(1) %10, !tbaa !2, !range !11
  %24 = icmp ult i16 %22, %23
  br i1 %24, label %b15, label %b12, !prof !13

b9:
  %25 = load i16, ptr %5, !tbaa !2
  store i16 %25, ptr %6, !tbaa !2
  br label %b11

b10:
  br label %b11

b11:
  br label %b7

b12:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b13:
  %26 = getelementptr i8, ptr addrspace(1) %10, i16 4
  %27 = load ptr addrspace(1), ptr addrspace(1) %26, !tbaa !2
  %28 = mul i16 %17, 4
  %29 = getelementptr inbounds i8, ptr addrspace(1) %27, i16 %28
  %30 = getelementptr i8, ptr addrspace(1) %29, i16 2
  %31 = load i16, ptr addrspace(1) %30
  %32 = load i16, ptr %6, !tbaa !2
  %33 = load i16, ptr addrspace(1) %10, !tbaa !2, !range !10
  %34 = icmp ult i16 %32, %33
  br i1 %34, label %b14, label %b12, !prof !13

b14:
  %35 = getelementptr i8, ptr addrspace(1) %10, i16 4
  %36 = load ptr addrspace(1), ptr addrspace(1) %35, !tbaa !2
  %37 = mul i16 %32, 4
  %38 = getelementptr inbounds i8, ptr addrspace(1) %36, i16 %37
  %39 = getelementptr i8, ptr addrspace(1) %38, i16 2
  %40 = load i16, ptr addrspace(1) %39
  %41 = icmp sgt i16 %31, %40
  br i1 %41, label %b9, label %b10

b15:
  %42 = getelementptr i8, ptr addrspace(1) %10, i16 4
  %43 = load ptr addrspace(1), ptr addrspace(1) %42, !tbaa !2
  %44 = mul i16 %22, 4
  %45 = getelementptr inbounds i8, ptr addrspace(1) %43, i16 %44
  store i8 0, ptr addrspace(1) %0
  %46 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr addrspace(1) %45, ptr addrspace(1) %46
  ret void
}

define internal cc 1005 void @first_name(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca [8 x i8]
  %5 = alloca [8 x i8]
  %6 = alloca [8 x i8]
  store i16 %1, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %2, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %3, ptr %8, !tbaa !2
  %9 = addrspacecast ptr %6 to ptr addrspace(1)
  %10 = getelementptr i8, ptr addrspace(1) %9, i16 4
  %11 = load ptr addrspace(1), ptr addrspace(1) %10, !tbaa !2
  %12 = load i16, ptr addrspace(1) %9, !tbaa !2
  %13 = icmp sge i16 %12, 1
  br i1 %13, label %b4, label %b3

b3:
  %14 = getelementptr i8, ptr @$str1, i16 6
  %15 = getelementptr i8, ptr %14, i16 -4
  %16 = load i16, ptr %15
  %17 = addrspacecast ptr %14 to ptr addrspace(1)
  store i16 %16, ptr %4, !tbaa !2
  %18 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %16, ptr %18, !tbaa !2
  %19 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %17, ptr %19, !tbaa !2
  %20 = addrspacecast ptr %4 to ptr addrspace(1)
  %21 = load i16, ptr addrspace(1) %20, !tbaa !2
  store i16 %21, ptr addrspace(1) %0
  %22 = getelementptr i8, ptr addrspace(1) %20, i16 2
  %23 = load i16, ptr addrspace(1) %22, !tbaa !2
  %24 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %23, ptr addrspace(1) %24
  %25 = getelementptr i8, ptr addrspace(1) %20, i16 4
  %26 = load ptr addrspace(1), ptr addrspace(1) %25, !tbaa !2
  %27 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr addrspace(1) %26, ptr addrspace(1) %27
  ret void

b4:
  %28 = getelementptr inbounds i8, ptr addrspace(1) %11, i16 0
  %29 = getelementptr inbounds i8, ptr addrspace(1) %11, i16 0
  %30 = load ptr, ptr addrspace(1) %29
  %31 = getelementptr i8, ptr %30, i16 -4
  %32 = load i16, ptr %31
  %33 = addrspacecast ptr %30 to ptr addrspace(1)
  store i16 %32, ptr %5, !tbaa !2
  %34 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %32, ptr %34, !tbaa !2
  %35 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %33, ptr %35, !tbaa !2
  %36 = addrspacecast ptr %5 to ptr addrspace(1)
  %37 = load i16, ptr addrspace(1) %36, !tbaa !2
  store i16 %37, ptr addrspace(1) %0
  %38 = getelementptr i8, ptr addrspace(1) %36, i16 2
  %39 = load i16, ptr addrspace(1) %38, !tbaa !2
  %40 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %39, ptr addrspace(1) %40
  %41 = getelementptr i8, ptr addrspace(1) %36, i16 4
  %42 = load ptr addrspace(1), ptr addrspace(1) %41, !tbaa !2
  %43 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr addrspace(1) %42, ptr addrspace(1) %43
  ret void
}

define internal cc 1005 void @word(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly %3, i16 %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca [8 x i8]
  %6 = alloca i16
  %7 = alloca [8 x i8]
  store i16 %1, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %2, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %3, ptr %9, !tbaa !2
  %10 = addrspacecast ptr %7 to ptr addrspace(1)
  store i16 %4, ptr %6, !tbaa !2
  br label %b2

b2:
  %11 = load i16, ptr %6, !tbaa !2
  %12 = load i16, ptr addrspace(1) %10
  %13 = icmp ult i16 %11, %12
  br i1 %13, label %b5, label %b4

b3:
  %14 = load i16, ptr %6, !tbaa !2
  %15 = add i16 %14, 1
  store i16 %15, ptr %6, !tbaa !2
  br label %b2

b4:
  %16 = getelementptr i8, ptr addrspace(1) %10, i16 4
  %17 = load ptr addrspace(1), ptr addrspace(1) %16, !tbaa !2
  %18 = load i16, ptr addrspace(1) %10, !tbaa !2
  %19 = load i16, ptr %6, !tbaa !2
  %20 = icmp ule i16 %19, %18
  br i1 %20, label %b8, label %b6, !prof !13

b5:
  %21 = load i16, ptr %6, !tbaa !2
  %22 = load i16, ptr addrspace(1) %10, !tbaa !2
  %23 = icmp ult i16 %21, %22
  br i1 %23, label %b7, label %b6, !prof !13

b6:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b7:
  %24 = getelementptr i8, ptr addrspace(1) %10, i16 4
  %25 = load ptr addrspace(1), ptr addrspace(1) %24, !tbaa !2
  %26 = getelementptr inbounds i8, ptr addrspace(1) %25, i16 %21
  %27 = load i8, ptr addrspace(1) %26
  %28 = icmp ne i8 %27, 32
  br i1 %28, label %b3, label %b4

b8:
  %29 = icmp ule i16 %4, %19
  br i1 %29, label %b9, label %b6, !prof !13

b9:
  %30 = getelementptr inbounds i8, ptr addrspace(1) %17, i16 %4
  %31 = sub i16 %19, %4
  store i16 %31, ptr %5, !tbaa !2
  %32 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %31, ptr %32, !tbaa !2
  %33 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %30, ptr %33, !tbaa !2
  %34 = addrspacecast ptr %5 to ptr addrspace(1)
  %35 = load i16, ptr addrspace(1) %34, !tbaa !2
  store i16 %35, ptr addrspace(1) %0
  %36 = getelementptr i8, ptr addrspace(1) %34, i16 2
  %37 = load i16, ptr addrspace(1) %36, !tbaa !2
  %38 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %37, ptr addrspace(1) %38
  %39 = getelementptr i8, ptr addrspace(1) %34, i16 4
  %40 = load ptr addrspace(1), ptr addrspace(1) %39, !tbaa !2
  %41 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr addrspace(1) %40, ptr addrspace(1) %41
  ret void
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca [8 x i8]
  %2 = alloca [8 x i8]
  %3 = alloca [8 x i8]
  %4 = alloca [8 x i8]
  %5 = alloca [8 x i8]
  %6 = alloca i16
  %7 = alloca ptr
  %8 = alloca [8 x i8]
  %9 = alloca [8 x i8]
  %10 = alloca [8 x i8]
  %11 = alloca [6 x i8]
  %12 = alloca ptr
  %13 = alloca [8 x i8]
  %14 = alloca [4 x i8]
  %15 = alloca [4 x i8]
  %16 = getelementptr i8, ptr @$str2, i16 6
  store ptr %16, ptr %15, !tbaa !2
  %17 = getelementptr inbounds i8, ptr %15, i16 2
  store i16 31, ptr %17, !tbaa !2
  %18 = getelementptr i8, ptr @$str3, i16 6
  store ptr %18, ptr %14, !tbaa !2
  %19 = getelementptr inbounds i8, ptr %14, i16 2
  store i16 45, ptr %19, !tbaa !2
  %20 = addrspacecast ptr %15 to ptr addrspace(1)
  %21 = addrspacecast ptr %14 to ptr addrspace(1)
  %22 = call cc 1005 addrspace(1) ptr addrspace(1) @leader(ptr addrspace(1) %20, ptr addrspace(1) %21)
  %23 = load ptr, ptr addrspace(1) %22
  %24 = getelementptr i8, ptr %23, i16 -4
  %25 = load i16, ptr %24
  %26 = addrspacecast ptr %23 to ptr addrspace(1)
  store i16 %25, ptr %13, !tbaa !2
  %27 = getelementptr inbounds i8, ptr %13, i16 2
  store i16 %25, ptr %27, !tbaa !2
  %28 = getelementptr inbounds i8, ptr %13, i16 4
  store ptr addrspace(1) %26, ptr %28, !tbaa !2
  %29 = addrspacecast ptr %13 to ptr addrspace(1)
  %30 = getelementptr i8, ptr @$str4, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %30)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %29)
  call cc 1005 addrspace(1) void @N$PN()
  %31 = getelementptr i8, ptr @$str5, i16 6
  %32 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %31, i16 3, i16 4)
  %33 = getelementptr inbounds i8, ptr %32, i16 0
  %34 = getelementptr i8, ptr @$str6, i16 6
  store ptr %34, ptr %33
  %35 = getelementptr i8, ptr %33, i16 2
  store i16 12, ptr %35
  %36 = getelementptr inbounds i8, ptr %32, i16 4
  %37 = getelementptr i8, ptr @$str7, i16 6
  store ptr %37, ptr %36
  %38 = getelementptr i8, ptr %36, i16 2
  store i16 58, ptr %38
  %39 = getelementptr inbounds i8, ptr %32, i16 8
  %40 = getelementptr i8, ptr @$str8, i16 6
  store ptr %40, ptr %39
  %41 = getelementptr i8, ptr %39, i16 2
  store i16 40, ptr %41
  store ptr %32, ptr %12, !tbaa !2
  %42 = addrspacecast ptr %11 to ptr addrspace(1)
  %43 = load ptr, ptr %12, !tbaa !2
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
  call cc 1005 addrspace(1) void @best(ptr addrspace(1) %42, i16 %50, i16 %52, ptr addrspace(1) %54)
  %55 = load i8, ptr %11, !tbaa !2, !range !14
  %56 = icmp eq i8 %55, 0
  br i1 %56, label %b4, label %b3

b2:
  %57 = addrspacecast ptr %9 to ptr addrspace(1)
  %58 = load ptr, ptr %12, !tbaa !2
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
  call cc 1005 addrspace(1) void @first_name(ptr addrspace(1) %57, i16 %65, i16 %67, ptr addrspace(1) %69)
  %70 = getelementptr i8, ptr @$str12, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %70)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %57)
  call cc 1005 addrspace(1) void @N$PN()
  %71 = getelementptr i8, ptr @$str13, i16 6
  store ptr %71, ptr %7, !tbaa !2
  store i16 0, ptr %6, !tbaa !2
  %72 = addrspacecast ptr %5 to ptr addrspace(1)
  %73 = load ptr, ptr %7, !tbaa !2
  %74 = getelementptr i8, ptr %73, i16 -4
  %75 = load i16, ptr %74
  %76 = addrspacecast ptr %73 to ptr addrspace(1)
  store i16 %75, ptr %4, !tbaa !2
  %77 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %75, ptr %77, !tbaa !2
  %78 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %76, ptr %78, !tbaa !2
  %79 = addrspacecast ptr %4 to ptr addrspace(1)
  %80 = load i16, ptr addrspace(1) %79, !tbaa !2
  %81 = getelementptr i8, ptr addrspace(1) %79, i16 2
  %82 = load i16, ptr addrspace(1) %81, !tbaa !2
  %83 = getelementptr i8, ptr addrspace(1) %79, i16 4
  %84 = load ptr addrspace(1), ptr addrspace(1) %83, !tbaa !2
  %85 = load i16, ptr %6, !tbaa !2
  call cc 1005 addrspace(1) void @word(ptr addrspace(1) %72, i16 %80, i16 %82, ptr addrspace(1) %84, i16 %85)
  %86 = addrspacecast ptr %3 to ptr addrspace(1)
  %87 = load i16, ptr addrspace(1) %72, !tbaa !2
  store i16 %87, ptr addrspace(1) %86, !tbaa !2
  %88 = getelementptr i8, ptr addrspace(1) %72, i16 2
  %89 = load i16, ptr addrspace(1) %88, !tbaa !2
  %90 = getelementptr i8, ptr addrspace(1) %86, i16 2
  store i16 %89, ptr addrspace(1) %90, !tbaa !2
  %91 = getelementptr i8, ptr addrspace(1) %72, i16 4
  %92 = load ptr addrspace(1), ptr addrspace(1) %91, !tbaa !2
  %93 = getelementptr i8, ptr addrspace(1) %86, i16 4
  store ptr addrspace(1) %92, ptr addrspace(1) %93, !tbaa !2
  br label %b6

b3:
  %94 = getelementptr i8, ptr @$str11, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %94)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b4:
  %95 = getelementptr inbounds i8, ptr %11, i16 2
  %96 = load ptr addrspace(1), ptr %95, !tbaa !2
  %97 = getelementptr inbounds i8, ptr %11, i16 2
  %98 = load ptr addrspace(1), ptr %97, !tbaa !2
  %99 = getelementptr i8, ptr @$str9, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %99)
  %100 = load ptr, ptr addrspace(1) %98
  call cc 1005 addrspace(1) void @N$PS(ptr %100)
  %101 = getelementptr i8, ptr @$str10, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %101)
  %102 = getelementptr i8, ptr addrspace(1) %98, i16 2
  %103 = load i16, ptr addrspace(1) %102
  call cc 1005 addrspace(1) void @N$PI2(i16 %103)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b6:
  %104 = load i16, ptr addrspace(1) %86
  %105 = icmp ugt i16 %104, 0
  br i1 %105, label %b7, label %b8

b7:
  %106 = getelementptr i8, ptr @$str14, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %106)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %86)
  %107 = getelementptr i8, ptr @$str15, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %107)
  call cc 1005 addrspace(1) void @N$PN()
  %108 = load i16, ptr %6, !tbaa !2
  %109 = load i16, ptr addrspace(1) %86
  %110 = add i16 %109, 1
  %111 = add i16 %108, %110
  store i16 %111, ptr %6, !tbaa !2
  %112 = load i16, ptr %6, !tbaa !2
  %113 = load ptr, ptr %7, !tbaa !2
  %114 = getelementptr i8, ptr %113, i16 -4
  %115 = load i16, ptr %114
  %116 = icmp uge i16 %112, %115
  br i1 %116, label %b9, label %b10

b8:
  %117 = load ptr, ptr %12, !tbaa !2
  %118 = icmp ne ptr %117, null
  br i1 %118, label %b13, label %b12

b9:
  br label %b8

b10:
  br label %b11

b11:
  %119 = addrspacecast ptr %2 to ptr addrspace(1)
  %120 = load ptr, ptr %7, !tbaa !2
  %121 = getelementptr i8, ptr %120, i16 -4
  %122 = load i16, ptr %121
  %123 = addrspacecast ptr %120 to ptr addrspace(1)
  store i16 %122, ptr %1, !tbaa !2
  %124 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 %122, ptr %124, !tbaa !2
  %125 = getelementptr inbounds i8, ptr %1, i16 4
  store ptr addrspace(1) %123, ptr %125, !tbaa !2
  %126 = addrspacecast ptr %1 to ptr addrspace(1)
  %127 = load i16, ptr addrspace(1) %126, !tbaa !2
  %128 = getelementptr i8, ptr addrspace(1) %126, i16 2
  %129 = load i16, ptr addrspace(1) %128, !tbaa !2
  %130 = getelementptr i8, ptr addrspace(1) %126, i16 4
  %131 = load ptr addrspace(1), ptr addrspace(1) %130, !tbaa !2
  %132 = load i16, ptr %6, !tbaa !2
  call cc 1005 addrspace(1) void @word(ptr addrspace(1) %119, i16 %127, i16 %129, ptr addrspace(1) %131, i16 %132)
  %133 = load i16, ptr addrspace(1) %119, !tbaa !2
  store i16 %133, ptr addrspace(1) %86, !tbaa !2
  %134 = getelementptr i8, ptr addrspace(1) %119, i16 2
  %135 = load i16, ptr addrspace(1) %134, !tbaa !2
  %136 = getelementptr i8, ptr addrspace(1) %86, i16 2
  store i16 %135, ptr addrspace(1) %136, !tbaa !2
  %137 = getelementptr i8, ptr addrspace(1) %119, i16 4
  %138 = load ptr addrspace(1), ptr addrspace(1) %137, !tbaa !2
  %139 = getelementptr i8, ptr addrspace(1) %86, i16 4
  store ptr addrspace(1) %138, ptr addrspace(1) %139, !tbaa !2
  br label %b6

b12:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %117)
  %140 = load ptr, ptr %14, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %140)
  %141 = load ptr, ptr %15, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %141)
  ret i16 0

b13:
  %142 = getelementptr i8, ptr %117, i16 -4
  %143 = load i16, ptr %142
  store i16 0, ptr %0, !tbaa !2
  br label %b14

b14:
  %144 = load i16, ptr %0, !tbaa !2
  %145 = icmp ult i16 %144, %143
  br i1 %145, label %b16, label %b15

b15:
  br label %b12

b16:
  %146 = mul i16 %144, 4
  %147 = getelementptr inbounds i8, ptr %117, i16 %146
  %148 = load ptr, ptr %147
  call cc 1005 addrspace(1) void @N$BDRP(ptr %148)
  %149 = add i16 %144, 1
  store i16 %149, ptr %0, !tbaa !2
  br label %b14
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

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
!9 = !{i16 0, i16 16384}
!10 = !{i16 0, i16 16384}
!11 = !{i16 0, i16 16384}
!12 = !{!"branch_weights", i32 1, i32 1048575}
!13 = !{!"branch_weights", i32 1048575, i32 1}
!14 = !{i8 0, i8 2}
