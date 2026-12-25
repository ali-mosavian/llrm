target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [9 x i8] c"\08\00\02\00\02\00: \00"
@$str2 = internal constant [16 x i8] c"\08\00\09\00\09\00first six\00"

define internal cc 1005 i32 @Dice.iter(ptr addrspace(1) nonnull dereferenceable(4) readonly noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca [4 x i8]
  %2 = load i16, ptr addrspace(1) %0
  %3 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %4 = load i16, ptr addrspace(1) %3
  store i16 %2, ptr %1, !tbaa !2
  %5 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 %4, ptr %5, !tbaa !2
  %6 = addrspacecast ptr %1 to ptr addrspace(1)
  %7 = load i32, ptr addrspace(1) %6, !tbaa !2
  ret i32 %7
}

define internal cc 1005 i32 @Rolls.next(ptr addrspace(1) nonnull dereferenceable(4) noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca [4 x i8]
  %2 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %3 = load i16, ptr addrspace(1) %2
  %4 = icmp eq i16 %3, 0
  br i1 %4, label %b2, label %b3

b2:
  store i32 1, ptr %1, !tbaa !2
  %5 = addrspacecast ptr %1 to ptr addrspace(1)
  %6 = load i32, ptr addrspace(1) %5, !tbaa !2
  ret i32 %6

b3:
  br label %b4

b4:
  %7 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %8 = load i16, ptr addrspace(1) %7
  %9 = sub i16 %8, 1
  %10 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %9, ptr addrspace(1) %10
  %11 = load i16, ptr addrspace(1) %0
  %12 = mul i16 %11, 25173
  %13 = add i16 %12, 13849
  store i16 %13, ptr addrspace(1) %0
  %14 = load i16, ptr addrspace(1) %0
  %15 = lshr i16 %14, 8
  %16 = urem i16 %15, 6
  %17 = add i16 %16, 1
  store i16 0, ptr %1, !tbaa !2
  %18 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 %17, ptr %18, !tbaa !2
  %19 = addrspacecast ptr %1 to ptr addrspace(1)
  %20 = load i32, ptr addrspace(1) %19, !tbaa !2
  ret i32 %20
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca [4 x i8]
  %2 = alloca [4 x i8]
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca [4 x i8]
  %7 = alloca [4 x i8]
  %8 = alloca [4 x i8]
  %9 = alloca i16
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca i16
  %13 = alloca [12 x i8]
  %14 = alloca i16
  %15 = alloca [4 x i8]
  store i16 2024, ptr %15, !tbaa !2
  %16 = getelementptr inbounds i8, ptr %15, i16 2
  store i16 60, ptr %16, !tbaa !2
  store i16 0, ptr %14, !tbaa !2
  store i16 6, ptr %11, !tbaa !2
  store i16 6, ptr %12, !tbaa !2
  store i16 0, ptr %10, !tbaa !2
  store i16 6, ptr %9, !tbaa !2
  br label %b2

b2:
  %17 = load i16, ptr %10, !tbaa !2
  %18 = load i16, ptr %9, !tbaa !2
  %19 = icmp slt i16 %17, %18
  br i1 %19, label %b3, label %b5

b3:
  %20 = load i16, ptr %10, !tbaa !2
  %21 = load i16, ptr %14, !tbaa !2
  %22 = sub i16 %20, 0
  %23 = getelementptr inbounds i16, ptr %13, i16 %22
  store i16 %21, ptr %23, !tbaa !2
  br label %b4

b4:
  %24 = load i16, ptr %10, !tbaa !2
  %25 = add nsw i16 %24, 1
  store i16 %25, ptr %10, !tbaa !2
  br label %b2

b5:
  %26 = addrspacecast ptr %15 to ptr addrspace(1)
  %27 = call cc 1005 addrspace(1) i32 @Dice.iter(ptr addrspace(1) %26)
  %28 = addrspacecast ptr %7 to ptr addrspace(1)
  store i32 %27, ptr addrspace(1) %28, !tbaa !2
  call void @llvm.memcpy.p0.p0.i16(ptr %8, ptr %7, i16 4, i1 false)
  br label %b6

b6:
  br label %b7

b7:
  %29 = addrspacecast ptr %8 to ptr addrspace(1)
  %30 = call cc 1005 addrspace(1) i32 @Rolls.next(ptr addrspace(1) %29)
  %31 = addrspacecast ptr %6 to ptr addrspace(1)
  store i32 %30, ptr addrspace(1) %31, !tbaa !2
  %32 = load i8, ptr %6, !tbaa !2, !range !11
  %33 = icmp eq i8 %32, 0
  br i1 %33, label %b11, label %b10

b8:
  store i16 0, ptr %4, !tbaa !2
  store i16 6, ptr %3, !tbaa !2
  br label %b15

b9:
  br label %b6

b10:
  br label %b8

b11:
  %34 = getelementptr inbounds i8, ptr %6, i16 2
  %35 = load i16, ptr %34, !tbaa !2
  %36 = getelementptr inbounds i8, ptr %6, i16 2
  %37 = load i16, ptr %36, !tbaa !2
  store i16 %37, ptr %5, !tbaa !2
  %38 = load i16, ptr %5, !tbaa !2
  %39 = sub i16 %38, 1
  %40 = icmp ult i16 %39, 6
  br i1 %40, label %b13, label %b12, !prof !10

b12:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b13:
  %41 = sub i16 %39, 0
  %42 = getelementptr inbounds i16, ptr %13, i16 %41
  %43 = load i16, ptr %42, !tbaa !2
  %44 = add i16 %43, 1
  %45 = sub i16 %39, 0
  %46 = getelementptr inbounds i16, ptr %13, i16 %45
  store i16 %44, ptr %46, !tbaa !2
  br label %b9

b15:
  %47 = load i16, ptr %4, !tbaa !2
  %48 = load i16, ptr %3, !tbaa !2
  %49 = icmp slt i16 %47, %48
  br i1 %49, label %b16, label %b18

b16:
  %50 = load i16, ptr %4, !tbaa !2
  %51 = add i16 %50, 1
  call cc 1005 addrspace(1) void @N$PI2(i16 %51)
  %52 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %52)
  %53 = load i16, ptr %4, !tbaa !2
  %54 = icmp ult i16 %53, 6
  br i1 %54, label %b19, label %b12, !prof !10

b17:
  %55 = load i16, ptr %4, !tbaa !2
  %56 = add nsw i16 %55, 1
  store i16 %56, ptr %4, !tbaa !2
  br label %b15

b18:
  store i16 7, ptr %2, !tbaa !2
  %57 = getelementptr inbounds i8, ptr %2, i16 2
  store i16 100, ptr %57, !tbaa !2
  br label %b20

b19:
  %58 = sub i16 %53, 0
  %59 = getelementptr inbounds i16, ptr %13, i16 %58
  %60 = load i16, ptr %59, !tbaa !2
  call cc 1005 addrspace(1) void @N$PFLD(i8 zeroext 2, i8 zeroext 10, i8 zeroext 32, i8 zeroext 0)
  call cc 1005 addrspace(1) void @N$PU2(i16 %60)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b17

b20:
  br label %b21

b21:
  %61 = addrspacecast ptr %2 to ptr addrspace(1)
  %62 = call cc 1005 addrspace(1) i32 @Rolls.next(ptr addrspace(1) %61)
  %63 = addrspacecast ptr %1 to ptr addrspace(1)
  store i32 %62, ptr addrspace(1) %63, !tbaa !2
  %64 = load i8, ptr %1, !tbaa !2, !range !11
  %65 = icmp eq i8 %64, 0
  br i1 %65, label %b25, label %b24

b22:
  ret i16 0

b23:
  br label %b20

b24:
  br label %b22

b25:
  %66 = getelementptr inbounds i8, ptr %1, i16 2
  %67 = load i16, ptr %66, !tbaa !2
  %68 = getelementptr inbounds i8, ptr %1, i16 2
  %69 = load i16, ptr %68, !tbaa !2
  store i16 %69, ptr %0, !tbaa !2
  %70 = load i16, ptr %0, !tbaa !2
  %71 = icmp eq i16 %70, 6
  br i1 %71, label %b26, label %b27

b26:
  %72 = getelementptr i8, ptr @$str2, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %72)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b22

b27:
  br label %b28

b28:
  br label %b23
}

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PFLD(i8, i8, i8, i8) addrspace(1) memory(inaccessiblemem: readwrite)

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
