target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"

define void @same_place(ptr noalias %d, ptr noalias %s, double %k) {
  %s1 = getelementptr inbounds double, ptr %s, i64 1
  %d1 = getelementptr inbounds double, ptr %d, i64 1
  %v0 = load double, ptr %s, align 8
  store double %k, ptr %s, align 8
  %v1 = load double, ptr %s1, align 8
  %m0 = fsub double %v0, %k
  %m1 = fsub double %v1, %k
  store double %m0, ptr %d, align 8
  store double %m1, ptr %d1, align 8
  ret void
}

define void @unknown_place(ptr noalias %d, ptr %s, ptr %q, double %k) {
  %s1 = getelementptr inbounds double, ptr %s, i64 1
  %d1 = getelementptr inbounds double, ptr %d, i64 1
  %v0 = load double, ptr %s, align 8
  store double %k, ptr %q, align 8
  %v1 = load double, ptr %s1, align 8
  %m0 = fsub double %v0, %k
  %m1 = fsub double %v1, %k
  store double %m0, ptr %d, align 8
  store double %m1, ptr %d1, align 8
  ret void
}
