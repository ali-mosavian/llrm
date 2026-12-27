target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
target triple = "msp430"

@board = dso_local global [8 x i16] zeroinitializer, align 1
@out = dso_local global [12 x i16] zeroinitializer, align 1
@key = dso_local global i16 0, align 1

; Function Attrs: nounwind
define dso_local i16 @place(i16 noundef %row, i16 noundef %col, i16 noundef %diagonal) #0 {
entry:
  %row.addr = alloca i16, align 1
  %col.addr = alloca i16, align 1
  %diagonal.addr = alloca i16, align 1
  %i = alloca i16, align 1
  %bad = alloca i16, align 1
  store i16 %row, ptr %row.addr, align 1, !tbaa !7
  store i16 %col, ptr %col.addr, align 1, !tbaa !7
  store i16 %diagonal, ptr %diagonal.addr, align 1, !tbaa !7
  call void @llvm.lifetime.start.p0(ptr %i) #2
  call void @llvm.lifetime.start.p0(ptr %bad) #2
  store i16 0, ptr %bad, align 1, !tbaa !7
  store i16 0, ptr %i, align 1, !tbaa !7
  br label %for.cond

for.cond:                                         ; preds = %for.inc, %entry
  %0 = load i16, ptr %i, align 1, !tbaa !7
  %1 = load i16, ptr %row.addr, align 1, !tbaa !7
  %cmp = icmp slt i16 %0, %1
  br i1 %cmp, label %for.body, label %for.end

for.body:                                         ; preds = %for.cond
  %2 = load i16, ptr %diagonal.addr, align 1, !tbaa !7
  %tobool = icmp ne i16 %2, 0
  br i1 %tobool, label %if.then, label %if.else

if.then:                                          ; preds = %for.body
  %3 = load i16, ptr %i, align 1, !tbaa !7
  %arrayidx = getelementptr inbounds [8 x i16], ptr @board, i16 0, i16 %3
  %4 = load i16, ptr %arrayidx, align 1, !tbaa !7
  %5 = load i16, ptr %col.addr, align 1, !tbaa !7
  %6 = load i16, ptr %row.addr, align 1, !tbaa !7
  %7 = load i16, ptr %i, align 1, !tbaa !7
  %sub = sub nsw i16 %6, %7
  %sub1 = sub nsw i16 %5, %sub
  %cmp2 = icmp eq i16 %4, %sub1
  %conv = zext i1 %cmp2 to i16
  %8 = load i16, ptr %bad, align 1, !tbaa !7
  %add = add nsw i16 %8, %conv
  store i16 %add, ptr %bad, align 1, !tbaa !7
  br label %if.end

if.else:                                          ; preds = %for.body
  %9 = load i16, ptr %i, align 1, !tbaa !7
  %arrayidx3 = getelementptr inbounds [8 x i16], ptr @board, i16 0, i16 %9
  %10 = load i16, ptr %arrayidx3, align 1, !tbaa !7
  %11 = load i16, ptr %col.addr, align 1, !tbaa !7
  %cmp4 = icmp eq i16 %10, %11
  %conv5 = zext i1 %cmp4 to i16
  %12 = load i16, ptr %bad, align 1, !tbaa !7
  %add6 = add nsw i16 %12, %conv5
  store i16 %add6, ptr %bad, align 1, !tbaa !7
  br label %if.end

if.end:                                           ; preds = %if.else, %if.then
  %13 = load i16, ptr %bad, align 1, !tbaa !7
  %14 = load i16, ptr %i, align 1, !tbaa !7
  %and = and i16 %14, 7
  %arrayidx7 = getelementptr inbounds [12 x i16], ptr @out, i16 0, i16 %and
  store i16 %13, ptr %arrayidx7, align 1, !tbaa !7
  br label %for.inc

for.inc:                                          ; preds = %if.end
  %15 = load i16, ptr %i, align 1, !tbaa !7
  %inc = add nsw i16 %15, 1
  store i16 %inc, ptr %i, align 1, !tbaa !7
  br label %for.cond, !llvm.loop !8

for.end:                                          ; preds = %for.cond
  %16 = load i16, ptr %bad, align 1, !tbaa !7
  call void @llvm.lifetime.end.p0(ptr %bad) #2
  call void @llvm.lifetime.end.p0(ptr %i) #2
  ret i16 %16
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1

; Function Attrs: nounwind
define dso_local void @mix() #0 {
entry:
  %i = alloca i16, align 1
  call void @llvm.lifetime.start.p0(ptr %i) #2
  store i16 0, ptr %i, align 1, !tbaa !7
  br label %for.cond

for.cond:                                         ; preds = %for.inc, %entry
  %0 = load i16, ptr %i, align 1, !tbaa !7
  %cmp = icmp slt i16 %0, 12
  br i1 %cmp, label %for.body, label %for.end

for.body:                                         ; preds = %for.cond
  %1 = load i16, ptr %i, align 1, !tbaa !7
  %arrayidx = getelementptr inbounds [12 x i16], ptr @out, i16 0, i16 %1
  %2 = load i16, ptr %arrayidx, align 1, !tbaa !7
  %3 = load i16, ptr @key, align 1, !tbaa !7
  %xor = xor i16 %2, %3
  %4 = load i16, ptr @key, align 1, !tbaa !7
  %shr = ashr i16 %4, 3
  %add = add nsw i16 %xor, %shr
  %5 = load i16, ptr %i, align 1, !tbaa !7
  %arrayidx1 = getelementptr inbounds [12 x i16], ptr @out, i16 0, i16 %5
  store i16 %add, ptr %arrayidx1, align 1, !tbaa !7
  br label %for.inc

for.inc:                                          ; preds = %for.body
  %6 = load i16, ptr %i, align 1, !tbaa !7
  %inc = add nsw i16 %6, 1
  store i16 %inc, ptr %i, align 1, !tbaa !7
  br label %for.cond, !llvm.loop !10

for.end:                                          ; preds = %for.cond
  call void @llvm.lifetime.end.p0(ptr %i) #2
  ret void
}

attributes #0 = { nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { nounwind }

!llvm.module.flags = !{!0}
!llvm.errno.tbaa = !{!2}

!0 = !{i32 1, !"wchar_size", i32 2}
!2 = !{!3, !4, i64 0}
!3 = !{!"__libc_errno", !4, i64 0}
!4 = !{!"int", !5, i64 0}
!5 = !{!"omnipotent char", !6, i64 0}
!6 = !{!"Simple C/C++ TBAA"}
!7 = !{!4, !4, i64 0}
!8 = distinct !{!8, !9}
!9 = !{!"llvm.loop.mustprogress"}
!10 = distinct !{!10, !9}
