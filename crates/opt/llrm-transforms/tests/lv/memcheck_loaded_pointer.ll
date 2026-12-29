target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"

define void @f(ptr %from, ptr %holder, i32 %n) {
entry:
  %some = icmp sgt i32 %n, 0
  br i1 %some, label %ph, label %done

ph:
  %source = load ptr, ptr %from, align 8
  %count = zext nneg i32 %n to i64
  %target = load ptr, ptr %holder, align 8
  br label %loop

loop:
  %i = phi i64 [ 0, %ph ], [ %next, %loop ]
  %a = getelementptr inbounds i32, ptr %source, i64 %i
  %v = load i32, ptr %a, align 4
  %b = getelementptr inbounds i32, ptr %target, i64 %i
  store i32 %v, ptr %b, align 4
  %next = add nuw nsw i64 %i, 1
  %end = icmp eq i64 %next, %count
  br i1 %end, label %done, label %loop

done:
  ret void
}
