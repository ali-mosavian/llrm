target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [9 x i8] c"\08\00\02\00\02\00: \00"
@$str2 = internal constant [16 x i8] c"\08\00\09\00\09\00first six\00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [12 x i8]
  call void @llvm.memset.p0.i16(ptr nonnull align 2 %0, i8 0, i16 12, i1 false)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !23)
  br label %1

1:
  %2 = phi i16 [ -60, %b1 ], [ %math, %1 ]
  %3 = phi i16 [ 2024, %b1 ], [ %5, %1 ]
  tail call void @llvm.experimental.noalias.scope.decl(metadata !18)
  %4 = mul i16 %3, 25173
  %5 = add i16 %4, 13849
  %6 = lshr i16 %5, 8
  %.lhs.trunc1 = trunc nuw i16 %6 to i8
  %7 = urem i8 %.lhs.trunc1, 6
  %8 = zext nneg i8 %7 to i16
  %9 = getelementptr inbounds nuw [2 x i8], ptr %0, i16 %8
  %10 = load i16, ptr %9, !tbaa !2
  %11 = add i16 %10, 1
  store i16 %11, ptr %9, !tbaa !2
  tail call void @llvm.experimental.noalias.scope.decl(metadata !21)
  %12 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %2, i16 1)
  %math = extractvalue { i16, i1 } %12, 0
  %ov = extractvalue { i16, i1 } %12, 1
  br i1 %ov, label %13, label %1

13:
  br label %b16

b16:
  %14 = phi i16 [ 1, %13 ], [ %20, %b16 ]
  %15 = phi i16 [ -12, %13 ], [ %19, %b16 ]
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %14)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  %16 = getelementptr i8, ptr %0, i16 %15
  %17 = getelementptr i8, ptr %16, i16 12
  %18 = load i16, ptr %17, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$PFLD(i8 zeroext 2, i8 zeroext 10, i8 zeroext 32, i8 zeroext 0)
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %18)
  tail call cc 1005 addrspace(1) void @N$PN()
  %19 = add nsw i16 %15, 2
  %20 = add nuw nsw i16 %14, 1
  %exitcond = icmp eq i16 %19, 0
  br i1 %exitcond, label %21, label %b16

21:
  br label %b25

b22:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 0

b25:
  %22 = phi i16 [ %24, %b25 ], [ 7, %21 ]
  tail call void @llvm.experimental.noalias.scope.decl(metadata !14)
  %23 = mul i16 %22, 25173
  %24 = add i16 %23, 13849
  %25 = lshr i16 %24, 8
  %.lhs.trunc = trunc nuw i16 %25 to i8
  %26 = urem i8 %.lhs.trunc, 6
  %27 = icmp eq i8 %26, 5
  br i1 %27, label %b22, label %b25
}

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PFLD(i8, i8, i8, i8) addrspace(1) memory(inaccessiblemem: readwrite)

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
!9 = !{!"branch_weights", i32 1, i32 1048575}
!10 = !{!"branch_weights", i32 1048575, i32 1}
!11 = !{i8 0, i8 2}
!12 = distinct !{!12, !"inlined"}
!13 = distinct !{!13, !12, !"inlined: argument 0"}
!14 = !{!13}
!15 = !{!13}
!16 = distinct !{!16, !"inlined"}
!17 = distinct !{!17, !16, !"inlined: argument 0"}
!18 = !{!17}
!19 = !{!17}
!20 = distinct !{!20, !16, !"inlined: argument 0:h.rot"}
!21 = !{!20}
!22 = distinct !{!22, !16, !"inlined: argument 0:pre.rot"}
!23 = !{!22}
