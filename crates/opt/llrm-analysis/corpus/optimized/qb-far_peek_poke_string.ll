target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal unnamed_addr global [4 x i8] zeroinitializer
@A$ = internal global [4 x i8] zeroinitializer
@B$ = internal global [4 x i8] zeroinitializer
@"N&" = internal unnamed_addr global [1 x i32] zeroinitializer, align 4
@$string3 = internal constant <{ [2 x i8], ptr, [16 x i8] }> <{ [2 x i8] c"\10\00", ptr getelementptr (i8, ptr @$string3, i16 4), [16 x i8] c"Hello, Far World" }>
@$string4 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string4, i16 4), [2 x i8] c"!\00" }>
@"P%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@b$seg = external global [2 x i8]
@"I%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$string6 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string6, i16 4), [2 x i8] c"|\00" }>
@$string7 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string7, i16 4), [2 x i8] c"|\00" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$SASS(ptr @$string3, ptr @A$)
  %0 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @A$, ptr @$string4)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$SASS(ptr %0, ptr @B$)
  %1 = tail call cc 1005 addrspace(1) i16 @llrm.qb.B$SADD(ptr @A$)
  store i16 %1, ptr @"P%", !tbaa !2
  store i16 ptrtoint (ptr addrspace(2) addrspacecast (ptr @A$ to ptr addrspace(2)) to i16), ptr @b$seg, !tbaa !2
  store i16 0, ptr @"I%", !tbaa !2
  %length1 = load i16, ptr @A$
  %2 = add i16 %length1, -1
  store i16 %2, ptr @$data, !tbaa !2
  store i16 1, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 2), !tbaa !2
  br label %b2

b2:
  %3 = phi i16 [ %29, %b9 ], [ 0, %b1 ]
  %4 = phi i16 [ %28, %b9 ], [ 1, %b1 ]
  %5 = icmp sgt i16 %4, -1
  br i1 %5, label %b3, label %b4

b3:
  %6 = load i16, ptr @$data, !tbaa !2
  %7 = icmp sgt i16 %3, %6
  br i1 %7, label %b6, label %b5

b4:
  %8 = load i16, ptr @$data, !tbaa !2
  %9 = icmp slt i16 %3, %8
  br i1 %9, label %b6, label %b5

b5:
  %10 = load i16, ptr @"P%", !tbaa !2
  %11 = load i16, ptr @b$seg, !tbaa !2
  %12 = inttoptr i16 %11 to ptr addrspace(2)
  %13 = addrspacecast ptr addrspace(2) %12 to ptr addrspace(1)
  %14 = getelementptr i8, ptr addrspace(1) %13, i16 %10
  %15 = getelementptr i8, ptr addrspace(1) %14, i16 %3
  %16 = load volatile i8, ptr addrspace(1) %15
  %17 = load i32, ptr @"N&", align 4, !tbaa !2
  %18 = zext i8 %16 to i32
  %19 = add i32 %17, %18
  store i32 %19, ptr @"N&", align 4, !tbaa !2
  %20 = add i8 %16, -65
  %21 = icmp ult i8 %20, 26
  br i1 %21, label %b7, label %b8

b6:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$DSG0()
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @A$)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string6)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @B$)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string7)
  %22 = load i32, ptr @"N&", align 4, !tbaa !2
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 %22)
  %length = load i16, ptr @A$
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %length)
  ret void

b7:
  %23 = or disjoint i8 %16, 32
  br label %26

b8:
  %24 = add i8 %16, -97
  %25 = icmp ult i8 %24, 26
  br i1 %25, label %b10, label %b9

26:
  %sink = phi i8 [ %30, %b10 ], [ %23, %b7 ]
  store volatile i8 %sink, ptr addrspace(1) %15
  br label %b9

b9:
  %27 = load i16, ptr @"I%", !tbaa !2
  %28 = load i16, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 2), !tbaa !2
  %29 = add nsw i16 %28, %27
  store i16 %29, ptr @"I%", !tbaa !2
  br label %b2

b10:
  %30 = add nsw i8 %16, -32
  br label %26
}

declare cc 1005 void @llrm.qb.B$SASS(ptr, ptr) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$SCAT(ptr, ptr) addrspace(1) nocallback

declare cc 1005 i16 @llrm.qb.B$SADD(ptr) addrspace(1) nocallback

declare cc 1005 i16 @llrm.qb.B$FLEN(ptr) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended" nocallback

declare cc 1005 void @llrm.qb.B$DSG0() addrspace(1) nocallback nounwind

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PSI4(i32) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1) nocallback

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
