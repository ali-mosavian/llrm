target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [13 x i8] c"\08\00\06\00\06\00nobody\00"
@$str2 = internal constant [10 x i8] c"\08\00\03\00\03\00ada\00"
@$str3 = internal constant [10 x i8] c"\08\00\03\00\03\00bob\00"
@$str4 = internal constant [14 x i8] c"\08\00\07\00\07\00leader \00"
@$str5 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str6 = internal constant [9 x i8] c"\08\00\02\00\02\00cy\00"
@$str7 = internal constant [9 x i8] c"\08\00\02\00\02\00di\00"
@$str8 = internal constant [9 x i8] c"\08\00\02\00\02\00ed\00"
@$str9 = internal constant [12 x i8] c"\08\00\05\00\05\00best \00"
@$str10 = internal constant [13 x i8] c"\08\00\06\00\06\00 with \00"
@$str11 = internal constant [14 x i8] c"\08\00\07\00\07\00no team\00"
@$str12 = internal constant [13 x i8] c"\08\00\06\00\06\00first \00"
@$str13 = internal constant [27 x i8] c"\08\00\14\00\14\00move north then east\00"
@$str14 = internal constant [8 x i8] c"\08\00\01\00\01\00[\00"
@$str15 = internal constant [8 x i8] c"\08\00\01\00\01\00]\00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca [8 x i8]
  %2 = alloca [8 x i8]
  tail call void @llvm.experimental.noalias.scope.decl(metadata !28)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !30)
  store i32 196611, ptr %2
  %3 = getelementptr inbounds nuw i8, ptr %2, i16 4
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6) to ptr addrspace(1)), ptr %3, !tbaa !2
  %4 = addrspacecast ptr %2 to ptr addrspace(1)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %4)
  call cc 1005 addrspace(1) void @N$PN()
  %5 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6), i16 3, i16 4)
  store ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6), ptr %5
  %6 = getelementptr i8, ptr %5, i16 2
  store i16 12, ptr %6
  %7 = getelementptr inbounds nuw i8, ptr %5, i16 4
  store ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6), ptr %7
  %8 = getelementptr i8, ptr %5, i16 6
  store i16 58, ptr %8
  %9 = getelementptr inbounds nuw i8, ptr %5, i16 8
  store ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6), ptr %9
  %10 = getelementptr i8, ptr %5, i16 10
  store i16 40, ptr %10
  %11 = getelementptr i8, ptr %5, i16 -4
  %12 = load i16, ptr %11
  call void @llvm.experimental.noalias.scope.decl(metadata !24)
  switch i16 %12, label %13 [
    i16 0, label %b3
    i16 1, label %14
  ]

13:
  br label %18

14:
  %15 = phi i16 [ 0, %b1 ], [ %32, %22 ]
  %16 = icmp ult i16 %15, %12
  br i1 %16, label %b4, label %17, !prof !13

17:
  call cc 1005 addrspace(1) void @N$EBND(), !noalias !25
  unreachable

18:
  %19 = phi i16 [ %33, %22 ], [ 1, %13 ]
  %20 = phi i16 [ %32, %22 ], [ 0, %13 ]
  %21 = icmp ult i16 %20, %12
  br i1 %21, label %22, label %17, !prof !13

22:
  %23 = shl i16 %19, 2
  %24 = getelementptr inbounds i8, ptr %5, i16 %23
  %25 = getelementptr i8, ptr %24, i16 2
  %26 = load i16, ptr %25, !alias.scope !25
  %27 = shl i16 %20, 2
  %28 = getelementptr inbounds i8, ptr %5, i16 %27
  %29 = getelementptr i8, ptr %28, i16 2
  %30 = load i16, ptr %29, !alias.scope !25
  %31 = icmp sgt i16 %26, %30
  %32 = select i1 %31, i16 %19, i16 %20
  %33 = add nuw i16 %19, 1
  %exitcond2 = icmp eq i16 %33, %12
  br i1 %exitcond2, label %14, label %18

b2:
  call cc 1005 addrspace(1) void @N$PN()
  %34 = addrspacecast ptr %1 to ptr addrspace(5)
  %35 = addrspacecast ptr %1 to ptr addrspace(1)
  %36 = getelementptr i8, ptr %5, i16 -4
  %37 = load i16, ptr %36
  call void @llvm.experimental.noalias.scope.decl(metadata !20)
  %38 = icmp sgt i16 %37, 0
  br i1 %38, label %39, label %44

39:
  %40 = load ptr, ptr %5, !alias.scope !21
  %41 = getelementptr i8, ptr %40, i16 -4
  %42 = load i16, ptr %41, !noalias !21
  %43 = addrspacecast ptr %40 to ptr addrspace(1)
  br label %44

44:
  %sink2 = phi i16 [ %42, %39 ], [ 6, %b2 ]
  %sink = phi ptr addrspace(1) [ %43, %39 ], [ addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6) to ptr addrspace(1)), %b2 ]
  %45 = addrspacecast ptr %1 to ptr addrspace(5)
  store i16 %sink2, ptr addrspace(5) %45, !noalias !21
  %46 = getelementptr inbounds i8, ptr %1, i16 2
  %47 = addrspacecast ptr %46 to ptr addrspace(5)
  store i16 %sink2, ptr addrspace(5) %47, !noalias !21
  %48 = getelementptr inbounds nuw i8, ptr addrspace(5) %34, i16 4
  store ptr addrspace(1) %sink, ptr addrspace(5) %48, !noalias !21
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str12, i16 6))
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %35)
  call cc 1005 addrspace(1) void @N$PN()
  %49 = addrspacecast ptr %0 to ptr addrspace(5)
  %50 = addrspacecast ptr %0 to ptr addrspace(1)
  store i32 262148, ptr addrspace(5) %49
  %51 = getelementptr inbounds nuw i8, ptr addrspace(5) %49, i16 4
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str13, i16 6) to ptr addrspace(1)), ptr addrspace(5) %51, !tbaa !2
  br label %b7

b3:
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6))
  br label %b2

b4:
  %52 = shl i16 %15, 2
  %53 = getelementptr inbounds i8, ptr %5, i16 %52
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6))
  %54 = load ptr, ptr %53
  call cc 1005 addrspace(1) void @N$PS(ptr %54)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str10, i16 6))
  %55 = getelementptr i8, ptr %53, i16 2
  %56 = load i16, ptr %55
  call cc 1005 addrspace(1) void @N$PI2(i16 %56)
  br label %b2

b7:
  %57 = phi i16 [ 0, %44 ], [ %61, %77 ]
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str14, i16 6))
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %50)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str15, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  %58 = addrspacecast ptr %0 to ptr addrspace(5)
  %59 = load i16, ptr addrspace(5) %58
  %60 = add nuw nsw i16 %57, 1
  %61 = add i16 %60, %59
  %62 = icmp ugt i16 %61, 19
  br i1 %62, label %b8, label %63

63:
  %64 = add i16 %57, -19
  %65 = add i16 %64, %59
  br label %69

b8:
  %66 = icmp eq ptr %5, null
  br i1 %66, label %b12, label %b13

67:
  %68 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %70, i16 1)
  %math = extractvalue { i16, i1 } %68, 0
  %ov = extractvalue { i16, i1 } %68, 1
  br i1 %ov, label %77, label %69

69:
  %70 = phi i16 [ %65, %63 ], [ %math, %67 ]
  %71 = getelementptr i8, ptr @$str13, i16 %70
  %72 = getelementptr i8, ptr %71, i16 26
  %73 = load i8, ptr %72
  %74 = icmp eq i8 %73, 32
  br i1 %74, label %75, label %67

75:
  %76 = add i16 %70, 20
  br label %77

77:
  %78 = phi i16 [ %76, %75 ], [ 20, %67 ]
  %79 = getelementptr inbounds nuw i8, ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str13, i16 6) to ptr addrspace(1)), i16 %61
  %80 = sub nuw nsw i16 %78, %61
  %81 = addrspacecast ptr %0 to ptr addrspace(5)
  store i16 %80, ptr addrspace(5) %81, !tbaa !2
  %82 = getelementptr inbounds i8, ptr %0, i16 2
  %83 = addrspacecast ptr %82 to ptr addrspace(5)
  store i16 %80, ptr addrspace(5) %83, !tbaa !2
  %84 = getelementptr inbounds i8, ptr addrspace(5) %49, i16 4
  store ptr addrspace(1) %79, ptr addrspace(5) %84, !tbaa !2
  %85 = icmp eq i16 %78, %61
  br i1 %85, label %b8, label %b7

b12:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %5)
  call cc 1005 addrspace(1) void @N$BDRP(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  call cc 1005 addrspace(1) void @N$BDRP(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  ret i16 0

b13:
  %86 = getelementptr i8, ptr %5, i16 -4
  %87 = load i16, ptr %86
  %88 = icmp eq i16 %87, 0
  br i1 %88, label %b12, label %89

89:
  br label %b16

b16:
  %90 = phi ptr [ %5, %89 ], [ %94, %b16 ]
  %91 = phi i16 [ %87, %89 ], [ %93, %b16 ]
  %92 = load ptr, ptr %90
  call cc 1005 addrspace(1) void @N$BDRP(ptr %92)
  %93 = add i16 %91, -1
  %94 = getelementptr i8, ptr %90, i16 4
  %exitcond3 = icmp eq i16 %93, 0
  br i1 %exitcond3, label %b12, label %b16
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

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
!9 = !{i16 0, i16 16384}
!10 = !{i16 0, i16 16384}
!11 = !{i16 0, i16 16384}
!12 = !{!"branch_weights", i32 1, i32 1048575}
!13 = !{!"branch_weights", i32 1048575, i32 1}
!14 = !{i8 0, i8 2}
!15 = !{!"branch_weights", i32 -8192, i32 8191}
!16 = !{!"branch_weights", i32 -8192, i32 8191}
!17 = !{!"branch_weights", i32 8191, i32 -8192}
!18 = distinct !{!18, !"inlined"}
!19 = distinct !{!19, !18, !"inlined: argument 0"}
!20 = !{!19}
!21 = !{!19}
!22 = distinct !{!22, !"inlined"}
!23 = distinct !{!23, !22, !"inlined: argument 0"}
!24 = !{!23}
!25 = !{!23}
!26 = distinct !{!26, !"inlined"}
!27 = distinct !{!27, !26, !"inlined: argument 0"}
!28 = !{!27}
!29 = distinct !{!29, !26, !"inlined: argument 1"}
!30 = !{!29}
!31 = !{!29}
!32 = !{!27}
