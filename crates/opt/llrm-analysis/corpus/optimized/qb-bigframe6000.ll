target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1000 addrspace(1) void @BIG()
  ret void
}

define cc 1000 void @BIG() addrspace(1) mustprogress "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [6000 x i8]
  %1 = addrspacecast ptr %0 to ptr addrspace(1)
  %2 = addrspacecast ptr addrspace(1) %1 to ptr
  %3 = getelementptr inbounds nuw i8, ptr %2, i16 5998
  call void @llvm.memset.p0.i16(ptr align 2 %0, i8 0, i16 6000, i1 false)
  store i8 120, ptr %3
  %4 = call cc 1005 addrspace(1) ptr @llrm.qb.B$LDFS(ptr addrspace(1) %1, i16 6000)
  %5 = call cc 1005 addrspace(1) ptr @llrm.qb.B$FMID(ptr %4, i16 5999, i16 1)
  call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %5)
  ret void
}

declare cc 1005 void @llrm.qb.B$SMID(ptr addrspace(1), i16, ptr releases, i16, i16) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended" nocallback

declare cc 1005 ptr @llrm.qb.B$LDFS(ptr addrspace(1), i16) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$FMID(ptr releases, i16, i16) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended" nocallback

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) nocallback noreturn

declare i16 @llvm.smin.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.smax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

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
