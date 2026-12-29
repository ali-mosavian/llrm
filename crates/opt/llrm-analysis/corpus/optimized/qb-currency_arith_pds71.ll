target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"A@" = internal unnamed_addr global [1 x i64] zeroinitializer, align 4
@"B@" = internal unnamed_addr global [1 x i64] zeroinitializer, align 4
@"I%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$arguments$9 = internal unnamed_addr global [702 x i8] zeroinitializer
@$string19 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string19, i16 4), [4 x i8] c"err\00" }>

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" noreturn personality ptr addrspace(1) @llrm.qb.personality {
b7:
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  store i64 15000, ptr @"A@", align 4, !tbaa !2
  store i64 22500, ptr @"B@", align 4, !tbaa !2
  %0 = fdiv double 1.000000e+00, 1.000000e+04
  %1 = fmul double %0, 0x3BF0000000000000
  %2 = fcmp ogt double %1, 5.000000e-01
  %3 = fcmp olt double %1, -5.000000e-01
  %4 = or i1 %2, %3
  %5 = select i1 %4, i64 -9223372036854775808, i64 0
  br label %b8

b8:
  %6 = phi i64 [ %151, %landing ], [ 37500, %b7 ]
  %7 = phi i64 [ %152, %landing ], [ 37500, %b7 ]
  %8 = phi i64 [ %153, %landing ], [ 37500, %b7 ]
  %9 = phi i64 [ %154, %landing ], [ 37500, %b7 ]
  store i64 %9, ptr @$arguments$9, align 16, !tbaa !2
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %9)
          to label %b9 unwind label %landing

b9:
  %10 = phi i64 [ %6, %b8 ], [ %151, %landing ]
  %11 = phi i64 [ %7, %b8 ], [ %152, %landing ]
  %12 = phi i64 [ %8, %b8 ], [ %153, %landing ]
  %13 = phi i64 [ %9, %b8 ], [ %154, %landing ]
  %14 = load i64, ptr @"A@", align 4, !tbaa !2
  %15 = load i64, ptr @"B@", align 4, !tbaa !2
  %16 = sub i64 %14, %15
  %17 = xor i64 %15, %14
  %18 = xor i64 %16, %14
  %19 = and i64 %18, %17
  %20 = icmp slt i64 %19, 0
  br i1 %20, label %b10, label %b12, !prof !9

b10:
  store i16 2, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %160 unwind label %landing

b12:
  %21 = phi i64 [ %16, %b9 ], [ %151, %landing ]
  store i64 %21, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 8), align 8, !tbaa !2
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %21)
          to label %b13 unwind label %landing

b13:
  %22 = load i64, ptr @"A@", align 4, !tbaa !2
  %23 = load i64, ptr @"B@", align 4, !tbaa !2
  %24 = sdiv i64 %22, 10000
  %25 = mul nsw i64 %24, -10000
  %26 = add i64 %25, %22
  %27 = sdiv i64 %23, 10000
  %28 = mul nsw i64 %27, -10000
  %29 = add i64 %28, %23
  %30 = mul i64 %24, %23
  %31 = mul i64 %26, %27
  %32 = add i64 %31, %30
  %33 = mul i64 %29, %26
  %34 = sdiv i64 %33, 10000
  %35 = mul nsw i64 %34, -10000
  %36 = add i64 %35, %33
  %37 = icmp slt i64 %36, 0
  %38 = ashr i64 %36, 63
  %39 = add nsw i64 %38, %34
  store i64 %39, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 24), align 8, !tbaa !2
  %40 = add nsw i64 %36, 10000
  %41 = select i1 %37, i64 %40, i64 %36
  store i64 %41, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 32), align 16, !tbaa !2
  %42 = add i64 %32, %39
  %43 = trunc i64 %42 to i1
  %44 = icmp sgt i64 %41, 5000
  %45 = icmp eq i64 %41, 5000
  %46 = and i1 %45, %43
  %47 = or i1 %44, %46
  %48 = zext i1 %47 to i64
  %49 = add i64 %42, %48
  store i64 %49, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 40), align 8, !tbaa !2
  %50 = sitofp i64 %22 to double
  %51 = sitofp i64 %23 to double
  %52 = fmul double %50, %51
  %53 = fdiv double %52, 1.000000e+04
  %54 = sitofp i64 %49 to double
  %55 = fsub double %53, %54
  %56 = fmul double %55, 0x3BF0000000000000
  %57 = fcmp ogt double %56, 5.000000e-01
  %58 = fcmp olt double %56, -5.000000e-01
  %59 = or i1 %57, %58
  %60 = select i1 %59, i64 -9223372036854775808, i64 %49
  store i64 %60, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 48), align 16, !tbaa !2
  store i64 %60, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 16), align 16, !tbaa !2
  store i64 %60, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 56), align 8, !tbaa !2
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %60)
          to label %b27 unwind label %landing

b27:
  %61 = load i64, ptr @"A@", align 4, !tbaa !2
  %62 = load i64, ptr @"B@", align 4, !tbaa !2
  %63 = sitofp i64 %61 to double
  %64 = fdiv double %63, 1.000000e+04
  %65 = sitofp i64 %62 to double
  %66 = fdiv double %65, 1.000000e+04
  %67 = fdiv double %64, %66
  %68 = fpext double %67 to x86_fp80
  %69 = fmul x86_fp80 %68, 1.000000e+04
  %70 = call i64 @llvm.lrint.i64.f80(x86_fp80 %69)
  store i64 %70, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 64), align 16, !tbaa !2
  store i16 6, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %70)
          to label %b29 unwind label %landing

b29:
  store i64 1, ptr @"A@", align 4, !tbaa !2
  store i64 5000, ptr @"B@", align 4, !tbaa !2
  store i64 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 80), align 16, !tbaa !2
  store i64 5000, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 88), align 8, !tbaa !2
  store i64 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 72), align 8, !tbaa !2
  call void @llvm.memset.p0.i16(ptr align 16 getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 96), i8 0, i16 24, i1 false)
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 0)
          to label %b45 unwind label %landing

b45:
  store i64 3, ptr @"A@", align 4, !tbaa !2
  store i64 5000, ptr @"B@", align 4, !tbaa !2
  store i64 1, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 128), align 16, !tbaa !2
  store i64 5000, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 136), align 8, !tbaa !2
  store i64 2, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 144), align 16, !tbaa !2
  store i64 2, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 152), align 8, !tbaa !2
  store i64 2, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 120), align 8, !tbaa !2
  store i64 2, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 160), align 16, !tbaa !2
  store i16 10, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 2)
          to label %b61 unwind label %landing

b61:
  store i64 -1, ptr @"A@", align 4, !tbaa !2
  store i64 5000, ptr @"B@", align 4, !tbaa !2
  store i64 -1, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 176), align 16, !tbaa !2
  store i64 5000, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 184), align 8, !tbaa !2
  store i64 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 168), align 8, !tbaa !2
  call void @llvm.memset.p0.i16(ptr align 16 getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 192), i8 0, i16 24, i1 false)
  store i16 12, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 0)
          to label %b77 unwind label %landing

b77:
  store i64 -3, ptr @"A@", align 4, !tbaa !2
  store i64 5000, ptr @"B@", align 4, !tbaa !2
  store i64 -2, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 224), align 16, !tbaa !2
  store i64 5000, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 232), align 8, !tbaa !2
  store i64 -2, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 240), align 16, !tbaa !2
  store i64 -2, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 248), align 8, !tbaa !2
  store i64 -2, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 216), align 8, !tbaa !2
  store i64 -2, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 256), align 16, !tbaa !2
  store i16 14, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 -2)
          to label %b93 unwind label %landing

b93:
  store i64 1, ptr @"A@", align 4, !tbaa !2
  store i64 1, ptr @"B@", align 4, !tbaa !2
  store i64 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 272), align 16, !tbaa !2
  store i64 1, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 280), align 8, !tbaa !2
  store i64 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 288), align 16, !tbaa !2
  store i64 %5, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 296), align 8, !tbaa !2
  store i64 %5, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 264), align 8, !tbaa !2
  store i64 %5, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 304), align 16, !tbaa !2
  store i16 16, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %5)
          to label %b112 unwind label %landing

b112:
  %71 = phi i64 [ %151, %landing ], [ %5, %b93 ]
  %72 = phi i64 [ %152, %landing ], [ %5, %b93 ]
  %73 = phi i64 [ %153, %landing ], [ %5, %b93 ]
  %74 = phi i64 [ %154, %landing ], [ %5, %b93 ]
  store i64 9223372036854775807, ptr @"A@", align 4, !tbaa !2
  store i64 10000, ptr @"B@", align 4, !tbaa !2
  store i16 17, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %161 unwind label %landing

b114:
  store i64 %152, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 312), align 8, !tbaa !2
  store i16 18, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %152)
          to label %b126 unwind label %landing

b126:
  store i64 9223372036854775807, ptr @"A@", align 4, !tbaa !2
  store i64 20000, ptr @"B@", align 4, !tbaa !2
  call void @llvm.memset.p0.i16(ptr align 8 getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 328), i8 0, i16 16, i1 false)
  store i64 -2, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 344), align 8, !tbaa !2
  %75 = fadd double 0x43F0000000000000, 2.000000e+00
  %76 = fmul double %75, 0x3BF0000000000000
  %77 = fcmp ogt double %76, 5.000000e-01
  %78 = fcmp olt double %76, -5.000000e-01
  %79 = or i1 %77, %78
  %80 = select i1 %79, i64 -9223372036854775808, i64 -2
  store i64 %80, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 352), align 16, !tbaa !2
  store i64 %80, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 320), align 16, !tbaa !2
  store i64 %80, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 360), align 8, !tbaa !2
  store i16 20, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %80)
          to label %b131 unwind label %landing

b131:
  store i64 9223372036854775807, ptr @"A@", align 4, !tbaa !2
  store i64 10001, ptr @"B@", align 4, !tbaa !2
  store i64 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 376), align 8, !tbaa !2
  store i64 5807, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 384), align 16, !tbaa !2
  store i64 -9222449699651090331, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 392), align 8, !tbaa !2
  %81 = fdiv double 0x44B3888000000000, 1.000000e+04
  %82 = fadd double %81, 0x43DFFF2E48E8A71E
  %83 = fmul double %82, 0x3BF0000000000000
  %84 = fcmp ogt double %83, 5.000000e-01
  %85 = fcmp olt double %83, -5.000000e-01
  %86 = or i1 %84, %85
  %87 = select i1 %86, i64 -9223372036854775808, i64 -9222449699651090331
  store i64 %87, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 400), align 16, !tbaa !2
  store i64 %87, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 368), align 16, !tbaa !2
  store i64 %87, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 408), align 8, !tbaa !2
  store i16 22, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %87)
          to label %b150 unwind label %landing

b150:
  %88 = phi i64 [ %151, %landing ], [ %87, %b131 ]
  %89 = phi i64 [ %152, %landing ], [ %87, %b131 ]
  %90 = phi i64 [ %153, %landing ], [ %87, %b131 ]
  %91 = phi i64 [ %154, %landing ], [ %87, %b131 ]
  store i64 -9223372036854775807, ptr @"A@", align 4, !tbaa !2
  store i64 10000, ptr @"B@", align 4, !tbaa !2
  store i16 23, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %162 unwind label %landing

b152:
  store i64 %153, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 416), align 16, !tbaa !2
  store i16 24, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %153)
          to label %b164 unwind label %landing

b164:
  store i64 10000000000, ptr @"A@", align 4, !tbaa !2
  store i64 10000000000, ptr @"B@", align 4, !tbaa !2
  call void @llvm.memset.p0.i16(ptr align 16 getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 432), i8 0, i16 16, i1 false)
  store i64 10000000000000000, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 448), align 16, !tbaa !2
  store i64 10000000000000000, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 456), align 8, !tbaa !2
  store i64 10000000000000000, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 424), align 8, !tbaa !2
  store i64 10000000000000000, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 464), align 16, !tbaa !2
  store i16 26, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 10000000000000000)
          to label %b180 unwind label %landing

b180:
  store i64 10000000000, ptr @"A@", align 4, !tbaa !2
  store i64 100000000000, ptr @"B@", align 4, !tbaa !2
  call void @llvm.memset.p0.i16(ptr align 16 getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 480), i8 0, i16 16, i1 false)
  store i64 100000000000000000, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 496), align 16, !tbaa !2
  store i64 100000000000000000, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 504), align 8, !tbaa !2
  store i64 100000000000000000, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 472), align 8, !tbaa !2
  store i64 100000000000000000, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 512), align 16, !tbaa !2
  store i16 28, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 100000000000000000)
          to label %b185 unwind label %landing

b185:
  store i64 50000, ptr @"A@", align 4, !tbaa !2
  store i64 0, ptr @"B@", align 4, !tbaa !2
  %92 = tail call i64 @llvm.lrint.i64.f80(x86_fp80 0xK7FFF8000000000000000)
  store i64 %92, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 520), align 8, !tbaa !2
  store i16 29, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %92)
          to label %b189 unwind label %landing

b189:
  %93 = phi i64 [ %92, %b185 ], [ %151, %landing ]
  %94 = phi i64 [ %92, %b185 ], [ %152, %landing ]
  %95 = phi i64 [ %92, %b185 ], [ %153, %landing ]
  %96 = phi i64 [ %92, %b185 ], [ %154, %landing ]
  %97 = load i64, ptr @"A@", align 4, !tbaa !2
  %98 = add i64 %97, 10000
  %99 = xor i64 %97, -1
  %100 = and i64 %98, %99
  %101 = icmp slt i64 %100, 0
  br i1 %101, label %b190, label %b191, !prof !9

b190:
  store i16 30, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %223 unwind label %landing

b191:
  store i64 %98, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 528), align 16, !tbaa !2
  store i16 30, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSCY(i64 %98)
          to label %163 unwind label %landing

b218:
  %102 = phi i64 [ %93, %221 ], [ %151, %landing ]
  %103 = phi i64 [ %94, %221 ], [ %152, %landing ]
  %104 = phi i64 [ %95, %221 ], [ %153, %landing ]
  %105 = phi i64 [ %96, %221 ], [ %154, %landing ]
  %106 = load i64, ptr @"A@", align 4, !tbaa !2
  %107 = load i64, ptr @"B@", align 4, !tbaa !2
  %108 = icmp slt i64 %106, %107
  %109 = sext i1 %108 to i16
  store i16 31, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %109)
          to label %224 unwind label %landing

b219:
  %110 = phi i64 [ %102, %244 ], [ %151, %landing ]
  %111 = phi i64 [ %103, %244 ], [ %152, %landing ]
  %112 = phi i64 [ %104, %244 ], [ %153, %landing ]
  %113 = phi i64 [ %105, %244 ], [ %154, %landing ]
  store i64 15000, ptr @"A@", align 4, !tbaa !2
  store i64 15000, ptr @"B@", align 4, !tbaa !2
  store i16 32, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 0)
          to label %249 unwind label %landing

b222:
  %114 = phi i64 [ %110, %254 ], [ %151, %landing ]
  %115 = phi i64 [ %111, %254 ], [ %152, %landing ]
  %116 = phi i64 [ %112, %254 ], [ %153, %landing ]
  %117 = phi i64 [ %113, %254 ], [ %154, %landing ]
  store i16 3, ptr @"I%", !tbaa !2
  %118 = load i64, ptr @"A@", align 4, !tbaa !2
  %119 = icmp slt i64 %118, 30000
  %120 = sext i1 %119 to i16
  store i16 33, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %120)
          to label %259 unwind label %landing

b224:
  %121 = phi i64 [ %114, %275 ], [ %151, %landing ]
  %122 = phi i64 [ %115, %275 ], [ %152, %landing ]
  %123 = phi i64 [ %116, %275 ], [ %153, %landing ]
  %124 = phi i64 [ %117, %275 ], [ %154, %landing ]
  %125 = load i64, ptr @"A@", align 4, !tbaa !2
  %126 = sub i64 0, %125
  store i64 %126, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 666), !tbaa !2
  store i16 34, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSCY(i64 %126)
          to label %281 unwind label %landing

b225:
  store i16 34, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %290 unwind label %landing

b226:
  store i64 %285, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 674), !tbaa !2
  store i16 34, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %285)
          to label %b227 unwind label %landing

b227:
  %127 = phi i64 [ %121, %b226 ], [ %151, %landing ]
  %128 = phi i64 [ %122, %b226 ], [ %152, %landing ]
  %129 = phi i64 [ %123, %b226 ], [ %153, %landing ]
  %130 = phi i64 [ %124, %b226 ], [ %154, %landing ]
  %131 = load i64, ptr @"A@", align 4, !tbaa !2
  %132 = load i16, ptr @"I%", !tbaa !2
  %133 = sext i16 %132 to i64
  %134 = mul nsw i64 %133, 10000
  %135 = add i64 %134, %131
  %136 = xor i64 %135, %131
  %137 = xor i64 %135, %134
  %138 = and i64 %136, %137
  %139 = icmp slt i64 %138, 0
  br i1 %139, label %b228, label %b230, !prof !9

b228:
  store i16 35, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %291 unwind label %landing

b230:
  %140 = phi i64 [ %159, %158 ], [ %131, %b227 ]
  %141 = sitofp i64 %140 to double
  %142 = fdiv double %141, 1.000000e+04
  %143 = fmul double %142, 2.500000e+00
  %144 = fpext double %143 to x86_fp80
  %145 = fmul x86_fp80 %144, 1.000000e+04
  %146 = call i64 @llvm.lrint.i64.f80(x86_fp80 %145)
  store i64 %146, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 682), !tbaa !2
  store i16 36, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %146)
          to label %b232 unwind label %landing

b232:
  store i64 35000, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 690), !tbaa !2
  store i16 37, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 35000)
          to label %b234 unwind label %landing

b234:
  %147 = load i64, ptr @"A@", align 4, !tbaa !2
  %148 = sitofp i64 %147 to double
  %149 = fdiv double %148, 1.000000e+04
  %150 = fptrunc double %149 to float
  store float %150, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 698), !tbaa !2
  call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

landing:
  %151 = phi i64 [ 35000, %b232 ], [ %146, %b230 ], [ %127, %b228 ], [ %121, %b225 ], [ %121, %b226 ], [ %121, %b224 ], [ %114, %275 ], [ %114, %269 ], [ %114, %263 ], [ %114, %259 ], [ %114, %b222 ], [ %110, %254 ], [ %110, %249 ], [ %110, %b219 ], [ %102, %244 ], [ %102, %239 ], [ %102, %234 ], [ %102, %229 ], [ %102, %224 ], [ %102, %b218 ], [ %93, %b190 ], [ %93, %221 ], [ %93, %199 ], [ %93, %193 ], [ %93, %187 ], [ %93, %181 ], [ %93, %163 ], [ %93, %b191 ], [ %92, %b185 ], [ 100000000000000000, %b180 ], [ 10000000000000000, %b164 ], [ %151, %b152 ], [ %88, %b150 ], [ %87, %b131 ], [ %80, %b126 ], [ %151, %b114 ], [ %71, %b112 ], [ %5, %b93 ], [ -2, %b77 ], [ 0, %b61 ], [ 2, %b45 ], [ 0, %b29 ], [ %70, %b27 ], [ %60, %b13 ], [ %21, %b12 ], [ %10, %b10 ], [ %6, %b8 ]
  %152 = phi i64 [ 35000, %b232 ], [ %146, %b230 ], [ %128, %b228 ], [ %122, %b225 ], [ %122, %b226 ], [ %122, %b224 ], [ %115, %275 ], [ %115, %269 ], [ %115, %263 ], [ %115, %259 ], [ %115, %b222 ], [ %111, %254 ], [ %111, %249 ], [ %111, %b219 ], [ %103, %244 ], [ %103, %239 ], [ %103, %234 ], [ %103, %229 ], [ %103, %224 ], [ %103, %b218 ], [ %94, %b190 ], [ %94, %221 ], [ %94, %199 ], [ %94, %193 ], [ %94, %187 ], [ %94, %181 ], [ %94, %163 ], [ %94, %b191 ], [ %92, %b185 ], [ 100000000000000000, %b180 ], [ 10000000000000000, %b164 ], [ %152, %b152 ], [ %89, %b150 ], [ %87, %b131 ], [ %80, %b126 ], [ %152, %b114 ], [ %72, %b112 ], [ %5, %b93 ], [ -2, %b77 ], [ 0, %b61 ], [ 2, %b45 ], [ 0, %b29 ], [ %70, %b27 ], [ %60, %b13 ], [ %21, %b12 ], [ %11, %b10 ], [ %7, %b8 ]
  %153 = phi i64 [ 35000, %b232 ], [ %146, %b230 ], [ %129, %b228 ], [ %123, %b225 ], [ %123, %b226 ], [ %123, %b224 ], [ %116, %275 ], [ %116, %269 ], [ %116, %263 ], [ %116, %259 ], [ %116, %b222 ], [ %112, %254 ], [ %112, %249 ], [ %112, %b219 ], [ %104, %244 ], [ %104, %239 ], [ %104, %234 ], [ %104, %229 ], [ %104, %224 ], [ %104, %b218 ], [ %95, %b190 ], [ %95, %221 ], [ %95, %199 ], [ %95, %193 ], [ %95, %187 ], [ %95, %181 ], [ %95, %163 ], [ %95, %b191 ], [ %92, %b185 ], [ 100000000000000000, %b180 ], [ 10000000000000000, %b164 ], [ %153, %b152 ], [ %90, %b150 ], [ %87, %b131 ], [ %80, %b126 ], [ %152, %b114 ], [ %73, %b112 ], [ %5, %b93 ], [ -2, %b77 ], [ 0, %b61 ], [ 2, %b45 ], [ 0, %b29 ], [ %70, %b27 ], [ %60, %b13 ], [ %21, %b12 ], [ %12, %b10 ], [ %8, %b8 ]
  %154 = phi i64 [ 35000, %b232 ], [ %146, %b230 ], [ %130, %b228 ], [ %124, %b225 ], [ %124, %b226 ], [ %124, %b224 ], [ %117, %275 ], [ %117, %269 ], [ %117, %263 ], [ %117, %259 ], [ %117, %b222 ], [ %113, %254 ], [ %113, %249 ], [ %113, %b219 ], [ %105, %244 ], [ %105, %239 ], [ %105, %234 ], [ %105, %229 ], [ %105, %224 ], [ %105, %b218 ], [ %96, %b190 ], [ %96, %221 ], [ %96, %199 ], [ %96, %193 ], [ %96, %187 ], [ %96, %181 ], [ %96, %163 ], [ %96, %b191 ], [ %92, %b185 ], [ 100000000000000000, %b180 ], [ 10000000000000000, %b164 ], [ %153, %b152 ], [ %91, %b150 ], [ %87, %b131 ], [ %80, %b126 ], [ %152, %b114 ], [ %74, %b112 ], [ %5, %b93 ], [ -2, %b77 ], [ 0, %b61 ], [ 2, %b45 ], [ 0, %b29 ], [ %70, %b27 ], [ %60, %b13 ], [ %21, %b12 ], [ %13, %b10 ], [ %9, %b8 ]
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %155 = extractvalue { ptr, i32 } %landed, 1
  %156 = trunc i32 %155 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %156)
  %157 = load i16, ptr %site
  switch i16 %157, label %292 [
    i16 0, label %b8
    i16 1, label %b9
    i16 2, label %b12
    i16 3, label %b13
    i16 5, label %b27
    i16 6, label %b29
    i16 8, label %b45
    i16 10, label %b61
    i16 12, label %b77
    i16 14, label %b93
    i16 16, label %b112
    i16 17, label %b114
    i16 18, label %b126
    i16 20, label %b131
    i16 22, label %b150
    i16 23, label %b152
    i16 24, label %b164
    i16 26, label %b180
    i16 28, label %b185
    i16 29, label %b189
    i16 30, label %b218
    i16 31, label %b219
    i16 32, label %b222
    i16 33, label %b224
    i16 34, label %b227
    i16 35, label %158
    i16 36, label %b232
    i16 37, label %b234
  ]

158:
  %159 = load i64, ptr @"A@", align 4, !tbaa !2
  br label %b230

160:
  unreachable

161:
  unreachable

162:
  unreachable

163:
  %164 = load i64, ptr @"A@", align 4, !tbaa !2
  %165 = sdiv i64 %164, 10000
  %166 = mul i64 %165, 9223372036854765808
  %167 = add i64 %166, %164
  %168 = mul i64 %165, 20000
  %169 = shl i64 %167, 1
  %170 = add i64 %169, %168
  call void @llvm.memset.p0.i16(ptr align 16 getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 544), i8 0, i16 16, i1 false)
  store i64 %170, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 560), align 16, !tbaa !2
  %171 = sitofp i64 %164 to double
  %172 = fmul double %171, 2.000000e+04
  %173 = fdiv double %172, 1.000000e+04
  %174 = sitofp i64 %170 to double
  %175 = fsub double %173, %174
  %176 = fmul double %175, 0x3BF0000000000000
  %177 = fcmp ogt double %176, 5.000000e-01
  %178 = fcmp olt double %176, -5.000000e-01
  %179 = or i1 %177, %178
  %180 = select i1 %179, i64 -9223372036854775808, i64 %170
  store i64 %180, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 568), align 8, !tbaa !2
  store i64 %180, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 536), align 8, !tbaa !2
  store i64 %180, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 576), align 16, !tbaa !2
  store i16 30, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSCY(i64 %180)
          to label %181 unwind label %landing

181:
  %182 = load i64, ptr @"A@", align 4, !tbaa !2
  %183 = sitofp i64 %182 to double
  %184 = fdiv double %183, 1.000000e+04
  %185 = fadd double %184, -5.000000e-01
  %186 = fpround double %185 to double
  store double %186, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 584), align 8, !tbaa !2
  store i16 30, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSR8(double %186)
          to label %187 unwind label %landing

187:
  %188 = load i64, ptr @"A@", align 4, !tbaa !2
  %189 = sitofp i64 %188 to double
  %190 = fdiv double %189, 1.000000e+04
  store i16 2, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 592), align 16, !tbaa !2
  %191 = fmul double %190, 5.000000e-01
  %192 = fpround double %191 to double
  store double %192, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 594), !tbaa !2
  store i16 30, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSR8(double %192)
          to label %193 unwind label %landing

193:
  %194 = load i64, ptr @"A@", align 4, !tbaa !2
  %195 = sitofp i64 %194 to double
  %196 = fdiv double %195, 1.000000e+04
  %197 = fadd double %196, 1.000000e-01
  %198 = fpround double %197 to double
  store double %198, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 602), !tbaa !2
  store i16 30, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSR8(double %198)
          to label %199 unwind label %landing

199:
  %200 = load i64, ptr @"A@", align 4, !tbaa !2
  %201 = load i16, ptr @"I%", !tbaa !2
  %202 = sext i16 %201 to i64
  %203 = mul nsw i64 %202, 10000
  %204 = sdiv i64 %200, 10000
  %205 = mul nsw i64 %204, -10000
  %206 = add i64 %205, %200
  %207 = mul i64 %203, %204
  %208 = mul i64 %206, %202
  %209 = add i64 %207, %208
  call void @llvm.memset.p0.i16(ptr align 2 getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 618), i8 0, i16 16, i1 false)
  store i64 %209, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 634), !tbaa !2
  %210 = sitofp i64 %200 to double
  %211 = sitofp i64 %203 to double
  %212 = fmul double %210, %211
  %213 = fdiv double %212, 1.000000e+04
  %214 = sitofp i64 %209 to double
  %215 = fsub double %213, %214
  %216 = fmul double %215, 0x3BF0000000000000
  %217 = fcmp ogt double %216, 5.000000e-01
  %218 = fcmp olt double %216, -5.000000e-01
  %219 = or i1 %217, %218
  %220 = select i1 %219, i64 -9223372036854775808, i64 %209
  store i64 %220, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 642), !tbaa !2
  store i64 %220, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 610), !tbaa !2
  store i64 %220, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 650), !tbaa !2
  store i16 30, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSCY(i64 %220)
          to label %221 unwind label %landing

221:
  %222 = load i64, ptr @"A@", align 4, !tbaa !2
  store i64 %222, ptr getelementptr inbounds nuw (i8, ptr @$arguments$9, i16 658), !tbaa !2
  store i16 30, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %222)
          to label %b218 unwind label %landing

223:
  unreachable

224:
  %225 = load i64, ptr @"A@", align 4, !tbaa !2
  %226 = load i64, ptr @"B@", align 4, !tbaa !2
  %227 = icmp sgt i64 %225, %226
  %228 = sext i1 %227 to i16
  store i16 31, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %228)
          to label %229 unwind label %landing

229:
  %230 = load i64, ptr @"A@", align 4, !tbaa !2
  %231 = load i64, ptr @"B@", align 4, !tbaa !2
  %232 = icmp eq i64 %230, %231
  %233 = sext i1 %232 to i16
  store i16 31, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %233)
          to label %234 unwind label %landing

234:
  %235 = load i64, ptr @"A@", align 4, !tbaa !2
  %236 = load i64, ptr @"B@", align 4, !tbaa !2
  %237 = icmp ne i64 %235, %236
  %238 = sext i1 %237 to i16
  store i16 31, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %238)
          to label %239 unwind label %landing

239:
  %240 = load i64, ptr @"A@", align 4, !tbaa !2
  %241 = load i64, ptr @"B@", align 4, !tbaa !2
  %242 = icmp sle i64 %240, %241
  %243 = sext i1 %242 to i16
  store i16 31, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %243)
          to label %244 unwind label %landing

244:
  %245 = load i64, ptr @"A@", align 4, !tbaa !2
  %246 = load i64, ptr @"B@", align 4, !tbaa !2
  %247 = icmp sge i64 %245, %246
  %248 = sext i1 %247 to i16
  store i16 31, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %248)
          to label %b219 unwind label %landing

249:
  %250 = load i64, ptr @"A@", align 4, !tbaa !2
  %251 = load i64, ptr @"B@", align 4, !tbaa !2
  %252 = icmp eq i64 %250, %251
  %253 = sext i1 %252 to i16
  store i16 32, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %253)
          to label %254 unwind label %landing

254:
  %255 = load i64, ptr @"A@", align 4, !tbaa !2
  %256 = load i64, ptr @"B@", align 4, !tbaa !2
  %257 = icmp sge i64 %255, %256
  %258 = sext i1 %257 to i16
  store i16 32, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %258)
          to label %b222 unwind label %landing

259:
  %260 = load i64, ptr @"A@", align 4, !tbaa !2
  %261 = icmp sgt i64 %260, 10000
  %262 = sext i1 %261 to i16
  store i16 33, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %262)
          to label %263 unwind label %landing

263:
  %264 = load i64, ptr @"A@", align 4, !tbaa !2
  %265 = sitofp i64 %264 to double
  %266 = fdiv double %265, 1.000000e+04
  %267 = fcmp oeq double %266, 1.500000e+00
  %268 = sext i1 %267 to i16
  store i16 33, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %268)
          to label %269 unwind label %landing

269:
  %270 = load i64, ptr @"A@", align 4, !tbaa !2
  %271 = sitofp i64 %270 to double
  %272 = fdiv double %271, 1.000000e+04
  %273 = fcmp olt double %272, 1.600000e+00
  %274 = sext i1 %273 to i16
  store i16 33, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %274)
          to label %275 unwind label %landing

275:
  %276 = load i64, ptr @"A@", align 4, !tbaa !2
  %277 = sitofp i64 %276 to double
  %278 = fdiv double %277, 1.000000e+04
  %279 = fcmp olt double %278, 0x3FF6666660000000
  %280 = sext i1 %279 to i16
  store i16 33, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %280)
          to label %b224 unwind label %landing

281:
  %282 = load i64, ptr @"A@", align 4, !tbaa !2
  %283 = load i64, ptr @"B@", align 4, !tbaa !2
  %284 = sub i64 0, %283
  %285 = sub i64 %282, %283
  %286 = xor i64 %285, %282
  %287 = xor i64 %285, %284
  %288 = and i64 %286, %287
  %289 = icmp slt i64 %288, 0
  br i1 %289, label %b225, label %b226, !prof !9

290:
  unreachable

291:
  unreachable

292:
  unreachable
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) noreturn

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1) nounwind

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$PECY(i64) addrspace(1)

declare i64 @llvm.lrint.i64.f80(x86_fp80) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @llrm.qb.B$PSCY(i64) addrspace(1)

declare cc 1005 void @llrm.qb.B$PSR8(double) addrspace(1)

declare cc 1005 void @llrm.qb.B$PSI2(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nounwind noreturn

define internal fastcc void @__main$handler(i16 %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse personality ptr addrspace(1) @llrm.qb.personality {
entry:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string19)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %0)
  tail call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  ret void
}

declare i32 @llrm.qb.personality(...) addrspace(1)

declare cc 1000 void @llrm.qb.onerror(i1) addrspace(1) nounwind frame_bound

declare cc 1000 void @llrm.qb.frame(ptr) addrspace(1) nounwind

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
!9 = !{!"branch_weights", i32 1, i32 1048575}
!10 = !{!"branch_weights", i32 1048575, i32 1}
