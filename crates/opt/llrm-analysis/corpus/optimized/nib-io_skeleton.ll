target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$var_block = internal global [512 x i8] zeroinitializer, align 2
@$var_row = internal global [258 x i8] zeroinitializer, align 2
@$str4 = internal constant [13 x i8] c"\08\00\06\00\06\00SIGNAL\00"
@$str5 = internal constant [14 x i8] c"\08\00\07\00\07\00SPECTRA\00"

define internal cc 1005 void @std.io.opened(ptr addrspace(5) nocapture nofree writeonly %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" nounwind nofree nosync norecurse willreturn memory(argmem: write) {
b1:
  %2 = icmp slt i16 %1, 0
  br i1 %2, label %b2, label %b4

common.ret:
  ret void

b2:
  switch i16 %1, label %4 [
    i16 -2, label %7
    i16 -3, label %7
    i16 -5, label %3
  ]

3:
  br label %7

4:
  %5 = sub i16 0, %1
  %insert.ext3 = zext i16 %5 to i32
  %insert.shift = shl nuw i32 %insert.ext3, 16
  %6 = or disjoint i32 %insert.shift, 2
  br label %7

7:
  %common.op = phi i32 [ 1, %3 ], [ %6, %4 ], [ 0, %b2 ], [ 0, %b2 ]
  store i8 1, ptr addrspace(5) %0
  %8 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i32 %common.op, ptr addrspace(5) %8, align 1
  br label %common.ret

b4:
  %9 = addrspacecast ptr addrspace(5) %0 to ptr addrspace(1)
  store i8 0, ptr addrspace(5) %0
  %10 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i16 %1, ptr addrspace(5) %10
  %11 = getelementptr i8, ptr addrspace(1) %9, i16 4
  tail call void @llvm.memset.p1.i16(ptr addrspace(1) align 2 %11, i8 0, i16 132, i1 false)
  ret void
}

define internal cc 1005 i16 @std.io.handle_of(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2, i8 %3, i8 %4) addrspace(1) nearcode noipa runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %5 = alloca [80 x i8]
  call void @llvm.memset.p0.i16(ptr nonnull align 1 %5, i8 0, i16 80, i1 false)
  %6 = addrspacecast ptr %5 to ptr addrspace(5)
  %7 = addrspacecast ptr %5 to ptr addrspace(1)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !31)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !33)
  %8 = icmp eq i16 %0, 0
  br i1 %8, label %28, label %9

9:
  %10 = getelementptr i8, ptr addrspace(1) %2, i16 %0
  %11 = sub i16 0, %0
  br label %12

12:
  %13 = phi i16 [ %11, %9 ], [ %math, %18 ]
  %14 = phi i16 [ %19, %18 ], [ 0, %9 ]
  %15 = icmp ult i16 %14, 79
  br i1 %15, label %22, label %18

16:
  %17 = icmp ult i16 %19, 80
  br i1 %17, label %28, label %21, !prof !25

18:
  %19 = phi i16 [ %27, %22 ], [ %14, %12 ]
  %20 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %13, i16 1)
  %math = extractvalue { i16, i1 } %20, 0
  %ov = extractvalue { i16, i1 } %20, 1
  br i1 %ov, label %16, label %12

21:
  tail call cc 1005 addrspace(1) void @N$EBND(), !noalias !34
  unreachable

22:
  %23 = getelementptr i8, ptr addrspace(1) %10, i16 %13
  %24 = load i8, ptr addrspace(1) %23, !noalias !35, !alias.scope !36
  %25 = getelementptr inbounds i8, ptr %5, i16 %14
  %26 = addrspacecast ptr %25 to ptr addrspace(5)
  store i8 %24, ptr addrspace(5) %26, !noalias !36, !alias.scope !35
  %27 = add nuw nsw i16 %14, 1
  br label %18

28:
  %29 = phi i16 [ %19, %16 ], [ 0, %b1 ]
  %30 = getelementptr inbounds nuw i8, ptr addrspace(5) %6, i16 %29
  store i8 0, ptr addrspace(5) %30, !noalias !36, !alias.scope !35
  %31 = icmp eq i8 %4, 0
  br i1 %31, label %b7, label %b6

b6:
  %32 = call addrspace(1) i16 @LL$CREATE(ptr addrspace(1) %7)
  br label %b8

b7:
  %33 = call addrspace(1) i16 @LL$OPEN(ptr addrspace(1) %7, i8 zeroext %3)
  br label %b8

b8:
  %34 = phi i16 [ %32, %b6 ], [ %33, %b7 ]
  ret i16 %34
}

define cc 1005 range(i16 -1, 1) i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [136 x i8]
  %1 = alloca [136 x i8], align 1
  %2 = alloca [134 x i8], align 2
  %3 = addrspacecast ptr %1 to ptr addrspace(5)
  %4 = tail call cc 1005 addrspace(1) i16 @std.io.handle_of(i16 6, i16 6, ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6) to ptr addrspace(1)), i8 zeroext 0, i8 0)
  call cc 1005 addrspace(1) void @std.io.opened(ptr addrspace(5) %3, i16 %4)
  %copyload = load i8, ptr %1, align 1
  %5 = getelementptr inbounds nuw i8, ptr %1, i16 2
  %copyload10 = load i16, ptr %5, align 1
  %6 = getelementptr inbounds nuw i8, ptr %1, i16 132
  %copyload11 = load i16, ptr %6, align 1
  %7 = getelementptr inbounds nuw i8, ptr %1, i16 134
  %copyload12 = load i16, ptr %7, align 1
  %8 = icmp eq i8 %copyload, 0
  br i1 %8, label %b3, label %common.ret

common.ret:
  %common.op = phi i16 [ -1, %b1 ], [ -1, %b26 ], [ -1, %b14 ], [ %42, %b24 ]
  ret i16 %common.op

b3:
  %9 = getelementptr inbounds nuw i8, ptr %1, i16 4
  store i16 %copyload10, ptr %2, align 2
  %sroa_idx5 = getelementptr inbounds nuw i8, ptr %2, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr nonnull align 2 %sroa_idx5, ptr nonnull align 1 %9, i16 128, i1 false)
  %sroa_idx7 = getelementptr inbounds nuw i8, ptr %2, i16 130
  store i16 %copyload11, ptr %sroa_idx7, align 2
  %sroa_idx9 = getelementptr inbounds nuw i8, ptr %2, i16 132
  store i16 %copyload12, ptr %sroa_idx9, align 2
  call void @llvm.lifetime.start.p0(i64 136, ptr nonnull %0)
  %10 = addrspacecast ptr %0 to ptr addrspace(5)
  %11 = tail call cc 1005 addrspace(1) i16 @std.io.handle_of(i16 7, i16 7, ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6) to ptr addrspace(1)), i8 zeroext 1, i8 1)
  call cc 1005 addrspace(1) void @std.io.opened(ptr addrspace(5) %10, i16 %11)
  %copyload1 = load i8, ptr %0, align 1
  %12 = getelementptr inbounds nuw i8, ptr %0, i16 2
  %copyload17 = load i16, ptr %12, align 1
  call void @llvm.lifetime.end.p0(i64 136, ptr nonnull %0)
  %13 = icmp eq i8 %copyload1, 0
  br i1 %13, label %b11, label %b14

b11:
  %14 = addrspacecast ptr %2 to ptr addrspace(5)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !47)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !41), !noalias !48
  %15 = tail call i16 @llvm.usub.sat.i16(i16 %copyload12, i16 %copyload11), !noalias !49
  br label %26

b14:
  %16 = tail call addrspace(1) i16 @LL$CLOSE(i16 %copyload10)
  br label %common.ret

17:
  %18 = getelementptr i8, ptr @$var_block, i16 %27
  %19 = getelementptr inbounds i8, ptr %2, i16 %28
  %20 = getelementptr inbounds i8, ptr %19, i16 2
  %21 = addrspacecast ptr %20 to ptr addrspace(5)
  %22 = load i8, ptr addrspace(5) %21, !alias.scope !49
  store i8 %22, ptr %18, !noalias !49
  %23 = add nuw i16 %28, 1
  %24 = getelementptr inbounds i8, ptr addrspace(5) %14, i16 130
  store i16 %23, ptr addrspace(5) %24, !alias.scope !49
  %25 = add nuw nsw i16 %27, 1
  %exitcond1 = icmp eq i16 %25, 256
  br i1 %exitcond1, label %b24, label %26

26:
  %27 = phi i16 [ 0, %b11 ], [ %25, %17 ]
  %28 = phi i16 [ %copyload11, %b11 ], [ %23, %17 ]
  %exitcond = icmp eq i16 %27, %15
  br i1 %exitcond, label %29, label %17

29:
  %30 = getelementptr i8, ptr addrspace(1) addrspacecast (ptr @$var_block to ptr addrspace(1)), i16 %27
  %31 = sub nuw nsw i16 256, %27
  %32 = tail call addrspace(1) i32 @LL$READ(i16 %copyload10, ptr addrspace(1) %30, i16 %31), !noalias !49
  %33 = icmp sgt i32 %32, -1
  %34 = trunc i32 %32 to i16
  %35 = add i16 %27, %34
  %36 = icmp eq i16 %35, 256
  %or.cond = and i1 %33, %36
  br i1 %or.cond, label %b24, label %b26

b24:
  %37 = tail call addrspace(1) i32 @LL$WRITE_FILE(i16 %copyload17, ptr addrspace(1) addrspacecast (ptr @$var_row to ptr addrspace(1)), i16 258)
  %38 = and i32 %37, -2147418113
  %39 = icmp ne i32 %38, 258
  %40 = tail call addrspace(1) i16 @LL$CLOSE(i16 %copyload17)
  %41 = tail call addrspace(1) i16 @LL$CLOSE(i16 %copyload10)
  %42 = sext i1 %39 to i16
  br label %common.ret

b26:
  %43 = tail call addrspace(1) i16 @LL$CLOSE(i16 %copyload17)
  %44 = tail call addrspace(1) i16 @LL$CLOSE(i16 %copyload10)
  br label %common.ret
}

declare i32 @LL$WRITE_FILE(i16, ptr addrspace(1), i16) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare i16 @LL$CREATE(ptr addrspace(1)) addrspace(1)

declare i16 @LL$OPEN(ptr addrspace(1), i8) addrspace(1)

declare i32 @LL$READ(i16, ptr addrspace(1), i16) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare i16 @LL$CLOSE(i16) addrspace(1)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.memset.p1.i16(ptr addrspace(1) nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare i16 @llvm.umax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.usub.sat.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
!9 = !{i8 0, i8 2}
!10 = !{i8 0, i8 2}
!11 = !{i8 0, i8 2}
!12 = !{i8 0, i8 2}
!13 = !{i8 0, i8 2}
!14 = !{i8 0, i8 2}
!15 = !{i8 0, i8 2}
!16 = !{i8 0, i8 2}
!17 = !{i8 0, i8 2}
!18 = !{i8 0, i8 2}
!19 = !{i8 0, i8 2}
!20 = !{i8 0, i8 2}
!21 = !{i8 0, i8 2}
!22 = !{i8 0, i8 2}
!23 = !{i8 0, i8 2}
!24 = !{!"branch_weights", i32 1, i32 1048575}
!25 = !{!"branch_weights", i32 1048575, i32 1}
!26 = !{i8 0, i8 2}
!27 = !{i8 0, i8 2}
!28 = !{i8 0, i8 2}
!29 = distinct !{!29, !"inlined"}
!30 = distinct !{!30, !29, !"inlined: argument 0"}
!31 = !{!30}
!32 = distinct !{!32, !29, !"inlined: argument 1"}
!33 = !{!32}
!34 = !{!30, !32}
!35 = !{!32}
!36 = !{!30}
!37 = distinct !{!37, !"inlined"}
!38 = distinct !{!38, !37, !"inlined: argument 0"}
!39 = !{!38}
!40 = !{!38}
!41 = !{!43}
!42 = !{!43}
!43 = distinct !{!43, !44, !"inlined: argument 0"}
!44 = distinct !{!44, !"inlined"}
!45 = distinct !{!45, !"inlined"}
!46 = distinct !{!46, !45, !"inlined: argument 0"}
!47 = !{!46}
!48 = !{!46}
!49 = !{!43, !46}
