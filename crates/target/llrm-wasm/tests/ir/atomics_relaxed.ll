target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
target triple = "wasm32-unknown-unknown"
define i32 @load_monotonic(ptr %p) #0 {
  %r = load atomic i32, ptr %p monotonic, align 4
  ret i32 %r
}
define i32 @load_seq_cst(ptr %p) #0 {
  %r = load atomic i32, ptr %p seq_cst, align 4
  ret i32 %r
}
define void @store_release(ptr %p, i32 %v) #0 {
  store atomic i32 %v, ptr %p release, align 4
  ret void
}
define void @store8_release(ptr %p, i32 %v) #0 {
  %b = trunc i32 %v to i8
  store atomic i8 %b, ptr %p release, align 1
  ret void
}
define i32 @add_acq_rel(ptr %p, i32 %v) #0 {
  %r = atomicrmw add ptr %p, i32 %v acq_rel, align 4
  ret i32 %r
}
define i32 @cas_acquire(ptr %p, i32 %e, i32 %n) #0 {
  %r = cmpxchg ptr %p, i32 %e, i32 %n acquire monotonic, align 4
  %o = extractvalue { i32, i1 } %r, 0
  ret i32 %o
}
define i32 @cas_failure_seq_cst(ptr %p, i32 %e, i32 %n) #0 {
  %r = cmpxchg ptr %p, i32 %e, i32 %n monotonic seq_cst, align 4
  %o = extractvalue { i32, i1 } %r, 0
  ret i32 %o
}
define void @fence_acquire() #0 {
  fence acquire
  ret void
}
define void @fence_seq_cst() #0 {
  fence seq_cst
  ret void
}
attributes #0 = { nounwind "target-features"="+atomics,+bulk-memory,+relaxed-atomics" }
