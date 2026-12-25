target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = global [0 x i8] zeroinitializer
@"X%" = global [1 x i16] zeroinitializer, align 2
@$clearTable = internal constant <{ [4 x i8], ptr, [2 x i8] }> <{ [4 x i8] c"\01\00\01\00", ptr @"X%", [2 x i8] c"\02\00" }>, align 2
@$arguments$3 = global [2 x i8] zeroinitializer
@$string5 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string5, i16 4), [2 x i8] c"ok" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn {
b1:
  store i16 5, ptr @"X%", !tbaa !2
  tail call cc 1005 addrspace(1) void @llrm.qb.B$SCLR(i16 4096, i16 -1, ptr @$clearTable)
  %0 = load i16, ptr @"X%", !tbaa !2
  %1 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI2(i16 %0)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %1)
  store i16 10, ptr @$arguments$3, !tbaa !2
  tail call cc 1000 addrspace(1) void @DEEP(ptr @$arguments$3)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string5)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

define cc 1000 void @DEEP(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" memory(argmem: read) nounwind nofree nosync {
b1:
  %1 = alloca i16
  %2 = load i16, ptr %0
  %3 = icmp sgt i16 %2, 0
  br i1 %3, label %b2, label %b4

b2:
  %4 = add nsw i16 %2, -1
  store i16 %4, ptr %1, !tbaa !2
  call cc 1000 addrspace(1) void @DEEP(ptr %1)
  br label %b4

b4:
  ret void
}

declare cc 1005 void @llrm.qb.B$SCLR(i16, i16, ptr) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$STI2(i16) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nocallback nounwind noreturn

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
