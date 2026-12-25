target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$string3 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string3, i16 4), [4 x i8] c"done" }>
@$string4 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string4, i16 4), [4 x i8] c"top\00" }>
@$string5 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string5, i16 4), [8 x i8] c"handler\00" }>
@$string6 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string6, i16 4), [4 x i8] c"mid\00" }>
@$string7 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string7, i16 4), [4 x i8] c"low\00" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn {
b1:
  tail call cc 1000 addrspace(1) void @TOP()
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string3)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

define cc 1000 void @TOP() addrspace(1) noinline runtimeframe "llrm-fp-eval"="x87-extended" personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %0 = alloca i16
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %0)
  store i16 0, ptr %0
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  call cc 1000 addrspace(1) void @llrm.qb.onlocalerror(i1 true)
  store i16 0, ptr %0, !tbaa !2
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @MID(ptr %0)
          to label %b5 unwind label %landing

b5:
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string4)
          to label %5 unwind label %landing

b6:
  ret void

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onlocalerror(i1 false)
  call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string5)
  %1 = extractvalue { ptr, i32 } %landed, 1
  %2 = trunc i32 %1 to i16
  call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %2)
  store i16 1, ptr %0, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.onlocalerror(i1 true)
  %3 = load i16, ptr %site
  %4 = icmp eq i16 %3, 0
  br i1 %4, label %b5, label %b6

5:
  %6 = load i16, ptr %0, !tbaa !2
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %6)
          to label %b6 unwind label %landing
}

define cc 1000 void @MID(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly %0) addrspace(1) "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1000 addrspace(1) void @LOW(ptr %0)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string6)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 7)
  ret void
}

define cc 1000 void @LOW(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) mustprogress "llrm-fp-eval"="x87-extended" {
b1:
  %1 = load i16, ptr %0
  %2 = icmp eq i16 %1, 0
  br i1 %2, label %b2, label %b3, !prof !9

b2:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11) cold
  unreachable

b3:
  %3 = sdiv i16 10, %1
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string7)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %3)
  ret void
}

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1)

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nounwind noreturn

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1) nounwind

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) noreturn

declare i32 @llrm.qb.personality(...) addrspace(1)

declare cc 1000 void @llrm.qb.onlocalerror(i1) addrspace(1) nounwind frame_bound

declare cc 1000 void @llrm.qb.frame(ptr) addrspace(1) nounwind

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
