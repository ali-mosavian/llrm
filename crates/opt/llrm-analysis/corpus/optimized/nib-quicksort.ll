target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define internal cc 1005 void @sort(ptr addrspace(5) nocapture nofree %0, i16 range(i16 0, 1025) %1, i16 range(i16 -1, 1024) %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(argmem: readwrite, inaccessiblemem: readwrite) {
b1:
  %3 = icmp slt i16 %1, %2
  br i1 %3, label %4, label %common.ret

4:
  %5 = shl nuw nsw i16 %2, 1
  br label %b6

common.ret:
  ret void

b5:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b6:
  %6 = phi i16 [ %1, %4 ], [ %34, %b19 ]
  %7 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 %5
  %8 = load i16, ptr addrspace(5) %7
  %9 = mul i16 %6, 2
  %10 = getelementptr i8, ptr addrspace(5) %0, i16 %9
  br label %b14

b10:
  %11 = icmp ult i16 %14, 1024
  br i1 %11, label %b19, label %b5, !prof !20

b11:
  %12 = icmp ult i16 %19, 1024
  br i1 %12, label %b15, label %b5, !prof !20

b13:
  %13 = phi ptr addrspace(5) [ %27, %b15 ], [ %17, %b14 ]
  %14 = phi i16 [ %26, %b15 ], [ %19, %b14 ]
  %15 = add nuw nsw i16 %18, 1
  %16 = icmp slt i16 %15, %2
  br i1 %16, label %b14, label %b10

b14:
  %17 = phi ptr addrspace(5) [ %10, %b6 ], [ %13, %b13 ]
  %18 = phi i16 [ %6, %b6 ], [ %15, %b13 ]
  %19 = phi i16 [ %6, %b6 ], [ %14, %b13 ]
  %20 = shl nuw nsw i16 %18, 1
  %21 = getelementptr inbounds nuw i8, ptr addrspace(5) %0, i16 %20
  %22 = load i16, ptr addrspace(5) %21
  %23 = icmp slt i16 %22, %8
  br i1 %23, label %b11, label %b13

b15:
  %24 = load i16, ptr addrspace(5) %17
  store i16 %22, ptr addrspace(5) %17
  %25 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 %20
  store i16 %24, ptr addrspace(5) %25
  %26 = add nuw nsw i16 %19, 1
  %27 = getelementptr i8, ptr addrspace(5) %17, i16 2
  br label %b13

b19:
  %28 = shl nuw nsw i16 %14, 1
  %29 = getelementptr inbounds nuw i8, ptr addrspace(5) %0, i16 %28
  %30 = load i16, ptr addrspace(5) %29
  %31 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 %5
  %32 = load i16, ptr addrspace(5) %31
  store i16 %32, ptr addrspace(5) %29
  store i16 %30, ptr addrspace(5) %31
  %33 = add nsw i16 %14, -1
  tail call cc 1005 addrspace(1) void @sort(ptr addrspace(5) %0, i16 %6, i16 %33)
  %34 = add nuw nsw i16 %14, 1
  %35 = icmp slt i16 %34, %2
  br i1 %35, label %b6, label %common.ret
}

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(inaccessiblemem: readwrite) llrm-end-biased {
b1:
  %0 = alloca [2048 x i8]
  call void @llvm.lifetime.start.p0(i64 2048, ptr nonnull %0)
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %0, i8 0, i16 2048, i1 false)
  br label %3

1:
  %2 = addrspacecast ptr %0 to ptr addrspace(5)
  call cc 1005 addrspace(1) void @sort(ptr addrspace(5) %2, i16 0, i16 1023)
  br label %15

3:
  %4 = phi i16 [ %11, %3 ], [ -2048, %b1 ]
  %5 = phi i16 [ %7, %3 ], [ 1, %b1 ]
  %6 = mul i16 %5, 25173
  %7 = add i16 %6, 13849
  %8 = and i16 %7, 32767
  %9 = getelementptr i8, ptr %0, i16 %4
  %10 = getelementptr i8, ptr %9, i16 2048
  store i16 %8, ptr %10, !tbaa !2
  %11 = add nsw i16 %4, 2
  %exitcond = icmp eq i16 %11, 0
  br i1 %exitcond, label %1, label %3

12:
  %13 = add nsw i16 %16, 2
  %exitcond1 = icmp eq i16 %13, 0
  br i1 %exitcond1, label %14, label %15

14:
  br label %23

15:
  %16 = phi i16 [ %13, %12 ], [ -2046, %1 ]
  %17 = getelementptr i8, ptr %0, i16 %16
  %18 = getelementptr i8, ptr %17, i16 2048
  %19 = getelementptr i8, ptr %17, i16 2046
  %20 = load i16, ptr %19, !tbaa !2
  %21 = load i16, ptr %18, !tbaa !2
  %22 = icmp sgt i16 %20, %21
  br i1 %22, label %38, label %12

23:
  %24 = phi i16 [ -2048, %14 ], [ %37, %23 ]
  %25 = phi i16 [ %36, %23 ], [ 0, %14 ]
  %26 = phi i32 [ %35, %23 ], [ 0, %14 ]
  %27 = getelementptr i8, ptr %0, i16 %24
  %28 = getelementptr i8, ptr %27, i16 2048
  %29 = load i16, ptr %28, !tbaa !2
  %30 = sext i16 %29 to i32
  %31 = and i16 %25, 15
  %32 = add nuw nsw i16 %31, 1
  %33 = zext nneg i16 %32 to i32
  %34 = mul nsw i32 %30, %33
  %35 = add i32 %34, %26
  %36 = add nuw nsw i16 %25, 1
  %37 = add nsw i16 %24, 2
  %exitcond2 = icmp eq i16 %37, 0
  br i1 %exitcond2, label %38, label %23

38:
  %common.op = phi i32 [ %35, %23 ], [ -1, %15 ]
  call void @llvm.lifetime.end.p0(i64 2048, ptr nonnull %0)
  tail call cc 1005 addrspace(1) void @N$PI4(i32 %common.op)
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 0
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI4(i32) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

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
!10 = !{i16 0, i16 -32768}
!11 = !{i16 0, i16 -32768}
!12 = !{i16 0, i16 -32768}
!13 = !{i16 0, i16 -32768}
!14 = !{i16 0, i16 -32768}
!15 = !{i16 0, i16 -32768}
!16 = !{i16 0, i16 -32768}
!17 = !{i16 0, i16 -32768}
!18 = !{i16 0, i16 -32768}
!19 = !{!"branch_weights", i32 1, i32 1048575}
!20 = !{!"branch_weights", i32 1048575, i32 1}
