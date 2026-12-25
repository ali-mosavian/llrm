target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$string11 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string11, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  br label %b5

b5:
  %0 = phi double [ 0x4170000000000000, %b1 ], [ %2, %b5 ]
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %0)
  %1 = fadd double %0, 1.000000e+00
  %2 = fpround double %1 to double
  %3 = fcmp ugt double %2, 0x4170000030000000
  br i1 %3, label %4, label %b5

4:
  br label %b10

b10:
  %5 = phi i16 [ %12, %b10 ], [ 1, %4 ]
  %6 = phi float [ %11, %b10 ], [ 1.000000e+00, %4 ]
  %7 = phi double [ %9, %b10 ], [ 1.000000e+00, %4 ]
  %8 = fadd double %7, 1.000000e-17
  %9 = fpround double %8 to double
  %10 = fadd float %6, 0x3E45798EE0000000
  %11 = fpround float %10 to float
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %5)
  %12 = add nuw nsw i16 %5, 1
  %exitcond = icmp eq i16 %12, 5
  br i1 %exitcond, label %b11, label %b10

b11:
  %13 = fadd double %9, -1.000000e+00
  %14 = fpround double %13 to double
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %14)
  %15 = fadd float %11, -1.000000e+00
  %16 = fpround float %15 to float
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PER4(float %16)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string11)
  ret void
}

declare cc 1005 void @llrm.qb.B$PER8(double) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1) nocallback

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
