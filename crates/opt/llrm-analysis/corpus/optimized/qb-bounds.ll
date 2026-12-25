target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"G%" = internal global [46 x i8] zeroinitializer
@"E%" = internal global [46 x i8] zeroinitializer
@$arguments$5 = internal global [4 x i8] zeroinitializer
@$string5 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string5, i16 4), [8 x i8] c"resumed\00" }>
@$string6 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string6, i16 4), [6 x i8] c"again\00" }>
@$string7 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string7, i16 4), [6 x i8] c"error\00" }>
@$string8 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string8, i16 4), [6 x i8] c"grown\00" }>
@$string9 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string9, i16 4), [6 x i8] c"shared" }>
@$string10 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string10, i16 4), [6 x i8] c"local\00" }>
@$string11 = internal constant <{ [2 x i8], ptr, [12 x i8] }> <{ [2 x i8] c"\0B\00", ptr getelementptr (i8, ptr @$string11, i16 4), [12 x i8] c"after print\00" }>
@$string12 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string12, i16 4), [4 x i8] c"loop" }>
@$string13 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string13, i16 4), [6 x i8] c"maybe\00" }>
@$string14 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string14, i16 4), [4 x i8] c"dim\00" }>
@$string15 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string15, i16 4), [6 x i8] c"param\00" }>
@$string16 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string16, i16 4), [4 x i8] c"pdim" }>
@$string17 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string17, i16 4), [6 x i8] c"before" }>
@$string18 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string18, i16 4), [6 x i8] c"after\00" }>
@$string19 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string19, i16 4), [2 x i8] c"s\00" }>

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" noreturn personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %0 = alloca i16
  %1 = alloca i16
  %2 = alloca i16
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %0)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %1)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %2)
  store i16 0, ptr %0
  store i16 0, ptr %1
  store i16 0, ptr %2
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 1, i16 2, i16 2, i16 257, ptr @"G%")
          to label %14 unwind label %landing

b3:
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  store i32 589830, ptr @$arguments$5
  store i16 1, ptr %site
  invoke cc 1000 addrspace(1) void @LOCALS(ptr @$arguments$5, ptr getelementptr inbounds nuw (i8, ptr @$arguments$5, i16 2))
          to label %b5 unwind label %landing

b5:
  store i16 2, ptr %site
  invoke cc 1000 addrspace(1) void @HANDED()
          to label %b6 unwind label %landing

b6:
  store i16 3, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 0, i16 5, i16 2, i16 257, ptr @"G%")
          to label %15 unwind label %landing

b7:
  store i16 4, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5)
          to label %16 unwind label %landing

b8:
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string5)
          to label %b9 unwind label %landing

b9:
  %3 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 16), align 16, !tbaa !2
  %4 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 14), !tbaa !2
  %5 = add i16 %3, -1
  %6 = add i16 %5, %4
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %6)
          to label %b12 unwind label %landing

b12:
  store i16 6, ptr %site
  invoke cc 1000 addrspace(1) void @RAISES()
          to label %b13 unwind label %landing

b13:
  store i16 7, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 0, i16 4, i16 2, i16 257, ptr @"E%")
          to label %17 unwind label %landing

b14:
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$ERAS(ptr @"E%")
          to label %b15 unwind label %landing

b15:
  store i16 9, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 -3, i16 3, i16 2, i16 257, ptr @"E%")
          to label %18 unwind label %landing

b16:
  store i16 10, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string6)
          to label %19 unwind label %landing

b20:
  %7 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"E%", i16 16), align 16, !tbaa !2
  %8 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"E%", i16 14), !tbaa !2
  %9 = add i16 %7, -1
  %10 = add i16 %9, %8
  store i16 10, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %10)
          to label %b23 unwind label %landing

b23:
  call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %11 = extractvalue { ptr, i32 } %landed, 1
  %12 = trunc i32 %11 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %12)
  %13 = load i16, ptr %site
  switch i16 %13, label %21 [
    i16 0, label %b3
    i16 1, label %b5
    i16 2, label %b6
    i16 3, label %b7
    i16 4, label %b8
    i16 5, label %b12
    i16 6, label %b13
    i16 7, label %b14
    i16 8, label %b15
    i16 9, label %b16
    i16 10, label %b23
  ]

14:
  store i16 2, ptr %2, !tbaa !2
  br label %b3

15:
  store i16 5, ptr %2, !tbaa !2
  br label %b7

16:
  unreachable

17:
  store i16 0, ptr %1, !tbaa !2
  store i16 4, ptr %0, !tbaa !2
  br label %b14

18:
  store i16 -3, ptr %1, !tbaa !2
  store i16 3, ptr %0, !tbaa !2
  br label %b16

19:
  %20 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"E%", i16 16), align 16, !tbaa !2
  store i16 10, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %20)
          to label %b20 unwind label %landing

21:
  unreachable
}

define cc 1000 void @HANDED() addrspace(1) noinline runtimeframe "llrm-fp-eval"="x87-extended" personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %0 = alloca i16
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca [46 x i8]
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %0)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %1)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %2)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %3)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %4)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %5)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %6)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %7)
  store i16 0, ptr %0
  store i16 0, ptr %1
  store i16 0, ptr %2
  store i16 0, ptr %3
  store i16 0, ptr %4
  store i16 0, ptr %5
  store i16 0, ptr %6
  call void @llvm.memset.p0.i16(ptr nonnull %7, i8 0, i16 46, i1 false)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  store i16 0, ptr %6, !tbaa !2
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 5, i16 7, i16 0, i16 2, i16 2, i16 258, ptr nonnull %7)
          to label %36 unwind label %landing

b2:
  store i16 1, ptr %site
  invoke cc 1000 addrspace(1) void @PARAM(ptr %7)
          to label %37 unwind label %landing

b3:
  store i16 2, ptr %site
  invoke cc 1000 addrspace(1) void @GROW(ptr %7)
          to label %38 unwind label %landing

b4:
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string8)
          to label %39 unwind label %landing

b5:
  %storemerge = phi i16 [ %10, %b7 ], [ %8, %b6 ]
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %storemerge)
          to label %42 unwind label %landing

b6:
  %8 = load i16, ptr %5, !tbaa !2
  br label %b5

b7:
  %9 = getelementptr inbounds nuw i8, ptr %7, i16 20
  %10 = load i16, ptr %9, !tbaa !2
  br label %b5

b8:
  %storemerge1 = phi i16 [ %17, %b10 ], [ %11, %b9 ]
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %storemerge1)
          to label %45 unwind label %landing

b9:
  %11 = load i16, ptr %4, !tbaa !2
  br label %b8

b10:
  %12 = getelementptr inbounds nuw i8, ptr %7, i16 20
  %13 = load i16, ptr %12, !tbaa !2
  %14 = getelementptr inbounds nuw i8, ptr %7, i16 18
  %15 = load i16, ptr %14, !tbaa !2
  %16 = add i16 %13, -1
  %17 = add i16 %16, %15
  br label %b8

b11:
  %storemerge2 = phi i16 [ %20, %b13 ], [ %18, %b12 ]
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %storemerge2)
          to label %48 unwind label %landing

b12:
  %18 = load i16, ptr %3, !tbaa !2
  br label %b11

b13:
  %19 = getelementptr inbounds nuw i8, ptr %7, i16 16
  %20 = load i16, ptr %19, !tbaa !2
  br label %b11

b14:
  %storemerge3 = phi i16 [ %27, %b16 ], [ %21, %b15 ]
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %storemerge3)
          to label %b17 unwind label %landing

b15:
  %21 = load i16, ptr %2, !tbaa !2
  br label %b14

b16:
  %22 = getelementptr inbounds nuw i8, ptr %7, i16 16
  %23 = load i16, ptr %22, !tbaa !2
  %24 = getelementptr inbounds nuw i8, ptr %7, i16 14
  %25 = load i16, ptr %24, !tbaa !2
  %26 = add i16 %23, -1
  %27 = add i16 %26, %25
  br label %b14

b17:
  store i16 0, ptr %1, !tbaa !2
  store i16 4, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 1, i16 3, i16 2, i16 257, ptr @"G%")
          to label %51 unwind label %landing

b18:
  store i16 5, ptr %site
  invoke cc 1000 addrspace(1) void @SHARED2()
          to label %52 unwind label %landing

b19:
  store i16 6, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string9)
          to label %53 unwind label %landing

b20:
  %storemerge4 = phi i16 [ %32, %b22 ], [ %28, %b21 ]
  store i16 6, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %storemerge4)
          to label %b23 unwind label %landing

b21:
  %28 = load i16, ptr %0, !tbaa !2
  br label %b20

b22:
  %29 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 16), align 16, !tbaa !2
  %30 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 14), !tbaa !2
  %31 = add i16 %29, -1
  %32 = add i16 %31, %30
  br label %b20

b23:
  store i16 7, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %7)
          to label %56 unwind label %landing

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %33 = extractvalue { ptr, i32 } %landed, 1
  %34 = trunc i32 %33 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %34)
  %35 = load i16, ptr %site
  switch i16 %35, label %57 [
    i16 0, label %b2
    i16 1, label %b3
    i16 2, label %b4
    i16 3, label %b17
    i16 4, label %b18
    i16 5, label %b19
    i16 6, label %b23
    i16 7, label %b23
  ]

36:
  store i16 5, ptr %5, !tbaa !2
  store i16 7, ptr %4, !tbaa !2
  store i16 0, ptr %3, !tbaa !2
  store i16 2, ptr %2, !tbaa !2
  store i16 2, ptr %6, !tbaa !2
  br label %b2

37:
  store i16 0, ptr %1, !tbaa !2
  store i16 0, ptr %6, !tbaa !2
  br label %b3

38:
  store i16 0, ptr %1, !tbaa !2
  store i16 0, ptr %6, !tbaa !2
  br label %b4

39:
  %40 = load i16, ptr %6, !tbaa !2
  %41 = icmp sgt i16 %40, 0
  br i1 %41, label %b6, label %b7

42:
  %43 = load i16, ptr %6, !tbaa !2
  %44 = icmp sgt i16 %43, 0
  br i1 %44, label %b9, label %b10

45:
  %46 = load i16, ptr %6, !tbaa !2
  %47 = icmp sgt i16 %46, 1
  br i1 %47, label %b12, label %b13

48:
  %49 = load i16, ptr %6, !tbaa !2
  %50 = icmp sgt i16 %49, 1
  br i1 %50, label %b15, label %b16

51:
  store i16 3, ptr %0, !tbaa !2
  store i16 1, ptr %1, !tbaa !2
  br label %b18

52:
  store i16 0, ptr %1, !tbaa !2
  br label %b19

53:
  %54 = load i16, ptr %1, !tbaa !2
  %55 = icmp sgt i16 %54, 0
  br i1 %55, label %b21, label %b22

56:
  ret void

57:
  unreachable
}

define cc 1000 void @GROW(ptr dereferenceable(18) nonnull noundef %0) addrspace(1) mustprogress noinline runtimeframe "llrm-fp-eval"="x87-extended" personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 -1, i16 1, i16 4, i16 6, i16 2, i16 258, ptr nonnull %0)
          to label %b2 unwind label %landing

b2:
  ret void

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %1 = extractvalue { ptr, i32 } %landed, 1
  %2 = trunc i32 %1 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %2)
  br label %b2
}

define cc 1000 void @LOCALS(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %1) addrspace(1) noinline runtimeframe "llrm-fp-eval"="x87-extended" personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca i16
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca i16
  %13 = alloca i16
  %14 = alloca i16
  %15 = alloca i16
  %16 = alloca i16
  %17 = alloca i16
  %18 = alloca i16
  %19 = alloca i16
  %20 = alloca i16
  %21 = alloca i32
  %22 = alloca [46 x i8]
  %23 = alloca [46 x i8]
  %24 = alloca [18 x i8]
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %2)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %3)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %4)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %5)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %6)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %7)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %8)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %9)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %10)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %11)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %12)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %13)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %14)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %15)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %16)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %17)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %18)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %19)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %20)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %21)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %22)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %23)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %24)
  store i16 0, ptr %2
  store i16 0, ptr %3
  store i16 0, ptr %4
  store i16 0, ptr %5
  store i16 0, ptr %6
  store i16 0, ptr %7
  store i16 0, ptr %8
  store i16 0, ptr %9
  store i16 0, ptr %10
  store i16 0, ptr %11
  store i16 0, ptr %12
  store i16 0, ptr %13
  store i16 0, ptr %14
  store i16 0, ptr %15
  store i16 0, ptr %16
  store i16 0, ptr %17
  store i16 0, ptr %18
  store i16 0, ptr %19
  store i16 0, ptr %20
  store i32 0, ptr %21
  call void @llvm.memset.p0.i16(ptr nonnull %22, i8 0, i16 46, i1 false)
  call void @llvm.memset.p0.i16(ptr nonnull %23, i8 0, i16 46, i1 false)
  call void @llvm.memset.p0.i16(ptr nonnull %24, i8 0, i16 18, i1 false)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  store i16 0, ptr %20, !tbaa !2
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 10, i16 99, i16 2, i16 257, ptr nonnull %24)
          to label %131 unwind label %landing

b2:
  %25 = load i16, ptr %0
  %26 = load i16, ptr %1
  store i16 0, ptr %17, !tbaa !2
  store i16 1, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 0, i16 %25, i16 5, i16 %26, i16 2, i16 258, ptr nonnull %23)
          to label %132 unwind label %landing

b3:
  store i32 0, ptr %21, !tbaa !2
  %27 = load i16, ptr %20, !tbaa !2
  %28 = icmp sgt i16 %27, 0
  %29 = load i16, ptr %19
  %30 = select i1 %28, i16 %29, i16 10
  %31 = load i16, ptr %18
  %32 = select i1 %28, i16 %31, i16 99
  %33 = icmp slt i16 %32, %30
  br i1 %33, label %b15, label %34

34:
  %35 = sext i16 %30 to i32
  %36 = add nsw i32 %35, 1
  %37 = sub i16 %32, %30
  %38 = zext i16 %37 to i32
  %39 = mul nsw i32 %36, %38
  %40 = add nsw i32 %39, %35
  %41 = xor i16 %30, -1
  %42 = add i16 %32, %41
  %43 = zext i16 %42 to i32
  %44 = zext i16 %37 to i32
  %45 = mul nuw i32 %43, %44
  %46 = lshr i32 %45, 1
  %47 = add i32 %40, %46
  store i32 %47, ptr %21, align 2, !tbaa !2
  br label %b15

b15:
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string10)
          to label %133 unwind label %landing

b17:
  %storemerge2 = phi i16 [ %55, %b19 ], [ %52, %b18 ]
  %48 = icmp sgt i16 %136, 0
  %49 = load i16, ptr %16
  %50 = select i1 %48, i16 %49, i16 0
  %51 = sub i16 %storemerge2, %50
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %51)
          to label %138 unwind label %landing

b18:
  %52 = load i16, ptr %13, !tbaa !2
  br label %b17

b19:
  %53 = getelementptr inbounds nuw i8, ptr %23, i16 14
  %54 = load i16, ptr %53, !tbaa !2
  %55 = add i16 %54, 4
  br label %b17

b23:
  %storemerge4 = phi i16 [ %59, %b25 ], [ %56, %b24 ]
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %storemerge4)
          to label %141 unwind label %landing

b24:
  %56 = load i16, ptr %15, !tbaa !2
  br label %b23

b25:
  %57 = getelementptr inbounds nuw i8, ptr %23, i16 18
  %58 = load i16, ptr %57, !tbaa !2
  %59 = add i16 %58, -1
  br label %b23

b29:
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string11)
          to label %146 unwind label %landing

b30:
  %storemerge6 = phi i16 [ %63, %b32 ], [ %60, %b31 ]
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %storemerge6)
          to label %149 unwind label %landing

b31:
  %60 = load i16, ptr %15, !tbaa !2
  br label %b30

b32:
  %61 = getelementptr inbounds nuw i8, ptr %23, i16 18
  %62 = load i16, ptr %61, !tbaa !2
  %63 = add i16 %62, -1
  br label %b30

b33:
  %storemerge7 = phi i16 [ %67, %b35 ], [ %64, %b34 ]
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %storemerge7)
          to label %b36 unwind label %landing

b34:
  %64 = load i16, ptr %13, !tbaa !2
  br label %b33

b35:
  %65 = getelementptr inbounds nuw i8, ptr %23, i16 14
  %66 = load i16, ptr %65, !tbaa !2
  %67 = add i16 %66, 4
  br label %b33

b36:
  store i16 1, ptr %12, !tbaa !2
  store i16 3, ptr %11, !tbaa !2
  store i16 1, ptr %10, !tbaa !2
  br label %b37

b37:
  %68 = phi i16 [ %117, %b68 ], [ 1, %b36 ]
  %69 = phi i16 [ %116, %b68 ], [ 1, %b36 ]
  %70 = icmp sgt i16 %69, -1
  br i1 %70, label %b38, label %b39

b38:
  %71 = load i16, ptr %11, !tbaa !2
  %72 = icmp sgt i16 %68, %71
  br i1 %72, label %b41, label %b40

b39:
  %73 = load i16, ptr %11, !tbaa !2
  %74 = icmp slt i16 %68, %73
  br i1 %74, label %b41, label %b40

b40:
  %75 = shl i16 %68, 1
  store i16 0, ptr %9, !tbaa !2
  store i16 4, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 %68, i16 %75, i16 1, i16 %68, i16 2, i16 258, ptr nonnull %22)
          to label %177 unwind label %landing

b41:
  store i16 1, ptr %4, !tbaa !2
  store i16 2, ptr %3, !tbaa !2
  store i16 1, ptr %2, !tbaa !2
  br label %b69

b42:
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string12)
          to label %178 unwind label %landing

b43:
  %storemerge8 = phi i16 [ %78, %b45 ], [ %76, %b44 ]
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %storemerge8)
          to label %181 unwind label %landing

b44:
  %76 = load i16, ptr %8, !tbaa !2
  br label %b43

b45:
  %77 = getelementptr inbounds nuw i8, ptr %22, i16 20
  %78 = load i16, ptr %77, !tbaa !2
  br label %b43

b46:
  %storemerge9 = phi i16 [ %85, %b48 ], [ %79, %b47 ]
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %storemerge9)
          to label %184 unwind label %landing

b47:
  %79 = load i16, ptr %7, !tbaa !2
  br label %b46

b48:
  %80 = getelementptr inbounds nuw i8, ptr %22, i16 20
  %81 = load i16, ptr %80, !tbaa !2
  %82 = getelementptr inbounds nuw i8, ptr %22, i16 18
  %83 = load i16, ptr %82, !tbaa !2
  %84 = add i16 %81, -1
  %85 = add i16 %84, %83
  br label %b46

b49:
  %storemerge10 = phi i16 [ %92, %b51 ], [ %86, %b50 ]
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %storemerge10)
          to label %b52 unwind label %landing

b50:
  %86 = load i16, ptr %5, !tbaa !2
  br label %b49

b51:
  %87 = getelementptr inbounds nuw i8, ptr %22, i16 16
  %88 = load i16, ptr %87, !tbaa !2
  %89 = getelementptr inbounds nuw i8, ptr %22, i16 14
  %90 = load i16, ptr %89, !tbaa !2
  %91 = add i16 %88, -1
  %92 = add i16 %91, %90
  br label %b49

b52:
  %93 = load i16, ptr %12, !tbaa !2
  %94 = icmp eq i16 %93, 2
  br i1 %94, label %b53, label %b55

b53:
  store i16 0, ptr %9, !tbaa !2
  store i16 6, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 -2, i16 2, i16 0, i16 1, i16 2, i16 258, ptr nonnull %22)
          to label %187 unwind label %landing

b55:
  store i16 7, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string13)
          to label %188 unwind label %landing

b56:
  %storemerge11 = phi i16 [ %97, %b58 ], [ %95, %b57 ]
  store i16 7, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %storemerge11)
          to label %191 unwind label %landing

b57:
  %95 = load i16, ptr %8, !tbaa !2
  br label %b56

b58:
  %96 = getelementptr inbounds nuw i8, ptr %22, i16 20
  %97 = load i16, ptr %96, !tbaa !2
  br label %b56

b59:
  %storemerge12 = phi i16 [ %104, %b61 ], [ %98, %b60 ]
  store i16 7, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %storemerge12)
          to label %194 unwind label %landing

b60:
  %98 = load i16, ptr %7, !tbaa !2
  br label %b59

b61:
  %99 = getelementptr inbounds nuw i8, ptr %22, i16 20
  %100 = load i16, ptr %99, !tbaa !2
  %101 = getelementptr inbounds nuw i8, ptr %22, i16 18
  %102 = load i16, ptr %101, !tbaa !2
  %103 = add i16 %100, -1
  %104 = add i16 %103, %102
  br label %b59

b62:
  %storemerge13 = phi i16 [ %107, %b64 ], [ %105, %b63 ]
  store i16 7, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %storemerge13)
          to label %197 unwind label %landing

b63:
  %105 = load i16, ptr %6, !tbaa !2
  br label %b62

b64:
  %106 = getelementptr inbounds nuw i8, ptr %22, i16 16
  %107 = load i16, ptr %106, !tbaa !2
  br label %b62

b65:
  %storemerge14 = phi i16 [ %114, %b67 ], [ %108, %b66 ]
  store i16 7, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %storemerge14)
          to label %b68 unwind label %landing

b66:
  %108 = load i16, ptr %5, !tbaa !2
  br label %b65

b67:
  %109 = getelementptr inbounds nuw i8, ptr %22, i16 16
  %110 = load i16, ptr %109, !tbaa !2
  %111 = getelementptr inbounds nuw i8, ptr %22, i16 14
  %112 = load i16, ptr %111, !tbaa !2
  %113 = add i16 %110, -1
  %114 = add i16 %113, %112
  br label %b65

b68:
  %115 = load i16, ptr %12, !tbaa !2
  %116 = load i16, ptr %10, !tbaa !2
  %117 = add nsw i16 %116, %115
  store i16 %117, ptr %12, !tbaa !2
  br label %b37

b69:
  %118 = phi i16 [ %127, %b76 ], [ 1, %b41 ]
  %119 = phi i16 [ %126, %b76 ], [ 1, %b41 ]
  %120 = icmp sgt i16 %119, -1
  br i1 %120, label %b70, label %b71

b70:
  %121 = load i16, ptr %3, !tbaa !2
  %122 = icmp sgt i16 %118, %121
  br i1 %122, label %b73, label %b72

b71:
  %123 = load i16, ptr %3, !tbaa !2
  %124 = icmp slt i16 %118, %123
  br i1 %124, label %b73, label %b72

b72:
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string14)
          to label %155 unwind label %landing

b73:
  store i16 9, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %24)
          to label %152 unwind label %landing

b76:
  %125 = load i16, ptr %4, !tbaa !2
  %126 = load i16, ptr %2, !tbaa !2
  %127 = add nsw i16 %126, %125
  store i16 %127, ptr %4, !tbaa !2
  br label %b69

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %128 = extractvalue { ptr, i32 } %landed, 1
  %129 = trunc i32 %128 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %129)
  %130 = load i16, ptr %site
  switch i16 %130, label %200 [
    i16 0, label %b2
    i16 1, label %b3
    i16 2, label %b29
    i16 3, label %b36
    i16 4, label %b42
    i16 5, label %b52
    i16 6, label %b55
    i16 7, label %b68
    i16 8, label %b76
    i16 9, label %b73
  ]

131:
  store i16 10, ptr %19, !tbaa !2
  store i16 99, ptr %18, !tbaa !2
  store i16 1, ptr %20, !tbaa !2
  br label %b2

132:
  store i16 0, ptr %16, !tbaa !2
  store i16 %25, ptr %15, !tbaa !2
  store i16 5, ptr %14, !tbaa !2
  store i16 %26, ptr %13, !tbaa !2
  store i16 2, ptr %17, !tbaa !2
  br label %b3

133:
  %134 = load i32, ptr %21, !tbaa !2
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 %134)
          to label %135 unwind label %landing

135:
  %136 = load i16, ptr %17, !tbaa !2
  %137 = icmp sgt i16 %136, 1
  br i1 %137, label %b18, label %b19

138:
  %139 = load i16, ptr %17, !tbaa !2
  %140 = icmp sgt i16 %139, 0
  br i1 %140, label %b24, label %b25

141:
  %142 = load i16, ptr %17, !tbaa !2
  %143 = icmp sgt i16 %142, 1
  %144 = load i16, ptr %14
  %145 = select i1 %143, i16 %144, i16 5
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %145)
          to label %b29 unwind label %landing

146:
  %147 = load i16, ptr %17, !tbaa !2
  %148 = icmp sgt i16 %147, 0
  br i1 %148, label %b31, label %b32

149:
  %150 = load i16, ptr %17, !tbaa !2
  %151 = icmp sgt i16 %150, 1
  br i1 %151, label %b34, label %b35

152:
  store i16 9, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %23)
          to label %153 unwind label %landing

153:
  store i16 9, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %22)
          to label %154 unwind label %landing

154:
  ret void

155:
  %156 = load i16, ptr %4, !tbaa !2
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %156)
          to label %157 unwind label %landing

157:
  %158 = load i16, ptr %4, !tbaa !2
  %159 = shl i16 %158, 2
  %160 = sub i16 0, %159
  %161 = getelementptr i8, ptr %23, i16 8
  %162 = getelementptr i8, ptr %161, i16 %160
  %163 = getelementptr i8, ptr %162, i16 16
  %164 = load i16, ptr %163
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %164)
          to label %165 unwind label %landing

165:
  %166 = load i16, ptr %4, !tbaa !2
  %167 = shl i16 %166, 2
  %168 = sub i16 0, %167
  %169 = getelementptr i8, ptr %23, i16 8
  %170 = getelementptr i8, ptr %169, i16 %168
  %171 = getelementptr i8, ptr %170, i16 16
  %172 = load i16, ptr %171
  %173 = getelementptr i8, ptr %170, i16 14
  %174 = load i16, ptr %173
  %175 = add i16 %172, -1
  %176 = add i16 %175, %174
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %176)
          to label %b76 unwind label %landing

177:
  store i16 %68, ptr %8, !tbaa !2
  store i16 %75, ptr %7, !tbaa !2
  store i16 1, ptr %6, !tbaa !2
  store i16 %68, ptr %5, !tbaa !2
  store i16 2, ptr %9, !tbaa !2
  br label %b42

178:
  %179 = load i16, ptr %9, !tbaa !2
  %180 = icmp sgt i16 %179, 0
  br i1 %180, label %b44, label %b45

181:
  %182 = load i16, ptr %9, !tbaa !2
  %183 = icmp sgt i16 %182, 0
  br i1 %183, label %b47, label %b48

184:
  %185 = load i16, ptr %9, !tbaa !2
  %186 = icmp sgt i16 %185, 1
  br i1 %186, label %b50, label %b51

187:
  store i16 -2, ptr %8, !tbaa !2
  store i16 2, ptr %7, !tbaa !2
  store i16 0, ptr %6, !tbaa !2
  store i16 1, ptr %5, !tbaa !2
  store i16 2, ptr %9, !tbaa !2
  br label %b55

188:
  %189 = load i16, ptr %9, !tbaa !2
  %190 = icmp sgt i16 %189, 0
  br i1 %190, label %b57, label %b58

191:
  %192 = load i16, ptr %9, !tbaa !2
  %193 = icmp sgt i16 %192, 0
  br i1 %193, label %b60, label %b61

194:
  %195 = load i16, ptr %9, !tbaa !2
  %196 = icmp sgt i16 %195, 1
  br i1 %196, label %b63, label %b64

197:
  %198 = load i16, ptr %9, !tbaa !2
  %199 = icmp sgt i16 %198, 1
  br i1 %199, label %b66, label %b67

200:
  unreachable
}

define cc 1000 void @PARAM(ptr dereferenceable(18) nonnull noundef nocapture nofree readonly %0) addrspace(1) noinline runtimeframe "llrm-fp-eval"="x87-extended" personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca [2 x i8]
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %1)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %2)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %3)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %4)
  store i16 0, ptr %1
  store i16 0, ptr %2
  store i16 0, ptr %3
  call void @llvm.memset.p0.i16(ptr nonnull %4, i8 0, i16 2, i1 false)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string15)
          to label %41 unwind label %landing

b5:
  %5 = getelementptr inbounds i8, ptr %0, i16 8
  %6 = load i8, ptr %5, !tbaa !2
  %7 = zext i8 %6 to i16
  %8 = shl nuw nsw i16 %7, 2
  %9 = getelementptr i8, ptr %0, i16 %8
  %10 = getelementptr i8, ptr %9, i16 12
  %11 = load i16, ptr %10, !tbaa !2
  %12 = add i16 %11, -1
  %13 = getelementptr i8, ptr %9, i16 10
  %14 = load i16, ptr %13, !tbaa !2
  %15 = add i16 %12, %14
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %15)
          to label %49 unwind label %landing

b11:
  %16 = getelementptr inbounds i8, ptr %0, i16 8
  %17 = load i8, ptr %16, !tbaa !2
  %18 = zext i8 %17 to i16
  %19 = shl nuw nsw i16 %18, 2
  %20 = getelementptr i8, ptr %0, i16 %19
  %21 = getelementptr i8, ptr %20, i16 8
  %22 = load i16, ptr %21, !tbaa !2
  %23 = add i16 %22, -1
  %24 = getelementptr i8, ptr %20, i16 6
  %25 = load i16, ptr %24, !tbaa !2
  %26 = add i16 %23, %25
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %26)
          to label %b14 unwind label %landing

b14:
  store i16 1, ptr %3, !tbaa !2
  store i16 2, ptr %2, !tbaa !2
  store i16 1, ptr %1, !tbaa !2
  br label %b15

b15:
  %27 = phi i16 [ %36, %b22 ], [ 1, %b14 ]
  %28 = phi i16 [ %35, %b22 ], [ 1, %b14 ]
  %29 = icmp sgt i16 %28, -1
  br i1 %29, label %b16, label %b17

b16:
  %30 = load i16, ptr %2, !tbaa !2
  %31 = icmp sgt i16 %27, %30
  br i1 %31, label %b19, label %b18

b17:
  %32 = load i16, ptr %2, !tbaa !2
  %33 = icmp slt i16 %27, %32
  br i1 %33, label %b19, label %b18

b18:
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string16)
          to label %57 unwind label %landing

b19:
  ret void

b22:
  %34 = load i16, ptr %3, !tbaa !2
  %35 = load i16, ptr %1, !tbaa !2
  %36 = add nsw i16 %35, %34
  store i16 %36, ptr %3, !tbaa !2
  br label %b15

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %37 = extractvalue { ptr, i32 } %landed, 1
  %38 = trunc i32 %37 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %38)
  %39 = load i16, ptr %site
  %40 = icmp eq i16 %39, 0
  br i1 %40, label %b14, label %b22

41:
  %42 = getelementptr inbounds nuw i8, ptr %0, i16 8
  %43 = load i8, ptr %42
  %44 = zext i8 %43 to i16
  %45 = shl nuw nsw i16 %44, 2
  %46 = getelementptr i8, ptr %0, i16 %45
  %47 = getelementptr i8, ptr %46, i16 12
  %48 = load i16, ptr %47, !tbaa !2
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %48)
          to label %b5 unwind label %landing

49:
  %50 = getelementptr inbounds i8, ptr %0, i16 8
  %51 = load i8, ptr %50
  %52 = zext i8 %51 to i16
  %53 = shl nuw nsw i16 %52, 2
  %54 = getelementptr i8, ptr %0, i16 %53
  %55 = getelementptr i8, ptr %54, i16 8
  %56 = load i16, ptr %55, !tbaa !2
  store i16 %56, ptr %4, !tbaa !2
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %56)
          to label %b11 unwind label %landing

57:
  %58 = load i16, ptr %3, !tbaa !2
  %59 = getelementptr inbounds nuw i8, ptr %0, i16 8
  %60 = load i8, ptr %59, !tbaa !2
  %61 = zext i8 %60 to i16
  %62 = sub i16 %61, %58
  %63 = shl i16 %62, 2
  %64 = getelementptr i8, ptr %0, i16 %63
  %65 = getelementptr i8, ptr %64, i16 16
  %66 = load i16, ptr %65
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %66)
          to label %67 unwind label %landing

67:
  %68 = load i16, ptr %3, !tbaa !2
  %69 = getelementptr inbounds i8, ptr %0, i16 8
  %70 = load i8, ptr %69, !tbaa !2
  %71 = zext i8 %70 to i16
  %72 = sub i16 %71, %68
  %73 = shl i16 %72, 2
  %74 = getelementptr i8, ptr %0, i16 %73
  %75 = getelementptr i8, ptr %74, i16 16
  %76 = load i16, ptr %75
  %77 = getelementptr i8, ptr %74, i16 14
  %78 = load i16, ptr %77
  %79 = add i16 %76, -1
  %80 = add i16 %79, %78
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %80)
          to label %b22 unwind label %landing
}

define cc 1000 void @RAISES() addrspace(1) mustprogress noinline runtimeframe "llrm-fp-eval"="x87-extended" personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %0 = alloca [2 x i8]
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %0)
  call void @llvm.memset.p0.i16(ptr nonnull %0, i8 0, i16 2, i1 false)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string17)
          to label %b2 unwind label %landing

b2:
  %1 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 16), align 16, !tbaa !2
  %2 = add i16 %1, -1
  %3 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 14), !tbaa !2
  %4 = add i16 %2, %3
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %4)
          to label %b5 unwind label %landing

b5:
  store i16 1, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %12 unwind label %landing

b6:
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string18)
          to label %13 unwind label %landing

b10:
  %5 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 16), align 16, !tbaa !2
  %6 = add i16 %5, -1
  %7 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 14), !tbaa !2
  %8 = add i16 %6, %7
  store i16 %8, ptr %0, !tbaa !2
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %8)
          to label %b13 unwind label %landing

b13:
  ret void

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %9 = extractvalue { ptr, i32 } %landed, 1
  %10 = trunc i32 %9 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %10)
  %11 = load i16, ptr %site
  switch i16 %11, label %15 [
    i16 0, label %b5
    i16 1, label %b6
    i16 2, label %b13
  ]

12:
  unreachable

13:
  %14 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 16), align 16, !tbaa !2
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %14)
          to label %b10 unwind label %landing

15:
  unreachable
}

define cc 1000 void @SHARED2() addrspace(1) mustprogress noinline runtimeframe "llrm-fp-eval"="x87-extended" personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %0 = alloca [2 x i8]
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %0)
  call void @llvm.memset.p0.i16(ptr nonnull %0, i8 0, i16 2, i1 false)
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string19)
          to label %b2 unwind label %landing

b2:
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 3)
          to label %b5 unwind label %landing

b5:
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 4)
          to label %b8 unwind label %landing

b8:
  store i16 -2, ptr %0, !tbaa !2
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 -2)
          to label %b11 unwind label %landing

b11:
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 8)
          to label %b14 unwind label %landing

b14:
  store i16 1, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 7, i16 9, i16 2, i16 257, ptr @"G%")
          to label %b15 unwind label %landing

b15:
  ret void

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %1 = extractvalue { ptr, i32 } %landed, 1
  %2 = trunc i32 %1 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %2)
  %3 = load i16, ptr %site
  %4 = icmp eq i16 %3, 0
  br i1 %4, label %b14, label %b15
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) noreturn

declare cc 1000 void @llrm.qb.B$RDIM(i16, i16, i16, i16, ptr) addrspace(1)

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1) nounwind

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$ERAS(ptr nocapture noretain) addrspace(1)

declare cc 1005 void @llrm.qb.B$PSI2(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nounwind noreturn

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare cc 1000 void @llrm.qb.B$DDIM(i16, i16, i16, i16, ptr) addrspace(1)

declare cc 1005 void @llrm.qb.B$PSI4(i32) addrspace(1)

define internal fastcc void @__main$handler(i16 %0) addrspace(1) "llrm-fp-eval"="x87-extended" personality ptr addrspace(1) @llrm.qb.personality {
entry:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string7)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %0)
  switch i16 %0, label %b31 [
    i16 5, label %b26
    i16 6, label %b29
  ]

b26:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 1, i16 12, i16 2, i16 257, ptr @"G%")
  br label %b31

b29:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$RDIM(i16 2, i16 13, i16 2, i16 257, ptr @"G%")
  br label %b31

b31:
  tail call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  ret void
}

declare i32 @llrm.qb.personality(...) addrspace(1)

declare cc 1000 void @llrm.qb.onerror(i1) addrspace(1) nounwind frame_bound

declare cc 1000 void @llrm.qb.frame(ptr) addrspace(1) nounwind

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
