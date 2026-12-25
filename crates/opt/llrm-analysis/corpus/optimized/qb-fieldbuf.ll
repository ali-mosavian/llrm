target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$string3 = internal constant <{ [2 x i8], ptr, [10 x i8] }> <{ [2 x i8] c"\09\00", ptr getelementptr (i8, ptr @$string3, i16 4), [10 x i8] c"FIELD.DAT\00" }>
@A$ = internal global [4 x i8] zeroinitializer
@B$ = internal global [4 x i8] zeroinitializer
@$string4 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string4, i16 4), [6 x i8] c"alpha\00" }>
@$string5 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string5, i16 4), [4 x i8] c"beta" }>
@$string6 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string6, i16 4), [6 x i8] c"gamma\00" }>
@$string7 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string7, i16 4), [6 x i8] c"delta\00" }>
@$string8 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string8, i16 4), [2 x i8] c"|\00" }>
@$string9 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string9, i16 4), [2 x i8] c"|\00" }>
@$string10 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string10, i16 4), [2 x i8] c"|\00" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn {
b1:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$OPEN(ptr @$string3, i16 1, i16 16, i16 4)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$FLDP(i16 1)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$FIEL(i16 8, ptr @A$)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$FIEL(i16 8, ptr @B$)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$LSET(ptr @$string4, ptr addrspace(1) addrspacecast (ptr @A$ to ptr addrspace(1)), i16 0)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$LSET(ptr @$string5, ptr addrspace(1) addrspacecast (ptr @B$ to ptr addrspace(1)), i16 0)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PUT2(i16 1, i32 2)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$LSET(ptr @$string6, ptr addrspace(1) addrspacecast (ptr @A$ to ptr addrspace(1)), i16 0)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$LSET(ptr @$string7, ptr addrspace(1) addrspacecast (ptr @B$ to ptr addrspace(1)), i16 0)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PUT2(i16 1, i32 1)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$GET2(i16 1, i32 2)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @A$)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string8)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @B$)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$GET2(i16 1, i32 1)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @A$)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string9)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @B$)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$GET1(i16 1)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @A$)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string10)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @B$)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CLOS(i16 1, i16 1)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

declare cc 1005 void @llrm.qb.B$OPEN(ptr, i16, i16, i16) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$FLDP(i16) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$FIEL(i16, ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$LSET(ptr, ptr addrspace(1), i16) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PUT2(i16, i32) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$GET2(i16, i32) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$GET1(i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$CLOS(i16, i16) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nocallback nounwind noreturn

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
