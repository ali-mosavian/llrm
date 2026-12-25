target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [8 x i8]
  store i32 131073, ptr %0
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store i32 262147, ptr %1
  br label %b3

b3:
  %2 = phi i16 [ %13, %b3 ], [ -8, %b1 ]
  %3 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %b1 ], [ %6, %b3 ]
  %4 = getelementptr i8, ptr %3, i16 -4
  %5 = load i16, ptr %4
  %6 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr nonnull %3, i16 1, i16 2)
  %7 = shl i16 %5, 1
  %8 = getelementptr inbounds i8, ptr %6, i16 %7
  %9 = getelementptr i8, ptr %0, i16 %2
  %10 = getelementptr i8, ptr %9, i16 8
  %11 = load i16, ptr %10, !tbaa !2
  %12 = shl i16 %11, 1
  store i16 %12, ptr %8
  %13 = add nsw i16 %2, 2
  %exitcond = icmp eq i16 %13, 0
  br i1 %exitcond, label %b5, label %b3

b5:
  %14 = getelementptr i8, ptr %6, i16 -4
  %15 = load i16, ptr %14
  %16 = icmp eq i16 %15, 0
  br i1 %16, label %b10, label %17

17:
  br label %b8

b8:
  %18 = phi ptr [ %6, %17 ], [ %25, %b8 ]
  %19 = phi i16 [ %15, %17 ], [ %24, %b8 ]
  %20 = phi i16 [ %23, %b8 ], [ 0, %17 ]
  %21 = load i16, ptr %18
  %22 = add i16 %20, 1
  %23 = add i16 %22, %21
  %24 = add i16 %19, -1
  %25 = getelementptr i8, ptr %18, i16 2
  %exitcond1 = icmp eq i16 %24, 0
  br i1 %exitcond1, label %b10, label %b8

b10:
  %26 = phi i16 [ 0, %b5 ], [ %23, %b8 ]
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %6)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  ret i16 %26
}

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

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
