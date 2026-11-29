target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

define double @sd(double %x) {
  %i = fptosi double %x to i64
  %d = sitofp i64 %i to double
  ret double %d
}

define double @ud(double %x) {
  %i = fptoui double %x to i64
  %d = uitofp i64 %i to double
  ret double %d
}

define float @ss(float %x) {
  %i = fptosi float %x to i32
  %d = sitofp i32 %i to float
  ret float %d
}

define float @us(float %x) {
  %i = fptoui float %x to i32
  %d = uitofp i32 %i to float
  ret float %d
}
