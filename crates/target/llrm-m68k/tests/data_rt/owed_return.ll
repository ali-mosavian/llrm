; owed_return.c (clang -O1): the one-call path returns with its pushed arguments owed
target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"
define dso_local i32 @owed(i32 noundef %0, i32 noundef %1) local_unnamed_addr {
  %3 = alloca [4 x i32], align 2
  %4 = icmp sgt i32 %0, 0
  br i1 %4, label %5, label %7
5:
  %6 = tail call i32 @six(i32 noundef %0, i32 noundef %1, i32 noundef 1, i32 noundef 2, i32 noundef 3, i32 noundef 4)
  br label %13
7:
  call void @llvm.lifetime.start.p0(ptr nonnull %3)
  call void @fill(ptr noundef nonnull %3)
  %8 = load i32, ptr %3, align 2
  %9 = getelementptr inbounds nuw i8, ptr %3, i32 12
  %10 = load i32, ptr %9, align 2
  %11 = add i32 %8, %1
  %12 = add i32 %11, %10
  call void @llvm.lifetime.end.p0(ptr nonnull %3)
  br label %13
13:
  %14 = phi i32 [ %6, %5 ], [ %12, %7 ]
  ret i32 %14
}
declare i32 @six(i32 noundef, i32 noundef, i32 noundef, i32 noundef, i32 noundef, i32 noundef) local_unnamed_addr
declare void @llvm.lifetime.start.p0(ptr captures(none))
declare void @fill(ptr noundef) local_unnamed_addr
declare void @llvm.lifetime.end.p0(ptr captures(none))
