; A load, a store that may reach the same cell, then the same load again: the
; second load reads what the store left (load_across_store_main.c calls each
; with p == q).

target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

define i32 @ptr_reload(ptr %p, ptr %q, ptr %r) {
  %a = load ptr, ptr %p, align 2
  store ptr %r, ptr %q, align 2
  %b = load ptr, ptr %p, align 2
  %x = load i32, ptr %a, align 2
  %y = load i32, ptr %b, align 2
  %s = add i32 %x, %y
  ret i32 %s
}

define i32 @int_reload(ptr %p, ptr %q, i32 %v) {
  %a = load i32, ptr %p, align 2
  store i32 %v, ptr %q, align 2
  %b = load i32, ptr %p, align 2
  %x = xor i32 %a, %b
  ret i32 %x
}
