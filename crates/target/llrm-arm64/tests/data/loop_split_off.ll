target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"

define i32 @f(ptr %p, i32 %n) {
entry:
  %g = icmp slt i32 2, %n
  br i1 %g, label %loop, label %out
loop:
  %i = phi i32 [ 2, %entry ], [ %i.next, %test ]
  %acc = phi i32 [ 0, %entry ], [ %acc.next, %test ]
  %c = icmp slt i32 %i, 32
  br i1 %c, label %yes, label %no
yes:
  %ip = zext i32 %i to i64
  %q = getelementptr i32, ptr %p, i64 %ip
  %v = load i32, ptr %q
  %a = add i32 %acc, %v
  br label %test
no:
  %b = mul i32 %acc, 3
  %b1 = add i32 %b, 1
  br label %test
test:
  %acc.next = phi i32 [ %a, %yes ], [ %b1, %no ]
  %i.next = add nsw i32 %i, 1
  %go = icmp slt i32 %i.next, %n
  br i1 %go, label %loop, label %done
done:
  ret i32 %acc.next
out:
  ret i32 0
}
