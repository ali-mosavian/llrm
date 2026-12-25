target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [16 x i8] c"\08\00\09\00\09\00LEVEL.DAT\00"
@$str3 = internal constant [15 x i8] c"\08\00\08\00\08\00 planes \00"
@$str4 = internal constant [14 x i8] c"\08\00\07\00\07\00 nodes \00"
@$str5 = internal constant [15 x i8] c"\08\00\08\00\08\00 faces, \00"
@$str6 = internal constant [13 x i8] c"\08\00\06\00\06\00 bytes\00"
@$str7 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"
@$str8 = internal constant [8 x i8] c"\08\00\01\00\01\00(\00"
@$str9 = internal constant [8 x i8] c"\08\00\01\00\01\00,\00"
@$str10 = internal constant [14 x i8] c"\08\00\07\00\07\00) leaf \00"
@$str11 = internal constant [13 x i8] c"\08\00\06\00\06\00 node \00"
@$str12 = internal constant [8 x i8] c"\08\00\01\00\01\00:\00"
@$str13 = internal constant [37 x i8] c"\08\00\1E\00\1E\00cannot read or write LEVEL.DAT\00"
@$str14 = internal constant [31 x i8] c"\08\00\18\00\18\00LEVEL.DAT is not a level\00"
@$str15 = internal constant [20 x i8] c"\08\00\0D\00\0D\00LEVEL.DAT is \00"
@$str16 = internal constant [19 x i8] c"\08\00\0C\00\0C\00 bytes short\00"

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
  br i1 %21, label %b11, label %b9, !prof !22

b6:
  %22 = load i16, ptr %5, !tbaa !2
  %23 = icmp ult i16 %22, 80
  br i1 %23, label %b10, label %b9, !prof !22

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
  br i1 %24, label %b18, label %b17, !prof !22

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

define internal cc 1005 void @read_exact(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(134) noalias nocapture %1, ptr addrspace(1) %2, i16 %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca i16
  %5 = alloca [6 x i8]
  %6 = addrspacecast ptr %5 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.read_raw(ptr addrspace(1) %6, ptr addrspace(1) %1, ptr addrspace(1) %2, i16 %3)
  %7 = load i8, ptr %5, !tbaa !2, !range !23
  %8 = icmp eq i8 %7, 1
  br i1 %8, label %b2, label %b3

b2:
  store i8 1, ptr addrspace(1) %0
  %9 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i8 0, ptr addrspace(1) %9
  %10 = getelementptr i8, ptr addrspace(1) %0, i16 4
  %11 = getelementptr inbounds i8, ptr %5, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %10, ptr %11, i16 4, i1 false)
  ret void

b3:
  %12 = getelementptr inbounds i8, ptr %5, i16 2
  %13 = load i16, ptr %12, !tbaa !2
  store i16 %13, ptr %4, !tbaa !2
  %14 = load i16, ptr %4, !tbaa !2
  %15 = icmp ult i16 %14, %3
  br i1 %15, label %b4, label %b5

b4:
  %16 = load i16, ptr %4, !tbaa !2
  %17 = sub i16 %3, %16
  store i8 1, ptr addrspace(1) %0
  %18 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i8 2, ptr addrspace(1) %18
  %19 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store i16 %17, ptr addrspace(1) %19
  ret void

b5:
  br label %b6

b6:
  store i8 0, ptr addrspace(1) %0
  ret void
}

define internal cc 1005 void @Level.save(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(6) readonly noalias %1, i16 %2, i16 %3, ptr addrspace(1) noalias readonly nocapture %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca [8 x i8]
  %6 = alloca [8 x i8]
  %7 = alloca [8 x i8]
  %8 = alloca [6 x i8]
  %9 = alloca ptr addrspace(1)
  %10 = alloca [8 x i8]
  %11 = alloca i8
  %12 = alloca [136 x i8]
  %13 = alloca [134 x i8]
  %14 = alloca [8 x i8]
  store i16 %2, ptr %14, !tbaa !2
  %15 = getelementptr inbounds i8, ptr %14, i16 2
  store i16 %3, ptr %15, !tbaa !2
  %16 = getelementptr inbounds i8, ptr %14, i16 4
  store ptr addrspace(1) %4, ptr %16, !tbaa !2
  %17 = addrspacecast ptr %14 to ptr addrspace(1)
  %18 = addrspacecast ptr %12 to ptr addrspace(1)
  %19 = load i16, ptr addrspace(1) %17, !tbaa !2
  %20 = getelementptr i8, ptr addrspace(1) %17, i16 2
  %21 = load i16, ptr addrspace(1) %20, !tbaa !2
  %22 = getelementptr i8, ptr addrspace(1) %17, i16 4
  %23 = load ptr addrspace(1), ptr addrspace(1) %22, !tbaa !2
  call cc 1005 addrspace(1) void @std.io.File.create(ptr addrspace(1) %18, i16 %19, i16 %21, ptr addrspace(1) %23)
  %24 = load i8, ptr %12, !tbaa !2, !range !24
  %25 = icmp eq i8 %24, 1
  br i1 %25, label %b2, label %b3

b2:
  store i8 1, ptr addrspace(1) %0
  %26 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i8 0, ptr addrspace(1) %26
  %27 = getelementptr i8, ptr addrspace(1) %0, i16 4
  %28 = getelementptr inbounds i8, ptr %12, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %27, ptr %28, i16 4, i1 false)
  ret void

b3:
  %29 = getelementptr inbounds i8, ptr %12, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %13, ptr %29, i16 134, i1 false)
  store i8 1, ptr %11, !tbaa !2
  %30 = load ptr, ptr addrspace(1) %1
  %31 = getelementptr i8, ptr %30, i16 -4
  %32 = load i16, ptr %31
  %33 = getelementptr i8, ptr addrspace(1) %1, i16 2
  %34 = load ptr, ptr addrspace(1) %33
  %35 = getelementptr i8, ptr %34, i16 -4
  %36 = load i16, ptr %35
  %37 = getelementptr i8, ptr addrspace(1) %1, i16 4
  %38 = load ptr, ptr addrspace(1) %37
  %39 = getelementptr i8, ptr %38, i16 -4
  %40 = load i16, ptr %39
  store i16 22092, ptr %10, !tbaa !2
  %41 = getelementptr inbounds i8, ptr %10, i16 2
  store i16 %32, ptr %41, !tbaa !2
  %42 = getelementptr inbounds i8, ptr %10, i16 4
  store i16 %36, ptr %42, !tbaa !2
  %43 = getelementptr inbounds i8, ptr %10, i16 6
  store i16 %40, ptr %43, !tbaa !2
  %44 = addrspacecast ptr %10 to ptr addrspace(1)
  store ptr addrspace(1) %44, ptr %9, !tbaa !2
  %45 = addrspacecast ptr %8 to ptr addrspace(1)
  %46 = addrspacecast ptr %13 to ptr addrspace(1)
  %47 = load ptr addrspace(1), ptr %9, !tbaa !2
  call cc 1005 addrspace(1) void @std.io.File.write_raw(ptr addrspace(1) %45, ptr addrspace(1) %46, ptr addrspace(1) %47, i16 8)
  %48 = load i8, ptr %8, !tbaa !2, !range !24
  %49 = icmp eq i8 %48, 1
  br i1 %49, label %b4, label %b5

b4:
  store i8 1, ptr addrspace(1) %0
  %50 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i8 0, ptr addrspace(1) %50
  %51 = getelementptr i8, ptr addrspace(1) %0, i16 4
  %52 = getelementptr inbounds i8, ptr %8, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %51, ptr %52, i16 4, i1 false)
  %53 = load i8, ptr %11, !tbaa !2, !range !10
  %54 = icmp ne i8 %53, 0
  br i1 %54, label %b7, label %b6

b5:
  %55 = getelementptr inbounds i8, ptr %8, i16 2
  %56 = load i16, ptr %55, !tbaa !2
  %57 = addrspacecast ptr %7 to ptr addrspace(1)
  %58 = addrspacecast ptr %13 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @"written[Plane]"(ptr addrspace(1) %57, ptr addrspace(1) %58, ptr addrspace(1) %1)
  %59 = load i8, ptr %7, !tbaa !2, !range !24
  %60 = icmp eq i8 %59, 1
  br i1 %60, label %b8, label %b9

b6:
  ret void

b7:
  %61 = addrspacecast ptr %13 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %61)
  br label %b6

b8:
  store i8 1, ptr addrspace(1) %0
  %62 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %63 = getelementptr inbounds i8, ptr %7, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %62, ptr %63, i16 6, i1 false)
  %64 = load i8, ptr %11, !tbaa !2, !range !11
  %65 = icmp ne i8 %64, 0
  br i1 %65, label %b11, label %b10

b9:
  %66 = addrspacecast ptr %6 to ptr addrspace(1)
  %67 = addrspacecast ptr %13 to ptr addrspace(1)
  %68 = getelementptr i8, ptr addrspace(1) %1, i16 2
  call cc 1005 addrspace(1) void @"written[Node]"(ptr addrspace(1) %66, ptr addrspace(1) %67, ptr addrspace(1) %68)
  %69 = load i8, ptr %6, !tbaa !2, !range !24
  %70 = icmp eq i8 %69, 1
  br i1 %70, label %b12, label %b13

b10:
  ret void

b11:
  %71 = addrspacecast ptr %13 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %71)
  br label %b10

b12:
  store i8 1, ptr addrspace(1) %0
  %72 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %73 = getelementptr inbounds i8, ptr %6, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %72, ptr %73, i16 6, i1 false)
  %74 = load i8, ptr %11, !tbaa !2, !range !12
  %75 = icmp ne i8 %74, 0
  br i1 %75, label %b15, label %b14

b13:
  %76 = addrspacecast ptr %5 to ptr addrspace(1)
  %77 = addrspacecast ptr %13 to ptr addrspace(1)
  %78 = getelementptr i8, ptr addrspace(1) %1, i16 4
  call cc 1005 addrspace(1) void @"written[Face]"(ptr addrspace(1) %76, ptr addrspace(1) %77, ptr addrspace(1) %78)
  %79 = load i8, ptr %5, !tbaa !2, !range !24
  %80 = icmp eq i8 %79, 1
  br i1 %80, label %b16, label %b17

b14:
  ret void

b15:
  %81 = addrspacecast ptr %13 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %81)
  br label %b14

b16:
  store i8 1, ptr addrspace(1) %0
  %82 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %83 = getelementptr inbounds i8, ptr %5, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %82, ptr %83, i16 6, i1 false)
  %84 = load i8, ptr %11, !tbaa !2, !range !13
  %85 = icmp ne i8 %84, 0
  br i1 %85, label %b19, label %b18

b17:
  store i8 0, ptr addrspace(1) %0
  %86 = load i8, ptr %11, !tbaa !2, !range !14
  %87 = icmp ne i8 %86, 0
  br i1 %87, label %b21, label %b20

b18:
  ret void

b19:
  %88 = addrspacecast ptr %13 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %88)
  br label %b18

b20:
  ret void

b21:
  %89 = addrspacecast ptr %13 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %89)
  br label %b20
}

define internal cc 1005 void @Level.load(ptr addrspace(1) %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca ptr
  %5 = alloca [3 x i8]
  %6 = alloca [8 x i8]
  %7 = alloca ptr
  %8 = alloca [9 x i8]
  %9 = alloca [8 x i8]
  %10 = alloca ptr
  %11 = alloca [4 x i8]
  %12 = alloca [8 x i8]
  %13 = alloca [8 x i8]
  %14 = alloca ptr addrspace(1)
  %15 = alloca [8 x i8]
  %16 = alloca i8
  %17 = alloca [136 x i8]
  %18 = alloca [134 x i8]
  %19 = alloca [8 x i8]
  store i16 %1, ptr %19, !tbaa !2
  %20 = getelementptr inbounds i8, ptr %19, i16 2
  store i16 %2, ptr %20, !tbaa !2
  %21 = getelementptr inbounds i8, ptr %19, i16 4
  store ptr addrspace(1) %3, ptr %21, !tbaa !2
  %22 = addrspacecast ptr %19 to ptr addrspace(1)
  %23 = addrspacecast ptr %17 to ptr addrspace(1)
  %24 = load i16, ptr addrspace(1) %22, !tbaa !2
  %25 = getelementptr i8, ptr addrspace(1) %22, i16 2
  %26 = load i16, ptr addrspace(1) %25, !tbaa !2
  %27 = getelementptr i8, ptr addrspace(1) %22, i16 4
  %28 = load ptr addrspace(1), ptr addrspace(1) %27, !tbaa !2
  call cc 1005 addrspace(1) void @std.io.File.open(ptr addrspace(1) %23, i16 %24, i16 %26, ptr addrspace(1) %28, i8 zeroext 0)
  %29 = load i8, ptr %17, !tbaa !2, !range !25
  %30 = icmp eq i8 %29, 1
  br i1 %30, label %b2, label %b3

b2:
  store i8 1, ptr addrspace(1) %0
  %31 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i8 0, ptr addrspace(1) %31
  %32 = getelementptr i8, ptr addrspace(1) %0, i16 4
  %33 = getelementptr inbounds i8, ptr %17, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %32, ptr %33, i16 4, i1 false)
  ret void

b3:
  %34 = getelementptr inbounds i8, ptr %17, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %18, ptr %34, i16 134, i1 false)
  store i8 1, ptr %16, !tbaa !2
  store i16 0, ptr %15, !tbaa !2
  %35 = getelementptr inbounds i8, ptr %15, i16 2
  store i16 0, ptr %35, !tbaa !2
  %36 = getelementptr inbounds i8, ptr %15, i16 4
  store i16 0, ptr %36, !tbaa !2
  %37 = getelementptr inbounds i8, ptr %15, i16 6
  store i16 0, ptr %37, !tbaa !2
  %38 = addrspacecast ptr %15 to ptr addrspace(1)
  store ptr addrspace(1) %38, ptr %14, !tbaa !2
  %39 = addrspacecast ptr %13 to ptr addrspace(1)
  %40 = addrspacecast ptr %18 to ptr addrspace(1)
  %41 = load ptr addrspace(1), ptr %14, !tbaa !2
  call cc 1005 addrspace(1) void @read_exact(ptr addrspace(1) %39, ptr addrspace(1) %40, ptr addrspace(1) %41, i16 8)
  %42 = load i8, ptr %13, !tbaa !2, !range !25
  %43 = icmp eq i8 %42, 1
  br i1 %43, label %b4, label %b5

b4:
  store i8 1, ptr addrspace(1) %0
  %44 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %45 = getelementptr inbounds i8, ptr %13, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %44, ptr %45, i16 6, i1 false)
  %46 = load i8, ptr %16, !tbaa !2, !range !15
  %47 = icmp ne i8 %46, 0
  br i1 %47, label %b7, label %b6

b5:
  %48 = load i16, ptr %15, !tbaa !2
  %49 = icmp ne i16 %48, 22092
  br i1 %49, label %b8, label %b9

b6:
  ret void

b7:
  %50 = addrspacecast ptr %18 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %50)
  br label %b6

b8:
  store i8 1, ptr addrspace(1) %0
  %51 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i8 1, ptr addrspace(1) %51
  %52 = load i8, ptr %16, !tbaa !2, !range !16
  %53 = icmp ne i8 %52, 0
  br i1 %53, label %b12, label %b11

b9:
  br label %b10

b10:
  %54 = addrspacecast ptr %12 to ptr addrspace(1)
  %55 = addrspacecast ptr %18 to ptr addrspace(1)
  %56 = getelementptr inbounds i8, ptr %15, i16 2
  %57 = load i16, ptr %56, !tbaa !2
  store i8 0, ptr %11, !tbaa !2
  %58 = getelementptr inbounds i8, ptr %11, i16 1
  store i8 0, ptr %58, !tbaa !2
  %59 = getelementptr inbounds i8, ptr %11, i16 2
  store i16 0, ptr %59, !tbaa !2
  %60 = addrspacecast ptr %11 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @"records[Plane]"(ptr addrspace(1) %54, ptr addrspace(1) %55, i16 %57, ptr addrspace(1) %60)
  %61 = load i8, ptr %12, !tbaa !2, !range !25
  %62 = icmp eq i8 %61, 1
  br i1 %62, label %b13, label %b14

b11:
  ret void

b12:
  %63 = addrspacecast ptr %18 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %63)
  br label %b11

b13:
  store i8 1, ptr addrspace(1) %0
  %64 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %65 = getelementptr inbounds i8, ptr %12, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %64, ptr %65, i16 6, i1 false)
  %66 = load i8, ptr %16, !tbaa !2, !range !17
  %67 = icmp ne i8 %66, 0
  br i1 %67, label %b16, label %b15

b14:
  %68 = getelementptr inbounds i8, ptr %12, i16 2
  %69 = load ptr, ptr %68, !tbaa !2
  store ptr %69, ptr %10, !tbaa !2
  %70 = addrspacecast ptr %9 to ptr addrspace(1)
  %71 = addrspacecast ptr %18 to ptr addrspace(1)
  %72 = getelementptr inbounds i8, ptr %15, i16 4
  %73 = load i16, ptr %72, !tbaa !2
  store i16 0, ptr %8, !tbaa !2
  %74 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 0, ptr %74, !tbaa !2
  %75 = getelementptr inbounds i8, ptr %8, i16 4
  store i16 0, ptr %75, !tbaa !2
  %76 = getelementptr inbounds i8, ptr %8, i16 6
  store i16 0, ptr %76, !tbaa !2
  %77 = getelementptr inbounds i8, ptr %8, i16 8
  store i8 0, ptr %77, !tbaa !2
  %78 = addrspacecast ptr %8 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @"records[Node]"(ptr addrspace(1) %70, ptr addrspace(1) %71, i16 %73, ptr addrspace(1) %78)
  %79 = load i8, ptr %9, !tbaa !2, !range !25
  %80 = icmp eq i8 %79, 1
  br i1 %80, label %b17, label %b18

b15:
  ret void

b16:
  %81 = addrspacecast ptr %18 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %81)
  br label %b15

b17:
  store i8 1, ptr addrspace(1) %0
  %82 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %83 = getelementptr inbounds i8, ptr %9, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %82, ptr %83, i16 6, i1 false)
  %84 = load ptr, ptr %10, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %84)
  %85 = load i8, ptr %16, !tbaa !2, !range !18
  %86 = icmp ne i8 %85, 0
  br i1 %86, label %b20, label %b19

b18:
  %87 = getelementptr inbounds i8, ptr %9, i16 2
  %88 = load ptr, ptr %87, !tbaa !2
  store ptr %88, ptr %7, !tbaa !2
  %89 = addrspacecast ptr %6 to ptr addrspace(1)
  %90 = addrspacecast ptr %18 to ptr addrspace(1)
  %91 = getelementptr inbounds i8, ptr %15, i16 6
  %92 = load i16, ptr %91, !tbaa !2
  store i16 0, ptr %5, !tbaa !2
  %93 = getelementptr inbounds i8, ptr %5, i16 2
  store i8 0, ptr %93, !tbaa !2
  %94 = addrspacecast ptr %5 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @"records[Face]"(ptr addrspace(1) %89, ptr addrspace(1) %90, i16 %92, ptr addrspace(1) %94)
  %95 = load i8, ptr %6, !tbaa !2, !range !25
  %96 = icmp eq i8 %95, 1
  br i1 %96, label %b21, label %b22

b19:
  ret void

b20:
  %97 = addrspacecast ptr %18 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %97)
  br label %b19

b21:
  store i8 1, ptr addrspace(1) %0
  %98 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %99 = getelementptr inbounds i8, ptr %6, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %98, ptr %99, i16 6, i1 false)
  %100 = load ptr, ptr %7, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %100)
  %101 = load ptr, ptr %10, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %101)
  %102 = load i8, ptr %16, !tbaa !2, !range !19
  %103 = icmp ne i8 %102, 0
  br i1 %103, label %b24, label %b23

b22:
  %104 = getelementptr inbounds i8, ptr %6, i16 2
  %105 = load ptr, ptr %104, !tbaa !2
  store ptr %105, ptr %4, !tbaa !2
  %106 = load ptr, ptr %10, !tbaa !2
  store ptr null, ptr %10, !tbaa !2
  %107 = load ptr, ptr %7, !tbaa !2
  store ptr null, ptr %7, !tbaa !2
  %108 = load ptr, ptr %4, !tbaa !2
  store ptr null, ptr %4, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  %109 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %106, ptr addrspace(1) %109
  %110 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr %107, ptr addrspace(1) %110
  %111 = getelementptr i8, ptr addrspace(1) %0, i16 6
  store ptr %108, ptr addrspace(1) %111
  %112 = load ptr, ptr %4, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %112)
  %113 = load ptr, ptr %7, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %113)
  %114 = load ptr, ptr %10, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %114)
  %115 = load i8, ptr %16, !tbaa !2, !range !20
  %116 = icmp ne i8 %115, 0
  br i1 %116, label %b26, label %b25

b23:
  ret void

b24:
  %117 = addrspacecast ptr %18 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %117)
  br label %b23

b25:
  ret void

b26:
  %118 = addrspacecast ptr %18 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @std.io.File.drop(ptr addrspace(1) %118)
  br label %b25
}

define internal cc 1005 i32 @Level.leaf(ptr addrspace(1) nonnull dereferenceable(6) readonly noalias nocapture %0, i16 %1, i16 %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca [4 x i8]
  store i16 0, ptr %6, !tbaa !2
  store i16 0, ptr %5, !tbaa !2
  br label %b2

b2:
  %8 = load i16, ptr %6, !tbaa !2
  %9 = icmp sge i16 %8, 0
  br i1 %9, label %b3, label %b4

b3:
  %10 = load i16, ptr %6, !tbaa !2
  store i16 %10, ptr %5, !tbaa !2
  %11 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %12 = load ptr, ptr addrspace(1) %11
  %13 = load i16, ptr %5, !tbaa !2
  %14 = getelementptr i8, ptr %12, i16 -4
  %15 = load i16, ptr %14
  %16 = icmp ult i16 %13, %15
  br i1 %16, label %b6, label %b5, !prof !22

b4:
  %17 = load i16, ptr %6, !tbaa !2
  %18 = sub i16 -1, %17
  %19 = load i16, ptr %5, !tbaa !2
  store i16 %18, ptr %7, !tbaa !2
  %20 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %19, ptr %20, !tbaa !2
  %21 = addrspacecast ptr %7 to ptr addrspace(1)
  %22 = load i32, ptr addrspace(1) %21, !tbaa !2
  ret i32 %22

b5:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b6:
  %23 = mul i16 %13, 9
  %24 = getelementptr inbounds i8, ptr %12, i16 %23
  %25 = addrspacecast ptr %24 to ptr addrspace(1)
  %26 = load ptr, ptr addrspace(1) %0
  %27 = load i16, ptr addrspace(1) %25
  %28 = getelementptr i8, ptr %26, i16 -4
  %29 = load i16, ptr %28
  %30 = icmp ult i16 %27, %29
  br i1 %30, label %b7, label %b5, !prof !22

b7:
  %31 = mul i16 %27, 4
  %32 = getelementptr inbounds i8, ptr %26, i16 %31
  %33 = addrspacecast ptr %32 to ptr addrspace(1)
  %34 = getelementptr inbounds i8, ptr addrspace(1) %33, i16 0
  %35 = load i8, ptr addrspace(1) %34
  %36 = sext i8 %35 to i16
  %37 = mul i16 %36, %1
  %38 = getelementptr inbounds i8, ptr addrspace(1) %33, i16 1
  %39 = load i8, ptr addrspace(1) %38
  %40 = sext i8 %39 to i16
  %41 = mul i16 %40, %2
  %42 = add i16 %37, %41
  %43 = getelementptr i8, ptr addrspace(1) %33, i16 2
  %44 = load i16, ptr addrspace(1) %43
  %45 = sub i16 %42, %44
  store i16 %45, ptr %4, !tbaa !2
  %46 = getelementptr i8, ptr addrspace(1) %25, i16 2
  %47 = load i16, ptr %4, !tbaa !2
  %48 = icmp sge i16 %47, 0
  br i1 %48, label %b8, label %b9

b8:
  store i16 0, ptr %3, !tbaa !2
  br label %b10

b9:
  store i16 1, ptr %3, !tbaa !2
  br label %b10

b10:
  %49 = load i16, ptr %3, !tbaa !2
  %50 = icmp ult i16 %49, 2
  br i1 %50, label %b11, label %b5, !prof !22

b11:
  %51 = mul i16 %49, 2
  %52 = getelementptr inbounds i8, ptr addrspace(1) %46, i16 %51
  %53 = load i16, ptr addrspace(1) %52
  store i16 %53, ptr %6, !tbaa !2
  br label %b2
}

define internal cc 1005 void @built(ptr addrspace(1) %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca ptr
  %2 = alloca ptr
  %3 = alloca ptr
  %4 = getelementptr i8, ptr @$str1, i16 6
  %5 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %4, i16 3, i16 4)
  %6 = getelementptr inbounds i8, ptr %5, i16 0
  store i8 1, ptr %6
  %7 = getelementptr i8, ptr %6, i16 1
  store i8 0, ptr %7
  %8 = getelementptr i8, ptr %6, i16 2
  store i16 32, ptr %8
  %9 = getelementptr inbounds i8, ptr %5, i16 4
  store i8 0, ptr %9
  %10 = getelementptr i8, ptr %9, i16 1
  store i8 1, ptr %10
  %11 = getelementptr i8, ptr %9, i16 2
  store i16 32, ptr %11
  %12 = getelementptr inbounds i8, ptr %5, i16 8
  store i8 0, ptr %12
  %13 = getelementptr i8, ptr %12, i16 1
  store i8 1, ptr %13
  %14 = getelementptr i8, ptr %12, i16 2
  store i16 16, ptr %14
  store ptr %5, ptr %3, !tbaa !2
  %15 = getelementptr i8, ptr @$str1, i16 6
  %16 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %15, i16 3, i16 9)
  %17 = getelementptr inbounds i8, ptr %16, i16 0
  store i16 0, ptr %17
  %18 = getelementptr i8, ptr %17, i16 2
  store i16 1, ptr %18
  %19 = getelementptr i8, ptr %17, i16 4
  store i16 2, ptr %19
  %20 = getelementptr i8, ptr %17, i16 6
  store i16 0, ptr %20
  %21 = getelementptr i8, ptr %17, i16 8
  store i8 1, ptr %21
  %22 = getelementptr inbounds i8, ptr %16, i16 9
  store i16 1, ptr %22
  %23 = getelementptr i8, ptr %22, i16 2
  store i16 -1, ptr %23
  %24 = getelementptr i8, ptr %22, i16 4
  store i16 -2, ptr %24
  %25 = getelementptr i8, ptr %22, i16 6
  store i16 1, ptr %25
  %26 = getelementptr i8, ptr %22, i16 8
  store i8 2, ptr %26
  %27 = getelementptr inbounds i8, ptr %16, i16 18
  store i16 2, ptr %27
  %28 = getelementptr i8, ptr %27, i16 2
  store i16 -3, ptr %28
  %29 = getelementptr i8, ptr %27, i16 4
  store i16 -4, ptr %29
  %30 = getelementptr i8, ptr %27, i16 6
  store i16 3, ptr %30
  %31 = getelementptr i8, ptr %27, i16 8
  store i8 2, ptr %31
  store ptr %16, ptr %2, !tbaa !2
  %32 = getelementptr i8, ptr @$str1, i16 6
  %33 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %32, i16 5, i16 3)
  %34 = getelementptr inbounds i8, ptr %33, i16 0
  store i16 0, ptr %34
  %35 = getelementptr i8, ptr %34, i16 2
  store i8 2, ptr %35
  %36 = getelementptr inbounds i8, ptr %33, i16 3
  store i16 1, ptr %36
  %37 = getelementptr i8, ptr %36, i16 2
  store i8 4, ptr %37
  %38 = getelementptr inbounds i8, ptr %33, i16 6
  store i16 1, ptr %38
  %39 = getelementptr i8, ptr %38, i16 2
  store i8 5, ptr %39
  %40 = getelementptr inbounds i8, ptr %33, i16 9
  store i16 2, ptr %40
  %41 = getelementptr i8, ptr %40, i16 2
  store i8 6, ptr %41
  %42 = getelementptr inbounds i8, ptr %33, i16 12
  store i16 2, ptr %42
  %43 = getelementptr i8, ptr %42, i16 2
  store i8 9, ptr %43
  store ptr %33, ptr %1, !tbaa !2
  %44 = load ptr, ptr %3, !tbaa !2
  store ptr null, ptr %3, !tbaa !2
  %45 = load ptr, ptr %2, !tbaa !2
  store ptr null, ptr %2, !tbaa !2
  %46 = load ptr, ptr %1, !tbaa !2
  store ptr null, ptr %1, !tbaa !2
  store ptr %44, ptr addrspace(1) %0
  %47 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %45, ptr addrspace(1) %47
  %48 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr %46, ptr addrspace(1) %48
  %49 = load ptr, ptr %1, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %49)
  %50 = load ptr, ptr %2, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %50)
  %51 = load ptr, ptr %3, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %51)
  ret void
}

define internal cc 1005 void @run(ptr addrspace(1) %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i8
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca ptr
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca [4 x i8]
  %8 = alloca i16
  %9 = alloca ptr
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca i16
  %13 = alloca i16
  %14 = alloca [8 x i8]
  %15 = alloca [8 x i8]
  %16 = alloca [6 x i8]
  %17 = alloca [8 x i8]
  %18 = alloca [6 x i8]
  %19 = alloca [8 x i8]
  %20 = addrspacecast ptr %19 to ptr addrspace(1)
  %21 = addrspacecast ptr %18 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @built(ptr addrspace(1) %21)
  %22 = addrspacecast ptr %18 to ptr addrspace(1)
  %23 = getelementptr i8, ptr @$str2, i16 6
  %24 = getelementptr i8, ptr %23, i16 -4
  %25 = load i16, ptr %24
  %26 = addrspacecast ptr %23 to ptr addrspace(1)
  store i16 %25, ptr %17, !tbaa !2
  %27 = getelementptr inbounds i8, ptr %17, i16 2
  store i16 %25, ptr %27, !tbaa !2
  %28 = getelementptr inbounds i8, ptr %17, i16 4
  store ptr addrspace(1) %26, ptr %28, !tbaa !2
  %29 = addrspacecast ptr %17 to ptr addrspace(1)
  %30 = load i16, ptr addrspace(1) %29, !tbaa !2
  %31 = getelementptr i8, ptr addrspace(1) %29, i16 2
  %32 = load i16, ptr addrspace(1) %31, !tbaa !2
  %33 = getelementptr i8, ptr addrspace(1) %29, i16 4
  %34 = load ptr addrspace(1), ptr addrspace(1) %33, !tbaa !2
  call cc 1005 addrspace(1) void @Level.save(ptr addrspace(1) %20, ptr addrspace(1) %22, i16 %30, i16 %32, ptr addrspace(1) %34)
  %35 = load i8, ptr %19, !tbaa !2, !range !26
  %36 = icmp eq i8 %35, 1
  br i1 %36, label %b2, label %b3

b2:
  store i8 1, ptr addrspace(1) %0
  %37 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %38 = getelementptr inbounds i8, ptr %19, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %37, ptr %38, i16 6, i1 false)
  %39 = getelementptr inbounds i8, ptr %18, i16 4
  %40 = load ptr, ptr %39, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %40)
  %41 = getelementptr inbounds i8, ptr %18, i16 2
  %42 = load ptr, ptr %41, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %42)
  %43 = load ptr, ptr %18, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %43)
  ret void

b3:
  %44 = getelementptr inbounds i8, ptr %18, i16 4
  %45 = load ptr, ptr %44, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %45)
  %46 = getelementptr inbounds i8, ptr %18, i16 2
  %47 = load ptr, ptr %46, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %47)
  %48 = load ptr, ptr %18, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %48)
  %49 = addrspacecast ptr %15 to ptr addrspace(1)
  %50 = getelementptr i8, ptr @$str2, i16 6
  %51 = getelementptr i8, ptr %50, i16 -4
  %52 = load i16, ptr %51
  %53 = addrspacecast ptr %50 to ptr addrspace(1)
  store i16 %52, ptr %14, !tbaa !2
  %54 = getelementptr inbounds i8, ptr %14, i16 2
  store i16 %52, ptr %54, !tbaa !2
  %55 = getelementptr inbounds i8, ptr %14, i16 4
  store ptr addrspace(1) %53, ptr %55, !tbaa !2
  %56 = addrspacecast ptr %14 to ptr addrspace(1)
  %57 = load i16, ptr addrspace(1) %56, !tbaa !2
  %58 = getelementptr i8, ptr addrspace(1) %56, i16 2
  %59 = load i16, ptr addrspace(1) %58, !tbaa !2
  %60 = getelementptr i8, ptr addrspace(1) %56, i16 4
  %61 = load ptr addrspace(1), ptr addrspace(1) %60, !tbaa !2
  call cc 1005 addrspace(1) void @Level.load(ptr addrspace(1) %49, i16 %57, i16 %59, ptr addrspace(1) %61)
  %62 = load i8, ptr %15, !tbaa !2, !range !26
  %63 = icmp eq i8 %62, 1
  br i1 %63, label %b4, label %b5

b4:
  store i8 1, ptr addrspace(1) %0
  %64 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %65 = getelementptr inbounds i8, ptr %15, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %64, ptr %65, i16 6, i1 false)
  ret void

b5:
  %66 = getelementptr inbounds i8, ptr %15, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr %16, ptr %66, i16 6, i1 false)
  %67 = load ptr, ptr %16, !tbaa !2
  %68 = getelementptr i8, ptr %67, i16 -4
  %69 = load i16, ptr %68
  store i16 %69, ptr %13, !tbaa !2
  %70 = getelementptr inbounds i8, ptr %16, i16 2
  %71 = load ptr, ptr %70, !tbaa !2
  %72 = getelementptr i8, ptr %71, i16 -4
  %73 = load i16, ptr %72
  store i16 %73, ptr %12, !tbaa !2
  %74 = getelementptr inbounds i8, ptr %16, i16 4
  %75 = load ptr, ptr %74, !tbaa !2
  %76 = getelementptr i8, ptr %75, i16 -4
  %77 = load i16, ptr %76
  store i16 %77, ptr %11, !tbaa !2
  %78 = load ptr, ptr %16, !tbaa !2
  %79 = getelementptr i8, ptr %78, i16 -4
  %80 = load i16, ptr %79
  %81 = mul i16 %80, 4
  %82 = add i16 8, %81
  %83 = getelementptr inbounds i8, ptr %16, i16 2
  %84 = load ptr, ptr %83, !tbaa !2
  %85 = getelementptr i8, ptr %84, i16 -4
  %86 = load i16, ptr %85
  %87 = mul i16 %86, 9
  %88 = add i16 %82, %87
  %89 = getelementptr inbounds i8, ptr %16, i16 4
  %90 = load ptr, ptr %89, !tbaa !2
  %91 = getelementptr i8, ptr %90, i16 -4
  %92 = load i16, ptr %91
  %93 = mul i16 %92, 3
  %94 = add i16 %88, %93
  store i16 %94, ptr %10, !tbaa !2
  %95 = load i16, ptr %13, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %95)
  %96 = getelementptr i8, ptr @$str3, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %96)
  %97 = load i16, ptr %12, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %97)
  %98 = getelementptr i8, ptr @$str4, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %98)
  %99 = load i16, ptr %11, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %99)
  %100 = getelementptr i8, ptr @$str5, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %100)
  %101 = load i16, ptr %10, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %101)
  %102 = getelementptr i8, ptr @$str6, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %102)
  call cc 1005 addrspace(1) void @N$PN()
  %103 = getelementptr i8, ptr @$str1, i16 6
  %104 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %103, i16 4, i16 4)
  %105 = getelementptr inbounds i8, ptr %104, i16 0
  store i16 40, ptr %105
  %106 = getelementptr i8, ptr %105, i16 2
  store i16 50, ptr %106
  %107 = getelementptr inbounds i8, ptr %104, i16 4
  store i16 40, ptr %107
  %108 = getelementptr i8, ptr %107, i16 2
  store i16 10, ptr %108
  %109 = getelementptr inbounds i8, ptr %104, i16 8
  store i16 8, ptr %109
  %110 = getelementptr i8, ptr %109, i16 2
  store i16 20, ptr %110
  %111 = getelementptr inbounds i8, ptr %104, i16 12
  store i16 8, ptr %111
  %112 = getelementptr i8, ptr %111, i16 2
  store i16 4, ptr %112
  store ptr %104, ptr %9, !tbaa !2
  %113 = load ptr, ptr %9, !tbaa !2
  %114 = getelementptr i8, ptr %113, i16 -4
  %115 = load i16, ptr %114
  store i16 0, ptr %8, !tbaa !2
  br label %b6

b6:
  %116 = load i16, ptr %8, !tbaa !2
  %117 = icmp ult i16 %116, %115
  br i1 %117, label %b7, label %b9

b7:
  %118 = mul i16 %116, 4
  %119 = getelementptr inbounds i8, ptr %113, i16 %118
  %120 = load i16, ptr %119
  %121 = getelementptr i8, ptr %119, i16 2
  %122 = load i16, ptr %121
  %123 = getelementptr i8, ptr %119, i16 2
  %124 = addrspacecast ptr %123 to ptr addrspace(1)
  %125 = addrspacecast ptr %16 to ptr addrspace(1)
  %126 = load i16, ptr %119
  %127 = load i16, ptr addrspace(1) %124
  %128 = call cc 1005 addrspace(1) i32 @Level.leaf(ptr addrspace(1) %125, i16 %126, i16 %127)
  %129 = addrspacecast ptr %7 to ptr addrspace(1)
  store i32 %128, ptr addrspace(1) %129, !tbaa !2
  %130 = load i16, ptr %7, !tbaa !2
  %131 = getelementptr inbounds i8, ptr %7, i16 2
  %132 = load i16, ptr %131, !tbaa !2
  store i16 %130, ptr %6, !tbaa !2
  store i16 %132, ptr %5, !tbaa !2
  %133 = getelementptr inbounds i8, ptr %16, i16 2
  %134 = load ptr, ptr %133, !tbaa !2
  %135 = load i16, ptr %5, !tbaa !2
  %136 = getelementptr i8, ptr %134, i16 -4
  %137 = load i16, ptr %136
  %138 = icmp ult i16 %135, %137
  br i1 %138, label %b11, label %b10, !prof !22

b8:
  %139 = load i16, ptr %8, !tbaa !2
  %140 = add i16 %139, 1
  store i16 %140, ptr %8, !tbaa !2
  br label %b6

b9:
  store i8 0, ptr addrspace(1) %0
  %141 = load ptr, ptr %9, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %141)
  %142 = getelementptr inbounds i8, ptr %16, i16 4
  %143 = load ptr, ptr %142, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %143)
  %144 = getelementptr inbounds i8, ptr %16, i16 2
  %145 = load ptr, ptr %144, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %145)
  %146 = load ptr, ptr %16, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %146)
  ret void

b10:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b11:
  %147 = mul i16 %135, 9
  %148 = getelementptr inbounds i8, ptr %134, i16 %147
  %149 = addrspacecast ptr %148 to ptr addrspace(1)
  %150 = getelementptr i8, ptr @$str1, i16 6
  store ptr %150, ptr %4, !tbaa !2
  %151 = getelementptr i8, ptr addrspace(1) %149, i16 6
  %152 = load i16, ptr addrspace(1) %151
  %153 = getelementptr i8, ptr addrspace(1) %149, i16 6
  %154 = load i16, ptr addrspace(1) %153
  %155 = getelementptr i8, ptr addrspace(1) %149, i16 8
  %156 = load i8, ptr addrspace(1) %155
  %157 = zext i8 %156 to i16
  %158 = add i16 %154, %157
  store i16 %152, ptr %3, !tbaa !2
  store i16 %158, ptr %2, !tbaa !2
  br label %b12

b12:
  %159 = load i16, ptr %3, !tbaa !2
  %160 = load i16, ptr %2, !tbaa !2
  %161 = icmp ult i16 %159, %160
  br i1 %161, label %b13, label %b15

b13:
  %162 = getelementptr inbounds i8, ptr %16, i16 4
  %163 = load ptr, ptr %162, !tbaa !2
  %164 = load i16, ptr %3, !tbaa !2
  %165 = getelementptr i8, ptr %163, i16 -4
  %166 = load i16, ptr %165
  %167 = icmp ult i16 %164, %166
  br i1 %167, label %b16, label %b10, !prof !22

b14:
  %168 = load i16, ptr %3, !tbaa !2
  %169 = add nuw i16 %168, 1
  store i16 %169, ptr %3, !tbaa !2
  br label %b12

b15:
  %170 = getelementptr i8, ptr @$str8, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %170)
  %171 = load i16, ptr %119
  call cc 1005 addrspace(1) void @N$PI2(i16 %171)
  %172 = getelementptr i8, ptr @$str9, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %172)
  %173 = load i16, ptr addrspace(1) %124
  call cc 1005 addrspace(1) void @N$PI2(i16 %173)
  %174 = getelementptr i8, ptr @$str10, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %174)
  %175 = load i16, ptr %6, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %175)
  %176 = getelementptr i8, ptr @$str11, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %176)
  %177 = load i16, ptr %5, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %177)
  %178 = getelementptr i8, ptr @$str12, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %178)
  %179 = load ptr, ptr %4, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr %179)
  call cc 1005 addrspace(1) void @N$PN()
  %180 = load ptr, ptr %4, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %180)
  br label %b8

b16:
  %181 = mul i16 %164, 3
  %182 = getelementptr inbounds i8, ptr %163, i16 %181
  %183 = addrspacecast ptr %182 to ptr addrspace(1)
  %184 = load ptr, ptr %4, !tbaa !2
  call cc 1005 addrspace(1) void @N$PBEG()
  %185 = getelementptr i8, ptr @$str7, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %185)
  %186 = getelementptr i8, ptr addrspace(1) %183, i16 2
  %187 = load i8, ptr addrspace(1) %186
  %188 = and i8 %187, 1
  %189 = icmp ne i8 %188, 0
  br i1 %189, label %b17, label %b18

b17:
  store i8 98, ptr %1, !tbaa !2
  br label %b19

b18:
  store i8 102, ptr %1, !tbaa !2
  br label %b19

b19:
  %190 = load i8, ptr %1, !tbaa !2
  call cc 1005 addrspace(1) void @N$PC(i8 zeroext %190)
  %191 = getelementptr i8, ptr addrspace(1) %183, i16 2
  %192 = load i8, ptr addrspace(1) %191
  %193 = lshr i8 %192, 1
  call cc 1005 addrspace(1) void @N$PU1(i8 zeroext %193)
  %194 = call cc 1005 addrspace(1) ptr @N$PEND()
  %195 = call cc 1005 addrspace(1) ptr @N$TCAT(ptr %184, ptr %194)
  %196 = load ptr, ptr %4, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %196)
  store ptr %195, ptr %4, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %194)
  br label %b14
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca [8 x i8]
  %2 = addrspacecast ptr %1 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @run(ptr addrspace(1) %2)
  %3 = load i8, ptr %1, !tbaa !2, !range !27
  %4 = icmp eq i8 %3, 0
  br i1 %4, label %b4, label %b3

b2:
  ret i16 1

b3:
  %5 = load i8, ptr %1, !tbaa !2, !range !27
  %6 = icmp eq i8 %5, 1
  br i1 %6, label %b6, label %b5

b4:
  ret i16 0

b5:
  %7 = load i8, ptr %1, !tbaa !2, !range !27
  %8 = icmp eq i8 %7, 1
  br i1 %8, label %b9, label %b8

b6:
  %9 = getelementptr inbounds i8, ptr %1, i16 2
  %10 = load i8, ptr %9, !tbaa !2, !range !28
  %11 = icmp eq i8 %10, 0
  br i1 %11, label %b7, label %b5

b7:
  %12 = getelementptr i8, ptr @$str13, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %12)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b8:
  %13 = getelementptr inbounds i8, ptr %1, i16 4
  %14 = load i16, ptr %13, !tbaa !2
  store i16 %14, ptr %0, !tbaa !2
  %15 = getelementptr i8, ptr @$str15, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %15)
  %16 = load i16, ptr %0, !tbaa !2
  call cc 1005 addrspace(1) void @N$PU2(i16 %16)
  %17 = getelementptr i8, ptr @$str16, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %17)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b9:
  %18 = getelementptr inbounds i8, ptr %1, i16 2
  %19 = load i8, ptr %18, !tbaa !2, !range !28
  %20 = icmp eq i8 %19, 1
  br i1 %20, label %b10, label %b8

b10:
  %21 = getelementptr i8, ptr @$str14, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %21)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2
}

define internal cc 1005 void @"records[Face]"(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(134) noalias nocapture %1, i16 %2, ptr addrspace(1) noalias %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca [8 x i8]
  %5 = alloca ptr addrspace(1)
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca [3 x i8]
  %9 = alloca ptr
  %10 = getelementptr i8, ptr @$str1, i16 6
  store ptr %10, ptr %9, !tbaa !2
  call void @llvm.memcpy.p0.p1.i16(ptr %8, ptr addrspace(1) %3, i16 3, i1 false)
  store i16 0, ptr %7, !tbaa !2
  store i16 %2, ptr %6, !tbaa !2
  br label %b2

b2:
  %11 = load i16, ptr %7, !tbaa !2
  %12 = load i16, ptr %6, !tbaa !2
  %13 = icmp ult i16 %11, %12
  br i1 %13, label %b3, label %b5

b3:
  %14 = addrspacecast ptr %8 to ptr addrspace(1)
  store ptr addrspace(1) %14, ptr %5, !tbaa !2
  %15 = addrspacecast ptr %4 to ptr addrspace(1)
  %16 = load ptr addrspace(1), ptr %5, !tbaa !2
  call cc 1005 addrspace(1) void @read_exact(ptr addrspace(1) %15, ptr addrspace(1) %1, ptr addrspace(1) %16, i16 3)
  %17 = load i8, ptr %4, !tbaa !2, !range !29
  %18 = icmp eq i8 %17, 1
  br i1 %18, label %b6, label %b7

b4:
  %19 = load i16, ptr %7, !tbaa !2
  %20 = add nuw i16 %19, 1
  store i16 %20, ptr %7, !tbaa !2
  br label %b2

b5:
  %21 = load ptr, ptr %9, !tbaa !2
  store ptr null, ptr %9, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  %22 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %21, ptr addrspace(1) %22
  %23 = load ptr, ptr %9, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %23)
  ret void

b6:
  store i8 1, ptr addrspace(1) %0
  %24 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %25 = getelementptr inbounds i8, ptr %4, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %24, ptr %25, i16 6, i1 false)
  %26 = load ptr, ptr %9, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %26)
  ret void

b7:
  %27 = load ptr, ptr %9, !tbaa !2
  %28 = getelementptr i8, ptr %27, i16 -4
  %29 = load i16, ptr %28
  %30 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %27, i16 1, i16 3)
  store ptr %30, ptr %9, !tbaa !2
  %31 = mul i16 %29, 3
  %32 = getelementptr inbounds i8, ptr %30, i16 %31
  call void @llvm.memcpy.p0.p0.i16(ptr %32, ptr %8, i16 3, i1 false)
  br label %b4
}

define internal cc 1005 void @"records[Node]"(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(134) noalias nocapture %1, i16 %2, ptr addrspace(1) noalias %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca [8 x i8]
  %5 = alloca ptr addrspace(1)
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca [9 x i8]
  %9 = alloca ptr
  %10 = getelementptr i8, ptr @$str1, i16 6
  store ptr %10, ptr %9, !tbaa !2
  call void @llvm.memcpy.p0.p1.i16(ptr %8, ptr addrspace(1) %3, i16 9, i1 false)
  store i16 0, ptr %7, !tbaa !2
  store i16 %2, ptr %6, !tbaa !2
  br label %b2

b2:
  %11 = load i16, ptr %7, !tbaa !2
  %12 = load i16, ptr %6, !tbaa !2
  %13 = icmp ult i16 %11, %12
  br i1 %13, label %b3, label %b5

b3:
  %14 = addrspacecast ptr %8 to ptr addrspace(1)
  store ptr addrspace(1) %14, ptr %5, !tbaa !2
  %15 = addrspacecast ptr %4 to ptr addrspace(1)
  %16 = load ptr addrspace(1), ptr %5, !tbaa !2
  call cc 1005 addrspace(1) void @read_exact(ptr addrspace(1) %15, ptr addrspace(1) %1, ptr addrspace(1) %16, i16 9)
  %17 = load i8, ptr %4, !tbaa !2, !range !30
  %18 = icmp eq i8 %17, 1
  br i1 %18, label %b6, label %b7

b4:
  %19 = load i16, ptr %7, !tbaa !2
  %20 = add nuw i16 %19, 1
  store i16 %20, ptr %7, !tbaa !2
  br label %b2

b5:
  %21 = load ptr, ptr %9, !tbaa !2
  store ptr null, ptr %9, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  %22 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %21, ptr addrspace(1) %22
  %23 = load ptr, ptr %9, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %23)
  ret void

b6:
  store i8 1, ptr addrspace(1) %0
  %24 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %25 = getelementptr inbounds i8, ptr %4, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %24, ptr %25, i16 6, i1 false)
  %26 = load ptr, ptr %9, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %26)
  ret void

b7:
  %27 = load ptr, ptr %9, !tbaa !2
  %28 = getelementptr i8, ptr %27, i16 -4
  %29 = load i16, ptr %28
  %30 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %27, i16 1, i16 9)
  store ptr %30, ptr %9, !tbaa !2
  %31 = mul i16 %29, 9
  %32 = getelementptr inbounds i8, ptr %30, i16 %31
  call void @llvm.memcpy.p0.p0.i16(ptr %32, ptr %8, i16 9, i1 false)
  br label %b4
}

define internal cc 1005 void @"records[Plane]"(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(134) noalias nocapture %1, i16 %2, ptr addrspace(1) noalias %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca [8 x i8]
  %5 = alloca ptr addrspace(1)
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca [4 x i8]
  %9 = alloca ptr
  %10 = getelementptr i8, ptr @$str1, i16 6
  store ptr %10, ptr %9, !tbaa !2
  call void @llvm.memcpy.p0.p1.i16(ptr %8, ptr addrspace(1) %3, i16 4, i1 false)
  store i16 0, ptr %7, !tbaa !2
  store i16 %2, ptr %6, !tbaa !2
  br label %b2

b2:
  %11 = load i16, ptr %7, !tbaa !2
  %12 = load i16, ptr %6, !tbaa !2
  %13 = icmp ult i16 %11, %12
  br i1 %13, label %b3, label %b5

b3:
  %14 = addrspacecast ptr %8 to ptr addrspace(1)
  store ptr addrspace(1) %14, ptr %5, !tbaa !2
  %15 = addrspacecast ptr %4 to ptr addrspace(1)
  %16 = load ptr addrspace(1), ptr %5, !tbaa !2
  call cc 1005 addrspace(1) void @read_exact(ptr addrspace(1) %15, ptr addrspace(1) %1, ptr addrspace(1) %16, i16 4)
  %17 = load i8, ptr %4, !tbaa !2, !range !31
  %18 = icmp eq i8 %17, 1
  br i1 %18, label %b6, label %b7

b4:
  %19 = load i16, ptr %7, !tbaa !2
  %20 = add nuw i16 %19, 1
  store i16 %20, ptr %7, !tbaa !2
  br label %b2

b5:
  %21 = load ptr, ptr %9, !tbaa !2
  store ptr null, ptr %9, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  %22 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %21, ptr addrspace(1) %22
  %23 = load ptr, ptr %9, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %23)
  ret void

b6:
  store i8 1, ptr addrspace(1) %0
  %24 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %25 = getelementptr inbounds i8, ptr %4, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %24, ptr %25, i16 6, i1 false)
  %26 = load ptr, ptr %9, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %26)
  ret void

b7:
  %27 = load ptr, ptr %9, !tbaa !2
  %28 = getelementptr i8, ptr %27, i16 -4
  %29 = load i16, ptr %28
  %30 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %27, i16 1, i16 4)
  store ptr %30, ptr %9, !tbaa !2
  %31 = mul i16 %29, 4
  %32 = getelementptr inbounds i8, ptr %30, i16 %31
  call void @llvm.memcpy.p0.p0.i16(ptr %32, ptr %8, i16 4, i1 false)
  br label %b4
}

define internal cc 1005 void @"written[Face]"(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(134) noalias nocapture %1, ptr addrspace(1) %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca [6 x i8]
  %4 = alloca ptr addrspace(1)
  %5 = load ptr, ptr addrspace(1) %2
  %6 = addrspacecast ptr %5 to ptr addrspace(1)
  store ptr addrspace(1) %6, ptr %4, !tbaa !2
  %7 = addrspacecast ptr %3 to ptr addrspace(1)
  %8 = load ptr addrspace(1), ptr %4, !tbaa !2
  %9 = load ptr, ptr addrspace(1) %2
  %10 = getelementptr i8, ptr %9, i16 -4
  %11 = load i16, ptr %10
  %12 = mul i16 %11, 3
  call cc 1005 addrspace(1) void @std.io.File.write_raw(ptr addrspace(1) %7, ptr addrspace(1) %1, ptr addrspace(1) %8, i16 %12)
  %13 = load i8, ptr %3, !tbaa !2, !range !32
  %14 = icmp eq i8 %13, 1
  br i1 %14, label %b2, label %b3

b2:
  store i8 1, ptr addrspace(1) %0
  %15 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i8 0, ptr addrspace(1) %15
  %16 = getelementptr i8, ptr addrspace(1) %0, i16 4
  %17 = getelementptr inbounds i8, ptr %3, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %16, ptr %17, i16 4, i1 false)
  ret void

b3:
  %18 = getelementptr inbounds i8, ptr %3, i16 2
  %19 = load i16, ptr %18, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  ret void
}

define internal cc 1005 void @"written[Node]"(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(134) noalias nocapture %1, ptr addrspace(1) %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca [6 x i8]
  %4 = alloca ptr addrspace(1)
  %5 = load ptr, ptr addrspace(1) %2
  %6 = addrspacecast ptr %5 to ptr addrspace(1)
  store ptr addrspace(1) %6, ptr %4, !tbaa !2
  %7 = addrspacecast ptr %3 to ptr addrspace(1)
  %8 = load ptr addrspace(1), ptr %4, !tbaa !2
  %9 = load ptr, ptr addrspace(1) %2
  %10 = getelementptr i8, ptr %9, i16 -4
  %11 = load i16, ptr %10
  %12 = mul i16 %11, 9
  call cc 1005 addrspace(1) void @std.io.File.write_raw(ptr addrspace(1) %7, ptr addrspace(1) %1, ptr addrspace(1) %8, i16 %12)
  %13 = load i8, ptr %3, !tbaa !2, !range !33
  %14 = icmp eq i8 %13, 1
  br i1 %14, label %b2, label %b3

b2:
  store i8 1, ptr addrspace(1) %0
  %15 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i8 0, ptr addrspace(1) %15
  %16 = getelementptr i8, ptr addrspace(1) %0, i16 4
  %17 = getelementptr inbounds i8, ptr %3, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %16, ptr %17, i16 4, i1 false)
  ret void

b3:
  %18 = getelementptr inbounds i8, ptr %3, i16 2
  %19 = load i16, ptr %18, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  ret void
}

define internal cc 1005 void @"written[Plane]"(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(134) noalias nocapture %1, ptr addrspace(1) %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca [6 x i8]
  %4 = alloca ptr addrspace(1)
  %5 = load ptr, ptr addrspace(1) %2
  %6 = addrspacecast ptr %5 to ptr addrspace(1)
  store ptr addrspace(1) %6, ptr %4, !tbaa !2
  %7 = addrspacecast ptr %3 to ptr addrspace(1)
  %8 = load ptr addrspace(1), ptr %4, !tbaa !2
  %9 = load ptr, ptr addrspace(1) %2
  %10 = getelementptr i8, ptr %9, i16 -4
  %11 = load i16, ptr %10
  %12 = mul i16 %11, 4
  call cc 1005 addrspace(1) void @std.io.File.write_raw(ptr addrspace(1) %7, ptr addrspace(1) %1, ptr addrspace(1) %8, i16 %12)
  %13 = load i8, ptr %3, !tbaa !2, !range !34
  %14 = icmp eq i8 %13, 1
  br i1 %14, label %b2, label %b3

b2:
  store i8 1, ptr addrspace(1) %0
  %15 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i8 0, ptr addrspace(1) %15
  %16 = getelementptr i8, ptr addrspace(1) %0, i16 4
  %17 = getelementptr inbounds i8, ptr %3, i16 2
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %16, ptr %17, i16 4, i1 false)
  ret void

b3:
  %18 = getelementptr inbounds i8, ptr %3, i16 2
  %19 = load i16, ptr %18, !tbaa !2
  store i8 0, ptr addrspace(1) %0
  ret void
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

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PBEG() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PC(i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU1(i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$PEND() addrspace(1)

declare cc 1005 ptr @N$TCAT(ptr, ptr) addrspace(1)

declare void @llvm.memcpy.p0.p1.i16(ptr noalias nocapture writeonly, ptr addrspace(1) noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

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
!27 = !{i8 0, i8 2}
!28 = !{i8 0, i8 3}
!29 = !{i8 0, i8 2}
!30 = !{i8 0, i8 2}
!31 = !{i8 0, i8 2}
!32 = !{i8 0, i8 2}
!33 = !{i8 0, i8 2}
!34 = !{i8 0, i8 2}
