target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 i16 @last(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode noipa runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = icmp ugt i16 %0, 31999
  br i1 %3, label %b3, label %b2, !prof !11

b2:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %4 = getelementptr inbounds i8, ptr addrspace(1) %2, i16 -1538
  %5 = load i16, ptr addrspace(1) %4
  ret i16 %5
}

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [64000 x i8]
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %0, i8 0, i16 -1536, i1 false)
  br label %b11

b9:
  %1 = addrspacecast ptr %0 to ptr addrspace(1)
  %2 = call cc 1005 addrspace(1) i16 @last(i16 32000, i16 32000, ptr addrspace(1) %1)
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %2)
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 0

b11:
  %3 = phi i16 [ %8, %b11 ], [ 0, %b1 ]
  %4 = phi i16 [ %math, %b11 ], [ -32000, %b1 ]
  %5 = add i16 %4, 32000
  %6 = getelementptr i8, ptr %0, i16 %3
  store i16 %5, ptr %6, !tbaa !2
  %7 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %4, i16 1)
  %math = extractvalue { i16, i1 } %7, 0
  %ov = extractvalue { i16, i1 } %7, 1
  %8 = add nuw i16 %3, 2
  br i1 %ov, label %b9, label %b11
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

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
!9 = !{i16 0, i16 -32768}
!10 = !{!"branch_weights", i32 1, i32 1048575}
!11 = !{!"branch_weights", i32 1048575, i32 1}
