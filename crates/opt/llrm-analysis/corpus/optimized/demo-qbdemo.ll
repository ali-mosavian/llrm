target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"BENCHHI&" = internal global [1 x i32] zeroinitializer, align 4
@"BENCHLO&" = internal global [1 x i32] zeroinitializer, align 4
@"TOTALFRAMECOUNT%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"FRACTAL1%" = internal global [18 x i8] zeroinitializer
@"FRACTAL2%" = internal global [18 x i8] zeroinitializer
@"BOBSPRITE%" = internal global [22 x i8] zeroinitializer
@"X%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$arguments$17 = internal global [36 x i8] zeroinitializer
@"TI1!" = internal unnamed_addr global [1 x float] zeroinitializer, align 4
@b$seg = external global [2 x i8]
@$string8 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string8, i16 4) }>
@$string9 = internal constant <{ [2 x i8], ptr, [10 x i8] }> <{ [2 x i8] c"\0A\00", ptr getelementptr (i8, ptr @$string9, i16 4), [10 x i8] c"canada.bsv" }>
@$string10 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string10, i16 4) }>
@$string13 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string13, i16 4) }>
@$string14 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string14, i16 4) }>
@$string20 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string20, i16 4), [2 x i8] c"V\00" }>
@$string21 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string21, i16 4), [4 x i8] c".BIN" }>
@$string22 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string22, i16 4), [2 x i8] c"P\00" }>
@$string23 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string23, i16 4), [4 x i8] c".BIN" }>
@$string24 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string24, i16 4), [2 x i8] c"T\00" }>
@$string25 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string25, i16 4), [4 x i8] c".BIN" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn {
b1:
  tail call cc 1000 addrspace(1) void @llrm.qb.$QB$ZBSS()
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CSCN(i16 1, i16 13, i16 2)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 32000, i16 2, i16 257, ptr @"FRACTAL1%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 32000, i16 2, i16 257, ptr @"FRACTAL2%")
  br label %b5

b5:
  %0 = phi i16 [ 0, %b1 ], [ %1, %b5 ]
  %tmp9 = trunc i16 %0 to i8
  tail call void @llrm.ia16.out.i8(i16 968, i8 %tmp9) memory(inaccessiblemem: readwrite)
  %tmp8 = trunc i16 %0 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %tmp8) memory(inaccessiblemem: readwrite)
  %tmp7 = trunc i16 %0 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %tmp7) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %1 = add nuw nsw i16 %0, 1
  %exitcond = icmp eq i16 %1, 64
  br i1 %exitcond, label %b6, label %b5

b6:
  store i16 64, ptr @"X%", !tbaa !2
  br label %b10

b10:
  %2 = phi i16 [ -64, %b6 ], [ %math, %b10 ]
  %3 = add i16 %2, 128
  %tmp6 = trunc i16 %3 to i8
  tail call void @llrm.ia16.out.i8(i16 968, i8 %tmp6) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 63) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 63) memory(inaccessiblemem: readwrite)
  %tmp5 = trunc i16 %3 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %tmp5) memory(inaccessiblemem: readwrite)
  %4 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %2, i16 1)
  %math = extractvalue { i16, i1 } %4, 0
  %ov = extractvalue { i16, i1 } %4, 1
  br i1 %ov, label %5, label %b10

5:
  br label %b15

b15:
  %6 = phi i16 [ -64, %5 ], [ %math1, %b15 ]
  %7 = add i16 %6, 192
  %tmp4 = trunc i16 %7 to i8
  tail call void @llrm.ia16.out.i8(i16 968, i8 %tmp4) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %tmp3 = trunc i16 %7 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %tmp3) memory(inaccessiblemem: readwrite)
  %8 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %6, i16 1)
  %math1 = extractvalue { i16, i1 } %8, 0
  %ov1 = extractvalue { i16, i1 } %8, 1
  br i1 %ov1, label %9, label %b15

9:
  br label %b20

b20:
  %10 = phi i16 [ -65, %9 ], [ %math2, %b20 ]
  %11 = add i16 %10, 256
  %tmp2 = trunc i16 %11 to i8
  tail call void @llrm.ia16.out.i8(i16 968, i8 %tmp2) memory(inaccessiblemem: readwrite)
  %tmp1 = trunc i16 %11 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %tmp1) memory(inaccessiblemem: readwrite)
  %tmp = trunc i16 %11 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %tmp) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 63) memory(inaccessiblemem: readwrite)
  %12 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %10, i16 1)
  %math2 = extractvalue { i16, i1 } %12, 0
  %ov2 = extractvalue { i16, i1 } %12, 1
  br i1 %ov2, label %b21, label %b20

b21:
  store i16 256, ptr @"X%", align 2, !tbaa !2
  tail call void @llrm.ia16.out.i8(i16 968, i8 -1) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 968, i8 127) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  store i16 0, ptr @$arguments$17, align 16, !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr @$arguments$17)
  %13 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$TIMR()
  %14 = load float, ptr %13
  store float %14, ptr @"TI1!", align 4, !tbaa !2
  store i16 150, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 2), !tbaa !2
  tail call cc 1000 addrspace(1) void @FRACTALEFFECT(ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 2))
  store i16 1, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 4), align 4, !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 4))
  %15 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$TIMR()
  %16 = load float, ptr %15
  %17 = load float, ptr @"TI1!", align 4, !tbaa !2
  %18 = fsub float %16, %17
  %19 = fpround float %18 to float
  store float %19, ptr @"TI1!", align 4, !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr @"FRACTAL1%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr @"FRACTAL2%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SCLS(i16 -1)
  store i16 16, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 6), !tbaa !2
  tail call cc 1000 addrspace(1) void @UNWHITEFADE(ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 6))
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 32, i16 0, i16 32, i16 2, i16 258, ptr @"BOBSPRITE%")
  store i16 0, ptr @"X%", !tbaa !2
  br label %b30

b26:
  store i16 1024, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 22), !tbaa !2
  tail call cc 1000 addrspace(1) void @SHADEBOBEFFECT(ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 22))
  store i16 2, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 24), align 8, !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 24))
  tail call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr @"BOBSPRITE%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SCLS(i16 -1)
  store i16 16, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 26), !tbaa !2
  tail call cc 1000 addrspace(1) void @UNWHITEFADE(ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 26))
  store i16 160, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 28), align 4, !tbaa !2
  tail call cc 1000 addrspace(1) void @PLASMA(ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 28))
  store i16 3, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 30), !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 30))
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SCLS(i16 -1)
  store i16 96, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 32), align 16, !tbaa !2
  tail call cc 1000 addrspace(1) void @OHCANADA(ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 32))
  store i16 4, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 34), !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 34))
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

b30:
  %20 = phi i16 [ 0, %b21 ], [ %40, %b30 ], [ 0, %b31 ]
  %21 = load i16, ptr @"X%", !tbaa !2
  %22 = mul nuw nsw i16 %20, 33
  %23 = add i16 %22, %21
  %24 = shl i16 %23, 1
  %25 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"BOBSPRITE%", i16 2), !tbaa !2
  %26 = inttoptr i16 %25 to ptr addrspace(2), !llrm.descriptor !39
  %27 = addrspacecast ptr addrspace(2) %26 to ptr addrspace(1)
  %28 = getelementptr i8, ptr addrspace(1) %27, i16 %24
  %29 = sub i16 16, %21
  store i16 %29, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 8), align 8, !tbaa !2
  %30 = sitofp i16 %29 to float
  store float %30, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 10), !tbaa !2
  %31 = fmul float %30, %30
  %32 = sub nsw i16 16, %20
  store i16 %32, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 14), !tbaa !2
  %33 = sitofp i16 %32 to float
  store float %33, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 16), align 16, !tbaa !2
  %34 = fmul float %33, %33
  %35 = fadd float %31, %34
  %36 = tail call float @llvm.sqrt.f32(float %35)
  store i16 16, ptr getelementptr inbounds nuw (i8, ptr @$arguments$17, i16 20), align 4, !tbaa !2
  %37 = fsub float 1.600000e+01, %36
  %38 = tail call i16 @llvm.lrint.i16.f32(float %37)
  %39 = tail call i16 @llvm.smax.i16(i16 %38, i16 0)
  store i16 %39, ptr addrspace(1) %28
  %40 = add nuw nsw i16 %20, 1
  %41 = icmp samesign ugt i16 %20, 31
  br i1 %41, label %b31, label %b30

b31:
  %42 = load i16, ptr @"X%", !tbaa !2
  %43 = add nsw i16 %42, 1
  store i16 %43, ptr @"X%", !tbaa !2
  %44 = icmp sgt i16 %42, 31
  br i1 %44, label %b26, label %b30, !prof !51
}

define cc 1000 void @DRAWBOB(ptr dereferenceable(2) nonnull noundef nocapture nofree "llrm.reads"="0:2" "llrm.writes"="0:2" %0) addrspace(1) "llrm-fp-eval"="x87-extended" nounwind nofree nosync norecurse {
b1:
  %1 = load i16, ptr %0
  br label %b5

b5:
  %2 = phi i16 [ %26, %b11 ], [ 0, %b1 ]
  %3 = phi i16 [ %1, %b1 ], [ %23, %b11 ]
  %4 = phi i16 [ 0, %b1 ], [ %25, %b11 ]
  %5 = add i16 %3, 288
  store i16 %5, ptr %0
  br label %b10

b6:
  ret void

b10:
  %6 = phi i16 [ %24, %b10 ], [ -64, %b5 ]
  %7 = phi i16 [ %5, %b5 ], [ %23, %b10 ]
  %8 = load i16, ptr @b$seg, !tbaa !2
  %9 = inttoptr i16 %8 to ptr addrspace(2)
  %10 = addrspacecast ptr addrspace(2) %9 to ptr addrspace(1)
  %11 = getelementptr i8, ptr addrspace(1) %10, i16 %7
  %12 = load volatile i8, ptr addrspace(1) %11
  %13 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"BOBSPRITE%", i16 2), !tbaa !2
  %14 = inttoptr i16 %13 to ptr addrspace(2), !llrm.descriptor !40
  %15 = addrspacecast ptr addrspace(2) %14 to ptr addrspace(1)
  %16 = getelementptr i8, ptr addrspace(1) %15, i16 %2
  %17 = getelementptr i8, ptr addrspace(1) %16, i16 %6
  %18 = getelementptr i8, ptr addrspace(1) %17, i16 64
  %19 = load i16, ptr addrspace(1) %18, !tbaa !10
  %20 = trunc i16 %19 to i8
  %21 = add i8 %12, %20
  store volatile i8 %21, ptr addrspace(1) %11
  %22 = load i16, ptr %0
  %23 = add i16 %22, 1
  store i16 %23, ptr %0
  %24 = add nsw i16 %6, 2
  %exitcond = icmp eq i16 %24, 0
  br i1 %exitcond, label %b11, label %b10

b11:
  %25 = add nuw nsw i16 %4, 1
  %26 = add nuw nsw i16 %2, 66
  %exitcond1 = icmp eq i16 %25, 32
  br i1 %exitcond1, label %b6, label %b5
}

define cc 1000 void @FRACLINE(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0, ptr dereferenceable(8) nonnull noundef nocapture nofree readonly "llrm.reads"="0:8" "llrm.writes"="" %1, ptr dereferenceable(8) nonnull noundef nocapture nofree readonly "llrm.reads"="0:8" "llrm.writes"="" %2, ptr dereferenceable(8) nonnull noundef nocapture nofree readonly "llrm.reads"="0:8" "llrm.writes"="" %3, ptr dereferenceable(8) nonnull noundef nocapture nofree readonly "llrm.reads"="0:8" "llrm.writes"="" %4, ptr dereferenceable(8) nonnull noundef nocapture nofree readonly "llrm.reads"="0:8" "llrm.writes"="" %5) addrspace(1) "llrm-fp-eval"="x87-extended" nounwind nofree nosync norecurse {
b1:
  %6 = load double, ptr %4
  %7 = load double, ptr %3
  %8 = fsub double %6, %7
  %9 = fdiv double %8, 1.600000e+02
  %10 = fpround double %9 to double
  %11 = load double, ptr %2
  %12 = load double, ptr %1
  %13 = fsub double %11, %12
  %14 = fdiv double %13, 1.600000e+02
  %15 = fpround double %14 to double
  %16 = load i16, ptr %0
  %17 = mul i16 %16, 320
  %18 = fmul double %10, 5.000000e-01
  %19 = fadd double %7, %18
  br label %b3

b3:
  %20 = phi double [ %19, %b1 ], [ %69, %b13 ]
  %21 = phi i16 [ 1, %b1 ], [ %68, %b13 ]
  %22 = phi double [ %12, %b1 ], [ %71, %b13 ]
  %23 = fpround double %20 to double
  %24 = load i16, ptr @b$seg, !tbaa !2
  %25 = inttoptr i16 %24 to ptr addrspace(2)
  %26 = addrspacecast ptr addrspace(2) %25 to ptr addrspace(1)
  %27 = getelementptr i8, ptr addrspace(1) %26, i16 %17
  %28 = getelementptr i8, ptr addrspace(1) %27, i16 %21
  %29 = getelementptr i8, ptr addrspace(1) %28, i16 -1
  %30 = load volatile i8, ptr addrspace(1) %29
  %31 = getelementptr i8, ptr addrspace(1) %28, i16 1
  %32 = load volatile i8, ptr addrspace(1) %31
  %33 = icmp eq i8 %30, %32
  %34 = icmp ne i8 %30, 0
  %35 = and i1 %34, %33
  br i1 %35, label %b7, label %36

36:
  %37 = load double, ptr %5
  br label %b9

38:
  %39 = trunc i16 %55 to i8
  br label %b7

b7:
  %40 = phi i8 [ %39, %38 ], [ %30, %b3 ]
  store volatile i8 %40, ptr addrspace(1) %28
  %exitcond = icmp eq i16 %21, 319
  br i1 %exitcond, label %b11, label %b13

b9:
  %41 = phi i16 [ %55, %b9 ], [ 0, %36 ]
  %42 = phi double [ %54, %b9 ], [ 0.000000e+00, %36 ]
  %43 = phi double [ %52, %b9 ], [ 0.000000e+00, %36 ]
  %44 = fmul double %42, %42
  %45 = fmul double %43, %43
  %46 = fsub double %44, %45
  %47 = fpround double %46 to double
  %48 = fmul double %42, %43
  %49 = fpround double %48 to double
  %50 = fadd double %49, %49
  %51 = fadd double %22, %50
  %52 = fpround double %51 to double
  %53 = fadd double %23, %47
  %54 = fpround double %53 to double
  %55 = add nuw nsw i16 %41, 1
  %56 = fmul double %54, %54
  %57 = fmul double %52, %52
  %58 = fadd double %56, %57
  %59 = fcmp oge double %58, %37
  %60 = icmp eq i16 %55, 255
  %61 = or i1 %60, %59
  br i1 %61, label %38, label %b9

b11:
  %62 = load double, ptr %3
  %63 = load double, ptr %4
  %64 = fadd double %62, %63
  %65 = fmul double %64, 5.000000e-01
  %66 = fpround double %65 to double
  %67 = load double, ptr %5
  br label %b16

b13:
  %68 = add nuw nsw i16 %21, 2
  %69 = fadd double %10, %23
  %70 = fadd double %22, %15
  %71 = fpround double %70 to double
  br label %b3

b16:
  %72 = phi i16 [ 0, %b11 ], [ %86, %b16 ]
  %73 = phi double [ 0.000000e+00, %b11 ], [ %85, %b16 ]
  %74 = phi double [ 0.000000e+00, %b11 ], [ %83, %b16 ]
  %75 = fmul double %73, %73
  %76 = fmul double %74, %74
  %77 = fsub double %75, %76
  %78 = fpround double %77 to double
  %79 = fmul double %73, %74
  %80 = fpround double %79 to double
  %81 = fadd double %80, %80
  %82 = fadd double %22, %81
  %83 = fpround double %82 to double
  %84 = fadd double %66, %78
  %85 = fpround double %84 to double
  %86 = add nuw nsw i16 %72, 1
  %87 = fmul double %85, %85
  %88 = fmul double %83, %83
  %89 = fadd double %87, %88
  %90 = fcmp oge double %89, %67
  %91 = icmp eq i16 %86, 255
  %92 = or i1 %91, %90
  br i1 %92, label %b17, label %b16

b17:
  %93 = trunc i16 %86 to i8
  %94 = load i16, ptr @b$seg, !tbaa !2
  %95 = inttoptr i16 %94 to ptr addrspace(2)
  %96 = addrspacecast ptr addrspace(2) %95 to ptr addrspace(1)
  %97 = getelementptr i8, ptr addrspace(1) %96, i16 %17
  %98 = getelementptr i8, ptr addrspace(1) %97, i16 160
  store volatile i8 %93, ptr addrspace(1) %98
  ret void
}

define cc 1000 void @FRACLINE2(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0, ptr dereferenceable(8) nonnull noundef nocapture nofree readonly "llrm.reads"="0:8" "llrm.writes"="" %1, ptr dereferenceable(8) nonnull noundef nocapture nofree readonly "llrm.reads"="0:8" "llrm.writes"="" %2, ptr dereferenceable(8) nonnull noundef nocapture nofree readonly "llrm.reads"="0:8" "llrm.writes"="" %3, ptr dereferenceable(8) nonnull noundef nocapture nofree readonly "llrm.reads"="0:8" "llrm.writes"="" %4, ptr dereferenceable(8) nonnull noundef nocapture nofree readonly "llrm.reads"="0:8" "llrm.writes"="" %5) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse {
b1:
  %6 = alloca [18 x i8]
  call void @llvm.memset.p0.i16(ptr align 2 %6, i8 0, i16 18, i1 false)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 320, i16 2, i16 257, ptr nonnull %6)
  %7 = load double, ptr %4
  %8 = load double, ptr %3
  %9 = fsub double %7, %8
  %10 = fdiv double %9, 3.200000e+02
  %11 = fpround double %10 to double
  %12 = load double, ptr %2
  %13 = load double, ptr %1
  %14 = fsub double %12, %13
  %15 = fdiv double %14, 3.200000e+02
  %16 = fpround double %15 to double
  %17 = load i16, ptr %0
  %18 = mul i16 %17, 320
  br label %b3

b3:
  %19 = phi double [ %8, %b1 ], [ %62, %b13 ]
  %20 = phi i16 [ 0, %b1 ], [ %60, %b13 ]
  %21 = phi double [ %13, %b1 ], [ %64, %b13 ]
  %22 = load i16, ptr @b$seg, !tbaa !2
  %23 = inttoptr i16 %22 to ptr addrspace(2)
  %24 = addrspacecast ptr addrspace(2) %23 to ptr addrspace(1)
  %25 = getelementptr i8, ptr addrspace(1) %24, i16 %20
  %26 = getelementptr i8, ptr addrspace(1) %25, i16 %18
  %27 = getelementptr i8, ptr addrspace(1) %26, i16 -320
  %28 = load volatile i8, ptr addrspace(1) %27
  %29 = getelementptr i8, ptr addrspace(1) %26, i16 320
  %30 = load volatile i8, ptr addrspace(1) %29
  %31 = icmp eq i8 %28, %30
  br i1 %31, label %b5, label %32

32:
  %33 = load double, ptr %5
  br label %b9

b5:
  %34 = getelementptr i8, ptr addrspace(1) %26, i16 -320
  %35 = load volatile i8, ptr addrspace(1) %34
  br label %b7

36:
  %37 = trunc i16 %53 to i8
  br label %b7

b7:
  %38 = phi i8 [ %35, %b5 ], [ %37, %36 ]
  store volatile i8 %38, ptr addrspace(1) %26
  %exitcond = icmp eq i16 %20, 319
  br i1 %exitcond, label %b11, label %b13

b9:
  %39 = phi i16 [ %53, %b9 ], [ 0, %32 ]
  %40 = phi double [ %52, %b9 ], [ 0.000000e+00, %32 ]
  %41 = phi double [ %50, %b9 ], [ 0.000000e+00, %32 ]
  %42 = fmul double %40, %40
  %43 = fmul double %41, %41
  %44 = fsub double %42, %43
  %45 = fpround double %44 to double
  %46 = fmul double %40, %41
  %47 = fpround double %46 to double
  %48 = fadd double %47, %47
  %49 = fadd double %21, %48
  %50 = fpround double %49 to double
  %51 = fadd double %19, %45
  %52 = fpround double %51 to double
  %53 = add nuw nsw i16 %39, 1
  %54 = fmul double %52, %52
  %55 = fmul double %50, %50
  %56 = fadd double %54, %55
  %57 = fcmp oge double %56, %33
  %58 = icmp eq i16 %53, 255
  %59 = or i1 %58, %57
  br i1 %59, label %36, label %b9

b11:
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %6)
  ret void

b13:
  %60 = add nuw nsw i16 %20, 1
  %61 = fadd double %19, %11
  %62 = fpround double %61 to double
  %63 = fadd double %21, %16
  %64 = fpround double %63 to double
  br label %b3
}

define cc 1000 void @FRACTALEFFECT(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  %1 = alloca double
  %2 = alloca double
  %3 = alloca double
  %4 = alloca double
  %5 = alloca double
  %6 = alloca double
  %7 = alloca double
  %8 = alloca i16
  %9 = alloca i16
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca i16
  %13 = alloca i16
  %14 = alloca i16
  %15 = alloca i16
  %16 = alloca [22 x i8]
  call void @llvm.memset.p0.i16(ptr align 2 %16, i8 0, i16 22, i1 false)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 160, i16 0, i16 100, i16 2, i16 258, ptr nonnull %16)
  %17 = load i16, ptr %0
  %18 = icmp slt i16 %17, 1
  br i1 %18, label %common.ret, label %19

19:
  br label %b5

b5:
  %20 = phi i16 [ %69, %b37 ], [ -100, %19 ]
  %21 = phi double [ %68, %b37 ], [ 1.000000e+00, %19 ]
  %22 = phi i16 [ %143, %b37 ], [ 1, %19 ]
  %23 = add i16 %20, 1
  %24 = add i16 %20, 2
  %25 = add i16 %20, 3
  %26 = sitofp i16 %20 to double
  %27 = fdiv double %26, %21
  %28 = fadd double %27, 0xBFE4322522DA415E
  %29 = fpround double %28 to double
  store double %29, ptr %1, !tbaa !2
  %30 = sitofp i16 %23 to double
  %31 = fdiv double %30, %21
  %32 = fadd double %31, 0xBFE4322522DA415E
  %33 = fpround double %32 to double
  store double %33, ptr %2, !tbaa !2
  %34 = sitofp i16 %24 to double
  %35 = fdiv double %34, %21
  %36 = fadd double %35, 0xBFE4322522DA415E
  %37 = fpround double %36 to double
  store double %37, ptr %3, !tbaa !2
  %38 = sitofp i16 %25 to double
  %39 = fdiv double %38, %21
  %40 = fadd double %39, 0xBFE4322522DA415E
  %41 = fpround double %40 to double
  store double %41, ptr %4, !tbaa !2
  %42 = fdiv double 1.600000e+02, %21
  %43 = fsub double 0xBFE27D77FB73608E, %42
  %44 = fpround double %43 to double
  store double %44, ptr %5, !tbaa !2
  %45 = fadd double %42, 0xBFE27D77FB73608E
  %46 = fpround double %45 to double
  store double %46, ptr %6, !tbaa !2
  %47 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"FRACTAL1%", i16 2), !tbaa !2
  %48 = inttoptr i16 %47 to ptr addrspace(2), !llrm.descriptor !41
  %49 = addrspacecast ptr addrspace(2) %48 to ptr addrspace(1)
  %50 = addrspacecast ptr addrspace(1) %49 to ptr addrspace(2)
  %51 = ptrtoint ptr addrspace(2) %50 to i16
  store i16 %51, ptr @b$seg, !tbaa !2
  store double 4.000000e+00, ptr %7, !tbaa !2
  %52 = add i16 %20, 100
  store i16 %52, ptr %8, !tbaa !2
  call cc 1000 addrspace(1) void @FRACLINE(ptr %8, ptr %1, ptr %1, ptr %5, ptr %6, ptr %7)
  %53 = add i16 %20, 102
  store i16 %53, ptr %9, !tbaa !2
  call cc 1000 addrspace(1) void @FRACLINE(ptr %9, ptr %3, ptr %3, ptr %5, ptr %6, ptr %7)
  %54 = add i16 %20, 101
  store i16 %54, ptr %10, !tbaa !2
  call cc 1000 addrspace(1) void @FRACLINE2(ptr %10, ptr %2, ptr %2, ptr %5, ptr %6, ptr %7)
  %55 = add i16 %20, 103
  store i16 %55, ptr %11, !tbaa !2
  call cc 1000 addrspace(1) void @FRACLINE2(ptr %11, ptr %4, ptr %4, ptr %5, ptr %6, ptr %7)
  %56 = add i16 %20, 4
  %57 = icmp sgt i16 %56, 99
  br i1 %57, label %b7, label %b9

common.ret:
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %16)
  ret void

b7:
  %58 = getelementptr inbounds i8, ptr %16, i16 2
  %59 = load i16, ptr %58, !tbaa !2
  %60 = inttoptr i16 %59 to ptr addrspace(2), !llrm.descriptor !41
  %61 = addrspacecast ptr addrspace(2) %60 to ptr addrspace(1)
  %62 = load i16, ptr @b$seg, !tbaa !2
  %63 = inttoptr i16 %62 to ptr addrspace(2)
  %64 = getelementptr i8, ptr addrspace(1) %61, i16 320
  br label %90

65:
  %66 = fmul double %21, 2.000000e+00
  %67 = fpround double %66 to double
  br label %b9

b9:
  %68 = phi double [ %21, %b5 ], [ %67, %65 ]
  %69 = phi i16 [ %56, %b5 ], [ -100, %65 ]
  %70 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"FRACTAL2%", i16 2), !tbaa !2
  %71 = inttoptr i16 %70 to ptr addrspace(2), !llrm.descriptor !41
  %72 = addrspacecast ptr addrspace(2) %71 to ptr addrspace(1)
  %73 = addrspacecast ptr addrspace(1) %72 to ptr addrspace(2)
  %74 = ptrtoint ptr addrspace(2) %73 to i16
  store i16 %74, ptr @b$seg, !tbaa !2
  %75 = urem i16 %22, 50
  %76 = uitofp nneg i16 %75 to float
  %77 = fmul float %76, 0x3FF99999A0000000
  %78 = call i16 @llvm.lrint.i16.f32(float %77)
  store i16 %78, ptr %12, !tbaa !2
  store i16 %75, ptr %13, !tbaa !2
  %79 = fsub float 3.200000e+02, %77
  %80 = call i16 @llvm.lrint.i16.f32(float %79)
  store i16 %80, ptr %14, !tbaa !2
  %81 = sub nuw nsw i16 200, %75
  store i16 %81, ptr %15, !tbaa !2
  call cc 1000 addrspace(1) void @RENDER(ptr %12, ptr %13, ptr %14, ptr %15)
  %82 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %83 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %82, ptr @$string8)
  %84 = icmp sgt i16 %83, 0
  br i1 %84, label %common.ret, label %b37

85:
  %86 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"FRACTAL2%", i16 2), !tbaa !2
  %87 = inttoptr i16 %86 to ptr addrspace(2), !llrm.descriptor !41
  %88 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"FRACTAL1%", i16 2), !tbaa !2
  %89 = inttoptr i16 %88 to ptr addrspace(2), !llrm.descriptor !41
  br label %b23

90:
  %91 = phi ptr addrspace(1) [ %106, %b19 ], [ %64, %b7 ]
  %92 = phi i16 [ 16080, %b7 ], [ %103, %b19 ]
  %93 = phi i16 [ 0, %b7 ], [ %105, %b19 ]
  %94 = add i16 %92, 160
  br label %b18

b18:
  %95 = phi i16 [ %104, %b18 ], [ -320, %90 ]
  %96 = phi i16 [ %103, %b18 ], [ %94, %90 ]
  %97 = addrspacecast ptr addrspace(2) %63 to ptr addrspace(1)
  %98 = getelementptr i8, ptr addrspace(1) %91, i16 %95
  %99 = getelementptr i8, ptr addrspace(1) %97, i16 %96
  %100 = getelementptr i8, ptr addrspace(1) %99, i16 -160
  %101 = load volatile i8, ptr addrspace(1) %100
  %102 = zext i8 %101 to i16
  store i16 %102, ptr addrspace(1) %98, !tbaa !12
  %103 = add i16 %96, 1
  %104 = add nsw i16 %95, 2
  %exitcond = icmp eq i16 %104, 0
  br i1 %exitcond, label %b19, label %b18

b19:
  %105 = add nuw nsw i16 %93, 1
  %106 = getelementptr i8, ptr addrspace(1) %91, i16 322
  %exitcond1 = icmp eq i16 %105, 100
  br i1 %exitcond1, label %85, label %90

b23:
  %107 = phi i16 [ %115, %b23 ], [ 0, %85 ]
  %108 = phi i16 [ %114, %b23 ], [ 32001, %85 ]
  %109 = addrspacecast ptr addrspace(2) %89 to ptr addrspace(1)
  %110 = addrspacecast ptr addrspace(2) %87 to ptr addrspace(1)
  %111 = getelementptr i8, ptr addrspace(1) %110, i16 %107
  %112 = getelementptr i8, ptr addrspace(1) %109, i16 %107
  %113 = load i16, ptr addrspace(1) %112, !tbaa !14
  store i16 %113, ptr addrspace(1) %111, !tbaa !16
  store i16 0, ptr addrspace(1) %112, !tbaa !14
  %114 = add nsw i16 %108, -1
  %115 = add nuw i16 %107, 2
  %exitcond2 = icmp eq i16 %114, 0
  br i1 %exitcond2, label %116, label %b23

116:
  br label %117

117:
  %118 = phi i16 [ 0, %116 ], [ %140, %b34 ]
  %119 = phi i16 [ 0, %116 ], [ %139, %b34 ]
  %120 = phi i16 [ %138, %b34 ], [ 0, %116 ]
  br label %b33

b33:
  %121 = phi i16 [ %137, %b33 ], [ -320, %117 ]
  %122 = getelementptr inbounds i8, ptr %16, i16 2
  %123 = load i16, ptr %122, !tbaa !2
  %124 = inttoptr i16 %123 to ptr addrspace(2), !llrm.descriptor !41
  %125 = addrspacecast ptr addrspace(2) %124 to ptr addrspace(1)
  %126 = getelementptr i8, ptr addrspace(1) %125, i16 %119
  %127 = getelementptr i8, ptr addrspace(1) %126, i16 %121
  %128 = getelementptr i8, ptr addrspace(1) %127, i16 320
  %129 = load i16, ptr addrspace(1) %128, !tbaa !12
  %130 = trunc i16 %129 to i8
  %131 = load i16, ptr @b$seg, !tbaa !2
  %132 = inttoptr i16 %131 to ptr addrspace(2)
  %133 = addrspacecast ptr addrspace(2) %132 to ptr addrspace(1)
  %134 = getelementptr i8, ptr addrspace(1) %133, i16 %118
  %135 = getelementptr i8, ptr addrspace(1) %134, i16 %121
  %136 = getelementptr i8, ptr addrspace(1) %135, i16 320
  store volatile i8 %130, ptr addrspace(1) %136
  %137 = add nsw i16 %121, 2
  %exitcond3 = icmp eq i16 %137, 0
  br i1 %exitcond3, label %b34, label %b33

b34:
  %138 = add nuw nsw i16 %120, 1
  %139 = add nuw nsw i16 %119, 322
  %140 = add nuw i16 %118, 640
  %exitcond4 = icmp eq i16 %138, 100
  br i1 %exitcond4, label %65, label %117

b37:
  %141 = load i16, ptr @"TOTALFRAMECOUNT%", !tbaa !2
  %142 = add i16 %141, 1
  store i16 %142, ptr @"TOTALFRAMECOUNT%", !tbaa !2
  %143 = add nuw i16 %22, 1
  %144 = icmp eq i16 %22, %17
  br i1 %144, label %common.ret, label %b5
}

define cc 1000 void @OHCANADA(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse {
b1:
  %1 = alloca i16
  br label %b5

b5:
  %2 = phi i16 [ 0, %b1 ], [ %3, %b5 ]
  %tmp1 = trunc i16 %2 to i8
  tail call void @llrm.ia16.out.i8(i16 968, i8 %tmp1) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 63) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 63) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 63) memory(inaccessiblemem: readwrite)
  %3 = add nuw nsw i16 %2, 1
  %exitcond = icmp eq i16 %3, 256
  br i1 %exitcond, label %b6, label %b5

b6:
  store i16 -24576, ptr @b$seg, !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$BLOD(ptr @$string9, i16 0, i16 1)
  br label %b10

b10:
  %4 = phi i16 [ 0, %b6 ], [ %7, %b10 ]
  %tmp = trunc i16 %4 to i8
  tail call void @llrm.ia16.out.i8(i16 968, i8 %tmp) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 63) memory(inaccessiblemem: readwrite)
  %5 = lshr i16 %4, 2
  %6 = trunc nuw nsw i16 %5 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %6) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 %6) memory(inaccessiblemem: readwrite)
  %7 = add nuw nsw i16 %4, 1
  %exitcond1 = icmp eq i16 %7, 256
  br i1 %exitcond1, label %b11, label %b10

b11:
  store i16 256, ptr %1, !tbaa !2
  call cc 1000 addrspace(1) void @UNWHITEFADE(ptr %1)
  %8 = load i16, ptr @"TOTALFRAMECOUNT%", !tbaa !2
  %9 = add i16 %8, 16
  store i16 %9, ptr @"TOTALFRAMECOUNT%", !tbaa !2
  %10 = load i16, ptr %0
  %11 = icmp slt i16 %10, 1
  br i1 %11, label %common.ret, label %12

12:
  %13 = add i16 %10, -1
  br label %b15

b15:
  %14 = phi i16 [ %13, %12 ], [ %math, %b15 ]
  %15 = load i16, ptr @"TOTALFRAMECOUNT%", !tbaa !2
  %16 = add i16 %15, 1
  store i16 %16, ptr @"TOTALFRAMECOUNT%", !tbaa !2
  %17 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %18 = tail call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %17, ptr @$string10)
  %19 = icmp sgt i16 %18, 0
  %20 = call { i16, i1 } @llvm.usub.with.overflow.i16(i16 %14, i16 1)
  %math = extractvalue { i16, i1 } %20, 0
  %ov = extractvalue { i16, i1 } %20, 1
  %or.cond = select i1 %19, i1 true, i1 %ov
  br i1 %or.cond, label %common.ret, label %b15

common.ret:
  ret void
}

define cc 1000 void @PLASMA(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  %1 = alloca i16
  %2 = alloca [76 x i8]
  %3 = getelementptr inbounds nuw i8, ptr %2, i16 18
  %4 = getelementptr inbounds nuw i8, ptr %2, i16 36
  %5 = getelementptr inbounds nuw i8, ptr %2, i16 38
  %6 = getelementptr inbounds nuw i8, ptr %2, i16 54
  call void @llvm.memset.p0.i16(ptr align 2 %2, i8 0, i16 76, i1 false)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 320, i16 2, i16 257, ptr nonnull %2)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 320, i16 2, i16 257, ptr nonnull %3)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 512, i16 2, i16 257, ptr nonnull %4)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 128, i16 0, i16 128, i16 2, i16 258, ptr nonnull %6)
  store i16 -24576, ptr @b$seg, !tbaa !2
  %7 = load i16, ptr %5, !tbaa !2
  %8 = inttoptr i16 %7 to ptr addrspace(2), !llrm.descriptor !42
  br label %b5

b5:
  %9 = phi i16 [ %27, %b8 ], [ -1026, %b1 ]
  %10 = phi i16 [ 0, %b1 ], [ %26, %b8 ]
  %11 = uitofp nneg i16 %10 to float
  %12 = fmul float %11, 0x40091EB860000000
  %13 = fmul float %12, 3.906250e-03
  %14 = call float @llvm.fabs.f32(float %13)
  %15 = fcmp ogt float %14, 0x41E0000000000000
  br i1 %15, label %b7, label %b8, !prof !37

b6:
  store i16 1, ptr %1, !tbaa !2
  %16 = load i16, ptr %0, !tbaa !6
  %17 = icmp slt i16 %16, 1
  br i1 %17, label %common.ret, label %18

18:
  br label %28

b7:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b8:
  %19 = addrspacecast ptr addrspace(2) %8 to ptr addrspace(1)
  %20 = call float @llvm.sin.f32(float %13)
  %21 = fmul float %20, 3.200000e+01
  %22 = fadd float %21, 3.200000e+01
  %23 = call i16 @llvm.lrint.i16.f32(float %22)
  %24 = getelementptr i8, ptr addrspace(1) %19, i16 %9
  %25 = getelementptr i8, ptr addrspace(1) %24, i16 1026
  store i16 %23, ptr addrspace(1) %25, !tbaa !18
  %26 = add nuw nsw i16 %10, 1
  %27 = add nsw i16 %9, 2
  %exitcond = icmp eq i16 %27, 0
  br i1 %exitcond, label %b6, label %b5

28:
  %29 = phi i16 [ 14, %18 ], [ %198, %b46 ]
  %30 = phi i16 [ 10, %18 ], [ %197, %b46 ]
  %31 = phi i16 [ 746, %18 ], [ %196, %b46 ]
  %32 = phi i16 [ 2, %18 ], [ %195, %b46 ]
  %33 = phi i16 [ 20, %18 ], [ %194, %b46 ]
  %34 = phi i16 [ %193, %b46 ], [ 1, %18 ]
  %35 = getelementptr inbounds i8, ptr %2, i16 2
  %36 = load i16, ptr %35, !tbaa !2
  %37 = inttoptr i16 %36 to ptr addrspace(2), !llrm.descriptor !42
  %38 = getelementptr inbounds i8, ptr %2, i16 38
  %39 = load i16, ptr %38, !tbaa !2
  %40 = inttoptr i16 %39 to ptr addrspace(2), !llrm.descriptor !42
  br label %b17

common.ret:
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %6)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %4)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %2)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %3)
  ret void

41:
  %42 = mul i16 %34, 5
  %43 = mul i16 %34, 11
  %44 = getelementptr inbounds i8, ptr %2, i16 56
  %45 = load i16, ptr %44, !tbaa !2
  %46 = inttoptr i16 %45 to ptr addrspace(2), !llrm.descriptor !42
  %47 = addrspacecast ptr addrspace(2) %46 to ptr addrspace(1)
  %48 = getelementptr i8, ptr addrspace(1) %47, i16 258
  br label %b22

b17:
  %49 = phi i16 [ %65, %b17 ], [ %33, %28 ]
  %50 = phi i16 [ %64, %b17 ], [ -642, %28 ]
  %51 = addrspacecast ptr addrspace(2) %40 to ptr addrspace(1)
  %52 = addrspacecast ptr addrspace(2) %37 to ptr addrspace(1)
  %53 = getelementptr i8, ptr addrspace(1) %52, i16 %50
  %54 = getelementptr i8, ptr addrspace(1) %53, i16 642
  %55 = add i16 %32, %50
  %56 = add i16 %55, 642
  %57 = and i16 %56, 1022
  %58 = getelementptr i8, ptr addrspace(1) %51, i16 %57
  %59 = load i16, ptr addrspace(1) %58, !tbaa !18
  %60 = and i16 %49, 1022
  %61 = getelementptr i8, ptr addrspace(1) %51, i16 %60
  %62 = load i16, ptr addrspace(1) %61, !tbaa !18
  %63 = add i16 %62, %59
  store i16 %63, ptr addrspace(1) %54, !tbaa !20
  %64 = add nsw i16 %50, 2
  %65 = add i16 %49, 6
  %exitcond1 = icmp eq i16 %64, 0
  br i1 %exitcond1, label %41, label %b17

66:
  %67 = getelementptr inbounds i8, ptr %2, i16 20
  %68 = load i16, ptr %67, !tbaa !2
  %69 = inttoptr i16 %68 to ptr addrspace(2), !llrm.descriptor !42
  br label %b32

b22:
  %70 = phi ptr addrspace(1) [ %96, %b28 ], [ %48, %41 ]
  %71 = phi i16 [ 0, %41 ], [ %95, %b28 ]
  %72 = addrspacecast ptr addrspace(2) %40 to ptr addrspace(1)
  %73 = mul nuw nsw i16 %71, 7
  %74 = add i16 %73, %42
  %75 = shl i16 %74, 1
  %76 = and i16 %75, 1022
  %77 = getelementptr i8, ptr addrspace(1) %72, i16 %76
  %78 = load i16, ptr addrspace(1) %77, !tbaa !18
  %79 = mul nuw nsw i16 %71, 14
  %80 = add i16 %79, %43
  %81 = shl i16 %80, 1
  %82 = add i16 %81, 814
  %83 = and i16 %82, 1022
  %84 = getelementptr i8, ptr addrspace(1) %72, i16 %83
  %85 = load i16, ptr addrspace(1) %84, !tbaa !18
  %86 = add i16 %85, %78
  br label %b27

b27:
  %87 = phi i16 [ %94, %b27 ], [ -258, %b22 ]
  %88 = addrspacecast ptr addrspace(2) %37 to ptr addrspace(1)
  %89 = getelementptr i8, ptr addrspace(1) %70, i16 %87
  %90 = getelementptr i8, ptr addrspace(1) %88, i16 %87
  %91 = getelementptr i8, ptr addrspace(1) %90, i16 258
  %92 = load i16, ptr addrspace(1) %91, !tbaa !20
  %93 = add i16 %86, %92
  store i16 %93, ptr addrspace(1) %89, !tbaa !22
  %94 = add nsw i16 %87, 2
  %exitcond2 = icmp eq i16 %94, 0
  br i1 %exitcond2, label %b28, label %b27

b28:
  %95 = add nuw nsw i16 %71, 1
  %96 = getelementptr i8, ptr addrspace(1) %70, i16 258
  %exitcond3 = icmp eq i16 %95, 129
  br i1 %exitcond3, label %66, label %b22

97:
  %98 = mul i16 %34, 6
  %99 = shl i16 %34, 3
  %100 = mul i16 %34, 23
  %101 = load i16, ptr @b$seg, !tbaa !2
  %102 = inttoptr i16 %101 to ptr addrspace(2)
  br label %b37

b32:
  %103 = phi i16 [ %131, %b32 ], [ %29, %66 ]
  %104 = phi i16 [ %130, %b32 ], [ %33, %66 ]
  %105 = phi i16 [ %129, %b32 ], [ %30, %66 ]
  %106 = phi i16 [ %128, %b32 ], [ %31, %66 ]
  %107 = phi i16 [ %127, %b32 ], [ 0, %66 ]
  %108 = addrspacecast ptr addrspace(2) %69 to ptr addrspace(1)
  %109 = addrspacecast ptr addrspace(2) %40 to ptr addrspace(1)
  %110 = addrspacecast ptr addrspace(2) %37 to ptr addrspace(1)
  %111 = getelementptr i8, ptr addrspace(1) %110, i16 %107
  %112 = and i16 %103, 1022
  %113 = getelementptr i8, ptr addrspace(1) %109, i16 %112
  %114 = load i16, ptr addrspace(1) %113, !tbaa !18
  %115 = and i16 %104, 1022
  %116 = getelementptr i8, ptr addrspace(1) %109, i16 %115
  %117 = load i16, ptr addrspace(1) %116, !tbaa !18
  %118 = add i16 %117, %114
  store i16 %118, ptr addrspace(1) %111, !tbaa !20
  %119 = getelementptr i8, ptr addrspace(1) %108, i16 %107
  %120 = and i16 %105, 1022
  %121 = getelementptr i8, ptr addrspace(1) %109, i16 %120
  %122 = load i16, ptr addrspace(1) %121, !tbaa !18
  %123 = and i16 %106, 1022
  %124 = getelementptr i8, ptr addrspace(1) %109, i16 %123
  %125 = load i16, ptr addrspace(1) %124, !tbaa !18
  %126 = add i16 %125, %122
  store i16 %126, ptr addrspace(1) %119, !tbaa !24
  %127 = add nuw nsw i16 %107, 2
  %128 = add i16 %106, 18
  %129 = add i16 %105, 8
  %130 = add i16 %104, 6
  %131 = add i16 %103, 22
  %exitcond4 = icmp eq i16 %127, 642
  br i1 %exitcond4, label %97, label %b32

b37:
  %132 = phi i16 [ 0, %97 ], [ %190, %b43 ]
  %133 = phi i16 [ 0, %97 ], [ %192, %b43 ]
  %134 = addrspacecast ptr addrspace(2) %40 to ptr addrspace(1)
  %135 = mul nuw nsw i16 %133, 11
  %136 = add i16 %135, %98
  %137 = shl i16 %136, 1
  %138 = and i16 %137, 1022
  %139 = getelementptr i8, ptr addrspace(1) %134, i16 %138
  %140 = load i16, ptr addrspace(1) %139, !tbaa !18
  %141 = mul nuw nsw i16 %133, 14
  %142 = add i16 %141, %43
  %143 = shl i16 %142, 1
  %144 = add i16 %143, 814
  %145 = and i16 %144, 1022
  %146 = getelementptr i8, ptr addrspace(1) %134, i16 %145
  %147 = load i16, ptr addrspace(1) %146, !tbaa !18
  %148 = add i16 %147, %140
  %149 = mul nuw nsw i16 %133, 18
  %150 = add i16 %149, %99
  %151 = and i16 %150, 1022
  %152 = getelementptr i8, ptr addrspace(1) %134, i16 %151
  %153 = load i16, ptr addrspace(1) %152, !tbaa !18
  %154 = mul nuw nsw i16 %133, 17
  %155 = add i16 %154, %100
  %156 = shl i16 %155, 1
  %157 = add i16 %156, 814
  %158 = and i16 %157, 1022
  %159 = getelementptr i8, ptr addrspace(1) %134, i16 %158
  %160 = load i16, ptr addrspace(1) %159, !tbaa !18
  %161 = add i16 %160, %153
  br label %b42

b38:
  call cc 1000 addrspace(1) void @UPDPALPLASMA(ptr %1)
  %162 = load i16, ptr @"TOTALFRAMECOUNT%", !tbaa !2
  %163 = add i16 %162, 1
  store i16 %163, ptr @"TOTALFRAMECOUNT%", !tbaa !2
  %164 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %165 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %164, ptr @$string13)
  %166 = icmp sgt i16 %165, 0
  br i1 %166, label %common.ret, label %b46

b42:
  %167 = phi i16 [ %191, %b42 ], [ -640, %b37 ]
  %168 = phi i16 [ %132, %b37 ], [ %190, %b42 ]
  %169 = addrspacecast ptr addrspace(2) %102 to ptr addrspace(1)
  %170 = addrspacecast ptr addrspace(2) %69 to ptr addrspace(1)
  %171 = addrspacecast ptr addrspace(2) %46 to ptr addrspace(1)
  %172 = addrspacecast ptr addrspace(2) %37 to ptr addrspace(1)
  %173 = getelementptr i8, ptr addrspace(1) %172, i16 %167
  %174 = getelementptr i8, ptr addrspace(1) %173, i16 640
  %175 = load i16, ptr addrspace(1) %174, !tbaa !20
  %176 = add i16 %148, %175
  %177 = and i16 %176, 127
  %178 = getelementptr i8, ptr addrspace(1) %170, i16 %167
  %179 = getelementptr i8, ptr addrspace(1) %178, i16 640
  %180 = load i16, ptr addrspace(1) %179, !tbaa !24
  %181 = add i16 %161, %180
  %182 = and i16 %181, 127
  %183 = mul nuw nsw i16 %182, 129
  %184 = add nuw nsw i16 %183, %177
  %185 = shl nuw i16 %184, 1
  %186 = getelementptr i8, ptr addrspace(1) %171, i16 %185
  %187 = load i16, ptr addrspace(1) %186, !tbaa !22
  %188 = trunc i16 %187 to i8
  %189 = getelementptr i8, ptr addrspace(1) %169, i16 %168
  store volatile i8 %188, ptr addrspace(1) %189, !tbaa !8
  %190 = add i16 %168, 1
  %191 = add nsw i16 %167, 2
  %exitcond5 = icmp eq i16 %191, 0
  br i1 %exitcond5, label %b43, label %b42

b43:
  %192 = add nuw nsw i16 %133, 1
  %exitcond6 = icmp eq i16 %192, 200
  br i1 %exitcond6, label %b38, label %b37

b46:
  %193 = add nuw i16 %34, 1
  store i16 %193, ptr %1, !tbaa !2
  %194 = add i16 %33, 14
  %195 = add i16 %32, 2
  %196 = add i16 %31, 4
  %197 = add i16 %30, 10
  %198 = add i16 %29, 14
  %199 = icmp eq i16 %34, %16
  br i1 %199, label %common.ret, label %28
}

define cc 1000 void @RENDER(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %1, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %2, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %3) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  %4 = alloca [22 x i8]
  %5 = getelementptr inbounds nuw i8, ptr %4, i16 2
  call void @llvm.memset.p0.i16(ptr align 2 %4, i8 0, i16 22, i1 false)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 160, i16 0, i16 100, i16 2, i16 258, ptr nonnull %4)
  %6 = load i16, ptr %3, !tbaa !6
  %7 = load i16, ptr %1, !tbaa !6
  %8 = sub i16 %6, %7
  %9 = load i16, ptr %2, !tbaa !6
  %10 = load i16, ptr %0, !tbaa !6
  %11 = sub i16 %9, %10
  %12 = sdiv i16 %8, 100
  %13 = sdiv i16 %11, 160
  %14 = srem i16 %11, 160
  %15 = srem i16 %8, 100
  %16 = load i16, ptr %5, !tbaa !2
  %17 = inttoptr i16 %16 to ptr addrspace(2), !llrm.descriptor !43
  %18 = addrspacecast ptr addrspace(2) %17 to ptr addrspace(1)
  %19 = load i16, ptr @b$seg, !tbaa !2
  %20 = inttoptr i16 %19 to ptr addrspace(2)
  %21 = getelementptr i8, ptr addrspace(1) %18, i16 320
  br label %b5

b5:
  %22 = phi ptr addrspace(1) [ %51, %b17 ], [ %21, %b1 ]
  %23 = phi i16 [ 0, %b1 ], [ %48, %b17 ]
  %24 = phi i16 [ %7, %b1 ], [ %49, %b17 ]
  %25 = phi i16 [ 0, %b1 ], [ %50, %b17 ]
  %26 = addrspacecast ptr addrspace(2) %20 to ptr addrspace(1)
  %27 = load i16, ptr %0, !tbaa !6
  %28 = mul i16 %24, 320
  %invariant.gep = getelementptr i8, ptr addrspace(1) %26, i16 %28
  br label %b10

b10:
  %29 = phi i16 [ %44, %b14 ], [ -320, %b5 ]
  %30 = phi i16 [ %27, %b5 ], [ %43, %b14 ]
  %31 = phi i16 [ 0, %b5 ], [ %41, %b14 ]
  %32 = getelementptr i8, ptr addrspace(1) %22, i16 %29
  %gep = getelementptr i8, ptr addrspace(1) %invariant.gep, i16 %30
  %33 = load volatile i8, ptr addrspace(1) %gep
  %34 = zext i8 %33 to i16
  store i16 %34, ptr addrspace(1) %32, !tbaa !26
  %35 = add i16 %31, %14
  %36 = icmp sgt i16 %35, 160
  br i1 %36, label %b12, label %b14

b11:
  %37 = add i16 %23, %15
  %38 = icmp sgt i16 %37, 100
  br i1 %38, label %b15, label %b17

b12:
  %39 = add nsw i16 %35, -160
  %40 = add i16 %30, 1
  br label %b14

b14:
  %41 = phi i16 [ %39, %b12 ], [ %35, %b10 ]
  %42 = phi i16 [ %40, %b12 ], [ %30, %b10 ]
  %43 = add i16 %42, %13
  %44 = add nsw i16 %29, 2
  %exitcond = icmp eq i16 %44, 0
  br i1 %exitcond, label %b11, label %b10

b15:
  %45 = add nsw i16 %37, -100
  %46 = add i16 %24, 1
  br label %b17

b17:
  %47 = phi i16 [ %46, %b15 ], [ %24, %b11 ]
  %48 = phi i16 [ %45, %b15 ], [ %37, %b11 ]
  %49 = add i16 %47, %12
  %50 = add nuw nsw i16 %25, 1
  %51 = getelementptr i8, ptr addrspace(1) %22, i16 322
  %exitcond1 = icmp eq i16 %50, 100
  br i1 %exitcond1, label %52, label %b5

52:
  %53 = addrspacecast ptr addrspace(2) %17 to ptr addrspace(1)
  %54 = getelementptr i8, ptr addrspace(1) addrspacecast (ptr addrspace(2) inttoptr (i16 -24576 to ptr addrspace(2)) to ptr addrspace(1)), i16 16240
  br label %55

55:
  %56 = phi ptr addrspace(1) [ %53, %52 ], [ %73, %b27 ]
  %57 = phi ptr addrspace(1) [ %54, %52 ], [ %72, %b27 ]
  %58 = phi i16 [ %71, %b27 ], [ 0, %52 ]
  br label %b26

b22:
  %59 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"FRACTAL2%", i16 2), !tbaa !2
  %60 = inttoptr i16 %59 to ptr addrspace(2), !llrm.descriptor !43
  %61 = addrspacecast ptr addrspace(2) %60 to ptr addrspace(1)
  %62 = addrspacecast ptr addrspace(1) %61 to ptr addrspace(2)
  %63 = ptrtoint ptr addrspace(2) %62 to i16
  store i16 %63, ptr @b$seg, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %4)
  ret void

b26:
  %64 = phi ptr addrspace(1) [ %70, %b26 ], [ %56, %55 ]
  %65 = phi i16 [ %math, %b26 ], [ -160, %55 ]
  %66 = load i16, ptr addrspace(1) %64, !tbaa !26
  %67 = trunc i16 %66 to i8
  %68 = getelementptr i8, ptr addrspace(1) %57, i16 %65
  store volatile i8 %67, ptr addrspace(1) %68, !tbaa !8
  %69 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %65, i16 1)
  %math = extractvalue { i16, i1 } %69, 0
  %ov = extractvalue { i16, i1 } %69, 1
  %70 = getelementptr i8, ptr addrspace(1) %64, i16 2
  br i1 %ov, label %b27, label %b26

b27:
  %71 = add nuw nsw i16 %58, 1
  %72 = getelementptr i8, ptr addrspace(1) %57, i16 320
  %73 = getelementptr i8, ptr addrspace(1) %56, i16 322
  %exitcond3 = icmp eq i16 %71, 100
  br i1 %exitcond3, label %b22, label %55
}

define cc 1000 void @SHADEBOBEFFECT(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse {
b1:
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca [18 x i8]
  call void @llvm.memset.p0.i16(ptr align 2 %3, i8 0, i16 18, i1 false)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 4096, i16 2, i16 257, ptr nonnull %3)
  store i16 -24576, ptr @b$seg, !tbaa !2
  %4 = load i16, ptr %0
  %5 = icmp slt i16 %4, 1
  br i1 %5, label %b6, label %6

6:
  %7 = sub i16 0, %4
  br label %b5

b5:
  %8 = phi i16 [ %72, %b23 ], [ 0, %6 ]
  %9 = phi i16 [ %73, %b23 ], [ 1, %6 ]
  %10 = shl i16 %8, 1
  %11 = getelementptr inbounds i8, ptr %3, i16 2
  %12 = load i16, ptr %11, !tbaa !2
  %13 = inttoptr i16 %12 to ptr addrspace(2), !llrm.descriptor !44
  %14 = addrspacecast ptr addrspace(2) %13 to ptr addrspace(1)
  %15 = getelementptr i8, ptr addrspace(1) %14, i16 %10
  %16 = load i16, ptr addrspace(1) %15, !tbaa !28
  store i16 %16, ptr %1, !tbaa !2
  call cc 1000 addrspace(1) void @UNDRAWBOB(ptr %1)
  %17 = uitofp nneg i16 %9 to float
  %18 = fdiv float %17, 7.100000e+01
  %19 = call float @llvm.fabs.f32(float %18)
  %20 = fcmp ogt float %19, 0x41E0000000000000
  br i1 %20, label %b7, label %b8, !prof !37

common.ret:
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %3)
  ret void

b6:
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %3)
  br label %common.ret

b7:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b8:
  %21 = fdiv float %17, 4.700000e+01
  %22 = fadd float %21, 2.000000e+00
  %23 = call float @llvm.fabs.f32(float %22)
  %24 = fcmp ogt float %23, 0x41E0000000000000
  br i1 %24, label %b9, label %b10, !prof !37

b9:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b10:
  %25 = fdiv float %17, 9.100000e+01
  %26 = fadd float %25, 7.000000e+00
  %27 = call float @llvm.fabs.f32(float %26)
  %28 = fcmp ogt float %27, 0x41E0000000000000
  br i1 %28, label %b11, label %b12, !prof !37

b11:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b12:
  %29 = call float @llvm.sin.f32(float %18)
  %30 = call float @llvm.cos.f32(float %22)
  %31 = fadd float %29, %30
  %32 = call float @llvm.cos.f32(float %26)
  %33 = fadd float %32, %31
  %34 = fmul float %33, 4.800000e+01
  %35 = fadd float %34, 1.600000e+02
  %36 = call i16 @llvm.lrint.i16.f32(float %35)
  %37 = fdiv float %17, 4.900000e+01
  %38 = fadd float %37, 3.000000e+00
  %39 = call float @llvm.fabs.f32(float %38)
  %40 = fcmp ogt float %39, 0x41E0000000000000
  br i1 %40, label %b13, label %b14, !prof !37

b13:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b14:
  %41 = fdiv float %17, 4.100000e+01
  %42 = fadd float %41, 2.000000e+00
  %43 = call float @llvm.fabs.f32(float %42)
  %44 = fcmp ogt float %43, 0x41E0000000000000
  br i1 %44, label %b15, label %b16, !prof !37

b15:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b16:
  %45 = fdiv float %17, 9.700000e+01
  %46 = fadd float %45, 7.000000e+00
  %47 = call float @llvm.fabs.f32(float %46)
  %48 = fcmp ogt float %47, 0x41E0000000000000
  br i1 %48, label %b17, label %b18, !prof !37

b17:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b18:
  %49 = call float @llvm.cos.f32(float %38)
  %50 = call float @llvm.sin.f32(float %42)
  %51 = fadd float %49, %50
  %52 = call float @llvm.sin.f32(float %46)
  %53 = fadd float %52, %51
  %54 = fmul float %53, 2.800000e+01
  %55 = fadd float %54, 1.000000e+02
  %56 = call i16 @llvm.lrint.i16.f32(float %55)
  %57 = getelementptr inbounds i8, ptr %3, i16 2
  %58 = load i16, ptr %57, !tbaa !2
  %59 = inttoptr i16 %58 to ptr addrspace(2), !llrm.descriptor !44
  %60 = addrspacecast ptr addrspace(2) %59 to ptr addrspace(1)
  %61 = getelementptr i8, ptr addrspace(1) %60, i16 %10
  %62 = mul i16 %56, 320
  %63 = add i16 %62, %36
  store i16 %63, ptr addrspace(1) %61, !tbaa !28
  store i16 %63, ptr %2, !tbaa !2
  call cc 1000 addrspace(1) void @DRAWBOB(ptr %2)
  %64 = load i16, ptr @"TOTALFRAMECOUNT%", !tbaa !2
  %65 = add i16 %64, 1
  store i16 %65, ptr @"TOTALFRAMECOUNT%", !tbaa !2
  %66 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %67 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %66, ptr @$string14)
  %68 = icmp sgt i16 %67, 0
  br i1 %68, label %common.ret, label %b23

b23:
  %69 = add i16 %8, 1
  %70 = lshr i16 %9, 1
  %71 = add nuw nsw i16 %70, 1
  %72 = srem i16 %69, %71
  %73 = add nuw i16 %9, 1
  %74 = add i16 %7, %73
  %75 = icmp eq i16 %74, 1
  br i1 %75, label %b6, label %b5
}

define cc 1000 void @UNDRAWBOB(ptr dereferenceable(2) nonnull noundef nocapture nofree "llrm.reads"="0:2" "llrm.writes"="0:2" %0) addrspace(1) "llrm-fp-eval"="x87-extended" nounwind nofree nosync norecurse {
b1:
  %1 = load i16, ptr %0
  br label %b5

b5:
  %2 = phi i16 [ %26, %b11 ], [ 0, %b1 ]
  %3 = phi i16 [ %1, %b1 ], [ %23, %b11 ]
  %4 = phi i16 [ 0, %b1 ], [ %25, %b11 ]
  %5 = add i16 %3, 288
  store i16 %5, ptr %0
  br label %b10

b6:
  ret void

b10:
  %6 = phi i16 [ %24, %b10 ], [ -64, %b5 ]
  %7 = phi i16 [ %5, %b5 ], [ %23, %b10 ]
  %8 = load i16, ptr @b$seg, !tbaa !2
  %9 = inttoptr i16 %8 to ptr addrspace(2)
  %10 = addrspacecast ptr addrspace(2) %9 to ptr addrspace(1)
  %11 = getelementptr i8, ptr addrspace(1) %10, i16 %7
  %12 = load volatile i8, ptr addrspace(1) %11
  %13 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"BOBSPRITE%", i16 2), !tbaa !2
  %14 = inttoptr i16 %13 to ptr addrspace(2), !llrm.descriptor !45
  %15 = addrspacecast ptr addrspace(2) %14 to ptr addrspace(1)
  %16 = getelementptr i8, ptr addrspace(1) %15, i16 %2
  %17 = getelementptr i8, ptr addrspace(1) %16, i16 %6
  %18 = getelementptr i8, ptr addrspace(1) %17, i16 64
  %19 = load i16, ptr addrspace(1) %18, !tbaa !10
  %20 = trunc i16 %19 to i8
  %21 = sub i8 %12, %20
  store volatile i8 %21, ptr addrspace(1) %11
  %22 = load i16, ptr %0
  %23 = add i16 %22, 1
  store i16 %23, ptr %0
  %24 = add nsw i16 %6, 2
  %exitcond = icmp eq i16 %24, 0
  br i1 %exitcond, label %b11, label %b10

b11:
  %25 = add nuw nsw i16 %4, 1
  %26 = add nuw nsw i16 %2, 66
  %exitcond1 = icmp eq i16 %25, 32
  br i1 %exitcond1, label %b6, label %b5
}

define cc 1000 void @UNWHITEFADE(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  %1 = alloca [22 x i8]
  %2 = getelementptr inbounds nuw i8, ptr %1, i16 2
  call void @llvm.memset.p0.i16(ptr align 2 %1, i8 0, i16 22, i1 false)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 256, i16 0, i16 3, i16 2, i16 258, ptr nonnull %1)
  %3 = load i16, ptr %2, !tbaa !2
  %4 = inttoptr i16 %3 to ptr addrspace(2), !llrm.descriptor !46
  br label %b5

b5:
  %5 = phi i8 [ %21, %b5 ], [ 0, %b1 ]
  %6 = phi i16 [ %20, %b5 ], [ -512, %b1 ]
  %7 = addrspacecast ptr addrspace(2) %4 to ptr addrspace(1)
  call void @llrm.ia16.out.i8(i16 967, i8 %5) memory(inaccessiblemem: readwrite)
  %8 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %9 = zext i8 %8 to i16
  %10 = getelementptr i8, ptr addrspace(1) %7, i16 %6
  %11 = getelementptr i8, ptr addrspace(1) %10, i16 512
  store i16 %9, ptr addrspace(1) %11, !tbaa !30
  %12 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %13 = zext i8 %12 to i16
  %14 = getelementptr i8, ptr addrspace(1) %7, i16 %6
  %15 = getelementptr i8, ptr addrspace(1) %14, i16 1026
  store i16 %13, ptr addrspace(1) %15, !tbaa !30
  %16 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %17 = zext i8 %16 to i16
  %18 = getelementptr i8, ptr addrspace(1) %7, i16 %6
  %19 = getelementptr i8, ptr addrspace(1) %18, i16 1540
  store i16 %17, ptr addrspace(1) %19, !tbaa !30
  %20 = add nsw i16 %6, 2
  %21 = add i8 %5, 1
  %exitcond = icmp eq i16 %20, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  %22 = load i16, ptr %0
  %23 = icmp slt i16 %22, 0
  br i1 %23, label %b11, label %24

24:
  %promoted = load i16, ptr @"TOTALFRAMECOUNT%", align 2
  %25 = uitofp nneg i16 %22 to float
  br label %b10

b10:
  %IV.S. = phi float [ 0.000000e+00, %24 ], [ %IV.S.next., %b16 ]
  %26 = phi i16 [ 0, %24 ], [ %63, %b16 ]
  %27 = fdiv float %IV.S., %25
  %28 = fpround float %27 to float
  %29 = fsub float 1.000000e+00, %28
  %30 = fmul float %29, 6.300000e+01
  br label %b15

31:
  %32 = add i16 %22, %promoted
  %33 = add i16 %32, 1
  store i16 %33, ptr @"TOTALFRAMECOUNT%", align 2, !tbaa !2
  br label %b11

b11:
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %1)
  ret void

b15:
  %34 = phi i8 [ %62, %b15 ], [ 0, %b10 ]
  %35 = phi i16 [ %61, %b15 ], [ -512, %b10 ]
  %36 = addrspacecast ptr addrspace(2) %4 to ptr addrspace(1)
  call void @llrm.ia16.out.i8(i16 968, i8 %34) memory(inaccessiblemem: readwrite)
  %37 = getelementptr i8, ptr addrspace(1) %36, i16 %35
  %38 = getelementptr i8, ptr addrspace(1) %37, i16 512
  %39 = load i16, ptr addrspace(1) %38, !tbaa !30
  %40 = sitofp i16 %39 to float
  %41 = fmul float %28, %40
  %42 = fadd float %30, %41
  %43 = call i16 @llvm.lrint.i16.f32(float %42)
  %44 = trunc i16 %43 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %44) memory(inaccessiblemem: readwrite)
  %45 = getelementptr i8, ptr addrspace(1) %36, i16 %35
  %46 = getelementptr i8, ptr addrspace(1) %45, i16 1026
  %47 = load i16, ptr addrspace(1) %46, !tbaa !30
  %48 = sitofp i16 %47 to float
  %49 = fmul float %28, %48
  %50 = fadd float %30, %49
  %51 = call i16 @llvm.lrint.i16.f32(float %50)
  %52 = trunc i16 %51 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %52) memory(inaccessiblemem: readwrite)
  %53 = getelementptr i8, ptr addrspace(1) %36, i16 %35
  %54 = getelementptr i8, ptr addrspace(1) %53, i16 1540
  %55 = load i16, ptr addrspace(1) %54, !tbaa !30
  %56 = sitofp i16 %55 to float
  %57 = fmul float %28, %56
  %58 = fadd float %30, %57
  %59 = call i16 @llvm.lrint.i16.f32(float %58)
  %60 = trunc i16 %59 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %60) memory(inaccessiblemem: readwrite)
  %61 = add nsw i16 %35, 2
  %62 = add i8 %34, 1
  %exitcond1 = icmp eq i16 %61, 0
  br i1 %exitcond1, label %b16, label %b15

b16:
  %IV.S.next. = fadd float %IV.S., 1.000000e+00
  %63 = add nuw i16 %26, 1
  %64 = icmp eq i16 %26, %22
  br i1 %64, label %31, label %b10
}

define cc 1000 void @UPDPALPLASMA(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse {
b1:
  %1 = load i16, ptr %0
  %2 = sitofp i16 %1 to float
  %3 = fmul float %2, 0x3F5719F800000000
  %4 = fpext float %3 to double
  %5 = fmul float %2, 0x3F8CE07600000000
  %6 = fpext float %5 to double
  %7 = fmul float %2, 0x3F8BDA5120000000
  %8 = fpext float %7 to double
  br label %b5

b5:
  %9 = phi i16 [ 0, %b1 ], [ %38, %b12 ]
  %tmp = trunc i16 %9 to i8
  tail call void @llrm.ia16.out.i8(i16 968, i8 %tmp) memory(inaccessiblemem: readwrite)
  %10 = uitofp nneg i16 %9 to double
  %11 = fmul double %10, 0x400921FB54442D18
  %12 = fmul double %11, 7.812500e-03
  %13 = fadd double %12, %4
  %14 = tail call double @llvm.fabs.f64(double %13)
  %15 = fcmp ogt double %14, 0x41E0000000000000
  br i1 %15, label %b7, label %b8, !prof !37

b6:
  ret void

b7:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b8:
  %16 = tail call double @llvm.cos.f64(double %13)
  %17 = fmul double %16, 3.100000e+01
  %18 = fsub double 3.200000e+01, %17
  %19 = tail call i16 @llvm.lrint.i16.f64(double %18)
  %20 = trunc i16 %19 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %20) memory(inaccessiblemem: readwrite)
  %21 = fadd double %12, %6
  %22 = tail call double @llvm.fabs.f64(double %21)
  %23 = fcmp ogt double %22, 0x41E0000000000000
  br i1 %23, label %b9, label %b10, !prof !37

b9:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b10:
  %24 = tail call double @llvm.cos.f64(double %21)
  %25 = fmul double %24, 3.100000e+01
  %26 = fsub double 3.200000e+01, %25
  %27 = tail call i16 @llvm.lrint.i16.f64(double %26)
  %28 = trunc i16 %27 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %28) memory(inaccessiblemem: readwrite)
  %29 = fmul double %11, 1.562500e-02
  %30 = fadd double %29, %8
  %31 = tail call double @llvm.fabs.f64(double %30)
  %32 = fcmp ogt double %31, 0x41E0000000000000
  br i1 %32, label %b11, label %b12, !prof !37

b11:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b12:
  %33 = tail call double @llvm.cos.f64(double %30)
  %34 = fmul double %33, 3.100000e+01
  %35 = fsub double 3.200000e+01, %34
  %36 = tail call i16 @llvm.lrint.i16.f64(double %35)
  %37 = trunc i16 %36 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %37) memory(inaccessiblemem: readwrite)
  %38 = add nuw nsw i16 %9, 1
  %exitcond = icmp eq i16 %38, 256
  br i1 %exitcond, label %b6, label %b5
}

define cc 1000 void @WHITEFADE(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  %1 = alloca [22 x i8]
  %2 = getelementptr inbounds nuw i8, ptr %1, i16 2
  call void @llvm.memset.p0.i16(ptr align 2 %1, i8 0, i16 22, i1 false)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 256, i16 0, i16 3, i16 2, i16 258, ptr nonnull %1)
  %3 = load i16, ptr %2, !tbaa !2
  %4 = inttoptr i16 %3 to ptr addrspace(2), !llrm.descriptor !47
  br label %b5

b5:
  %5 = phi i8 [ %21, %b5 ], [ 0, %b1 ]
  %6 = phi i16 [ %20, %b5 ], [ -512, %b1 ]
  %7 = addrspacecast ptr addrspace(2) %4 to ptr addrspace(1)
  call void @llrm.ia16.out.i8(i16 967, i8 %5) memory(inaccessiblemem: readwrite)
  %8 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %9 = zext i8 %8 to i16
  %10 = getelementptr i8, ptr addrspace(1) %7, i16 %6
  %11 = getelementptr i8, ptr addrspace(1) %10, i16 512
  store i16 %9, ptr addrspace(1) %11, !tbaa !32
  %12 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %13 = zext i8 %12 to i16
  %14 = getelementptr i8, ptr addrspace(1) %7, i16 %6
  %15 = getelementptr i8, ptr addrspace(1) %14, i16 1026
  store i16 %13, ptr addrspace(1) %15, !tbaa !32
  %16 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %17 = zext i8 %16 to i16
  %18 = getelementptr i8, ptr addrspace(1) %7, i16 %6
  %19 = getelementptr i8, ptr addrspace(1) %18, i16 1540
  store i16 %17, ptr addrspace(1) %19, !tbaa !32
  %20 = add nsw i16 %6, 2
  %21 = add i8 %5, 1
  %exitcond = icmp eq i16 %20, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  %22 = load i16, ptr %0
  %23 = icmp sgt i16 %22, -1
  br i1 %23, label %24, label %b11

24:
  %promoted = load i16, ptr @"TOTALFRAMECOUNT%", align 2
  %25 = uitofp nneg i16 %22 to float
  br label %b10

b10:
  %26 = phi i16 [ %22, %24 ], [ %math, %b16 ]
  %27 = uitofp nneg i16 %26 to float
  %28 = fdiv float %27, %25
  %29 = fpround float %28 to float
  %30 = fsub float 1.000000e+00, %29
  %31 = fmul float %30, 6.300000e+01
  br label %b15

32:
  %33 = add i16 %22, %promoted
  %34 = add i16 %33, 1
  store i16 %34, ptr @"TOTALFRAMECOUNT%", align 2, !tbaa !2
  br label %b11

b11:
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %1)
  ret void

b15:
  %35 = phi i8 [ %63, %b15 ], [ 0, %b10 ]
  %36 = phi i16 [ %62, %b15 ], [ -512, %b10 ]
  %37 = addrspacecast ptr addrspace(2) %4 to ptr addrspace(1)
  call void @llrm.ia16.out.i8(i16 968, i8 %35) memory(inaccessiblemem: readwrite)
  %38 = getelementptr i8, ptr addrspace(1) %37, i16 %36
  %39 = getelementptr i8, ptr addrspace(1) %38, i16 512
  %40 = load i16, ptr addrspace(1) %39, !tbaa !32
  %41 = sitofp i16 %40 to float
  %42 = fmul float %29, %41
  %43 = fadd float %31, %42
  %44 = call i16 @llvm.lrint.i16.f32(float %43)
  %45 = trunc i16 %44 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %45) memory(inaccessiblemem: readwrite)
  %46 = getelementptr i8, ptr addrspace(1) %37, i16 %36
  %47 = getelementptr i8, ptr addrspace(1) %46, i16 1026
  %48 = load i16, ptr addrspace(1) %47, !tbaa !32
  %49 = sitofp i16 %48 to float
  %50 = fmul float %29, %49
  %51 = fadd float %31, %50
  %52 = call i16 @llvm.lrint.i16.f32(float %51)
  %53 = trunc i16 %52 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %53) memory(inaccessiblemem: readwrite)
  %54 = getelementptr i8, ptr addrspace(1) %37, i16 %36
  %55 = getelementptr i8, ptr addrspace(1) %54, i16 1540
  %56 = load i16, ptr addrspace(1) %55, !tbaa !32
  %57 = sitofp i16 %56 to float
  %58 = fmul float %29, %57
  %59 = fadd float %31, %58
  %60 = call i16 @llvm.lrint.i16.f32(float %59)
  %61 = trunc i16 %60 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %61) memory(inaccessiblemem: readwrite)
  %62 = add nsw i16 %36, 2
  %63 = add i8 %35, 1
  %exitcond1 = icmp eq i16 %62, 0
  br i1 %exitcond1, label %b16, label %b15

b16:
  %64 = call { i16, i1 } @llvm.usub.with.overflow.i16(i16 %26, i16 1)
  %math = extractvalue { i16, i1 } %64, 0
  %ov = extractvalue { i16, i1 } %64, 1
  br i1 %ov, label %32, label %b10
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
  %20 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string20, ptr %19)
  %21 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %20, ptr @$string21)
  call cc 1000 addrspace(1) void @llrm.qb.B$BSAV(ptr %21, i16 0, i16 -1536)
  call cc 1000 addrspace(1) void @llrm.qb.B$DSG0()
  call void @llrm.ia16.out.i8(i16 967, i8 0) memory(inaccessiblemem: readwrite)
  %22 = getelementptr inbounds i8, ptr %3, i16 2
  %23 = load i16, ptr %22, !tbaa !2
  %24 = inttoptr i16 %23 to ptr addrspace(2), !llrm.descriptor !48
  br label %b10

b10:
  %25 = phi i16 [ %31, %b10 ], [ -1536, %b6 ]
  %26 = addrspacecast ptr addrspace(2) %24 to ptr addrspace(1)
  %27 = getelementptr i8, ptr addrspace(1) %26, i16 %25
  %28 = getelementptr i8, ptr addrspace(1) %27, i16 1536
  %29 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %30 = zext i8 %29 to i16
  store i16 %30, ptr addrspace(1) %28, !tbaa !34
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
  %39 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string22, ptr %38)
  %40 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %39, ptr @$string23)
  %41 = getelementptr inbounds i8, ptr %3, i16 2
  %42 = load i16, ptr %41, !tbaa !2
  %43 = inttoptr i16 %42 to ptr addrspace(2), !llrm.descriptor !48
  %44 = addrspacecast ptr addrspace(2) %43 to ptr addrspace(1)
  %45 = ptrtoint ptr addrspace(1) %44 to i32
  %46 = trunc i32 %45 to i16
  call cc 1000 addrspace(1) void @llrm.qb.B$BSAV(ptr %40, i16 %46, i16 1536)
  %47 = load i16, ptr %33, !tbaa !2
  %48 = inttoptr i16 %47 to ptr addrspace(2), !llrm.descriptor !48
  %49 = addrspacecast ptr addrspace(2) %48 to ptr addrspace(1)
  %50 = load i32, ptr @"BENCHHI&", align 4, !tbaa !2
  store i32 %50, ptr addrspace(1) %49, !tbaa !36
  %51 = getelementptr i8, ptr addrspace(1) %49, i16 4
  %52 = load i32, ptr @"BENCHLO&", align 4, !tbaa !2
  store i32 %52, ptr addrspace(1) %51, !tbaa !36
  %53 = getelementptr i8, ptr addrspace(1) %49, i16 8
  %54 = load i32, ptr %1, !tbaa !2
  store i32 %54, ptr addrspace(1) %53, !tbaa !36
  %55 = getelementptr i8, ptr addrspace(1) %49, i16 12
  %56 = load i32, ptr %2, !tbaa !2
  store i32 %56, ptr addrspace(1) %55, !tbaa !36
  %57 = getelementptr i8, ptr addrspace(1) %49, i16 16
  store i32 %14, ptr addrspace(1) %57, !tbaa !36
  %58 = getelementptr i8, ptr addrspace(1) %49, i16 20
  store i32 %12, ptr addrspace(1) %58, !tbaa !36
  %59 = addrspacecast ptr addrspace(1) %49 to ptr addrspace(2)
  %60 = ptrtoint ptr addrspace(2) %59 to i16
  store i16 %60, ptr @b$seg, !tbaa !2
  %61 = load i16, ptr %0
  %62 = call cc 1000 addrspace(1) ptr @llrm.qb.B$STI2(i16 %61)
  %63 = call cc 1000 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %62)
  %64 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string24, ptr %63)
  %65 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %64, ptr @$string25)
  %66 = load i16, ptr %33, !tbaa !2
  %67 = inttoptr i16 %66 to ptr addrspace(2), !llrm.descriptor !48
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

declare cc 1000 void @llrm.qb.B$CSCN(i16, i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$DDIM(i16, i16, i16, i16, ptr) addrspace(1) nocallback

declare void @llrm.ia16.out.i8(i16, i8) nocallback nofree nounwind willreturn memory(readwrite)

declare cc 1000 ptr @llrm.qb.B$TIMR() addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$ERAS(ptr nocapture noretain) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$SCLS(i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$CEND() addrspace(1) nocallback nounwind noreturn

declare float @llvm.sqrt.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.lrint.i16.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 ptr @llrm.qb.B$INKY() addrspace(1) nocallback

declare cc 1000 i16 @llrm.qb.B$SCMP(ptr, ptr) addrspace(1) threeway nocallback nounwind flagsresult

declare cc 1000 void @llrm.qb.B$BLOD(ptr, i16, i16) addrspace(1) nocallback

declare float @llvm.fabs.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) nocallback noreturn

declare float @llvm.sin.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare float @llvm.cos.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i8 @llrm.ia16.in.i8(i16) nocallback nofree nounwind willreturn memory(readwrite)

declare double @llvm.fabs.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare double @llvm.cos.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.lrint.i16.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @TSCSNAP(ptr, ptr) addrspace(1)

declare cc 1000 ptr @llrm.qb.B$STI2(i16) addrspace(1) nocallback

declare cc 1000 ptr @llrm.qb.B$LTRM(ptr) addrspace(1) nocallback

declare cc 1000 ptr @llrm.qb.B$SCAT(ptr, ptr) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$BSAV(ptr, i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$DSG0() addrspace(1) nocallback nounwind

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare i16 @llvm.smax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare { i16, i1 } @llvm.uadd.with.overflow.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare { i16, i1 } @llvm.usub.with.overflow.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
!13 = !{!"allocation.2", !3, i64 0}
!14 = !{!13, !13, i64 0}
!15 = !{!"allocation.3", !3, i64 0}
!16 = !{!15, !15, i64 0}
!17 = !{!"allocation.4", !3, i64 0}
!18 = !{!17, !17, i64 0}
!19 = !{!"allocation.5", !3, i64 0}
!20 = !{!19, !19, i64 0}
!21 = !{!"allocation.6", !3, i64 0}
!22 = !{!21, !21, i64 0}
!23 = !{!"allocation.7", !3, i64 0}
!24 = !{!23, !23, i64 0}
!25 = !{!"allocation.8", !3, i64 0}
!26 = !{!25, !25, i64 0}
!27 = !{!"allocation.9", !3, i64 0}
!28 = !{!27, !27, i64 0}
!29 = !{!"allocation.10", !3, i64 0}
!30 = !{!29, !29, i64 0}
!31 = !{!"allocation.11", !3, i64 0}
!32 = !{!31, !31, i64 0}
!33 = !{!"allocation.12", !3, i64 0}
!34 = !{!33, !33, i64 0}
!35 = !{!"allocation.13", !3, i64 0}
!36 = !{!35, !35, i64 0}
!37 = !{!"branch_weights", i32 1, i32 1048575}
!38 = !{!"branch_weights", i32 1048575, i32 1}
!39 = !{}
!40 = !{}
!41 = !{}
!42 = !{}
!43 = !{}
!44 = !{}
!45 = !{}
!46 = !{}
!47 = !{}
!48 = !{}
!49 = !{!"branch_weights", i32 1, i32 1048575}
!50 = !{!"branch_weights", i32 1, i32 1048575}
!51 = !{!"branch_weights", i32 1, i32 1048574}
