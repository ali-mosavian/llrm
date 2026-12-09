; call_clobbers_flags at -O3: a specialisation of `pick` calls one of `callee`
; in the next iteration, so its return is solved again after `main` read it.
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"

declare void @report(i64)

define internal i32 @callee(i32 %x) noinline {
entry:
  %cmp = icmp slt i32 %x, 5
  br i1 %cmp, label %low, label %high

low:
  %add = add nsw i32 %x, 100
  br label %done

high:
  %mul = mul nsw i32 %x, 3
  br label %done

done:
  %r = phi i32 [ %add, %low ], [ %mul, %high ]
  ret i32 %r
}

define internal i32 @pick(i32 %n) noinline {
entry:
  %sub = sub nsw i32 %n, 12
  %call = call i32 @callee(i32 %sub)
  %cmp = icmp eq i32 %n, 12
  br i1 %cmp, label %first, label %other

first:
  %one = add nsw i32 %call, 1
  br label %done

other:
  %two = add nsw i32 %call, 2
  br label %done

done:
  %r = phi i32 [ %one, %first ], [ %two, %other ]
  ret i32 %r
}

define i32 @main() {
entry:
  %a = call i32 @pick(i32 12)
  %wa = sext i32 %a to i64
  call void @report(i64 %wa)
  %b = call i32 @pick(i32 13)
  %wb = sext i32 %b to i64
  call void @report(i64 %wb)
  %c = call i32 @pick(i32 30)
  %wc = sext i32 %c to i64
  call void @report(i64 %wc)
  ret i32 0
}
