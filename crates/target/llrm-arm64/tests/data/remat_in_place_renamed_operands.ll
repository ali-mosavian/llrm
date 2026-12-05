target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

%struct.anon = type { [600 x i8], i8, i8, i8, i16, i8, i8, i8, i8, i8, [600 x i8], [600 x i8], ptr, ptr, i16, i32, [256 x i16], [16 x [42 x i8]], i8, [128 x i32], i16, [16 x %struct.SuggName], i8, i8, i8, i8 }
%struct.SuggName = type { i8, [42 x i8], i32, i32, i16, i32, i16 }
%struct.SuggAt = type { i32, i32, i32, i8 }

@sg = external global %struct.anon

define i1 @sugg_find(ptr %S, ptr %text, i16 %col, ptr %start, i32 %conv10, ptr %word, i64 %conv24, i1 %loadedv, i1 %call51) {
entry:
  %call = call i1 @sugg_word()
  %conv11 = zext i16 %col to i32
  %sub = sub i32 %conv10, %conv11
  %conv125 = trunc i32 %sub to i16
  br label %for.cond

for.cond:                                         ; preds = %for.body, %entry
  %i.0 = phi i16 [ 0, %entry ], [ %inc, %for.body ]
  %conv13 = zext i16 %i.0 to i32
  %cmp15 = icmp slt i32 %conv13, %conv11
  br i1 %cmp15, label %for.body, label %for.cond.cleanup

for.cond.cleanup:                                 ; preds = %for.cond
  %idxprom22 = zext i16 %conv125 to i64
  %arrayidx23 = getelementptr [41 x i8], ptr %word, i64 0, i64 %idxprom22
  store i8 0, ptr %arrayidx23, align 1
  call void @llvm.memcpy.p0.p0.i64(ptr null, ptr %text, i64 %conv24, i1 false)
  call void @sugg_where(ptr %word, ptr %start)
  call void null(ptr null, ptr %text, i16 0)
  br i1 %loadedv, label %if.then49, label %if.end50

for.body:                                         ; preds = %for.cond
  %idxprom20 = zext i16 %i.0 to i64
  %arrayidx21 = getelementptr [41 x i8], ptr %word, i64 0, i64 %idxprom20
  store i8 0, ptr %arrayidx21, align 1
  %inc = add i16 %i.0, 1
  br label %for.cond

if.then49:                                        ; preds = %for.cond.cleanup
  store i8 0, ptr null, align 8
  br label %if.end50

if.end50:                                         ; preds = %if.then49, %for.cond.cleanup
  br i1 %call51, label %if.then52, label %if.end57

if.then52:                                        ; preds = %if.end50
  ret i1 false

if.end57:                                         ; preds = %if.end50
  call void @llvm.memset.p0.i64(ptr %S, i8 0, i64 512, i1 false)
  %tobool75 = icmp ne i16 %conv125, 0
  br i1 %tobool75, label %if.end91, label %land.lhs.true76

land.lhs.true76:                                  ; preds = %if.end57
  ret i1 false

if.end91:                                         ; preds = %if.end57
  call void null(ptr null, ptr null, ptr null, ptr null, i16 %conv125)
  ret i1 false
}

declare i1 @sugg_word()

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #0

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr writeonly captures(none), i8, i64, i1 immarg) #1

define void @sugg_where(ptr %pg, ptr %w) {
entry:
  %.compoundliteral = alloca %struct.SuggAt, align 4
  br label %for.cond

for.cond:                                         ; preds = %for.inc, %entry
  %rec.0 = phi i32 [ 0, %entry ], [ %add52, %for.inc ]
  store i8 0, ptr getelementptr inbounds nuw (i8, ptr @sg, i64 4568), align 8
  %cmp15 = icmp eq i32 %rec.0, 0
  br i1 %cmp15, label %if.then17, label %if.end22

if.then17:                                        ; preds = %for.cond
  call void @llvm.memset.p0.i64(ptr %.compoundliteral, i8 0, i64 1, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr null, ptr %.compoundliteral, i64 16, i1 false)
  store i32 1, ptr %w, align 4
  br label %cleanup

if.end22:                                         ; preds = %for.cond
  store i8 0, ptr @sg, align 1
  br label %cleanup

cleanup:                                          ; preds = %if.end22, %if.then17
  %cleanup.dest = load i32, ptr %pg, align 4
  %cond = icmp eq i32 %cleanup.dest, 0
  br i1 %cond, label %for.inc, label %cleanup53

for.inc:                                          ; preds = %cleanup
  %call5012 = call ptr @prog_line()
  %add52 = add i32 %rec.0, 1
  br label %for.cond

cleanup53:                                        ; preds = %cleanup
  ret void
}

define ptr @prog_line() {
entry:
  store ptr null, ptr poison, align 8
  %call1 = call ptr @at()
  ret ptr %call1
}

declare ptr @at()

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: write) }
