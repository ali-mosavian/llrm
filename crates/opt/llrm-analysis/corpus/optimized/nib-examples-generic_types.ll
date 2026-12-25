target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [10 x i8] c"\08\00\03\00\03\00ada\00"
@$str2 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"
@$str3 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str4 = internal constant [11 x i8] c"\08\00\04\00\04\00top \00"
@$str5 = internal constant [12 x i8] c"\08\00\05\00\05\00empty\00"
@$str6 = internal constant [14 x i8] c"\08\00\07\00\07\00stored \00"
@$str7 = internal constant [15 x i8] c"\08\00\08\00\08\00full at \00"
@$str8 = internal constant [18 x i8] c"\08\00\0B\00\0B\00first roll \00"
@$str11 = internal constant [19 x i8] c"\08\00\0C\00\0C\00nothing held\00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 42)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU1(i8 zeroext 7)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  tail call cc 1005 addrspace(1) void @N$PB(i8 1)
  tail call cc 1005 addrspace(1) void @N$PN()
  %0 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6), i16 2, i16 2)
  store i16 5, ptr %0
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 2
  store i16 9, ptr %1
  %2 = getelementptr i8, ptr %0, i16 -4
  %3 = load i16, ptr %2
  %4 = icmp eq i16 %3, 0
  br i1 %4, label %b3, label %b4

b2:
  tail call cc 1005 addrspace(1) void @N$PN()
  %5 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6), i16 3, i16 2)
  store i16 11, ptr %5
  %6 = getelementptr inbounds nuw i8, ptr %5, i16 2
  store i16 12, ptr %6
  %7 = getelementptr inbounds nuw i8, ptr %5, i16 4
  store i16 13, ptr %7
  %8 = getelementptr i8, ptr %5, i16 -4
  %9 = load i16, ptr %8
  %10 = icmp eq i16 %9, 0
  br i1 %10, label %b19, label %11

11:
  br label %b7

b3:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  br label %b2

b4:
  %12 = shl i16 %3, 1
  %13 = getelementptr i8, ptr %0, i16 %12
  %14 = getelementptr i8, ptr %13, i16 -2
  %15 = load i16, ptr %14
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %15)
  br label %b2

b7:
  %16 = phi ptr [ %5, %11 ], [ %26, %b10 ]
  %17 = phi i16 [ %9, %11 ], [ %25, %b10 ]
  %18 = phi ptr [ %23, %b10 ], [ %0, %11 ]
  %19 = load i16, ptr %16
  tail call void @llvm.experimental.noalias.scope.decl(metadata !19)
  %20 = getelementptr i8, ptr %18, i16 -4
  %21 = load i16, ptr %20, !noalias !20
  %22 = icmp eq i16 %21, 3
  br i1 %22, label %b10, label %b12

b10:
  %sink1 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str6, i16 6), %b12 ], [ getelementptr inbounds nuw (i8, ptr @$str7, i16 6), %b7 ]
  %23 = phi ptr [ %27, %b12 ], [ %18, %b7 ]
  tail call cc 1005 addrspace(1) void @N$PS(ptr %sink1)
  %24 = load i16, ptr %16
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %24)
  tail call cc 1005 addrspace(1) void @N$PN()
  %25 = add i16 %17, -1
  %26 = getelementptr i8, ptr %16, i16 2
  %exitcond = icmp eq i16 %25, 0
  br i1 %exitcond, label %b19, label %b7

b12:
  %27 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr nonnull %18, i16 1, i16 2), !noalias !20
  %28 = shl i16 %21, 1
  %29 = getelementptr inbounds i8, ptr %27, i16 %28
  store i16 %19, ptr %29, !noalias !20
  br label %b10

b19:
  %30 = phi ptr [ %0, %b2 ], [ %23, %b10 ]
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %5)
  tail call cc 1005 addrspace(1) void @N$PU1(i8 zeroext -56)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 -1)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call void @llvm.experimental.noalias.scope.decl(metadata !15)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 4)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %30)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  ret i16 0
}

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU1(i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PB(i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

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
!10 = !{!"branch_weights", i32 1, i32 1048575}
!11 = !{!"branch_weights", i32 1048575, i32 1}
!12 = !{i8 0, i8 2}
!13 = distinct !{!13, !"inlined"}
!14 = distinct !{!14, !13, !"inlined: argument 0"}
!15 = !{!14}
!16 = !{!14}
!17 = distinct !{!17, !"inlined"}
!18 = distinct !{!18, !17, !"inlined: argument 0"}
!19 = !{!18}
!20 = !{!18}
