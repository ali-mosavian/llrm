target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@in = dso_local global [16 x float] [float -0.000000e+00, float 0.000000e+00, float 3.000000e+00, float 2.549900e+02, float 2.550000e+02, float 2.555000e+02, float 1.000000e+30, float -1.000000e+30, float +qnan, float -qnan, float +inf, float -inf, float 2.000000e+00, float 4.000000e+00, float -3.000000e+00, float 1.000000e+02], align 16
@out = dso_local global [3 x [16 x float]] zeroinitializer, align 16
@.str = private unnamed_addr constant [6 x i8] c"%llu\0A\00", align 1

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: readwrite) uwtable
define dso_local void @clamp(ptr nofree noundef readonly captures(none) %0, ptr nofree noundef writeonly captures(none) initializes((0, 64)) %1, ptr nofree noundef writeonly captures(none) initializes((0, 64)) %2, ptr nofree noundef writeonly captures(none) initializes((0, 64)) %3) local_unnamed_addr #0 {
  %5 = load <4 x float>, ptr %0, align 16, !tbaa !9
  %6 = fcmp oge <4 x float> %5, splat (float 2.550000e+02)
  %7 = select <4 x i1> %6, <4 x float> splat (float 2.550000e+02), <4 x float> %5
  store <4 x float> %7, ptr %1, align 16, !tbaa !9
  %8 = fcmp ole <4 x float> %5, splat (float 3.000000e+00)
  %9 = select <4 x i1> %8, <4 x float> splat (float 3.000000e+00), <4 x float> %5
  store <4 x float> %9, ptr %2, align 16, !tbaa !9
  %10 = fcmp ogt <4 x float> %5, splat (float 2.550000e+02)
  %11 = fcmp olt <4 x float> %5, splat (float 3.000000e+00)
  %12 = select <4 x i1> %11, <4 x float> splat (float 3.000000e+00), <4 x float> %5
  %13 = select <4 x i1> %10, <4 x float> splat (float 2.550000e+02), <4 x float> %12
  store <4 x float> %13, ptr %3, align 16, !tbaa !9
  %14 = getelementptr inbounds nuw i8, ptr %0, i64 16
  %15 = load <4 x float>, ptr %14, align 16, !tbaa !9
  %16 = fcmp oge <4 x float> %15, splat (float 2.550000e+02)
  %17 = select <4 x i1> %16, <4 x float> splat (float 2.550000e+02), <4 x float> %15
  %18 = getelementptr inbounds nuw i8, ptr %1, i64 16
  store <4 x float> %17, ptr %18, align 16, !tbaa !9
  %19 = fcmp ole <4 x float> %15, splat (float 3.000000e+00)
  %20 = select <4 x i1> %19, <4 x float> splat (float 3.000000e+00), <4 x float> %15
  %21 = getelementptr inbounds nuw i8, ptr %2, i64 16
  store <4 x float> %20, ptr %21, align 16, !tbaa !9
  %22 = fcmp ogt <4 x float> %15, splat (float 2.550000e+02)
  %23 = fcmp olt <4 x float> %15, splat (float 3.000000e+00)
  %24 = select <4 x i1> %23, <4 x float> splat (float 3.000000e+00), <4 x float> %15
  %25 = select <4 x i1> %22, <4 x float> splat (float 2.550000e+02), <4 x float> %24
  %26 = getelementptr inbounds nuw i8, ptr %3, i64 16
  store <4 x float> %25, ptr %26, align 16, !tbaa !9
  %27 = getelementptr inbounds nuw i8, ptr %0, i64 32
  %28 = load <4 x float>, ptr %27, align 16, !tbaa !9
  %29 = fcmp oge <4 x float> %28, splat (float 2.550000e+02)
  %30 = select <4 x i1> %29, <4 x float> splat (float 2.550000e+02), <4 x float> %28
  %31 = getelementptr inbounds nuw i8, ptr %1, i64 32
  store <4 x float> %30, ptr %31, align 16, !tbaa !9
  %32 = fcmp ole <4 x float> %28, splat (float 3.000000e+00)
  %33 = select <4 x i1> %32, <4 x float> splat (float 3.000000e+00), <4 x float> %28
  %34 = getelementptr inbounds nuw i8, ptr %2, i64 32
  store <4 x float> %33, ptr %34, align 16, !tbaa !9
  %35 = fcmp ogt <4 x float> %28, splat (float 2.550000e+02)
  %36 = fcmp olt <4 x float> %28, splat (float 3.000000e+00)
  %37 = select <4 x i1> %36, <4 x float> splat (float 3.000000e+00), <4 x float> %28
  %38 = select <4 x i1> %35, <4 x float> splat (float 2.550000e+02), <4 x float> %37
  %39 = getelementptr inbounds nuw i8, ptr %3, i64 32
  store <4 x float> %38, ptr %39, align 16, !tbaa !9
  %40 = getelementptr inbounds nuw i8, ptr %0, i64 48
  %41 = load <4 x float>, ptr %40, align 16, !tbaa !9
  %42 = fcmp oge <4 x float> %41, splat (float 2.550000e+02)
  %43 = select <4 x i1> %42, <4 x float> splat (float 2.550000e+02), <4 x float> %41
  %44 = getelementptr inbounds nuw i8, ptr %1, i64 48
  store <4 x float> %43, ptr %44, align 16, !tbaa !9
  %45 = fcmp ole <4 x float> %41, splat (float 3.000000e+00)
  %46 = select <4 x i1> %45, <4 x float> splat (float 3.000000e+00), <4 x float> %41
  %47 = getelementptr inbounds nuw i8, ptr %2, i64 48
  store <4 x float> %46, ptr %47, align 16, !tbaa !9
  %48 = fcmp ogt <4 x float> %41, splat (float 2.550000e+02)
  %49 = fcmp olt <4 x float> %41, splat (float 3.000000e+00)
  %50 = select <4 x i1> %49, <4 x float> splat (float 3.000000e+00), <4 x float> %41
  %51 = select <4 x i1> %48, <4 x float> splat (float 2.550000e+02), <4 x float> %50
  %52 = getelementptr inbounds nuw i8, ptr %3, i64 48
  store <4 x float> %51, ptr %52, align 16, !tbaa !9
  ret void
}

; Function Attrs: nofree nounwind uwtable
define dso_local noundef i32 @main() local_unnamed_addr #1 {
  tail call void @clamp(ptr noundef nonnull @in, ptr noundef nonnull @out, ptr noundef nonnull getelementptr inbounds nuw (i8, ptr @out, i64 64), ptr noundef nonnull getelementptr inbounds nuw (i8, ptr @out, i64 128))
  br label %1

1:                                                ; preds = %0, %1
  %2 = phi i64 [ 0, %0 ], [ %84, %1 ]
  %3 = phi i64 [ 0, %0 ], [ %83, %1 ]
  %4 = getelementptr inbounds nuw [64 x i8], ptr @out, i64 %2
  %5 = load i32, ptr %4, align 16
  %6 = mul i64 %3, 1000003
  %7 = zext i32 %5 to i64
  %8 = add i64 %6, %7
  %9 = getelementptr inbounds nuw i8, ptr %4, i64 4
  %10 = load i32, ptr %9, align 4
  %11 = mul i64 %8, 1000003
  %12 = zext i32 %10 to i64
  %13 = add i64 %11, %12
  %14 = getelementptr inbounds nuw i8, ptr %4, i64 8
  %15 = load i32, ptr %14, align 8
  %16 = mul i64 %13, 1000003
  %17 = zext i32 %15 to i64
  %18 = add i64 %16, %17
  %19 = getelementptr inbounds nuw i8, ptr %4, i64 12
  %20 = load i32, ptr %19, align 4
  %21 = mul i64 %18, 1000003
  %22 = zext i32 %20 to i64
  %23 = add i64 %21, %22
  %24 = getelementptr inbounds nuw i8, ptr %4, i64 16
  %25 = load i32, ptr %24, align 16
  %26 = mul i64 %23, 1000003
  %27 = zext i32 %25 to i64
  %28 = add i64 %26, %27
  %29 = getelementptr inbounds nuw i8, ptr %4, i64 20
  %30 = load i32, ptr %29, align 4
  %31 = mul i64 %28, 1000003
  %32 = zext i32 %30 to i64
  %33 = add i64 %31, %32
  %34 = getelementptr inbounds nuw i8, ptr %4, i64 24
  %35 = load i32, ptr %34, align 8
  %36 = mul i64 %33, 1000003
  %37 = zext i32 %35 to i64
  %38 = add i64 %36, %37
  %39 = getelementptr inbounds nuw i8, ptr %4, i64 28
  %40 = load i32, ptr %39, align 4
  %41 = mul i64 %38, 1000003
  %42 = zext i32 %40 to i64
  %43 = add i64 %41, %42
  %44 = getelementptr inbounds nuw i8, ptr %4, i64 32
  %45 = load i32, ptr %44, align 16
  %46 = mul i64 %43, 1000003
  %47 = zext i32 %45 to i64
  %48 = add i64 %46, %47
  %49 = getelementptr inbounds nuw i8, ptr %4, i64 36
  %50 = load i32, ptr %49, align 4
  %51 = mul i64 %48, 1000003
  %52 = zext i32 %50 to i64
  %53 = add i64 %51, %52
  %54 = getelementptr inbounds nuw i8, ptr %4, i64 40
  %55 = load i32, ptr %54, align 8
  %56 = mul i64 %53, 1000003
  %57 = zext i32 %55 to i64
  %58 = add i64 %56, %57
  %59 = getelementptr inbounds nuw i8, ptr %4, i64 44
  %60 = load i32, ptr %59, align 4
  %61 = mul i64 %58, 1000003
  %62 = zext i32 %60 to i64
  %63 = add i64 %61, %62
  %64 = getelementptr inbounds nuw i8, ptr %4, i64 48
  %65 = load i32, ptr %64, align 16
  %66 = mul i64 %63, 1000003
  %67 = zext i32 %65 to i64
  %68 = add i64 %66, %67
  %69 = getelementptr inbounds nuw i8, ptr %4, i64 52
  %70 = load i32, ptr %69, align 4
  %71 = mul i64 %68, 1000003
  %72 = zext i32 %70 to i64
  %73 = add i64 %71, %72
  %74 = getelementptr inbounds nuw i8, ptr %4, i64 56
  %75 = load i32, ptr %74, align 8
  %76 = mul i64 %73, 1000003
  %77 = zext i32 %75 to i64
  %78 = add i64 %76, %77
  %79 = getelementptr inbounds nuw i8, ptr %4, i64 60
  %80 = load i32, ptr %79, align 4
  %81 = mul i64 %78, 1000003
  %82 = zext i32 %80 to i64
  %83 = add i64 %81, %82
  %84 = add nuw nsw i64 %2, 1
  %85 = icmp eq i64 %84, 3
  br i1 %85, label %86, label %1, !llvm.loop !10

86:                                               ; preds = %1
  %87 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i64 noundef %83)
  ret i32 0
}

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr noundef readonly captures(none), ...) local_unnamed_addr #2

attributes #0 = { mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: readwrite) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #1 = { nofree nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #2 = { nofree nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }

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
!9 = !{!7, !7, i64 0}
!10 = distinct !{!10, !11}
!11 = !{!"llvm.loop.mustprogress"}
