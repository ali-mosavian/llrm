target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@P$ = internal global [4 x i8] zeroinitializer
@$string3 = internal constant <{ [2 x i8], ptr, [14 x i8] }> <{ [2 x i8] c"\0E\00", ptr getelementptr (i8, ptr @$string3, i16 4), [14 x i8] c"Oliver|Scrooge" }>
@$string4 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string4, i16 4), [4 x i8] c"SUM=" }>
@$string5 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string5, i16 4), [4 x i8] c"LEN=" }>
@$string6 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string6, i16 4), [4 x i8] c"MID=" }>
@$string8 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string8, i16 4), [6 x i8] c"TEMP=\00" }>
@$string9 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string9, i16 4), [2 x i8] c"x\00" }>
@$string10 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string10, i16 4), [2 x i8] c"ab" }>
@$string11 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string11, i16 4), [2 x i8] c"ab" }>
@$string12 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string12, i16 4), [4 x i8] c"ONE=" }>
@$string13 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string13, i16 4), [4 x i8] c"CHR=" }>
@$string14 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string14, i16 4), [2 x i8] c"x\00" }>
@E$.0 = internal global i16 0

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %slot2 = alloca i8
  %view2 = alloca [4 x i8]
  %slot3 = alloca i8
  %view3 = alloca [4 x i8]
  %slot4 = alloca i8
  %view4 = alloca [4 x i8]
  tail call cc 1005 addrspace(1) void @llrm.qb.B$SASS(ptr @$string3, ptr @P$)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string4)
  %length17 = load i16, ptr @P$
  %0 = icmp slt i16 %length17, 1
  br i1 %0, label %11, label %1

1:
  %data11 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @P$, i16 2)
  %2 = sub i16 0, %length17
  %3 = getelementptr i8, ptr %data11, i16 %length17
  br label %4

4:
  %5 = phi i16 [ %math, %4 ], [ %2, %1 ]
  %6 = phi i32 [ 0, %1 ], [ %9, %4 ]
  %7 = getelementptr i8, ptr %3, i16 %5
  %byte6 = load i8, ptr %7
  %8 = zext i8 %byte6 to i32
  %9 = add i32 %6, %8
  %10 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %5, i16 1)
  %math = extractvalue { i16, i1 } %10, 0
  %ov = extractvalue { i16, i1 } %10, 1
  br i1 %ov, label %11, label %4

11:
  %12 = phi i32 [ 0, %b1 ], [ %9, %4 ]
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %12)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string5)
  %length7 = load i16, ptr @P$
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %length7)
  %length6 = load i16, ptr @E$.0
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %length6)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string6)
  %length16 = load i16, ptr @P$
  %13 = tail call i16 @llvm.smax.i16(i16 %length16, i16 0)
  %14 = tail call i16 @llvm.umin.i16(i16 %13, i16 3)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %14)
  %length15 = load i16, ptr @P$
  %15 = add i16 %length15, -12
  %16 = tail call i16 @llvm.smax.i16(i16 %15, i16 0)
  %17 = tail call i16 @llvm.umin.i16(i16 %16, i16 5)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %17)
  %length14 = load i16, ptr @P$
  %18 = add i16 %length14, -13
  %19 = icmp sgt i16 %18, 0
  %20 = zext i1 %19 to i16
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %20)
  %length13 = load i16, ptr @P$
  %21 = add i16 %length13, -14
  %22 = icmp sgt i16 %21, 0
  %23 = zext i1 %22 to i16
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %23)
  %length12 = load i16, ptr @P$
  %24 = add i16 %length12, -98
  %25 = icmp sgt i16 %24, 0
  %26 = zext i1 %25 to i16
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %26)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 0)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string8)
  %27 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LEFT(ptr @P$, i16 2)
  %28 = tail call cc 1005 addrspace(1) i16 @llrm.qb.B$FASC(ptr %27)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %28)
  %29 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @P$, ptr @$string9)
  %30 = tail call cc 1005 addrspace(1) i16 @llrm.qb.B$FASC(ptr %29)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %30)
  %31 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @P$, ptr @$string10)
  %length5 = load i16, ptr %31
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %length5)
  %32 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @P$, ptr @$string11)
  %33 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$FMID(ptr %32, i16 3, i16 4)
  %length4 = load i16, ptr %33
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %length4)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string12)
  %data7 = load ptr, ptr getelementptr (i8, ptr @P$, i16 2)
  %34 = getelementptr i8, ptr %data7, i16 1
  %byte5 = load i8, ptr %34
  %35 = zext i8 %byte5 to i16
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %35)
  %data5 = load ptr, ptr getelementptr (i8, ptr @P$, i16 2)
  %36 = getelementptr i8, ptr %data5, i16 13
  %byte4 = load i8, ptr %36
  %37 = zext i8 %byte4 to i16
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %37)
  %data3 = load ptr, ptr getelementptr (i8, ptr @P$, i16 2)
  %byte3 = load i8, ptr %data3
  %38 = zext i8 %byte3 to i16
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %38)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string13)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 65)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 1)
  store i8 67, ptr %slot4
  store i16 1, ptr %view4
  %39 = getelementptr inbounds nuw i8, ptr %view4, i16 2
  store ptr %slot4, ptr %39
  store i8 68, ptr %slot3
  store i16 1, ptr %view3
  %40 = getelementptr inbounds nuw i8, ptr %view3, i16 2
  store ptr %slot3, ptr %40
  %41 = call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr nonnull %view4, ptr nonnull %view3)
  call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr %41)
  store i8 -56, ptr %slot2
  store i16 1, ptr %view2
  %42 = getelementptr inbounds nuw i8, ptr %view2, i16 2
  store ptr %slot2, ptr %42
  %43 = call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr nonnull %view2, ptr @$string14)
  %length = load i16, ptr %43
  call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %length)
  call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 255)
  call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 0)
  ret void
}

define cc 1000 i16 @"EDGE%"(ptr dereferenceable(4) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %1, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %2) addrspace(1) mustprogress "llrm-fp-eval"="x87-extended" memory(argmem: read) willreturn nounwind nofree nosync norecurse {
b1:
  %3 = load i16, ptr %1
  %4 = load i16, ptr %2
  %length1 = load i16, ptr %0
  %5 = sub i16 %length1, %3
  %6 = add i16 %5, 1
  %7 = tail call i16 @llvm.smax.i16(i16 %6, i16 0)
  %8 = tail call i16 @llvm.smin.i16(i16 %4, i16 %7)
  ret i16 %8
}

define cc 1000 i32 @"SUM&"(ptr dereferenceable(4) nonnull noundef nocapture nofree readonly "llrm.reads"="0:4" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" memory(read, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  %length1 = load i16, ptr %0
  %1 = icmp slt i16 %length1, 1
  br i1 %1, label %b6, label %2

2:
  %3 = getelementptr inbounds nuw i8, ptr %0, i16 2
  %data1 = load ptr, ptr %3
  %4 = sub i16 0, %length1
  %5 = getelementptr i8, ptr %data1, i16 %length1
  br label %b5

b5:
  %6 = phi i16 [ %math, %b5 ], [ %4, %2 ]
  %7 = phi i32 [ 0, %2 ], [ %10, %b5 ]
  %8 = getelementptr i8, ptr %5, i16 %6
  %byte = load i8, ptr %8
  %9 = zext i8 %byte to i32
  %10 = add i32 %7, %9
  %11 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %6, i16 1)
  %math = extractvalue { i16, i1 } %11, 0
  %ov = extractvalue { i16, i1 } %11, 1
  br i1 %ov, label %b6, label %b5

b6:
  %12 = phi i32 [ 0, %b1 ], [ %10, %b5 ]
  ret i32 %12
}

declare cc 1005 void @llrm.qb.B$SASS(ptr, ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI4(i32) addrspace(1) nocallback

declare cc 1005 i16 @llrm.qb.B$FLEN(ptr) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended" nocallback

declare cc 1005 void @llrm.qb.B$PSI2(i16) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$LEFT(ptr, i16) addrspace(1) nocallback

declare cc 1005 i16 @llrm.qb.B$FASC(ptr releases) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended" nocallback

declare cc 1005 ptr @llrm.qb.B$SCAT(ptr, ptr) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$FMID(ptr releases, i16, i16) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended" nocallback

declare cc 1005 ptr @llrm.qb.B$FCHR(i16) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended" nocallback

declare i16 @llvm.smax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.smin.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.umin.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare { i16, i1 } @llvm.uadd.with.overflow.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
