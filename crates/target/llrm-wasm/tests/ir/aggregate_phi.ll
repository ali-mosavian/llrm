target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
target triple = "wasm32-unknown-unknown"

declare void @take(i32, i64)

define void @chosen(i1 %c, i32 %a, i64 %b) {
entry:
  br i1 %c, label %one, label %done

one:
  call void @take(i32 %a, i64 %b)
  %x0 = insertvalue { i32, i64 } poison, i32 7, 0
  %x1 = insertvalue { i32, i64 } %x0, i64 9, 1
  br label %done

done:
  %r = phi { i32, i64 } [ %x1, %one ], [ { i32 1, i64 2 }, %entry ]
  %n = extractvalue { i32, i64 } %r, 0
  %w = extractvalue { i32, i64 } %r, 1
  call void @take(i32 %n, i64 %w)
  ret void
}
