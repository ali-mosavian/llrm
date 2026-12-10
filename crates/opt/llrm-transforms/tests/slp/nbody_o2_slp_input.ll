target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"

define i64 @bench_nbody(i16 noundef zeroext %steps) nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" memory(none) nofree nosync norecurse {
entry:
  %x = alloca [4 x double], align 16
  %y = alloca [4 x double], align 16
  %vx = alloca [4 x double], align 16
  %vy = alloca [4 x double], align 16
  call void @llvm.lifetime.start.p0(i64 -1, ptr nonnull %x) nounwind
  call void @llvm.lifetime.start.p0(i64 -1, ptr nonnull %y) nounwind
  call void @llvm.lifetime.start.p0(i64 -1, ptr nonnull %vx) nounwind
  call void @llvm.lifetime.start.p0(i64 -1, ptr nonnull %vy) nounwind
  %0 = getelementptr inbounds nuw i8, ptr %x, i64 8
  store <2 x double> <double -1.000000e+00, double 1.000000e+00>, ptr %x, align 16
  %1 = getelementptr inbounds nuw i8, ptr %x, i64 16
  %2 = getelementptr inbounds nuw i8, ptr %x, i64 24
  call void @llvm.memset.p0.i64(ptr align 16 %1, i8 0, i64 16, i1 false)
  %3 = getelementptr inbounds nuw i8, ptr %y, i64 8
  %4 = getelementptr inbounds nuw i8, ptr %y, i64 16
  call void @llvm.memset.p0.i64(ptr align 16 %y, i8 0, i64 16, i1 false)
  %5 = getelementptr inbounds nuw i8, ptr %y, i64 24
  store <2 x double> <double -1.000000e+00, double 1.000000e+00>, ptr %4, align 16
  %6 = getelementptr inbounds nuw i8, ptr %vx, i64 8
  %7 = getelementptr inbounds nuw i8, ptr %vx, i64 16
  call void @llvm.memset.p0.i64(ptr align 16 %vx, i8 0, i64 16, i1 false)
  %8 = getelementptr inbounds nuw i8, ptr %vx, i64 24
  store <2 x double> <double 1.250000e-02, double -1.250000e-02>, ptr %7, align 16
  %9 = getelementptr inbounds nuw i8, ptr %vy, i64 8
  store <2 x double> <double -1.250000e-02, double 1.250000e-02>, ptr %vy, align 16
  %10 = getelementptr inbounds nuw i8, ptr %vy, i64 16
  %11 = getelementptr inbounds nuw i8, ptr %vy, i64 24
  %12 = icmp eq i16 %steps, 0
  call void @llvm.memset.p0.i64(ptr align 16 %10, i8 0, i64 16, i1 false)
  br i1 %12, label %for.end72, label %13

13:
  %14 = phi double [ %65, %53 ], [ 0.000000e+00, %entry ]
  %15 = phi double [ %61, %53 ], [ 0.000000e+00, %entry ]
  %16 = phi double [ %57, %53 ], [ 1.000000e+00, %entry ]
  %17 = phi double [ %add61, %53 ], [ -1.000000e+00, %entry ]
  %18 = phi double [ %67, %53 ], [ 1.000000e+00, %entry ]
  %19 = phi double [ %63, %53 ], [ -1.000000e+00, %entry ]
  %20 = phi double [ %59, %53 ], [ 0.000000e+00, %entry ]
  %21 = phi double [ %add66, %53 ], [ 0.000000e+00, %entry ]
  %22 = phi i16 [ %inc71, %53 ], [ 0, %entry ]
  br label %23

23:
  %24 = phi i64 [ 0, %13 ], [ %51, %for.inc49 ]
  %25 = phi i64 [ 1, %13 ], [ %52, %for.inc49 ]
  %26 = icmp samesign ult i64 %24, 3
  br i1 %26, label %27, label %for.inc49

27:
  %28 = getelementptr inbounds nuw [8 x i8], ptr %x, i64 %24
  %29 = load double, ptr %28, align 8, !tbaa !11
  %30 = getelementptr inbounds nuw [8 x i8], ptr %y, i64 %24
  %31 = load double, ptr %30, align 8, !tbaa !11
  %32 = getelementptr inbounds nuw [8 x i8], ptr %vx, i64 %24
  %33 = getelementptr inbounds nuw [8 x i8], ptr %vy, i64 %24
  br label %for.body29

for.body29:
  %34 = phi i64 [ %25, %27 ], [ %50, %for.body29 ]
  %35 = getelementptr inbounds nuw [8 x i8], ptr %x, i64 %34
  %36 = load double, ptr %35, align 8, !tbaa !11
  %sub = fsub double %36, %29
  %37 = getelementptr inbounds nuw [8 x i8], ptr %y, i64 %34
  %38 = load double, ptr %37, align 8, !tbaa !11
  %sub37 = fsub double %38, %31
  %mul38 = fmul double %sub37, %sub37
  %39 = tail call double @llvm.fmuladd.f64(double %sub, double %sub, double %mul38)
  %add39 = fadd double %39, 1.250000e-01
  %div = fdiv double 1.000000e-05, %add39
  %40 = load double, ptr %32, align 8, !tbaa !11
  %41 = tail call double @llvm.fmuladd.f64(double %sub, double %div, double %40)
  store double %41, ptr %32, align 8, !tbaa !11
  %42 = load double, ptr %33, align 8, !tbaa !11
  %43 = tail call double @llvm.fmuladd.f64(double %sub37, double %div, double %42)
  store double %43, ptr %33, align 8, !tbaa !11
  %44 = getelementptr inbounds nuw [8 x i8], ptr %vx, i64 %34
  %45 = load double, ptr %44, align 8, !tbaa !11
  %neg = fneg double %sub
  %46 = tail call double @llvm.fmuladd.f64(double %neg, double %div, double %45)
  store double %46, ptr %44, align 8, !tbaa !11
  %47 = getelementptr inbounds nuw [8 x i8], ptr %vy, i64 %34
  %48 = load double, ptr %47, align 8, !tbaa !11
  %neg48 = fneg double %sub37
  %49 = tail call double @llvm.fmuladd.f64(double %neg48, double %div, double %48)
  store double %49, ptr %47, align 8, !tbaa !11
  %50 = add nuw nsw i64 %34, 1
  %exitcond = icmp eq i64 %50, 4
  br i1 %exitcond, label %for.inc49, label %for.body29, !llvm.loop !13

for.inc49:
  %51 = add nuw nsw i64 %24, 1
  %52 = add nuw nsw i64 %25, 1
  %exitcond1 = icmp eq i64 %51, 4
  br i1 %exitcond1, label %53, label %23, !llvm.loop !15

53:
  %54 = load double, ptr %vx, align 16, !tbaa !11
  %add61 = fadd double %54, %17
  store double %add61, ptr %x, align 16, !tbaa !11
  %55 = load double, ptr %vy, align 16, !tbaa !11
  %add66 = fadd double %55, %21
  store double %add66, ptr %y, align 16, !tbaa !11
  %56 = load double, ptr %6, align 8, !tbaa !11
  %57 = fadd double %56, %16
  store double %57, ptr %0, align 8, !tbaa !11
  %58 = load double, ptr %9, align 8, !tbaa !11
  %59 = fadd double %58, %20
  store double %59, ptr %3, align 8, !tbaa !11
  %60 = load double, ptr %7, align 16, !tbaa !11
  %61 = fadd double %60, %15
  store double %61, ptr %1, align 16, !tbaa !11
  %62 = load double, ptr %10, align 16, !tbaa !11
  %63 = fadd double %62, %19
  store double %63, ptr %4, align 16, !tbaa !11
  %64 = load double, ptr %8, align 8, !tbaa !11
  %65 = fadd double %64, %14
  store double %65, ptr %2, align 8, !tbaa !11
  %66 = load double, ptr %11, align 8, !tbaa !11
  %67 = fadd double %66, %18
  store double %67, ptr %5, align 8, !tbaa !11
  %inc71 = add nuw i16 %22, 1
  %exitcond3 = icmp eq i16 %inc71, %steps
  br i1 %exitcond3, label %68, label %13, !llvm.loop !17

68:
  %69 = fadd double %add61, %59
  %70 = fadd double %69, %61
  %71 = fadd double %70, %67
  %72 = fmul double %71, 1.000000e+06
  %73 = fptosi double %72 to i64
  br label %for.end72

for.end72:
  %74 = phi i64 [ %73, %68 ], [ 0, %entry ]
  call void @llvm.lifetime.end.p0(i64 -1, ptr nonnull %vy) nounwind
  call void @llvm.lifetime.end.p0(i64 -1, ptr nonnull %vx) nounwind
  call void @llvm.lifetime.end.p0(i64 -1, ptr nonnull %y) nounwind
  call void @llvm.lifetime.end.p0(i64 -1, ptr nonnull %x) nounwind
  ret i64 %74
}

declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare double @llvm.fmuladd.f64(double, double, double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

define i32 @main() nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" {
entry:
  %call = tail call i64 @bench_nbody(i16 noundef zeroext 200)
  tail call void @report(i64 noundef %call)
  ret i32 0
}

declare void @report(i64 noundef) "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic"

declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

!llvm.module.flags = !{!0, !1, !2}
!llvm.ident = !{!3}
!llvm.errno.tbaa = !{!4}

!0 = !{i32 8, !"PIC Level", i32 2}
!1 = !{i32 7, !"PIE Level", i32 2}
!2 = !{i32 7, !"uwtable", i32 2}
!3 = !{!"clang version 24.0.0git (https://github.com/llvm/llvm-project.git d1106deb71cc81016406a1917d0508d2df296266)"}
!4 = !{!5, !6, i64 0}
!5 = !{!"__libc_errno", !6, i64 0}
!6 = !{!"int", !7, i64 0}
!7 = !{!"omnipotent char", !8, i64 0}
!8 = !{!"Simple C/C++ TBAA"}
!9 = !{!10, !10, i64 0}
!10 = !{!"short", !7, i64 0}
!11 = !{!12, !12, i64 0}
!12 = !{!"double", !7, i64 0}
!13 = distinct !{!13, !14}
!14 = !{!"llvm.loop.mustprogress"}
!15 = distinct !{!15, !14}
!16 = distinct !{!16, !14}
!17 = distinct !{!17, !14}
