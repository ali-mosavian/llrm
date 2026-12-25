target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [0 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@$string3 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string3, i16 4), [6 x i8] c"start\00" }>
@$arguments$3 = internal global [2 x i8] zeroinitializer
@$string5 = internal constant <{ [2 x i8], ptr, [12 x i8] }> <{ [2 x i8] c"\0B\00", ptr getelementptr (i8, ptr @$string5, i16 4), [12 x i8] c"unreachable\00" }>
@$string6 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string6, i16 4), [2 x i8] c"x\00" }>

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string3)
  store i16 30000, ptr @$arguments$3, !tbaa !2
  call cc 1000 addrspace(1) void @DEEP(ptr @$arguments$3)
  call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string5)
  ret void
}

define cc 1000 void @DEEP(ptr dereferenceable(2) nonnull noundef %0) addrspace(1) noinline runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i16
  %2 = alloca [4 x i8]
  store i16 0, ptr %1
  call void @llvm.memset.p0.i16(ptr %2, i8 0, i16 4, i1 false)
  store i16 0, ptr %2, !tbaa !2
  %3 = getelementptr inbounds i8, ptr %2, i16 2
  store i16 0, ptr %3, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string6, ptr %2)
  %4 = load i16, ptr %0
  %5 = icmp sgt i16 %4, 0
  br i1 %5, label %b2, label %b3

b2:
  %6 = load i16, ptr %0
  %7 = sub i16 %6, 1
  store i16 %7, ptr %1, !tbaa !2
  call cc 1000 addrspace(1) void @DEEP(ptr %1)
  br label %b4

b3:
  br label %b4

b4:
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr %2)
  ret void
}

declare cc 1000 void @llrm.qb.B$PESD(ptr) addrspace(1)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare cc 1000 void @llrm.qb.B$SASS(ptr, ptr) addrspace(1)

declare cc 1000 void @llrm.qb.B$STDL(ptr) addrspace(1)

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
