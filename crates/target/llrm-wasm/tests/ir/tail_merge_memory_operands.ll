target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
target triple = "wasm32-unknown-unknown"
declare void @g(i32)
declare void @h(i32)
define void @volatile_and_plain(i32 %k, i32 %c, i32 %x, ptr %p, ptr %q, ptr %r) #0 {
  %t = icmp eq i32 %k, 0
  br i1 %t, label %a, label %b
a:
  call void @g(i32 %x)
  store volatile i32 %x, ptr %p, align 4
  store i32 %c, ptr %q, align 4
  store i32 %x, ptr %r, align 4
  ret void
b:
  call void @h(i32 %x)
  store i32 %x, ptr %p, align 4
  store volatile i32 %c, ptr %q, align 4
  store i32 %x, ptr %r, align 4
  ret void
}
attributes #0 = { nounwind }
