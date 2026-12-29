target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str2 = internal constant [9 x i8] c"\08\00\02\00\02\00\0D\0A\00"
@$str3 = internal constant [14 x i8] c"\08\00\07\00\07\00closed \00"
@$str4 = internal constant [14 x i8] c"\08\00\07\00\07\00 after \00"
@$str5 = internal constant [13 x i8] c"\08\00\06\00\06\00 lines\00"
@$str6 = internal constant [14 x i8] c"\08\00\07\00\07\00LOG.TXT\00"
@$str7 = internal constant [14 x i8] c"\08\00\07\00\07\00started\00"
@$str8 = internal constant [18 x i8] c"\08\00\0B\00\0B\00SCRATCH.TXT\00"
@$str9 = internal constant [16 x i8] c"\08\00\09\00\09\00temporary\00"
@$str10 = internal constant [24 x i8] c"\08\00\11\00\11\00moved, still open\00"
@$str11 = internal constant [11 x i8] c"\08\00\04\00\04\00done\00"

define internal cc 1005 i16 @std.io.handle_of(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2, i8 %3, i8 %4) addrspace(1) nearcode noipa runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %5 = alloca [80 x i8]
  call void @llvm.memset.p0.i16(ptr nonnull align 1 %5, i8 0, i16 80, i1 false)
  %6 = addrspacecast ptr %5 to ptr addrspace(5)
  %7 = addrspacecast ptr %5 to ptr addrspace(1)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !23)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !25)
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
  br i1 %17, label %28, label %21, !prof !17

18:
  %19 = phi i16 [ %27, %22 ], [ %14, %12 ]
  %20 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %13, i16 1)
  %math = extractvalue { i16, i1 } %20, 0
  %ov = extractvalue { i16, i1 } %20, 1
  br i1 %ov, label %16, label %12

21:
  tail call cc 1005 addrspace(1) void @N$EBND(), !noalias !26
  unreachable

22:
  %23 = getelementptr i8, ptr addrspace(1) %10, i16 %13
  %24 = load i8, ptr addrspace(1) %23, !noalias !27, !alias.scope !28
  %25 = getelementptr inbounds i8, ptr %5, i16 %14
  %26 = addrspacecast ptr %25 to ptr addrspace(5)
  store i8 %24, ptr addrspace(5) %26, !noalias !28, !alias.scope !27
  %27 = add nuw nsw i16 %14, 1
  br label %18

28:
  %29 = phi i16 [ %19, %16 ], [ 0, %b1 ]
  %30 = getelementptr inbounds nuw i8, ptr addrspace(5) %6, i16 %29
  store i8 0, ptr addrspace(5) %30, !noalias !28, !alias.scope !27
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

define internal cc 1006 void @std.io.File.write(ptr addrspace(5) nocapture nofree writeonly initializes((0, 1), (2, 6)) "llrm.reads"="" "llrm.writes"="0:1,2:6" %0, i16 %1, i16 range(i16 2, 18) %2, ptr addrspace(1) noalias readonly %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = tail call addrspace(1) i32 @LL$WRITE_FILE(i16 %1, ptr addrspace(1) %3, i16 %2)
  %5 = icmp slt i32 %4, 0
  br i1 %5, label %6, label %14

6:
  %7 = trunc i32 %4 to i16
  switch i16 %7, label %9 [
    i16 -2, label %12
    i16 -3, label %12
    i16 -5, label %8
  ]

8:
  br label %12

9:
  %10 = mul i32 %4, -65536
  %11 = or disjoint i32 %10, 2
  br label %12

12:
  %common.op = phi i32 [ 1, %8 ], [ %11, %9 ], [ 0, %6 ], [ 0, %6 ]
  %13 = and i32 %common.op, -65536
  br label %14

14:
  %15 = phi i32 [ %common.op, %12 ], [ %4, %b1 ]
  %16 = phi i32 [ %13, %12 ], [ 0, %b1 ]
  %17 = phi i8 [ 1, %12 ], [ 0, %b1 ]
  store i8 %17, ptr addrspace(5) %0, align 1
  %18 = getelementptr inbounds nuw i8, ptr addrspace(5) %0, i16 2
  %19 = and i32 %15, 65535
  %insert.insert = or disjoint i32 %16, %19
  store i32 %insert.insert, ptr addrspace(5) %18, align 1
  ret void
}

define internal cc 1005 void @Log.create(ptr addrspace(5) nocapture nofree writeonly %0, ptr %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = getelementptr i8, ptr %1, i16 -4
  %3 = load i16, ptr %2
  %4 = addrspacecast ptr %1 to ptr addrspace(1)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !31)
  %5 = tail call cc 1005 addrspace(1) i16 @std.io.handle_of(i16 %3, i16 %3, ptr addrspace(1) %4, i8 zeroext 1, i8 1)
  %6 = icmp slt i16 %5, 0
  br i1 %6, label %7, label %b3

7:
  switch i16 %5, label %9 [
    i16 -2, label %b2
    i16 -3, label %b2
    i16 -5, label %8
  ]

8:
  br label %b2

9:
  %10 = sub i16 0, %5
  %insert.ext3 = zext i16 %10 to i32
  %insert.shift = shl nuw i32 %insert.ext3, 16
  %11 = or disjoint i32 %insert.shift, 2
  br label %b2

common.ret:
  %sink = phi ptr [ null, %b3 ], [ %1, %b2 ]
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %sink)
  ret void

b2:
  %common.op = phi i32 [ 1, %8 ], [ %11, %9 ], [ 0, %7 ], [ 0, %7 ]
  store i8 1, ptr addrspace(5) %0
  %12 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i32 %common.op, ptr addrspace(5) %12, align 1
  br label %common.ret

b3:
  %13 = addrspacecast ptr addrspace(5) %0 to ptr addrspace(1)
  %insert.ext1 = zext nneg i16 %5 to i32
  store i8 0, ptr addrspace(5) %0
  %14 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store ptr %1, ptr addrspace(5) %14
  %15 = getelementptr i8, ptr addrspace(5) %0, i16 4
  store i32 %insert.ext1, ptr addrspace(5) %15, align 2
  %16 = getelementptr i8, ptr addrspace(1) %13, i16 8
  tail call void @llvm.memset.p1.i16(ptr addrspace(1) align 2 %16, i8 0, i16 132, i1 false)
  br label %common.ret
}

define internal cc 1005 void @Log.write(ptr addrspace(5) nocapture nofree "llrm.reads"="2:4,136:138" "llrm.writes"="136:138" %0, i16 range(i16 7, 18) %1, ptr %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = addrspacecast ptr %2 to ptr addrspace(1)
  %4 = alloca [6 x i8]
  %5 = alloca [6 x i8]
  %6 = addrspacecast ptr %5 to ptr addrspace(5)
  %7 = getelementptr inbounds nuw i8, ptr addrspace(5) %0, i16 2
  %8 = load i16, ptr addrspace(5) %7
  call cc 1006 addrspace(1) void @std.io.File.write(ptr addrspace(5) %6, i16 %8, i16 %1, ptr addrspace(1) %3)
  %9 = addrspacecast ptr %4 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @std.io.File.write(ptr addrspace(5) %9, i16 %8, i16 2, ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6) to ptr addrspace(1)))
  %10 = getelementptr inbounds nuw i8, ptr addrspace(5) %0, i16 136
  %11 = load i16, ptr addrspace(5) %10
  %12 = add i16 %11, 1
  store i16 %12, ptr addrspace(5) %10
  ret void
}

define internal cc 1005 void @Log.drop(ptr %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %0)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %1)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  ret void
}

define cc 1005 range(i16 0, 2) i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [138 x i8], align 1
  %1 = alloca [138 x i8], align 1
  %2 = alloca [140 x i8]
  %3 = alloca [138 x i8]
  %4 = alloca [140 x i8]
  call void @llvm.lifetime.start.p0(i64 140, ptr nonnull %4)
  call void @llvm.lifetime.start.p0(i64 138, ptr nonnull %3)
  call void @llvm.lifetime.start.p0(i64 140, ptr nonnull %2)
  call void @llvm.lifetime.start.p0(i64 138, ptr nonnull %1)
  %5 = addrspacecast ptr %4 to ptr addrspace(5)
  call cc 1005 addrspace(1) void @Log.create(ptr addrspace(5) %5, ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  %6 = load i8, ptr %4, !tbaa !2, !range !19
  %7 = icmp eq i8 %6, 0
  %sink4.sroa.gep1 = getelementptr inbounds nuw i8, ptr %1, i16 2
  br i1 %7, label %8, label %34

8:
  %sink4.sroa.gep = getelementptr inbounds nuw i8, ptr %0, i16 2
  %9 = getelementptr inbounds nuw i8, ptr %4, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr nonnull %0, ptr nonnull %9, i16 138, i1 false)
  %10 = addrspacecast ptr %0 to ptr addrspace(5)
  call cc 1005 addrspace(1) void @Log.write(ptr addrspace(5) %10, i16 7, ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  %11 = addrspacecast ptr %2 to ptr addrspace(5)
  call cc 1005 addrspace(1) void @Log.create(ptr addrspace(5) %11, ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6))
  %12 = load i8, ptr %2, !tbaa !2, !range !19
  %13 = icmp eq i8 %12, 0
  br i1 %13, label %14, label %26

14:
  %15 = getelementptr inbounds nuw i8, ptr %2, i16 2
  call void @llvm.memcpy.p0.p0.i16(ptr nonnull %3, ptr nonnull %15, i16 138, i1 false)
  %16 = addrspacecast ptr %3 to ptr addrspace(5)
  call cc 1005 addrspace(1) void @Log.write(ptr addrspace(5) %16, i16 9, ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6))
  %17 = load ptr, ptr addrspace(5) %16
  %18 = getelementptr inbounds nuw i8, ptr addrspace(5) %16, i16 136
  %19 = load i16, ptr addrspace(5) %18
  tail call cc 1005 addrspace(1) void @Log.drop(ptr %17, i16 %19)
  %20 = getelementptr inbounds nuw i8, ptr %3, i16 2
  %21 = addrspacecast ptr %20 to ptr addrspace(5)
  %22 = load i16, ptr addrspace(5) %21
  %23 = tail call addrspace(1) i16 @LL$CLOSE(i16 %22)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %17)
  %24 = addrspacecast ptr %1 to ptr addrspace(5)
  %25 = addrspacecast ptr %1 to ptr addrspace(1)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !36)
  call void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) %25, ptr nonnull %0, i16 138, i1 false)
  call cc 1005 addrspace(1) void @Log.write(ptr addrspace(5) %24, i16 17, ptr getelementptr inbounds nuw (i8, ptr @$str10, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  br label %26

26:
  %27 = phi ptr addrspace(5) [ %10, %8 ], [ %24, %14 ]
  %sink4.sroa.phi = phi ptr [ %sink4.sroa.gep1, %14 ], [ %sink4.sroa.gep, %8 ]
  %.ph = phi i16 [ 0, %14 ], [ 1, %8 ]
  %28 = load ptr, ptr addrspace(5) %27
  %29 = getelementptr inbounds nuw i8, ptr addrspace(5) %27, i16 136
  %30 = load i16, ptr addrspace(5) %29
  tail call cc 1005 addrspace(1) void @Log.drop(ptr %28, i16 %30)
  %31 = addrspacecast ptr %sink4.sroa.phi to ptr addrspace(5)
  %32 = load i16, ptr addrspace(5) %31
  %33 = tail call addrspace(1) i16 @LL$CLOSE(i16 %32)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %28)
  br label %34

34:
  %35 = phi i16 [ 1, %b1 ], [ %.ph, %26 ]
  call void @llvm.lifetime.end.p0(i64 138, ptr nonnull %1)
  call void @llvm.lifetime.end.p0(i64 140, ptr nonnull %2)
  call void @llvm.lifetime.end.p0(i64 138, ptr nonnull %3)
  call void @llvm.lifetime.end.p0(i64 140, ptr nonnull %4)
  ret i16 %35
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

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.memcpy.p1.p1.i16(ptr addrspace(1) noalias nocapture writeonly, ptr addrspace(1) noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.memset.p1.i16(ptr addrspace(1) nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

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
!16 = !{!"branch_weights", i32 1, i32 1048575}
!17 = !{!"branch_weights", i32 1048575, i32 1}
!18 = !{i8 0, i8 2}
!19 = !{i8 0, i8 2}
!20 = !{i8 0, i8 2}
!21 = distinct !{!21, !"inlined"}
!22 = distinct !{!22, !21, !"inlined: argument 0"}
!23 = !{!22}
!24 = distinct !{!24, !21, !"inlined: argument 1"}
!25 = !{!24}
!26 = !{!22, !24}
!27 = !{!24}
!28 = !{!22}
!29 = distinct !{!29, !"inlined"}
!30 = distinct !{!30, !29, !"inlined: argument 0"}
!31 = !{!30}
!32 = !{!30}
!33 = distinct !{!33, !"inlined"}
!34 = distinct !{!34, !33, !"inlined: argument 0"}
!35 = !{!34}
!36 = !{!37}
!37 = distinct !{!37, !38, !"inlined: argument 0"}
!38 = distinct !{!38, !"inlined"}
