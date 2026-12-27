target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(inaccessiblemem: readwrite) {
b1:
  %0 = fmul float 0x3FDA3D70A0000000, 1.000000e+02
  %1 = tail call { i32, i1 } @llvm.experimental.fptosi.checked.i32.f32(float %0)
  %2 = extractvalue { i32, i1 } %1, 1
  br i1 %2, label %b3, label %b2, !prof !10

b2:
  tail call cc 1005 addrspace(1) void @N$ECNV()
  unreachable

b3:
  %3 = extractvalue { i32, i1 } %1, 0
  tail call cc 1005 addrspace(1) void @N$PI4(i32 %3)
  tail call cc 1005 addrspace(1) void @N$PN()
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
