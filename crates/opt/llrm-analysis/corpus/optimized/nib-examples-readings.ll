target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [10 x i8] c"\08\00\03\00\03\00raw\00"
@$str2 = internal constant [11 x i8] c"\08\00\04\00\04\00avg3\00"
@$str3 = internal constant [27 x i8] c"\08\00\14\00\14\00first pair averages \00"
@$str4 = internal constant [23 x i8] c"\08\00\10\00\10\00too few readings\00"
@$str5 = internal constant [25 x i8] c"\08\00\12\00\12\00peak of the rest: \00"
@$str6 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
  %1 = alloca [16 x i8], align 1
  %2 = alloca [16 x i8], align 1
  %3 = alloca [8 x i8]
  %4 = alloca [8 x i8]
  %5 = alloca [16 x i8]
  store i32 983052, ptr %5
  %6 = getelementptr inbounds nuw i8, ptr %5, i16 4
  store i32 1966091, ptr %6
  %7 = getelementptr inbounds nuw i8, ptr %5, i16 8
  store i32 1769500, ptr %7
  %8 = getelementptr inbounds nuw i8, ptr %5, i16 12
  store i32 655369, ptr %8
  %9 = addrspacecast ptr %5 to ptr addrspace(1)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !40)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %4)
  store i32 196611, ptr %4, !noalias !41
  %10 = getelementptr inbounds nuw i8, ptr %4, i16 4
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6) to ptr addrspace(1)), ptr %10, !tbaa !2, !noalias !41
  %11 = addrspacecast ptr %4 to ptr addrspace(1)
  tail call cc 1005 addrspace(1) void @N$PBEG(), !noalias !41
  tail call cc 1005 addrspace(1) void @N$PFLD(i8 zeroext 8, i8 zeroext 10, i8 zeroext 32, i8 zeroext 1), !noalias !41
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %11), !noalias !41
  %12 = call cc 1005 addrspace(1) ptr @N$PEND(), !noalias !41
  call void @llvm.experimental.noalias.scope.decl(metadata !32), !noalias !41
  br label %13

13:
  %14 = phi i16 [ %22, %13 ], [ -16, %0 ]
  %15 = phi ptr [ %12, %0 ], [ %21, %13 ]
  %16 = getelementptr i8, ptr %5, i16 %14
  %17 = getelementptr i8, ptr %16, i16 16
  %18 = addrspacecast ptr %17 to ptr addrspace(5)
  %19 = load i16, ptr addrspace(5) %18, !noalias !42
  call cc 1005 addrspace(1) void @N$PBEG(), !noalias !41
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6)), !noalias !41
  call cc 1005 addrspace(1) void @N$PFLD(i8 zeroext 3, i8 zeroext 10, i8 zeroext 32, i8 zeroext 0), !noalias !41
  call cc 1005 addrspace(1) void @N$PI2(i16 %19), !noalias !41
  %20 = call cc 1005 addrspace(1) ptr @N$PEND(), !noalias !41
  %21 = call cc 1005 addrspace(1) ptr @N$TAPP(ptr %15, ptr %20), !noalias !41
  call cc 1005 addrspace(1) void @N$BDRP(ptr %20), !noalias !41
  call void @llvm.experimental.noalias.scope.decl(metadata !34), !noalias !41
  %22 = add nsw i16 %14, 2
  %exitcond = icmp eq i16 %22, 0
  br i1 %exitcond, label %23, label %13

23:
  call cc 1005 addrspace(1) void @N$PS(ptr %21), !noalias !41
  call cc 1005 addrspace(1) void @N$PN(), !noalias !41
  call cc 1005 addrspace(1) void @N$BDRP(ptr %21), !noalias !41
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %4)
  %24 = getelementptr inbounds nuw i8, ptr %2, i16 2
  %25 = addrspacecast ptr %24 to ptr addrspace(5)
  store i16 8, ptr addrspace(5) %25
  %26 = getelementptr inbounds nuw i8, ptr addrspace(5) %25, i16 4
  store ptr addrspace(1) %9, ptr addrspace(5) %26
  store i16 0, ptr %2
  %27 = getelementptr inbounds nuw i8, ptr %2, i16 10
  store i16 3, ptr %27
  %28 = getelementptr inbounds nuw i8, ptr %2, i16 12
  store i32 0, ptr %28
  call void @llvm.experimental.noalias.scope.decl(metadata !30)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %3)
  store i32 262148, ptr %3, !noalias !31
  %29 = getelementptr inbounds nuw i8, ptr %3, i16 4
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6) to ptr addrspace(1)), ptr %29, !tbaa !2, !noalias !31
  %30 = addrspacecast ptr %3 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @N$PBEG(), !noalias !31
  call cc 1005 addrspace(1) void @N$PFLD(i8 zeroext 8, i8 zeroext 10, i8 zeroext 32, i8 zeroext 1), !noalias !31
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %30), !noalias !31
  %31 = call cc 1005 addrspace(1) ptr @N$PEND(), !noalias !31
  %32 = addrspacecast ptr %2 to ptr addrspace(5)
  %33 = call cc 1005 addrspace(1) i32 @$state1.next(ptr addrspace(5) %32)
  %34 = trunc i32 %33 to i8
  %35 = icmp eq i8 %34, 0
  br i1 %35, label %36, label %44

36:
  br label %37

37:
  %38 = phi i32 [ %42, %37 ], [ %33, %36 ]
  %39 = phi ptr [ %41, %37 ], [ %31, %36 ]
  %extract.shift12 = lshr i32 %38, 16
  %extract.trunc22 = trunc nuw i32 %extract.shift12 to i16
  call cc 1005 addrspace(1) void @N$PBEG()
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  call cc 1005 addrspace(1) void @N$PFLD(i8 zeroext 3, i8 zeroext 10, i8 zeroext 32, i8 zeroext 0)
  call cc 1005 addrspace(1) void @N$PI2(i16 %extract.trunc22)
  %40 = call cc 1005 addrspace(1) ptr @N$PEND()
  %41 = call cc 1005 addrspace(1) ptr @N$TAPP(ptr %39, ptr %40)
  call cc 1005 addrspace(1) void @N$BDRP(ptr %40)
  %42 = call cc 1005 addrspace(1) i32 @$state1.next(ptr addrspace(5) %32)
  %extract.trunc4 = trunc i32 %42 to i8
  %43 = icmp eq i8 %extract.trunc4, 0
  br i1 %43, label %37, label %44

44:
  %45 = phi ptr [ %31, %23 ], [ %41, %37 ]
  call cc 1005 addrspace(1) void @N$PS(ptr %45)
  call cc 1005 addrspace(1) void @N$PN()
  call cc 1005 addrspace(1) void @N$BDRP(ptr %45)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %3)
  %46 = getelementptr inbounds nuw i8, ptr %1, i16 2
  %47 = addrspacecast ptr %46 to ptr addrspace(5)
  store i16 8, ptr addrspace(5) %47
  %48 = getelementptr inbounds nuw i8, ptr addrspace(5) %47, i16 4
  store ptr addrspace(1) %9, ptr addrspace(5) %48
  store i16 0, ptr %1
  %49 = getelementptr inbounds nuw i8, ptr %1, i16 10
  store i16 2, ptr %49
  %50 = getelementptr inbounds nuw i8, ptr %1, i16 12
  store i32 0, ptr %50
  %51 = addrspacecast ptr %1 to ptr addrspace(5)
  %52 = call cc 1005 addrspace(1) i32 @$state1.next(ptr addrspace(5) %51)
  %extract.trunc = trunc i32 %52 to i8
  %53 = icmp eq i8 %extract.trunc, 0
  br i1 %53, label %b4, label %b3

b2:
  call cc 1005 addrspace(1) void @N$PN()
  call void @llvm.experimental.noalias.scope.decl(metadata !27)
  %54 = call cc 1005 addrspace(1) i32 @$state1.next(ptr addrspace(5) %51)
  %55 = trunc i32 %54 to i8
  %56 = icmp eq i8 %55, 0
  br i1 %56, label %57, label %64

57:
  br label %58

58:
  %59 = phi i32 [ %62, %58 ], [ %54, %57 ]
  %60 = phi i16 [ %61, %58 ], [ -32768, %57 ]
  %extract.shift11 = lshr i32 %59, 16
  %extract.trunc21 = trunc nuw i32 %extract.shift11 to i16
  %61 = call i16 @llvm.smax.i16(i16 %60, i16 %extract.trunc21)
  %62 = call cc 1005 addrspace(1) i32 @$state1.next(ptr addrspace(5) %51)
  %extract.trunc3 = trunc i32 %62 to i8
  %63 = icmp eq i8 %extract.trunc3, 0
  br i1 %63, label %58, label %64

64:
  %65 = phi i16 [ -32768, %b2 ], [ %61, %58 ]
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  call cc 1005 addrspace(1) void @N$PI2(i16 %65)
  call cc 1005 addrspace(1) void @N$PN()
  ret i16 0

b3:
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  br label %b2

b4:
  %extract.shift1 = lshr i32 %52, 16
  %extract.trunc2 = trunc nuw i32 %extract.shift1 to i16
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  call cc 1005 addrspace(1) void @N$PI2(i16 %extract.trunc2)
  br label %b2
}

define internal cc 1005 range(i32 0, -65535) i32 @$state1.next(ptr addrspace(5) nocapture nofree "llrm.reads"="0:4,6:14" "llrm.writes"="0:2,12:16" %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(read, argmem: readwrite, inaccessiblemem: readwrite) llrm-end-biased {
b2:
  %1 = getelementptr inbounds nuw i8, ptr addrspace(5) %0, i16 2
  %2 = load i16, ptr addrspace(5) %0
  %3 = getelementptr inbounds nuw i8, ptr addrspace(5) %0, i16 12
  %4 = getelementptr inbounds nuw i8, ptr addrspace(5) %0, i16 10
  %5 = load i16, ptr addrspace(5) %4
  %6 = load i16, ptr addrspace(5) %1
  %7 = load i16, ptr addrspace(5) %3, align 2
  switch i16 %2, label %b23 [
    i16 0, label %10
    i16 2, label %b9
    i16 3, label %8
    i16 5, label %b24
  ]

8:
  %9 = add i16 %7, %5
  br label %b14

10:
  %sink = phi i16 [ %45, %b24 ], [ %2, %b2 ]
  %11 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 12
  store i16 %sink, ptr addrspace(5) %11
  br label %b9

b9:
  %12 = phi i16 [ %7, %b2 ], [ %sink, %10 ]
  %13 = add i16 %12, %5
  %14 = icmp ugt i16 %13, %6
  br i1 %14, label %b23, label %b14

b14:
  %15 = phi i16 [ %9, %8 ], [ %13, %b9 ]
  %16 = phi i16 [ %7, %8 ], [ %12, %b9 ]
  %17 = getelementptr inbounds nuw i8, ptr addrspace(5) %0, i16 14
  store i16 0, ptr addrspace(5) %17
  %18 = icmp ugt i16 %15, %16
  br i1 %18, label %19, label %b18

19:
  %20 = getelementptr inbounds nuw i8, ptr addrspace(5) %0, i16 6
  %21 = load ptr addrspace(1), ptr addrspace(5) %20
  %22 = tail call i16 @llvm.usub.sat.i16(i16 %6, i16 %16)
  %23 = add i16 %5, -1
  %24 = icmp ugt i16 %22, %23
  br i1 %24, label %25, label %b19, !prof !18

25:
  %26 = sub i16 %15, %16
  %27 = shl i16 %16, 1
  %28 = getelementptr i8, ptr addrspace(1) %21, i16 %27
  br label %b16

b16:
  %29 = phi ptr addrspace(1) [ %28, %25 ], [ %36, %b16 ]
  %30 = phi i16 [ %26, %25 ], [ %35, %b16 ]
  %31 = phi i16 [ %33, %b16 ], [ 0, %25 ]
  %32 = load i16, ptr addrspace(1) %29
  %33 = add i16 %32, %31
  %34 = getelementptr inbounds i8, ptr addrspace(5) %0, i16 14
  store i16 %33, ptr addrspace(5) %34
  %35 = add i16 %30, -1
  %36 = getelementptr i8, ptr addrspace(1) %29, i16 2
  %exitcond = icmp eq i16 %35, 0
  br i1 %exitcond, label %b18, label %b16

common.ret:
  %common.op = phi i32 [ %insert.shift1, %b18 ], [ 1, %b23 ]
  ret i32 %common.op

b18:
  %37 = phi i16 [ 0, %b14 ], [ %33, %b16 ]
  store i16 5, ptr addrspace(5) %0
  %38 = sdiv i16 %37, %5
  %39 = srem i16 %37, %5
  %40 = icmp eq i16 %39, 0
  %41 = xor i16 %39, %5
  %42 = ashr i16 %41, 15
  %43 = select i1 %40, i16 0, i16 %42
  %44 = add i16 %43, %38
  %insert.ext3 = zext i16 %44 to i32
  %insert.shift1 = shl nuw i32 %insert.ext3, 16
  br label %common.ret

b19:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b23:
  store i16 1, ptr addrspace(5) %0
  br label %common.ret

b24:
  %45 = add i16 %7, 1
  br label %10
}

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.memcpy.p0.p1.i16(ptr noalias nocapture writeonly, ptr addrspace(1) noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 void @N$PBEG() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PFLD(i8, i8, i8, i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

declare cc 1005 ptr @N$PEND() addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 ptr @N$TAPP(ptr, ptr) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare i16 @llvm.umax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.umin.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.usub.sat.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.smax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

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
!11 = !{!"branch_weights", i32 1, i32 1048575}
!12 = !{!"branch_weights", i32 1048575, i32 1}
!13 = !{i8 0, i8 2}
!14 = !{i8 0, i8 2}
!15 = !{i8 0, i8 2}
!16 = !{i8 0, i8 2}
!17 = !{!"branch_weights", i32 1, i32 1048575}
!18 = !{!"branch_weights", i32 1048575, i32 1}
!19 = distinct !{!19, !"inlined"}
!20 = distinct !{!20, !19, !"inlined: argument 0"}
!21 = !{!20}
!22 = !{!20}
!23 = distinct !{!23, !19, !"inlined: argument 0:dfa"}
!24 = !{!23}
!25 = distinct !{!25, !"inlined"}
!26 = distinct !{!26, !25, !"inlined: argument 0"}
!27 = !{!26}
!28 = distinct !{!28, !"inlined"}
!29 = distinct !{!29, !28, !"inlined: argument 0"}
!30 = !{!29}
!31 = !{!29}
!32 = !{!37}
!33 = !{!37}
!34 = !{!35}
!35 = distinct !{!35, !36, !"inlined: argument 0:dfa"}
!36 = distinct !{!36, !"inlined"}
!37 = distinct !{!37, !36, !"inlined: argument 0"}
!38 = distinct !{!38, !"inlined"}
!39 = distinct !{!39, !38, !"inlined: argument 0"}
!40 = !{!39}
!41 = !{!39}
!42 = !{!37, !39}
