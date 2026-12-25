target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"BENCHHI&" = internal global [1 x i32] zeroinitializer, align 4
@"BENCHLO&" = internal global [1 x i32] zeroinitializer, align 4
@"BENCHFRAME&" = internal unnamed_addr global [1 x i32] zeroinitializer, align 4
@"DSPBASE%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@BUFFER$ = internal global [32767 x i8] zeroinitializer
@"BUFOFS&" = internal unnamed_addr global [1 x i32] zeroinitializer, align 4
@"TEXT%" = internal global [4531 x i16] zeroinitializer, align 2
@TEXT$descriptor = internal constant <{ ptr addrspace(1), [6 x i8], ptr, [6 x i8] }> <{ ptr addrspace(1) addrspacecast (ptr @"TEXT%" to ptr addrspace(1)), [6 x i8] c"\00\00\00\00\01@", ptr @"TEXT%", [6 x i8] c"\02\00\B3\11\00\00" }>
@"MASK%" = internal global [4531 x i16] zeroinitializer, align 2
@MASK$descriptor = internal constant <{ ptr addrspace(1), [6 x i8], ptr, [6 x i8] }> <{ ptr addrspace(1) addrspacecast (ptr @"MASK%" to ptr addrspace(1)), [6 x i8] c"\00\00\00\00\01@", ptr @"MASK%", [6 x i8] c"\02\00\B3\11\00\00" }>
@b$seg = external global [2 x i8]
@$string7 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\08\00", ptr getelementptr (i8, ptr @$string7, i16 4), [8 x i8] c"text.bsv" }>
@$string8 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\08\00", ptr getelementptr (i8, ptr @$string8, i16 4), [8 x i8] c"mask.bsv" }>
@$string9 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\08\00", ptr getelementptr (i8, ptr @$string9, i16 4), [8 x i8] c"dem1.raw" }>
@$arguments$20 = internal global [36 x i8] zeroinitializer
@"X2%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"X%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"Y%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$string11 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string11, i16 4), [20 x i8] c"press Escape to exit" }>
@$string13 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\08\00", ptr getelementptr (i8, ptr @$string13, i16 4), [8 x i8] c"-NOSOUND" }>
@$string14 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string14, i16 4), [8 x i8] c"pal.dat\00" }>
@$string15 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string15, i16 4), [2 x i8] c"V\00" }>
@$string16 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string16, i16 4), [4 x i8] c".BIN" }>
@$string17 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string17, i16 4), [2 x i8] c"P\00" }>
@$string18 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string18, i16 4), [4 x i8] c".BIN" }>
@$string19 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string19, i16 4), [2 x i8] c"T\00" }>
@$string20 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string20, i16 4), [4 x i8] c".BIN" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn {
b1:
  tail call cc 1000 addrspace(1) void @llrm.qb.$QB$ZBSS()
  %0 = sext i16 ptrtoint (ptr addrspace(2) addrspacecast (ptr @BUFFER$ to ptr addrspace(2)) to i16) to i32
  %1 = shl nsw i32 %0, 4
  %2 = sext i16 ptrtoint (ptr addrspace(1) addrspacecast (ptr @BUFFER$ to ptr addrspace(1)) to i16) to i32
  %3 = add nsw i32 %1, %2
  store i32 %3, ptr @"BUFOFS&", align 4, !tbaa !2
  store i16 ptrtoint (ptr addrspace(2) addrspacecast (ptr @"TEXT%" to ptr addrspace(2)) to i16), ptr @b$seg, !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$BLOD(ptr @$string7, i16 ptrtoint (ptr addrspace(1) addrspacecast (ptr @"TEXT%" to ptr addrspace(1)) to i16), i16 1)
  store i16 ptrtoint (ptr addrspace(2) addrspacecast (ptr @"MASK%" to ptr addrspace(2)) to i16), ptr @b$seg, !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$BLOD(ptr @$string8, i16 ptrtoint (ptr addrspace(1) addrspacecast (ptr @"MASK%" to ptr addrspace(1)) to i16), i16 1)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DSG0()
  store i16 544, ptr @"DSPBASE%", !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$OPEN(ptr @$string9, i16 1, i16 -1, i16 32)
  tail call cc 1000 addrspace(1) void @INIT()
  store i16 0, ptr @$arguments$20, align 16, !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr @$arguments$20)
  %4 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$TIMR()
  %5 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$TIMR()
  %promoted1 = load i16, ptr @"X%", align 2
  %promoted2 = load i16, ptr @"Y%", align 2
  %promoted3 = load i16, ptr @"X2%", align 2, !tbaa !2
  %promoted4 = load i32, ptr @"BENCHFRAME&", align 4
  br label %b3

b3:
  %6 = phi i32 [ %77, %b22 ], [ %promoted4, %b1 ]
  %7 = phi i16 [ %11, %b22 ], [ %promoted3, %b1 ]
  %8 = phi i16 [ %74, %b22 ], [ %promoted2, %b1 ]
  %9 = phi i16 [ %75, %b22 ], [ %promoted1, %b1 ]
  %10 = phi i16 [ %15, %b22 ], [ 1, %b1 ]
  %11 = add i16 %10, %7
  store i16 %11, ptr @"X2%", !tbaa !2
  %12 = icmp sgt i16 %11, 150
  %13 = icmp slt i16 %11, 20
  %14 = select i1 %13, i16 1, i16 %10
  %15 = select i1 %12, i16 -1, i16 %14
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 %11, i16 100)
  store i16 16, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 2), !tbaa !2
  store float 1.600000e+01, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 4), align 4, !tbaa !2
  %16 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %17 = load float, ptr %16
  store i16 64, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 8), align 8, !tbaa !2
  %18 = fmul float %17, 6.400000e+01
  %19 = tail call float @llvm.rint.f32(float %18)
  %20 = fcmp olt float %18, %19
  %21 = sext i1 %20 to i16
  store i16 %21, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 10), !tbaa !2
  %22 = sitofp i1 %20 to float
  %23 = fadd float %19, %22
  store i16 200, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 12), align 4, !tbaa !2
  %24 = fadd float %23, 2.000000e+02
  %25 = tail call i16 @llvm.lrint.i16.f32(float %24)
  %26 = load float, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 4), align 4, !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CIRC(float %26, i16 %25)
  %27 = and i32 %6, 7
  %28 = icmp eq i32 %27, 0
  br i1 %28, label %b11, label %b16

b4:
  store i16 1, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 32), align 16, !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 32))
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

b11:
  %29 = add i16 %9, 15
  %30 = add i16 %8, 15
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 %29, i16 %30)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GPUT(ptr addrspace(1) addrspacecast (ptr @"MASK%" to ptr addrspace(1)), ptr @MASK$descriptor, i16 1)
  %31 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %32 = load float, ptr %31
  store i16 10, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 14), !tbaa !2
  %33 = fmul float %32, 1.000000e+01
  %34 = tail call float @llvm.rint.f32(float %33)
  %35 = fcmp olt float %33, %34
  %36 = sext i1 %35 to i16
  store i16 %36, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 16), align 16, !tbaa !2
  %37 = sitofp i1 %35 to float
  %38 = fadd float %34, %37
  %39 = tail call i16 @llvm.lrint.i16.f32(float %38)
  store i16 %39, ptr @"X%", !tbaa !2
  %40 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %41 = load float, ptr %40
  store i16 10, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 18), !tbaa !2
  %42 = fmul float %41, 1.000000e+01
  %43 = tail call float @llvm.rint.f32(float %42)
  %44 = fcmp olt float %42, %43
  %45 = sext i1 %44 to i16
  store i16 %45, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 20), align 4, !tbaa !2
  %46 = sitofp i1 %44 to float
  %47 = fadd float %43, %46
  %48 = tail call i16 @llvm.lrint.i16.f32(float %47)
  store i16 %48, ptr @"Y%", !tbaa !2
  %49 = add i16 %39, 15
  %50 = add i16 %48, 15
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 %49, i16 %50)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GPUT(ptr addrspace(1) addrspacecast (ptr @"MASK%" to ptr addrspace(1)), ptr @MASK$descriptor, i16 1)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 %49, i16 %50)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GPUT(ptr addrspace(1) addrspacecast (ptr @"TEXT%" to ptr addrspace(1)), ptr @TEXT$descriptor, i16 0)
  %51 = add i16 %39, 80
  %52 = add i16 %48, 150
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 %51, i16 %52)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GPUT(ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @"MASK%", i16 3000) to ptr addrspace(1)), ptr @MASK$descriptor, i16 1)
  %53 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %54 = load float, ptr %53
  store i16 10, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 22), !tbaa !2
  %55 = fmul float %54, 1.000000e+01
  %56 = tail call float @llvm.rint.f32(float %55)
  %57 = fcmp olt float %55, %56
  %58 = sext i1 %57 to i16
  store i16 %58, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 24), align 8, !tbaa !2
  %59 = sitofp i1 %57 to float
  %60 = fadd float %56, %59
  %61 = tail call i16 @llvm.lrint.i16.f32(float %60)
  store i16 %61, ptr @"X%", !tbaa !2
  %62 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %63 = load float, ptr %62
  store i16 10, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 26), !tbaa !2
  %64 = fmul float %63, 1.000000e+01
  %65 = tail call float @llvm.rint.f32(float %64)
  %66 = fcmp olt float %64, %65
  %67 = sext i1 %66 to i16
  store i16 %67, ptr getelementptr inbounds nuw (i8, ptr @$arguments$20, i16 28), align 4, !tbaa !2
  %68 = sitofp i1 %66 to float
  %69 = fadd float %65, %68
  %70 = tail call i16 @llvm.lrint.i16.f32(float %69)
  store i16 %70, ptr @"Y%", !tbaa !2
  %71 = add i16 %61, 80
  %72 = add i16 %70, 150
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 %71, i16 %72)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GPUT(ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @"MASK%", i16 3000) to ptr addrspace(1)), ptr @MASK$descriptor, i16 1)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 %71, i16 %72)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GPUT(ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @"TEXT%", i16 3000) to ptr addrspace(1)), ptr @TEXT$descriptor, i16 0)
  %73 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$TIMR()
  br label %b16

b16:
  %74 = phi i16 [ %70, %b11 ], [ %8, %b3 ]
  %75 = phi i16 [ %61, %b11 ], [ %9, %b3 ]
  %76 = icmp sgt i32 %6, 1500
  br i1 %76, label %b20, label %b22

b20:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$COLR(i16 1, i16 150, i16 2)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LOCT(i16 1, i16 8, i16 1, i16 7, i16 4)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string11)
  br label %b22

b22:
  %77 = add i32 %6, 1
  store i32 %77, ptr @"BENCHFRAME&", align 4, !tbaa !2
  %78 = icmp sgt i32 %77, 2999
  br i1 %78, label %b4, label %b3, !prof !13
}

define cc 1000 range(i16 0, 2) i16 @DMADONE(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" willreturn nounwind nofree norecurse {
b1:
  %1 = tail call i8 @llrm.ia16.in.i8(i16 3)
  %2 = tail call i8 @llrm.ia16.in.i8(i16 3)
  %3 = zext i8 %2 to i32
  %4 = shl nuw nsw i32 %3, 8
  %5 = zext i8 %1 to i32
  %6 = or disjoint i32 %4, %5
  %7 = load i16, ptr %0
  %8 = add i16 %7, -1
  %9 = sext i16 %8 to i32
  %10 = icmp sgt i32 %6, %9
  br i1 %10, label %b2, label %b5

b2:
  %11 = load i16, ptr @"DSPBASE%", !tbaa !2
  %12 = add i16 %11, 14
  %13 = tail call i8 @llrm.ia16.in.i8(i16 %12)
  br label %b5

b5:
  %14 = phi i16 [ 1, %b2 ], [ 0, %b1 ]
  ret i16 %14
}

define cc 1000 void @INIT() addrspace(1) "llrm-fp-eval"="x87-extended" norecurse {
b1:
  %0 = alloca i16
  %1 = load i16, ptr @"DSPBASE%", !tbaa !2
  %2 = add i16 %1, 6
  tail call void @llrm.ia16.out.i8(i16 %2, i8 1)
  br label %b5

b5:
  %3 = phi float [ 1.000000e+00, %b1 ], [ %8, %b5 ]
  %4 = load i16, ptr @"DSPBASE%", !tbaa !2
  %5 = add i16 %4, 6
  %6 = tail call i8 @llrm.ia16.in.i8(i16 %5)
  %7 = fadd float %3, 1.000000e+00
  %8 = fpround float %7 to float
  %9 = fcmp ugt float %8, 4.000000e+00
  br i1 %9, label %b6, label %b5

b6:
  %10 = load i16, ptr @"DSPBASE%", !tbaa !2
  %11 = add i16 %10, 6
  tail call void @llrm.ia16.out.i8(i16 %11, i8 0)
  %12 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$FCMD()
  %13 = tail call cc 1000 addrspace(1) i16 @llrm.qb.B$INS2(ptr %12, ptr @$string13)
  %14 = icmp eq i16 %13, 0
  %15 = load i16, ptr @"DSPBASE%", !tbaa !2
  %16 = add i16 %15, 14
  %17 = tail call i8 @llrm.ia16.in.i8(i16 %16)
  %18 = load i16, ptr @"DSPBASE%", !tbaa !2
  %19 = add i16 %18, 10
  %20 = tail call i8 @llrm.ia16.in.i8(i16 %19)
  %21 = icmp ne i8 %20, -86
  %22 = icmp sgt i8 %17, -1
  %23 = select i1 %21, i1 true, i1 %22
  %24 = select i1 %23, i1 %14, i1 false
  %25 = select i1 %24, float -1.000000e+00, float 0.000000e+00
  store i16 209, ptr %0, !tbaa !2
  call cc 1000 addrspace(1) void @SENDDSP(ptr %0)
  %26 = fcmp une float %25, 0.000000e+00
  br i1 %26, label %b13, label %b15

b13:
  tail call cc 1000 addrspace(1) void @PLAYMUSIC()
  br label %b15

b15:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CSCN(i16 1, i16 13, i16 2)
  store i16 -24576, ptr @b$seg, !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$BLOD(ptr @$string14, i16 -1536, i16 1)
  %27 = load i16, ptr @b$seg, !tbaa !2
  %28 = inttoptr i16 %27 to ptr addrspace(2)
  br label %b19

b19:
  %29 = phi float [ 0.000000e+00, %b15 ], [ %50, %b19 ]
  %30 = addrspacecast ptr addrspace(2) %28 to ptr addrspace(1)
  %31 = tail call i16 @llvm.lrint.i16.f32(float %29)
  %32 = trunc i16 %31 to i8
  tail call void @llrm.ia16.out.i8(i16 968, i8 %32) memory(inaccessiblemem: readwrite)
  %33 = fmul float %29, 3.000000e+00
  %34 = fadd float %33, 6.400000e+04
  %35 = tail call i32 @llvm.lrint.i32.f32(float %34)
  %36 = trunc i32 %35 to i16
  %37 = getelementptr i8, ptr addrspace(1) %30, i16 %36
  %38 = load volatile i8, ptr addrspace(1) %37
  tail call void @llrm.ia16.out.i8(i16 969, i8 %38) memory(inaccessiblemem: readwrite)
  %39 = fadd float %34, 1.000000e+00
  %40 = tail call i32 @llvm.lrint.i32.f32(float %39)
  %41 = trunc i32 %40 to i16
  %42 = getelementptr i8, ptr addrspace(1) %30, i16 %41
  %43 = load volatile i8, ptr addrspace(1) %42
  tail call void @llrm.ia16.out.i8(i16 969, i8 %43) memory(inaccessiblemem: readwrite)
  %44 = fadd float %34, 2.000000e+00
  %45 = tail call i32 @llvm.lrint.i32.f32(float %44)
  %46 = trunc i32 %45 to i16
  %47 = getelementptr i8, ptr addrspace(1) %30, i16 %46
  %48 = load volatile i8, ptr addrspace(1) %47
  tail call void @llrm.ia16.out.i8(i16 969, i8 %48) memory(inaccessiblemem: readwrite)
  %49 = fadd float %29, 1.000000e+00
  %50 = fpround float %49 to float
  %51 = fcmp ugt float %50, 2.550000e+02
  br i1 %51, label %b20, label %b19

b20:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DSG0()
  ret void
}

define cc 1000 void @PLAYMUSIC() addrspace(1) "llrm-fp-eval"="x87-extended" norecurse {
b1:
  %0 = alloca i16
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i16
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 1, ptr addrspace(1) addrspacecast (ptr @BUFFER$ to ptr addrspace(1)), i16 32767)
  tail call void @llrm.ia16.out.i8(i16 10, i8 5)
  tail call void @llrm.ia16.out.i8(i16 12, i8 2)
  tail call void @llrm.ia16.out.i8(i16 11, i8 73)
  tail call void @llrm.ia16.out.i8(i16 2, i8 0)
  tail call void @llrm.ia16.out.i8(i16 2, i8 0)
  %5 = load i32, ptr @"BUFOFS&", align 4, !tbaa !2
  %6 = trunc i32 %5 to i16
  %7 = and i16 %6, 255
  %8 = and i32 %5, -256
  %9 = sdiv i32 %8, 255
  %10 = trunc i32 %9 to i16
  %11 = trunc i32 %5 to i8
  tail call void @llrm.ia16.out.i8(i16 3, i8 %11)
  %12 = trunc i32 %9 to i8
  tail call void @llrm.ia16.out.i8(i16 3, i8 %12)
  %13 = load i32, ptr @"BUFOFS&", align 4, !tbaa !2
  %14 = sdiv i32 %13, 65536
  %15 = trunc i32 %14 to i8
  tail call void @llrm.ia16.out.i8(i16 131, i8 %15)
  tail call void @llrm.ia16.out.i8(i16 10, i8 1)
  store i16 64, ptr %0, !tbaa !2
  call cc 1000 addrspace(1) void @SENDDSP(ptr %0)
  store i16 -250, ptr %1, !tbaa !2
  call cc 1000 addrspace(1) void @SENDDSP(ptr %1)
  store i16 20, ptr %2, !tbaa !2
  call cc 1000 addrspace(1) void @SENDDSP(ptr %2)
  store i16 %7, ptr %3, !tbaa !2
  call cc 1000 addrspace(1) void @SENDDSP(ptr %3)
  store i16 %10, ptr %4, !tbaa !2
  call cc 1000 addrspace(1) void @SENDDSP(ptr %4)
  ret void
}

define cc 1000 void @SENDDSP(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" nounwind nofree norecurse {
b1:
  br label %b2

b2:
  %1 = load i16, ptr @"DSPBASE%", !tbaa !2
  %2 = add i16 %1, 12
  %3 = tail call i8 @llrm.ia16.in.i8(i16 %2)
  %4 = icmp sgt i8 %3, -1
  br i1 %4, label %b4, label %b2

b4:
  %5 = load i16, ptr @"DSPBASE%", !tbaa !2
  %6 = add i16 %5, 12
  %7 = load i16, ptr %0
  %8 = trunc i16 %7 to i8
  tail call void @llrm.ia16.out.i8(i16 %6, i8 %8)
  ret void
}

define cc 1000 void @BENCHMARK(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %1 = alloca i32
  %2 = alloca i32
  %3 = alloca [36 x i8]
  %4 = getelementptr inbounds nuw i8, ptr %3, i16 18
  call void @llvm.memset.p0.i16(ptr align 2 %3, i8 0, i16 36, i1 false)
  store i32 0, ptr %1, !tbaa !2
  store i32 0, ptr %2, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 767, i16 2, i16 257, ptr nonnull %3)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 5, i16 4, i16 257, ptr nonnull %4)
  call cc 1000 addrspace(1) void @TSCSNAP(ptr nonnull %1, ptr nonnull %2)
  store i16 -24576, ptr @b$seg, !tbaa !2
  br label %b5

b5:
  %5 = phi ptr addrspace(1) [ %16, %b5 ], [ addrspacecast (ptr addrspace(2) inttoptr (i16 -24576 to ptr addrspace(2)) to ptr addrspace(1)), %b1 ]
  %6 = phi i32 [ %15, %b5 ], [ 64000, %b1 ]
  %7 = phi i32 [ 1, %b1 ], [ %12, %b5 ]
  %8 = phi i32 [ 0, %b1 ], [ %14, %b5 ]
  %9 = load volatile i8, ptr addrspace(1) %5
  %10 = zext i8 %9 to i32
  %11 = add nsw i32 %7, %10
  %12 = srem i32 %11, 65521
  %13 = add nsw i32 %12, %8
  %14 = srem i32 %13, 65521
  %15 = add nsw i32 %6, -1
  %16 = getelementptr i8, ptr addrspace(1) %5, i16 1
  %exitcond = icmp eq i32 %15, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  %17 = load i16, ptr %0
  %18 = call cc 1000 addrspace(1) ptr @llrm.qb.B$STI2(i16 %17)
  %19 = call cc 1000 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %18)
  %20 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string15, ptr %19)
  %21 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %20, ptr @$string16)
  call cc 1000 addrspace(1) void @llrm.qb.B$BSAV(ptr %21, i16 0, i16 -1536)
  call cc 1000 addrspace(1) void @llrm.qb.B$DSG0()
  call void @llrm.ia16.out.i8(i16 967, i8 0) memory(inaccessiblemem: readwrite)
  %22 = getelementptr inbounds i8, ptr %3, i16 2
  %23 = load i16, ptr %22, !tbaa !2
  %24 = inttoptr i16 %23 to ptr addrspace(2), !llrm.descriptor !15
  br label %b10

b10:
  %25 = phi i16 [ %31, %b10 ], [ -1536, %b6 ]
  %26 = addrspacecast ptr addrspace(2) %24 to ptr addrspace(1)
  %27 = getelementptr i8, ptr addrspace(1) %26, i16 %25
  %28 = getelementptr i8, ptr addrspace(1) %27, i16 1536
  %29 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %30 = zext i8 %29 to i16
  store i16 %30, ptr addrspace(1) %28, !tbaa !10
  %31 = add nsw i16 %25, 2
  %exitcond1 = icmp eq i16 %31, 0
  br i1 %exitcond1, label %b11, label %b10

b11:
  %32 = addrspacecast ptr addrspace(2) %24 to ptr addrspace(1)
  %33 = getelementptr inbounds nuw i8, ptr %3, i16 20
  %34 = addrspacecast ptr addrspace(1) %32 to ptr addrspace(2)
  %35 = ptrtoint ptr addrspace(2) %34 to i16
  store i16 %35, ptr @b$seg, !tbaa !2
  %36 = load i16, ptr %0
  %37 = call cc 1000 addrspace(1) ptr @llrm.qb.B$STI2(i16 %36)
  %38 = call cc 1000 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %37)
  %39 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string17, ptr %38)
  %40 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %39, ptr @$string18)
  %41 = getelementptr inbounds i8, ptr %3, i16 2
  %42 = load i16, ptr %41, !tbaa !2
  %43 = inttoptr i16 %42 to ptr addrspace(2), !llrm.descriptor !15
  %44 = addrspacecast ptr addrspace(2) %43 to ptr addrspace(1)
  %45 = ptrtoint ptr addrspace(1) %44 to i32
  %46 = trunc i32 %45 to i16
  call cc 1000 addrspace(1) void @llrm.qb.B$BSAV(ptr %40, i16 %46, i16 1536)
  %47 = load i16, ptr %33, !tbaa !2
  %48 = inttoptr i16 %47 to ptr addrspace(2), !llrm.descriptor !15
  %49 = addrspacecast ptr addrspace(2) %48 to ptr addrspace(1)
  %50 = load i32, ptr @"BENCHHI&", align 4, !tbaa !2
  store i32 %50, ptr addrspace(1) %49, !tbaa !12
  %51 = getelementptr i8, ptr addrspace(1) %49, i16 4
  %52 = load i32, ptr @"BENCHLO&", align 4, !tbaa !2
  store i32 %52, ptr addrspace(1) %51, !tbaa !12
  %53 = getelementptr i8, ptr addrspace(1) %49, i16 8
  %54 = load i32, ptr %1, !tbaa !2
  store i32 %54, ptr addrspace(1) %53, !tbaa !12
  %55 = getelementptr i8, ptr addrspace(1) %49, i16 12
  %56 = load i32, ptr %2, !tbaa !2
  store i32 %56, ptr addrspace(1) %55, !tbaa !12
  %57 = getelementptr i8, ptr addrspace(1) %49, i16 16
  store i32 %14, ptr addrspace(1) %57, !tbaa !12
  %58 = getelementptr i8, ptr addrspace(1) %49, i16 20
  store i32 %12, ptr addrspace(1) %58, !tbaa !12
  %59 = addrspacecast ptr addrspace(1) %49 to ptr addrspace(2)
  %60 = ptrtoint ptr addrspace(2) %59 to i16
  store i16 %60, ptr @b$seg, !tbaa !2
  %61 = load i16, ptr %0
  %62 = call cc 1000 addrspace(1) ptr @llrm.qb.B$STI2(i16 %61)
  %63 = call cc 1000 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %62)
  %64 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string19, ptr %63)
  %65 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %64, ptr @$string20)
  %66 = load i16, ptr %33, !tbaa !2
  %67 = inttoptr i16 %66 to ptr addrspace(2), !llrm.descriptor !15
  %68 = addrspacecast ptr addrspace(2) %67 to ptr addrspace(1)
  %69 = ptrtoint ptr addrspace(1) %68 to i32
  %70 = trunc i32 %69 to i16
  call cc 1000 addrspace(1) void @llrm.qb.B$BSAV(ptr %65, i16 %70, i16 24)
  call cc 1000 addrspace(1) void @llrm.qb.B$DSG0()
  call cc 1000 addrspace(1) void @TSCSNAP(ptr @"BENCHHI&", ptr @"BENCHLO&")
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %4)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %3)
  ret void
}

declare cc 1000 void @llrm.qb.$QB$ZBSS() addrspace(1) nocallback nounwind

declare cc 1000 void @llrm.qb.B$BLOD(ptr, i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$DSG0() addrspace(1) nocallback nounwind

declare cc 1000 void @llrm.qb.B$OPEN(ptr, i16, i16, i16) addrspace(1) nocallback

declare cc 1000 ptr @llrm.qb.B$TIMR() addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$CEND() addrspace(1) nocallback nounwind noreturn

declare cc 1000 void @llrm.qb.B$N1I2(i16, i16) addrspace(1) nocallback

declare cc 1000 ptr @llrm.qb.B$RND0() addrspace(1) nocallback

declare float @llvm.rint.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.lrint.i16.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$CIRC(float, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$GPUT(ptr addrspace(1), ptr, i16) addrspace(1) nocallback

declare cc 1000 i16 @"DMADONE%"(ptr) addrspace(1)

declare cc 1000 void @llrm.qb.B$COLR(i16, i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$LOCT(i16, i16, i16, i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare i8 @llrm.ia16.in.i8(i16) nocallback nofree nounwind willreturn memory(readwrite)

declare void @llrm.ia16.out.i8(i16, i8) nocallback nofree nounwind willreturn memory(readwrite)

declare cc 1000 ptr @llrm.qb.B$FCMD() addrspace(1) nocallback

declare cc 1000 i16 @llrm.qb.B$INS2(ptr, ptr) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$CSCN(i16, i16, i16) addrspace(1) nocallback

declare i32 @llvm.lrint.i32.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$GET3(i16, ptr addrspace(1), i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$DDIM(i16, i16, i16, i16, ptr) addrspace(1) nocallback

declare cc 1000 void @TSCSNAP(ptr, ptr) addrspace(1)

declare cc 1000 ptr @llrm.qb.B$STI2(i16) addrspace(1) nocallback

declare cc 1000 ptr @llrm.qb.B$LTRM(ptr) addrspace(1) nocallback

declare cc 1000 ptr @llrm.qb.B$SCAT(ptr, ptr) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$BSAV(ptr, i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$ERAS(ptr nocapture noretain) addrspace(1) nocallback

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

!0 = !{!"llrm hir"}
!1 = !{!"place", !5, i64 0}
!2 = !{!1, !1, i64 0}
!3 = !{!"allocation", !5, i64 0}
!4 = !{!3, !3, i64 0}
!5 = !{!"referent", !0, i64 0}
!6 = !{!5, !5, i64 0}
!7 = !{!"absolute", !0, i64 0}
!8 = !{!7, !7, i64 0}
!9 = !{!"allocation.0", !3, i64 0}
!10 = !{!9, !9, i64 0}
!11 = !{!"allocation.1", !3, i64 0}
!12 = !{!11, !11, i64 0}
!13 = !{!"branch_weights", i32 1, i32 1048575}
!14 = !{!"branch_weights", i32 1048575, i32 1}
!15 = !{}
