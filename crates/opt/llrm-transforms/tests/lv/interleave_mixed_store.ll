target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"

@V = global [1024 x [2 x i32]] zeroinitializer, align 4

define void @f(float %x, i32 %y) {
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %next, %loop ]
  %a = getelementptr inbounds nuw [8 x i8], ptr @V, i64 %i
  store i32 %y, ptr %a, align 4
  %b = getelementptr inbounds nuw i8, ptr %a, i64 4
  store float %x, ptr %b, align 4
  %next = add nuw nsw i64 %i, 1
  %done = icmp eq i64 %next, 1024
  br i1 %done, label %exit, label %loop
exit:
  ret void
}
