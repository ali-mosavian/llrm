target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 i16 @value() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i8
  %1 = alloca i8
  store i8 1, ptr %1, !tbaa !2
  br i1 true, label %b3, label %b2

b2:
  store i8 0, ptr %0, !tbaa !2
  br i1 false, label %b4, label %b5

b3:
  %2 = load i8, ptr %1, !tbaa !2, !range !9
  %3 = zext i8 %2 to i16
  %4 = and i16 %3, 1
  ret i16 %4

b4:
  store i8 0, ptr %0, !tbaa !2
  br label %b5

b5:
  %5 = load i8, ptr %0, !tbaa !2, !range !10
  store i8 %5, ptr %1, !tbaa !2
  br label %b3
}

!0 = !{!"llrm hir"}
!1 = !{!"place", !5, i64 0}
!2 = !{!1, !1, i64 0}
!3 = !{!"allocation", !5, i64 0}
!4 = !{!3, !3, i64 0}
!5 = !{!"referent", !0, i64 0}
!6 = !{!5, !5, i64 0}
!7 = !{!"absolute", !0, i64 0}
!8 = !{!7, !7, i64 0}
!9 = !{i8 0, i8 2}
!10 = !{i8 0, i8 2}
!11 = !{!"branch_weights", i32 1, i32 1048575}
!12 = !{!"branch_weights", i32 1048575, i32 1}
