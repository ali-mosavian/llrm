target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

@t = internal constant [2 x ptr] [ptr blockaddress(@run, %h0), ptr blockaddress(@run, %h1)]
declare void @use(i32)
define void @run(ptr %ip, ptr %sp) {
entry:
  br label %dispatch
dispatch:
  %op = load i8, ptr %ip
  %w = zext i8 %op to i64
  %s = getelementptr [2 x ptr], ptr @t, i64 0, i64 %w
  %to = load ptr, ptr %s
  indirectbr ptr %to, [label %h0, label %h1]
h0:
  %p0 = getelementptr i8, ptr %ip, i64 4
  %b0 = load i8, ptr %p0
  %e0 = zext i8 %b0 to i32
  %a0 = load i32, ptr %sp
  %r0 = call { i32, i1 } @llvm.ssub.with.overflow.i32(i32 %a0, i32 %e0)
  %o0 = extractvalue { i32, i1 } %r0, 1
  br i1 %o0, label %c0, label %k0
c0:
  br label %join
k0:
  %v0 = extractvalue { i32, i1 } %r0, 0
  %g0 = getelementptr i8, ptr %sp, i64 8
  store i32 %v0, ptr %g0
  br label %join
h1:
  %p1 = getelementptr i8, ptr %ip, i64 2
  %b1 = load i8, ptr %p1
  %e1 = zext i8 %b1 to i32
  %a1 = load i32, ptr %sp
  %r1 = call { i32, i1 } @llvm.sadd.with.overflow.i32(i32 %a1, i32 %e1)
  %o1 = extractvalue { i32, i1 } %r1, 1
  br i1 %o1, label %c1, label %k1
c1:
  br label %join
k1:
  %v1 = extractvalue { i32, i1 } %r1, 0
  %g1 = getelementptr i8, ptr %sp, i64 8
  store i32 %v1, ptr %g1
  br label %join
join:
  %code = phi i32 [ 7, %c0 ], [ 65535, %k0 ], [ 7, %c1 ], [ 65535, %k1 ]
  %ok = icmp eq i32 %code, 65535
  br i1 %ok, label %dispatch, label %fail
fail:
  call void @use(i32 %code)
  ret void
}
declare { i32, i1 } @llvm.sadd.with.overflow.i32(i32, i32)
declare { i32, i1 } @llvm.ssub.with.overflow.i32(i32, i32)
