target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
target triple = "wasm32-unknown-unknown"
declare i32 @llvm.wasm.memory.grow.i32(i32 immarg, i32)
declare i32 @llvm.wasm.memory.size.i32(i32 immarg)
declare i32 @llvm.wasm.memory.atomic.wait32(ptr, i32, i64)
declare i32 @llvm.wasm.memory.atomic.wait64(ptr, i64, i64)
declare i32 @llvm.wasm.memory.atomic.notify(ptr, i32)
define i32 @grow(i32 %n) #0 {
  %r = call i32 @llvm.wasm.memory.grow.i32(i32 0, i32 %n)
  ret i32 %r
}
define i32 @size() #0 {
  %r = call i32 @llvm.wasm.memory.size.i32(i32 0)
  ret i32 %r
}
define i32 @wait(ptr %p, i32 %e) #0 {
  %r = call i32 @llvm.wasm.memory.atomic.wait32(ptr %p, i32 %e, i64 1000)
  ret i32 %r
}
define i32 @wait8(ptr %p, i64 %e, i64 %t) #0 {
  %r = call i32 @llvm.wasm.memory.atomic.wait64(ptr %p, i64 %e, i64 %t)
  ret i32 %r
}
define void @wake(ptr %p) #0 {
  %r = call i32 @llvm.wasm.memory.atomic.notify(ptr %p, i32 1)
  ret void
}
attributes #0 = { nounwind "target-features"="+atomics,+bulk-memory" }
