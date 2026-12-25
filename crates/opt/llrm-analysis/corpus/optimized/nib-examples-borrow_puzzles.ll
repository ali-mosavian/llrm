target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str3 = internal constant [16 x i8] c"\08\00\09\00\09\00southwest\00"
@$str4 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [8 x i8]
  %1 = addrspacecast ptr %0 to ptr addrspace(5)
  %2 = addrspacecast ptr %0 to ptr addrspace(1)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !21)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !23)
  store i32 589833, ptr addrspace(5) %1
  %3 = getelementptr inbounds nuw i8, ptr addrspace(5) %1, i16 4
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6) to ptr addrspace(1)), ptr addrspace(5) %3, !noalias !24
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %2)
  call cc 1005 addrspace(1) void @N$PN()
  call void @llvm.experimental.noalias.scope.decl(metadata !17)
  call cc 1005 addrspace(1) void @N$PI2(i16 3)
  call cc 1005 addrspace(1) void @N$PN()
  %4 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6), i16 3, i16 2)
  store i16 1, ptr %4
  %5 = getelementptr inbounds nuw i8, ptr %4, i16 2
  store i16 2, ptr %5
  %6 = getelementptr inbounds nuw i8, ptr %4, i16 4
  store i16 3, ptr %6
  call void @llvm.experimental.noalias.scope.decl(metadata !13)
  %7 = getelementptr i8, ptr %4, i16 -4
  %8 = load i16, ptr %7, !noalias !14
  %9 = icmp eq i16 %8, 0
  br i1 %9, label %19, label %10

10:
  br label %11

11:
  %12 = phi ptr [ %4, %10 ], [ %18, %11 ]
  %13 = phi i16 [ %8, %10 ], [ %17, %11 ]
  %14 = phi i16 [ %16, %11 ], [ 0, %10 ]
  %15 = load i16, ptr %12, !noalias !14
  %16 = add i16 %15, %14
  %17 = add i16 %13, -1
  %18 = getelementptr i8, ptr %12, i16 2
  %exitcond = icmp eq i16 %17, 0
  br i1 %exitcond, label %19, label %11

19:
  %20 = phi i16 [ 0, %b1 ], [ %16, %11 ]
  call cc 1005 addrspace(1) void @N$PI2(i16 %20)
  call cc 1005 addrspace(1) void @N$PN()
  %21 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6), i16 4, i16 2)
  store i16 1, ptr %21
  %22 = getelementptr inbounds nuw i8, ptr %21, i16 2
  store i16 2, ptr %22
  %23 = getelementptr inbounds nuw i8, ptr %21, i16 4
  store i16 3, ptr %23
  %24 = getelementptr inbounds nuw i8, ptr %21, i16 6
  store i16 4, ptr %24
  %25 = getelementptr i8, ptr %21, i16 -4
  %26 = load i16, ptr %25
  %27 = icmp eq i16 %26, 0
  br i1 %27, label %b6, label %28

28:
  br label %b4

b4:
  %29 = phi ptr [ %21, %28 ], [ %38, %b4 ]
  %30 = phi i16 [ %26, %28 ], [ %37, %b4 ]
  %31 = phi i16 [ %36, %b4 ], [ 0, %28 ]
  %32 = load i16, ptr %29
  %33 = and i16 %32, 1
  %34 = icmp eq i16 %33, 0
  %35 = select i1 %34, i16 %32, i16 0
  %36 = add i16 %35, %31
  %37 = add i16 %30, -1
  %38 = getelementptr i8, ptr %29, i16 2
  %exitcond1 = icmp eq i16 %37, 0
  br i1 %exitcond1, label %b6, label %b4

b6:
  %39 = phi i16 [ 0, %19 ], [ %36, %b4 ]
  %40 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr nonnull %21, i16 1, i16 2)
  %41 = shl i16 %26, 1
  %42 = getelementptr inbounds i8, ptr %40, i16 %41
  store i16 %39, ptr %42
  %43 = getelementptr i8, ptr %40, i16 -4
  %44 = load i16, ptr %43
  %45 = icmp ugt i16 %44, 4
  br i1 %45, label %b12, label %b11, !prof !10

b11:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b12:
  %46 = getelementptr inbounds nuw i8, ptr %40, i16 8
  %47 = load i16, ptr %46
  call cc 1005 addrspace(1) void @N$PI2(i16 %47)
  call cc 1005 addrspace(1) void @N$PN()
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %40)
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %4)
  ret i16 0
}

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare i16 @llvm.umax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
!11 = distinct !{!11, !"inlined"}
!12 = distinct !{!12, !11, !"inlined: argument 0"}
!13 = !{!12}
!14 = !{!12}
!15 = distinct !{!15, !"inlined"}
!16 = distinct !{!16, !15, !"inlined: argument 0"}
!17 = !{!16}
!18 = !{!16}
!19 = distinct !{!19, !"inlined"}
!20 = distinct !{!20, !19, !"inlined: argument 0"}
!21 = !{!20}
!22 = distinct !{!22, !19, !"inlined: argument 1"}
!23 = !{!22}
!24 = !{!20, !22}
