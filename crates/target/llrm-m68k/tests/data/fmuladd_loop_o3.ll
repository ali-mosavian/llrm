target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

@A = global [12 x double] zeroinitializer

define void @fill(i32 %i) nounwind {
entry:
  br label %loop

loop:
  %j = phi i32 [ 0, %entry ], [ %inc, %loop ]
  %d = sub nsw i32 %i, %j
  %c = sitofp i32 %d to double
  %m = call double @llvm.fmuladd.f64(double %c, double 2.500000e-01, double 1.000000e+00)
  %p = getelementptr inbounds [12 x double], ptr @A, i32 0, i32 %j
  store double %m, ptr %p, align 2
  %inc = add nuw nsw i32 %j, 1
  %done = icmp eq i32 %inc, 12
  br i1 %done, label %exit, label %loop

exit:
  ret void
}

declare double @llvm.fmuladd.f64(double, double, double)
