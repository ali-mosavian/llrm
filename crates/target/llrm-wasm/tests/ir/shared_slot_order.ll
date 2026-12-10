target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
target triple = "wasm32-unknown-unknown"
declare void @fill(ptr)
declare void @use(ptr)
declare void @llvm.lifetime.start.p0(ptr)
declare void @llvm.lifetime.end.p0(ptr)

define i32 @f(i32 %i, i32 %v) {
  %a = alloca [16 x i32], align 4
  %b = alloca [16 x i32], align 4
  call void @llvm.lifetime.start.p0(ptr %a)
  call void @llvm.lifetime.start.p0(ptr %b)
  call void @fill(ptr %a)
  %p = getelementptr i32, ptr %a, i32 %i
  %x = load i32, ptr %p, align 4
  call void @llvm.lifetime.end.p0(ptr %a)
  store i32 %v, ptr %b, align 4
  call void @use(ptr %b)
  call void @llvm.lifetime.end.p0(ptr %b)
  ret i32 %x
}
