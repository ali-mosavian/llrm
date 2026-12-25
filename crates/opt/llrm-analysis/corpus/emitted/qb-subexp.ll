target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [0 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"X%" = internal global [1 x i16] zeroinitializer, align 1
@"Y%" = internal global [1 x i16] zeroinitializer, align 1
@"P%" = internal global [1 x i16] zeroinitializer, align 1
@"Q%" = internal global [1 x i16] zeroinitializer, align 1
@$string3 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string3, i16 4), [2 x i8] c"P=" }>
@$string4 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string4, i16 4), [2 x i8] c"Q=" }>
@$string5 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string5, i16 4), [4 x i8] c"DONE" }>

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  store i16 11, ptr @"X%", !tbaa !2
  store i16 5, ptr @"Y%", !tbaa !2
  %0 = load i16, ptr @"X%", !tbaa !2
  %1 = load i16, ptr @"Y%", !tbaa !2
  %2 = add i16 %0, %1
  %3 = mul i16 %2, 2
  store i16 %3, ptr @"P%", !tbaa !2
  %4 = load i16, ptr @"X%", !tbaa !2
  %5 = load i16, ptr @"Y%", !tbaa !2
  %6 = add i16 %4, %5
  %7 = mul i16 %6, 3
  store i16 %7, ptr @"Q%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string3)
  %8 = load i16, ptr @"P%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %8)
  call cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string4)
  %9 = load i16, ptr @"Q%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %9)
  call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string5)
  ret void
}

declare cc 1000 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$PESD(ptr) addrspace(1)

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
