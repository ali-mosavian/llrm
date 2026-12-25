target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [11 x i8] c"\08\00\04\00\04\00lap \00"
@$str2 = internal constant [9 x i8] c"\08\00\02\00\02\00: \00"
@$str3 = internal constant [8 x i8] c"\08\00\01\00\01\00s\00"
@$str4 = internal constant [19 x i8] c"\08\00\0C\00\0C\00fastest lap \00"
@$str5 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str6 = internal constant [10 x i8] c"\08\00\03\00\03\00ada\00"
@$str7 = internal constant [10 x i8] c"\08\00\03\00\03\00bob\00"
@$str8 = internal constant [13 x i8] c"\08\00\06\00\06\00 made \00"
@$str9 = internal constant [11 x i8] c"\08\00\04\00\04\00 is \00"
@$str10 = internal constant [13 x i8] c"\08\00\06\00\06\00 short\00"
@$str11 = internal constant [15 x i8] c"\08\00\08\00\08\00s pace: \00"
@$str12 = internal constant [20 x i8] c"\08\00\0D\00\0D\00s for 12 laps\00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [4 x i8]
  %1 = alloca [8 x i8]
  store i32 3801150, ptr %1
  %2 = getelementptr inbounds nuw i8, ptr %1, i16 4
  store i32 3735612, ptr %2
  %3 = getelementptr inbounds nuw i8, ptr %0, i16 2
  br label %b12

b6:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  %4 = add nuw i16 %21, 1
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %4)
  tail call cc 1005 addrspace(1) void @N$PN()
  %5 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6), i16 2, i16 4)
  store ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6), ptr %5
  %6 = getelementptr i8, ptr %5, i16 2
  store i16 12, ptr %6
  %7 = getelementptr inbounds nuw i8, ptr %5, i16 4
  store ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6), ptr %7
  %8 = getelementptr i8, ptr %5, i16 6
  store i16 9, ptr %8
  br label %b14

b12:
  %9 = phi i16 [ -8, %b1 ], [ %22, %b12 ]
  %10 = phi i16 [ 0, %b1 ], [ %21, %b12 ]
  %11 = phi i16 [ 0, %b1 ], [ %12, %b12 ]
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  %12 = add nuw nsw i16 %11, 1
  %13 = add i16 %11, 1
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %13)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  %14 = getelementptr i8, ptr %1, i16 %9
  %15 = getelementptr i8, ptr %14, i16 8
  %16 = addrspacecast ptr %15 to ptr addrspace(5)
  %17 = load i16, ptr addrspace(5) %16
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %17)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  %18 = getelementptr inbounds nuw [2 x i8], ptr %1, i16 %10
  %19 = load i16, ptr %18, !tbaa !2
  %20 = icmp slt i16 %17, %19
  %21 = select i1 %20, i16 %11, i16 %10
  %22 = add nsw i16 %9, 2
  %exitcond = icmp eq i16 %22, 0
  br i1 %exitcond, label %b6, label %b12

b14:
  %.sroa.phi = phi ptr [ %0, %b6 ], [ %3, %b14 ]
  %23 = phi i1 [ true, %b6 ], [ false, %b14 ]
  store i16 10, ptr %.sroa.phi, !tbaa !2
  br i1 %23, label %b14, label %b16

b16:
  %24 = getelementptr i8, ptr %5, i16 -4
  %25 = load i16, ptr %24
  %invariant.umin = tail call i16 @llvm.umin.i16(i16 %25, i16 2)
  %26 = icmp eq i16 %25, 0
  br i1 %26, label %44, label %27

27:
  br label %b23

b23:
  %28 = phi i16 [ %43, %b27 ], [ 0, %27 ]
  %29 = shl nuw nsw i16 %28, 2
  %30 = getelementptr inbounds nuw i8, ptr %5, i16 %29
  %31 = shl nuw nsw i16 %28, 1
  %32 = getelementptr i8, ptr %30, i16 2
  %33 = load i16, ptr %32
  %34 = getelementptr inbounds i8, ptr %0, i16 %31
  %35 = addrspacecast ptr %34 to ptr addrspace(5)
  %36 = load i16, ptr addrspace(5) %35
  %37 = icmp slt i16 %33, %36
  %38 = load ptr, ptr %30
  tail call cc 1005 addrspace(1) void @N$PS(ptr %38)
  br i1 %37, label %b26, label %b25

b25:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %36)
  br label %b27

b26:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6))
  %39 = getelementptr i8, ptr %5, i16 %29
  %40 = getelementptr i8, ptr %39, i16 2
  %41 = load i16, ptr %40
  %42 = sub i16 %36, %41
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %42)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str10, i16 6))
  br label %b27

b27:
  tail call cc 1005 addrspace(1) void @N$PN()
  %43 = add nuw nsw i16 %28, 1
  %exitcond1 = icmp eq i16 %43, %invariant.umin
  br i1 %exitcond1, label %44, label %b23

44:
  br label %b29

b29:
  %45 = phi i16 [ 696, %44 ], [ %48, %b29 ]
  %46 = phi i16 [ %47, %b29 ], [ 58, %44 ]
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %46)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %45)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str12, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  %47 = add nuw nsw i16 %46, 1
  %48 = add nuw nsw i16 %45, 12
  %exitcond2 = icmp eq i16 %47, 61
  br i1 %exitcond2, label %b33, label %b29

b32:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %5)
  ret i16 0

b33:
  %49 = getelementptr i8, ptr %5, i16 -4
  %50 = load i16, ptr %49
  %51 = icmp eq i16 %50, 0
  br i1 %51, label %b32, label %52

52:
  br label %b36

b36:
  %53 = phi ptr [ %5, %52 ], [ %57, %b36 ]
  %54 = phi i16 [ %50, %52 ], [ %56, %b36 ]
  %55 = load ptr, ptr %53
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %55)
  %56 = add i16 %54, -1
  %57 = getelementptr i8, ptr %53, i16 4
  %exitcond3 = icmp eq i16 %56, 0
  br i1 %exitcond3, label %b32, label %b36
}

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare i16 @llvm.umin.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
!10 = !{i16 0, i16 -32768}
!11 = !{!"branch_weights", i32 1, i32 1048575}
!12 = !{!"branch_weights", i32 1048575, i32 1}
