target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [9 x i8] c"\08\00\02\00\02\00= \00"
@$str2 = internal constant [12 x i8] c"\08\00\05\00\05\00level\00"
@$str3 = internal constant [31 x i8] c"\08\00\18\00\18\00          twice that is \00"
@$str4 = internal constant [34 x i8] c"\08\00\1B\00\1B\00name=Ada;role=pilot;level=7\00"
@$str5 = internal constant [23 x i8] c"\08\00\10\00\10\00 settings, kept \00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca [8 x i8]
  %2 = alloca [8 x i8]
  %3 = alloca [8 x i8]
  %4 = addrspacecast ptr %3 to ptr addrspace(1)
  %5 = addrspacecast ptr %2 to ptr addrspace(1)
  %6 = addrspacecast ptr %1 to ptr addrspace(1)
  br label %7

7:
  %8 = phi i16 [ 0, %b1 ], [ %16, %15 ]
  %9 = phi i16 [ 0, %b1 ], [ %18, %15 ]
  %10 = phi i16 [ 0, %b1 ], [ %17, %15 ]
  %11 = icmp eq i16 %8, 27
  br i1 %11, label %12, label %20

12:
  %13 = icmp ult i16 %9, %8
  br i1 %13, label %14, label %19

14:
  br label %27

15:
  %16 = phi i16 [ %25, %24 ], [ %71, %69 ]
  %17 = phi i16 [ %70, %69 ], [ %10, %24 ]
  %18 = phi i16 [ %71, %69 ], [ %9, %24 ]
  %exitcond2 = icmp eq i16 %16, 28
  br i1 %exitcond2, label %72, label %7

19:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

20:
  %21 = getelementptr inbounds nuw i8, ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6), i16 %8
  %22 = load i8, ptr %21
  %23 = icmp eq i8 %22, 59
  br i1 %23, label %12, label %24

24:
  %25 = add nuw nsw i16 %8, 1
  br label %15

26:
  %exitcond1 = icmp eq i16 %8, %32
  br i1 %exitcond1, label %19, label %27

27:
  %28 = phi i16 [ %32, %26 ], [ %9, %14 ]
  %29 = getelementptr inbounds nuw i8, ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6), i16 %28
  %30 = load i8, ptr %29
  %31 = icmp eq i8 %30, 61
  %32 = add i16 %28, 1
  br i1 %31, label %33, label %26

33:
  %34 = sub nuw nsw i16 %28, %9
  %35 = getelementptr inbounds nuw i8, ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6) to ptr addrspace(1)), i16 %9
  %36 = getelementptr inbounds nuw i8, ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6) to ptr addrspace(1)), i16 %32
  %37 = sub nuw nsw i16 %8, %32
  call void @llvm.experimental.noalias.scope.decl(metadata !32)
  call void @llvm.experimental.noalias.scope.decl(metadata !33)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %3)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %2)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %1)
  store i16 %34, ptr %3, !tbaa !2, !noalias !34
  %38 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %34, ptr %38, !tbaa !2, !noalias !34
  %39 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %35, ptr %39, !tbaa !2, !noalias !34
  store i16 %37, ptr %2, !tbaa !2, !noalias !34
  %40 = getelementptr inbounds i8, ptr %2, i16 2
  store i16 %37, ptr %40, !tbaa !2, !noalias !34
  %41 = getelementptr inbounds i8, ptr %2, i16 4
  store ptr addrspace(1) %36, ptr %41, !tbaa !2, !noalias !34
  call cc 1005 addrspace(1) void @N$PFLD(i8 zeroext 8, i8 zeroext 10, i8 zeroext 32, i8 zeroext 1)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %4)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %5)
  call cc 1005 addrspace(1) void @N$PN()
  store i32 327685, ptr %1, !noalias !34
  %42 = getelementptr inbounds i8, ptr %1, i16 4
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6) to ptr addrspace(1)), ptr %42, !tbaa !2, !noalias !34
  %43 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %4, ptr addrspace(1) %6)
  %44 = icmp eq i8 %43, 0
  br i1 %44, label %45, label %69

45:
  %46 = addrspacecast ptr %2 to ptr addrspace(5)
  %47 = load i16, ptr addrspace(5) %46, !tbaa !2, !noalias !34
  %48 = getelementptr inbounds i8, ptr %2, i16 4
  %49 = addrspacecast ptr %48 to ptr addrspace(5)
  %50 = load ptr addrspace(1), ptr addrspace(5) %49, !tbaa !2, !noalias !34
  call void @llvm.experimental.noalias.scope.decl(metadata !35)
  %51 = icmp eq i16 %47, 0
  br i1 %51, label %67, label %52

52:
  %53 = mul i16 %47, -1
  %54 = getelementptr i8, ptr addrspace(1) %50, i16 %47
  br label %55

55:
  %56 = phi i16 [ %53, %52 ], [ %math, %55 ]
  %57 = phi i16 [ %63, %55 ], [ 0, %52 ]
  %58 = getelementptr i8, ptr addrspace(1) %54, i16 %56
  %59 = mul i16 %57, 10
  %60 = load i8, ptr addrspace(1) %58, !alias.scope !36
  %61 = zext i8 %60 to i16
  %62 = add i16 %59, -48
  %63 = add i16 %62, %61
  %64 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %56, i16 1)
  %math = extractvalue { i16, i1 } %64, 0
  %ov = extractvalue { i16, i1 } %64, 1
  br i1 %ov, label %65, label %55

65:
  %66 = shl i16 %63, 1
  br label %67

67:
  %68 = phi i16 [ 0, %45 ], [ %66, %65 ]
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  call cc 1005 addrspace(1) void @N$PI2(i16 %68)
  call cc 1005 addrspace(1) void @N$PN()
  br label %69

69:
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %1)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %2)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %3)
  %70 = add i16 %10, 1
  %71 = add nuw nsw i16 %8, 1
  br label %15

72:
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %0)
  store i32 196611, ptr %0
  %73 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store ptr addrspace(1) getelementptr inbounds nuw (i8, ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6) to ptr addrspace(1)), i16 5), ptr %73, !tbaa !2
  %74 = addrspacecast ptr %0 to ptr addrspace(1)
  %75 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %74)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %0)
  call cc 1005 addrspace(1) void @N$PU2(i16 %17)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  call cc 1005 addrspace(1) void @N$PS(ptr %75)
  call cc 1005 addrspace(1) void @N$PN()
  call cc 1005 addrspace(1) void @N$BDRP(ptr %75)
  ret i16 0
}

declare cc 1005 void @N$PFLD(i8, i8, i8, i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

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
!11 = !{!"branch_weights", i32 -8192, i32 8191}
!12 = !{!"branch_weights", i32 -8192, i32 8191}
!13 = !{!"branch_weights", i32 -8192, i32 8191}
!14 = !{!"branch_weights", i32 -8192, i32 8191}
!15 = !{!"branch_weights", i32 8191, i32 -8192}
!16 = !{!"branch_weights", i32 -8192, i32 8191}
!17 = !{!"branch_weights", i32 -16384, i32 16381}
!18 = distinct !{!18, !"inlined"}
!19 = distinct !{!19, !18, !"inlined: argument 0"}
!20 = !{!19}
!21 = !{!19}
!22 = !{!24}
!23 = !{!24}
!24 = distinct !{!24, !25, !"inlined: argument 0"}
!25 = distinct !{!25, !"inlined"}
!26 = distinct !{!26, !"inlined"}
!27 = distinct !{!27, !26, !"inlined: argument 0"}
!28 = !{!27}
!29 = distinct !{!29, !26, !"inlined: argument 1"}
!30 = !{!29}
!31 = !{!27, !29}
!32 = !{!39}
!33 = !{!40}
!34 = !{!39, !40}
!35 = !{!37}
!36 = !{!37}
!37 = distinct !{!37, !38, !"inlined: argument 0"}
!38 = distinct !{!38, !"inlined"}
!39 = distinct !{!39, !41, !"inlined: argument 0"}
!40 = distinct !{!40, !41, !"inlined: argument 1"}
!41 = distinct !{!41, !"inlined"}
