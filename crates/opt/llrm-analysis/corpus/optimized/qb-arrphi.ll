target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"INPUTVALUE%" = internal global [1 x i16] zeroinitializer, align 2
@"BRANCHCHOICE%" = internal global [1 x i16] zeroinitializer, align 2
@"FIRSTVALUES%" = internal global [18 x i8] zeroinitializer
@"SECONDVALUES%" = internal global [18 x i8] zeroinitializer
@$string4 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string4, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDI2(ptr addrspace(1) addrspacecast (ptr @"INPUTVALUE%" to ptr addrspace(1)))
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDI2(ptr addrspace(1) addrspacecast (ptr @"BRANCHCHOICE%" to ptr addrspace(1)))
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 1, i16 4, i16 2, i16 257, ptr @"FIRSTVALUES%")
  %0 = load i16, ptr @"BRANCHCHOICE%", !tbaa !2
  %1 = icmp eq i16 %0, 0
  %2 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"FIRSTVALUES%", i16 2), !tbaa !2
  %3 = inttoptr i16 %2 to ptr addrspace(2), !llrm.descriptor !15
  %4 = addrspacecast ptr addrspace(2) %3 to ptr addrspace(1)
  %5 = getelementptr i8, ptr addrspace(1) %4, i16 2
  %6 = load i16, ptr @"INPUTVALUE%", !tbaa !2
  %7 = select i1 %1, i16 2, i16 1
  %8 = add i16 %6, %7
  store i16 %8, ptr addrspace(1) %5, !tbaa !10
  %9 = add i16 %8, 3
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %9)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDI2(ptr addrspace(1) addrspacecast (ptr @"INPUTVALUE%" to ptr addrspace(1)))
  tail call cc 1005 addrspace(1) void @llrm.qb.B$RDI2(ptr addrspace(1) addrspacecast (ptr @"BRANCHCHOICE%" to ptr addrspace(1)))
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 1, i16 4, i16 2, i16 257, ptr @"SECONDVALUES%")
  %10 = load i16, ptr @"BRANCHCHOICE%", !tbaa !2
  %11 = icmp eq i16 %10, 0
  %12 = select i1 %11, i16 2, i16 1
  %13 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"SECONDVALUES%", i16 2), !tbaa !2
  %14 = inttoptr i16 %13 to ptr addrspace(2), !llrm.descriptor !15
  %15 = addrspacecast ptr addrspace(2) %14 to ptr addrspace(1)
  %16 = getelementptr i8, ptr addrspace(1) %15, i16 2
  %17 = load i16, ptr @"INPUTVALUE%", !tbaa !2
  %18 = add i16 %17, %12
  store i16 %18, ptr addrspace(1) %16, !tbaa !12
  %19 = add i16 %18, 3
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %19)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string4)
  ret void
}

declare cc 1005 void @llrm.qb.B$RDI2(ptr addrspace(1) nocapture noretain) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$DDIM(i16, i16, i16, i16, ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1) nocallback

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
!9 = !{!"allocation.0", !3, i64 0}
!10 = !{!9, !9, i64 0}
!11 = !{!"allocation.1", !3, i64 0}
!12 = !{!11, !11, i64 0}
!13 = !{!"branch_weights", i32 1, i32 1048575}
!14 = !{!"branch_weights", i32 1048575, i32 1}
!15 = !{}
