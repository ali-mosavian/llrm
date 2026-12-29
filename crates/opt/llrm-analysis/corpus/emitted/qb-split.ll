target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [8 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"A%" = internal global [1 x i16] zeroinitializer, align 1
@"B%" = internal global [1 x i16] zeroinitializer, align 1
@"R%" = internal global [1 x i16] zeroinitializer, align 1
@"I%" = internal global [1 x i16] zeroinitializer, align 1
@$string3 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string3, i16 4), [2 x i8] c"R=" }>
@$string4 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string4, i16 4), [4 x i8] c"DONE" }>

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  store i16 0, ptr @"R%", !tbaa !2
  store i16 2, ptr @"A%", !tbaa !2
  store i16 1, ptr @"I%", !tbaa !2
  store i16 10, ptr @$data, !tbaa !2
  %0 = getelementptr i8, ptr @$data, i16 2
  store i16 1, ptr %0, !tbaa !2
  br label %b2

b2:
  %1 = getelementptr i8, ptr @$data, i16 2
  %2 = load i16, ptr %1, !tbaa !2
  %3 = icmp sge i16 %2, 0
  br i1 %3, label %b3, label %b4

b3:
  %4 = load i16, ptr @"I%", !tbaa !2
  %5 = load i16, ptr @$data, !tbaa !2
  %6 = icmp sle i16 %4, %5
  br i1 %6, label %b5, label %b6

b4:
  %7 = load i16, ptr @"I%", !tbaa !2
  %8 = load i16, ptr @$data, !tbaa !2
  %9 = icmp sge i16 %7, %8
  br i1 %9, label %b5, label %b6

b5:
  %10 = load i16, ptr @"R%", !tbaa !2
  %11 = load i16, ptr @"A%", !tbaa !2
  %12 = load i16, ptr @"I%", !tbaa !2
  %13 = mul i16 %11, %12
  %14 = add i16 %10, %13
  store i16 %14, ptr @"R%", !tbaa !2
  %15 = load i16, ptr @"I%", !tbaa !2
  %16 = getelementptr i8, ptr @$data, i16 2
  %17 = load i16, ptr %16, !tbaa !2
  %18 = add nsw i16 %15, %17
  store i16 %18, ptr @"I%", !tbaa !2
  br label %b2

b6:
  store i16 3, ptr @"B%", !tbaa !2
  store i16 1, ptr @"I%", !tbaa !2
  %19 = getelementptr i8, ptr @$data, i16 4
  store i16 10, ptr %19, !tbaa !2
  %20 = getelementptr i8, ptr @$data, i16 6
  store i16 1, ptr %20, !tbaa !2
  br label %b7

b7:
  %21 = getelementptr i8, ptr @$data, i16 6
  %22 = load i16, ptr %21, !tbaa !2
  %23 = icmp sge i16 %22, 0
  br i1 %23, label %b8, label %b9

b8:
  %24 = load i16, ptr @"I%", !tbaa !2
  %25 = getelementptr i8, ptr @$data, i16 4
  %26 = load i16, ptr %25, !tbaa !2
  %27 = icmp sle i16 %24, %26
  br i1 %27, label %b10, label %b11

b9:
  %28 = load i16, ptr @"I%", !tbaa !2
  %29 = getelementptr i8, ptr @$data, i16 4
  %30 = load i16, ptr %29, !tbaa !2
  %31 = icmp sge i16 %28, %30
  br i1 %31, label %b10, label %b11

b10:
  %32 = load i16, ptr @"R%", !tbaa !2
  %33 = load i16, ptr @"B%", !tbaa !2
  %34 = load i16, ptr @"I%", !tbaa !2
  %35 = mul i16 %33, %34
  %36 = add i16 %32, %35
  store i16 %36, ptr @"R%", !tbaa !2
  %37 = load i16, ptr @"I%", !tbaa !2
  %38 = getelementptr i8, ptr @$data, i16 6
  %39 = load i16, ptr %38, !tbaa !2
  %40 = add nsw i16 %37, %39
  store i16 %40, ptr @"I%", !tbaa !2
  br label %b7

b11:
  call cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string3)
  %41 = load i16, ptr @"R%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %41)
  call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string4)
  ret void
}

declare cc 1000 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$PESD(ptr) addrspace(1)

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
