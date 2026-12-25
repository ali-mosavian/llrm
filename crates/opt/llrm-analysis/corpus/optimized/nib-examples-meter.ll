target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [14 x i8] c"\08\00\07\00\07\00health \00"
@$str2 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
  tail call void @llvm.experimental.noalias.scope.decl(metadata !35)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !31)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU1(i8 zeroext -1)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call void @llvm.experimental.noalias.scope.decl(metadata !27)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU1(i8 zeroext 0)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call void @llvm.experimental.noalias.scope.decl(metadata !23)
  tail call cc 1005 addrspace(1) void @N$PB(i8 1)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI4(i32 2100000000)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$PB(i8 0)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI4(i32 2100000000)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call void @llvm.experimental.noalias.scope.decl(metadata !19)
  tail call cc 1005 addrspace(1) void @N$PB(i8 0)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI4(i32 2100000000)
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 0
}

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PU1(i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PB(i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI4(i32) addrspace(1) memory(inaccessiblemem: readwrite)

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
!9 = !{i8 0, i8 2}
!10 = !{i8 0, i8 2}
!11 = !{i8 0, i8 2}
!12 = !{i8 0, i8 2}
!13 = !{i8 0, i8 2}
!14 = !{!"branch_weights", i32 1, i32 1048575}
!15 = !{!"branch_weights", i32 1048575, i32 1}
!16 = !{i8 0, i8 2}
!17 = distinct !{!17, !"inlined"}
!18 = distinct !{!18, !17, !"inlined: argument 0"}
!19 = !{!18}
!20 = !{!18}
!21 = distinct !{!21, !"inlined"}
!22 = distinct !{!22, !21, !"inlined: argument 0"}
!23 = !{!22}
!24 = !{!22}
!25 = distinct !{!25, !"inlined"}
!26 = distinct !{!26, !25, !"inlined: argument 0"}
!27 = !{!26}
!28 = !{!26}
!29 = distinct !{!29, !"inlined"}
!30 = distinct !{!30, !29, !"inlined: argument 0"}
!31 = !{!30}
!32 = !{!30}
!33 = distinct !{!33, !"inlined"}
!34 = distinct !{!34, !33, !"inlined: argument 0"}
!35 = !{!34}
!36 = !{!34}
