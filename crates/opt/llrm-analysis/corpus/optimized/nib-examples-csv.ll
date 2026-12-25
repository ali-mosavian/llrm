target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [20 x i8] c"\08\00\0D\00\0D\00Ada, pilot, 7\00"
@$str3 = internal constant [26 x i8] c"\08\00\13\00\13\00Grace,  admiral , 9\00"
@$str4 = internal constant [19 x i8] c"\08\00\0C\00\0C\00Linus ,  , 3\00"
@$str5 = internal constant [18 x i8] c"\08\00\0B\00\0B\00| (no role)\00"
@$str6 = internal constant [9 x i8] c"\08\00\02\00\02\00| \00"
@$str7 = internal constant [17 x i8] c"\08\00\0A\00\0A\00 at level \00"
@$str8 = internal constant [12 x i8] c"\08\00\05\00\05\00Grace\00"
@$str9 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"

define internal cc 1006 void @trimmed(ptr addrspace(5) nocapture nofree writeonly "llrm.reads"="" "llrm.writes"="0:8" %0, i16 %1, ptr addrspace(1) noalias readonly %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(argmem: readwrite, inaccessiblemem: readwrite) llrm-end-biased {
b1:
  %3 = icmp eq i16 %1, 0
  br i1 %3, label %b4, label %4

4:
  br label %b7

b3:
  %5 = add nuw i16 %10, 1
  %exitcond = icmp eq i16 %5, %1
  br i1 %exitcond, label %b4, label %b7

b4:
  %6 = phi i16 [ 0, %b1 ], [ %10, %b7 ], [ %1, %b3 ]
  %7 = tail call i16 @llvm.umin.i16(i16 %6, i16 %1)
  %8 = icmp ugt i16 %1, %6
  br i1 %8, label %9, label %b10

9:
  br label %b11

b6:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b7:
  %10 = phi i16 [ %5, %b3 ], [ 0, %4 ]
  %11 = getelementptr inbounds i8, ptr addrspace(1) %2, i16 %10
  %12 = load i8, ptr addrspace(1) %11
  %13 = icmp eq i8 %12, 32
  br i1 %13, label %b3, label %b4

b8:
  %14 = icmp ugt i16 %18, %6
  br i1 %14, label %b11, label %b10

b10:
  %15 = phi i16 [ %7, %b4 ], [ %17, %b12 ], [ %7, %b8 ]
  %16 = icmp ult i16 %15, %6
  br i1 %16, label %b6, label %b14, !prof !19

b11:
  %17 = phi i16 [ %18, %b8 ], [ %1, %9 ]
  %18 = add i16 %17, -1
  %19 = icmp ult i16 %18, %1
  br i1 %19, label %b12, label %b6, !prof !11

b12:
  %20 = getelementptr i8, ptr addrspace(1) %2, i16 %17
  %21 = getelementptr i8, ptr addrspace(1) %20, i16 -1
  %22 = load i8, ptr addrspace(1) %21
  %23 = icmp eq i8 %22, 32
  br i1 %23, label %b8, label %b10

b14:
  %24 = getelementptr inbounds i8, ptr addrspace(1) %2, i16 %6
  %25 = sub nuw i16 %15, %6
  store i16 %25, ptr addrspace(5) %0
  %26 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i16 %25, ptr addrspace(5) %26
  %27 = getelementptr i8, ptr addrspace(5) %0, i16 4
  store ptr addrspace(1) %24, ptr addrspace(5) %27
  ret void
}

define internal cc 1006 void @field(ptr addrspace(5) nocapture nofree writeonly "llrm.reads"="" "llrm.writes"="0:8" %0, i16 %1, ptr addrspace(1) noalias readonly %2, i16 range(i16 0, 3) %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(argmem: readwrite, inaccessiblemem: readwrite) {
b1:
  %4 = alloca [8 x i8]
  %5 = alloca [8 x i8]
  %6 = icmp eq i16 %1, 0
  br i1 %6, label %b5.thread, label %7

7:
  br label %b10

b5:
  %8 = icmp eq i16 %12, %3
  br i1 %8, label %b16, label %b21

b5.thread:
  %9 = icmp eq i16 %3, 0
  br i1 %9, label %b20, label %b21

b6:
  %10 = icmp eq i16 %16, %3
  br i1 %10, label %b11, label %b13

b8:
  %11 = phi i16 [ %21, %20 ], [ %24, %b13 ]
  %12 = phi i16 [ %23, %b13 ], [ %16, %20 ]
  %13 = phi i16 [ %24, %b13 ], [ %15, %20 ]
  %exitcond = icmp eq i16 %11, %1
  br i1 %exitcond, label %b5, label %b10

b9:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b10:
  %14 = phi i16 [ %11, %b8 ], [ 0, %7 ]
  %15 = phi i16 [ %13, %b8 ], [ 0, %7 ]
  %16 = phi i16 [ %12, %b8 ], [ 0, %7 ]
  %17 = getelementptr inbounds i8, ptr addrspace(1) %2, i16 %14
  %18 = load i8, ptr addrspace(1) %17
  %19 = icmp eq i8 %18, 44
  br i1 %19, label %b6, label %20

20:
  %21 = add nuw i16 %14, 1
  br label %b8

b11:
  %22 = icmp ult i16 %14, %15
  br i1 %22, label %b9, label %b15, !prof !20

b13:
  %23 = add i16 %16, 1
  %24 = add nuw i16 %14, 1
  br label %b8

common.ret:
  %sink = phi ptr addrspace(1) [ %2, %b21 ], [ %45, %b20 ], [ %34, %b15 ]
  %25 = getelementptr i8, ptr addrspace(5) %0, i16 4
  store ptr addrspace(1) %sink, ptr addrspace(5) %25
  ret void

b15:
  %26 = addrspacecast ptr %5 to ptr addrspace(5)
  %27 = getelementptr inbounds i8, ptr addrspace(1) %2, i16 %15
  %28 = sub nuw i16 %14, %15
  call cc 1006 addrspace(1) void @trimmed(ptr addrspace(5) %26, i16 %28, ptr addrspace(1) %27)
  %29 = load i16, ptr addrspace(5) %26, !tbaa !2
  store i16 %29, ptr addrspace(5) %0
  %30 = getelementptr inbounds nuw i8, ptr addrspace(5) %26, i16 2
  %31 = load i16, ptr addrspace(5) %30, !tbaa !2
  %32 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i16 %31, ptr addrspace(5) %32
  %33 = getelementptr inbounds nuw i8, ptr addrspace(5) %26, i16 4
  %34 = load ptr addrspace(1), ptr addrspace(5) %33, !tbaa !2
  br label %common.ret

b16:
  %35 = icmp ugt i16 %13, %1
  br i1 %35, label %b9, label %b20, !prof !18

b20:
  %36 = phi i16 [ %13, %b16 ], [ 0, %b5.thread ]
  %37 = addrspacecast ptr %4 to ptr addrspace(5)
  %38 = getelementptr inbounds i8, ptr addrspace(1) %2, i16 %36
  %39 = sub nuw i16 %1, %36
  call cc 1006 addrspace(1) void @trimmed(ptr addrspace(5) %37, i16 %39, ptr addrspace(1) %38)
  %40 = load i16, ptr addrspace(5) %37, !tbaa !2
  store i16 %40, ptr addrspace(5) %0
  %41 = getelementptr inbounds nuw i8, ptr addrspace(5) %37, i16 2
  %42 = load i16, ptr addrspace(5) %41, !tbaa !2
  %43 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i16 %42, ptr addrspace(5) %43
  %44 = getelementptr inbounds nuw i8, ptr addrspace(5) %37, i16 4
  %45 = load ptr addrspace(1), ptr addrspace(5) %44, !tbaa !2
  br label %common.ret

b21:
  store i16 0, ptr addrspace(5) %0
  %46 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i16 0, ptr addrspace(5) %46
  br label %common.ret
}

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca [8 x i8]
  %2 = alloca [8 x i8]
  %3 = alloca [8 x i8]
  %4 = alloca [8 x i8]
  %5 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 3, i16 2)
  store ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6), ptr %5
  %6 = getelementptr inbounds nuw i8, ptr %5, i16 2
  store ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6), ptr %6
  %7 = getelementptr inbounds nuw i8, ptr %5, i16 4
  store ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6), ptr %7
  %8 = getelementptr i8, ptr %5, i16 -4
  %9 = load i16, ptr %8
  %10 = icmp eq i16 %9, 0
  br i1 %10, label %b9, label %11

11:
  %12 = addrspacecast ptr %4 to ptr addrspace(5)
  %13 = addrspacecast ptr %4 to ptr addrspace(1)
  %14 = addrspacecast ptr %3 to ptr addrspace(5)
  %15 = addrspacecast ptr %3 to ptr addrspace(1)
  %16 = addrspacecast ptr %2 to ptr addrspace(5)
  %17 = addrspacecast ptr %2 to ptr addrspace(1)
  br label %b3

b3:
  %18 = phi i16 [ 0, %11 ], [ %33, %b8 ]
  %19 = shl i16 %18, 1
  %20 = getelementptr inbounds i8, ptr %5, i16 %19
  %21 = load ptr, ptr %20
  %22 = getelementptr i8, ptr %21, i16 -4
  %23 = load i16, ptr %22
  %24 = addrspacecast ptr %21 to ptr addrspace(1)
  call cc 1006 addrspace(1) void @field(ptr addrspace(5) %12, i16 %23, ptr addrspace(1) %24, i16 0)
  %25 = load i16, ptr %22
  call cc 1006 addrspace(1) void @field(ptr addrspace(5) %14, i16 %25, ptr addrspace(1) %24, i16 1)
  %26 = load i16, ptr addrspace(5) %14
  %27 = icmp eq i16 %26, 0
  br i1 %27, label %b6, label %b7

b5:
  %28 = getelementptr i8, ptr %5, i16 -4
  %29 = load i16, ptr %28
  %30 = icmp ugt i16 %29, 1
  br i1 %30, label %b12, label %b9, !prof !11

b6:
  call cc 1005 addrspace(1) void @N$PFLD(i8 zeroext 6, i8 zeroext 10, i8 zeroext 32, i8 zeroext 1)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %13)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  br label %b8

b7:
  %31 = getelementptr i8, ptr %21, i16 -4
  %32 = load i16, ptr %31
  call cc 1006 addrspace(1) void @field(ptr addrspace(5) %16, i16 %32, ptr addrspace(1) %24, i16 2)
  call cc 1005 addrspace(1) void @N$PFLD(i8 zeroext 6, i8 zeroext 10, i8 zeroext 32, i8 zeroext 1)
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %13)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %15)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %17)
  br label %b8

b8:
  call cc 1005 addrspace(1) void @N$PN()
  %33 = add nuw i16 %18, 1
  %exitcond = icmp eq i16 %33, %9
  br i1 %exitcond, label %b5, label %b3

b9:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b11:
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %5)
  ret i16 0

b12:
  %34 = addrspacecast ptr %1 to ptr addrspace(5)
  %35 = addrspacecast ptr %1 to ptr addrspace(1)
  %36 = getelementptr inbounds i8, ptr %5, i16 2
  %37 = load ptr, ptr %36
  %38 = getelementptr i8, ptr %37, i16 -4
  %39 = load i16, ptr %38
  %40 = addrspacecast ptr %37 to ptr addrspace(1)
  call cc 1006 addrspace(1) void @field(ptr addrspace(5) %34, i16 %39, ptr addrspace(1) %40, i16 0)
  store i32 327685, ptr %0
  %41 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6) to ptr addrspace(1)), ptr %41, !tbaa !2
  %42 = addrspacecast ptr %0 to ptr addrspace(1)
  %43 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %35, ptr addrspace(1) %42)
  %44 = icmp eq i8 %43, 0
  %45 = zext i1 %44 to i8
  %46 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %35)
  call cc 1005 addrspace(1) void @N$PB(i8 %45)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6))
  call cc 1005 addrspace(1) void @N$PS(ptr %46)
  call cc 1005 addrspace(1) void @N$PN()
  call cc 1005 addrspace(1) void @N$BDRP(ptr %46)
  %47 = getelementptr i8, ptr %5, i16 -4
  %48 = load i16, ptr %47
  %49 = icmp eq i16 %48, 0
  br i1 %49, label %b11, label %50

50:
  br label %b15

b15:
  %51 = phi ptr [ %5, %50 ], [ %55, %b15 ]
  %52 = phi i16 [ %48, %50 ], [ %54, %b15 ]
  %53 = load ptr, ptr %51
  call cc 1005 addrspace(1) void @N$BDRP(ptr %53)
  %54 = add i16 %52, -1
  %55 = getelementptr i8, ptr %51, i16 2
  %exitcond1 = icmp eq i16 %54, 0
  br i1 %exitcond1, label %b11, label %b15
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$PFLD(i8, i8, i8, i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PB(i8) addrspace(1) memory(inaccessiblemem: readwrite)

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
!9 = !{i8 0, i8 2}
!10 = !{!"branch_weights", i32 1, i32 1048575}
!11 = !{!"branch_weights", i32 1048575, i32 1}
!12 = !{!"branch_weights", i32 -8192, i32 8191}
!13 = !{!"branch_weights", i32 -8192, i32 8191}
!14 = !{!"branch_weights", i32 -8192, i32 8191}
!15 = !{!"branch_weights", i32 -8192, i32 8191}
!16 = !{!"branch_weights", i32 -8192, i32 8191}
!17 = !{!"branch_weights", i32 -8192, i32 8191}
!18 = !{!"branch_weights", i32 8191, i32 -8192}
!19 = !{!"branch_weights", i32 8191, i32 -8192}
!20 = !{!"branch_weights", i32 8191, i32 -8192}
