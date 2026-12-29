target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$constant2 = internal constant [64 x i8] c"33\B3>H\E1\FA>\1F\85\EB>\85\EB\D1>33\B3>q=\8A>\\\8FB>\ECQ\B8=33\B3>\85\EB\D1>\\\8FB>\ECQ\B8\BD33\B3\BEH\E1\FA\BE\1F\85\EB\BEq=\8A\BE"
@$f32_42c80000 = internal constant [4 x i8] c"\00\00\C8B"

define internal cc 1005 float @pick(i16 %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca [64 x i8]
  store i16 16, ptr %1, !tbaa !2
  store i16 16, ptr %2, !tbaa !2
  %4 = and i16 %0, 15
  %5 = icmp ult i16 %4, 16
  br i1 %5, label %b3, label %b2, !prof !10

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %6 = sub i16 %4, 0
  %7 = getelementptr inbounds float, ptr @$constant2, i16 %6
  %8 = load float, ptr %7, !tbaa !2
  ret float %8
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i32
  %1 = call cc 1005 addrspace(1) float @pick(i16 3)
  %2 = load float, ptr @$f32_42c80000, !tbaa !2
  %3 = fmul float %1, %2
  %4 = call { i32, i1 } @llvm.experimental.fptosi.checked.i32.f32(float %3)
  %5 = extractvalue { i32, i1 } %4, 0
  %6 = extractvalue { i32, i1 } %4, 1
  %7 = icmp ne i1 %6, false
  br i1 %7, label %b3, label %b2, !prof !10

b2:
  call cc 1005 addrspace(1) void @N$ECNV()
  unreachable

b3:
  store i32 %5, ptr %0, !tbaa !2
  %8 = load i32, ptr %0, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI4(i32 %8)
  call cc 1005 addrspace(1) void @N$PN()
  ret i16 0
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare { i32, i1 } @llvm.experimental.fptosi.checked.i32.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @N$ECNV() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI4(i32) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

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
