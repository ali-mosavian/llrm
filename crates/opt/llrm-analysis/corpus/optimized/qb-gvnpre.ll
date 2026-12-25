target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"INPUTVALUE&" = internal global [1 x i32] zeroinitializer, align 4
@"BRANCHCHOICE%" = internal global [1 x i16] zeroinitializer, align 2
@$string4 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string4, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  br label %b5

b5:
  %0 = phi i1 [ false, %b1 ], [ true, %b9 ]
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDI4(ptr addrspace(1) addrspacecast (ptr @"INPUTVALUE&" to ptr addrspace(1)))
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDI2(ptr addrspace(1) addrspacecast (ptr @"BRANCHCHOICE%" to ptr addrspace(1)))
  %1 = load i32, ptr @"INPUTVALUE&", align 4, !tbaa !2
  %2 = add i32 %1, 1
  store i32 %2, ptr @"INPUTVALUE&", align 4, !tbaa !2
  %3 = load i16, ptr @"BRANCHCHOICE%", !tbaa !2
  %4 = icmp eq i16 %3, 0
  br i1 %4, label %b8, label %b7

b6:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string4)
  ret void

b7:
  %5 = mul i32 %2, %2
  %6 = add i32 %5, 1
  br label %b9

b8:
  %7 = add i32 %1, 2
  %8 = mul i32 %2, %2
  br label %b9

b9:
  %9 = phi i32 [ %5, %b7 ], [ %8, %b8 ]
  %storemerge = phi i32 [ %7, %b8 ], [ %6, %b7 ]
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 %storemerge)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %9)
  br i1 %0, label %b6, label %b5
}

declare cc 1005 void @llrm.qb.B$RDI4(ptr addrspace(1) nocapture noretain) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$RDI2(ptr addrspace(1) nocapture noretain) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PSI4(i32) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI4(i32) addrspace(1) nocallback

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
