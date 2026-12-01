target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

declare i64 @exec_pop()
declare i32 @strg_sub(ptr, i16)
declare i32 @strg_mask(i64, i16)

define i32 @func_right(ptr %vm) {
  %top = call i64 @exec_pop()
  %buf = getelementptr i8, ptr %vm, i64 55160
  %n = trunc i64 %top to i16
  %neg = sub i16 0, %n
  %r = call i32 @strg_sub(ptr %buf, i16 %neg)
  ret i32 %r
}

define i32 @func_xor(i64 %a, i64 %b) {
  %top = call i64 @exec_pop()
  %m = xor i64 %a, %b
  %n = trunc i64 %top to i16
  %neg = sub i16 0, %n
  %r = call i32 @strg_mask(i64 %m, i16 %neg)
  ret i32 %r
}
