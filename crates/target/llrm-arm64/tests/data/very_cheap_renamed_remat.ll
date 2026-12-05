target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

@main.ns = constant [6 x i16] [i16 0, i16 1, i16 2, i16 17, i16 64, i16 100]
@a = global [160 x i16] zeroinitializer
@b = external global [160 x i16]
@L = external global [40 x i64]

define i32 @main(i16 %inc85, i16 %t.0, ptr %main.ns, i64 %idxprom, ptr %arrayidx, i16 %0) #0 {
entry:
  br label %for.cond

for.cond:                                         ; preds = %for.cond, %entry
  %t.01 = phi i16 [ 0, %entry ], [ %inc85, %for.cond ]
  %idxprom2 = sext i16 %inc85 to i64
  %arrayidx3 = getelementptr [6 x i16], ptr %main.ns, i64 0, i64 %idxprom
  %1 = load i16, ptr %main.ns, align 2
  store i32 0, ptr null, align 4
  %call = call i64 @sum(ptr @a, i16 160)
  store volatile i64 %call, ptr null, align 8
  %call18 = call i64 @sum(ptr null, i16 64)
  store volatile i64 %call18, ptr null, align 8
  call void @scroll_up(i16 %1)
  %call20 = call i64 @sum(ptr @a, i16 160)
  store volatile i64 %call20, ptr null, align 8
  store i32 0, ptr null, align 4
  call void @scroll_down(i16 %1, ptr null)
  store volatile i16 %inc85, ptr null, align 2
  store volatile i16 %t.0, ptr null, align 2
  %add82 = or i64 0, %idxprom
  %conv81 = sext i16 %1 to i64
  %2 = call i16 @fill_long(i16 0, i64 %conv81)
  %inc854 = or i16 %inc85, 1
  br label %for.cond
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1

define i16 @init() {
entry:
  br label %for.cond

for.cond:                                         ; preds = %entry
  %i.0 = phi i16 [ 0, %entry ]
  %cmp = icmp slt i16 %i.0, 1
  br i1 %cmp, label %for.body, label %for.end

for.body:                                         ; preds = %for.cond
  store i16 0, ptr @b, align 2
  %inc = add i16 1, 1
  ret i16 %inc

for.end:                                          ; preds = %for.cond
  ret i16 0
}

define void @clear_rows() {
entry:
  ret void
}

define i64 @sum(ptr %p, i16 %n) {
entry:
  br label %for.cond

for.cond:                                         ; preds = %for.body, %entry
  %s.0 = phi i64 [ 0, %entry ], [ %add6, %for.body ]
  %i.0 = phi i16 [ 0, %entry ], [ %inc, %for.body ]
  %cmp = icmp slt i16 %i.0, %n
  br i1 %cmp, label %for.body, label %for.end

for.body:                                         ; preds = %for.cond
  %conv3 = sext i16 %i.0 to i64
  %add = or i64 %conv3, 0
  %arrayidx = getelementptr [2 x i8], ptr %p, i64 %conv3
  %0 = load i16, ptr %arrayidx, align 2
  %conv5 = sext i16 %0 to i64
  %mul = mul i64 %conv3, %conv5
  %add6 = or i64 %s.0, %mul
  %inc = add i16 %i.0, 1
  br label %for.cond

for.end:                                          ; preds = %for.cond
  ret i64 %s.0
}

define void @palette() {
entry:
  ret void
}

define void @copy() {
entry:
  ret void
}

define void @scroll_up(i16 %n) {
entry:
  br label %for.cond

for.cond:                                         ; preds = %for.body, %entry
  %i.0 = phi i16 [ 0, %entry ], [ %inc, %for.body ]
  %cmp = icmp slt i16 %i.0, %n
  br i1 %cmp, label %for.body, label %for.end

for.body:                                         ; preds = %for.cond
  %conv3 = sext i16 %i.0 to i64
  %0 = getelementptr [2 x i8], ptr @a, i64 %conv3
  %arrayidx = getelementptr i8, ptr %0, i64 32
  %1 = load i16, ptr %arrayidx, align 2
  store i16 %1, ptr @a, align 2
  %inc = add i16 %i.0, 1
  br label %for.cond

for.end:                                          ; preds = %for.cond
  ret void
}

define void @scroll_down(i16 %n, ptr %a) #2 {
entry:
  store i16 %n, ptr poison, align 2
  %0 = load i16, ptr %a, align 2
  %conv = sext i16 %n to i32
  %sub = or i32 %conv, 1
  %conv1 = trunc i32 %sub to i16
  br label %for.cond

for.cond:                                         ; preds = %for.body, %entry
  %i.0 = phi i16 [ %conv1, %entry ], [ %dec, %for.body ]
  %conv2 = sext i16 %i.0 to i32
  %cmp = icmp sge i32 %conv2, 0
  br i1 %cmp, label %for.body, label %for.end

for.body:                                         ; preds = %for.cond
  %idxprom = sext i16 -1 to i64
  %arrayidx = getelementptr [160 x i16], ptr %a, i64 0, i64 %idxprom
  %1 = load i16, ptr %a, align 2
  %add = add i32 %conv2, 16
  %idxprom5 = sext i32 %add to i64
  %arrayidx6 = getelementptr [160 x i16], ptr @a, i64 0, i64 %idxprom5
  store i16 -1, ptr %arrayidx6, align 2
  %dec = add i16 %i.0, -1
  br label %for.cond

for.end:                                          ; preds = %for.cond
  ret void
}

define void @smear() {
entry:
  ret void
}

define i16 @changed(i16 %n) {
entry:
  ret i16 %n
}

define i16 @two_stores(i16 %n) {
entry:
  ret i16 %n
}

define i16 @strides(i16 %n) {
entry:
  ret i16 %n
}

define void @written() {
entry:
  ret void
}

define void @block() {
entry:
  ret void
}

define i16 @fill_long(i16 %n, i64 %v) {
entry:
  ret i16 %n
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1

; uselistorder directives
uselistorder ptr @sum, { 2, 1, 0 }

attributes #0 = { "frame-pointer"="non-leaf-no-reserve" "no-builtins" }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { "no-builtins" }

!llvm.module.flags = !{!0, !1, !2}

!0 = !{i32 1, !"aarch64-elf-pauthabi-platform", i32 268435458}
!1 = !{i32 1, !"aarch64-elf-pauthabi-version", i32 0}
!2 = !{i32 8, !"PIC Level", i32 2}
