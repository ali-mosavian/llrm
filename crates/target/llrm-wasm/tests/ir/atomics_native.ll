target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
target triple = "wasm32-unknown-unknown"
define i32 @add(ptr %p, i32 %v) #0 {
  %r = atomicrmw add ptr %p, i32 %v seq_cst, align 4
  ret i32 %r
}
define i32 @xchg(ptr %p, i32 %v) #0 {
  %r = atomicrmw xchg ptr %p, i32 %v seq_cst, align 4
  ret i32 %r
}
define i32 @cas(ptr %p, i32 %e, i32 %n) #0 {
  %r = cmpxchg ptr %p, i32 %e, i32 %n seq_cst seq_cst, align 4
  %o = extractvalue { i32, i1 } %r, 0
  ret i32 %o
}
define i1 @cas_ok(ptr %p, i32 %e, i32 %n) #0 {
  %r = cmpxchg ptr %p, i32 %e, i32 %n acquire monotonic, align 4
  %ok = extractvalue { i32, i1 } %r, 1
  ret i1 %ok
}
define i32 @load(ptr %p) #0 {
  %r = load atomic i32, ptr %p acquire, align 4
  ret i32 %r
}
define void @store(ptr %p, i32 %v) #0 {
  store atomic i32 %v, ptr %p release, align 4
  fence seq_cst
  ret void
}
define i8 @add8(ptr %p, i8 %v) #0 {
  %r = atomicrmw add ptr %p, i8 %v seq_cst, align 1
  ret i8 %r
}
define i64 @add64(ptr %p, i64 %v) #0 {
  %r = atomicrmw add ptr %p, i64 %v seq_cst, align 8
  ret i64 %r
}
attributes #0 = { nounwind "target-features"="+atomics,+bulk-memory" }
