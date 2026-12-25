target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [9 x i8] c"\08\00\02\00\02\00: \00"
@$str2 = internal constant [12 x i8] c"\08\00\05\00\05\00hello\00"
@$str3 = internal constant [14 x i8] c"\08\00\07\00\07\00, world\00"
@$str4 = internal constant [8 x i8] c"\08\00\01\00\01\00!\00"
@$str5 = internal constant [10 x i8] c"\08\00\03\00\03\00ada\00"
@$str6 = internal constant [8 x i8] c"\08\00\01\00\01\00[\00"
@$str7 = internal constant [13 x i8] c"\08\00\06\00\06\00] has \00"
@$str8 = internal constant [13 x i8] c"\08\00\06\00\06\00 chars\00"
@$str9 = internal constant [10 x i8] c"\08\00\03\00\03\00bob\00"
@$str10 = internal constant [22 x i8] c"\08\00\0F\00\0F\00ada sorts first\00"
@$str11 = internal constant [12 x i8] c"\08\00\05\00\05\00reset\00"

define internal cc 1005 ptr @label(ptr %0, i16 range(i16 1, 43) %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @N$PBEG()
  tail call cc 1005 addrspace(1) void @N$PS(ptr %0)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %1)
  %2 = tail call cc 1005 addrspace(1) ptr @N$PEND()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %0)
  ret ptr %2
}

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [8 x i8]
  %1 = alloca [8 x i8]
  %2 = tail call cc 1005 addrspace(1) ptr @N$TCAT(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6), ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  %3 = tail call cc 1005 addrspace(1) ptr @N$TAPP(ptr %2, ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %3)
  tail call cc 1005 addrspace(1) void @N$PN()
  %4 = tail call cc 1005 addrspace(1) ptr @N$BCLN(ptr %3, i16 1)
  %5 = getelementptr i8, ptr %4, i16 -4
  %6 = load i16, ptr %5
  %7 = icmp eq i16 %6, 0
  br i1 %7, label %31, label %8

8:
  br label %10

9:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

10:
  %11 = phi ptr [ %23, %22 ], [ %4, %8 ]
  %12 = phi i16 [ %24, %22 ], [ 0, %8 ]
  %13 = getelementptr i8, ptr %11, i16 %12
  %14 = load i8, ptr %13
  %15 = add i8 %14, -97
  %16 = icmp ult i8 %15, 26
  br i1 %16, label %17, label %22

17:
  %18 = tail call cc 1005 addrspace(1) ptr @N$BRES(ptr nonnull %11, i16 0, i16 1)
  %19 = getelementptr i8, ptr %18, i16 -4
  %20 = load i16, ptr %19
  %21 = icmp ult i16 %12, %20
  br i1 %21, label %28, label %9, !prof !11

22:
  %23 = phi ptr [ %18, %28 ], [ %11, %10 ]
  %24 = add nuw i16 %12, 1
  %25 = getelementptr i8, ptr %23, i16 -4
  %26 = load i16, ptr %25
  %27 = icmp ult i16 %24, %26
  br i1 %27, label %10, label %31

28:
  %29 = getelementptr i8, ptr %18, i16 %12
  %30 = add nsw i8 %14, -32
  store i8 %30, ptr %29
  br label %22

31:
  %32 = phi ptr [ %4, %b1 ], [ %23, %22 ]
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  tail call cc 1005 addrspace(1) void @N$PS(ptr nonnull %32)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  %33 = tail call cc 1005 addrspace(1) ptr @label(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6), i16 42)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %33)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  %34 = getelementptr i8, ptr %33, i16 -4
  %35 = load i16, ptr %34
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %35)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  %36 = tail call cc 1005 addrspace(1) ptr @label(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6), i16 1)
  %37 = load i16, ptr %34
  %38 = addrspacecast ptr %33 to ptr addrspace(1)
  store i16 %37, ptr %1, !tbaa !2
  %39 = getelementptr inbounds nuw i8, ptr %1, i16 2
  store i16 %37, ptr %39, !tbaa !2
  %40 = getelementptr inbounds nuw i8, ptr %1, i16 4
  store ptr addrspace(1) %38, ptr %40, !tbaa !2
  %41 = addrspacecast ptr %1 to ptr addrspace(1)
  %42 = getelementptr i8, ptr %36, i16 -4
  %43 = load i16, ptr %42
  %44 = addrspacecast ptr %36 to ptr addrspace(1)
  store i16 %43, ptr %0, !tbaa !2
  %45 = getelementptr inbounds nuw i8, ptr %0, i16 2
  store i16 %43, ptr %45, !tbaa !2
  %46 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store ptr addrspace(1) %44, ptr %46, !tbaa !2
  %47 = addrspacecast ptr %0 to ptr addrspace(1)
  %48 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %41, ptr addrspace(1) %47)
  %49 = icmp slt i8 %48, 0
  call cc 1005 addrspace(1) void @N$BDRP(ptr %36)
  br i1 %49, label %b2, label %b4

b2:
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str10, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  br label %b4

b4:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %3)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %33)
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %32)
  call cc 1005 addrspace(1) void @N$BDRP(ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6))
  ret i16 0
}

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BRES(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$PBEG() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$PEND() addrspace(1)

declare cc 1005 ptr @N$TCAT(ptr, ptr) addrspace(1)

declare cc 1005 ptr @N$TAPP(ptr, ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BCLN(ptr, i16) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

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
