target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [13 x i8] c"\08\00\06\00\06\00linear\00"
@$str3 = internal constant [9 x i8] c"\08\00\02\00\02\00in\00"
@$str4 = internal constant [10 x i8] c"\08\00\03\00\03\00out\00"
@$str5 = internal constant [13 x i8] c"\08\00\06\00\06\00smooth\00"
@$str6 = internal constant [11 x i8] c"\08\00\04\00\04\00step\00"
@$str7 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 5, i16 2)
  store ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6), ptr %0
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 2
  store ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6), ptr %1
  %2 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6), ptr %2
  %3 = getelementptr inbounds nuw i8, ptr %0, i16 6
  store ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6), ptr %3
  %4 = getelementptr inbounds nuw i8, ptr %0, i16 8
  store ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6), ptr %4
  %5 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 5, i16 2)
  store i16 0, ptr %5
  %6 = getelementptr inbounds nuw i8, ptr %5, i16 2
  store i16 1, ptr %6
  %7 = getelementptr inbounds nuw i8, ptr %5, i16 4
  store i16 2, ptr %7
  %8 = getelementptr inbounds nuw i8, ptr %5, i16 6
  store i16 3, ptr %8
  %9 = getelementptr inbounds nuw i8, ptr %5, i16 8
  store i16 4, ptr %9
  %10 = getelementptr i8, ptr %5, i16 -4
  %11 = load i16, ptr %10
  %12 = icmp eq i16 %11, 0
  br i1 %12, label %b5.thread, label %13

b5.thread:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %5)
  br label %b14

13:
  br label %b3

b3:
  %14 = phi i16 [ 0, %13 ], [ %78, %b12 ]
  %15 = getelementptr i8, ptr %5, i16 -4
  %16 = load i16, ptr %15
  %17 = icmp ult i16 %14, %16
  br i1 %17, label %b7, label %b6, !prof !10

b5:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %5)
  %18 = icmp eq ptr %0, null
  br i1 %18, label %b13, label %b14

b6:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b7:
  %19 = shl i16 %14, 1
  %20 = getelementptr inbounds i8, ptr %5, i16 %19
  %21 = load i16, ptr %20
  tail call cc 1005 addrspace(1) void @N$PBEG()
  %22 = getelementptr i8, ptr %0, i16 -4
  %23 = load i16, ptr %22
  %24 = icmp ult i16 %14, %23
  br i1 %24, label %b8, label %b6, !prof !10

b8:
  %25 = getelementptr inbounds i8, ptr %0, i16 %19
  %26 = load ptr, ptr %25
  tail call cc 1005 addrspace(1) void @N$PFLD(i8 zeroext 6, i8 zeroext 10, i8 zeroext 32, i8 zeroext 1)
  tail call cc 1005 addrspace(1) void @N$PS(ptr %26)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  %27 = tail call cc 1005 addrspace(1) ptr @N$PEND()
  br label %b10

b10:
  %28 = phi i16 [ %77, %65 ], [ 100, %b8 ]
  %29 = phi i16 [ %76, %65 ], [ 0, %b8 ]
  %30 = phi i16 [ %75, %65 ], [ 0, %b8 ]
  %31 = phi i16 [ %74, %65 ], [ 200, %b8 ]
  %32 = phi i16 [ 0, %b8 ], [ %73, %65 ]
  %33 = phi ptr [ %27, %b8 ], [ %72, %65 ]
  tail call void @llvm.experimental.noalias.scope.decl(metadata !13)
  switch i16 %21, label %42 [
    i16 0, label %34
    i16 1, label %35
    i16 2, label %38
    i16 3, label %48
  ]

34:
  br label %65

35:
  %36 = mul nuw nsw i16 %29, %29
  %37 = udiv i16 %36, 100
  br label %65

38:
  %39 = mul nuw nsw i16 %28, %28
  %40 = udiv i16 %39, 100
  %41 = sub nuw nsw i16 100, %40
  br label %65

42:
  %tmp1 = trunc i16 %29 to i8
  %43 = urem i8 %tmp1, 50
  %44 = mul nsw i8 %43, -1
  %45 = zext i8 %44 to i16
  %46 = add i16 %29, %45
  %tmp = trunc i16 %46 to i8
  %47 = zext i8 %tmp to i16
  br label %65

48:
  %49 = icmp samesign ult i16 %32, 3
  br i1 %49, label %50, label %53

50:
  %51 = mul nuw nsw i16 %30, %30
  %52 = udiv i16 %51, 200
  br label %65

53:
  %54 = mul nuw i16 %31, %31
  %55 = sdiv i16 %54, -100
  %56 = srem i16 %54, 100
  %57 = lshr i16 %56, 15
  %58 = add nsw i16 %55, 100
  %59 = add nsw i16 %58, %57
  %60 = sdiv i16 %59, 2
  %61 = lshr i16 %59, 15
  %62 = and i16 %61, %59
  %63 = add nsw i16 %60, 50
  %64 = sub nsw i16 %63, %62
  br label %65

65:
  %common.op = phi i16 [ %37, %35 ], [ %41, %38 ], [ %47, %42 ], [ %29, %34 ], [ %52, %50 ], [ %64, %53 ]
  %66 = mul nsw i16 %common.op, 40
  %67 = sdiv i16 %66, 100
  %68 = srem i16 %66, 100
  %69 = ashr i16 %68, 15
  %70 = add nsw i16 %69, %67
  tail call cc 1005 addrspace(1) void @N$PBEG()
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  tail call cc 1005 addrspace(1) void @N$PFLD(i8 zeroext 3, i8 zeroext 10, i8 zeroext 32, i8 zeroext 0)
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %70)
  %71 = tail call cc 1005 addrspace(1) ptr @N$PEND()
  %72 = tail call cc 1005 addrspace(1) ptr @N$TAPP(ptr %33, ptr %71)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %71)
  %73 = add nuw nsw i16 %32, 1
  %74 = add nsw i16 %31, -40
  %75 = add nuw nsw i16 %30, 40
  %76 = add nuw nsw i16 %29, 20
  %77 = add nsw i16 %28, -20
  %exitcond = icmp eq i16 %73, 6
  br i1 %exitcond, label %b12, label %b10

b12:
  tail call cc 1005 addrspace(1) void @N$PS(ptr %72)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %72)
  %78 = add nuw i16 %14, 1
  %exitcond1 = icmp eq i16 %78, %11
  br i1 %exitcond1, label %b5, label %b3

b13:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %0)
  ret i16 0

b14:
  %79 = getelementptr i8, ptr %0, i16 -4
  %80 = load i16, ptr %79
  %81 = icmp eq i16 %80, 0
  br i1 %81, label %b13, label %82

82:
  br label %b17

b17:
  %83 = phi ptr [ %0, %82 ], [ %87, %b17 ]
  %84 = phi i16 [ %80, %82 ], [ %86, %b17 ]
  %85 = load ptr, ptr %83
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %85)
  %86 = add i16 %84, -1
  %87 = getelementptr i8, ptr %83, i16 2
  %exitcond2 = icmp eq i16 %86, 0
  br i1 %exitcond2, label %b13, label %b17
}

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PBEG() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PFLD(i8, i8, i8, i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 ptr @N$PEND() addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$TAPP(ptr, ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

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
