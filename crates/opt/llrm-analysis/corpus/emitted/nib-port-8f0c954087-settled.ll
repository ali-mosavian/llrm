target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 i16 @value(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca [8 x i8]
  store i16 %0, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %1, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %6, i16 4
  store ptr addrspace(1) %2, ptr %8, !tbaa !2
  %9 = addrspacecast ptr %6 to ptr addrspace(1)
  store i16 0, ptr %5, !tbaa !2
  store i16 0, ptr %4, !tbaa !2
  store i16 8, ptr %3, !tbaa !2
  br label %b2

b2:
  %10 = load i16, ptr %4, !tbaa !2
  %11 = load i16, ptr %3, !tbaa !2
  %12 = icmp slt i16 %10, %11
  br i1 %12, label %b3, label %b5

b3:
  %13 = load i16, ptr %5, !tbaa !2
  %14 = load i16, ptr %4, !tbaa !2
  %15 = load i16, ptr addrspace(1) %9, !tbaa !2, !range !9
  %16 = icmp ult i16 %14, %15
  br i1 %16, label %b7, label %b6, !prof !11

b4:
  %17 = load i16, ptr %4, !tbaa !2
  %18 = add nsw i16 %17, 1
  store i16 %18, ptr %4, !tbaa !2
  br label %b2

b5:
  %19 = load i16, ptr %5, !tbaa !2
  ret i16 %19

b6:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b7:
  %20 = getelementptr i8, ptr addrspace(1) %9, i16 4
  %21 = load ptr addrspace(1), ptr addrspace(1) %20, !tbaa !2
  %22 = mul i16 %14, 2
  %23 = getelementptr inbounds i8, ptr addrspace(1) %21, i16 %22
  %24 = load i16, ptr addrspace(1) %23
  %25 = add i16 %13, %24
  store i16 %25, ptr %5, !tbaa !2
  br label %b4
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

!0 = !{!"llrm hir"}
!1 = !{!"place", !5, i64 0}
!2 = !{!1, !1, i64 0}
!3 = !{!"allocation", !5, i64 0}
!4 = !{!3, !3, i64 0}
!5 = !{!"referent", !0, i64 0}
!6 = !{!5, !5, i64 0}
!7 = !{!"absolute", !0, i64 0}
!8 = !{!7, !7, i64 0}
!9 = !{i16 0, i16 -32768}
!10 = !{!"branch_weights", i32 1, i32 1048575}
!11 = !{!"branch_weights", i32 1048575, i32 1}
