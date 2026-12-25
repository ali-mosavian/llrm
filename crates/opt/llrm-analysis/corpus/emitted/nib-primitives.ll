target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$f32_3fc00000 = internal constant [4 x i8] c"\00\00\C0?"
@$f64_4002000000000000 = internal constant [8 x i8] c"\00\00\00\00\00\00\02@"

define internal cc 1005 i8 @bool_value() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  ret i8 1
}

define internal cc 1005 i8 @char_value() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  ret i8 65
}

define internal cc 1005 i8 @i8_value() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  ret i8 -128
}

define internal cc 1005 i8 @u8_value() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  ret i8 -1
}

define internal cc 1005 i16 @i16_value() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  ret i16 -32768
}

define internal cc 1005 i16 @u16_value() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  ret i16 -1
}

define internal cc 1005 i32 @i32_value() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  ret i32 -2147483648
}

define internal cc 1005 i32 @u32_value() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  ret i32 -1
}

define internal cc 1005 float @f32_value() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = load float, ptr @$f32_3fc00000, !tbaa !2
  ret float %0
}

define internal cc 1005 double @f64_value() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = load double, ptr @$f64_4002000000000000, !tbaa !2
  %1 = fneg double %0
  ret double %1
}

define internal cc 1005 i32 @unsigned_divide(i32 %0, i32 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = udiv i32 %0, %1
  ret i32 %2
}

define internal cc 1005 i16 @unsigned_remainder(i16 %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = urem i16 %0, %1
  ret i16 %2
}

define internal cc 1005 i8 @unsigned_less(i16 %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = icmp ult i16 %0, %1
  %3 = zext i1 %2 to i8
  ret i8 %3
}

define internal cc 1005 float @float_product(float %0, float %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = fmul float %0, %1
  ret float %2
}

define internal cc 1005 void @nothing() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  ret void
}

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
