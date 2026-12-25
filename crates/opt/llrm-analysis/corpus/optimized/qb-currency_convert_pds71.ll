target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"A@" = internal unnamed_addr global [1 x i64] zeroinitializer, align 4
@"C@" = internal unnamed_addr global [1 x i64] zeroinitializer, align 4
@"D#" = internal unnamed_addr global [1 x double] zeroinitializer, align 8
@"X#" = internal global [1 x double] zeroinitializer, align 8
@$string7 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string7, i16 4), [2 x i8] c"=>" }>
@$string9 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string9, i16 4), [4 x i8] c" i=\00" }>
@$string10 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string10, i16 4), [4 x i8] c" l=\00" }>
@$string17 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string17, i16 4), [4 x i8] c"err\00" }>

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" noreturn personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  %0 = tail call i64 @llvm.lrint.i64.f80(x86_fp80 0xK403E8000000000001060)
  %1 = tail call i64 @llvm.lrint.i64.f80(x86_fp80 0xKC03E80000000000001BA)
  %2 = tail call i64 @llvm.lrint.i64.f80(x86_fp80 0xK406FF684DF56C3E01D28)
  %3 = fdiv double 0x4206FEDFF2100000, 1.000000e+04
  %4 = fpround double %3 to double
  %5 = fdiv double 0x43E0000000000000, 1.000000e+04
  %6 = fpround double %5 to double
  %7 = fdiv double 1.000000e+00, 1.000000e+04
  %8 = fpround double %7 to double
  br label %b7

b7:
  %9 = phi float [ %22, %b17 ], [ 1.000000e+00, %frame ]
  %10 = fcmp ugt float %9, 1.800000e+01
  br i1 %10, label %b10, label %b9

b9:
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$RDR8(ptr addrspace(1) addrspacecast (ptr @"X#" to ptr addrspace(1)))
          to label %b11 unwind label %landing

b10:
  store double 0x430A36E2EB1C432D, ptr @"D#", align 8, !tbaa !2
  store i16 4, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PER8(double 0x430A36E2EB1C432D)
          to label %b19 unwind label %landing

b11:
  %11 = phi float [ %9, %b9 ], [ %49, %landing ]
  %12 = load double, ptr @"X#", align 8, !tbaa !2
  %13 = fpext double %12 to x86_fp80
  %14 = fmul x86_fp80 %13, 1.000000e+04
  %15 = call i64 @llvm.lrint.i64.f80(x86_fp80 %14)
  store i64 %15, ptr @"C@", align 4, !tbaa !2
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSR8(double %12)
          to label %53 unwind label %landing

b13:
  %16 = phi float [ %11, %56 ], [ %49, %landing ]
  %17 = load i64, ptr @"C@", align 4, !tbaa !2
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string9)
          to label %57 unwind label %landing

b15:
  %18 = phi float [ %16, %61 ], [ %49, %landing ]
  %19 = load i64, ptr @"C@", align 4, !tbaa !2
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string10)
          to label %62 unwind label %landing

b17:
  %20 = phi float [ %18, %62 ], [ %49, %landing ]
  %21 = fadd float %20, 1.000000e+00
  %22 = fpround float %21 to float
  br label %b7

b19:
  %23 = phi float [ %9, %b10 ], [ %49, %landing ]
  %24 = load double, ptr @"D#", align 8, !tbaa !2
  %25 = fpext double %24 to x86_fp80
  %26 = fmul x86_fp80 %25, 1.000000e+04
  %27 = call i64 @llvm.lrint.i64.f80(x86_fp80 %26)
  store i64 %27, ptr @"C@", align 4, !tbaa !2
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %27)
          to label %b21 unwind label %landing

b21:
  %28 = phi float [ %23, %b19 ], [ %49, %landing ]
  store double 0x430A36E2EB1C4330, ptr @"D#", align 8, !tbaa !2
  store i64 %0, ptr @"C@", align 4, !tbaa !2
  store i16 6, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %0)
          to label %b24 unwind label %landing

b24:
  %29 = phi float [ %28, %b21 ], [ %49, %landing ]
  store double 0xC30A36E2EB1C432D, ptr @"D#", align 8, !tbaa !2
  store i64 %1, ptr @"C@", align 4, !tbaa !2
  store i16 7, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %1)
          to label %b27 unwind label %landing

b27:
  %30 = phi float [ %29, %b24 ], [ %49, %landing ]
  store double 1.500000e-04, ptr @"D#", align 8, !tbaa !2
  store i64 1, ptr @"C@", align 4, !tbaa !2
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 1)
          to label %b30 unwind label %landing

b30:
  %31 = phi float [ %30, %b27 ], [ %49, %landing ]
  store double 1.000000e+30, ptr @"D#", align 8, !tbaa !2
  store i64 %2, ptr @"C@", align 4, !tbaa !2
  store i16 9, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 %2)
          to label %b33 unwind label %landing

b33:
  %32 = phi float [ %31, %b30 ], [ %49, %landing ]
  store i64 0, ptr @"C@", align 4, !tbaa !2
  store i16 10, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 0)
          to label %b36 unwind label %landing

b36:
  %33 = phi float [ %32, %b33 ], [ %49, %landing ]
  store i64 167772160000, ptr @"C@", align 4, !tbaa !2
  store i16 11, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 167772160000)
          to label %b39 unwind label %landing

b39:
  %34 = phi float [ %33, %b36 ], [ %49, %landing ]
  store i64 12345671234, ptr @"A@", align 4, !tbaa !2
  store double %4, ptr @"D#", align 8, !tbaa !2
  store i16 12, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %4)
          to label %b42 unwind label %landing

b42:
  %35 = phi float [ %34, %b39 ], [ %49, %landing ]
  %36 = load i64, ptr @"A@", align 4, !tbaa !2
  %37 = sitofp i64 %36 to double
  %38 = fdiv double %37, 1.000000e+04
  %39 = fptrunc double %38 to float
  store i16 13, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PER4(float %39)
          to label %b44 unwind label %landing

b44:
  %40 = phi float [ %35, %b42 ], [ %49, %landing ]
  store i64 9223372036854775807, ptr @"A@", align 4, !tbaa !2
  store double %6, ptr @"D#", align 8, !tbaa !2
  store i16 14, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %6)
          to label %b47 unwind label %landing

b47:
  %41 = phi float [ %40, %b44 ], [ %49, %landing ]
  %42 = load i64, ptr @"A@", align 4, !tbaa !2
  %43 = sitofp i64 %42 to double
  %44 = fdiv double %43, 1.000000e+04
  %45 = fptrunc double %44 to float
  store i16 15, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PER4(float %45)
          to label %b49 unwind label %landing

b49:
  %46 = phi float [ %41, %b47 ], [ %49, %landing ]
  store i64 1, ptr @"A@", align 4, !tbaa !2
  store double %8, ptr @"D#", align 8, !tbaa !2
  store i16 16, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PER8(double %8)
          to label %b52 unwind label %landing

b52:
  %47 = phi float [ %46, %b49 ], [ %49, %landing ]
  store i64 -327680000, ptr @"C@", align 4, !tbaa !2
  store i16 17, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 -327680000)
          to label %b55 unwind label %landing

b55:
  %48 = phi float [ %47, %b52 ], [ %49, %landing ]
  store i64 -21474836470000, ptr @"C@", align 4, !tbaa !2
  store i16 18, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PECY(i64 -21474836470000)
          to label %b58 unwind label %landing

b58:
  call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

landing:
  %49 = phi float [ %48, %b55 ], [ %47, %b52 ], [ %46, %b49 ], [ %41, %b47 ], [ %40, %b44 ], [ %35, %b42 ], [ %34, %b39 ], [ %33, %b36 ], [ %32, %b33 ], [ %31, %b30 ], [ %30, %b27 ], [ %29, %b24 ], [ %28, %b21 ], [ %23, %b19 ], [ %9, %b10 ], [ %18, %62 ], [ %18, %b15 ], [ %16, %61 ], [ %16, %57 ], [ %16, %b13 ], [ %11, %56 ], [ %11, %54 ], [ %11, %53 ], [ %11, %b11 ], [ %9, %b9 ]
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %50 = extractvalue { ptr, i32 } %landed, 1
  %51 = trunc i32 %50 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %51)
  %52 = load i16, ptr %site
  switch i16 %52, label %66 [
    i16 0, label %b11
    i16 1, label %b13
    i16 2, label %b15
    i16 3, label %b17
    i16 4, label %b19
    i16 5, label %b21
    i16 6, label %b24
    i16 7, label %b27
    i16 8, label %b30
    i16 9, label %b33
    i16 10, label %b36
    i16 11, label %b39
    i16 12, label %b42
    i16 13, label %b44
    i16 14, label %b47
    i16 15, label %b49
    i16 16, label %b52
    i16 17, label %b55
    i16 18, label %b58
  ]

53:
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string7)
          to label %54 unwind label %landing

54:
  %55 = load i64, ptr @"C@", align 4, !tbaa !2
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSCY(i64 %55)
          to label %56 unwind label %landing

56:
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEOS()
          to label %b13 unwind label %landing

57:
  %58 = sitofp i64 %17 to double
  %59 = fdiv double %58, 1.000000e+04
  %60 = call i16 @llvm.lrint.i16.f64(double %59)
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSI2(i16 %60)
          to label %61 unwind label %landing

61:
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEOS()
          to label %b15 unwind label %landing

62:
  %63 = sitofp i64 %19 to double
  %64 = fdiv double %63, 1.000000e+04
  %65 = call i32 @llvm.lrint.i32.f64(double %64)
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %65)
          to label %b17 unwind label %landing

66:
  unreachable
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) noreturn

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1) nounwind

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$RDR8(ptr addrspace(1) nocapture noretain) addrspace(1)

declare i64 @llvm.lrint.i64.f80(x86_fp80) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @llrm.qb.B$PSR8(double) addrspace(1)

declare cc 1005 void @llrm.qb.B$PSCY(i64) addrspace(1)

declare cc 1005 void @llrm.qb.B$PEOS() addrspace(1)

declare i16 @llvm.lrint.i16.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @llrm.qb.B$PSI2(i16) addrspace(1)

declare i32 @llvm.lrint.i32.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @llrm.qb.B$PEI4(i32) addrspace(1)

declare cc 1005 void @llrm.qb.B$PER8(double) addrspace(1)

declare cc 1005 void @llrm.qb.B$PECY(i64) addrspace(1)

declare cc 1005 void @llrm.qb.B$PER4(float) addrspace(1)

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nounwind noreturn

define internal fastcc void @__main$handler(i16 %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse personality ptr addrspace(1) @llrm.qb.personality {
entry:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string17)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %0)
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
