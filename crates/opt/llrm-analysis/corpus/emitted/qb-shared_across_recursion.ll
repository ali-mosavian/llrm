target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [0 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"HITS%" = internal global [1 x i16] zeroinitializer, align 1
@$arguments$2 = internal global [2 x i8] zeroinitializer

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  store i16 3, ptr @$arguments$2, !tbaa !2
  %0 = call cc 1000 addrspace(1) i16 @"DEPTH%"(ptr @$arguments$2)
  call cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %0)
  ret void
}

define cc 1000 i16 @"DEPTH%"(ptr dereferenceable(2) nonnull noundef %0) addrspace(1) "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i16
  %2 = alloca i16
  %3 = load i16, ptr %0
  store i16 %3, ptr @"HITS%", !tbaa !2
  %4 = load i16, ptr %0
  %5 = icmp sgt i16 %4, 0
  br i1 %5, label %b2, label %b3

b2:
  %6 = load i16, ptr %0
  %7 = sub i16 %6, 1
  store i16 %7, ptr %1, !tbaa !2
  %8 = call cc 1000 addrspace(1) i16 @"DEPTH%"(ptr %1)
  %9 = load i16, ptr @"HITS%", !tbaa !2
  %10 = add i16 %8, %9
  store i16 %10, ptr %2, !tbaa !2
  br label %b4

b3:
  store i16 0, ptr %2, !tbaa !2
  br label %b4

b4:
  br label %b5

b5:
  %11 = load i16, ptr %2, !tbaa !2
  ret i16 %11
}

declare cc 1000 void @llrm.qb.B$PEI2(i16) addrspace(1)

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
