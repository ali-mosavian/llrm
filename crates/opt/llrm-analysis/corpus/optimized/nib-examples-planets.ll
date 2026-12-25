target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str9 = internal constant [11 x i8] c"\08\00\04\00\04\00: g \00"
@$str10 = internal constant [20 x i8] c"\08\00\0D\00\0D\00 m/s2, orbit \00"
@$str11 = internal constant [18 x i8] c"\08\00\0B\00\0B\00 m/s, year \00"
@$str12 = internal constant [12 x i8] c"\08\00\05\00\05\00 days\00"
@$str13 = internal constant [14 x i8] c"\08\00\07\00\07\00Mercury\00"
@$str17 = internal constant [12 x i8] c"\08\00\05\00\05\00Earth\00"
@$str21 = internal constant [14 x i8] c"\08\00\07\00\07\00Jupiter\00"
@$str25 = internal constant [9 x i8] c"\08\00\02\00\02\00G \00"
@$str26 = internal constant [13 x i8] c"\08\00\06\00\06\00, sun \00"
@$str27 = internal constant [24 x i8] c"\08\00\11\00\11\00 kg, one part in \00"
@$str36 = internal constant [24 x i8] c"\08\00\11\00\11\00thermometer mean \00"
@$str37 = internal constant [17 x i8] c"\08\00\0A\00\0A\00 C, first \00"
@$str38 = internal constant [14 x i8] c"\08\00\07\00\07\00, zero \00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [16 x i8]
  %1 = alloca [78 x i8]
  store ptr getelementptr inbounds nuw (i8, ptr @$str13, i16 6), ptr %1, !tbaa !2
  %2 = getelementptr inbounds nuw i8, ptr %1, i16 2
  store double 3.301000e+23, ptr %2, !tbaa !2
  %3 = getelementptr inbounds nuw i8, ptr %1, i16 10
  store double 2.439700e+06, ptr %3, !tbaa !2
  %4 = getelementptr inbounds nuw i8, ptr %1, i16 18
  store double 5.791000e+10, ptr %4, !tbaa !2
  %5 = getelementptr inbounds nuw i8, ptr %1, i16 26
  store ptr getelementptr inbounds nuw (i8, ptr @$str17, i16 6), ptr %5, !tbaa !2
  %6 = getelementptr inbounds nuw i8, ptr %1, i16 28
  store double 5.972000e+24, ptr %6, !tbaa !2
  %7 = getelementptr inbounds nuw i8, ptr %1, i16 36
  store double 6.371000e+06, ptr %7, !tbaa !2
  %8 = getelementptr inbounds nuw i8, ptr %1, i16 44
  store double 1.496000e+11, ptr %8, !tbaa !2
  %9 = getelementptr inbounds nuw i8, ptr %1, i16 52
  store ptr getelementptr inbounds nuw (i8, ptr @$str21, i16 6), ptr %9, !tbaa !2
  %10 = getelementptr inbounds nuw i8, ptr %1, i16 54
  store double 1.898000e+27, ptr %10, !tbaa !2
  %11 = getelementptr inbounds nuw i8, ptr %1, i16 62
  store double 6.991100e+07, ptr %11, !tbaa !2
  %12 = getelementptr inbounds nuw i8, ptr %1, i16 70
  store double 7.785000e+11, ptr %12, !tbaa !2
  %13 = fmul double 6.674000e-11, 1.989000e+30
  br label %b3

b3:
  %14 = phi i16 [ 0, %b1 ], [ %69, %64 ]
  %15 = getelementptr inbounds nuw [26 x i8], ptr %1, i16 %14
  %16 = addrspacecast ptr %15 to ptr addrspace(5)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !13)
  %17 = getelementptr inbounds nuw i8, ptr addrspace(5) %16, i16 2
  %18 = load double, ptr addrspace(5) %17, !alias.scope !14
  %19 = fmul double %18, 6.674000e-11
  %20 = getelementptr inbounds nuw i8, ptr addrspace(5) %16, i16 10
  %21 = load double, ptr addrspace(5) %20, !alias.scope !14
  %22 = fmul double %21, %21
  %23 = fdiv double %19, %22
  %24 = fmul double %23, 1.000000e+03
  %25 = fadd double %24, 5.000000e-01
  %26 = tail call { i32, i1 } @llvm.experimental.fptosi.checked.i32.f64(double %25)
  %27 = extractvalue { i32, i1 } %26, 1
  br i1 %27, label %29, label %28, !prof !10

28:
  tail call cc 1005 addrspace(1) void @N$ECNV(), !noalias !14
  unreachable

29:
  %30 = getelementptr inbounds i8, ptr %15, i16 18
  %31 = addrspacecast ptr %30 to ptr addrspace(5)
  %32 = load double, ptr addrspace(5) %31, !alias.scope !14
  %33 = fdiv double %13, %32
  %34 = fcmp ogt double %33, 1.000000e+00
  %35 = select i1 %34, double %33, double 1.000000e+00
  br label %36

36:
  %37 = phi i16 [ %42, %36 ], [ 80, %29 ]
  %38 = phi double [ %35, %29 ], [ %41, %36 ]
  %39 = fdiv double %33, %38
  %40 = fadd double %38, %39
  %41 = fmul double %40, 5.000000e-01
  %42 = add nsw i16 %37, -1
  %exitcond = icmp eq i16 %42, 0
  br i1 %exitcond, label %43, label %36

43:
  %44 = extractvalue { i32, i1 } %26, 0
  %45 = sitofp i32 %44 to double
  %46 = fdiv double %45, 1.000000e+03
  %47 = fmul double %41, 1.000000e+03
  %48 = fadd double %47, 5.000000e-01
  %49 = tail call { i32, i1 } @llvm.experimental.fptosi.checked.i32.f64(double %48)
  %50 = extractvalue { i32, i1 } %49, 1
  br i1 %50, label %52, label %51, !prof !10

51:
  tail call cc 1005 addrspace(1) void @N$ECNV(), !noalias !14
  unreachable

52:
  %53 = extractvalue { i32, i1 } %49, 0
  %54 = sitofp i32 %53 to double
  %55 = fdiv double %54, 1.000000e+03
  %56 = fmul double %32, 0x401921FB54442D18
  %57 = fdiv double %56, %55
  %58 = fdiv double %57, 8.640000e+04
  %59 = fmul double %58, 1.000000e+03
  %60 = fadd double %59, 5.000000e-01
  %61 = tail call { i32, i1 } @llvm.experimental.fptosi.checked.i32.f64(double %60)
  %62 = extractvalue { i32, i1 } %61, 1
  br i1 %62, label %64, label %63, !prof !10

63:
  tail call cc 1005 addrspace(1) void @N$ECNV(), !noalias !14
  unreachable

64:
  %65 = extractvalue { i32, i1 } %61, 0
  %66 = sitofp i32 %65 to double
  %67 = fdiv double %66, 1.000000e+03
  %68 = load ptr, ptr addrspace(5) %16, !alias.scope !14
  tail call cc 1005 addrspace(1) void @N$PS(ptr %68), !noalias !14
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6)), !noalias !14
  tail call cc 1005 addrspace(1) void @N$PR8(double %46), !noalias !14
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str10, i16 6)), !noalias !14
  tail call cc 1005 addrspace(1) void @N$PR8(double %55), !noalias !14
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6)), !noalias !14
  tail call cc 1005 addrspace(1) void @N$PR8(double %67), !noalias !14
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str12, i16 6)), !noalias !14
  tail call cc 1005 addrspace(1) void @N$PN(), !noalias !14
  %69 = add nuw nsw i16 %14, 1
  %exitcond1 = icmp eq i16 %69, 3
  br i1 %exitcond1, label %b5, label %b3

b5:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str25, i16 6))
  tail call cc 1005 addrspace(1) void @N$PR8(double 6.674000e-11)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str26, i16 6))
  tail call cc 1005 addrspace(1) void @N$PR8(double 1.989000e+30)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str27, i16 6))
  %70 = fdiv double 1.000000e+00, 1.989000e+30
  tail call cc 1005 addrspace(1) void @N$PR8(double %70)
  tail call cc 1005 addrspace(1) void @N$PN()
  store float 2.150000e+01, ptr %0, !tbaa !2
  %71 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store float 2.175000e+01, ptr %71, !tbaa !2
  %72 = getelementptr inbounds nuw i8, ptr %0, i16 8
  store float 0xC0099999A0000000, ptr %72, !tbaa !2
  %73 = getelementptr inbounds nuw i8, ptr %0, i16 12
  store float 0x3FB99999A0000000, ptr %73, !tbaa !2
  br label %b7

b7:
  %74 = phi i16 [ %80, %b7 ], [ -16, %b5 ]
  %75 = phi float [ 0.000000e+00, %b5 ], [ %79, %b7 ]
  %76 = getelementptr i8, ptr %0, i16 %74
  %77 = getelementptr i8, ptr %76, i16 16
  %78 = load float, ptr %77, !tbaa !2
  %79 = fadd float %75, %78
  %80 = add nsw i16 %74, 4
  %exitcond2 = icmp eq i16 %80, 0
  br i1 %exitcond2, label %b9, label %b7

b9:
  %81 = fmul float %79, 2.500000e-01
  %82 = fmul float %81, 1.000000e+02
  %83 = fadd float %82, 5.000000e-01
  %84 = tail call { i32, i1 } @llvm.experimental.fptosi.checked.i32.f32(float %83)
  %85 = extractvalue { i32, i1 } %84, 1
  br i1 %85, label %b11, label %b10, !prof !10

b10:
  tail call cc 1005 addrspace(1) void @N$ECNV()
  unreachable

b11:
  %86 = extractvalue { i32, i1 } %84, 0
  %87 = sitofp i32 %86 to float
  %88 = fdiv float %87, 1.000000e+02
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str36, i16 6))
  tail call cc 1005 addrspace(1) void @N$PR4(float %88)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str37, i16 6))
  tail call cc 1005 addrspace(1) void @N$PR4(float 2.150000e+01)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str38, i16 6))
  %89 = fmul float %79, 0.000000e+00
  tail call cc 1005 addrspace(1) void @N$PR4(float %89)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr getelementptr inbounds nuw (i8, ptr @$str13, i16 6))
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr getelementptr inbounds nuw (i8, ptr @$str17, i16 6))
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr getelementptr inbounds nuw (i8, ptr @$str21, i16 6))
  ret i16 0
}

declare { i32, i1 } @llvm.experimental.fptosi.checked.i32.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @N$ECNV() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PR8(double) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare { i32, i1 } @llvm.experimental.fptosi.checked.i32.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @N$PR4(float) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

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
!9 = !{!"branch_weights", i32 1, i32 1048575}
!10 = !{!"branch_weights", i32 1048575, i32 1}
!11 = distinct !{!11, !"inlined"}
!12 = distinct !{!12, !11, !"inlined: argument 0"}
!13 = !{!12}
!14 = !{!12}
