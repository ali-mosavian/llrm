target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [10 x i8] c"\08\00\03\00\03\00end\00"
@$str3 = internal constant [9 x i8] c"\08\00\02\00\02\00: \00"
@$str4 = internal constant [15 x i8] c"\08\00\08\00\08\00 entries\00"
@$str5 = internal constant [9 x i8] c"\08\00\02\00\02\00  \00"
@$str6 = internal constant [10 x i8] c"\08\00\03\00\03\00 = \00"
@$str7 = internal constant [14 x i8] c"\08\00\07\00\07\00: line \00"
@$str8 = internal constant [18 x i8] c"\08\00\0B\00\0B\00 has no '='\00"
@$str9 = internal constant [23 x i8] c"\08\00\10\00\10\00 is not a number\00"
@$str10 = internal constant [21 x i8] c"\08\00\0E\00\0E\00 repeats a key\00"
@$str11 = internal constant [12 x i8] c"\08\00\05\00\05\00video\00"
@$str12 = internal constant [35 x i8] c"\08\00\1C\00\1C\00width=320\0Aheight=200\0Adepth=8\00"
@$str13 = internal constant [12 x i8] c"\08\00\05\00\05\00early\00"
@$str14 = internal constant [22 x i8] c"\08\00\0F\00\0F\00a=1\0Ab=2\0Aend\0Ac=3\00"
@$str15 = internal constant [15 x i8] c"\08\00\08\00\08\00nonumber\00"
@$str16 = internal constant [18 x i8] c"\08\00\0B\00\0B\00a=1\0Ab=2\0Ac=x\00"
@$str17 = internal constant [15 x i8] c"\08\00\08\00\08\00noequals\00"
@$str18 = internal constant [12 x i8] c"\08\00\05\00\05\00a=1\0Ab\00"
@$str19 = internal constant [13 x i8] c"\08\00\06\00\06\00repeat\00"
@$str20 = internal constant [18 x i8] c"\08\00\0B\00\0B\00a=1\0Ab=2\0Aa=3\00"

define internal cc 1005 i32 @number(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca [8 x i8]
  %6 = alloca [4 x i8]
  store i16 %0, ptr %5, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %1, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %2, ptr %8, !tbaa !2
  %9 = addrspacecast ptr %5 to ptr addrspace(1)
  %10 = load i16, ptr addrspace(1) %9
  %11 = icmp eq i16 %10, 0
  br i1 %11, label %b2, label %b3

b2:
  store i32 1, ptr %6, !tbaa !2
  %12 = addrspacecast ptr %6 to ptr addrspace(1)
  %13 = load i32, ptr addrspace(1) %12, !tbaa !2
  ret i32 %13

b3:
  br label %b4

b4:
  store i16 0, ptr %4, !tbaa !2
  %14 = load i16, ptr addrspace(1) %9
  store i16 0, ptr %3, !tbaa !2
  br label %b5

b5:
  %15 = load i16, ptr %3, !tbaa !2
  %16 = icmp ult i16 %15, %14
  br i1 %16, label %b6, label %b8

b6:
  %17 = getelementptr i8, ptr addrspace(1) %9, i16 4
  %18 = load ptr addrspace(1), ptr addrspace(1) %17, !tbaa !2
  %19 = getelementptr inbounds i8, ptr addrspace(1) %18, i16 %15
  %20 = load i8, ptr addrspace(1) %19
  %21 = icmp ult i8 %20, 48
  br i1 %21, label %b9, label %b12

b7:
  %22 = load i16, ptr %3, !tbaa !2
  %23 = add i16 %22, 1
  store i16 %23, ptr %3, !tbaa !2
  br label %b5

b8:
  %24 = load i16, ptr %4, !tbaa !2
  store i16 0, ptr %6, !tbaa !2
  %25 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %24, ptr %25, !tbaa !2
  %26 = addrspacecast ptr %6 to ptr addrspace(1)
  %27 = load i32, ptr addrspace(1) %26, !tbaa !2
  ret i32 %27

b9:
  store i32 1, ptr %6, !tbaa !2
  %28 = addrspacecast ptr %6 to ptr addrspace(1)
  %29 = load i32, ptr addrspace(1) %28, !tbaa !2
  ret i32 %29

b10:
  br label %b11

b11:
  %30 = load i16, ptr %4, !tbaa !2
  %31 = mul i16 %30, 10
  %32 = load i8, ptr addrspace(1) %19
  %33 = zext i8 %32 to i16
  %34 = add i16 %31, %33
  %35 = sub i16 %34, 48
  store i16 %35, ptr %4, !tbaa !2
  br label %b7

b12:
  %36 = load i8, ptr addrspace(1) %19
  %37 = icmp ugt i8 %36, 57
  br i1 %37, label %b9, label %b10
}

define internal cc 1005 i8 @Table.has(ptr addrspace(1) nonnull dereferenceable(4) readonly noalias nocapture %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca [8 x i8]
  %5 = alloca i16
  %6 = alloca [8 x i8]
  %7 = alloca [8 x i8]
  store i16 %1, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %2, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %3, ptr %9, !tbaa !2
  %10 = addrspacecast ptr %7 to ptr addrspace(1)
  %11 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %12 = load ptr, ptr addrspace(1) %11
  %13 = getelementptr i8, ptr %12, i16 -4
  %14 = load i16, ptr %13
  %15 = addrspacecast ptr %12 to ptr addrspace(1)
  store i16 %14, ptr %6, !tbaa !2
  %16 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %14, ptr %16, !tbaa !2
  %17 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %15, ptr %17, !tbaa !2
  %18 = addrspacecast ptr %6 to ptr addrspace(1)
  %19 = load i16, ptr addrspace(1) %18
  store i16 0, ptr %5, !tbaa !2
  br label %b2

b2:
  %20 = load i16, ptr %5, !tbaa !2
  %21 = icmp ult i16 %20, %19
  br i1 %21, label %b3, label %b5

b3:
  %22 = getelementptr i8, ptr addrspace(1) %18, i16 4
  %23 = load ptr addrspace(1), ptr addrspace(1) %22, !tbaa !2
  %24 = mul i16 %20, 4
  %25 = getelementptr inbounds i8, ptr addrspace(1) %23, i16 %24
  %26 = load ptr, ptr addrspace(1) %25
  %27 = getelementptr i8, ptr %26, i16 -4
  %28 = load i16, ptr %27
  %29 = addrspacecast ptr %26 to ptr addrspace(1)
  store i16 %28, ptr %4, !tbaa !2
  %30 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %28, ptr %30, !tbaa !2
  %31 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %29, ptr %31, !tbaa !2
  %32 = addrspacecast ptr %4 to ptr addrspace(1)
  %33 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %32, ptr addrspace(1) %10)
  %34 = icmp eq i8 %33, 0
  br i1 %34, label %b6, label %b7

b4:
  %35 = load i16, ptr %5, !tbaa !2
  %36 = add i16 %35, 1
  store i16 %36, ptr %5, !tbaa !2
  br label %b2

b5:
  ret i8 0

b6:
  ret i8 1

b7:
  br label %b8

b8:
  br label %b4
}

define internal cc 1005 void @parse_line(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3, i16 %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca [8 x i8]
  %6 = alloca i16
  %7 = alloca [8 x i8]
  %8 = alloca [4 x i8]
  %9 = alloca i16
  %10 = alloca i16
  %11 = alloca [8 x i8]
  store i16 %1, ptr %11, !tbaa !2
  %12 = getelementptr inbounds i8, ptr %11, i16 2
  store i16 %2, ptr %12, !tbaa !2
  %13 = getelementptr inbounds i8, ptr %11, i16 4
  store ptr addrspace(1) %3, ptr %13, !tbaa !2
  %14 = addrspacecast ptr %11 to ptr addrspace(1)
  %15 = load i16, ptr addrspace(1) %14
  store i16 0, ptr %10, !tbaa !2
  store i16 %15, ptr %9, !tbaa !2
  br label %b2

b2:
  %16 = load i16, ptr %10, !tbaa !2
  %17 = load i16, ptr %9, !tbaa !2
  %18 = icmp ult i16 %16, %17
  br i1 %18, label %b3, label %b5

b3:
  %19 = load i16, ptr %10, !tbaa !2
  %20 = load i16, ptr addrspace(1) %14, !tbaa !2
  %21 = icmp ult i16 %19, %20
  br i1 %21, label %b10, label %b9, !prof !10

b4:
  %22 = load i16, ptr %10, !tbaa !2
  %23 = add nuw i16 %22, 1
  store i16 %23, ptr %10, !tbaa !2
  br label %b2

b5:
  store i8 1, ptr addrspace(1) %0
  %24 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 0, ptr addrspace(1) %24
  %25 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store i16 %4, ptr addrspace(1) %25
  ret void

b6:
  %26 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %27 = load ptr addrspace(1), ptr addrspace(1) %26, !tbaa !2
  %28 = load i16, ptr addrspace(1) %14, !tbaa !2
  %29 = load i16, ptr %10, !tbaa !2
  %30 = add i16 %29, 1
  %31 = load i16, ptr addrspace(1) %14
  %32 = icmp ule i16 %31, %28
  br i1 %32, label %b11, label %b9, !prof !10

b7:
  br label %b8

b8:
  br label %b4

b9:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b10:
  %33 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %34 = load ptr addrspace(1), ptr addrspace(1) %33, !tbaa !2
  %35 = getelementptr inbounds i8, ptr addrspace(1) %34, i16 %19
  %36 = load i8, ptr addrspace(1) %35
  %37 = icmp eq i8 %36, 61
  br i1 %37, label %b6, label %b7

b11:
  %38 = icmp ule i16 %30, %31
  br i1 %38, label %b12, label %b9, !prof !10

b12:
  %39 = getelementptr inbounds i8, ptr addrspace(1) %27, i16 %30
  %40 = sub i16 %31, %30
  store i16 %40, ptr %7, !tbaa !2
  %41 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %40, ptr %41, !tbaa !2
  %42 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %39, ptr %42, !tbaa !2
  %43 = addrspacecast ptr %7 to ptr addrspace(1)
  %44 = load i16, ptr addrspace(1) %43, !tbaa !2
  %45 = getelementptr i8, ptr addrspace(1) %43, i16 2
  %46 = load i16, ptr addrspace(1) %45, !tbaa !2
  %47 = getelementptr i8, ptr addrspace(1) %43, i16 4
  %48 = load ptr addrspace(1), ptr addrspace(1) %47, !tbaa !2
  %49 = call cc 1005 addrspace(1) i32 @number(i16 %44, i16 %46, ptr addrspace(1) %48)
  %50 = addrspacecast ptr %8 to ptr addrspace(1)
  store i32 %49, ptr addrspace(1) %50, !tbaa !2
  %51 = load i8, ptr %8, !tbaa !2, !range !11
  %52 = icmp eq i8 %51, 0
  br i1 %52, label %b15, label %b14

b14:
  store i8 1, ptr addrspace(1) %0
  %53 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 1, ptr addrspace(1) %53
  %54 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store i16 %4, ptr addrspace(1) %54
  ret void

b15:
  %55 = getelementptr inbounds i8, ptr %8, i16 2
  %56 = load i16, ptr %55, !tbaa !2
  %57 = getelementptr inbounds i8, ptr %8, i16 2
  %58 = load i16, ptr %57, !tbaa !2
  store i16 %58, ptr %6, !tbaa !2
  %59 = getelementptr i8, ptr addrspace(1) %14, i16 4
  %60 = load ptr addrspace(1), ptr addrspace(1) %59, !tbaa !2
  %61 = load i16, ptr addrspace(1) %14, !tbaa !2
  %62 = load i16, ptr %10, !tbaa !2
  %63 = icmp ule i16 %62, %61
  br i1 %63, label %b16, label %b9, !prof !10

b16:
  %64 = icmp ule i16 0, %62
  br i1 %64, label %b17, label %b9, !prof !10

b17:
  store i16 %62, ptr %5, !tbaa !2
  %65 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %62, ptr %65, !tbaa !2
  %66 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %60, ptr %66, !tbaa !2
  %67 = addrspacecast ptr %5 to ptr addrspace(1)
  %68 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %67)
  %69 = load i16, ptr %6, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  %70 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %68, ptr addrspace(1) %70
  %71 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store i16 %69, ptr addrspace(1) %71
  ret void
}

define internal cc 1005 void @load(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3, i16 %4, i16 %5, ptr addrspace(1) noalias readonly nocapture %6) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca [8 x i8]
  %10 = alloca i16
  %11 = alloca [6 x i8]
  %12 = alloca [4 x i8]
  %13 = alloca [8 x i8]
  %14 = alloca [8 x i8]
  %15 = alloca i16
  %16 = alloca i16
  %17 = alloca i16
  %18 = alloca i16
  %19 = alloca [4 x i8]
  %20 = alloca [8 x i8]
  %21 = alloca [8 x i8]
  store i16 %1, ptr %21, !tbaa !2
  %22 = getelementptr inbounds i8, ptr %21, i16 2
  store i16 %2, ptr %22, !tbaa !2
  %23 = getelementptr inbounds i8, ptr %21, i16 4
  store ptr addrspace(1) %3, ptr %23, !tbaa !2
  %24 = addrspacecast ptr %21 to ptr addrspace(1)
  store i16 %4, ptr %20, !tbaa !2
  %25 = getelementptr inbounds i8, ptr %20, i16 2
  store i16 %5, ptr %25, !tbaa !2
  %26 = getelementptr inbounds i8, ptr %20, i16 4
  store ptr addrspace(1) %6, ptr %26, !tbaa !2
  %27 = addrspacecast ptr %20 to ptr addrspace(1)
  %28 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %24)
  %29 = getelementptr i8, ptr @$str1, i16 6
  store ptr %28, ptr %19, !tbaa !2
  %30 = getelementptr inbounds i8, ptr %19, i16 2
  store ptr %29, ptr %30, !tbaa !2
  store i16 0, ptr %18, !tbaa !2
  store i16 1, ptr %17, !tbaa !2
  %31 = load i16, ptr addrspace(1) %27
  %32 = add i16 %31, 1
  store i16 0, ptr %16, !tbaa !2
  store i16 %32, ptr %15, !tbaa !2
  br label %b2

b2:
  %33 = load i16, ptr %16, !tbaa !2
  %34 = load i16, ptr %15, !tbaa !2
  %35 = icmp ult i16 %33, %34
  br i1 %35, label %b3, label %b5

b3:
  %36 = load i16, ptr %16, !tbaa !2
  %37 = load i16, ptr addrspace(1) %27
  %38 = icmp ult i16 %36, %37
  br i1 %38, label %b9, label %b7

b4:
  %39 = load i16, ptr %16, !tbaa !2
  %40 = add nuw i16 %39, 1
  store i16 %40, ptr %16, !tbaa !2
  br label %b2

b5:
  store i8 0, ptr addrspace(1) %0
  %41 = getelementptr i8, ptr addrspace(1) %0, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %41, ptr %19, i16 4, i1 false)
  store ptr null, ptr %19, !tbaa !2
  %42 = getelementptr inbounds i8, ptr %19, i16 2
  store ptr null, ptr %42, !tbaa !2
  %43 = getelementptr inbounds i8, ptr %19, i16 2
  %44 = load ptr, ptr %43, !tbaa !2
  %45 = icmp ne ptr %44, null
  br i1 %45, label %b33, label %b32

b6:
  br label %b4

b7:
  br label %b8

b8:
  %46 = getelementptr i8, ptr addrspace(1) %27, i16 4
  %47 = load ptr addrspace(1), ptr addrspace(1) %46, !tbaa !2
  %48 = load i16, ptr addrspace(1) %27, !tbaa !2
  %49 = load i16, ptr %18, !tbaa !2
  %50 = load i16, ptr %16, !tbaa !2
  %51 = icmp ule i16 %50, %48
  br i1 %51, label %b12, label %b10, !prof !10

b9:
  %52 = load i16, ptr %16, !tbaa !2
  %53 = load i16, ptr addrspace(1) %27, !tbaa !2
  %54 = icmp ult i16 %52, %53
  br i1 %54, label %b11, label %b10, !prof !10

b10:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b11:
  %55 = getelementptr i8, ptr addrspace(1) %27, i16 4
  %56 = load ptr addrspace(1), ptr addrspace(1) %55, !tbaa !2
  %57 = getelementptr inbounds i8, ptr addrspace(1) %56, i16 %52
  %58 = load i8, ptr addrspace(1) %57
  %59 = icmp ne i8 %58, 10
  br i1 %59, label %b6, label %b7

b12:
  %60 = icmp ule i16 %49, %50
  br i1 %60, label %b13, label %b10, !prof !10

b13:
  %61 = getelementptr inbounds i8, ptr addrspace(1) %47, i16 %49
  %62 = sub i16 %50, %49
  store i16 %62, ptr %14, !tbaa !2
  %63 = getelementptr inbounds i8, ptr %14, i16 2
  store i16 %62, ptr %63, !tbaa !2
  %64 = getelementptr inbounds i8, ptr %14, i16 4
  store ptr addrspace(1) %61, ptr %64, !tbaa !2
  %65 = addrspacecast ptr %14 to ptr addrspace(1)
  %66 = getelementptr i8, ptr @$str2, i16 6
  %67 = getelementptr i8, ptr %66, i16 -4
  %68 = load i16, ptr %67
  %69 = addrspacecast ptr %66 to ptr addrspace(1)
  store i16 %68, ptr %13, !tbaa !2
  %70 = getelementptr inbounds i8, ptr %13, i16 2
  store i16 %68, ptr %70, !tbaa !2
  %71 = getelementptr inbounds i8, ptr %13, i16 4
  store ptr addrspace(1) %69, ptr %71, !tbaa !2
  %72 = addrspacecast ptr %13 to ptr addrspace(1)
  %73 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %65, ptr addrspace(1) %72)
  %74 = icmp eq i8 %73, 0
  br i1 %74, label %b14, label %b15

b14:
  br label %b5

b15:
  br label %b16

b16:
  %75 = addrspacecast ptr %11 to ptr addrspace(1)
  %76 = load i16, ptr addrspace(1) %65, !tbaa !2
  %77 = getelementptr i8, ptr addrspace(1) %65, i16 2
  %78 = load i16, ptr addrspace(1) %77, !tbaa !2
  %79 = getelementptr i8, ptr addrspace(1) %65, i16 4
  %80 = load ptr addrspace(1), ptr addrspace(1) %79, !tbaa !2
  %81 = load i16, ptr %17, !tbaa !2
  call cc 1005 addrspace(1) void @parse_line(ptr addrspace(1) %75, i16 %76, i16 %78, ptr addrspace(1) %80, i16 %81)
  %82 = load i8, ptr %11, !tbaa !2, !range !12
  %83 = icmp eq i8 %82, 1
  br i1 %83, label %b17, label %b18

b17:
  store i8 1, ptr addrspace(1) %0
  %84 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %85 = getelementptr inbounds i8, ptr %11, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %84, ptr %85, i16 4, i1 false)
  %86 = getelementptr inbounds i8, ptr %19, i16 2
  %87 = load ptr, ptr %86, !tbaa !2
  %88 = icmp ne ptr %87, null
  br i1 %88, label %b20, label %b19

b18:
  %89 = getelementptr inbounds i8, ptr %11, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %12, ptr %89, i16 4, i1 false)
  %90 = addrspacecast ptr %19 to ptr addrspace(1)
  %91 = load ptr, ptr %12, !tbaa !2
  %92 = getelementptr i8, ptr %91, i16 -4
  %93 = load i16, ptr %92
  %94 = addrspacecast ptr %91 to ptr addrspace(1)
  store i16 %93, ptr %9, !tbaa !2
  %95 = getelementptr inbounds i8, ptr %9, i16 2
  store i16 %93, ptr %95, !tbaa !2
  %96 = getelementptr inbounds i8, ptr %9, i16 4
  store ptr addrspace(1) %94, ptr %96, !tbaa !2
  %97 = addrspacecast ptr %9 to ptr addrspace(1)
  %98 = load i16, ptr addrspace(1) %97, !tbaa !2
  %99 = getelementptr i8, ptr addrspace(1) %97, i16 2
  %100 = load i16, ptr addrspace(1) %99, !tbaa !2
  %101 = getelementptr i8, ptr addrspace(1) %97, i16 4
  %102 = load ptr addrspace(1), ptr addrspace(1) %101, !tbaa !2
  %103 = call cc 1005 addrspace(1) i8 @Table.has(ptr addrspace(1) %90, i16 %98, i16 %100, ptr addrspace(1) %102)
  %104 = icmp ne i8 %103, 0
  br i1 %104, label %b24, label %b25

b19:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %87)
  %105 = load ptr, ptr %19, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %105)
  ret void

b20:
  %106 = getelementptr i8, ptr %87, i16 -4
  %107 = load i16, ptr %106
  store i16 0, ptr %10, !tbaa !2
  br label %b21

b21:
  %108 = load i16, ptr %10, !tbaa !2
  %109 = icmp ult i16 %108, %107
  br i1 %109, label %b23, label %b22

b22:
  br label %b19

b23:
  %110 = mul i16 %108, 4
  %111 = getelementptr inbounds i8, ptr %87, i16 %110
  %112 = load ptr, ptr %111
  call cc 1005 addrspace(1) void @N$BDRP(ptr %112)
  %113 = add i16 %108, 1
  store i16 %113, ptr %10, !tbaa !2
  br label %b21

b24:
  %114 = load i16, ptr %17, !tbaa !2
  store i8 1, ptr addrspace(1) %0
  %115 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 2, ptr addrspace(1) %115
  %116 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store i16 %114, ptr addrspace(1) %116
  %117 = load ptr, ptr %12, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %117)
  %118 = getelementptr inbounds i8, ptr %19, i16 2
  %119 = load ptr, ptr %118, !tbaa !2
  %120 = icmp ne ptr %119, null
  br i1 %120, label %b28, label %b27

b25:
  br label %b26

b26:
  %121 = getelementptr inbounds i8, ptr %19, i16 2
  %122 = load ptr, ptr %121, !tbaa !2
  %123 = getelementptr i8, ptr %122, i16 -4
  %124 = load i16, ptr %123
  %125 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %122, i16 1, i16 4)
  %126 = getelementptr inbounds i8, ptr %19, i16 2
  store ptr %125, ptr %126, !tbaa !2
  %127 = mul i16 %124, 4
  %128 = getelementptr inbounds i8, ptr %125, i16 %127
  call void @llvm.memcpy.p0.p0.i16(ptr %128, ptr %12, i16 4, i1 false)
  store ptr null, ptr %12, !tbaa !2
  %129 = getelementptr inbounds i8, ptr %12, i16 2
  store i16 0, ptr %129, !tbaa !2
  %130 = load i16, ptr %16, !tbaa !2
  %131 = add i16 %130, 1
  store i16 %131, ptr %18, !tbaa !2
  %132 = load i16, ptr %17, !tbaa !2
  %133 = add i16 %132, 1
  store i16 %133, ptr %17, !tbaa !2
  %134 = load ptr, ptr %12, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %134)
  br label %b4

b27:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %119)
  %135 = load ptr, ptr %19, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %135)
  ret void

b28:
  %136 = getelementptr i8, ptr %119, i16 -4
  %137 = load i16, ptr %136
  store i16 0, ptr %8, !tbaa !2
  br label %b29

b29:
  %138 = load i16, ptr %8, !tbaa !2
  %139 = icmp ult i16 %138, %137
  br i1 %139, label %b31, label %b30

b30:
  br label %b27

b31:
  %140 = mul i16 %138, 4
  %141 = getelementptr inbounds i8, ptr %119, i16 %140
  %142 = load ptr, ptr %141
  call cc 1005 addrspace(1) void @N$BDRP(ptr %142)
  %143 = add i16 %138, 1
  store i16 %143, ptr %8, !tbaa !2
  br label %b29

b32:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %44)
  %144 = load ptr, ptr %19, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %144)
  ret void

b33:
  %145 = getelementptr i8, ptr %44, i16 -4
  %146 = load i16, ptr %145
  store i16 0, ptr %7, !tbaa !2
  br label %b34

b34:
  %147 = load i16, ptr %7, !tbaa !2
  %148 = icmp ult i16 %147, %146
  br i1 %148, label %b36, label %b35

b35:
  br label %b32

b36:
  %149 = mul i16 %147, 4
  %150 = getelementptr inbounds i8, ptr %44, i16 %149
  %151 = load ptr, ptr %150
  call cc 1005 addrspace(1) void @N$BDRP(ptr %151)
  %152 = add i16 %147, 1
  store i16 %152, ptr %7, !tbaa !2
  br label %b34
}

define internal cc 1005 void @report(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2, i16 %3, i16 %4, ptr addrspace(1) noalias readonly nocapture %5) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca i16
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca [8 x i8]
  %13 = alloca [4 x i8]
  %14 = alloca [6 x i8]
  %15 = alloca [8 x i8]
  %16 = alloca [8 x i8]
  store i16 %0, ptr %16, !tbaa !2
  %17 = getelementptr inbounds i8, ptr %16, i16 2
  store i16 %1, ptr %17, !tbaa !2
  %18 = getelementptr inbounds i8, ptr %16, i16 4
  store ptr addrspace(1) %2, ptr %18, !tbaa !2
  %19 = addrspacecast ptr %16 to ptr addrspace(1)
  store i16 %3, ptr %15, !tbaa !2
  %20 = getelementptr inbounds i8, ptr %15, i16 2
  store i16 %4, ptr %20, !tbaa !2
  %21 = getelementptr inbounds i8, ptr %15, i16 4
  store ptr addrspace(1) %5, ptr %21, !tbaa !2
  %22 = addrspacecast ptr %15 to ptr addrspace(1)
  %23 = addrspacecast ptr %14 to ptr addrspace(1)
  %24 = load i16, ptr addrspace(1) %19, !tbaa !2
  %25 = getelementptr i8, ptr addrspace(1) %19, i16 2
  %26 = load i16, ptr addrspace(1) %25, !tbaa !2
  %27 = getelementptr i8, ptr addrspace(1) %19, i16 4
  %28 = load ptr addrspace(1), ptr addrspace(1) %27, !tbaa !2
  %29 = load i16, ptr addrspace(1) %22, !tbaa !2
  %30 = getelementptr i8, ptr addrspace(1) %22, i16 2
  %31 = load i16, ptr addrspace(1) %30, !tbaa !2
  %32 = getelementptr i8, ptr addrspace(1) %22, i16 4
  %33 = load ptr addrspace(1), ptr addrspace(1) %32, !tbaa !2
  call cc 1005 addrspace(1) void @load(ptr addrspace(1) %23, i16 %24, i16 %26, ptr addrspace(1) %28, i16 %29, i16 %31, ptr addrspace(1) %33)
  %34 = load i8, ptr %14, !tbaa !2, !range !13
  %35 = icmp eq i8 %34, 0
  br i1 %35, label %b4, label %b3

b2:
  ret void

b3:
  %36 = load i8, ptr %14, !tbaa !2, !range !13
  %37 = icmp eq i8 %36, 1
  br i1 %37, label %b15, label %b14

b4:
  %38 = getelementptr inbounds i8, ptr %14, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %13, ptr %38, i16 4, i1 false)
  %39 = load ptr, ptr %13, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr %39)
  %40 = getelementptr i8, ptr @$str3, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %40)
  %41 = getelementptr inbounds i8, ptr %13, i16 2
  %42 = load ptr, ptr %41, !tbaa !2
  %43 = getelementptr i8, ptr %42, i16 -4
  %44 = load i16, ptr %43
  call cc 1005 addrspace(1) void @N$PU2(i16 %44)
  %45 = getelementptr i8, ptr @$str4, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %45)
  call cc 1005 addrspace(1) void @N$PN()
  %46 = getelementptr inbounds i8, ptr %13, i16 2
  %47 = load ptr, ptr %46, !tbaa !2
  %48 = getelementptr i8, ptr %47, i16 -4
  %49 = load i16, ptr %48
  %50 = addrspacecast ptr %47 to ptr addrspace(1)
  store i16 %49, ptr %12, !tbaa !2
  %51 = getelementptr inbounds i8, ptr %12, i16 2
  store i16 %49, ptr %51, !tbaa !2
  %52 = getelementptr inbounds i8, ptr %12, i16 4
  store ptr addrspace(1) %50, ptr %52, !tbaa !2
  %53 = addrspacecast ptr %12 to ptr addrspace(1)
  %54 = load i16, ptr addrspace(1) %53
  store i16 0, ptr %11, !tbaa !2
  br label %b5

b5:
  %55 = load i16, ptr %11, !tbaa !2
  %56 = icmp ult i16 %55, %54
  br i1 %56, label %b6, label %b8

b6:
  %57 = getelementptr i8, ptr addrspace(1) %53, i16 4
  %58 = load ptr addrspace(1), ptr addrspace(1) %57, !tbaa !2
  %59 = mul i16 %55, 4
  %60 = getelementptr inbounds i8, ptr addrspace(1) %58, i16 %59
  %61 = getelementptr i8, ptr @$str5, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %61)
  %62 = load ptr, ptr addrspace(1) %60
  call cc 1005 addrspace(1) void @N$PS(ptr %62)
  %63 = getelementptr i8, ptr @$str6, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %63)
  %64 = getelementptr i8, ptr addrspace(1) %60, i16 2
  %65 = load i16, ptr addrspace(1) %64
  call cc 1005 addrspace(1) void @N$PI2(i16 %65)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b7

b7:
  %66 = load i16, ptr %11, !tbaa !2
  %67 = add i16 %66, 1
  store i16 %67, ptr %11, !tbaa !2
  br label %b5

b8:
  %68 = getelementptr inbounds i8, ptr %13, i16 2
  %69 = load ptr, ptr %68, !tbaa !2
  %70 = icmp ne ptr %69, null
  br i1 %70, label %b10, label %b9

b9:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %69)
  %71 = load ptr, ptr %13, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %71)
  br label %b2

b10:
  %72 = getelementptr i8, ptr %69, i16 -4
  %73 = load i16, ptr %72
  store i16 0, ptr %10, !tbaa !2
  br label %b11

b11:
  %74 = load i16, ptr %10, !tbaa !2
  %75 = icmp ult i16 %74, %73
  br i1 %75, label %b13, label %b12

b12:
  br label %b9

b13:
  %76 = mul i16 %74, 4
  %77 = getelementptr inbounds i8, ptr %69, i16 %76
  %78 = load ptr, ptr %77
  call cc 1005 addrspace(1) void @N$BDRP(ptr %78)
  %79 = add i16 %74, 1
  store i16 %79, ptr %10, !tbaa !2
  br label %b11

b14:
  %80 = load i8, ptr %14, !tbaa !2, !range !13
  %81 = icmp eq i8 %80, 1
  br i1 %81, label %b18, label %b17

b15:
  %82 = getelementptr inbounds i8, ptr %14, i16 2
  %83 = load i8, ptr %82, !tbaa !2, !range !14
  %84 = icmp eq i8 %83, 0
  br i1 %84, label %b16, label %b14

b16:
  %85 = getelementptr inbounds i8, ptr %14, i16 4
  %86 = load i16, ptr %85, !tbaa !2
  %87 = getelementptr inbounds i8, ptr %14, i16 4
  %88 = load i16, ptr %87, !tbaa !2
  store i16 %88, ptr %9, !tbaa !2
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %19)
  %89 = getelementptr i8, ptr @$str7, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %89)
  %90 = load i16, ptr %9, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %90)
  %91 = getelementptr i8, ptr @$str8, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %91)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b17:
  %92 = getelementptr inbounds i8, ptr %14, i16 4
  %93 = load i16, ptr %92, !tbaa !2
  store i16 %93, ptr %7, !tbaa !2
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %19)
  %94 = getelementptr i8, ptr @$str7, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %94)
  %95 = load i16, ptr %7, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %95)
  %96 = getelementptr i8, ptr @$str10, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %96)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b18:
  %97 = getelementptr inbounds i8, ptr %14, i16 2
  %98 = load i8, ptr %97, !tbaa !2, !range !14
  %99 = icmp eq i8 %98, 1
  br i1 %99, label %b19, label %b17

b19:
  %100 = getelementptr inbounds i8, ptr %14, i16 4
  %101 = load i16, ptr %100, !tbaa !2
  %102 = getelementptr inbounds i8, ptr %14, i16 4
  %103 = load i16, ptr %102, !tbaa !2
  store i16 %103, ptr %8, !tbaa !2
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %19)
  %104 = getelementptr i8, ptr @$str7, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %104)
  %105 = load i16, ptr %8, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %105)
  %106 = getelementptr i8, ptr @$str9, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %106)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca [8 x i8]
  %2 = alloca [8 x i8]
  %3 = alloca [8 x i8]
  %4 = alloca [8 x i8]
  %5 = alloca [8 x i8]
  %6 = alloca [8 x i8]
  %7 = alloca [8 x i8]
  %8 = alloca [8 x i8]
  %9 = alloca [8 x i8]
  %10 = getelementptr i8, ptr @$str11, i16 6
  %11 = getelementptr i8, ptr %10, i16 -4
  %12 = load i16, ptr %11
  %13 = addrspacecast ptr %10 to ptr addrspace(1)
  store i16 %12, ptr %9, !tbaa !2
  %14 = getelementptr inbounds i8, ptr %9, i16 2
  store i16 %12, ptr %14, !tbaa !2
  %15 = getelementptr inbounds i8, ptr %9, i16 4
  store ptr addrspace(1) %13, ptr %15, !tbaa !2
  %16 = addrspacecast ptr %9 to ptr addrspace(1)
  %17 = load i16, ptr addrspace(1) %16, !tbaa !2
  %18 = getelementptr i8, ptr addrspace(1) %16, i16 2
  %19 = load i16, ptr addrspace(1) %18, !tbaa !2
  %20 = getelementptr i8, ptr addrspace(1) %16, i16 4
  %21 = load ptr addrspace(1), ptr addrspace(1) %20, !tbaa !2
  %22 = getelementptr i8, ptr @$str12, i16 6
  %23 = getelementptr i8, ptr %22, i16 -4
  %24 = load i16, ptr %23
  %25 = addrspacecast ptr %22 to ptr addrspace(1)
  store i16 %24, ptr %8, !tbaa !2
  %26 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 %24, ptr %26, !tbaa !2
  %27 = getelementptr inbounds i8, ptr %8, i16 4
  store ptr addrspace(1) %25, ptr %27, !tbaa !2
  %28 = addrspacecast ptr %8 to ptr addrspace(1)
  %29 = load i16, ptr addrspace(1) %28, !tbaa !2
  %30 = getelementptr i8, ptr addrspace(1) %28, i16 2
  %31 = load i16, ptr addrspace(1) %30, !tbaa !2
  %32 = getelementptr i8, ptr addrspace(1) %28, i16 4
  %33 = load ptr addrspace(1), ptr addrspace(1) %32, !tbaa !2
  call cc 1005 addrspace(1) void @report(i16 %17, i16 %19, ptr addrspace(1) %21, i16 %29, i16 %31, ptr addrspace(1) %33)
  %34 = getelementptr i8, ptr @$str13, i16 6
  %35 = getelementptr i8, ptr %34, i16 -4
  %36 = load i16, ptr %35
  %37 = addrspacecast ptr %34 to ptr addrspace(1)
  store i16 %36, ptr %7, !tbaa !2
  %38 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %36, ptr %38, !tbaa !2
  %39 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %37, ptr %39, !tbaa !2
  %40 = addrspacecast ptr %7 to ptr addrspace(1)
  %41 = load i16, ptr addrspace(1) %40, !tbaa !2
  %42 = getelementptr i8, ptr addrspace(1) %40, i16 2
  %43 = load i16, ptr addrspace(1) %42, !tbaa !2
  %44 = getelementptr i8, ptr addrspace(1) %40, i16 4
  %45 = load ptr addrspace(1), ptr addrspace(1) %44, !tbaa !2
  %46 = getelementptr i8, ptr @$str14, i16 6
  %47 = getelementptr i8, ptr %46, i16 -4
  %48 = load i16, ptr %47
  %49 = addrspacecast ptr %46 to ptr addrspace(1)
  store i16 %48, ptr %6, !tbaa !2
  %50 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %48, ptr %50, !tbaa !2
  %51 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %49, ptr %51, !tbaa !2
  %52 = addrspacecast ptr %6 to ptr addrspace(1)
  %53 = load i16, ptr addrspace(1) %52, !tbaa !2
  %54 = getelementptr i8, ptr addrspace(1) %52, i16 2
  %55 = load i16, ptr addrspace(1) %54, !tbaa !2
  %56 = getelementptr i8, ptr addrspace(1) %52, i16 4
  %57 = load ptr addrspace(1), ptr addrspace(1) %56, !tbaa !2
  call cc 1005 addrspace(1) void @report(i16 %41, i16 %43, ptr addrspace(1) %45, i16 %53, i16 %55, ptr addrspace(1) %57)
  %58 = getelementptr i8, ptr @$str15, i16 6
  %59 = getelementptr i8, ptr %58, i16 -4
  %60 = load i16, ptr %59
  %61 = addrspacecast ptr %58 to ptr addrspace(1)
  store i16 %60, ptr %5, !tbaa !2
  %62 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %60, ptr %62, !tbaa !2
  %63 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %61, ptr %63, !tbaa !2
  %64 = addrspacecast ptr %5 to ptr addrspace(1)
  %65 = load i16, ptr addrspace(1) %64, !tbaa !2
  %66 = getelementptr i8, ptr addrspace(1) %64, i16 2
  %67 = load i16, ptr addrspace(1) %66, !tbaa !2
  %68 = getelementptr i8, ptr addrspace(1) %64, i16 4
  %69 = load ptr addrspace(1), ptr addrspace(1) %68, !tbaa !2
  %70 = getelementptr i8, ptr @$str16, i16 6
  %71 = getelementptr i8, ptr %70, i16 -4
  %72 = load i16, ptr %71
  %73 = addrspacecast ptr %70 to ptr addrspace(1)
  store i16 %72, ptr %4, !tbaa !2
  %74 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %72, ptr %74, !tbaa !2
  %75 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %73, ptr %75, !tbaa !2
  %76 = addrspacecast ptr %4 to ptr addrspace(1)
  %77 = load i16, ptr addrspace(1) %76, !tbaa !2
  %78 = getelementptr i8, ptr addrspace(1) %76, i16 2
  %79 = load i16, ptr addrspace(1) %78, !tbaa !2
  %80 = getelementptr i8, ptr addrspace(1) %76, i16 4
  %81 = load ptr addrspace(1), ptr addrspace(1) %80, !tbaa !2
  call cc 1005 addrspace(1) void @report(i16 %65, i16 %67, ptr addrspace(1) %69, i16 %77, i16 %79, ptr addrspace(1) %81)
  %82 = getelementptr i8, ptr @$str17, i16 6
  %83 = getelementptr i8, ptr %82, i16 -4
  %84 = load i16, ptr %83
  %85 = addrspacecast ptr %82 to ptr addrspace(1)
  store i16 %84, ptr %3, !tbaa !2
  %86 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %84, ptr %86, !tbaa !2
  %87 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %85, ptr %87, !tbaa !2
  %88 = addrspacecast ptr %3 to ptr addrspace(1)
  %89 = load i16, ptr addrspace(1) %88, !tbaa !2
  %90 = getelementptr i8, ptr addrspace(1) %88, i16 2
  %91 = load i16, ptr addrspace(1) %90, !tbaa !2
  %92 = getelementptr i8, ptr addrspace(1) %88, i16 4
  %93 = load ptr addrspace(1), ptr addrspace(1) %92, !tbaa !2
  %94 = getelementptr i8, ptr @$str18, i16 6
  %95 = getelementptr i8, ptr %94, i16 -4
  %96 = load i16, ptr %95
  %97 = addrspacecast ptr %94 to ptr addrspace(1)
  store i16 %96, ptr %2, !tbaa !2
  %98 = getelementptr inbounds i8, ptr %2, i16 2
  store i16 %96, ptr %98, !tbaa !2
  %99 = getelementptr inbounds i8, ptr %2, i16 4
  store ptr addrspace(1) %97, ptr %99, !tbaa !2
  %100 = addrspacecast ptr %2 to ptr addrspace(1)
  %101 = load i16, ptr addrspace(1) %100, !tbaa !2
  %102 = getelementptr i8, ptr addrspace(1) %100, i16 2
  %103 = load i16, ptr addrspace(1) %102, !tbaa !2
  %104 = getelementptr i8, ptr addrspace(1) %100, i16 4
  %105 = load ptr addrspace(1), ptr addrspace(1) %104, !tbaa !2
  call cc 1005 addrspace(1) void @report(i16 %89, i16 %91, ptr addrspace(1) %93, i16 %101, i16 %103, ptr addrspace(1) %105)
  %106 = getelementptr i8, ptr @$str19, i16 6
  %107 = getelementptr i8, ptr %106, i16 -4
  %108 = load i16, ptr %107
  %109 = addrspacecast ptr %106 to ptr addrspace(1)
  store i16 %108, ptr %1, !tbaa !2
  %110 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 %108, ptr %110, !tbaa !2
  %111 = getelementptr inbounds i8, ptr %1, i16 4
  store ptr addrspace(1) %109, ptr %111, !tbaa !2
  %112 = addrspacecast ptr %1 to ptr addrspace(1)
  %113 = load i16, ptr addrspace(1) %112, !tbaa !2
  %114 = getelementptr i8, ptr addrspace(1) %112, i16 2
  %115 = load i16, ptr addrspace(1) %114, !tbaa !2
  %116 = getelementptr i8, ptr addrspace(1) %112, i16 4
  %117 = load ptr addrspace(1), ptr addrspace(1) %116, !tbaa !2
  %118 = getelementptr i8, ptr @$str20, i16 6
  %119 = getelementptr i8, ptr %118, i16 -4
  %120 = load i16, ptr %119
  %121 = addrspacecast ptr %118 to ptr addrspace(1)
  store i16 %120, ptr %0, !tbaa !2
  %122 = getelementptr inbounds i8, ptr %0, i16 2
  store i16 %120, ptr %122, !tbaa !2
  %123 = getelementptr inbounds i8, ptr %0, i16 4
  store ptr addrspace(1) %121, ptr %123, !tbaa !2
  %124 = addrspacecast ptr %0 to ptr addrspace(1)
  %125 = load i16, ptr addrspace(1) %124, !tbaa !2
  %126 = getelementptr i8, ptr addrspace(1) %124, i16 2
  %127 = load i16, ptr addrspace(1) %126, !tbaa !2
  %128 = getelementptr i8, ptr addrspace(1) %124, i16 4
  %129 = load ptr addrspace(1), ptr addrspace(1) %128, !tbaa !2
  call cc 1005 addrspace(1) void @report(i16 %113, i16 %115, ptr addrspace(1) %117, i16 %125, i16 %127, ptr addrspace(1) %129)
  ret i16 0
}

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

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
!9 = !{!"branch_weights", i32 1, i32 1048575}
!10 = !{!"branch_weights", i32 1048575, i32 1}
!11 = !{i8 0, i8 2}
!12 = !{i8 0, i8 2}
!13 = !{i8 0, i8 2}
!14 = !{i8 0, i8 3}
