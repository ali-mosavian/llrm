target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$arguments$1 = internal global [4 x i8] zeroinitializer
@$string4 = internal constant <{ [2 x i8], ptr, [10 x i8] }> <{ [2 x i8] c"\09\00", ptr getelementptr (i8, ptr @$string4, i16 4), [10 x i8] c"123456789\00" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  store i32 0, ptr @$arguments$1, !tbaa !2
  %0 = tail call cc 1000 addrspace(1) i32 @"BENCHCRC&"(ptr @$arguments$1)
  %1 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %0)
  %2 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %1)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %2)
  ret void
}

define cc 1000 i32 @"BENCHCRC&"(ptr dereferenceable(4) nonnull noundef nocapture nofree readonly "llrm.reads"="0:4" "llrm.writes"="" %0) addrspace(1) noinline runtimeframe "llrm-fp-eval"="x87-extended" norecurse {
b1:
  %1 = alloca [4 x i8]
  call void @llvm.memset.p0.i16(ptr nonnull %1, i8 0, i16 4, i1 false)
  call cc 1005 addrspace(1) void @llrm.qb.B$SASS(ptr @$string4, ptr nonnull %1)
  %2 = load i32, ptr %0
  %3 = xor i32 %2, -1
  %4 = getelementptr inbounds nuw i8, ptr %1, i16 2
  %data1 = load ptr, ptr %4
  br label %b5

5:
  %6 = add nuw nsw i16 %8, 1
  %exitcond1 = icmp eq i16 %6, 9
  br i1 %exitcond1, label %b6, label %b5

b5:
  %7 = phi i32 [ %3, %b1 ], [ %19, %5 ]
  %8 = phi i16 [ 0, %b1 ], [ %6, %5 ]
  %9 = getelementptr i8, ptr %data1, i16 %8
  %byte = load i8, ptr %9
  %10 = zext i8 %byte to i32
  %11 = xor i32 %7, %10
  br label %b10

b6:
  %12 = xor i32 %19, -1
  call cc 1005 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %1)
  ret i32 %12

b10:
  %13 = phi i16 [ %20, %b10 ], [ 8, %b5 ]
  %14 = phi i32 [ %11, %b5 ], [ %19, %b10 ]
  %15 = lshr i32 %14, 1
  %16 = and i32 %14, 1
  %17 = icmp eq i32 %16, 0
  %18 = select i1 %17, i32 0, i32 -306674912
  %19 = xor i32 %18, %15
  %20 = add nsw i16 %13, -1
  %exitcond = icmp eq i16 %20, 0
  br i1 %exitcond, label %5, label %b10
}

declare cc 1005 ptr @llrm.qb.B$STI4(i32) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$LTRM(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare cc 1005 void @llrm.qb.B$SASS(ptr, ptr) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$FMID(ptr releases, i16, i16) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended" nocallback

declare cc 1005 i16 @llrm.qb.B$FASC(ptr releases) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended" nocallback

declare cc 1005 void @llrm.qb.B$STDL(ptr) addrspace(1) nocallback nounwind

declare i16 @llvm.smax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.smin.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
