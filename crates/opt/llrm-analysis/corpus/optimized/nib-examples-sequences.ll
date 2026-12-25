target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [12 x i8] c"\08\00\05\00\05\00empty\00"
@$str2 = internal constant [11 x i8] c"\08\00\04\00\04\00one \00"
@$str3 = internal constant [9 x i8] c"\08\00\02\00\02\00..\00"
@$str4 = internal constant [15 x i8] c"\08\00\08\00\08\00 around \00"
@$str5 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str6 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"
@$str7 = internal constant [16 x i8] c"\08\00\09\00\09\00first at \00"
@$str8 = internal constant [8 x i8] c"\08\00\01\00\01\00,\00"
@$str9 = internal constant [16 x i8] c"\08\00\09\00\09\00no points\00"
@$str10 = internal constant [24 x i8] c"\08\00\11\00\11\00starts 1, 2 then \00"
@$str11 = internal constant [12 x i8] c"\08\00\05\00\05\00other\00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6), i16 4, i16 2)
  store i16 1, ptr %0
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 2
  store i16 2, ptr %1
  %2 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store i16 3, ptr %2
  %3 = getelementptr inbounds nuw i8, ptr %0, i16 6
  store i16 4, ptr %3
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call void @llvm.experimental.noalias.scope.decl(metadata !23)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6)), !noalias !24
  tail call cc 1005 addrspace(1) void @N$PI2(i16 7), !noalias !24
  tail call cc 1005 addrspace(1) void @N$PN(), !noalias !24
  %4 = getelementptr i8, ptr %0, i16 -4
  %5 = load i16, ptr %4
  tail call void @llvm.experimental.noalias.scope.decl(metadata !19)
  switch i16 %5, label %7 [
    i16 0, label %6
    i16 1, label %14
  ]

6:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6)), !noalias !20
  br label %16

7:
  %8 = shl i16 %5, 1
  %9 = getelementptr i8, ptr %0, i16 %8
  %10 = getelementptr i8, ptr %9, i16 -2
  %11 = add i16 %5, -2
  %12 = load i16, ptr %0, !alias.scope !20
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %12), !noalias !20
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6)), !noalias !20
  %13 = load i16, ptr %10, !alias.scope !20
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %13), !noalias !20
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6)), !noalias !20
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %11), !noalias !20
  br label %16

14:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6)), !noalias !20
  %15 = load i16, ptr %0, !alias.scope !20
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %15), !noalias !20
  br label %16

16:
  tail call cc 1005 addrspace(1) void @N$PN(), !noalias !20
  %17 = getelementptr i8, ptr %0, i16 -4
  %18 = load i16, ptr %17
  tail call void @llvm.experimental.noalias.scope.decl(metadata !15)
  %19 = icmp sgt i16 %18, 0
  br i1 %19, label %20, label %24

20:
  %21 = add nsw i16 %18, -1
  %22 = load i16, ptr %0, !alias.scope !16
  %23 = add i16 %21, %22
  br label %24

24:
  %common.op = phi i16 [ %23, %20 ], [ -1, %16 ]
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %common.op)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 -1)
  tail call cc 1005 addrspace(1) void @N$PN()
  %25 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6), i16 2, i16 4)
  store i16 1, ptr %25
  %26 = getelementptr i8, ptr %25, i16 2
  store i16 2, ptr %26
  %27 = getelementptr inbounds nuw i8, ptr %25, i16 4
  store i16 3, ptr %27
  %28 = getelementptr i8, ptr %25, i16 6
  store i16 4, ptr %28
  %29 = getelementptr i8, ptr %25, i16 -4
  %30 = load i16, ptr %29
  %31 = icmp sgt i16 %30, 0
  br i1 %31, label %b4, label %b3

b2:
  tail call cc 1005 addrspace(1) void @N$PN()
  %32 = getelementptr i8, ptr %0, i16 -4
  %33 = load i16, ptr %32
  %34 = icmp sgt i16 %33, 1
  br i1 %34, label %b8, label %b7

b3:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6))
  br label %b2

b4:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  %35 = load i16, ptr %25
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %35)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6))
  %36 = getelementptr i8, ptr %25, i16 2
  %37 = load i16, ptr %36
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %37)
  br label %b2

b6:
  tail call cc 1005 addrspace(1) void @N$PN()
  %38 = getelementptr i8, ptr %0, i16 -4
  %39 = load i16, ptr %38
  %40 = icmp eq i16 %39, 0
  %41 = zext i1 %40 to i8
  tail call cc 1005 addrspace(1) void @N$PB(i8 1)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  tail call cc 1005 addrspace(1) void @N$PB(i8 %41)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %25)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %0)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  ret i16 0

b7:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6))
  br label %b6

b8:
  %42 = load i16, ptr %0
  %43 = getelementptr inbounds i8, ptr %0, i16 2
  %44 = load i16, ptr %43
  %45 = icmp eq i16 %42, 1
  %46 = icmp eq i16 %44, 2
  %or.cond = select i1 %45, i1 %46, i1 false
  br i1 %or.cond, label %b10, label %b7

b10:
  %47 = add nsw i16 %33, -2
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str10, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %47)
  br label %b6
}

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$PB(i8) addrspace(1) memory(inaccessiblemem: readwrite)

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
!9 = !{i8 0, i8 2}
!10 = !{i8 0, i8 2}
!11 = !{!"branch_weights", i32 1, i32 1048575}
!12 = !{!"branch_weights", i32 1048575, i32 1}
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
