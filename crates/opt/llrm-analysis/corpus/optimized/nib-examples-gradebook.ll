target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [10 x i8] c"\08\00\03\00\03\00ada\00"
@$str2 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str3 = internal constant [9 x i8] c"\08\00\02\00\02\00: \00"
@$str4 = internal constant [21 x i8] c"\08\00\0E\00\0E\00 marks, first \00"
@$str5 = internal constant [14 x i8] c"\08\00\07\00\07\00recent \00"
@$str6 = internal constant [17 x i8] c"\08\00\0A\00\0A\00, average \00"
@$str7 = internal constant [12 x i8] c"\08\00\05\00\05\00best \00"
@$str8 = internal constant [21 x i8] c"\08\00\0E\00\0E\00week 2 day 2: \00"
@$str9 = internal constant [20 x i8] c"\08\00\0D\00\0D\00, week 1 has \00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6), i16 1, i16 2)
  store i16 71, ptr %0
  %1 = getelementptr i8, ptr %0, i16 -4
  %2 = load i16, ptr %1
  %3 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr %0, i16 1, i16 2)
  %4 = shl i16 %2, 1
  %5 = getelementptr inbounds i8, ptr %3, i16 %4
  store i16 64, ptr %5
  %6 = getelementptr i8, ptr %3, i16 -4
  %7 = load i16, ptr %6
  %8 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr %3, i16 1, i16 2)
  %9 = shl i16 %7, 1
  %10 = getelementptr inbounds i8, ptr %8, i16 %9
  store i16 80, ptr %10
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  %11 = getelementptr i8, ptr %8, i16 -4
  %12 = load i16, ptr %11
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %12)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  %13 = load i16, ptr %11
  %14 = icmp eq i16 %13, 0
  br i1 %14, label %b2, label %b3, !prof !11

b2:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %15 = load i16, ptr %8
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %15)
  tail call cc 1005 addrspace(1) void @N$PN()
  br label %16

16:
  %17 = phi i16 [ %27, %22 ], [ 0, %b3 ]
  %18 = getelementptr i8, ptr %8, i16 -4
  %19 = load i16, ptr %18
  %20 = icmp ult i16 %17, %19
  br i1 %20, label %22, label %21, !prof !10

21:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

22:
  %23 = shl i16 %17, 1
  %24 = getelementptr inbounds i8, ptr %8, i16 %23
  %25 = load i16, ptr %24
  %26 = add i16 %25, 5
  store i16 %26, ptr %24
  %27 = add nuw i16 %17, 1
  %exitcond1 = icmp eq i16 %27, %13
  br i1 %exitcond1, label %28, label %16

28:
  %29 = getelementptr i8, ptr %8, i16 -4
  %30 = load i16, ptr %29
  %31 = shl i16 %30, 1
  %32 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr nonnull %8, i16 1, i16 2)
  %33 = getelementptr inbounds i8, ptr %32, i16 %31
  store i16 5, ptr %33
  %34 = getelementptr i8, ptr %32, i16 -4
  %35 = load i16, ptr %34
  %36 = icmp eq i16 %35, 0
  br i1 %36, label %b2, label %b4, !prof !12

b4:
  %37 = getelementptr i8, ptr %32, i16 2
  %38 = add i16 %35, -1
  tail call void @llvm.experimental.noalias.scope.decl(metadata !16)
  %39 = icmp eq i16 %38, 0
  br i1 %39, label %49, label %40

40:
  br label %41

41:
  %42 = phi ptr [ %37, %40 ], [ %48, %41 ]
  %43 = phi i16 [ %38, %40 ], [ %47, %41 ]
  %44 = phi i16 [ %46, %41 ], [ 0, %40 ]
  %45 = load i16, ptr %42, !alias.scope !17
  %46 = add i16 %45, %44
  %47 = add i16 %43, -1
  %48 = getelementptr i8, ptr %42, i16 2
  %exitcond = icmp eq i16 %47, 0
  br i1 %exitcond, label %49, label %41

49:
  %50 = phi i16 [ 0, %b4 ], [ %46, %41 ]
  %51 = sdiv i16 %50, %38
  %52 = srem i16 %50, %38
  %53 = icmp eq i16 %52, 0
  %54 = xor i16 %52, %38
  %55 = ashr i16 %54, 15
  %56 = select i1 %53, i16 0, i16 %55
  %57 = add i16 %56, %51
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %38)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %57)
  tail call cc 1005 addrspace(1) void @N$PN()
  %58 = getelementptr i8, ptr %32, i16 -4
  %59 = load i16, ptr %58
  %60 = icmp eq i16 %59, 0
  br i1 %60, label %b8, label %61

61:
  br label %b6

b6:
  %62 = phi ptr [ %32, %61 ], [ %68, %b6 ]
  %63 = phi i16 [ %59, %61 ], [ %67, %b6 ]
  %64 = phi i16 [ %66, %b6 ], [ 0, %61 ]
  %65 = load i16, ptr %62
  %66 = tail call i16 @llvm.smax.i16(i16 %65, i16 %64)
  %67 = add i16 %63, -1
  %68 = getelementptr i8, ptr %62, i16 2
  %exitcond2 = icmp eq i16 %67, 0
  br i1 %exitcond2, label %b8, label %b6

b8:
  %69 = phi i16 [ 0, %49 ], [ %66, %b6 ]
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %69)
  tail call cc 1005 addrspace(1) void @N$PN()
  %70 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6), i16 1, i16 2)
  %71 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6), i16 3, i16 2)
  store i16 1, ptr %71
  %72 = getelementptr inbounds nuw i8, ptr %71, i16 2
  store i16 2, ptr %72
  %73 = getelementptr inbounds nuw i8, ptr %71, i16 4
  store i16 3, ptr %73
  store ptr %71, ptr %70
  %74 = getelementptr i8, ptr %70, i16 -4
  %75 = load i16, ptr %74
  %76 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr %70, i16 1, i16 2)
  %77 = shl i16 %75, 1
  %78 = getelementptr inbounds i8, ptr %76, i16 %77
  %79 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6), i16 2, i16 2)
  store i16 4, ptr %79
  %80 = getelementptr inbounds nuw i8, ptr %79, i16 2
  store i16 5, ptr %80
  store ptr %79, ptr %78
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6))
  %81 = getelementptr i8, ptr %76, i16 -4
  %82 = load i16, ptr %81
  %83 = icmp ugt i16 %82, 1
  br i1 %83, label %b12, label %b2, !prof !10

b12:
  %84 = getelementptr inbounds nuw i8, ptr %76, i16 2
  %85 = load ptr, ptr %84
  %86 = getelementptr i8, ptr %85, i16 -4
  %87 = load i16, ptr %86
  %88 = icmp ugt i16 %87, 1
  br i1 %88, label %b13, label %b2, !prof !10

b13:
  %89 = getelementptr inbounds nuw i8, ptr %85, i16 2
  %90 = load i16, ptr %89
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %90)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6))
  %91 = getelementptr i8, ptr %76, i16 -4
  %92 = load i16, ptr %91
  %93 = icmp eq i16 %92, 0
  br i1 %93, label %b2, label %b16, !prof !13

b15:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %76)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %32)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  ret i16 0

b16:
  %94 = load ptr, ptr %76
  %95 = getelementptr i8, ptr %94, i16 -4
  %96 = load i16, ptr %95
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %96)
  tail call cc 1005 addrspace(1) void @N$PN()
  br label %b19

b19:
  %97 = phi i16 [ 0, %b16 ], [ %101, %b19 ]
  %98 = shl i16 %97, 1
  %99 = getelementptr inbounds i8, ptr %76, i16 %98
  %100 = load ptr, ptr %99
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %100)
  %101 = add nuw i16 %97, 1
  %exitcond3 = icmp eq i16 %101, %92
  br i1 %exitcond3, label %b15, label %b19
}

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

declare i16 @llvm.smax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
!11 = !{!"branch_weights", i32 1, i32 1048575}
!12 = !{!"branch_weights", i32 1, i32 1048575}
!13 = !{!"branch_weights", i32 1, i32 1048575}
!14 = distinct !{!14, !"inlined"}
!15 = distinct !{!15, !14, !"inlined: argument 0"}
!16 = !{!15}
!17 = !{!15}
