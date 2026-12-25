target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [17 x i8] c"\08\00\0A\00\0A\00 .:-=+*#%@\00"
@$str2 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str3 = internal constant [12 x i8] c"\08\00\05\00\05\00step \00"
@$str4 = internal constant [15 x i8] c"\08\00\08\00\08\00, limit \00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  br label %b3

b3:
  %0 = phi i16 [ 0, %b1 ], [ %37, %b9 ]
  %1 = zext nneg i16 %0 to i32
  %2 = mul i32 %1, 446
  %invariant.op1 = sub i32 4915, %2
  br label %b7

b5:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  tail call cc 1005 addrspace(1) void @N$PQ4(i32 204, i8 zeroext 12)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU2(i16 40)
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 0

b7:
  %3 = phi i16 [ 0, %b3 ], [ %44, %b12 ]
  %4 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str2, i16 6), %b3 ], [ %39, %b12 ]
  %5 = zext nneg i16 %3 to i32
  %6 = mul i32 %5, 204
  %7 = add i32 %6, -9011
  br label %8

8:
  %9 = phi i32 [ 0, %b7 ], [ %22, %16 ]
  %10 = phi i32 [ 0, %b7 ], [ %20, %16 ]
  %11 = phi i16 [ 0, %b7 ], [ %23, %16 ]
  %12 = tail call i32 @llvm.smul.fix.i32(i32 %9, i32 %9, i32 12)
  %13 = tail call i32 @llvm.smul.fix.i32(i32 %10, i32 %10, i32 12)
  %14 = add i32 %13, %12
  %15 = icmp sgt i32 %14, 16384
  br i1 %15, label %29, label %16

16:
  %17 = mul i32 %9, 2
  %18 = mul i32 %17, %10
  %19 = ashr i32 %18, 12
  %20 = add i32 %19, %invariant.op1
  %21 = add i32 %7, %12
  %22 = sub i32 %21, %13
  %23 = add nuw nsw i16 %11, 1
  %exitcond = icmp eq i16 %23, 40
  br i1 %exitcond, label %24, label %8

24:
  %25 = getelementptr i8, ptr %4, i16 -4
  %26 = load i16, ptr %25
  %27 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr %4, i16 1, i16 1)
  %28 = getelementptr inbounds i8, ptr %27, i16 %26
  br label %b12

29:
  %30 = getelementptr i8, ptr %4, i16 -4
  %31 = load i16, ptr %30
  %32 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr %4, i16 1, i16 1)
  %33 = getelementptr inbounds i8, ptr %32, i16 %31
  %34 = urem i16 %11, 9
  %35 = getelementptr inbounds nuw i8, ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 %34
  %36 = load i8, ptr %35
  br label %b12

b9:
  tail call cc 1005 addrspace(1) void @N$PS(ptr nonnull %39)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %39)
  %37 = add nuw nsw i16 %0, 1
  %exitcond2 = icmp eq i16 %37, 22
  br i1 %exitcond2, label %b5, label %b3

b12:
  %38 = phi ptr [ %33, %29 ], [ %28, %24 ]
  %39 = phi ptr [ %32, %29 ], [ %27, %24 ]
  %40 = phi i8 [ %36, %29 ], [ 64, %24 ]
  store i8 %40, ptr %38
  %41 = getelementptr i8, ptr %39, i16 -4
  %42 = load i16, ptr %41
  %43 = getelementptr inbounds i8, ptr %39, i16 %42
  store i8 0, ptr %43
  %44 = add nuw nsw i16 %3, 1
  %exitcond1 = icmp eq i16 %44, 64
  br i1 %exitcond1, label %b9, label %b7
}

declare i32 @llvm.smul.fix.i32(i32, i32, i32 immarg) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i32 @llvm.sdiv.fix.i32(i32, i32, i32 immarg) nocallback nofree nosync nounwind willreturn memory(none)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PQ4(i32, i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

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
