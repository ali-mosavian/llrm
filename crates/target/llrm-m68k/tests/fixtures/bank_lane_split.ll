; QB suggest.c `sugg_program`, reduced (llvm-reduce) to the split that refused.
target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-f80:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

define i1 @sugg_program(ptr %0, i16 %1, i1 %2, i1 %3, i8 %4) {
  br label %._crit_edge13

._crit_edge13:                                    ; preds = %18, %6, %._crit_edge13, %5
  %.012 = phi i32 [ 0, %5 ], [ 1, %6 ], [ 0, %18 ], [ 0, %._crit_edge13 ]
  %.010 = phi i8 [ 0, %5 ], [ 0, %._crit_edge13 ], [ %4, %18 ], [ %4, %6 ]
  br i1 %2, label %._crit_edge13, label %6

6:                                                ; preds = %._crit_edge13
  %7 = load i32, ptr %0, align 2
  br i1 %3, label %8, label %._crit_edge13

8:                                                ; preds = %6
  %9 = trunc i32 %7 to i8
  %10 = trunc i8 %9 to i1
  %11 = icmp ne i16 %1, 0
  %or.cond = and i1 %10, %11
  br i1 %or.cond, label %12, label %13

12:                                               ; preds = %8
  ret i1 false

13:                                               ; preds = %8
  %14 = call i8 @sugg_match(i16 %1)
  %15 = zext i8 %.010 to i32
  %16 = icmp eq i32 %15, 0
  br i1 %16, label %18, label %17

17:                                               ; preds = %13
  ret i1 false

18:                                               ; preds = %13
  %19 = trunc i32 %7 to i16
  call void null(ptr null, ptr null, i16 0, i8 0, i8 0, i16 %19)
  store i32 %.012, ptr %0, align 2
  br label %._crit_edge13
}

declare i8 @sugg_match(i16)
