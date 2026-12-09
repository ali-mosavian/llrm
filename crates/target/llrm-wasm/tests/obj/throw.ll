target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
target triple = "wasm32-unknown-unknown"

declare void @llvm.wasm.throw(i32 immarg, ptr)
declare void @before(i32, i32)

define void @jump(i32 %n, ptr %env) #0 {
  call void @before(i32 %n, i32 %n)
  call void @llvm.wasm.throw(i32 1, ptr %env)
  unreachable
}

define void @raise(ptr %object) #0 {
  call void @llvm.wasm.throw(i32 0, ptr %object)
  unreachable
}

attributes #0 = { "target-features"="+exception-handling" }
