target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [17 x i8] c"\08\00\0A\00\0A\00 .:-=+*#%@\00"
@$str2 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str3 = internal constant [12 x i8] c"\08\00\05\00\05\00step \00"
@$str4 = internal constant [15 x i8] c"\08\00\08\00\08\00, limit \00"

define internal cc 1005 i16 @escape(i32 %0, i32 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca i32
  %3 = alloca i32
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i32
  %7 = alloca i32
  store i32 0, ptr %7, !tbaa !2
  store i32 0, ptr %6, !tbaa !2
  store i16 0, ptr %5, !tbaa !2
  store i16 40, ptr %4, !tbaa !2
  br label %b2

b2:
  %8 = load i16, ptr %5, !tbaa !2
  %9 = load i16, ptr %4, !tbaa !2
  %10 = icmp ult i16 %8, %9
  br i1 %10, label %b3, label %b5

b3:
  %11 = load i32, ptr %7, !tbaa !2
  %12 = load i32, ptr %7, !tbaa !2
  %13 = call i32 @llvm.smul.fix.i32(i32 %11, i32 %12, i32 12)
  store i32 %13, ptr %3, !tbaa !2
  %14 = load i32, ptr %6, !tbaa !2
  %15 = load i32, ptr %6, !tbaa !2
  %16 = call i32 @llvm.smul.fix.i32(i32 %14, i32 %15, i32 12)
  store i32 %16, ptr %2, !tbaa !2
  %17 = load i32, ptr %3, !tbaa !2
  %18 = load i32, ptr %2, !tbaa !2
  %19 = add i32 %17, %18
  %20 = icmp sgt i32 %19, 16384
  br i1 %20, label %b6, label %b7

b4:
  %21 = load i16, ptr %5, !tbaa !2
  %22 = add nuw i16 %21, 1
  store i16 %22, ptr %5, !tbaa !2
  br label %b2

b5:
  ret i16 40

b6:
  %23 = load i16, ptr %5, !tbaa !2
  ret i16 %23

b7:
  br label %b8

b8:
  %24 = load i32, ptr %7, !tbaa !2
  %25 = call i32 @llvm.smul.fix.i32(i32 8192, i32 %24, i32 12)
  %26 = load i32, ptr %6, !tbaa !2
  %27 = call i32 @llvm.smul.fix.i32(i32 %25, i32 %26, i32 12)
  %28 = add i32 %27, %1
  store i32 %28, ptr %6, !tbaa !2
  %29 = load i32, ptr %3, !tbaa !2
  %30 = load i32, ptr %2, !tbaa !2
  %31 = sub i32 %29, %30
  %32 = add i32 %31, %0
  store i32 %32, ptr %7, !tbaa !2
  br label %b4
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i8
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i32
  %5 = alloca ptr
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i32
  %9 = alloca i32
  %10 = alloca i32
  %11 = alloca i32
  %12 = alloca ptr
  %13 = getelementptr i8, ptr @$str1, i16 6
  store ptr %13, ptr %12, !tbaa !2
  store i32 -9011, ptr %11, !tbaa !2
  store i32 4915, ptr %10, !tbaa !2
  store i32 204, ptr %9, !tbaa !2
  store i32 446, ptr %8, !tbaa !2
  store i16 0, ptr %7, !tbaa !2
  store i16 22, ptr %6, !tbaa !2
  br label %b2

b2:
  %14 = load i16, ptr %7, !tbaa !2
  %15 = load i16, ptr %6, !tbaa !2
  %16 = icmp slt i16 %14, %15
  br i1 %16, label %b3, label %b5

b3:
  %17 = getelementptr i8, ptr @$str2, i16 6
  store ptr %17, ptr %5, !tbaa !2
  %18 = load i32, ptr %10, !tbaa !2
  %19 = load i16, ptr %7, !tbaa !2
  %20 = sext i16 %19 to i32
  %21 = shl i32 %20, 12
  %22 = load i32, ptr %8, !tbaa !2
  %23 = call i32 @llvm.smul.fix.i32(i32 %21, i32 %22, i32 12)
  %24 = sub i32 %18, %23
  store i32 %24, ptr %4, !tbaa !2
  store i16 0, ptr %3, !tbaa !2
  store i16 64, ptr %2, !tbaa !2
  br label %b6

b4:
  %25 = load i16, ptr %7, !tbaa !2
  %26 = add nsw i16 %25, 1
  store i16 %26, ptr %7, !tbaa !2
  br label %b2

b5:
  %27 = getelementptr i8, ptr @$str3, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %27)
  %28 = load i32, ptr %9, !tbaa !2
  call cc 1005 addrspace(1) void @N$PQ4(i32 %28, i8 zeroext 12)
  %29 = getelementptr i8, ptr @$str4, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %29)
  call cc 1005 addrspace(1) void @N$PU2(i16 40)
  call cc 1005 addrspace(1) void @N$PN()
  ret i16 0

b6:
  %30 = load i16, ptr %3, !tbaa !2
  %31 = load i16, ptr %2, !tbaa !2
  %32 = icmp slt i16 %30, %31
  br i1 %32, label %b7, label %b9

b7:
  %33 = load i32, ptr %11, !tbaa !2
  %34 = load i16, ptr %3, !tbaa !2
  %35 = sext i16 %34 to i32
  %36 = shl i32 %35, 12
  %37 = load i32, ptr %9, !tbaa !2
  %38 = call i32 @llvm.smul.fix.i32(i32 %36, i32 %37, i32 12)
  %39 = add i32 %33, %38
  %40 = load i32, ptr %4, !tbaa !2
  %41 = call cc 1005 addrspace(1) i16 @escape(i32 %39, i32 %40)
  store i16 %41, ptr %1, !tbaa !2
  %42 = load ptr, ptr %5, !tbaa !2
  %43 = getelementptr i8, ptr %42, i16 -4
  %44 = load i16, ptr %43
  %45 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %42, i16 1, i16 1)
  store ptr %45, ptr %5, !tbaa !2
  %46 = getelementptr inbounds i8, ptr %45, i16 %44
  %47 = load i16, ptr %1, !tbaa !2
  %48 = icmp eq i16 %47, 40
  br i1 %48, label %b10, label %b11

b8:
  %49 = load i16, ptr %3, !tbaa !2
  %50 = add nsw i16 %49, 1
  store i16 %50, ptr %3, !tbaa !2
  br label %b6

b9:
  %51 = load ptr, ptr %5, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr %51)
  call cc 1005 addrspace(1) void @N$PN()
  %52 = load ptr, ptr %5, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %52)
  br label %b4

b10:
  store i8 64, ptr %0, !tbaa !2
  br label %b12

b11:
  %53 = load ptr, ptr %12, !tbaa !2
  %54 = load i16, ptr %1, !tbaa !2
  %55 = urem i16 %54, 9
  %56 = getelementptr i8, ptr %53, i16 -4
  %57 = load i16, ptr %56
  %58 = icmp ult i16 %55, %57
  br i1 %58, label %b14, label %b13, !prof !10

b12:
  %59 = load i8, ptr %0, !tbaa !2
  store i8 %59, ptr %46
  %60 = getelementptr i8, ptr %45, i16 -4
  %61 = load i16, ptr %60
  %62 = getelementptr inbounds i8, ptr %45, i16 %61
  store i8 0, ptr %62
  br label %b8

b13:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b14:
  %63 = getelementptr inbounds i8, ptr %53, i16 %55
  %64 = load i8, ptr %63
  store i8 %64, ptr %0, !tbaa !2
  br label %b12
}

declare i32 @llvm.smul.fix.i32(i32, i32, i32 immarg) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i32 @llvm.sdiv.fix.i32(i32, i32, i32 immarg) nocallback nofree nosync nounwind willreturn memory(none)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PQ4(i32, i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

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
