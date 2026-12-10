target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
target triple = "wasm32-unknown-unknown"

@w = global i32 0
@b = global i8 0
@q = global i64 0

define i64 @xchg(i32 %i, i32 %v) {
  store i32 %i, ptr @w
  %old = atomicrmw xchg ptr @w, i32 %v seq_cst
  %new = load i32, ptr @w
  %a = zext i32 %old to i64
  %b = zext i32 %new to i64
  %h = shl i64 %b, 32
  %r = or i64 %a, %h
  ret i64 %r
}

define i64 @add(i32 %i, i32 %v) {
  store i32 %i, ptr @w
  %old = atomicrmw add ptr @w, i32 %v seq_cst
  %new = load i32, ptr @w
  %a = zext i32 %old to i64
  %b = zext i32 %new to i64
  %h = shl i64 %b, 32
  %r = or i64 %a, %h
  ret i64 %r
}

define i64 @sub(i32 %i, i32 %v) {
  store i32 %i, ptr @w
  %old = atomicrmw sub ptr @w, i32 %v seq_cst
  %new = load i32, ptr @w
  %a = zext i32 %old to i64
  %b = zext i32 %new to i64
  %h = shl i64 %b, 32
  %r = or i64 %a, %h
  ret i64 %r
}

define i64 @and(i32 %i, i32 %v) {
  store i32 %i, ptr @w
  %old = atomicrmw and ptr @w, i32 %v seq_cst
  %new = load i32, ptr @w
  %a = zext i32 %old to i64
  %b = zext i32 %new to i64
  %h = shl i64 %b, 32
  %r = or i64 %a, %h
  ret i64 %r
}

define i64 @nand(i32 %i, i32 %v) {
  store i32 %i, ptr @w
  %old = atomicrmw nand ptr @w, i32 %v seq_cst
  %new = load i32, ptr @w
  %a = zext i32 %old to i64
  %b = zext i32 %new to i64
  %h = shl i64 %b, 32
  %r = or i64 %a, %h
  ret i64 %r
}

define i64 @or(i32 %i, i32 %v) {
  store i32 %i, ptr @w
  %old = atomicrmw or ptr @w, i32 %v seq_cst
  %new = load i32, ptr @w
  %a = zext i32 %old to i64
  %b = zext i32 %new to i64
  %h = shl i64 %b, 32
  %r = or i64 %a, %h
  ret i64 %r
}

define i64 @xor(i32 %i, i32 %v) {
  store i32 %i, ptr @w
  %old = atomicrmw xor ptr @w, i32 %v seq_cst
  %new = load i32, ptr @w
  %a = zext i32 %old to i64
  %b = zext i32 %new to i64
  %h = shl i64 %b, 32
  %r = or i64 %a, %h
  ret i64 %r
}

define i64 @max(i32 %i, i32 %v) {
  store i32 %i, ptr @w
  %old = atomicrmw max ptr @w, i32 %v seq_cst
  %new = load i32, ptr @w
  %a = zext i32 %old to i64
  %b = zext i32 %new to i64
  %h = shl i64 %b, 32
  %r = or i64 %a, %h
  ret i64 %r
}

define i64 @min(i32 %i, i32 %v) {
  store i32 %i, ptr @w
  %old = atomicrmw min ptr @w, i32 %v seq_cst
  %new = load i32, ptr @w
  %a = zext i32 %old to i64
  %b = zext i32 %new to i64
  %h = shl i64 %b, 32
  %r = or i64 %a, %h
  ret i64 %r
}

define i64 @umax(i32 %i, i32 %v) {
  store i32 %i, ptr @w
  %old = atomicrmw umax ptr @w, i32 %v seq_cst
  %new = load i32, ptr @w
  %a = zext i32 %old to i64
  %b = zext i32 %new to i64
  %h = shl i64 %b, 32
  %r = or i64 %a, %h
  ret i64 %r
}

define i64 @umin(i32 %i, i32 %v) {
  store i32 %i, ptr @w
  %old = atomicrmw umin ptr @w, i32 %v seq_cst
  %new = load i32, ptr @w
  %a = zext i32 %old to i64
  %b = zext i32 %new to i64
  %h = shl i64 %b, 32
  %r = or i64 %a, %h
  ret i64 %r
}

define i32 @umin8(i32 %i, i32 %v) {
  %n = trunc i32 %i to i8
  %m = trunc i32 %v to i8
  store i8 %n, ptr @b
  %old = atomicrmw umin ptr @b, i8 %m acq_rel
  %new = load i8, ptr @b
  %a = zext i8 %old to i32
  %c = zext i8 %new to i32
  %h = shl i32 %c, 8
  %r = or i32 %a, %h
  ret i32 %r
}

define i64 @add64(i64 %i, i64 %v) {
  store i64 %i, ptr @q
  %old = atomicrmw add ptr @q, i64 %v seq_cst
  %new = load i64, ptr @q
  %r = xor i64 %old, %new
  ret i64 %r
}

define i64 @cas(i32 %i, i32 %e, i32 %v) {
  store i32 %i, ptr @w
  %p = cmpxchg ptr @w, i32 %e, i32 %v seq_cst seq_cst
  %old = extractvalue { i32, i1 } %p, 0
  %ok = extractvalue { i32, i1 } %p, 1
  %new = load i32, ptr @w
  %a = zext i32 %old to i64
  %b = zext i32 %new to i64
  %h = shl i64 %b, 32
  %r = or i64 %a, %h
  %f = zext i1 %ok to i64
  %s = shl i64 %f, 63
  %t = xor i64 %r, %s
  ret i64 %t
}
