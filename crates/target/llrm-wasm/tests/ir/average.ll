target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
target triple = "wasm32"

define i32 @average(i32 %a, i32 %b) optsize {
  %x = zext i32 %a to i64
  %y = zext i32 %b to i64
  %s = add nuw nsw i64 %y, %x
  %h = lshr i64 %s, 1
  %r = trunc i64 %h to i32
  ret i32 %r
}
