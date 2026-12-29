target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@S$ = internal global [4 x i8] zeroinitializer
@$string3 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string3, i16 4), [4 x i8] c"DONE" }>
@$string4 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string4, i16 4), [4 x i8] c"ERL=" }>
@$QB$ERL$__main = internal unnamed_addr constant [7 x i16] [i16 0, i16 100, i16 100, i16 200, i16 200, i16 200, i16 200]

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" noreturn personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11)
          to label %8 unwind label %landing

b2:
  store i16 1, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 12)
          to label %7 unwind label %landing

b8:
  store i16 2, ptr %site
  %0 = invoke cc 1005 addrspace(1) ptr @llrm.qb.B$SPAC(i16 -1)
          to label %9 unwind label %landing

b9:
  store i16 3, ptr %site
  %1 = invoke cc 1005 addrspace(1) ptr @llrm.qb.B$FCHR(i16 300)
          to label %10 unwind label %landing

b10:
  store i16 4, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string3)
          to label %b11 unwind label %landing

b11:
  call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %2 = extractvalue { ptr, i32 } %landed, 1
  %3 = trunc i32 %2 to i16
  %4 = load i16, ptr %site
  %5 = getelementptr [2 x i8], ptr @$QB$ERL$__main, i16 %4
  %erl = load i16, ptr %5
  call fastcc addrspace(1) void @__main$handler(i16 %3, i16 %erl)
  %6 = load i16, ptr %site
  switch i16 %6, label %11 [
    i16 0, label %b2
    i16 1, label %b8
    i16 2, label %b9
    i16 3, label %b10
    i16 4, label %b11
  ]

7:
  unreachable

8:
  unreachable

9:
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$SASS(ptr %0, ptr @S$)
          to label %b9 unwind label %landing

10:
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$SASS(ptr %1, ptr @S$)
          to label %b10 unwind label %landing

11:
  unreachable
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) noreturn

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1) nounwind

declare cc 1005 void @llrm.qb.B$PSI2(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$PEI4(i32) addrspace(1)

declare cc 1005 ptr @llrm.qb.B$SPAC(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$SASS(ptr, ptr) addrspace(1)

declare cc 1005 ptr @llrm.qb.B$FCHR(i16) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended"

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1)

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nounwind noreturn

define internal fastcc void @__main$handler(i16 %0, i16 %1) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse personality ptr addrspace(1) @llrm.qb.personality {
entry:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string4)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %0)
  %2 = zext i16 %1 to i32
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %2)
  tail call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  ret void
}

declare i32 @llrm.qb.personality(...) addrspace(1)

declare cc 1000 void @llrm.qb.onerror(i1) addrspace(1) nounwind frame_bound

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
