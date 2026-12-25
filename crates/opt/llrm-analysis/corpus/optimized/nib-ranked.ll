target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [24 x i8]
  %1 = alloca [18 x i8]
  store i32 131073, ptr %1
  %2 = getelementptr inbounds nuw i8, ptr %1, i16 8
  store i32 6946821, ptr %2
  %3 = getelementptr inbounds nuw i8, ptr %1, i16 16
  store i16 9, ptr %3, !tbaa !2
  call void @llvm.memset.p0.i16(ptr nonnull align 1 %0, i8 7, i16 23, i1 false)
  %4 = getelementptr inbounds nuw i8, ptr %0, i16 23
  store i8 1, ptr %4, !tbaa !2
  tail call void @llvm.experimental.noalias.scope.decl(metadata !25)
  %5 = getelementptr i8, ptr %0, i16 4
  br label %6

6:
  %7 = phi i16 [ 0, %b1 ], [ 1, %b37 ]
  %8 = phi i16 [ 0, %b1 ], [ %33, %b37 ]
  %9 = mul nuw nsw i16 %7, 12
  %10 = getelementptr i8, ptr %5, i16 %9
  br label %21

b33:
  tail call void @llvm.experimental.noalias.scope.decl(metadata !21)
  br label %11

11:
  %12 = phi i16 [ %19, %11 ], [ -24, %b33 ]
  %13 = phi i16 [ 0, %b33 ], [ %18, %11 ]
  %14 = getelementptr i8, ptr %1, i16 %12
  %15 = getelementptr i8, ptr %14, i16 24
  %16 = addrspacecast ptr %15 to ptr addrspace(5)
  %17 = load i16, ptr addrspace(5) %16, !alias.scope !22
  %18 = add i16 %17, %13
  %19 = add nsw i16 %12, 8
  %exitcond = icmp eq i16 %19, 0
  br i1 %exitcond, label %20, label %11

20:
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %18)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 106)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %33)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI4(i32 42)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU2(i16 9)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU2(i16 3)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU2(i16 4)
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 0

21:
  %22 = phi ptr [ %27, %b41 ], [ %10, %6 ]
  %23 = phi i16 [ 0, %6 ], [ %26, %b41 ]
  %24 = phi i16 [ %8, %6 ], [ %33, %b41 ]
  br label %b45

b37:
  %25 = icmp eq i16 %7, 0
  br i1 %25, label %6, label %b33

b41:
  %26 = add nuw nsw i16 %23, 1
  %27 = getelementptr i8, ptr %22, i16 4
  %exitcond2 = icmp eq i16 %26, 3
  br i1 %exitcond2, label %b37, label %21

b45:
  %28 = phi i16 [ %math, %b45 ], [ -4, %21 ]
  %29 = phi i16 [ %24, %21 ], [ %33, %b45 ]
  %30 = getelementptr i8, ptr %22, i16 %28
  %31 = load i8, ptr %30, !tbaa !2
  %32 = zext i8 %31 to i16
  %33 = add i16 %29, %32
  %34 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %28, i16 1)
  %math = extractvalue { i16, i1 } %34, 0
  %ov = extractvalue { i16, i1 } %34, 1
  br i1 %ov, label %b41, label %b45
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PI4(i32) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare { i16, i1 } @llvm.uadd.with.overflow.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
!13 = !{!"branch_weights", i32 1, i32 1048575}
!14 = !{!"branch_weights", i32 1048575, i32 1}
!15 = !{!"branch_weights", i32 -8192, i32 8191}
!16 = !{!"branch_weights", i32 -8192, i32 8191}
!17 = !{!"branch_weights", i32 -12288, i32 12286}
!18 = !{!"branch_weights", i32 -12288, i32 12286}
!19 = distinct !{!19, !"inlined"}
!20 = distinct !{!20, !19, !"inlined: argument 0"}
!21 = !{!20}
!22 = !{!20}
!23 = distinct !{!23, !"inlined"}
!24 = distinct !{!24, !23, !"inlined: argument 0"}
!25 = !{!24}
!26 = !{!24}
