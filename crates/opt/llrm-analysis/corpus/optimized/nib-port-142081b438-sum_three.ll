target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [20 x i8] c"\08\00\0D\00\0D\00sum_three: ok\00"
@$str2 = internal constant [21 x i8] c"\08\00\0E\00\0E\00sum_three: bad\00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca [8 x i8]
  %2 = alloca [8 x i8]
  store i32 131073, ptr %2
  %3 = getelementptr inbounds nuw i8, ptr %2, i16 4
  store i32 262147, ptr %3
  store i32 1310730, ptr %1
  %4 = getelementptr inbounds nuw i8, ptr %1, i16 4
  store i32 2621470, ptr %4
  store i32 13107300, ptr %0
  %5 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store i32 26214700, ptr %5
  tail call void @llvm.experimental.noalias.scope.decl(metadata !16)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !18)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !20)
  br label %6

6:
  %7 = phi i16 [ %24, %6 ], [ -8, %b1 ]
  %8 = phi i16 [ 0, %b1 ], [ %23, %6 ]
  %9 = getelementptr i8, ptr %2, i16 %7
  %10 = getelementptr i8, ptr %9, i16 8
  %11 = addrspacecast ptr %10 to ptr addrspace(5)
  %12 = load i16, ptr addrspace(5) %11, !noalias !21, !alias.scope !22
  %13 = add i16 %12, %8
  %14 = getelementptr i8, ptr %1, i16 %7
  %15 = getelementptr i8, ptr %14, i16 8
  %16 = addrspacecast ptr %15 to ptr addrspace(5)
  %17 = load i16, ptr addrspace(5) %16, !noalias !23, !alias.scope !24
  %18 = add i16 %13, %17
  %19 = getelementptr i8, ptr %0, i16 %7
  %20 = getelementptr i8, ptr %19, i16 8
  %21 = addrspacecast ptr %20 to ptr addrspace(5)
  %22 = load i16, ptr addrspace(5) %21, !noalias !25, !alias.scope !26
  %23 = add i16 %18, %22
  %24 = add nsw i16 %7, 2
  %exitcond = icmp eq i16 %24, 0
  br i1 %exitcond, label %25, label %6

25:
  %26 = icmp eq i16 %23, 1110
  %27 = select i1 %26, ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6)
  tail call cc 1005 addrspace(1) void @N$PS(ptr %27)
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 %23
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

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
!12 = !{!"branch_weights", i32 1, i32 1048575}
!13 = !{!"branch_weights", i32 1048575, i32 1}
!14 = distinct !{!14, !"inlined"}
!15 = distinct !{!15, !14, !"inlined: argument 0"}
!16 = !{!15}
!17 = distinct !{!17, !14, !"inlined: argument 1"}
!18 = !{!17}
!19 = distinct !{!19, !14, !"inlined: argument 2"}
!20 = !{!19}
!21 = !{!17, !19}
!22 = !{!15}
!23 = !{!15, !19}
!24 = !{!17}
!25 = !{!15, !17}
!26 = !{!19}
