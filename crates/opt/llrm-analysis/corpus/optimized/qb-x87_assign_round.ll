target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$string8 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string8, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  %0 = fmul double 0x4009249249249249, 3.700000e+00
  %1 = fadd double %0, 1.000000e+00
  %2 = fpround double %1 to double
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %2)
  %3 = fmul double %2, 3.700000e+00
  %4 = fadd double %3, 2.000000e+00
  %5 = fpround double %4 to double
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %5)
  %6 = fmul double %5, 3.700000e+00
  %7 = fadd double %6, 3.000000e+00
  %8 = fpround double %7 to double
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %8)
  %9 = fmul double %8, 3.700000e+00
  %10 = fadd double %9, 4.000000e+00
  %11 = fpround double %10 to double
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %11)
  %12 = fmul double %11, 3.700000e+00
  %13 = fadd double %12, 5.000000e+00
  %14 = fpround double %13 to double
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %14)
  %15 = fmul double %14, 3.700000e+00
  %16 = fadd double %15, 6.000000e+00
  %17 = fpround double %16 to double
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %17)
  %18 = fmul double %17, 3.700000e+00
  %19 = fadd double %18, 7.000000e+00
  %20 = fpround double %19 to double
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %20)
  %21 = fmul double %20, 3.700000e+00
  %22 = fadd double %21, 8.000000e+00
  %23 = fpround double %22 to double
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %23)
  %24 = fmul double %23, 3.700000e+00
  %25 = fadd double %24, 9.000000e+00
  %26 = fpround double %25 to double
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %26)
  %27 = fmul double %26, 3.700000e+00
  %28 = fadd double %27, 1.000000e+01
  %29 = fpround double %28 to double
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %29)
  %30 = fmul double %29, 3.700000e+00
  %31 = fadd double %30, 1.100000e+01
  %32 = fpround double %31 to double
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %32)
  %33 = fmul double %32, 3.700000e+00
  %34 = fadd double %33, 1.200000e+01
  %35 = fpround double %34 to double
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %35)
  br label %b5

b5:
  %36 = phi i16 [ %40, %b5 ], [ 20, %b1 ]
  %37 = phi float [ 1.000000e+00, %b1 ], [ %39, %b5 ]
  %38 = fadd float %37, 0x3E6AD7F2A0000000
  %39 = fpround float %38 to float
  %40 = add nsw i16 %36, -1
  %exitcond = icmp eq i16 %40, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER4(float %39)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string8)
  ret void
}

declare cc 1005 void @llrm.qb.B$PER8(double) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PER4(float) addrspace(1) nocallback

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
