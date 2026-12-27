target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [15 x i8] c"\08\00\08\00\08\00 is busy\00"
@$str2 = internal constant [12 x i8] c"\08\00\05\00\05\00open \00"
@$str3 = internal constant [13 x i8] c"\08\00\06\00\06\00close \00"
@$str4 = internal constant [12 x i8] c"\08\00\05\00\05\00link \00"
@$str5 = internal constant [8 x i8] c"\08\00\01\00\01\00-\00"
@$str6 = internal constant [12 x i8] c"\08\00\05\00\05\00 down\00"
@$str7 = internal constant [10 x i8] c"\08\00\03\00\03\00log\00"
@$str8 = internal constant [11 x i8] c"\08\00\04\00\04\00stop\00"
@$str9 = internal constant [12 x i8] c"\08\00\05\00\05\00 saw \00"
@$str10 = internal constant [15 x i8] c"\08\00\08\00\08\00visited \00"
@$str11 = internal constant [19 x i8] c"\08\00\0C\00\0C\00visit failed\00"
@$str12 = internal constant [8 x i8] c"\08\00\01\00\01\00a\00"
@$str13 = internal constant [8 x i8] c"\08\00\01\00\01\00b\00"
@$str14 = internal constant [11 x i8] c"\08\00\04\00\04\00 to \00"
@$str15 = internal constant [14 x i8] c"\08\00\07\00\07\00no link\00"
@$str16 = internal constant [9 x i8] c"\08\00\02\00\02\00--\00"
@$str17 = internal constant [8 x i8] c"\08\00\01\00\01\00c\00"
@$str18 = internal constant [8 x i8] c"\08\00\01\00\01\00d\00"
@$str19 = internal constant [13 x i8] c"\08\00\06\00\06\00linked\00"
@$str20 = internal constant [8 x i8] c"\08\00\01\00\01\00e\00"
@$str21 = internal constant [12 x i8] c"\08\00\05\00\05\00kept \00"
@$str22 = internal constant [13 x i8] c"\08\00\06\00\06\00closed\00"
@$str23 = internal constant [8 x i8] c"\08\00\01\00\01\00f\00"
@$str24 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str25 = internal constant [8 x i8] c"\08\00\01\00\01\00p\00"
@$str26 = internal constant [8 x i8] c"\08\00\01\00\01\00q\00"
@$str27 = internal constant [8 x i8] c"\08\00\01\00\01\00r\00"
@$str28 = internal constant [8 x i8] c"\08\00\01\00\01\00z\00"

define internal cc 1005 void @Channel.open(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3, i8 %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca [8 x i8]
  store i16 %1, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %2, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %3, ptr %7, !tbaa !2
  %8 = addrspacecast ptr %5 to ptr addrspace(1)
  %9 = icmp ne i8 %4, 0
  br i1 %9, label %b3, label %b2

b2:
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %8)
  %10 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %10)
  call cc 1005 addrspace(1) void @N$PN()
  %11 = getelementptr i8, ptr addrspace(1) %0, i16 3
  store i8 0, ptr addrspace(1) %11
  store i16 1, ptr addrspace(1) %0
  %12 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i8 0, ptr addrspace(1) %12
  ret void

b3:
  br label %b4

b4:
  %13 = getelementptr i8, ptr @$str2, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %13)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %8)
  call cc 1005 addrspace(1) void @N$PN()
  %14 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %8)
  store i16 0, ptr addrspace(1) %0
  %15 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %14, ptr addrspace(1) %15
  ret void
}

define internal cc 1005 void @Channel.drop(ptr addrspace(1) nonnull dereferenceable(2) noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = getelementptr i8, ptr @$str3, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %1)
  %2 = load ptr, ptr addrspace(1) %0
  call cc 1005 addrspace(1) void @N$PS(ptr %2)
  call cc 1005 addrspace(1) void @N$PN()
  ret void
}

define internal cc 1005 void @Link.drop(ptr addrspace(1) nonnull dereferenceable(4) noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = getelementptr i8, ptr @$str4, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %1)
  %2 = load ptr, ptr addrspace(1) %0
  call cc 1005 addrspace(1) void @N$PS(ptr %2)
  %3 = getelementptr i8, ptr @$str5, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %3)
  %4 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %5 = load ptr, ptr addrspace(1) %4
  call cc 1005 addrspace(1) void @N$PS(ptr %5)
  %6 = getelementptr i8, ptr @$str6, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %6)
  call cc 1005 addrspace(1) void @N$PN()
  ret void
}

define internal cc 1005 void @connect(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3, i16 %4, i16 %5, ptr addrspace(1) noalias readonly nocapture %6, i8 %7) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %8 = alloca i8
  %9 = alloca [4 x i8]
  %10 = alloca [2 x i8]
  %11 = alloca i8
  %12 = alloca [4 x i8]
  %13 = alloca [2 x i8]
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
  %22 = addrspacecast ptr %12 to ptr addrspace(1)
  %23 = load i16, ptr addrspace(1) %18, !tbaa !2
  %24 = getelementptr i8, ptr addrspace(1) %18, i16 2
  %25 = load i16, ptr addrspace(1) %24, !tbaa !2
  %26 = getelementptr i8, ptr addrspace(1) %18, i16 4
  %27 = load ptr addrspace(1), ptr addrspace(1) %26, !tbaa !2
  call cc 1005 addrspace(1) void @Channel.open(ptr addrspace(1) %22, i16 %23, i16 %25, ptr addrspace(1) %27, i8 1)
  %28 = load i8, ptr %12, !tbaa !2, !range !23
  %29 = icmp eq i8 %28, 1
  br i1 %29, label %b2, label %b3

b2:
  %30 = getelementptr inbounds i8, ptr %12, i16 2
  %31 = load i8, ptr %30, !tbaa !2
  store i8 1, ptr addrspace(1) %0
  %32 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i8 %31, ptr addrspace(1) %32
  ret void

b3:
  %33 = getelementptr inbounds i8, ptr %12, i16 2
  %34 = load ptr, ptr %33, !tbaa !2
  store ptr %34, ptr %13, !tbaa !2
  store i8 1, ptr %11, !tbaa !2
  %35 = addrspacecast ptr %9 to ptr addrspace(1)
  %36 = load i16, ptr addrspace(1) %21, !tbaa !2
  %37 = getelementptr i8, ptr addrspace(1) %21, i16 2
  %38 = load i16, ptr addrspace(1) %37, !tbaa !2
  %39 = getelementptr i8, ptr addrspace(1) %21, i16 4
  %40 = load ptr addrspace(1), ptr addrspace(1) %39, !tbaa !2
  call cc 1005 addrspace(1) void @Channel.open(ptr addrspace(1) %35, i16 %36, i16 %38, ptr addrspace(1) %40, i8 %7)
  %41 = load i8, ptr %9, !tbaa !2, !range !23
  %42 = icmp eq i8 %41, 1
  br i1 %42, label %b4, label %b5

b4:
  %43 = getelementptr inbounds i8, ptr %9, i16 2
  %44 = load i8, ptr %43, !tbaa !2
  store i8 1, ptr addrspace(1) %0
  %45 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i8 %44, ptr addrspace(1) %45
  %46 = load i8, ptr %11, !tbaa !2, !range !9
  %47 = icmp ne i8 %46, 0
  br i1 %47, label %b7, label %b6

b5:
  %48 = getelementptr inbounds i8, ptr %9, i16 2
  %49 = load ptr, ptr %48, !tbaa !2
  store ptr %49, ptr %10, !tbaa !2
  store i8 1, ptr %8, !tbaa !2
  %50 = load ptr, ptr %13, !tbaa !2
  store i8 0, ptr %11, !tbaa !2
  %51 = load ptr, ptr %10, !tbaa !2
  store i8 0, ptr %8, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  %52 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %50, ptr addrspace(1) %52
  store ptr null, ptr %13, !tbaa !2
  %53 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr %51, ptr addrspace(1) %53
  store ptr null, ptr %10, !tbaa !2
  %54 = load i8, ptr %8, !tbaa !2, !range !10
  %55 = icmp ne i8 %54, 0
  br i1 %55, label %b9, label %b8

b6:
  ret void

b7:
  %56 = addrspacecast ptr %13 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %56)
  %57 = load ptr, ptr %13, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %57)
  br label %b6

b8:
  %58 = load i8, ptr %11, !tbaa !2, !range !11
  %59 = icmp ne i8 %58, 0
  br i1 %59, label %b11, label %b10

b9:
  %60 = addrspacecast ptr %10 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %60)
  %61 = load ptr, ptr %10, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %61)
  br label %b8

b10:
  ret void

b11:
  %62 = addrspacecast ptr %13 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %62)
  %63 = load ptr, ptr %13, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %63)
  br label %b10
}

define internal cc 1005 void @pass_on(ptr addrspace(1) %0, ptr addrspace(1) noalias %1, i8 %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca i8
  store i8 1, ptr %3, !tbaa !2
  %4 = icmp ne i8 %2, 0
  br i1 %4, label %b2, label %b3

b2:
  %5 = load ptr, ptr addrspace(1) %1
  store i8 0, ptr %3, !tbaa !2
  store i16 0, ptr addrspace(1) %0
  %6 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %5, ptr addrspace(1) %6
  store ptr null, ptr addrspace(1) %1
  %7 = load i8, ptr %3, !tbaa !2, !range !12
  %8 = icmp ne i8 %7, 0
  br i1 %8, label %b6, label %b5

b3:
  br label %b4

b4:
  store i32 1, ptr addrspace(1) %0
  %9 = load i8, ptr %3, !tbaa !2, !range !13
  %10 = icmp ne i8 %9, 0
  br i1 %10, label %b8, label %b7

b5:
  ret void

b6:
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %1)
  %11 = load ptr, ptr addrspace(1) %1
  call cc 1005 addrspace(1) void @N$BDRP(ptr %11)
  br label %b5

b7:
  ret void

b8:
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %1)
  %12 = load ptr, ptr addrspace(1) %1
  call cc 1005 addrspace(1) void @N$BDRP(ptr %12)
  br label %b7
}

define internal cc 1005 i32 @visit(ptr addrspace(1) nocapture %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca [8 x i8]
  %5 = alloca [8 x i8]
  %6 = alloca i8
  %7 = alloca [8 x i8]
  %8 = alloca [8 x i8]
  %9 = alloca [4 x i8]
  %10 = alloca [2 x i8]
  %11 = alloca i16
  %12 = alloca i8
  %13 = alloca [8 x i8]
  %14 = alloca [4 x i8]
  %15 = alloca [2 x i8]
  %16 = alloca i16
  %17 = alloca [8 x i8]
  %18 = alloca [4 x i8]
  store i16 %1, ptr %17, !tbaa !2
  %19 = getelementptr inbounds i8, ptr %17, i16 2
  store i16 %2, ptr %19, !tbaa !2
  %20 = getelementptr inbounds i8, ptr %17, i16 4
  store ptr addrspace(1) %3, ptr %20, !tbaa !2
  %21 = addrspacecast ptr %17 to ptr addrspace(1)
  store i16 0, ptr %16, !tbaa !2
  %22 = addrspacecast ptr %14 to ptr addrspace(1)
  %23 = getelementptr i8, ptr @$str7, i16 6
  %24 = getelementptr i8, ptr %23, i16 -4
  %25 = load i16, ptr %24
  %26 = addrspacecast ptr %23 to ptr addrspace(1)
  store i16 %25, ptr %13, !tbaa !2
  %27 = getelementptr inbounds i8, ptr %13, i16 2
  store i16 %25, ptr %27, !tbaa !2
  %28 = getelementptr inbounds i8, ptr %13, i16 4
  store ptr addrspace(1) %26, ptr %28, !tbaa !2
  %29 = addrspacecast ptr %13 to ptr addrspace(1)
  %30 = load i16, ptr addrspace(1) %29, !tbaa !2
  %31 = getelementptr i8, ptr addrspace(1) %29, i16 2
  %32 = load i16, ptr addrspace(1) %31, !tbaa !2
  %33 = getelementptr i8, ptr addrspace(1) %29, i16 4
  %34 = load ptr addrspace(1), ptr addrspace(1) %33, !tbaa !2
  call cc 1005 addrspace(1) void @Channel.open(ptr addrspace(1) %22, i16 %30, i16 %32, ptr addrspace(1) %34, i8 1)
  %35 = load i8, ptr %14, !tbaa !2, !range !24
  %36 = icmp eq i8 %35, 1
  br i1 %36, label %b2, label %b3

b2:
  %37 = getelementptr inbounds i8, ptr %14, i16 2
  %38 = load i8, ptr %37, !tbaa !2
  store i8 1, ptr %18, !tbaa !2
  %39 = getelementptr inbounds i8, ptr %18, i16 2
  store i8 %38, ptr %39, !tbaa !2
  %40 = addrspacecast ptr %18 to ptr addrspace(1)
  %41 = load i32, ptr addrspace(1) %40, !tbaa !2
  ret i32 %41

b3:
  %42 = getelementptr inbounds i8, ptr %14, i16 2
  %43 = load ptr, ptr %42, !tbaa !2
  store ptr %43, ptr %15, !tbaa !2
  store i8 1, ptr %12, !tbaa !2
  %44 = load ptr, ptr addrspace(1) %0
  %45 = getelementptr i8, ptr %44, i16 -4
  %46 = load i16, ptr %45
  store i16 0, ptr %11, !tbaa !2
  br label %b4

b4:
  %47 = load i16, ptr %11, !tbaa !2
  %48 = icmp ult i16 %47, %46
  br i1 %48, label %b5, label %b7

b5:
  %49 = mul i16 %47, 2
  %50 = getelementptr inbounds i8, ptr %44, i16 %49
  %51 = load ptr, ptr %50
  %52 = getelementptr i8, ptr %51, i16 -4
  %53 = load i16, ptr %52
  %54 = icmp eq i16 %53, 0
  br i1 %54, label %b8, label %b9

b6:
  %55 = load i16, ptr %11, !tbaa !2
  %56 = add i16 %55, 1
  store i16 %56, ptr %11, !tbaa !2
  br label %b4

b7:
  %57 = load ptr, ptr %15, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr %57)
  %58 = getelementptr i8, ptr @$str9, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %58)
  %59 = load i16, ptr %16, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %59)
  call cc 1005 addrspace(1) void @N$PN()
  %60 = load i8, ptr %12, !tbaa !2, !range !14
  %61 = icmp ne i8 %60, 0
  br i1 %61, label %b23, label %b22

b8:
  br label %b6

b9:
  br label %b10

b10:
  %62 = addrspacecast ptr %9 to ptr addrspace(1)
  %63 = load ptr, ptr %50
  %64 = getelementptr i8, ptr %63, i16 -4
  %65 = load i16, ptr %64
  %66 = addrspacecast ptr %63 to ptr addrspace(1)
  store i16 %65, ptr %8, !tbaa !2
  %67 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 %65, ptr %67, !tbaa !2
  %68 = getelementptr inbounds i8, ptr %8, i16 4
  store ptr addrspace(1) %66, ptr %68, !tbaa !2
  %69 = addrspacecast ptr %8 to ptr addrspace(1)
  %70 = load i16, ptr addrspace(1) %69, !tbaa !2
  %71 = getelementptr i8, ptr addrspace(1) %69, i16 2
  %72 = load i16, ptr addrspace(1) %71, !tbaa !2
  %73 = getelementptr i8, ptr addrspace(1) %69, i16 4
  %74 = load ptr addrspace(1), ptr addrspace(1) %73, !tbaa !2
  %75 = load ptr, ptr %50
  %76 = getelementptr i8, ptr %75, i16 -4
  %77 = load i16, ptr %76
  %78 = addrspacecast ptr %75 to ptr addrspace(1)
  store i16 %77, ptr %7, !tbaa !2
  %79 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %77, ptr %79, !tbaa !2
  %80 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %78, ptr %80, !tbaa !2
  %81 = addrspacecast ptr %7 to ptr addrspace(1)
  %82 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %81, ptr addrspace(1) %21)
  %83 = icmp ne i8 %82, 0
  %84 = zext i1 %83 to i8
  call cc 1005 addrspace(1) void @Channel.open(ptr addrspace(1) %62, i16 %70, i16 %72, ptr addrspace(1) %74, i8 %84)
  %85 = load i8, ptr %9, !tbaa !2, !range !24
  %86 = icmp eq i8 %85, 1
  br i1 %86, label %b11, label %b12

b11:
  %87 = getelementptr inbounds i8, ptr %9, i16 2
  %88 = load i8, ptr %87, !tbaa !2
  store i8 1, ptr %18, !tbaa !2
  %89 = getelementptr inbounds i8, ptr %18, i16 2
  store i8 %88, ptr %89, !tbaa !2
  %90 = load i8, ptr %12, !tbaa !2, !range !15
  %91 = icmp ne i8 %90, 0
  br i1 %91, label %b14, label %b13

b12:
  %92 = getelementptr inbounds i8, ptr %9, i16 2
  %93 = load ptr, ptr %92, !tbaa !2
  store ptr %93, ptr %10, !tbaa !2
  store i8 1, ptr %6, !tbaa !2
  %94 = load ptr, ptr %10, !tbaa !2
  %95 = getelementptr i8, ptr @$str8, i16 6
  %96 = getelementptr i8, ptr %94, i16 -4
  %97 = load i16, ptr %96
  %98 = addrspacecast ptr %94 to ptr addrspace(1)
  store i16 %97, ptr %5, !tbaa !2
  %99 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %97, ptr %99, !tbaa !2
  %100 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %98, ptr %100, !tbaa !2
  %101 = addrspacecast ptr %5 to ptr addrspace(1)
  %102 = getelementptr i8, ptr %95, i16 -4
  %103 = load i16, ptr %102
  %104 = addrspacecast ptr %95 to ptr addrspace(1)
  store i16 %103, ptr %4, !tbaa !2
  %105 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %103, ptr %105, !tbaa !2
  %106 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %104, ptr %106, !tbaa !2
  %107 = addrspacecast ptr %4 to ptr addrspace(1)
  %108 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %101, ptr addrspace(1) %107)
  %109 = icmp eq i8 %108, 0
  br i1 %109, label %b15, label %b16

b13:
  %110 = addrspacecast ptr %18 to ptr addrspace(1)
  %111 = load i32, ptr addrspace(1) %110, !tbaa !2
  ret i32 %111

b14:
  %112 = addrspacecast ptr %15 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %112)
  %113 = load ptr, ptr %15, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %113)
  br label %b13

b15:
  %114 = load i8, ptr %6, !tbaa !2, !range !16
  %115 = icmp ne i8 %114, 0
  br i1 %115, label %b19, label %b18

b16:
  br label %b17

b17:
  %116 = load i16, ptr %16, !tbaa !2
  %117 = add i16 %116, 1
  store i16 %117, ptr %16, !tbaa !2
  %118 = load i8, ptr %6, !tbaa !2, !range !17
  %119 = icmp ne i8 %118, 0
  br i1 %119, label %b21, label %b20

b18:
  br label %b7

b19:
  %120 = addrspacecast ptr %10 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %120)
  %121 = load ptr, ptr %10, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %121)
  br label %b18

b20:
  br label %b6

b21:
  %122 = addrspacecast ptr %10 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %122)
  %123 = load ptr, ptr %10, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %123)
  br label %b20

b22:
  %124 = load i16, ptr %16, !tbaa !2
  store i16 0, ptr %18, !tbaa !2
  %125 = getelementptr inbounds i8, ptr %18, i16 2
  store i16 %124, ptr %125, !tbaa !2
  %126 = addrspacecast ptr %18 to ptr addrspace(1)
  %127 = load i32, ptr addrspace(1) %126, !tbaa !2
  ret i32 %127

b23:
  %128 = addrspacecast ptr %15 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %128)
  %129 = load ptr, ptr %15, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %129)
  br label %b22
}

define internal cc 1005 void @show(ptr addrspace(1) noalias %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = load i8, ptr addrspace(1) %0, !range !25
  %2 = icmp eq i8 %1, 0
  br i1 %2, label %b4, label %b3

b2:
  ret void

b3:
  %3 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %4 = load i8, ptr addrspace(1) %3
  %5 = getelementptr i8, ptr @$str11, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %5)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b4:
  %6 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %7 = load i16, ptr addrspace(1) %6
  %8 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %9 = load i16, ptr addrspace(1) %8
  %10 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %11 = getelementptr i8, ptr @$str10, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %11)
  %12 = load i16, ptr addrspace(1) %10
  call cc 1005 addrspace(1) void @N$PU2(i16 %12)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca i16
  %2 = alloca [8 x i8]
  %3 = alloca [4 x i8]
  %4 = alloca [4 x i8]
  %5 = alloca ptr
  %6 = alloca [8 x i8]
  %7 = alloca [4 x i8]
  %8 = alloca [4 x i8]
  %9 = alloca ptr
  %10 = alloca i8
  %11 = alloca [2 x i8]
  %12 = alloca [2 x i8]
  %13 = alloca [4 x i8]
  %14 = alloca i8
  %15 = alloca [2 x i8]
  %16 = alloca [2 x i8]
  %17 = alloca [4 x i8]
  %18 = alloca [8 x i8]
  %19 = alloca [8 x i8]
  %20 = alloca [6 x i8]
  %21 = alloca i8
  %22 = alloca [4 x i8]
  %23 = alloca [8 x i8]
  %24 = alloca [8 x i8]
  %25 = alloca [6 x i8]
  %26 = addrspacecast ptr %25 to ptr addrspace(1)
  %27 = getelementptr i8, ptr @$str12, i16 6
  %28 = getelementptr i8, ptr %27, i16 -4
  %29 = load i16, ptr %28
  %30 = addrspacecast ptr %27 to ptr addrspace(1)
  store i16 %29, ptr %24, !tbaa !2
  %31 = getelementptr inbounds i8, ptr %24, i16 2
  store i16 %29, ptr %31, !tbaa !2
  %32 = getelementptr inbounds i8, ptr %24, i16 4
  store ptr addrspace(1) %30, ptr %32, !tbaa !2
  %33 = addrspacecast ptr %24 to ptr addrspace(1)
  %34 = load i16, ptr addrspace(1) %33, !tbaa !2
  %35 = getelementptr i8, ptr addrspace(1) %33, i16 2
  %36 = load i16, ptr addrspace(1) %35, !tbaa !2
  %37 = getelementptr i8, ptr addrspace(1) %33, i16 4
  %38 = load ptr addrspace(1), ptr addrspace(1) %37, !tbaa !2
  %39 = getelementptr i8, ptr @$str13, i16 6
  %40 = getelementptr i8, ptr %39, i16 -4
  %41 = load i16, ptr %40
  %42 = addrspacecast ptr %39 to ptr addrspace(1)
  store i16 %41, ptr %23, !tbaa !2
  %43 = getelementptr inbounds i8, ptr %23, i16 2
  store i16 %41, ptr %43, !tbaa !2
  %44 = getelementptr inbounds i8, ptr %23, i16 4
  store ptr addrspace(1) %42, ptr %44, !tbaa !2
  %45 = addrspacecast ptr %23 to ptr addrspace(1)
  %46 = load i16, ptr addrspace(1) %45, !tbaa !2
  %47 = getelementptr i8, ptr addrspace(1) %45, i16 2
  %48 = load i16, ptr addrspace(1) %47, !tbaa !2
  %49 = getelementptr i8, ptr addrspace(1) %45, i16 4
  %50 = load ptr addrspace(1), ptr addrspace(1) %49, !tbaa !2
  call cc 1005 addrspace(1) void @connect(ptr addrspace(1) %26, i16 %34, i16 %36, ptr addrspace(1) %38, i16 %46, i16 %48, ptr addrspace(1) %50, i8 1)
  %51 = load i8, ptr %25, !tbaa !2, !range !26
  %52 = icmp eq i8 %51, 0
  br i1 %52, label %b4, label %b3

b2:
  %53 = getelementptr i8, ptr @$str16, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %53)
  call cc 1005 addrspace(1) void @N$PN()
  %54 = addrspacecast ptr %20 to ptr addrspace(1)
  %55 = getelementptr i8, ptr @$str17, i16 6
  %56 = getelementptr i8, ptr %55, i16 -4
  %57 = load i16, ptr %56
  %58 = addrspacecast ptr %55 to ptr addrspace(1)
  store i16 %57, ptr %19, !tbaa !2
  %59 = getelementptr inbounds i8, ptr %19, i16 2
  store i16 %57, ptr %59, !tbaa !2
  %60 = getelementptr inbounds i8, ptr %19, i16 4
  store ptr addrspace(1) %58, ptr %60, !tbaa !2
  %61 = addrspacecast ptr %19 to ptr addrspace(1)
  %62 = load i16, ptr addrspace(1) %61, !tbaa !2
  %63 = getelementptr i8, ptr addrspace(1) %61, i16 2
  %64 = load i16, ptr addrspace(1) %63, !tbaa !2
  %65 = getelementptr i8, ptr addrspace(1) %61, i16 4
  %66 = load ptr addrspace(1), ptr addrspace(1) %65, !tbaa !2
  %67 = getelementptr i8, ptr @$str18, i16 6
  %68 = getelementptr i8, ptr %67, i16 -4
  %69 = load i16, ptr %68
  %70 = addrspacecast ptr %67 to ptr addrspace(1)
  store i16 %69, ptr %18, !tbaa !2
  %71 = getelementptr inbounds i8, ptr %18, i16 2
  store i16 %69, ptr %71, !tbaa !2
  %72 = getelementptr inbounds i8, ptr %18, i16 4
  store ptr addrspace(1) %70, ptr %72, !tbaa !2
  %73 = addrspacecast ptr %18 to ptr addrspace(1)
  %74 = load i16, ptr addrspace(1) %73, !tbaa !2
  %75 = getelementptr i8, ptr addrspace(1) %73, i16 2
  %76 = load i16, ptr addrspace(1) %75, !tbaa !2
  %77 = getelementptr i8, ptr addrspace(1) %73, i16 4
  %78 = load ptr addrspace(1), ptr addrspace(1) %77, !tbaa !2
  call cc 1005 addrspace(1) void @connect(ptr addrspace(1) %54, i16 %62, i16 %64, ptr addrspace(1) %66, i16 %74, i16 %76, ptr addrspace(1) %78, i8 0)
  %79 = load i8, ptr %20, !tbaa !2, !range !26
  %80 = icmp eq i8 %79, 0
  br i1 %80, label %b12, label %b11

b3:
  %81 = getelementptr inbounds i8, ptr %25, i16 2
  %82 = load i8, ptr %81, !tbaa !2
  %83 = getelementptr i8, ptr @$str15, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %83)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b4:
  %84 = getelementptr inbounds i8, ptr %25, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %22, ptr %84, i16 4, i1 false)
  store i8 1, ptr %21, !tbaa !2
  %85 = load ptr, ptr %22, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr %85)
  %86 = getelementptr i8, ptr @$str14, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %86)
  %87 = getelementptr inbounds i8, ptr %22, i16 2
  %88 = load ptr, ptr %87, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr %88)
  call cc 1005 addrspace(1) void @N$PN()
  %89 = load i8, ptr %21, !tbaa !2, !range !18
  %90 = icmp ne i8 %89, 0
  br i1 %90, label %b6, label %b5

b5:
  br label %b2

b6:
  %91 = addrspacecast ptr %22 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Link.drop(ptr addrspace(1) %91)
  %92 = getelementptr inbounds i8, ptr %22, i16 2
  %93 = addrspacecast ptr %92 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %93)
  %94 = getelementptr inbounds i8, ptr %22, i16 2
  %95 = load ptr, ptr %94, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %95)
  %96 = addrspacecast ptr %22 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %96)
  %97 = load ptr, ptr %22, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %97)
  br label %b5

b10:
  %98 = getelementptr i8, ptr @$str16, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %98)
  call cc 1005 addrspace(1) void @N$PN()
  %99 = addrspacecast ptr %17 to ptr addrspace(1)
  %100 = getelementptr i8, ptr @$str20, i16 6
  store ptr %100, ptr %16, !tbaa !2
  %101 = addrspacecast ptr %16 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @pass_on(ptr addrspace(1) %99, ptr addrspace(1) %101, i8 1)
  %102 = load i8, ptr %17, !tbaa !2, !range !26
  %103 = icmp eq i8 %102, 0
  br i1 %103, label %b18, label %b17

b11:
  %104 = getelementptr inbounds i8, ptr %20, i16 2
  %105 = load i8, ptr %104, !tbaa !2
  %106 = getelementptr i8, ptr @$str15, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %106)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b10

b12:
  %107 = getelementptr inbounds i8, ptr %20, i16 2
  %108 = addrspacecast ptr %107 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Link.drop(ptr addrspace(1) %108)
  %109 = getelementptr inbounds i8, ptr %20, i16 4
  %110 = addrspacecast ptr %109 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %110)
  %111 = getelementptr inbounds i8, ptr %20, i16 4
  %112 = load ptr, ptr %111, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %112)
  %113 = getelementptr inbounds i8, ptr %20, i16 2
  %114 = addrspacecast ptr %113 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %114)
  %115 = getelementptr inbounds i8, ptr %20, i16 2
  %116 = load ptr, ptr %115, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %116)
  %117 = getelementptr i8, ptr @$str19, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %117)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b10

b16:
  %118 = addrspacecast ptr %13 to ptr addrspace(1)
  %119 = getelementptr i8, ptr @$str23, i16 6
  store ptr %119, ptr %12, !tbaa !2
  %120 = addrspacecast ptr %12 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @pass_on(ptr addrspace(1) %118, ptr addrspace(1) %120, i8 0)
  %121 = load i8, ptr %13, !tbaa !2, !range !26
  %122 = icmp eq i8 %121, 0
  br i1 %122, label %b26, label %b25

b17:
  %123 = getelementptr i8, ptr @$str22, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %123)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b16

b18:
  %124 = getelementptr inbounds i8, ptr %17, i16 2
  %125 = load ptr, ptr %124, !tbaa !2
  store ptr %125, ptr %15, !tbaa !2
  store i8 1, ptr %14, !tbaa !2
  %126 = getelementptr i8, ptr @$str21, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %126)
  %127 = load ptr, ptr %15, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr %127)
  call cc 1005 addrspace(1) void @N$PN()
  %128 = load i8, ptr %14, !tbaa !2, !range !19
  %129 = icmp ne i8 %128, 0
  br i1 %129, label %b20, label %b19

b19:
  br label %b16

b20:
  %130 = addrspacecast ptr %15 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %130)
  %131 = load ptr, ptr %15, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %131)
  br label %b19

b24:
  %132 = getelementptr i8, ptr @$str16, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %132)
  call cc 1005 addrspace(1) void @N$PN()
  %133 = getelementptr i8, ptr @$str24, i16 6
  %134 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %133, i16 5, i16 2)
  %135 = getelementptr inbounds i8, ptr %134, i16 0
  %136 = getelementptr i8, ptr @$str25, i16 6
  store ptr %136, ptr %135
  %137 = getelementptr inbounds i8, ptr %134, i16 2
  %138 = getelementptr i8, ptr @$str24, i16 6
  store ptr %138, ptr %137
  %139 = getelementptr inbounds i8, ptr %134, i16 4
  %140 = getelementptr i8, ptr @$str26, i16 6
  store ptr %140, ptr %139
  %141 = getelementptr inbounds i8, ptr %134, i16 6
  %142 = getelementptr i8, ptr @$str8, i16 6
  store ptr %142, ptr %141
  %143 = getelementptr inbounds i8, ptr %134, i16 8
  %144 = getelementptr i8, ptr @$str27, i16 6
  store ptr %144, ptr %143
  store ptr %134, ptr %9, !tbaa !2
  %145 = addrspacecast ptr %9 to ptr addrspace(1)
  %146 = getelementptr i8, ptr @$str28, i16 6
  %147 = getelementptr i8, ptr %146, i16 -4
  %148 = load i16, ptr %147
  %149 = addrspacecast ptr %146 to ptr addrspace(1)
  store i16 %148, ptr %6, !tbaa !2
  %150 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %148, ptr %150, !tbaa !2
  %151 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %149, ptr %151, !tbaa !2
  %152 = addrspacecast ptr %6 to ptr addrspace(1)
  %153 = load i16, ptr addrspace(1) %152, !tbaa !2
  %154 = getelementptr i8, ptr addrspace(1) %152, i16 2
  %155 = load i16, ptr addrspace(1) %154, !tbaa !2
  %156 = getelementptr i8, ptr addrspace(1) %152, i16 4
  %157 = load ptr addrspace(1), ptr addrspace(1) %156, !tbaa !2
  %158 = call cc 1005 addrspace(1) i32 @visit(ptr addrspace(1) %145, i16 %153, i16 %155, ptr addrspace(1) %157)
  %159 = addrspacecast ptr %7 to ptr addrspace(1)
  store i32 %158, ptr addrspace(1) %159, !tbaa !2
  call void @llvm.memcpy.p0.p0.i16(ptr %8, ptr %7, i16 4, i1 false)
  %160 = addrspacecast ptr %8 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @show(ptr addrspace(1) %160)
  %161 = getelementptr i8, ptr @$str24, i16 6
  %162 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %161, i16 3, i16 2)
  %163 = getelementptr inbounds i8, ptr %162, i16 0
  %164 = getelementptr i8, ptr @$str25, i16 6
  store ptr %164, ptr %163
  %165 = getelementptr inbounds i8, ptr %162, i16 2
  %166 = getelementptr i8, ptr @$str26, i16 6
  store ptr %166, ptr %165
  %167 = getelementptr inbounds i8, ptr %162, i16 4
  %168 = getelementptr i8, ptr @$str27, i16 6
  store ptr %168, ptr %167
  store ptr %162, ptr %5, !tbaa !2
  %169 = addrspacecast ptr %5 to ptr addrspace(1)
  %170 = getelementptr i8, ptr @$str26, i16 6
  %171 = getelementptr i8, ptr %170, i16 -4
  %172 = load i16, ptr %171
  %173 = addrspacecast ptr %170 to ptr addrspace(1)
  store i16 %172, ptr %2, !tbaa !2
  %174 = getelementptr inbounds i8, ptr %2, i16 2
  store i16 %172, ptr %174, !tbaa !2
  %175 = getelementptr inbounds i8, ptr %2, i16 4
  store ptr addrspace(1) %173, ptr %175, !tbaa !2
  %176 = addrspacecast ptr %2 to ptr addrspace(1)
  %177 = load i16, ptr addrspace(1) %176, !tbaa !2
  %178 = getelementptr i8, ptr addrspace(1) %176, i16 2
  %179 = load i16, ptr addrspace(1) %178, !tbaa !2
  %180 = getelementptr i8, ptr addrspace(1) %176, i16 4
  %181 = load ptr addrspace(1), ptr addrspace(1) %180, !tbaa !2
  %182 = call cc 1005 addrspace(1) i32 @visit(ptr addrspace(1) %169, i16 %177, i16 %179, ptr addrspace(1) %181)
  %183 = addrspacecast ptr %3 to ptr addrspace(1)
  store i32 %182, ptr addrspace(1) %183, !tbaa !2
  call void @llvm.memcpy.p0.p0.i16(ptr %4, ptr %3, i16 4, i1 false)
  %184 = addrspacecast ptr %4 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @show(ptr addrspace(1) %184)
  %185 = load ptr, ptr %5, !tbaa !2
  %186 = icmp ne ptr %185, null
  br i1 %186, label %b33, label %b32

b25:
  %187 = getelementptr i8, ptr @$str22, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %187)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b24

b26:
  %188 = getelementptr inbounds i8, ptr %13, i16 2
  %189 = load ptr, ptr %188, !tbaa !2
  store ptr %189, ptr %11, !tbaa !2
  store i8 1, ptr %10, !tbaa !2
  %190 = getelementptr i8, ptr @$str21, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %190)
  %191 = load ptr, ptr %11, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr %191)
  call cc 1005 addrspace(1) void @N$PN()
  %192 = load i8, ptr %10, !tbaa !2, !range !20
  %193 = icmp ne i8 %192, 0
  br i1 %193, label %b28, label %b27

b27:
  br label %b24

b28:
  %194 = addrspacecast ptr %11 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Channel.drop(ptr addrspace(1) %194)
  %195 = load ptr, ptr %11, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %195)
  br label %b27

b32:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %185)
  %196 = load ptr, ptr %9, !tbaa !2
  %197 = icmp ne ptr %196, null
  br i1 %197, label %b38, label %b37

b33:
  %198 = getelementptr i8, ptr %185, i16 -4
  %199 = load i16, ptr %198
  store i16 0, ptr %1, !tbaa !2
  br label %b34

b34:
  %200 = load i16, ptr %1, !tbaa !2
  %201 = icmp ult i16 %200, %199
  br i1 %201, label %b36, label %b35

b35:
  br label %b32

b36:
  %202 = mul i16 %200, 2
  %203 = getelementptr inbounds i8, ptr %185, i16 %202
  %204 = load ptr, ptr %203
  call cc 1005 addrspace(1) void @N$BDRP(ptr %204)
  %205 = add i16 %200, 1
  store i16 %205, ptr %1, !tbaa !2
  br label %b34

b37:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %196)
  ret i16 0

b38:
  %206 = getelementptr i8, ptr %196, i16 -4
  %207 = load i16, ptr %206
  store i16 0, ptr %0, !tbaa !2
  br label %b39

b39:
  %208 = load i16, ptr %0, !tbaa !2
  %209 = icmp ult i16 %208, %207
  br i1 %209, label %b41, label %b40

b40:
  br label %b37

b41:
  %210 = mul i16 %208, 2
  %211 = getelementptr inbounds i8, ptr %196, i16 %210
  %212 = load ptr, ptr %211
  call cc 1005 addrspace(1) void @N$BDRP(ptr %212)
  %213 = add i16 %208, 1
  store i16 %213, ptr %0, !tbaa !2
  br label %b39
}

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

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
!10 = !{i8 0, i8 2}
!11 = !{i8 0, i8 2}
!12 = !{i8 0, i8 2}
!13 = !{i8 0, i8 2}
!14 = !{i8 0, i8 2}
!15 = !{i8 0, i8 2}
!16 = !{i8 0, i8 2}
!17 = !{i8 0, i8 2}
!18 = !{i8 0, i8 2}
!19 = !{i8 0, i8 2}
!20 = !{i8 0, i8 2}
!21 = !{!"branch_weights", i32 1, i32 1048575}
!22 = !{!"branch_weights", i32 1048575, i32 1}
!23 = !{i8 0, i8 2}
!24 = !{i8 0, i8 2}
!25 = !{i8 0, i8 2}
!26 = !{i8 0, i8 2}
