target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$string6 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string6, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  br label %b5

b5:
  %IV.S. = phi float [ 0.000000e+00, %b1 ], [ %IV.S.next., %b9 ]
  %0 = phi i16 [ 0, %b1 ], [ %29, %b9 ]
  %1 = phi double [ 0.000000e+00, %b1 ], [ %28, %b9 ]
  %2 = fmul float %IV.S., 0x3FB99999A0000000
  %3 = fpext float %2 to double
  %4 = fpround double %3 to double
  br label %b8

b6:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %28)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string6)
  ret void

b8:
  %5 = phi double [ 0.000000e+00, %b5 ], [ %18, %b8 ]
  %6 = phi double [ 0.000000e+00, %b5 ], [ %16, %b8 ]
  %7 = phi i16 [ 0, %b5 ], [ %19, %b8 ]
  %8 = fmul double %5, %5
  %9 = fmul double %6, %6
  %10 = fsub double %8, %9
  %11 = fpround double %10 to double
  %12 = fmul double %5, %6
  %13 = fpround double %12 to double
  %14 = fadd double %13, %13
  %15 = fadd double %14, 0x3FD3333340000000
  %16 = fpround double %15 to double
  %17 = fadd double %4, %11
  %18 = fpround double %17 to double
  %19 = add nuw nsw i16 %7, 1
  %20 = fmul double %18, %18
  %21 = fmul double %16, %16
  %22 = fadd double %20, %21
  %23 = fcmp oge double %22, 4.000000e+00
  %24 = icmp eq i16 %19, 50
  %25 = or i1 %24, %23
  br i1 %25, label %b9, label %b8

b9:
  %26 = uitofp nneg i16 %19 to double
  %27 = fadd double %1, %26
  %28 = fpround double %27 to double
  %IV.S.next. = fadd float %IV.S., 1.000000e+00
  %29 = add nuw nsw i16 %0, 1
  %exitcond = icmp eq i16 %29, 10
  br i1 %exitcond, label %b6, label %b5
}

declare cc 1005 void @llrm.qb.B$PER8(double) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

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
