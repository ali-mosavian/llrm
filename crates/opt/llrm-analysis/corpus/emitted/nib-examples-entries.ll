target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [17 x i8] c"\08\00\0A\00\0A\00VALUES.DAT\00"
@$str3 = internal constant [17 x i8] c"\08\00\0A\00\0A\00no entries\00"
@$str4 = internal constant [13 x i8] c"\08\00\06\00\06\00first=\00"
@$str5 = internal constant [19 x i8] c"\08\00\0C\00\0C\00, remaining=\00"
@$str6 = internal constant [24 x i8] c"\08\00\11\00\11\00 positive, width=\00"
@$str7 = internal constant [12 x i8] c"\08\00\05\00\05\00width\00"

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
  br i1 %21, label %b11, label %b9, !prof !21

b6:
  %22 = load i16, ptr %5, !tbaa !2
  %23 = icmp ult i16 %22, 80
  br i1 %23, label %b10, label %b9, !prof !21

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
  br i1 %24, label %b18, label %b17, !prof !21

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

define internal cc 1005 void @parse(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3, i16 %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca i16
  %6 = alloca [8 x i8]
  %7 = alloca i8
  %8 = alloca i16
  %9 = alloca i16
  %10 = alloca i16
  %11 = alloca i8
  %12 = alloca i8
  %13 = alloca i16
  %14 = alloca [8 x i8]
  store i16 %1, ptr %14, !tbaa !2
  %15 = getelementptr inbounds i8, ptr %14, i16 2
  store i16 %2, ptr %15, !tbaa !2
  %16 = getelementptr inbounds i8, ptr %14, i16 4
  store ptr addrspace(1) %3, ptr %16, !tbaa !2
  %17 = addrspacecast ptr %14 to ptr addrspace(1)
  store i16 0, ptr %13, !tbaa !2
  br label %b2

b2:
  %18 = load i16, ptr %13, !tbaa !2
  %19 = load i16, ptr addrspace(1) %17
  %20 = icmp ult i16 %18, %19
  br i1 %20, label %b5, label %b4

b3:
  %21 = load i16, ptr %13, !tbaa !2
  %22 = add i16 %21, 1
  store i16 %22, ptr %13, !tbaa !2
  br label %b2

b4:
  %23 = load i16, ptr %13, !tbaa !2
  %24 = add i16 %23, 1
  %25 = load i16, ptr addrspace(1) %17
  %26 = icmp ult i16 %24, %25
  %27 = zext i1 %26 to i8
  store i8 %27, ptr %12, !tbaa !2
  br i1 %26, label %b8, label %b9

b5:
  %28 = load i16, ptr %13, !tbaa !2
  %29 = load i16, ptr addrspace(1) %17, !tbaa !2
  %30 = icmp ult i16 %28, %29
  br i1 %30, label %b7, label %b6, !prof !21

b6:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b7:
  %31 = getelementptr i8, ptr addrspace(1) %17, i16 4
  %32 = load ptr addrspace(1), ptr addrspace(1) %31, !tbaa !2
  %33 = getelementptr inbounds i8, ptr addrspace(1) %32, i16 %28
  %34 = load i8, ptr addrspace(1) %33
  %35 = icmp ne i8 %34, 61
  br i1 %35, label %b3, label %b4

b8:
  %36 = load i16, ptr %13, !tbaa !2
  %37 = add i16 %36, 1
  %38 = load i16, ptr addrspace(1) %17, !tbaa !2
  %39 = icmp ult i16 %37, %38
  br i1 %39, label %b10, label %b6, !prof !21

b9:
  %40 = load i8, ptr %12, !tbaa !2, !range !10
  store i8 %40, ptr %11, !tbaa !2
  %41 = load i8, ptr %11, !tbaa !2, !range !11
  %42 = icmp ne i8 %41, 0
  br i1 %42, label %b11, label %b12

b10:
  %43 = getelementptr i8, ptr addrspace(1) %17, i16 4
  %44 = load ptr addrspace(1), ptr addrspace(1) %43, !tbaa !2
  %45 = getelementptr inbounds i8, ptr addrspace(1) %44, i16 %37
  %46 = load i8, ptr addrspace(1) %45
  %47 = icmp eq i8 %46, 45
  %48 = zext i1 %47 to i8
  store i8 %48, ptr %12, !tbaa !2
  br label %b9

b11:
  %49 = load i16, ptr %13, !tbaa !2
  %50 = add i16 %49, 2
  store i16 %50, ptr %10, !tbaa !2
  br label %b13

b12:
  %51 = load i16, ptr %13, !tbaa !2
  %52 = add i16 %51, 1
  store i16 %52, ptr %10, !tbaa !2
  br label %b13

b13:
  %53 = load i16, ptr %10, !tbaa !2
  store i16 %53, ptr %9, !tbaa !2
  %54 = load i16, ptr %13, !tbaa !2
  %55 = icmp eq i16 %54, 0
  br i1 %55, label %b14, label %b17

b14:
  store i8 1, ptr addrspace(1) %0
  %56 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 2, ptr addrspace(1) %56
  %57 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store i16 %4, ptr addrspace(1) %57
  ret void

b15:
  br label %b16

b16:
  store i16 0, ptr %8, !tbaa !2
  br label %b18

b17:
  %58 = load i16, ptr %9, !tbaa !2
  %59 = load i16, ptr addrspace(1) %17
  %60 = icmp uge i16 %58, %59
  br i1 %60, label %b14, label %b15

b18:
  %61 = load i16, ptr %9, !tbaa !2
  %62 = load i16, ptr addrspace(1) %17
  %63 = icmp ult i16 %61, %62
  br i1 %63, label %b19, label %b20

b19:
  %64 = load i16, ptr %9, !tbaa !2
  %65 = load i16, ptr addrspace(1) %17, !tbaa !2
  %66 = icmp ult i16 %64, %65
  br i1 %66, label %b21, label %b6, !prof !21

b20:
  %67 = getelementptr i8, ptr addrspace(1) %17, i16 4
  %68 = load ptr addrspace(1), ptr addrspace(1) %67, !tbaa !2
  %69 = load i16, ptr addrspace(1) %17, !tbaa !2
  %70 = load i16, ptr %13, !tbaa !2
  %71 = icmp ule i16 %70, %69
  br i1 %71, label %b26, label %b6, !prof !21

b21:
  %72 = getelementptr i8, ptr addrspace(1) %17, i16 4
  %73 = load ptr addrspace(1), ptr addrspace(1) %72, !tbaa !2
  %74 = getelementptr inbounds i8, ptr addrspace(1) %73, i16 %64
  %75 = load i8, ptr addrspace(1) %74
  store i8 %75, ptr %7, !tbaa !2
  %76 = load i8, ptr %7, !tbaa !2
  %77 = icmp ult i8 %76, 48
  br i1 %77, label %b22, label %b25

b22:
  store i8 1, ptr addrspace(1) %0
  %78 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 2, ptr addrspace(1) %78
  %79 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store i16 %4, ptr addrspace(1) %79
  ret void

b23:
  br label %b24

b24:
  %80 = load i16, ptr %8, !tbaa !2
  %81 = mul i16 %80, 10
  %82 = load i8, ptr %7, !tbaa !2
  %83 = zext i8 %82 to i16
  %84 = sub i16 %83, 48
  %85 = add i16 %81, %84
  store i16 %85, ptr %8, !tbaa !2
  %86 = load i16, ptr %9, !tbaa !2
  %87 = add i16 %86, 1
  store i16 %87, ptr %9, !tbaa !2
  br label %b18

b25:
  %88 = load i8, ptr %7, !tbaa !2
  %89 = icmp ugt i8 %88, 57
  br i1 %89, label %b22, label %b23

b26:
  %90 = icmp ule i16 0, %70
  br i1 %90, label %b27, label %b6, !prof !21

b27:
  store i16 %70, ptr %6, !tbaa !2
  %91 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %70, ptr %91, !tbaa !2
  %92 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %68, ptr %92, !tbaa !2
  %93 = addrspacecast ptr %6 to ptr addrspace(1)
  %94 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %93)
  %95 = load i8, ptr %11, !tbaa !2, !range !12
  %96 = icmp ne i8 %95, 0
  br i1 %96, label %b28, label %b29

b28:
  %97 = load i16, ptr %8, !tbaa !2
  %98 = sub i16 0, %97
  store i16 %98, ptr %5, !tbaa !2
  br label %b30

b29:
  %99 = load i16, ptr %8, !tbaa !2
  store i16 %99, ptr %5, !tbaa !2
  br label %b30

b30:
  %100 = load i16, ptr %5, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  %101 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %94, ptr addrspace(1) %101
  %102 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store i16 %100, ptr addrspace(1) %102
  ret void
}

define internal cc 1005 void @load_entries(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca [8 x i8]
  %7 = alloca [6 x i8]
  %8 = alloca [4 x i8]
  %9 = alloca ptr
  %10 = alloca ptr
  %11 = alloca [6 x i8]
  %12 = alloca i16
  %13 = alloca ptr
  %14 = alloca i8
  %15 = alloca i16
  %16 = alloca i16
  %17 = alloca [134 x i8]
  %18 = alloca i8
  %19 = alloca [134 x i8]
  %20 = alloca [136 x i8]
  %21 = alloca [8 x i8]
  store i16 %1, ptr %21, !tbaa !2
  %22 = getelementptr inbounds i8, ptr %21, i16 2
  store i16 %2, ptr %22, !tbaa !2
  %23 = getelementptr inbounds i8, ptr %21, i16 4
  store ptr addrspace(1) %3, ptr %23, !tbaa !2
  %24 = addrspacecast ptr %21 to ptr addrspace(1)
  %25 = addrspacecast ptr %20 to ptr addrspace(1)
  %26 = load i16, ptr addrspace(1) %24, !tbaa !2
  %27 = getelementptr i8, ptr addrspace(1) %24, i16 2
  %28 = load i16, ptr addrspace(1) %27, !tbaa !2
  %29 = getelementptr i8, ptr addrspace(1) %24, i16 4
  %30 = load ptr addrspace(1), ptr addrspace(1) %29, !tbaa !2
  call cc 1005 addrspace(1) void @std.io.File.open(ptr addrspace(1) %25, i16 %26, i16 %28, ptr addrspace(1) %30, i8 zeroext 0)
  %31 = load i8, ptr %20, !tbaa !2, !range !22
  %32 = icmp eq i8 %31, 0
  br i1 %32, label %b4, label %b3

b3:
  %33 = load i8, ptr %20, !tbaa !2, !range !22
  %34 = icmp eq i8 %33, 1
  br i1 %34, label %b51, label %b50

b4:
  %35 = getelementptr inbounds i8, ptr %20, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %19, ptr %35, i16 134, i1 false)
  store i8 1, ptr %18, !tbaa !2
  store i8 0, ptr %18, !tbaa !2
  call void @llvm.memcpy.p0.p0.i16(ptr %17, ptr %19, i16 134, i1 false)
  store i16 0, ptr %19, !tbaa !2
  %36 = getelementptr inbounds i8, ptr %19, i16 2
  %37 = addrspacecast ptr %36 to ptr addrspace(1)
  store i16 0, ptr %16, !tbaa !2
  store i16 128, ptr %15, !tbaa !2
  br label %b5

b5:
  %38 = load i16, ptr %16, !tbaa !2
  %39 = load i16, ptr %15, !tbaa !2
  %40 = icmp slt i16 %38, %39
  br i1 %40, label %b6, label %b8

b6:
  %41 = load i16, ptr %16, !tbaa !2
  %42 = getelementptr inbounds i8, ptr addrspace(1) %37, i16 %41
  store i8 0, ptr addrspace(1) %42
  br label %b7

b7:
  %43 = load i16, ptr %16, !tbaa !2
  %44 = add nsw i16 %43, 1
  store i16 %44, ptr %16, !tbaa !2
  br label %b5

b8:
  %45 = getelementptr inbounds i8, ptr %19, i16 130
  store i16 0, ptr %45, !tbaa !2
  %46 = getelementptr inbounds i8, ptr %19, i16 132
  store i16 0, ptr %46, !tbaa !2
  store i8 1, ptr %14, !tbaa !2
  %47 = getelementptr i8, ptr @$str1, i16 6
  store ptr %47, ptr %13, !tbaa !2
  store i16 0, ptr %12, !tbaa !2
  %48 = addrspacecast ptr %17 to ptr addrspace(1)
  br label %b10

b9:
  %49 = load ptr, ptr %13, !tbaa !2
  store ptr null, ptr %13, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  %50 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %49, ptr addrspace(1) %50
  %51 = load ptr, ptr %13, !tbaa !2
  %52 = icmp ne ptr %51, null
  br i1 %52, label %b42, label %b41

b10:
  br label %b11

b11:
  %53 = addrspacecast ptr %11 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.read_line(ptr addrspace(1) %53, ptr addrspace(1) %48)
  %54 = load i8, ptr %11, !tbaa !2, !range !22
  %55 = icmp eq i8 %54, 0
  br i1 %55, label %b15, label %b14

b13:
  br label %b10

b14:
  %56 = load i8, ptr %11, !tbaa !2, !range !22
  %57 = icmp eq i8 %56, 0
  br i1 %57, label %b34, label %b33

b15:
  %58 = getelementptr inbounds i8, ptr %11, i16 2
  %59 = load i8, ptr %58, !tbaa !2, !range !22
  %60 = icmp eq i8 %59, 0
  br i1 %60, label %b16, label %b14

b16:
  %61 = getelementptr inbounds i8, ptr %11, i16 4
  %62 = load ptr, ptr %61, !tbaa !2
  %63 = getelementptr inbounds i8, ptr %11, i16 4
  %64 = load ptr, ptr %63, !tbaa !2
  store ptr %64, ptr %10, !tbaa !2
  %65 = load ptr, ptr %10, !tbaa !2
  store ptr null, ptr %10, !tbaa !2
  store ptr %65, ptr %9, !tbaa !2
  %66 = load i16, ptr %12, !tbaa !2
  %67 = add i16 %66, 1
  store i16 %67, ptr %12, !tbaa !2
  %68 = load ptr, ptr %9, !tbaa !2
  %69 = getelementptr i8, ptr %68, i16 -4
  %70 = load i16, ptr %69
  %71 = icmp eq i16 %70, 0
  br i1 %71, label %b19, label %b18

b17:
  %72 = load ptr, ptr %10, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %72)
  br label %b13

b18:
  %73 = addrspacecast ptr %7 to ptr addrspace(1)
  %74 = load ptr, ptr %9, !tbaa !2
  %75 = getelementptr i8, ptr %74, i16 -4
  %76 = load i16, ptr %75
  %77 = addrspacecast ptr %74 to ptr addrspace(1)
  store i16 %76, ptr %6, !tbaa !2
  %78 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %76, ptr %78, !tbaa !2
  %79 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %77, ptr %79, !tbaa !2
  %80 = addrspacecast ptr %6 to ptr addrspace(1)
  %81 = load i16, ptr addrspace(1) %80, !tbaa !2
  %82 = getelementptr i8, ptr addrspace(1) %80, i16 2
  %83 = load i16, ptr addrspace(1) %82, !tbaa !2
  %84 = getelementptr i8, ptr addrspace(1) %80, i16 4
  %85 = load ptr addrspace(1), ptr addrspace(1) %84, !tbaa !2
  %86 = load i16, ptr %12, !tbaa !2
  call cc 1005 addrspace(1) void @parse(ptr addrspace(1) %73, i16 %81, i16 %83, ptr addrspace(1) %85, i16 %86)
  %87 = load i8, ptr %7, !tbaa !2, !range !22
  %88 = icmp eq i8 %87, 1
  br i1 %88, label %b21, label %b22

b19:
  br label %b20

b20:
  %89 = load ptr, ptr %9, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %89)
  br label %b17

b21:
  store i8 1, ptr addrspace(1) %0
  %90 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %91 = getelementptr inbounds i8, ptr %7, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %90, ptr %91, i16 4, i1 false)
  %92 = load ptr, ptr %9, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %92)
  %93 = load ptr, ptr %10, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %93)
  %94 = load ptr, ptr %13, !tbaa !2
  %95 = icmp ne ptr %94, null
  br i1 %95, label %b24, label %b23

b22:
  %96 = getelementptr inbounds i8, ptr %7, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %8, ptr %96, i16 4, i1 false)
  %97 = load ptr, ptr %13, !tbaa !2
  %98 = getelementptr i8, ptr %97, i16 -4
  %99 = load i16, ptr %98
  %100 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %97, i16 1, i16 4)
  store ptr %100, ptr %13, !tbaa !2
  %101 = mul i16 %99, 4
  %102 = getelementptr inbounds i8, ptr %100, i16 %101
  call void @llvm.memcpy.p0.p0.i16(ptr %102, ptr %8, i16 4, i1 false)
  store ptr null, ptr %8, !tbaa !2
  %103 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 0, ptr %103, !tbaa !2
  %104 = load ptr, ptr %8, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %104)
  br label %b20

b23:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %94)
  %105 = load i8, ptr %14, !tbaa !2, !range !13
  %106 = icmp ne i8 %105, 0
  br i1 %106, label %b29, label %b28

b24:
  %107 = getelementptr i8, ptr %94, i16 -4
  %108 = load i16, ptr %107
  store i16 0, ptr %5, !tbaa !2
  br label %b25

b25:
  %109 = load i16, ptr %5, !tbaa !2
  %110 = icmp ult i16 %109, %108
  br i1 %110, label %b27, label %b26

b26:
  br label %b23

b27:
  %111 = mul i16 %109, 4
  %112 = getelementptr inbounds i8, ptr %94, i16 %111
  %113 = load ptr, ptr %112
  call cc 1005 addrspace(1) void @N$BDRP(ptr %113)
  %114 = add i16 %109, 1
  store i16 %114, ptr %5, !tbaa !2
  br label %b25

b28:
  %115 = load i8, ptr %18, !tbaa !2, !range !14
  %116 = icmp ne i8 %115, 0
  br i1 %116, label %b31, label %b30

b29:
  %117 = addrspacecast ptr %17 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %117)
  br label %b28

b30:
  ret void

b31:
  %118 = addrspacecast ptr %19 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %118)
  br label %b30

b33:
  br label %b9

b34:
  %119 = getelementptr inbounds i8, ptr %11, i16 2
  %120 = load i8, ptr %119, !tbaa !2, !range !22
  %121 = icmp eq i8 %120, 0
  br i1 %121, label %b36, label %b35

b35:
  br label %b33

b36:
  %122 = getelementptr inbounds i8, ptr %11, i16 4
  %123 = load ptr, ptr %122, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %123)
  br label %b35

b41:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %51)
  %124 = load i8, ptr %14, !tbaa !2, !range !15
  %125 = icmp ne i8 %124, 0
  br i1 %125, label %b47, label %b46

b42:
  %126 = getelementptr i8, ptr %51, i16 -4
  %127 = load i16, ptr %126
  store i16 0, ptr %4, !tbaa !2
  br label %b43

b43:
  %128 = load i16, ptr %4, !tbaa !2
  %129 = icmp ult i16 %128, %127
  br i1 %129, label %b45, label %b44

b44:
  br label %b41

b45:
  %130 = mul i16 %128, 4
  %131 = getelementptr inbounds i8, ptr %51, i16 %130
  %132 = load ptr, ptr %131
  call cc 1005 addrspace(1) void @N$BDRP(ptr %132)
  %133 = add i16 %128, 1
  store i16 %133, ptr %4, !tbaa !2
  br label %b43

b46:
  %134 = load i8, ptr %18, !tbaa !2, !range !16
  %135 = icmp ne i8 %134, 0
  br i1 %135, label %b49, label %b48

b47:
  %136 = addrspacecast ptr %17 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %136)
  br label %b46

b48:
  ret void

b49:
  %137 = addrspacecast ptr %19 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %137)
  br label %b48

b50:
  store i8 1, ptr addrspace(1) %0
  %138 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i32 1, ptr addrspace(1) %138
  ret void

b51:
  %139 = getelementptr inbounds i8, ptr %20, i16 2
  %140 = load i8, ptr %139, !tbaa !2, !range !23
  %141 = icmp eq i8 %140, 0
  br i1 %141, label %b52, label %b50

b52:
  store i8 1, ptr addrspace(1) %0
  %142 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i32 0, ptr addrspace(1) %142
  ret void
}

define internal cc 1005 void @$main(ptr addrspace(1) %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca [8 x i8]
  %5 = alloca [8 x i8]
  %6 = alloca i16
  %7 = alloca i8
  %8 = alloca i16
  %9 = alloca i16
  %10 = alloca [8 x i8]
  %11 = alloca ptr
  %12 = alloca [8 x i8]
  %13 = alloca [8 x i8]
  %14 = alloca ptr
  %15 = alloca [8 x i8]
  %16 = alloca [8 x i8]
  %17 = alloca i16
  %18 = alloca i8
  %19 = alloca i16
  %20 = alloca i16
  %21 = alloca [8 x i8]
  %22 = alloca ptr
  %23 = alloca i16
  %24 = alloca ptr
  %25 = alloca ptr
  %26 = alloca [8 x i8]
  %27 = alloca [6 x i8]
  %28 = addrspacecast ptr %27 to ptr addrspace(1)
  %29 = getelementptr i8, ptr @$str2, i16 6
  %30 = getelementptr i8, ptr %29, i16 -4
  %31 = load i16, ptr %30
  %32 = addrspacecast ptr %29 to ptr addrspace(1)
  store i16 %31, ptr %26, !tbaa !2
  %33 = getelementptr inbounds i8, ptr %26, i16 2
  store i16 %31, ptr %33, !tbaa !2
  %34 = getelementptr inbounds i8, ptr %26, i16 4
  store ptr addrspace(1) %32, ptr %34, !tbaa !2
  %35 = addrspacecast ptr %26 to ptr addrspace(1)
  %36 = load i16, ptr addrspace(1) %35, !tbaa !2
  %37 = getelementptr i8, ptr addrspace(1) %35, i16 2
  %38 = load i16, ptr addrspace(1) %37, !tbaa !2
  %39 = getelementptr i8, ptr addrspace(1) %35, i16 4
  %40 = load ptr addrspace(1), ptr addrspace(1) %39, !tbaa !2
  call cc 1005 addrspace(1) void @load_entries(ptr addrspace(1) %28, i16 %36, i16 %38, ptr addrspace(1) %40)
  %41 = load i8, ptr %27, !tbaa !2, !range !24
  %42 = icmp eq i8 %41, 1
  br i1 %42, label %b2, label %b3

b2:
  store i8 1, ptr addrspace(1) %0
  %43 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %44 = getelementptr inbounds i8, ptr %27, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %43, ptr %44, i16 4, i1 false)
  ret void

b3:
  %45 = getelementptr inbounds i8, ptr %27, i16 2
  %46 = load ptr, ptr %45, !tbaa !2
  store ptr %46, ptr %25, !tbaa !2
  %47 = getelementptr i8, ptr @$str1, i16 6
  store ptr %47, ptr %24, !tbaa !2
  %48 = load ptr, ptr %25, !tbaa !2
  %49 = getelementptr i8, ptr %48, i16 -4
  %50 = load i16, ptr %49
  store i16 0, ptr %23, !tbaa !2
  br label %b4

b4:
  %51 = load i16, ptr %23, !tbaa !2
  %52 = icmp ult i16 %51, %50
  br i1 %52, label %b5, label %b7

b5:
  %53 = mul i16 %51, 4
  %54 = getelementptr inbounds i8, ptr %48, i16 %53
  %55 = getelementptr i8, ptr %54, i16 2
  %56 = load i16, ptr %55
  %57 = icmp sgt i16 %56, 0
  br i1 %57, label %b8, label %b9

b6:
  %58 = load i16, ptr %23, !tbaa !2
  %59 = add i16 %58, 1
  store i16 %59, ptr %23, !tbaa !2
  br label %b4

b7:
  %60 = load ptr, ptr %24, !tbaa !2
  store ptr null, ptr %24, !tbaa !2
  store ptr %60, ptr %14, !tbaa !2
  %61 = load ptr, ptr %25, !tbaa !2
  %62 = getelementptr i8, ptr %61, i16 -4
  %63 = load i16, ptr %62
  %64 = addrspacecast ptr %61 to ptr addrspace(1)
  store i16 %63, ptr %13, !tbaa !2
  %65 = getelementptr inbounds i8, ptr %13, i16 2
  store i16 %63, ptr %65, !tbaa !2
  %66 = getelementptr inbounds i8, ptr %13, i16 4
  store ptr addrspace(1) %64, ptr %66, !tbaa !2
  %67 = addrspacecast ptr %13 to ptr addrspace(1)
  %68 = getelementptr i8, ptr addrspace(1) %67, i16 4
  %69 = load ptr addrspace(1), ptr addrspace(1) %68, !tbaa !2
  %70 = load i16, ptr addrspace(1) %67, !tbaa !2
  %71 = icmp eq i16 %70, 0
  br i1 %71, label %b35, label %b34

b8:
  %72 = load ptr, ptr %24, !tbaa !2
  %73 = call cc 1005 addrspace(1) ptr @N$DRES(ptr %72, i16 6)
  store ptr %73, ptr %24, !tbaa !2
  %74 = load ptr, ptr %54
  %75 = call cc 1005 addrspace(1) ptr @N$BCLN(ptr %74, i16 1)
  store ptr %75, ptr %22, !tbaa !2
  %76 = load ptr, ptr %22, !tbaa !2
  %77 = getelementptr i8, ptr %76, i16 -4
  %78 = load i16, ptr %77
  %79 = addrspacecast ptr %76 to ptr addrspace(1)
  store i16 %78, ptr %21, !tbaa !2
  %80 = getelementptr inbounds i8, ptr %21, i16 2
  store i16 %78, ptr %80, !tbaa !2
  %81 = getelementptr inbounds i8, ptr %21, i16 4
  store ptr addrspace(1) %79, ptr %81, !tbaa !2
  %82 = addrspacecast ptr %21 to ptr addrspace(1)
  %83 = load i16, ptr addrspace(1) %82, !tbaa !2
  %84 = getelementptr i8, ptr addrspace(1) %82, i16 2
  %85 = load i16, ptr addrspace(1) %84, !tbaa !2
  %86 = getelementptr i8, ptr addrspace(1) %82, i16 4
  %87 = load ptr addrspace(1), ptr addrspace(1) %86, !tbaa !2
  %88 = call cc 1005 addrspace(1) i16 @string.hash(i16 %83, i16 %85, ptr addrspace(1) %87)
  %89 = or i16 %88, 1
  store i16 %89, ptr %20, !tbaa !2
  store i16 0, ptr %19, !tbaa !2
  store i8 0, ptr %18, !tbaa !2
  %90 = getelementptr i8, ptr %73, i16 -4
  %91 = load i16, ptr %90
  %92 = icmp ne i16 %91, 0
  br i1 %92, label %b11, label %b12

b9:
  br label %b10

b10:
  br label %b6

b11:
  %93 = getelementptr i8, ptr %73, i16 -4
  %94 = load i16, ptr %93
  %95 = sub i16 %94, 1
  store i16 %95, ptr %17, !tbaa !2
  %96 = load i16, ptr %20, !tbaa !2
  %97 = load i16, ptr %17, !tbaa !2
  %98 = and i16 %96, %97
  store i16 %98, ptr %19, !tbaa !2
  br label %b14

b12:
  br label %b13

b13:
  %99 = load i8, ptr %18, !tbaa !2, !range !17
  %100 = icmp ne i8 %99, 0
  br i1 %100, label %b26, label %b25

b14:
  %101 = load i16, ptr %19, !tbaa !2
  %102 = getelementptr i8, ptr %73, i16 -4
  %103 = load i16, ptr %102
  %104 = icmp ult i16 %101, %103
  br i1 %104, label %b18, label %b17, !prof !21

b15:
  %105 = load i16, ptr %19, !tbaa !2
  %106 = getelementptr i8, ptr %73, i16 -4
  %107 = load i16, ptr %106
  %108 = icmp ult i16 %105, %107
  br i1 %108, label %b23, label %b17, !prof !21

b16:
  br label %b13

b17:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b18:
  %109 = mul i16 %101, 6
  %110 = getelementptr inbounds i8, ptr %73, i16 %109
  %111 = load i16, ptr %110
  %112 = icmp ne i16 %111, 0
  br i1 %112, label %b15, label %b16

b19:
  store i8 1, ptr %18, !tbaa !2
  br label %b16

b20:
  br label %b21

b21:
  %113 = load i16, ptr %19, !tbaa !2
  %114 = add i16 %113, 1
  %115 = load i16, ptr %17, !tbaa !2
  %116 = and i16 %114, %115
  store i16 %116, ptr %19, !tbaa !2
  br label %b14

b22:
  %117 = load i16, ptr %19, !tbaa !2
  %118 = getelementptr i8, ptr %73, i16 -4
  %119 = load i16, ptr %118
  %120 = icmp ult i16 %117, %119
  br i1 %120, label %b24, label %b17, !prof !21

b23:
  %121 = mul i16 %105, 6
  %122 = getelementptr inbounds i8, ptr %73, i16 %121
  %123 = load i16, ptr %122
  %124 = load i16, ptr %20, !tbaa !2
  %125 = icmp eq i16 %123, %124
  br i1 %125, label %b22, label %b20

b24:
  %126 = mul i16 %117, 6
  %127 = getelementptr inbounds i8, ptr %73, i16 %126
  %128 = getelementptr i8, ptr %127, i16 2
  %129 = load ptr, ptr %128
  %130 = getelementptr i8, ptr %129, i16 -4
  %131 = load i16, ptr %130
  %132 = addrspacecast ptr %129 to ptr addrspace(1)
  store i16 %131, ptr %16, !tbaa !2
  %133 = getelementptr inbounds i8, ptr %16, i16 2
  store i16 %131, ptr %133, !tbaa !2
  %134 = getelementptr inbounds i8, ptr %16, i16 4
  store ptr addrspace(1) %132, ptr %134, !tbaa !2
  %135 = addrspacecast ptr %16 to ptr addrspace(1)
  %136 = load i16, ptr addrspace(1) %135, !tbaa !2
  %137 = getelementptr i8, ptr addrspace(1) %135, i16 2
  %138 = load i16, ptr addrspace(1) %137, !tbaa !2
  %139 = getelementptr i8, ptr addrspace(1) %135, i16 4
  %140 = load ptr addrspace(1), ptr addrspace(1) %139, !tbaa !2
  %141 = load ptr, ptr %22, !tbaa !2
  %142 = getelementptr i8, ptr %141, i16 -4
  %143 = load i16, ptr %142
  %144 = addrspacecast ptr %141 to ptr addrspace(1)
  store i16 %143, ptr %15, !tbaa !2
  %145 = getelementptr inbounds i8, ptr %15, i16 2
  store i16 %143, ptr %145, !tbaa !2
  %146 = getelementptr inbounds i8, ptr %15, i16 4
  store ptr addrspace(1) %144, ptr %146, !tbaa !2
  %147 = addrspacecast ptr %15 to ptr addrspace(1)
  %148 = load i16, ptr addrspace(1) %147, !tbaa !2
  %149 = getelementptr i8, ptr addrspace(1) %147, i16 2
  %150 = load i16, ptr addrspace(1) %149, !tbaa !2
  %151 = getelementptr i8, ptr addrspace(1) %147, i16 4
  %152 = load ptr addrspace(1), ptr addrspace(1) %151, !tbaa !2
  %153 = call cc 1005 addrspace(1) i8 @string.eq(i16 %136, i16 %138, ptr addrspace(1) %140, i16 %148, i16 %150, ptr addrspace(1) %152)
  %154 = icmp ne i8 %153, 0
  br i1 %154, label %b19, label %b20

b25:
  %155 = load i16, ptr %19, !tbaa !2
  %156 = getelementptr i8, ptr %73, i16 -4
  %157 = load i16, ptr %156
  %158 = icmp ult i16 %155, %157
  br i1 %158, label %b28, label %b17, !prof !21

b26:
  br label %b27

b27:
  %159 = load i8, ptr %18, !tbaa !2, !range !18
  %160 = icmp ne i8 %159, 0
  br i1 %160, label %b31, label %b30

b28:
  %161 = mul i16 %155, 6
  %162 = getelementptr inbounds i8, ptr %73, i16 %161
  %163 = load i16, ptr %20, !tbaa !2
  store i16 %163, ptr %162
  %164 = load i16, ptr %19, !tbaa !2
  %165 = getelementptr i8, ptr %73, i16 -4
  %166 = load i16, ptr %165
  %167 = icmp ult i16 %164, %166
  br i1 %167, label %b29, label %b17, !prof !21

b29:
  %168 = mul i16 %164, 6
  %169 = getelementptr inbounds i8, ptr %73, i16 %168
  %170 = load ptr, ptr %22, !tbaa !2
  store ptr null, ptr %22, !tbaa !2
  %171 = getelementptr i8, ptr %169, i16 2
  %172 = load ptr, ptr %171
  call cc 1005 addrspace(1) void @N$BDRP(ptr %172)
  %173 = getelementptr i8, ptr %169, i16 2
  store ptr %170, ptr %173
  br label %b27

b30:
  %174 = getelementptr i8, ptr %73, i16 -2
  %175 = load i16, ptr %174
  %176 = add i16 %175, 1
  %177 = getelementptr i8, ptr %73, i16 -2
  store i16 %176, ptr %177
  br label %b31

b31:
  %178 = load i16, ptr %19, !tbaa !2
  %179 = getelementptr i8, ptr %73, i16 -4
  %180 = load i16, ptr %179
  %181 = icmp ult i16 %178, %180
  br i1 %181, label %b32, label %b17, !prof !21

b32:
  %182 = mul i16 %178, 6
  %183 = getelementptr inbounds i8, ptr %73, i16 %182
  %184 = getelementptr i8, ptr %54, i16 2
  %185 = load i16, ptr %184
  %186 = getelementptr i8, ptr %183, i16 4
  store i16 %185, ptr %186
  %187 = load ptr, ptr %22, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %187)
  br label %b10

b33:
  %188 = load ptr, ptr %14, !tbaa !2
  %189 = getelementptr i8, ptr %188, i16 -2
  %190 = load i16, ptr %189
  call cc 1005 addrspace(1) void @N$PU2(i16 %190)
  %191 = getelementptr i8, ptr @$str6, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %191)
  %192 = load ptr, ptr %14, !tbaa !2
  %193 = getelementptr i8, ptr @$str7, i16 6
  store ptr %193, ptr %11, !tbaa !2
  %194 = load ptr, ptr %11, !tbaa !2
  %195 = getelementptr i8, ptr %194, i16 -4
  %196 = load i16, ptr %195
  %197 = addrspacecast ptr %194 to ptr addrspace(1)
  store i16 %196, ptr %10, !tbaa !2
  %198 = getelementptr inbounds i8, ptr %10, i16 2
  store i16 %196, ptr %198, !tbaa !2
  %199 = getelementptr inbounds i8, ptr %10, i16 4
  store ptr addrspace(1) %197, ptr %199, !tbaa !2
  %200 = addrspacecast ptr %10 to ptr addrspace(1)
  %201 = load i16, ptr addrspace(1) %200, !tbaa !2
  %202 = getelementptr i8, ptr addrspace(1) %200, i16 2
  %203 = load i16, ptr addrspace(1) %202, !tbaa !2
  %204 = getelementptr i8, ptr addrspace(1) %200, i16 4
  %205 = load ptr addrspace(1), ptr addrspace(1) %204, !tbaa !2
  %206 = call cc 1005 addrspace(1) i16 @string.hash(i16 %201, i16 %203, ptr addrspace(1) %205)
  %207 = or i16 %206, 1
  store i16 %207, ptr %9, !tbaa !2
  store i16 0, ptr %8, !tbaa !2
  store i8 0, ptr %7, !tbaa !2
  %208 = getelementptr i8, ptr %192, i16 -4
  %209 = load i16, ptr %208
  %210 = icmp ne i16 %209, 0
  br i1 %210, label %b37, label %b38

b34:
  %211 = getelementptr inbounds i8, ptr addrspace(1) %69, i16 0
  %212 = getelementptr inbounds i8, ptr addrspace(1) %69, i16 4
  %213 = sub i16 %70, 1
  store i16 %213, ptr %12, !tbaa !2
  %214 = getelementptr inbounds i8, ptr %12, i16 2
  store i16 %213, ptr %214, !tbaa !2
  %215 = getelementptr inbounds i8, ptr %12, i16 4
  store ptr addrspace(1) %212, ptr %215, !tbaa !2
  %216 = addrspacecast ptr %12 to ptr addrspace(1)
  %217 = getelementptr i8, ptr @$str4, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %217)
  %218 = load ptr, ptr addrspace(1) %211
  call cc 1005 addrspace(1) void @N$PS(ptr %218)
  %219 = getelementptr i8, ptr @$str5, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %219)
  %220 = load i16, ptr addrspace(1) %216
  call cc 1005 addrspace(1) void @N$PU2(i16 %220)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b33

b35:
  %221 = getelementptr i8, ptr @$str3, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %221)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b33

b37:
  %222 = getelementptr i8, ptr %192, i16 -4
  %223 = load i16, ptr %222
  %224 = sub i16 %223, 1
  store i16 %224, ptr %6, !tbaa !2
  %225 = load i16, ptr %9, !tbaa !2
  %226 = load i16, ptr %6, !tbaa !2
  %227 = and i16 %225, %226
  store i16 %227, ptr %8, !tbaa !2
  br label %b40

b38:
  br label %b39

b39:
  %228 = load i8, ptr %7, !tbaa !2, !range !19
  %229 = icmp ne i8 %228, 0
  br i1 %229, label %b51, label %b50, !prof !21

b40:
  %230 = load i16, ptr %8, !tbaa !2
  %231 = getelementptr i8, ptr %192, i16 -4
  %232 = load i16, ptr %231
  %233 = icmp ult i16 %230, %232
  br i1 %233, label %b43, label %b17, !prof !21

b41:
  %234 = load i16, ptr %8, !tbaa !2
  %235 = getelementptr i8, ptr %192, i16 -4
  %236 = load i16, ptr %235
  %237 = icmp ult i16 %234, %236
  br i1 %237, label %b48, label %b17, !prof !21

b42:
  br label %b39

b43:
  %238 = mul i16 %230, 6
  %239 = getelementptr inbounds i8, ptr %192, i16 %238
  %240 = load i16, ptr %239
  %241 = icmp ne i16 %240, 0
  br i1 %241, label %b41, label %b42

b44:
  store i8 1, ptr %7, !tbaa !2
  br label %b42

b45:
  br label %b46

b46:
  %242 = load i16, ptr %8, !tbaa !2
  %243 = add i16 %242, 1
  %244 = load i16, ptr %6, !tbaa !2
  %245 = and i16 %243, %244
  store i16 %245, ptr %8, !tbaa !2
  br label %b40

b47:
  %246 = load i16, ptr %8, !tbaa !2
  %247 = getelementptr i8, ptr %192, i16 -4
  %248 = load i16, ptr %247
  %249 = icmp ult i16 %246, %248
  br i1 %249, label %b49, label %b17, !prof !21

b48:
  %250 = mul i16 %234, 6
  %251 = getelementptr inbounds i8, ptr %192, i16 %250
  %252 = load i16, ptr %251
  %253 = load i16, ptr %9, !tbaa !2
  %254 = icmp eq i16 %252, %253
  br i1 %254, label %b47, label %b45

b49:
  %255 = mul i16 %246, 6
  %256 = getelementptr inbounds i8, ptr %192, i16 %255
  %257 = getelementptr i8, ptr %256, i16 2
  %258 = load ptr, ptr %257
  %259 = getelementptr i8, ptr %258, i16 -4
  %260 = load i16, ptr %259
  %261 = addrspacecast ptr %258 to ptr addrspace(1)
  store i16 %260, ptr %5, !tbaa !2
  %262 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %260, ptr %262, !tbaa !2
  %263 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %261, ptr %263, !tbaa !2
  %264 = addrspacecast ptr %5 to ptr addrspace(1)
  %265 = load i16, ptr addrspace(1) %264, !tbaa !2
  %266 = getelementptr i8, ptr addrspace(1) %264, i16 2
  %267 = load i16, ptr addrspace(1) %266, !tbaa !2
  %268 = getelementptr i8, ptr addrspace(1) %264, i16 4
  %269 = load ptr addrspace(1), ptr addrspace(1) %268, !tbaa !2
  %270 = load ptr, ptr %11, !tbaa !2
  %271 = getelementptr i8, ptr %270, i16 -4
  %272 = load i16, ptr %271
  %273 = addrspacecast ptr %270 to ptr addrspace(1)
  store i16 %272, ptr %4, !tbaa !2
  %274 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %272, ptr %274, !tbaa !2
  %275 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %273, ptr %275, !tbaa !2
  %276 = addrspacecast ptr %4 to ptr addrspace(1)
  %277 = load i16, ptr addrspace(1) %276, !tbaa !2
  %278 = getelementptr i8, ptr addrspace(1) %276, i16 2
  %279 = load i16, ptr addrspace(1) %278, !tbaa !2
  %280 = getelementptr i8, ptr addrspace(1) %276, i16 4
  %281 = load ptr addrspace(1), ptr addrspace(1) %280, !tbaa !2
  %282 = call cc 1005 addrspace(1) i8 @string.eq(i16 %265, i16 %267, ptr addrspace(1) %269, i16 %277, i16 %279, ptr addrspace(1) %281)
  %283 = icmp ne i8 %282, 0
  br i1 %283, label %b44, label %b45

b50:
  call cc 1005 addrspace(1) void @N$EKEY()
  unreachable

b51:
  %284 = load i16, ptr %8, !tbaa !2
  %285 = getelementptr i8, ptr %192, i16 -4
  %286 = load i16, ptr %285
  %287 = icmp ult i16 %284, %286
  br i1 %287, label %b52, label %b17, !prof !21

b52:
  %288 = mul i16 %284, 6
  %289 = getelementptr inbounds i8, ptr %192, i16 %288
  %290 = getelementptr i8, ptr %289, i16 4
  %291 = load i16, ptr %290
  call cc 1005 addrspace(1) void @N$PI2(i16 %291)
  call cc 1005 addrspace(1) void @N$PN()
  store i8 0, ptr addrspace(1) %0
  %292 = load ptr, ptr %14, !tbaa !2
  %293 = icmp ne ptr %292, null
  br i1 %293, label %b54, label %b53

b53:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %292)
  %294 = load ptr, ptr %24, !tbaa !2
  %295 = icmp ne ptr %294, null
  br i1 %295, label %b59, label %b58

b54:
  %296 = getelementptr i8, ptr %292, i16 -4
  %297 = load i16, ptr %296
  store i16 0, ptr %3, !tbaa !2
  br label %b55

b55:
  %298 = load i16, ptr %3, !tbaa !2
  %299 = icmp ult i16 %298, %297
  br i1 %299, label %b57, label %b56

b56:
  br label %b53

b57:
  %300 = mul i16 %298, 6
  %301 = getelementptr inbounds i8, ptr %292, i16 %300
  %302 = getelementptr i8, ptr %301, i16 2
  %303 = load ptr, ptr %302
  call cc 1005 addrspace(1) void @N$BDRP(ptr %303)
  %304 = add i16 %298, 1
  store i16 %304, ptr %3, !tbaa !2
  br label %b55

b58:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %294)
  %305 = load ptr, ptr %25, !tbaa !2
  %306 = icmp ne ptr %305, null
  br i1 %306, label %b64, label %b63

b59:
  %307 = getelementptr i8, ptr %294, i16 -4
  %308 = load i16, ptr %307
  store i16 0, ptr %2, !tbaa !2
  br label %b60

b60:
  %309 = load i16, ptr %2, !tbaa !2
  %310 = icmp ult i16 %309, %308
  br i1 %310, label %b62, label %b61

b61:
  br label %b58

b62:
  %311 = mul i16 %309, 6
  %312 = getelementptr inbounds i8, ptr %294, i16 %311
  %313 = getelementptr i8, ptr %312, i16 2
  %314 = load ptr, ptr %313
  call cc 1005 addrspace(1) void @N$BDRP(ptr %314)
  %315 = add i16 %309, 1
  store i16 %315, ptr %2, !tbaa !2
  br label %b60

b63:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %305)
  ret void

b64:
  %316 = getelementptr i8, ptr %305, i16 -4
  %317 = load i16, ptr %316
  store i16 0, ptr %1, !tbaa !2
  br label %b65

b65:
  %318 = load i16, ptr %1, !tbaa !2
  %319 = icmp ult i16 %318, %317
  br i1 %319, label %b67, label %b66

b66:
  br label %b63

b67:
  %320 = mul i16 %318, 4
  %321 = getelementptr inbounds i8, ptr %305, i16 %320
  %322 = load ptr, ptr %321
  call cc 1005 addrspace(1) void @N$BDRP(ptr %322)
  %323 = add i16 %318, 1
  store i16 %323, ptr %1, !tbaa !2
  br label %b65
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [6 x i8]
  %1 = addrspacecast ptr %0 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @$main(ptr addrspace(1) %1)
  %2 = load i8, ptr %0, !tbaa !2, !range !25
  %3 = icmp eq i8 %2, 0
  br i1 %3, label %b4, label %b3

b3:
  ret i16 1

b4:
  ret i16 0
}

define internal cc 1005 i8 @string.eq(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2, i16 %3, i16 %4, ptr addrspace(1) noalias readonly nocapture %5) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %6 = alloca [8 x i8]
  %7 = alloca [8 x i8]
  store i16 %0, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %1, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %2, ptr %9, !tbaa !2
  %10 = addrspacecast ptr %7 to ptr addrspace(1)
  store i16 %3, ptr %6, !tbaa !2
  %11 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %4, ptr %11, !tbaa !2
  %12 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %5, ptr %12, !tbaa !2
  %13 = addrspacecast ptr %6 to ptr addrspace(1)
  %14 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %10, ptr addrspace(1) %13)
  %15 = icmp eq i8 %14, 0
  %16 = zext i1 %15 to i8
  ret i8 %16
}

define internal cc 1005 i16 @string.hash(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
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
  store i16 5381, ptr %4, !tbaa !2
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
  %16 = mul i16 %15, 33
  %17 = load i8, ptr addrspace(1) %14
  %18 = zext i8 %17 to i16
  %19 = xor i16 %16, %18
  store i16 %19, ptr %4, !tbaa !2
  br label %b4

b4:
  %20 = load i16, ptr %3, !tbaa !2
  %21 = add i16 %20, 1
  store i16 %21, ptr %3, !tbaa !2
  br label %b2

b5:
  %22 = load i16, ptr %4, !tbaa !2
  ret i16 %22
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

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 ptr @N$DRES(ptr, i16) addrspace(1)

declare cc 1005 ptr @N$BCLN(ptr, i16) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$EKEY() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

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
!20 = !{!"branch_weights", i32 1, i32 1048575}
!21 = !{!"branch_weights", i32 1048575, i32 1}
!22 = !{i8 0, i8 2}
!23 = !{i8 0, i8 3}
!24 = !{i8 0, i8 2}
!25 = !{i8 0, i8 2}
