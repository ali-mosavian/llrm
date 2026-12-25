target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [9 x i8] c"\08\00\02\00\02\00\0D\0A\00"
@$str3 = internal constant [14 x i8] c"\08\00\07\00\07\00closed \00"
@$str4 = internal constant [14 x i8] c"\08\00\07\00\07\00 after \00"
@$str5 = internal constant [13 x i8] c"\08\00\06\00\06\00 lines\00"
@$str6 = internal constant [14 x i8] c"\08\00\07\00\07\00LOG.TXT\00"
@$str7 = internal constant [14 x i8] c"\08\00\07\00\07\00started\00"
@$str8 = internal constant [18 x i8] c"\08\00\0B\00\0B\00SCRATCH.TXT\00"
@$str9 = internal constant [16 x i8] c"\08\00\09\00\09\00temporary\00"
@$str10 = internal constant [24 x i8] c"\08\00\11\00\11\00moved, still open\00"
@$str11 = internal constant [11 x i8] c"\08\00\04\00\04\00done\00"

define internal cc 1005 void @std.os.write(ptr addrspace(1) %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = call addrspace(1) i32 @LL$WRITE_FILE(i16 1, ptr addrspace(1) %0, i16 %1)
  ret void
}

define internal cc 1005 ptr addrspace(1) @std.os.text_screen() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca ptr addrspace(1)
  %1 = inttoptr i32 -1207959552 to ptr addrspace(1)
  store ptr addrspace(1) %1, ptr %0, !tbaa !2
  %2 = load ptr addrspace(1), ptr %0, !tbaa !2
  ret ptr addrspace(1) %2
}

define internal cc 1005 i32 @std.io.error(i16 %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca [4 x i8]
  %2 = icmp eq i16 %0, -2
  br i1 %2, label %b2, label %b5

b2:
  store i32 0, ptr %1, !tbaa !2
  %3 = addrspacecast ptr %1 to ptr addrspace(1)
  %4 = load i32, ptr addrspace(1) %3, !tbaa !2
  ret i32 %4

b3:
  br label %b4

b4:
  %5 = icmp eq i16 %0, -5
  br i1 %5, label %b6, label %b7

b5:
  %6 = icmp eq i16 %0, -3
  br i1 %6, label %b2, label %b3

b6:
  store i32 1, ptr %1, !tbaa !2
  %7 = addrspacecast ptr %1 to ptr addrspace(1)
  %8 = load i32, ptr addrspace(1) %7, !tbaa !2
  ret i32 %8

b7:
  br label %b8

b8:
  %9 = sub i16 0, %0
  store i16 2, ptr %1, !tbaa !2
  %10 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 %9, ptr %10, !tbaa !2
  %11 = addrspacecast ptr %1 to ptr addrspace(1)
  %12 = load i32, ptr addrspace(1) %11, !tbaa !2
  ret i32 %12
}

define internal cc 1005 void @std.io.named(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2, ptr addrspace(1) nonnull dereferenceable(80) noalias nocapture %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca [8 x i8]
  store i16 %0, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %1, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %2, ptr %8, !tbaa !2
  %9 = addrspacecast ptr %6 to ptr addrspace(1)
  store i16 0, ptr %5, !tbaa !2
  %10 = load i16, ptr addrspace(1) %9
  store i16 0, ptr %4, !tbaa !2
  br label %b2

b2:
  %11 = load i16, ptr %4, !tbaa !2
  %12 = icmp ult i16 %11, %10
  br i1 %12, label %b3, label %b5

b3:
  %13 = getelementptr i8, ptr addrspace(1) %9, i16 4
  %14 = load ptr addrspace(1), ptr addrspace(1) %13, !tbaa !2
  %15 = getelementptr inbounds i8, ptr addrspace(1) %14, i16 %11
  %16 = load i16, ptr %5, !tbaa !2
  %17 = icmp ult i16 %16, 79
  br i1 %17, label %b6, label %b7

b4:
  %18 = load i16, ptr %4, !tbaa !2
  %19 = add i16 %18, 1
  store i16 %19, ptr %4, !tbaa !2
  br label %b2

b5:
  %20 = load i16, ptr %5, !tbaa !2
  %21 = icmp ult i16 %20, 80
  br i1 %21, label %b11, label %b9, !prof !17

b6:
  %22 = load i16, ptr %5, !tbaa !2
  %23 = icmp ult i16 %22, 80
  br i1 %23, label %b10, label %b9, !prof !17

b7:
  br label %b8

b8:
  br label %b4

b9:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b10:
  %24 = getelementptr inbounds i8, ptr addrspace(1) %3, i16 %22
  %25 = load i8, ptr addrspace(1) %15
  store i8 %25, ptr addrspace(1) %24
  %26 = load i16, ptr %5, !tbaa !2
  %27 = add i16 %26, 1
  store i16 %27, ptr %5, !tbaa !2
  br label %b8

b11:
  %28 = getelementptr inbounds i8, ptr addrspace(1) %3, i16 %20
  store i8 0, ptr addrspace(1) %28
  ret void
}

define internal cc 1005 void @std.io.opened(ptr addrspace(1) %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca [4 x i8]
  %5 = icmp slt i16 %1, 0
  br i1 %5, label %b2, label %b3

b2:
  %6 = call cc 1005 addrspace(1) i32 @std.io.error(i16 %1)
  %7 = addrspacecast ptr %4 to ptr addrspace(1)
  store i32 %6, ptr addrspace(1) %7, !tbaa !2
  store i8 1, ptr addrspace(1) %0
  %8 = getelementptr i8, ptr addrspace(1) %0, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %8, ptr %4, i16 4, i1 false)
  ret void

b3:
  br label %b4

b4:
  store i8 0, ptr addrspace(1) %0
  %9 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %1, ptr addrspace(1) %9
  %10 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store i16 0, ptr %3, !tbaa !2
  store i16 128, ptr %2, !tbaa !2
  br label %b5

b5:
  %11 = load i16, ptr %3, !tbaa !2
  %12 = load i16, ptr %2, !tbaa !2
  %13 = icmp slt i16 %11, %12
  br i1 %13, label %b6, label %b8

b6:
  %14 = load i16, ptr %3, !tbaa !2
  %15 = getelementptr inbounds i8, ptr addrspace(1) %10, i16 %14
  store i8 0, ptr addrspace(1) %15
  br label %b7

b7:
  %16 = load i16, ptr %3, !tbaa !2
  %17 = add nsw i16 %16, 1
  store i16 %17, ptr %3, !tbaa !2
  br label %b5

b8:
  %18 = getelementptr i8, ptr addrspace(1) %0, i16 132
  store i16 0, ptr addrspace(1) %18
  %19 = getelementptr i8, ptr addrspace(1) %0, i16 134
  store i16 0, ptr addrspace(1) %19
  ret void
}

define internal cc 1005 i16 @std.io.handle_of(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2, i8 %3, i8 %4) addrspace(1) nearcode noipa runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca i16
  %10 = alloca [80 x i8]
  %11 = alloca i8
  %12 = alloca [8 x i8]
  store i16 %0, ptr %12, !tbaa !2
  %13 = getelementptr inbounds i8, ptr %12, i16 2
  store i16 %1, ptr %13, !tbaa !2
  %14 = getelementptr inbounds i8, ptr %12, i16 4
  store ptr addrspace(1) %2, ptr %14, !tbaa !2
  %15 = addrspacecast ptr %12 to ptr addrspace(1)
  store i8 0, ptr %11, !tbaa !2
  store i16 80, ptr %8, !tbaa !2
  store i16 80, ptr %9, !tbaa !2
  store i16 0, ptr %7, !tbaa !2
  store i16 80, ptr %6, !tbaa !2
  br label %b2

b2:
  %16 = load i16, ptr %7, !tbaa !2
  %17 = load i16, ptr %6, !tbaa !2
  %18 = icmp slt i16 %16, %17
  br i1 %18, label %b3, label %b5

b3:
  %19 = load i16, ptr %7, !tbaa !2
  %20 = load i8, ptr %11, !tbaa !2
  %21 = sub i16 %19, 0
  %22 = getelementptr inbounds i8, ptr %10, i16 %21
  store i8 %20, ptr %22, !tbaa !2
  br label %b4

b4:
  %23 = load i16, ptr %7, !tbaa !2
  %24 = add nsw i16 %23, 1
  store i16 %24, ptr %7, !tbaa !2
  br label %b2

b5:
  %25 = load i16, ptr addrspace(1) %15, !tbaa !2
  %26 = getelementptr i8, ptr addrspace(1) %15, i16 2
  %27 = load i16, ptr addrspace(1) %26, !tbaa !2
  %28 = getelementptr i8, ptr addrspace(1) %15, i16 4
  %29 = load ptr addrspace(1), ptr addrspace(1) %28, !tbaa !2
  %30 = addrspacecast ptr %10 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.named(i16 %25, i16 %27, ptr addrspace(1) %29, ptr addrspace(1) %30)
  %31 = icmp ne i8 %4, 0
  br i1 %31, label %b6, label %b7

b6:
  %32 = addrspacecast ptr %10 to ptr addrspace(1)
  %33 = call addrspace(1) i16 @LL$CREATE(ptr addrspace(1) %32)
  store i16 %33, ptr %5, !tbaa !2
  br label %b8

b7:
  %34 = addrspacecast ptr %10 to ptr addrspace(1)
  %35 = call addrspace(1) i16 @LL$OPEN(ptr addrspace(1) %34, i8 zeroext %3)
  store i16 %35, ptr %5, !tbaa !2
  br label %b8

b8:
  %36 = load i16, ptr %5, !tbaa !2
  ret i16 %36
}

define internal cc 1005 void @std.io.File.open(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3, i8 %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca [136 x i8]
  %6 = alloca [8 x i8]
  store i16 %1, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %2, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %3, ptr %8, !tbaa !2
  %9 = addrspacecast ptr %6 to ptr addrspace(1)
  %10 = addrspacecast ptr %5 to ptr addrspace(1)
  %11 = load i16, ptr addrspace(1) %9, !tbaa !2
  %12 = getelementptr i8, ptr addrspace(1) %9, i16 2
  %13 = load i16, ptr addrspace(1) %12, !tbaa !2
  %14 = getelementptr i8, ptr addrspace(1) %9, i16 4
  %15 = load ptr addrspace(1), ptr addrspace(1) %14, !tbaa !2
  %16 = call cc 1005 addrspace(1) i16 @std.io.handle_of(i16 %11, i16 %13, ptr addrspace(1) %15, i8 zeroext %4, i8 0)
  call cc 1005 addrspace(1) void @std.io.opened(ptr addrspace(1) %10, i16 %16)
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %0, ptr %5, i16 136, i1 false)
  ret void
}

define internal cc 1005 void @std.io.File.create(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca [136 x i8]
  %5 = alloca [8 x i8]
  store i16 %1, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %2, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %3, ptr %7, !tbaa !2
  %8 = addrspacecast ptr %5 to ptr addrspace(1)
  %9 = addrspacecast ptr %4 to ptr addrspace(1)
  %10 = load i16, ptr addrspace(1) %8, !tbaa !2
  %11 = getelementptr i8, ptr addrspace(1) %8, i16 2
  %12 = load i16, ptr addrspace(1) %11, !tbaa !2
  %13 = getelementptr i8, ptr addrspace(1) %8, i16 4
  %14 = load ptr addrspace(1), ptr addrspace(1) %13, !tbaa !2
  %15 = call cc 1005 addrspace(1) i16 @std.io.handle_of(i16 %10, i16 %12, ptr addrspace(1) %14, i8 zeroext 1, i8 1)
  call cc 1005 addrspace(1) void @std.io.opened(ptr addrspace(1) %9, i16 %15)
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %0, ptr %4, i16 136, i1 false)
  ret void
}

define internal cc 1005 void @std.io.File.write_raw(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(134) noalias nocapture %1, ptr addrspace(1) %2, i16 %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca [4 x i8]
  %5 = alloca i32
  %6 = load i16, ptr addrspace(1) %1
  %7 = call addrspace(1) i32 @LL$WRITE_FILE(i16 %6, ptr addrspace(1) %2, i16 %3)
  store i32 %7, ptr %5, !tbaa !2
  %8 = load i32, ptr %5, !tbaa !2
  %9 = icmp slt i32 %8, 0
  br i1 %9, label %b2, label %b3

b2:
  %10 = load i32, ptr %5, !tbaa !2
  %11 = trunc i32 %10 to i16
  %12 = call cc 1005 addrspace(1) i32 @std.io.error(i16 %11)
  %13 = addrspacecast ptr %4 to ptr addrspace(1)
  store i32 %12, ptr addrspace(1) %13, !tbaa !2
  store i8 1, ptr addrspace(1) %0
  %14 = getelementptr i8, ptr addrspace(1) %0, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %14, ptr %4, i16 4, i1 false)
  ret void

b3:
  br label %b4

b4:
  %15 = load i32, ptr %5, !tbaa !2
  %16 = trunc i32 %15 to i16
  store i8 0, ptr addrspace(1) %0
  %17 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %16, ptr addrspace(1) %17
  ret void
}

define internal cc 1005 void @std.io.File.write(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(134) noalias nocapture %1, i16 %2, i16 %3, ptr addrspace(1) noalias readonly %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca [6 x i8]
  %6 = alloca ptr addrspace(1)
  %7 = alloca [8 x i8]
  store i16 %2, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %3, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %4, ptr %9, !tbaa !2
  %10 = addrspacecast ptr %7 to ptr addrspace(1)
  %11 = getelementptr i8, ptr addrspace(1) %10, i16 4
  %12 = load ptr addrspace(1), ptr addrspace(1) %11, !tbaa !2
  store ptr addrspace(1) %12, ptr %6, !tbaa !2
  %13 = addrspacecast ptr %5 to ptr addrspace(1)
  %14 = load ptr addrspace(1), ptr %6, !tbaa !2
  %15 = load i16, ptr addrspace(1) %10
  call cc 1005 addrspace(1) void @std.io.File.write_raw(ptr addrspace(1) %13, ptr addrspace(1) %1, ptr addrspace(1) %14, i16 %15)
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %0, ptr %5, i16 6, i1 false)
  ret void
}

define internal cc 1005 void @std.io.File.read_raw(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(134) noalias nocapture %1, ptr addrspace(1) %2, i16 %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca [4 x i8]
  %5 = alloca i32
  %6 = alloca i16
  store i16 0, ptr %6, !tbaa !2
  br label %b2

b2:
  %7 = load i16, ptr %6, !tbaa !2
  %8 = icmp ult i16 %7, %3
  br i1 %8, label %b5, label %b4

b3:
  %9 = load i16, ptr %6, !tbaa !2
  %10 = mul i16 %9, 1
  %11 = getelementptr i8, ptr addrspace(1) %2, i16 %10
  %12 = getelementptr i8, ptr addrspace(1) %1, i16 2
  %13 = getelementptr i8, ptr addrspace(1) %1, i16 130
  %14 = load i16, ptr addrspace(1) %13
  %15 = getelementptr inbounds i8, ptr addrspace(1) %12, i16 %14
  %16 = load i8, ptr addrspace(1) %15
  store i8 %16, ptr addrspace(1) %11
  %17 = getelementptr i8, ptr addrspace(1) %1, i16 130
  %18 = load i16, ptr addrspace(1) %17
  %19 = add i16 %18, 1
  %20 = getelementptr i8, ptr addrspace(1) %1, i16 130
  store i16 %19, ptr addrspace(1) %20
  %21 = load i16, ptr %6, !tbaa !2
  %22 = add i16 %21, 1
  store i16 %22, ptr %6, !tbaa !2
  br label %b2

b4:
  %23 = load i16, ptr %6, !tbaa !2
  %24 = icmp ult i16 %23, %3
  br i1 %24, label %b6, label %b7

b5:
  %25 = getelementptr i8, ptr addrspace(1) %1, i16 130
  %26 = load i16, ptr addrspace(1) %25
  %27 = getelementptr i8, ptr addrspace(1) %1, i16 132
  %28 = load i16, ptr addrspace(1) %27
  %29 = icmp ult i16 %26, %28
  br i1 %29, label %b3, label %b4

b6:
  %30 = load i16, ptr addrspace(1) %1
  %31 = load i16, ptr %6, !tbaa !2
  %32 = mul i16 %31, 1
  %33 = getelementptr i8, ptr addrspace(1) %2, i16 %32
  %34 = load i16, ptr %6, !tbaa !2
  %35 = sub i16 %3, %34
  %36 = call addrspace(1) i32 @LL$READ(i16 %30, ptr addrspace(1) %33, i16 %35)
  store i32 %36, ptr %5, !tbaa !2
  %37 = load i32, ptr %5, !tbaa !2
  %38 = icmp slt i32 %37, 0
  br i1 %38, label %b9, label %b10

b7:
  br label %b8

b8:
  %39 = load i16, ptr %6, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  %40 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %39, ptr addrspace(1) %40
  ret void

b9:
  %41 = load i32, ptr %5, !tbaa !2
  %42 = trunc i32 %41 to i16
  %43 = call cc 1005 addrspace(1) i32 @std.io.error(i16 %42)
  %44 = addrspacecast ptr %4 to ptr addrspace(1)
  store i32 %43, ptr addrspace(1) %44, !tbaa !2
  store i8 1, ptr addrspace(1) %0
  %45 = getelementptr i8, ptr addrspace(1) %0, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %45, ptr %4, i16 4, i1 false)
  ret void

b10:
  br label %b11

b11:
  %46 = load i16, ptr %6, !tbaa !2
  %47 = load i32, ptr %5, !tbaa !2
  %48 = trunc i32 %47 to i16
  %49 = add i16 %46, %48
  store i16 %49, ptr %6, !tbaa !2
  br label %b8
}

define internal cc 1005 void @std.io.File.read_line(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(134) noalias %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca i8
  %3 = alloca [4 x i8]
  %4 = alloca [4 x i8]
  %5 = alloca i32
  %6 = alloca ptr addrspace(1)
  %7 = alloca i8
  %8 = alloca ptr
  %9 = getelementptr i8, ptr @$str1, i16 6
  store ptr %9, ptr %8, !tbaa !2
  store i8 0, ptr %7, !tbaa !2
  br label %b2

b2:
  br label %b3

b3:
  %10 = getelementptr i8, ptr addrspace(1) %1, i16 130
  %11 = load i16, ptr addrspace(1) %10
  %12 = getelementptr i8, ptr addrspace(1) %1, i16 132
  %13 = load i16, ptr addrspace(1) %12
  %14 = icmp eq i16 %11, %13
  br i1 %14, label %b5, label %b6

b5:
  %15 = getelementptr i8, ptr addrspace(1) %1, i16 2
  store ptr addrspace(1) %15, ptr %6, !tbaa !2
  %16 = load i16, ptr addrspace(1) %1
  %17 = load ptr addrspace(1), ptr %6, !tbaa !2
  %18 = call addrspace(1) i32 @LL$READ(i16 %16, ptr addrspace(1) %17, i16 128)
  store i32 %18, ptr %5, !tbaa !2
  %19 = load i32, ptr %5, !tbaa !2
  %20 = icmp slt i32 %19, 0
  br i1 %20, label %b8, label %b9

b6:
  br label %b7

b7:
  %21 = getelementptr i8, ptr addrspace(1) %1, i16 2
  %22 = getelementptr i8, ptr addrspace(1) %1, i16 130
  %23 = load i16, ptr addrspace(1) %22
  %24 = icmp ult i16 %23, 128
  br i1 %24, label %b18, label %b17, !prof !17

b8:
  %25 = load i32, ptr %5, !tbaa !2
  %26 = trunc i32 %25 to i16
  %27 = call cc 1005 addrspace(1) i32 @std.io.error(i16 %26)
  %28 = addrspacecast ptr %4 to ptr addrspace(1)
  store i32 %27, ptr addrspace(1) %28, !tbaa !2
  store i8 1, ptr addrspace(1) %0
  %29 = getelementptr i8, ptr addrspace(1) %0, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %29, ptr %4, i16 4, i1 false)
  %30 = load ptr, ptr %8, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %30)
  ret void

b9:
  br label %b10

b10:
  %31 = load i32, ptr %5, !tbaa !2
  %32 = icmp eq i32 %31, 0
  br i1 %32, label %b11, label %b12

b11:
  %33 = load i8, ptr %7, !tbaa !2, !range !9
  %34 = icmp ne i8 %33, 0
  br i1 %34, label %b14, label %b15

b12:
  br label %b13

b13:
  %35 = getelementptr i8, ptr addrspace(1) %1, i16 130
  store i16 0, ptr addrspace(1) %35
  %36 = load i32, ptr %5, !tbaa !2
  %37 = trunc i32 %36 to i16
  %38 = getelementptr i8, ptr addrspace(1) %1, i16 132
  store i16 %37, ptr addrspace(1) %38
  br label %b7

b14:
  %39 = load ptr, ptr %8, !tbaa !2
  store ptr null, ptr %8, !tbaa !2
  store i16 0, ptr %3, !tbaa !2
  %40 = getelementptr inbounds i8, ptr %3, i16 2
  store ptr %39, ptr %40, !tbaa !2
  br label %b16

b15:
  store i32 1, ptr %3, !tbaa !2
  br label %b16

b16:
  store i8 0, ptr addrspace(1) %0
  %41 = getelementptr i8, ptr addrspace(1) %0, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %41, ptr %3, i16 4, i1 false)
  %42 = load ptr, ptr %8, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %42)
  ret void

b17:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b18:
  %43 = getelementptr inbounds i8, ptr addrspace(1) %21, i16 %23
  %44 = load i8, ptr addrspace(1) %43
  store i8 %44, ptr %2, !tbaa !2
  %45 = getelementptr i8, ptr addrspace(1) %1, i16 130
  %46 = load i16, ptr addrspace(1) %45
  %47 = add i16 %46, 1
  %48 = getelementptr i8, ptr addrspace(1) %1, i16 130
  store i16 %47, ptr addrspace(1) %48
  store i8 1, ptr %7, !tbaa !2
  %49 = load i8, ptr %2, !tbaa !2
  %50 = zext i8 %49 to i16
  %51 = icmp eq i16 %50, 10
  br i1 %51, label %b19, label %b20

b19:
  %52 = load ptr, ptr %8, !tbaa !2
  store ptr null, ptr %8, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  %53 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 0, ptr addrspace(1) %53
  %54 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr %52, ptr addrspace(1) %54
  %55 = load ptr, ptr %8, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %55)
  ret void

b20:
  br label %b21

b21:
  %56 = load i8, ptr %2, !tbaa !2
  %57 = zext i8 %56 to i16
  %58 = icmp ne i16 %57, 13
  br i1 %58, label %b22, label %b23

b22:
  %59 = load ptr, ptr %8, !tbaa !2
  %60 = getelementptr i8, ptr %59, i16 -4
  %61 = load i16, ptr %60
  %62 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %59, i16 1, i16 1)
  store ptr %62, ptr %8, !tbaa !2
  %63 = getelementptr inbounds i8, ptr %62, i16 %61
  %64 = load i8, ptr %2, !tbaa !2
  store i8 %64, ptr %63
  %65 = getelementptr i8, ptr %62, i16 -4
  %66 = load i16, ptr %65
  %67 = getelementptr inbounds i8, ptr %62, i16 %66
  store i8 0, ptr %67
  br label %b24

b23:
  br label %b24

b24:
  br label %b2
}

define internal cc 1005 void @std.io.File.drop(ptr addrspace(1) nonnull dereferenceable(134) noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = load i16, ptr addrspace(1) %0
  %2 = call addrspace(1) i16 @LL$CLOSE(i16 %1)
  ret void
}

define internal cc 1005 void @Log.create(ptr addrspace(1) %0, ptr %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i8
  %5 = alloca [8 x i8]
  %6 = alloca [136 x i8]
  %7 = alloca [134 x i8]
  %8 = alloca ptr
  store ptr %1, ptr %8, !tbaa !2
  %9 = addrspacecast ptr %6 to ptr addrspace(1)
  %10 = load ptr, ptr %8, !tbaa !2
  %11 = getelementptr i8, ptr %10, i16 -4
  %12 = load i16, ptr %11
  %13 = addrspacecast ptr %10 to ptr addrspace(1)
  store i16 %12, ptr %5, !tbaa !2
  %14 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %12, ptr %14, !tbaa !2
  %15 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %13, ptr %15, !tbaa !2
  %16 = addrspacecast ptr %5 to ptr addrspace(1)
  %17 = load i16, ptr addrspace(1) %16, !tbaa !2
  %18 = getelementptr i8, ptr addrspace(1) %16, i16 2
  %19 = load i16, ptr addrspace(1) %18, !tbaa !2
  %20 = getelementptr i8, ptr addrspace(1) %16, i16 4
  %21 = load ptr addrspace(1), ptr addrspace(1) %20, !tbaa !2
  call cc 1005 addrspace(1) void @std.io.File.create(ptr addrspace(1) %9, i16 %17, i16 %19, ptr addrspace(1) %21)
  %22 = load i8, ptr %6, !tbaa !2, !range !18
  %23 = icmp eq i8 %22, 1
  br i1 %23, label %b2, label %b3

b2:
  store i8 1, ptr addrspace(1) %0
  %24 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %25 = getelementptr inbounds i8, ptr %6, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %24, ptr %25, i16 4, i1 false)
  %26 = load ptr, ptr %8, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %26)
  ret void

b3:
  %27 = getelementptr inbounds i8, ptr %6, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %7, ptr %27, i16 134, i1 false)
  store i8 1, ptr %4, !tbaa !2
  %28 = load ptr, ptr %8, !tbaa !2
  store ptr null, ptr %8, !tbaa !2
  store i8 0, ptr %4, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  %29 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %28, ptr addrspace(1) %29
  %30 = getelementptr i8, ptr addrspace(1) %0, i16 4
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %30, ptr %7, i16 134, i1 false)
  store i16 0, ptr %7, !tbaa !2
  %31 = getelementptr inbounds i8, ptr %7, i16 2
  %32 = addrspacecast ptr %31 to ptr addrspace(1)
  store i16 0, ptr %3, !tbaa !2
  store i16 128, ptr %2, !tbaa !2
  br label %b4

b4:
  %33 = load i16, ptr %3, !tbaa !2
  %34 = load i16, ptr %2, !tbaa !2
  %35 = icmp slt i16 %33, %34
  br i1 %35, label %b5, label %b7

b5:
  %36 = load i16, ptr %3, !tbaa !2
  %37 = getelementptr inbounds i8, ptr addrspace(1) %32, i16 %36
  store i8 0, ptr addrspace(1) %37
  br label %b6

b6:
  %38 = load i16, ptr %3, !tbaa !2
  %39 = add nsw i16 %38, 1
  store i16 %39, ptr %3, !tbaa !2
  br label %b4

b7:
  %40 = getelementptr inbounds i8, ptr %7, i16 130
  store i16 0, ptr %40, !tbaa !2
  %41 = getelementptr inbounds i8, ptr %7, i16 132
  store i16 0, ptr %41, !tbaa !2
  %42 = getelementptr i8, ptr addrspace(1) %0, i16 138
  store i16 0, ptr addrspace(1) %42
  %43 = load i8, ptr %4, !tbaa !2, !range !10
  %44 = icmp ne i8 %43, 0
  br i1 %44, label %b9, label %b8

b8:
  %45 = load ptr, ptr %8, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %45)
  ret void

b9:
  %46 = addrspacecast ptr %7 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %46)
  br label %b8
}

define internal cc 1005 void @Log.write(ptr addrspace(1) nonnull dereferenceable(138) noalias nocapture %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca [8 x i8]
  %5 = alloca [6 x i8]
  %6 = alloca [6 x i8]
  %7 = alloca [8 x i8]
  store i16 %1, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %2, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %3, ptr %9, !tbaa !2
  %10 = addrspacecast ptr %7 to ptr addrspace(1)
  %11 = addrspacecast ptr %6 to ptr addrspace(1)
  %12 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %13 = load i16, ptr addrspace(1) %10, !tbaa !2
  %14 = getelementptr i8, ptr addrspace(1) %10, i16 2
  %15 = load i16, ptr addrspace(1) %14, !tbaa !2
  %16 = getelementptr i8, ptr addrspace(1) %10, i16 4
  %17 = load ptr addrspace(1), ptr addrspace(1) %16, !tbaa !2
  call cc 1005 addrspace(1) void @std.io.File.write(ptr addrspace(1) %11, ptr addrspace(1) %12, i16 %13, i16 %15, ptr addrspace(1) %17)
  %18 = addrspacecast ptr %5 to ptr addrspace(1)
  %19 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %20 = getelementptr i8, ptr @$str2, i16 6
  %21 = getelementptr i8, ptr %20, i16 -4
  %22 = load i16, ptr %21
  %23 = addrspacecast ptr %20 to ptr addrspace(1)
  store i16 %22, ptr %4, !tbaa !2
  %24 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %22, ptr %24, !tbaa !2
  %25 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %23, ptr %25, !tbaa !2
  %26 = addrspacecast ptr %4 to ptr addrspace(1)
  %27 = load i16, ptr addrspace(1) %26, !tbaa !2
  %28 = getelementptr i8, ptr addrspace(1) %26, i16 2
  %29 = load i16, ptr addrspace(1) %28, !tbaa !2
  %30 = getelementptr i8, ptr addrspace(1) %26, i16 4
  %31 = load ptr addrspace(1), ptr addrspace(1) %30, !tbaa !2
  call cc 1005 addrspace(1) void @std.io.File.write(ptr addrspace(1) %18, ptr addrspace(1) %19, i16 %27, i16 %29, ptr addrspace(1) %31)
  %32 = getelementptr i8, ptr addrspace(1) %0, i16 136
  %33 = load i16, ptr addrspace(1) %32
  %34 = add i16 %33, 1
  %35 = getelementptr i8, ptr addrspace(1) %0, i16 136
  store i16 %34, ptr addrspace(1) %35
  ret void
}

define internal cc 1005 void @Log.drop(ptr addrspace(1) nonnull dereferenceable(138) noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = getelementptr i8, ptr @$str3, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %1)
  %2 = load ptr, ptr addrspace(1) %0
  call cc 1005 addrspace(1) void @N$PS(ptr %2)
  %3 = getelementptr i8, ptr @$str4, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %3)
  %4 = getelementptr i8, ptr addrspace(1) %0, i16 136
  %5 = load i16, ptr addrspace(1) %4
  call cc 1005 addrspace(1) void @N$PU2(i16 %5)
  %6 = getelementptr i8, ptr @$str5, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %6)
  call cc 1005 addrspace(1) void @N$PN()
  ret void
}

define internal cc 1005 void @keep_open(ptr addrspace(1) %0, ptr addrspace(1) noalias %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i8
  store i8 1, ptr %4, !tbaa !2
  store i8 0, ptr %4, !tbaa !2
  call void @llvm.memcpy.p1.p1.i16(ptr addrspace(1) %0, ptr addrspace(1) %1, i16 138, i1 false)
  store ptr null, ptr addrspace(1) %1
  %5 = getelementptr i8, ptr addrspace(1) %1, i16 2
  store i16 0, ptr addrspace(1) %5
  %6 = getelementptr i8, ptr addrspace(1) %1, i16 4
  store i16 0, ptr %3, !tbaa !2
  store i16 128, ptr %2, !tbaa !2
  br label %b2

b2:
  %7 = load i16, ptr %3, !tbaa !2
  %8 = load i16, ptr %2, !tbaa !2
  %9 = icmp slt i16 %7, %8
  br i1 %9, label %b3, label %b5

b3:
  %10 = load i16, ptr %3, !tbaa !2
  %11 = getelementptr inbounds i8, ptr addrspace(1) %6, i16 %10
  store i8 0, ptr addrspace(1) %11
  br label %b4

b4:
  %12 = load i16, ptr %3, !tbaa !2
  %13 = add nsw i16 %12, 1
  store i16 %13, ptr %3, !tbaa !2
  br label %b2

b5:
  %14 = getelementptr i8, ptr addrspace(1) %1, i16 132
  store i16 0, ptr addrspace(1) %14
  %15 = getelementptr i8, ptr addrspace(1) %1, i16 134
  store i16 0, ptr addrspace(1) %15
  %16 = getelementptr i8, ptr addrspace(1) %1, i16 136
  store i16 0, ptr addrspace(1) %16
  %17 = load i8, ptr %4, !tbaa !2, !range !11
  %18 = icmp ne i8 %17, 0
  br i1 %18, label %b7, label %b6

b6:
  ret void

b7:
  call cc 1005 addrspace(1) void @Log.drop(ptr addrspace(1) %1)
  %19 = getelementptr i8, ptr addrspace(1) %1, i16 2
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %19)
  %20 = load ptr, ptr addrspace(1) %1
  call cc 1005 addrspace(1) void @N$BDRP(ptr %20)
  br label %b6
}

define internal cc 1005 void @$main(ptr addrspace(1) %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca [8 x i8]
  %2 = alloca i8
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca [138 x i8]
  %6 = alloca [138 x i8]
  %7 = alloca [138 x i8]
  %8 = alloca [8 x i8]
  %9 = alloca i8
  %10 = alloca [140 x i8]
  %11 = alloca [138 x i8]
  %12 = alloca [8 x i8]
  %13 = alloca i8
  %14 = alloca [140 x i8]
  %15 = alloca [138 x i8]
  %16 = addrspacecast ptr %14 to ptr addrspace(1)
  %17 = getelementptr i8, ptr @$str6, i16 6
  call cc 1005 addrspace(1) void @Log.create(ptr addrspace(1) %16, ptr %17)
  %18 = load i8, ptr %14, !tbaa !2, !range !19
  %19 = icmp eq i8 %18, 1
  br i1 %19, label %b2, label %b3

b2:
  store i8 1, ptr addrspace(1) %0
  %20 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %21 = getelementptr inbounds i8, ptr %14, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %20, ptr %21, i16 4, i1 false)
  ret void

b3:
  %22 = getelementptr inbounds i8, ptr %14, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %15, ptr %22, i16 138, i1 false)
  store i8 1, ptr %13, !tbaa !2
  %23 = addrspacecast ptr %15 to ptr addrspace(1)
  %24 = getelementptr i8, ptr @$str7, i16 6
  %25 = getelementptr i8, ptr %24, i16 -4
  %26 = load i16, ptr %25
  %27 = addrspacecast ptr %24 to ptr addrspace(1)
  store i16 %26, ptr %12, !tbaa !2
  %28 = getelementptr inbounds i8, ptr %12, i16 2
  store i16 %26, ptr %28, !tbaa !2
  %29 = getelementptr inbounds i8, ptr %12, i16 4
  store ptr addrspace(1) %27, ptr %29, !tbaa !2
  %30 = addrspacecast ptr %12 to ptr addrspace(1)
  %31 = load i16, ptr addrspace(1) %30, !tbaa !2
  %32 = getelementptr i8, ptr addrspace(1) %30, i16 2
  %33 = load i16, ptr addrspace(1) %32, !tbaa !2
  %34 = getelementptr i8, ptr addrspace(1) %30, i16 4
  %35 = load ptr addrspace(1), ptr addrspace(1) %34, !tbaa !2
  call cc 1005 addrspace(1) void @Log.write(ptr addrspace(1) %23, i16 %31, i16 %33, ptr addrspace(1) %35)
  %36 = addrspacecast ptr %10 to ptr addrspace(1)
  %37 = getelementptr i8, ptr @$str8, i16 6
  call cc 1005 addrspace(1) void @Log.create(ptr addrspace(1) %36, ptr %37)
  %38 = load i8, ptr %10, !tbaa !2, !range !19
  %39 = icmp eq i8 %38, 1
  br i1 %39, label %b4, label %b5

b4:
  store i8 1, ptr addrspace(1) %0
  %40 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %41 = getelementptr inbounds i8, ptr %10, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %40, ptr %41, i16 4, i1 false)
  %42 = load i8, ptr %13, !tbaa !2, !range !12
  %43 = icmp ne i8 %42, 0
  br i1 %43, label %b7, label %b6

b5:
  %44 = getelementptr inbounds i8, ptr %10, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %11, ptr %44, i16 138, i1 false)
  store i8 1, ptr %9, !tbaa !2
  %45 = addrspacecast ptr %11 to ptr addrspace(1)
  %46 = getelementptr i8, ptr @$str9, i16 6
  %47 = getelementptr i8, ptr %46, i16 -4
  %48 = load i16, ptr %47
  %49 = addrspacecast ptr %46 to ptr addrspace(1)
  store i16 %48, ptr %8, !tbaa !2
  %50 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 %48, ptr %50, !tbaa !2
  %51 = getelementptr inbounds i8, ptr %8, i16 4
  store ptr addrspace(1) %49, ptr %51, !tbaa !2
  %52 = addrspacecast ptr %8 to ptr addrspace(1)
  %53 = load i16, ptr addrspace(1) %52, !tbaa !2
  %54 = getelementptr i8, ptr addrspace(1) %52, i16 2
  %55 = load i16, ptr addrspace(1) %54, !tbaa !2
  %56 = getelementptr i8, ptr addrspace(1) %52, i16 4
  %57 = load ptr addrspace(1), ptr addrspace(1) %56, !tbaa !2
  call cc 1005 addrspace(1) void @Log.write(ptr addrspace(1) %45, i16 %53, i16 %55, ptr addrspace(1) %57)
  %58 = load i8, ptr %9, !tbaa !2, !range !13
  %59 = icmp ne i8 %58, 0
  br i1 %59, label %b9, label %b8

b6:
  ret void

b7:
  %60 = addrspacecast ptr %15 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Log.drop(ptr addrspace(1) %60)
  %61 = getelementptr inbounds i8, ptr %15, i16 2
  %62 = addrspacecast ptr %61 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %62)
  %63 = load ptr, ptr %15, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %63)
  br label %b6

b8:
  %64 = addrspacecast ptr %6 to ptr addrspace(1)
  store i8 0, ptr %13, !tbaa !2
  call void @llvm.memcpy.p0.p0.i16(ptr %5, ptr %15, i16 138, i1 false)
  store ptr null, ptr %15, !tbaa !2
  %65 = getelementptr inbounds i8, ptr %15, i16 2
  store i16 0, ptr %65, !tbaa !2
  %66 = getelementptr inbounds i8, ptr %15, i16 4
  %67 = addrspacecast ptr %66 to ptr addrspace(1)
  store i16 0, ptr %4, !tbaa !2
  store i16 128, ptr %3, !tbaa !2
  br label %b10

b9:
  %68 = addrspacecast ptr %11 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Log.drop(ptr addrspace(1) %68)
  %69 = getelementptr inbounds i8, ptr %11, i16 2
  %70 = addrspacecast ptr %69 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %70)
  %71 = load ptr, ptr %11, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %71)
  br label %b8

b10:
  %72 = load i16, ptr %4, !tbaa !2
  %73 = load i16, ptr %3, !tbaa !2
  %74 = icmp slt i16 %72, %73
  br i1 %74, label %b11, label %b13

b11:
  %75 = load i16, ptr %4, !tbaa !2
  %76 = getelementptr inbounds i8, ptr addrspace(1) %67, i16 %75
  store i8 0, ptr addrspace(1) %76
  br label %b12

b12:
  %77 = load i16, ptr %4, !tbaa !2
  %78 = add nsw i16 %77, 1
  store i16 %78, ptr %4, !tbaa !2
  br label %b10

b13:
  %79 = getelementptr inbounds i8, ptr %15, i16 132
  store i16 0, ptr %79, !tbaa !2
  %80 = getelementptr inbounds i8, ptr %15, i16 134
  store i16 0, ptr %80, !tbaa !2
  %81 = getelementptr inbounds i8, ptr %15, i16 136
  store i16 0, ptr %81, !tbaa !2
  %82 = addrspacecast ptr %5 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @keep_open(ptr addrspace(1) %64, ptr addrspace(1) %82)
  call void @llvm.memcpy.p0.p0.i16(ptr %7, ptr %6, i16 138, i1 false)
  store i8 1, ptr %2, !tbaa !2
  %83 = addrspacecast ptr %7 to ptr addrspace(1)
  %84 = getelementptr i8, ptr @$str10, i16 6
  %85 = getelementptr i8, ptr %84, i16 -4
  %86 = load i16, ptr %85
  %87 = addrspacecast ptr %84 to ptr addrspace(1)
  store i16 %86, ptr %1, !tbaa !2
  %88 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 %86, ptr %88, !tbaa !2
  %89 = getelementptr inbounds i8, ptr %1, i16 4
  store ptr addrspace(1) %87, ptr %89, !tbaa !2
  %90 = addrspacecast ptr %1 to ptr addrspace(1)
  %91 = load i16, ptr addrspace(1) %90, !tbaa !2
  %92 = getelementptr i8, ptr addrspace(1) %90, i16 2
  %93 = load i16, ptr addrspace(1) %92, !tbaa !2
  %94 = getelementptr i8, ptr addrspace(1) %90, i16 4
  %95 = load ptr addrspace(1), ptr addrspace(1) %94, !tbaa !2
  call cc 1005 addrspace(1) void @Log.write(ptr addrspace(1) %83, i16 %91, i16 %93, ptr addrspace(1) %95)
  %96 = getelementptr i8, ptr @$str11, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %96)
  call cc 1005 addrspace(1) void @N$PN()
  store i8 0, ptr addrspace(1) %0
  %97 = load i8, ptr %2, !tbaa !2, !range !14
  %98 = icmp ne i8 %97, 0
  br i1 %98, label %b15, label %b14

b14:
  %99 = load i8, ptr %13, !tbaa !2, !range !15
  %100 = icmp ne i8 %99, 0
  br i1 %100, label %b17, label %b16

b15:
  %101 = addrspacecast ptr %7 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Log.drop(ptr addrspace(1) %101)
  %102 = getelementptr inbounds i8, ptr %7, i16 2
  %103 = addrspacecast ptr %102 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %103)
  %104 = load ptr, ptr %7, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %104)
  br label %b14

b16:
  ret void

b17:
  %105 = addrspacecast ptr %15 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Log.drop(ptr addrspace(1) %105)
  %106 = getelementptr inbounds i8, ptr %15, i16 2
  %107 = addrspacecast ptr %106 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %107)
  %108 = load ptr, ptr %15, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %108)
  br label %b16
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [6 x i8]
  %1 = addrspacecast ptr %0 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @$main(ptr addrspace(1) %1)
  %2 = load i8, ptr %0, !tbaa !2, !range !20
  %3 = icmp eq i8 %2, 0
  br i1 %3, label %b4, label %b3

b3:
  ret i16 1

b4:
  ret i16 0
}

declare i32 @LL$WRITE_FILE(i16, ptr addrspace(1), i16) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare i16 @LL$CREATE(ptr addrspace(1)) addrspace(1)

declare i16 @LL$OPEN(ptr addrspace(1), i8) addrspace(1)

declare i32 @LL$READ(i16, ptr addrspace(1), i16) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare i16 @LL$CLOSE(i16) addrspace(1)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.memcpy.p1.p1.i16(ptr addrspace(1) noalias nocapture writeonly, ptr addrspace(1) noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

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
!16 = !{!"branch_weights", i32 1, i32 1048575}
!17 = !{!"branch_weights", i32 1048575, i32 1}
!18 = !{i8 0, i8 2}
!19 = !{i8 0, i8 2}
!20 = !{i8 0, i8 2}
