target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
target triple = "wasm32-unknown-unknown"

; writes through a pointer it cannot see through, so the slot stays on the stack
define internal i32 @touch(ptr %p, i32 %v) noinline {
  store volatile i32 %v, ptr %p
  %a = ptrtoint ptr %p to i32
  ret i32 %a
}

; two slots past the stack's 16 bytes, around a call
define i32 @fixed(i32 %v) {
  %a = alloca [4 x i32], align 64
  %b = alloca i32, align 32
  %x = call i32 @touch(ptr %a, i32 %v)
  %y = call i32 @touch(ptr %b, i32 %v)
  %u = load volatile i32, ptr %a
  %w = load volatile i32, ptr %b
  %low = and i32 %x, 63
  %low32 = and i32 %y, 31
  %bad = or i32 %low, %low32
  %sum = add i32 %u, %w
  %scaled = mul i32 %bad, 1000000
  %r = add i32 %sum, %scaled
  ret i32 %r
}

; a leaf, which the red zone would serve without realignment
define i32 @leaf(i32 %v) {
  %a = alloca i32, align 64
  store volatile i32 %v, ptr %a
  %w = load volatile i32, ptr %a
  %p = ptrtoint ptr %a to i32
  %bad = and i32 %p, 63
  %scaled = mul i32 %bad, 1000000
  %r = add i32 %w, %scaled
  ret i32 %r
}

; with a variable-sized object below the realigned frame
define i32 @dynamic(i32 %n) {
  %a = alloca i32, align 32
  %d = alloca i8, i32 %n, align 1
  %x = call i32 @touch(ptr %a, i32 %n)
  %y = call i32 @touch(ptr %d, i32 7)
  %w = load volatile i32, ptr %a
  %bad = and i32 %x, 31
  %scaled = mul i32 %bad, 1000000
  %r = add i32 %w, %scaled
  ret i32 %r
}

; a variable-sized object aligned past the stack, and no fixed one
define i32 @variable(i32 %n) {
  %d = alloca i8, i32 %n, align 64
  %y = call i32 @touch(ptr %d, i32 %n)
  %w = load volatile i32, ptr %d
  %bad = and i32 %y, 63
  %scaled = mul i32 %bad, 1000000
  %r = add i32 %w, %scaled
  ret i32 %r
}

; a fixed slot and a variable-sized object that asks more than it
define i32 @mixed(i32 %n) {
  %a = alloca i32, align 32
  %d = alloca i8, i32 %n, align 64
  %x = call i32 @touch(ptr %a, i32 %n)
  %y = call i32 @touch(ptr %d, i32 7)
  %w = load volatile i32, ptr %a
  %low = and i32 %x, 31
  %low64 = and i32 %y, 63
  %bad = or i32 %low, %low64
  %scaled = mul i32 %bad, 1000000
  %r = add i32 %w, %scaled
  ret i32 %r
}
