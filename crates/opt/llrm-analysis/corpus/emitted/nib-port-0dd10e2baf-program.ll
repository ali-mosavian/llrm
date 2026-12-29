target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$f64_401f99999999999a = internal constant [8 x i8] c"\9A\99\99\99\99\99\1F@"

define internal cc 1005 i16 @value() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = load double, ptr @$f64_401f99999999999a, !tbaa !2
  %1 = fneg double %0
  %2 = call { i16, i1 } @llvm.experimental.fptosi.checked.i16.f64(double %1)
  %3 = extractvalue { i16, i1 } %2, 0
  %4 = extractvalue { i16, i1 } %2, 1
  %5 = icmp ne i1 %4, false
  br i1 %5, label %b3, label %b2, !prof !10

b2:
  call cc 1005 addrspace(1) void @N$ECNV()
  unreachable

b3:
  ret i16 %3
}

declare { i16, i1 } @llvm.experimental.fptosi.checked.i16.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @N$ECNV() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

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
