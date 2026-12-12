target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"


; QB select_op: for (i = 0; i < 3 && fl & cells[i]; i++) op[i] = tab[op[i]] + k.
@cells = internal constant [3 x i8] c"\02\10\20"

define void @shape(ptr %op, i8 %fl, ptr %tab, i32 %k) {
entry:
  br label %head

head:
  %i = phi i64 [ 0, %entry ], [ %i1, %body ]
  %c = icmp ult i64 %i, 3
  br i1 %c, label %test, label %exit

test:
  %cell = getelementptr [3 x i8], ptr @cells, i64 0, i64 %i
  %m = load i8, ptr %cell
  %a = and i8 %m, %fl
  %nz = icmp ne i8 %a, 0
  br i1 %nz, label %body, label %exit

body:
  %off = shl i64 %i, 2
  %q = getelementptr i8, ptr %op, i64 %off
  %v = load i32, ptr %q
  %e = getelementptr i32, ptr %tab, i32 %v
  %w = load i32, ptr %e
  %r = add i32 %w, %k
  store i32 %r, ptr %q
  %i1 = add i64 %i, 1
  br label %head

exit:
  ret void
}
