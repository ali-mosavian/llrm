target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [15 x i8] c"\08\00\08\00\08\00 is busy\00"
@$str2 = internal constant [12 x i8] c"\08\00\05\00\05\00open \00"
@$str3 = internal constant [13 x i8] c"\08\00\06\00\06\00close \00"
@$str4 = internal constant [12 x i8] c"\08\00\05\00\05\00link \00"
@$str5 = internal constant [8 x i8] c"\08\00\01\00\01\00-\00"
@$str6 = internal constant [12 x i8] c"\08\00\05\00\05\00 down\00"
@$str7 = internal constant [10 x i8] c"\08\00\03\00\03\00log\00"
@$str8 = internal constant [11 x i8] c"\08\00\04\00\04\00stop\00"
@$str9 = internal constant [12 x i8] c"\08\00\05\00\05\00 saw \00"
@$str10 = internal constant [15 x i8] c"\08\00\08\00\08\00visited \00"
@$str11 = internal constant [19 x i8] c"\08\00\0C\00\0C\00visit failed\00"
@$str12 = internal constant [8 x i8] c"\08\00\01\00\01\00a\00"
@$str13 = internal constant [8 x i8] c"\08\00\01\00\01\00b\00"
@$str14 = internal constant [11 x i8] c"\08\00\04\00\04\00 to \00"
@$str15 = internal constant [14 x i8] c"\08\00\07\00\07\00no link\00"
@$str16 = internal constant [9 x i8] c"\08\00\02\00\02\00--\00"
@$str17 = internal constant [8 x i8] c"\08\00\01\00\01\00c\00"
@$str18 = internal constant [8 x i8] c"\08\00\01\00\01\00d\00"
@$str19 = internal constant [13 x i8] c"\08\00\06\00\06\00linked\00"
@$str20 = internal constant [8 x i8] c"\08\00\01\00\01\00e\00"
@$str21 = internal constant [12 x i8] c"\08\00\05\00\05\00kept \00"
@$str22 = internal constant [13 x i8] c"\08\00\06\00\06\00closed\00"
@$str23 = internal constant [8 x i8] c"\08\00\01\00\01\00f\00"
@$str24 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str25 = internal constant [8 x i8] c"\08\00\01\00\01\00p\00"
@$str26 = internal constant [8 x i8] c"\08\00\01\00\01\00q\00"
@$str27 = internal constant [8 x i8] c"\08\00\01\00\01\00r\00"
@$str28 = internal constant [8 x i8] c"\08\00\01\00\01\00z\00"

define internal cc 1006 void @Channel.open(ptr addrspace(5) nocapture nofree writeonly initializes((0, 4)) "llrm.reads"="" "llrm.writes"="0:4" %0, i16 range(i16 1, 0) %1, i16 range(i16 1, 0) %2, ptr addrspace(1) noalias readonly nocapture %3, i8 range(i8 0, 2) %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %5 = alloca [8 x i8]
  store i16 %1, ptr %5, !tbaa !2
  %6 = getelementptr inbounds nuw i8, ptr %5, i16 2
  store i16 %2, ptr %6, !tbaa !2
  %7 = getelementptr inbounds nuw i8, ptr %5, i16 4
  store ptr addrspace(1) %3, ptr %7, !tbaa !2
  %8 = addrspacecast ptr %5 to ptr addrspace(1)
  %9 = icmp eq i8 %4, 0
  br i1 %9, label %b2, label %b4

common.ret:
  %sink = phi i16 [ 1, %b2 ], [ 0, %b4 ]
  store i16 %sink, ptr addrspace(5) %0
  ret void

b2:
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %8)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  %10 = getelementptr i8, ptr addrspace(5) %0, i16 3
  store i8 0, ptr addrspace(5) %10
  %11 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i8 0, ptr addrspace(5) %11
  br label %common.ret

b4:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %8)
  call cc 1005 addrspace(1) void @N$PN()
  %12 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %8)
  %13 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store ptr %12, ptr addrspace(5) %13
  br label %common.ret
}

define internal cc 1005 void @Link.drop(ptr %0, ptr %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %0)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %1)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  ret void
}

define internal cc 1006 void @connect(ptr addrspace(5) nocapture nofree writeonly initializes((0, 1), (2, 3)) "llrm.reads"="" "llrm.writes"="0:1,2:6" %0, ptr nocapture nofree readonly %1, ptr nocapture nofree readonly %2, i8 range(i8 0, 2) %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = addrspacecast ptr %1 to ptr addrspace(1)
  %5 = alloca [4 x i8]
  %6 = alloca [4 x i8]
  %7 = addrspacecast ptr %6 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @Channel.open(ptr addrspace(5) %7, i16 1, i16 1, ptr addrspace(1) %4, i8 1)
  %8 = load i8, ptr %6, !tbaa !2, !range !23
  %9 = icmp eq i8 %8, 0
  br i1 %9, label %b3, label %b2

common.ret:
  ret void

b2:
  %10 = getelementptr inbounds i8, ptr %6, i16 2
  %11 = load i8, ptr %10, !tbaa !2
  store i8 1, ptr addrspace(5) %0
  %12 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i8 %11, ptr addrspace(5) %12
  br label %common.ret

b3:
  %13 = addrspacecast ptr %2 to ptr addrspace(1)
  %14 = getelementptr inbounds i8, ptr %6, i16 2
  %15 = load ptr, ptr %14, !tbaa !2
  %16 = addrspacecast ptr %5 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @Channel.open(ptr addrspace(5) %16, i16 1, i16 1, ptr addrspace(1) %13, i8 %3)
  %17 = load i8, ptr %5, !tbaa !2, !range !23
  %18 = icmp eq i8 %17, 0
  br i1 %18, label %b5, label %b4

b4:
  %19 = getelementptr inbounds i8, ptr %5, i16 2
  %20 = load i8, ptr %19, !tbaa !2
  store i8 1, ptr addrspace(5) %0
  %21 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i8 %20, ptr addrspace(5) %21
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %15)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %15)
  ret void

b5:
  %22 = getelementptr inbounds i8, ptr %5, i16 2
  %23 = load ptr, ptr %22, !tbaa !2
  store i8 0, ptr addrspace(5) %0
  %24 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store ptr %15, ptr addrspace(5) %24
  %25 = getelementptr i8, ptr addrspace(5) %0, i16 4
  store ptr %23, ptr addrspace(5) %25
  br label %common.ret
}

define internal cc 1005 range(i32 0, -65535) i32 @visit(ptr addrspace(5) nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0, ptr %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %2 = addrspacecast ptr %1 to ptr addrspace(1)
  %3 = alloca [8 x i8]
  %4 = alloca [8 x i8]
  %5 = alloca [8 x i8]
  %6 = alloca [4 x i8]
  %7 = alloca [4 x i8]
  %8 = alloca [8 x i8]
  store i32 65537, ptr %8
  %9 = getelementptr inbounds nuw i8, ptr %8, i16 4
  store ptr addrspace(1) %2, ptr %9, !tbaa !2
  %10 = addrspacecast ptr %8 to ptr addrspace(1)
  %11 = addrspacecast ptr %7 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @Channel.open(ptr addrspace(5) %11, i16 3, i16 3, ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6) to ptr addrspace(1)), i8 1)
  %12 = load i8, ptr %7, !tbaa !2, !range !24
  %13 = icmp eq i8 %12, 0
  br i1 %13, label %b3, label %b2

common.ret:
  %common.op = phi i32 [ %17, %b2 ], [ %51, %b11 ], [ %insert.shift, %b7 ]
  ret i32 %common.op

b2:
  %14 = getelementptr inbounds i8, ptr %7, i16 2
  %15 = load i8, ptr %14, !tbaa !2
  %16 = zext i8 %15 to i32
  %insert.shift2 = shl nuw nsw i32 %16, 16
  %17 = or disjoint i32 %insert.shift2, 1
  br label %common.ret

b3:
  %18 = getelementptr inbounds i8, ptr %7, i16 2
  %19 = load ptr, ptr %18, !tbaa !2
  %20 = load ptr, ptr addrspace(5) %0
  %21 = getelementptr i8, ptr %20, i16 -4
  %22 = load i16, ptr %21
  %23 = icmp eq i16 %22, 0
  br i1 %23, label %b7, label %24

24:
  %25 = addrspacecast ptr %6 to ptr addrspace(5)
  %26 = addrspacecast ptr %5 to ptr addrspace(1)
  %27 = addrspacecast ptr %4 to ptr addrspace(1)
  %28 = addrspacecast ptr %3 to ptr addrspace(1)
  br label %b5

b5:
  %29 = phi ptr [ %38, %b6 ], [ %20, %24 ]
  %30 = phi i16 [ %37, %b6 ], [ %22, %24 ]
  %31 = phi i16 [ 0, %24 ], [ %36, %b6 ]
  %32 = load ptr, ptr %29
  %33 = getelementptr i8, ptr %32, i16 -4
  %34 = load i16, ptr %33
  %35 = icmp eq i16 %34, 0
  br i1 %35, label %b6, label %b10

b6:
  %36 = phi i16 [ %31, %b5 ], [ %62, %b21 ]
  %37 = add i16 %30, -1
  %38 = getelementptr i8, ptr %29, i16 2
  %exitcond = icmp eq i16 %37, 0
  br i1 %exitcond, label %b7, label %b5

b7:
  %39 = phi i16 [ %31, %b19 ], [ 0, %b3 ], [ %36, %b6 ]
  call cc 1005 addrspace(1) void @N$PS(ptr %19)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6))
  call cc 1005 addrspace(1) void @N$PU2(i16 %39)
  call cc 1005 addrspace(1) void @N$PN()
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  call cc 1005 addrspace(1) void @N$PS(ptr %19)
  call cc 1005 addrspace(1) void @N$PN()
  call cc 1005 addrspace(1) void @N$BDRP(ptr %19)
  %insert.ext3 = zext i16 %39 to i32
  %insert.shift = shl nuw i32 %insert.ext3, 16
  br label %common.ret

b10:
  %40 = addrspacecast ptr %32 to ptr addrspace(1)
  store i16 %34, ptr %5, !tbaa !2
  %41 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %34, ptr %41, !tbaa !2
  %42 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %40, ptr %42, !tbaa !2
  %43 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %26, ptr addrspace(1) %10)
  %44 = icmp ne i8 %43, 0
  %45 = zext i1 %44 to i8
  call cc 1006 addrspace(1) void @Channel.open(ptr addrspace(5) %25, i16 %34, i16 %34, ptr addrspace(1) %40, i8 %45)
  %46 = load i8, ptr %6, !tbaa !2, !range !24
  %47 = icmp eq i8 %46, 0
  br i1 %47, label %b12, label %b11

b11:
  %48 = getelementptr inbounds i8, ptr %6, i16 2
  %49 = load i8, ptr %48, !tbaa !2
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  call cc 1005 addrspace(1) void @N$PS(ptr %19)
  call cc 1005 addrspace(1) void @N$PN()
  call cc 1005 addrspace(1) void @N$BDRP(ptr %19)
  %50 = zext i8 %49 to i32
  %insert.shift1 = shl nuw nsw i32 %50, 16
  %51 = or disjoint i32 %insert.shift1, 1
  br label %common.ret

b12:
  %52 = getelementptr inbounds i8, ptr %6, i16 2
  %53 = load ptr, ptr %52, !tbaa !2
  %54 = getelementptr i8, ptr %53, i16 -4
  %55 = load i16, ptr %54
  %56 = addrspacecast ptr %53 to ptr addrspace(1)
  store i16 %55, ptr %4, !tbaa !2
  %57 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %55, ptr %57, !tbaa !2
  %58 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %56, ptr %58, !tbaa !2
  store i32 262148, ptr %3
  %59 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6) to ptr addrspace(1)), ptr %59, !tbaa !2
  %60 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %27, ptr addrspace(1) %28)
  %61 = icmp eq i8 %60, 0
  br i1 %61, label %b19, label %b21

b19:
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  call cc 1005 addrspace(1) void @N$PS(ptr nonnull %53)
  call cc 1005 addrspace(1) void @N$PN()
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %53)
  br label %b7

b21:
  %62 = add i16 %31, 1
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  call cc 1005 addrspace(1) void @N$PS(ptr nonnull %53)
  call cc 1005 addrspace(1) void @N$PN()
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %53)
  br label %b6
}

define internal cc 1005 void @show(ptr addrspace(5) nocapture nofree readonly "llrm.reads"="0:1,2:4" "llrm.writes"="" %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = load i8, ptr addrspace(5) %0, !range !25
  %2 = icmp eq i8 %1, 0
  br i1 %2, label %b4, label %b3

b2:
  tail call cc 1005 addrspace(1) void @N$PN()
  ret void

b3:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6))
  br label %b2

b4:
  %3 = getelementptr i8, ptr addrspace(5) %0, i16 2
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str10, i16 6))
  %4 = load i16, ptr addrspace(5) %3
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %4)
  br label %b2
}

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [4 x i8], align 2
  %1 = alloca ptr
  %2 = alloca [4 x i8], align 2
  %3 = alloca ptr
  %4 = alloca [6 x i8]
  %5 = alloca [6 x i8]
  %6 = addrspacecast ptr %5 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @connect(ptr addrspace(5) %6, ptr getelementptr inbounds nuw (i8, ptr @$str12, i16 6), ptr getelementptr inbounds nuw (i8, ptr @$str13, i16 6), i8 1)
  %7 = load i8, ptr %5, !tbaa !2, !range !26
  %8 = icmp eq i8 %7, 0
  br i1 %8, label %b4, label %b3

b2:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str16, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  %9 = addrspacecast ptr %4 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @connect(ptr addrspace(5) %9, ptr getelementptr inbounds nuw (i8, ptr @$str17, i16 6), ptr getelementptr inbounds nuw (i8, ptr @$str18, i16 6), i8 0)
  %10 = load i8, ptr %4, !tbaa !2, !range !26
  %11 = icmp eq i8 %10, 0
  br i1 %11, label %b12, label %b33

b3:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str15, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b4:
  %12 = getelementptr inbounds nuw i8, ptr %5, i16 2
  %13 = load i16, ptr %12, align 1
  %14 = getelementptr inbounds nuw i8, ptr %5, i16 4
  %15 = load i16, ptr %14, align 1
  %16 = inttoptr i16 %13 to ptr
  tail call cc 1005 addrspace(1) void @N$PS(ptr %16)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str14, i16 6))
  %17 = inttoptr i16 %15 to ptr
  tail call cc 1005 addrspace(1) void @N$PS(ptr %17)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @Link.drop(ptr %16, ptr %17)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %17)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %17)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %16)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %16)
  br label %b2

b12:
  %18 = getelementptr inbounds nuw i8, ptr %4, i16 2
  %19 = addrspacecast ptr %18 to ptr addrspace(5)
  %20 = load ptr, ptr addrspace(5) %19
  %21 = getelementptr inbounds nuw i8, ptr addrspace(5) %19, i16 2
  %22 = load ptr, ptr addrspace(5) %21
  tail call cc 1005 addrspace(1) void @Link.drop(ptr %20, ptr %22)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %22)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %22)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr %20)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %20)
  br label %b33

b33:
  %sink = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str19, i16 6), %b12 ], [ getelementptr inbounds nuw (i8, ptr @$str15, i16 6), %b2 ]
  tail call cc 1005 addrspace(1) void @N$PS(ptr nonnull %sink)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str16, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call void @llvm.experimental.noalias.scope.decl(metadata !33)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str21, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str20, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str20, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr getelementptr inbounds nuw (i8, ptr @$str20, i16 6))
  tail call void @llvm.experimental.noalias.scope.decl(metadata !29)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6)), !noalias !30
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str23, i16 6)), !noalias !30
  tail call cc 1005 addrspace(1) void @N$PN(), !noalias !30
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr getelementptr inbounds nuw (i8, ptr @$str23, i16 6)), !noalias !30
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str22, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str16, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  %23 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str24, i16 6), i16 5, i16 2)
  store ptr getelementptr inbounds nuw (i8, ptr @$str25, i16 6), ptr %23
  %24 = getelementptr inbounds nuw i8, ptr %23, i16 2
  store ptr getelementptr inbounds nuw (i8, ptr @$str24, i16 6), ptr %24
  %25 = getelementptr inbounds nuw i8, ptr %23, i16 4
  store ptr getelementptr inbounds nuw (i8, ptr @$str26, i16 6), ptr %25
  %26 = getelementptr inbounds nuw i8, ptr %23, i16 6
  store ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6), ptr %26
  %27 = getelementptr inbounds nuw i8, ptr %23, i16 8
  store ptr getelementptr inbounds nuw (i8, ptr @$str27, i16 6), ptr %27
  store ptr %23, ptr %3, !tbaa !2
  %28 = addrspacecast ptr %3 to ptr addrspace(5)
  %29 = call cc 1005 addrspace(1) i32 @visit(ptr addrspace(5) %28, ptr getelementptr inbounds nuw (i8, ptr @$str28, i16 6))
  store i32 %29, ptr %2, align 2
  %30 = addrspacecast ptr %2 to ptr addrspace(5)
  call cc 1005 addrspace(1) void @show(ptr addrspace(5) %30)
  %31 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str24, i16 6), i16 3, i16 2)
  store ptr getelementptr inbounds nuw (i8, ptr @$str25, i16 6), ptr %31
  %32 = getelementptr inbounds nuw i8, ptr %31, i16 2
  store ptr getelementptr inbounds nuw (i8, ptr @$str26, i16 6), ptr %32
  %33 = getelementptr inbounds nuw i8, ptr %31, i16 4
  store ptr getelementptr inbounds nuw (i8, ptr @$str27, i16 6), ptr %33
  store ptr %31, ptr %1, !tbaa !2
  %34 = addrspacecast ptr %1 to ptr addrspace(5)
  %35 = call cc 1005 addrspace(1) i32 @visit(ptr addrspace(5) %34, ptr getelementptr inbounds nuw (i8, ptr @$str26, i16 6))
  store i32 %35, ptr %0, align 2
  %36 = addrspacecast ptr %0 to ptr addrspace(5)
  call cc 1005 addrspace(1) void @show(ptr addrspace(5) %36)
  %37 = getelementptr i8, ptr %31, i16 -4
  %38 = load i16, ptr %37
  %39 = icmp eq i16 %38, 0
  br i1 %39, label %b38, label %40

40:
  br label %b36

b36:
  %41 = phi ptr [ %31, %40 ], [ %45, %b36 ]
  %42 = phi i16 [ %38, %40 ], [ %44, %b36 ]
  %43 = load ptr, ptr %41
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %43)
  %44 = add i16 %42, -1
  %45 = getelementptr i8, ptr %41, i16 2
  %exitcond = icmp eq i16 %44, 0
  br i1 %exitcond, label %b38, label %b36

b37:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %23)
  ret i16 0

b38:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %31)
  %46 = getelementptr i8, ptr %23, i16 -4
  %47 = load i16, ptr %46
  %48 = icmp eq i16 %47, 0
  br i1 %48, label %b37, label %49

49:
  br label %b41

b41:
  %50 = phi ptr [ %23, %49 ], [ %54, %b41 ]
  %51 = phi i16 [ %47, %49 ], [ %53, %b41 ]
  %52 = load ptr, ptr %50
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %52)
  %53 = add i16 %51, -1
  %54 = getelementptr i8, ptr %50, i16 2
  %exitcond1 = icmp eq i16 %53, 0
  br i1 %exitcond1, label %b37, label %b41
}

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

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
!21 = !{!"branch_weights", i32 1, i32 1048575}
!22 = !{!"branch_weights", i32 1048575, i32 1}
!23 = !{i8 0, i8 2}
!24 = !{i8 0, i8 2}
!25 = !{i8 0, i8 2}
!26 = !{i8 0, i8 2}
!27 = distinct !{!27, !"inlined"}
!28 = distinct !{!28, !27, !"inlined: argument 0"}
!29 = !{!28}
!30 = !{!28}
!31 = distinct !{!31, !"inlined"}
!32 = distinct !{!32, !31, !"inlined: argument 0"}
!33 = !{!32}
!34 = !{!32}
