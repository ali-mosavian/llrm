target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"
@infile = global i32 0, align 4
@bad = global i1 false, align 4
@inpos = global i32 0, align 4
@inlen = global i32 0, align 4
@inbuf = global [512 x i8] zeroinitializer, align 16
@bitcnt = global i32 0, align 4
@bitbuf = global i32 0, align 4

define i32 @getbit() {
entry:
  %0 = load i32, ptr @bitcnt, align 4
  %cmp = icmp eq i32 %0, 0
  br i1 %cmp, label %if.then, label %if.end5

if.then:
  %1 = load i32, ptr @inpos, align 4
  %2 = load i32, ptr @inlen, align 4
  %cmp4 = icmp eq i32 %1, %2
  br i1 %cmp4, label %3, label %7

3:
  %4 = load i32, ptr @infile, align 4
  %call3 = call i32 @read_more(i32 noundef %4, ptr noundef @inbuf, i64 noundef 512)
  store i32 %call3, ptr @inlen, align 4
  store i32 0, ptr @inpos, align 4
  %5 = icmp slt i32 %call3, 1
  br i1 %5, label %6, label %7

6:
  store i32 0, ptr @inlen, align 4
  store i1 true, ptr @bad, align 4
  store i32 0, ptr @bitbuf, align 4
  br label %if.end5

7:
  %8 = phi i32 [ %call3, %3 ], [ %2, %if.then ]
  %9 = phi i32 [ 0, %3 ], [ %1, %if.then ]
  %inc1 = add nuw nsw i32 %9, 1
  store i32 %inc1, ptr @inpos, align 4
  %idxprom1 = zext nneg i32 %9 to i64
  %10 = getelementptr inbounds nuw i8, ptr @inbuf, i64 %idxprom1
  %11 = load i8, ptr %10, align 1
  %conv1 = zext i8 %11 to i32
  store i32 %conv1, ptr @bitbuf, align 4
  %12 = icmp eq i32 %conv1, 255
  br i1 %12, label %land.lhs.true, label %if.end5

land.lhs.true:
  %cmp2 = icmp eq i32 %inc1, %8
  br i1 %cmp2, label %13, label %17

13:
  %14 = load i32, ptr @infile, align 4
  %call1 = call i32 @read_more(i32 noundef %14, ptr noundef @inbuf, i64 noundef 512)
  store i32 %call1, ptr @inlen, align 4
  store i32 0, ptr @inpos, align 4
  %15 = icmp slt i32 %call1, 1
  br i1 %15, label %16, label %17

16:
  store i32 0, ptr @inlen, align 4
  store i1 true, ptr @bad, align 4
  br label %if.end5

17:
  %18 = phi i32 [ 0, %13 ], [ %inc1, %land.lhs.true ]
  %inc = add nuw nsw i32 %18, 1
  store i32 %inc, ptr @inpos, align 4
  %idxprom = zext nneg i32 %18 to i64
  %19 = getelementptr inbounds nuw i8, ptr @inbuf, i64 %idxprom
  %20 = load i8, ptr %19, align 1
  %21 = icmp eq i8 %20, 0
  br i1 %21, label %if.end5, label %if.then4

if.then4:
  store i1 true, ptr @bad, align 4
  br label %if.end5

if.end5:
  %22 = phi i32 [ %0, %entry ], [ 8, %16 ], [ 8, %6 ], [ 8, %17 ], [ 8, %if.then4 ], [ 8, %7 ]
  %dec = add nsw i32 %22, -1
  store i32 %dec, ptr @bitcnt, align 4
  %23 = load i32, ptr @bitbuf, align 4
  %shr = lshr i32 %23, %dec
  %and = and i32 %shr, 1
  ret i32 %and
}
declare i32 @read_more(i32, ptr, i64)
