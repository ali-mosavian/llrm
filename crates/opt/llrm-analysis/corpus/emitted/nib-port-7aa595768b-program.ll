target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$f64_4000000000000000 = internal constant [8 x i8] c"\00\00\00\00\00\00\00@"
@$f64_401c000000000000 = internal constant [8 x i8] c"\00\00\00\00\00\00\1C@"

define internal cc 1005 double @half(double %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = load double, ptr @$f64_4000000000000000, !tbaa !2
  %2 = fdiv double %0, %1
  ret double %2
}

define internal cc 1005 i16 @value() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca double
  %1 = load double, ptr @$f64_401c000000000000, !tbaa !2
  store double %1, ptr %0, !tbaa !2
  %2 = load double, ptr %0, !tbaa !2
  %3 = call cc 1005 addrspace(1) double @half(double %2)
  %4 = call { i16, i1 } @llvm.experimental.fptosi.checked.i16.f64(double %3)
  %5 = extractvalue { i16, i1 } %4, 0
  %6 = extractvalue { i16, i1 } %4, 1
  %7 = icmp ne i1 %6, false
  br i1 %7, label %b3, label %b2, !prof !10

b2:
  call cc 1005 addrspace(1) void @N$ECNV()
  unreachable

b3:
  ret i16 %5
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
