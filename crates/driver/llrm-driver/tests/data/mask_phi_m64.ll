target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"
@a = global [64 x i8] zeroinitializer
@b = global [64 x i8] zeroinitializer

define i8 @f(i1 %c) {
entry:
  %pa = load <16 x i8>, ptr @a
  %pb = load <16 x i8>, ptr @b
  %m1 = icmp eq <16 x i8> %pa, %pb
  br i1 %c, label %l, label %r

l:
  %qa = load <16 x i8>, ptr getelementptr (i8, ptr @a, i64 16)
  %m2 = icmp eq <16 x i8> %qa, %pb
  br label %j

r:
  br label %j

j:
  %m = phi <16 x i1> [ %m1, %r ], [ %m2, %l ]
  %s = select <16 x i1> %m, <16 x i8> <i8 -1, i8 -1, i8 -1, i8 -1, i8 -1, i8 -1, i8 -1, i8 -1, i8 -1, i8 -1, i8 -1, i8 -1, i8 -1, i8 -1, i8 -1, i8 -1>, <16 x i8> <i8 0, i8 1, i8 2, i8 3, i8 4, i8 5, i8 6, i8 7, i8 8, i8 9, i8 10, i8 11, i8 12, i8 13, i8 14, i8 15>
  %x = call i8 @llvm.vector.reduce.umin.v16i8(<16 x i8> %s)
  ret i8 %x
}
declare i8 @llvm.vector.reduce.umin.v16i8(<16 x i8>)
