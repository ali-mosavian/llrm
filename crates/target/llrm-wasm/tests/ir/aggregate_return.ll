target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
target triple = "wasm32-unknown-unknown"

declare { ptr, i32 } @far_pair(i32)
declare { i32 } @one(i32)

define { ptr, i32 } @pair(ptr %p, i32 %n) {
  %a = insertvalue { ptr, i32 } poison, ptr %p, 0
  %b = insertvalue { ptr, i32 } %a, i32 %n, 1
  ret { ptr, i32 } %b
}

define i32 @use_pair(i32 %n) {
  %r = call { ptr, i32 } @far_pair(i32 %n)
  %v = extractvalue { ptr, i32 } %r, 1
  ret i32 %v
}

define { i32 } @wrapped(i32 %n) {
  %r = call { i32 } @one(i32 %n)
  ret { i32 } %r
}

define i32 @split([2 x i32] %v) {
  %a = extractvalue [2 x i32] %v, 0
  %b = extractvalue [2 x i32] %v, 1
  %s = sub i32 %a, %b
  ret i32 %s
}
