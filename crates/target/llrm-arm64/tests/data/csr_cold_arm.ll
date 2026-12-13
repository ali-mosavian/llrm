target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

declare i8 @get(ptr noundef)
declare i1 @wraps(ptr noundef, i8 noundef)
declare void @emit(ptr noundef, i8 noundef)
declare void @sink(ptr noundef, i8 noundef)

define void @put(ptr noundef %0, i8 noundef %1) {
  %3 = getelementptr inbounds nuw i8, ptr %0, i64 16
  %4 = load i8, ptr %3, align 8
  %5 = icmp sgt i8 %4, -1
  br i1 %5, label %16, label %6

6:                                                ; preds = %2
  %7 = getelementptr inbounds nuw i8, ptr %0, i64 20
  %8 = load i32, ptr %7, align 4
  %9 = icmp ult i32 %8, 65520
  br i1 %9, label %10, label %74

10:                                               ; preds = %6
  %11 = getelementptr inbounds nuw i8, ptr %0, i64 48
  %12 = load ptr, ptr %11, align 8
  %13 = add nuw nsw i32 %8, 1
  store i32 %13, ptr %7, align 4
  %14 = zext nneg i32 %8 to i64
  %15 = getelementptr inbounds nuw i8, ptr %12, i64 %14
  store i8 %1, ptr %15, align 1
  br label %74

16:                                               ; preds = %2
  %17 = icmp samesign ult i8 %4, 64
  br i1 %17, label %24, label %18

18:                                               ; preds = %16
  %19 = tail call i8 @get(ptr noundef nonnull %0)
  %20 = icmp eq i8 %19, %1
  br i1 %20, label %74, label %21

21:                                               ; preds = %18
  %22 = load i8, ptr %3, align 8
  %23 = or i8 %22, 1
  store i8 %23, ptr %3, align 8
  br label %74

24:                                               ; preds = %16
  %25 = icmp eq i8 %1, 13
  br i1 %25, label %63, label %26

26:                                               ; preds = %24
  %27 = load ptr, ptr %0, align 8
  %28 = getelementptr inbounds nuw i8, ptr %27, i64 688
  %29 = load i8, ptr %28, align 8
  %30 = icmp eq i8 %29, 0
  br i1 %30, label %63, label %31

31:                                               ; preds = %26
  %32 = getelementptr inbounds nuw i8, ptr %0, i64 17
  %33 = load i8, ptr %32, align 1
  %34 = tail call i1 @wraps(ptr noundef nonnull %27, i8 noundef %33)
  br i1 %34, label %35, label %63

35:                                               ; preds = %31
  %36 = load i8, ptr %3, align 8
  %37 = icmp sgt i8 %36, -1
  br i1 %37, label %48, label %38

38:                                               ; preds = %35
  %39 = getelementptr inbounds nuw i8, ptr %0, i64 20
  %40 = load i32, ptr %39, align 4
  %41 = icmp ult i32 %40, 65520
  br i1 %41, label %42, label %63

42:                                               ; preds = %38
  %43 = getelementptr inbounds nuw i8, ptr %0, i64 48
  %44 = load ptr, ptr %43, align 8
  %45 = add nuw nsw i32 %40, 1
  store i32 %45, ptr %39, align 4
  %46 = zext nneg i32 %40 to i64
  %47 = getelementptr inbounds nuw i8, ptr %44, i64 %46
  store i8 13, ptr %47, align 1
  br label %63

48:                                               ; preds = %35
  %49 = icmp samesign ult i8 %36, 64
  br i1 %49, label %56, label %50

50:                                               ; preds = %48
  %51 = tail call i8 @get(ptr noundef nonnull %0)
  %52 = icmp eq i8 %51, 13
  br i1 %52, label %63, label %53

53:                                               ; preds = %50
  %54 = load i8, ptr %3, align 8
  %55 = or i8 %54, 1
  store i8 %55, ptr %3, align 8
  br label %63

56:                                               ; preds = %48
  store i8 0, ptr %32, align 1
  %57 = load ptr, ptr %0, align 8
  %58 = getelementptr inbounds nuw i8, ptr %57, i64 688
  %59 = load i8, ptr %58, align 8
  %60 = icmp eq i8 %59, 0
  br i1 %60, label %62, label %61

61:                                               ; preds = %56
  tail call void @emit(ptr noundef nonnull %57, i8 noundef 13)
  br label %63

62:                                               ; preds = %56
  tail call void @sink(ptr noundef nonnull %0, i8 noundef 13)
  br label %63

63:                                               ; preds = %62, %61, %53, %50, %42, %38, %31, %26, %24
  %64 = getelementptr inbounds nuw i8, ptr %0, i64 17
  %65 = load i8, ptr %64, align 1
  %66 = add i8 %65, 1
  %67 = select i1 %25, i8 0, i8 %66
  store i8 %67, ptr %64, align 1
  %68 = load ptr, ptr %0, align 8
  %69 = getelementptr inbounds nuw i8, ptr %68, i64 688
  %70 = load i8, ptr %69, align 8
  %71 = icmp eq i8 %70, 0
  br i1 %71, label %73, label %72

72:                                               ; preds = %63
  tail call void @emit(ptr noundef nonnull %68, i8 noundef %1)
  br label %74

73:                                               ; preds = %63
  tail call void @sink(ptr noundef nonnull %0, i8 noundef %1)
  br label %74

74:                                               ; preds = %18, %21, %6, %10, %73, %72
  ret void
}
