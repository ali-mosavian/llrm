target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [9 x i8] c"\08\00\02\00\02\00ok\00"
@$str2 = internal constant [10 x i8] c"\08\00\03\00\03\00bad\00"

define internal cc 1005 void @bump(i16 %0, i16 %1, ptr addrspace(1) noalias nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca [8 x i8]
  store i16 %0, ptr %3, !tbaa !2
  %4 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %1, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %2, ptr %5, !tbaa !2
  %6 = addrspacecast ptr %3 to ptr addrspace(1)
  %7 = load i16, ptr addrspace(1) %6, !tbaa !2, !range !9
  %8 = icmp ult i16 1, %7
  br i1 %8, label %b3, label %b2, !prof !11

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %9 = getelementptr i8, ptr addrspace(1) %6, i16 4
  %10 = load ptr addrspace(1), ptr addrspace(1) %9, !tbaa !2
  %11 = getelementptr inbounds i8, ptr addrspace(1) %10, i16 2
  %12 = load i16, ptr addrspace(1) %11
  %13 = add i16 %12, 3
  store i16 %13, ptr addrspace(1) %11
  ret void
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca [6 x i8]
  store i16 3, ptr %1, !tbaa !2
  store i16 3, ptr %2, !tbaa !2
  %4 = getelementptr inbounds i16, ptr %3, i16 0
  store i16 10, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i16, ptr %3, i16 1
  store i16 20, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i16, ptr %3, i16 2
  store i16 30, ptr %6, !tbaa !2
  %7 = addrspacecast ptr %3 to ptr addrspace(1)
  store i16 3, ptr %0, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %0, i16 2
  store i16 3, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %0, i16 4
  store ptr addrspace(1) %7, ptr %9, !tbaa !2
  %10 = addrspacecast ptr %0 to ptr addrspace(1)
  %11 = load i16, ptr addrspace(1) %10, !tbaa !2
  %12 = getelementptr i8, ptr addrspace(1) %10, i16 2
  %13 = load i16, ptr addrspace(1) %12, !tbaa !2
  %14 = getelementptr i8, ptr addrspace(1) %10, i16 4
  %15 = load ptr addrspace(1), ptr addrspace(1) %14, !tbaa !2
  call cc 1005 addrspace(1) void @bump(i16 %11, i16 %13, ptr addrspace(1) %15)
  %16 = getelementptr inbounds i16, ptr %3, i16 1
  %17 = load i16, ptr %16, !tbaa !2
  %18 = icmp eq i16 %17, 23
  br i1 %18, label %b2, label %b3

b2:
  %19 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %19)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b4

b3:
  %20 = getelementptr i8, ptr @$str2, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %20)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b4

b4:
  ret i16 0
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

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
