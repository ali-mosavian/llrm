target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
target triple = "msp430"

@bmp = dso_local global [64 x i8] zeroinitializer, align 1
@out = dso_local global [12 x i16] zeroinitializer, align 1
@key = dso_local global i16 0, align 1

; Function Attrs: nounwind
define dso_local void @put32(i16 noundef %at, i32 noundef %value) #0 {
entry:
  %at.addr = alloca i16, align 1
  %value.addr = alloca i32, align 1
  %i = alloca i16, align 1
  store i16 %at, ptr %at.addr, align 1, !tbaa !7
  store i32 %value, ptr %value.addr, align 1, !tbaa !8
  call void @llvm.lifetime.start.p0(ptr %i) #2
  store i16 0, ptr %i, align 1, !tbaa !7
  br label %for.cond

for.cond:                                         ; preds = %for.inc, %entry
  %0 = load i16, ptr %i, align 1, !tbaa !7
  %cmp = icmp slt i16 %0, 4
  br i1 %cmp, label %for.body, label %for.end

for.body:                                         ; preds = %for.cond
  %1 = load i32, ptr %value.addr, align 1, !tbaa !8
  %2 = load i16, ptr %i, align 1, !tbaa !7
  %mul = mul nsw i16 8, %2
  %sh_prom = zext i16 %mul to i32
  %shr = lshr i32 %1, %sh_prom
  %conv = trunc i32 %shr to i8
  %3 = load i16, ptr %at.addr, align 1, !tbaa !7
  %4 = load i16, ptr %i, align 1, !tbaa !7
  %add = add nsw i16 %3, %4
  %arrayidx = getelementptr inbounds [64 x i8], ptr @bmp, i16 0, i16 %add
  store i8 %conv, ptr %arrayidx, align 1, !tbaa !10
  br label %for.inc

for.inc:                                          ; preds = %for.body
  %5 = load i16, ptr %i, align 1, !tbaa !7
  %inc = add nsw i16 %5, 1
  store i16 %inc, ptr %i, align 1, !tbaa !7
  br label %for.cond, !llvm.loop !11

for.end:                                          ; preds = %for.cond
  call void @llvm.lifetime.end.p0(ptr %i) #2
  ret void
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
  br label %for.cond, !llvm.loop !13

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
!8 = !{!9, !9, i64 0}
!9 = !{!"long", !5, i64 0}
!10 = !{!5, !5, i64 0}
!11 = distinct !{!11, !12}
!12 = !{!"llvm.loop.mustprogress"}
!13 = distinct !{!13, !12}
