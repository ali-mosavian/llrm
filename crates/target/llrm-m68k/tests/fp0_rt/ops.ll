target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16"
declare double @scale(double)
declare float @scalef(float)
declare double @pow(double, double)
declare double @llvm.cos.f64(double)
declare double @llvm.rint.f64(double)
; the exponent moved by one, no runtime call: nothing else leaves the result
; in %fp0
define double @twice(double %x) #0 {
  %b = bitcast double %x to i64
  %c = add i64 %b, 4503599627370496
  %r = bitcast i64 %c to double
  ret double %r
}
define float @half(float %x) #0 {
  %b = bitcast float %x to i32
  %c = sub i32 %b, 8388608
  %r = bitcast i32 %c to float
  ret float %r
}
define void @results(double %x, ptr %out) #0 {
  %p = call double @pow(double %x, double 10.0)
  %p.i = fptosi double %p to i32
  store i32 %p.i, ptr %out, align 2
  %d = fadd double %x, 3.0
  %m = frem double 17.0, %d
  %m.i = fptosi double %m to i32
  %o1 = getelementptr i8, ptr %out, i32 4
  store i32 %m.i, ptr %o1, align 2
  %z = fmul double %x, 0.0
  %c = call double @llvm.cos.f64(double %z)
  %c100 = fmul double %c, 100.0
  %c.i = fptosi double %c100 to i32
  %o2 = getelementptr i8, ptr %out, i32 8
  store i32 %c.i, ptr %o2, align 2
  %y = fmul double %x, 1.6
  %r = call double @llvm.rint.f64(double %y)
  %r.i = fptosi double %r to i32
  %o3 = getelementptr i8, ptr %out, i32 12
  store i32 %r.i, ptr %o3, align 2
  %s = call double @scale(double %x)
  %s.i = fptosi double %s to i32
  %o4 = getelementptr i8, ptr %out, i32 16
  store i32 %s.i, ptr %o4, align 2
  %xf = fptrunc double %x to float
  %sf = call float @scalef(float %xf)
  %sf.d = fpext float %sf to double
  %sf.i = fptosi double %sf.d to i32
  %o5 = getelementptr i8, ptr %out, i32 20
  store i32 %sf.i, ptr %o5, align 2
  ret void
}
attributes #0 = { "target-cpu"="M68020" "target-features"="+isa-68881" }
