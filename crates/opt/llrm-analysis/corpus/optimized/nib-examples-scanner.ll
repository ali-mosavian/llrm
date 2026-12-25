target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [28 x i8] c"\08\00\15\00\15\00move  north then east\00"
@$str2 = internal constant [8 x i8] c"\08\00\01\00\01\00[\00"
@$str3 = internal constant [8 x i8] c"\08\00\01\00\01\00]\00"
@$str4 = internal constant [15 x i8] c"\08\00\08\00\08\00 words, \00"
@$str5 = internal constant [22 x i8] c"\08\00\0F\00\0F\00 letters, head \00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
  %1 = alloca [8 x i8]
  %2 = alloca [8 x i8]
  %3 = addrspacecast ptr %2 to ptr addrspace(5)
  store i32 262148, ptr addrspace(5) %3
  %4 = getelementptr inbounds nuw i8, ptr addrspace(5) %3, i16 4
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6) to ptr addrspace(1)), ptr addrspace(5) %4
  tail call void @llvm.experimental.noalias.scope.decl(metadata !31)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !27)
  %5 = addrspacecast ptr %1 to ptr addrspace(5)
  %6 = addrspacecast ptr %1 to ptr addrspace(1)
  br label %b3

b3:
  %7 = phi i16 [ 0, %0 ], [ %46, %39 ]
  %8 = phi i16 [ 0, %0 ], [ %47, %39 ]
  %9 = phi i16 [ 4, %0 ], [ %34, %39 ]
  call void @llvm.experimental.noalias.scope.decl(metadata !23)
  %10 = icmp ult i16 %9, 21
  br i1 %10, label %11, label %20

11:
  br label %14

12:
  %13 = add i16 %15, 1
  %exitcond1 = icmp eq i16 %13, 21
  br i1 %exitcond1, label %32, label %14

14:
  %15 = phi i16 [ %13, %12 ], [ %9, %11 ]
  %16 = getelementptr i8, ptr @$str1, i16 %15
  %17 = getelementptr i8, ptr %16, i16 6
  %18 = load i8, ptr %17, !noalias !24
  %19 = icmp eq i8 %18, 32
  br i1 %19, label %12, label %20

20:
  %21 = phi i16 [ %9, %b3 ], [ %15, %14 ]
  %22 = icmp ult i16 %21, 21
  br i1 %22, label %23, label %32

23:
  br label %26

24:
  %25 = add i16 %27, 1
  %exitcond = icmp eq i16 %25, 21
  br i1 %exitcond, label %32, label %26

26:
  %27 = phi i16 [ %25, %24 ], [ %21, %23 ]
  %28 = getelementptr i8, ptr @$str1, i16 %27
  %29 = getelementptr i8, ptr %28, i16 6
  %30 = load i8, ptr %29, !noalias !24
  %31 = icmp eq i8 %30, 32
  br i1 %31, label %32, label %24

32:
  %33 = phi i16 [ %21, %20 ], [ %21, %24 ], [ %21, %26 ], [ 21, %12 ]
  %34 = phi i16 [ %21, %20 ], [ %27, %26 ], [ 21, %24 ], [ 21, %12 ]
  %35 = icmp ult i16 %34, 22
  %36 = icmp uge i16 %34, %33
  %37 = and i1 %35, %36
  br i1 %37, label %39, label %38, !prof !11

38:
  call cc 1005 addrspace(1) void @N$EBND(), !noalias !24
  unreachable

39:
  %40 = getelementptr inbounds i8, ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6) to ptr addrspace(1)), i16 %33
  %41 = sub nuw i16 %34, %33
  %42 = addrspacecast ptr %1 to ptr addrspace(5)
  store i16 %41, ptr addrspace(5) %42, !noalias !24
  %43 = getelementptr inbounds i8, ptr %1, i16 2
  %44 = addrspacecast ptr %43 to ptr addrspace(5)
  store i16 %41, ptr addrspace(5) %44, !noalias !24
  %45 = getelementptr inbounds i8, ptr addrspace(5) %5, i16 4
  store ptr addrspace(1) %40, ptr addrspace(5) %45, !noalias !24
  call void @llvm.experimental.noalias.scope.decl(metadata !19)
  %46 = add nuw nsw i16 %7, 1
  %47 = add i16 %41, %8
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %6)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  %exitcond2 = icmp eq i16 %46, 3
  br i1 %exitcond2, label %b5, label %b3

b5:
  %48 = addrspacecast ptr %2 to ptr addrspace(1)
  call void @llvm.experimental.noalias.scope.decl(metadata !15)
  %49 = add i16 %47, 4
  call cc 1005 addrspace(1) void @N$PU2(i16 4)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  call cc 1005 addrspace(1) void @N$PU2(i16 %49)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %48)
  call cc 1005 addrspace(1) void @N$PN()
  call cc 1005 addrspace(1) void @N$BDRP(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  ret i16 0
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare void @llvm.memcpy.p0.p1.i16(ptr noalias nocapture writeonly, ptr addrspace(1) noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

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
!9 = !{!"branch_weights", i32 1, i32 1048575}
!10 = !{!"branch_weights", i32 1048575, i32 1}
!11 = !{!"branch_weights", i32 -8192, i32 8191}
!12 = !{!"branch_weights", i32 -8192, i32 8191}
!13 = distinct !{!13, !"inlined"}
!14 = distinct !{!14, !13, !"inlined: argument 0"}
!15 = !{!14}
!16 = !{!14}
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
