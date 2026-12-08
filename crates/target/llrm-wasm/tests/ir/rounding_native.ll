target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
target triple = "wasm32-unknown-unknown"
define double @fl(double %x) { %r = call double @llvm.floor.f64(double %x)
  ret double %r }
define float @ce(float %x) { %r = call float @llvm.ceil.f32(float %x)
  ret float %r }
define double @tr(double %x) { %r = call double @llvm.trunc.f64(double %x)
  ret double %r }
define double @ne(double %x) { %r = call double @llvm.nearbyint.f64(double %x)
  ret double %r }
define double @ev(double %x) { %r = call double @llvm.roundeven.f64(double %x)
  ret double %r }
define double @ri(double %x) { %r = call double @llvm.rint.f64(double %x)
  ret double %r }
define double @ro(double %x) { %r = call double @llvm.round.f64(double %x)
  ret double %r }
define float @rf(float %x) { %r = call float @llvm.round.f32(float %x)
  ret float %r }
declare double @llvm.floor.f64(double)
declare float @llvm.ceil.f32(float)
declare double @llvm.trunc.f64(double)
declare double @llvm.nearbyint.f64(double)
declare double @llvm.roundeven.f64(double)
declare double @llvm.rint.f64(double)
declare double @llvm.round.f64(double)
declare float @llvm.round.f32(float)
