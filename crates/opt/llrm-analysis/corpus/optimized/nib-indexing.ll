target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 3, i16 2)
  store i16 1, ptr %0
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store i16 3, ptr %1
  %2 = getelementptr i8, ptr %0, i16 -4
  %3 = load i16, ptr %2
  %4 = icmp ugt i16 %3, 1
  br i1 %4, label %6, label %5, !prof !12

5:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

6:
  %7 = getelementptr inbounds nuw i8, ptr %0, i16 2
  store i16 5, ptr %7
  tail call void @llvm.experimental.noalias.scope.decl(metadata !25)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !21)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !17)
  tail call cc 1005 addrspace(1) void @N$PI2(i16 25)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$PC(i8 zeroext 98)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %0)
  ret i16 0
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PC(i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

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
!11 = !{!"branch_weights", i32 1, i32 1048575}
!12 = !{!"branch_weights", i32 1048575, i32 1}
!13 = !{!"branch_weights", i32 -8192, i32 8191}
!14 = !{!"branch_weights", i32 -8192, i32 8191}
!15 = distinct !{!15, !"inlined"}
!16 = distinct !{!16, !15, !"inlined: argument 0"}
!17 = !{!16}
!18 = !{!16}
!19 = distinct !{!19, !"inlined"}
!20 = distinct !{!20, !19, !"inlined: argument 0"}
!21 = !{!20}
!22 = !{!20}
!23 = distinct !{!23, !"inlined"}
!24 = distinct !{!24, !23, !"inlined: argument 0"}
!25 = !{!24}
!26 = !{!24}
