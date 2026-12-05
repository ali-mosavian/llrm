target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-f80:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

%struct.PscrSize = type { i8, i8 }

@shown = internal global i8 0, align 1
@size = internal global %struct.PscrSize { i8 80, i8 25 }, align 1
@pages = internal global [8 x [7920 x i16]] zeroinitializer, align 2

; Function Attrs: nounwind
define dso_local void @pscr_scroll(i8 noundef zeroext %lines, i8 noundef zeroext %top, i8 noundef zeroext %left, i8 noundef zeroext %bottom, i8 noundef zeroext %right, i8 noundef zeroext %attr) #0 {
entry:
  %lines.addr = alloca i8, align 1
  %top.addr = alloca i8, align 1
  %left.addr = alloca i8, align 1
  %bottom.addr = alloca i8, align 1
  %right.addr = alloca i8, align 1
  %attr.addr = alloca i8, align 1
  %height = alloca i32, align 2
  %by = alloca i32, align 2
  %blank = alloca i16, align 2
  %r = alloca i32, align 2
  %cleanup.dest.slot = alloca i32, align 4
  %c = alloca i32, align 2
  store i8 %lines, ptr %lines.addr, align 1, !tbaa !8
  store i8 %top, ptr %top.addr, align 1, !tbaa !8
  store i8 %left, ptr %left.addr, align 1, !tbaa !8
  store i8 %bottom, ptr %bottom.addr, align 1, !tbaa !8
  store i8 %right, ptr %right.addr, align 1, !tbaa !8
  store i8 %attr, ptr %attr.addr, align 1, !tbaa !8
  call void @llvm.lifetime.start.p0(ptr %height) #2
  %0 = load i8, ptr %bottom.addr, align 1, !tbaa !8
  %conv = zext i8 %0 to i32
  %1 = load i8, ptr %top.addr, align 1, !tbaa !8
  %conv1 = zext i8 %1 to i32
  %sub = sub nsw i32 %conv, %conv1
  %add = add i32 %sub, 1
  store i32 %add, ptr %height, align 2, !tbaa !9
  call void @llvm.lifetime.start.p0(ptr %by) #2
  %2 = load i8, ptr %lines.addr, align 1, !tbaa !8
  %conv2 = zext i8 %2 to i32
  %tobool = icmp ne i32 %conv2, 0
  br i1 %tobool, label %land.lhs.true, label %cond.false

land.lhs.true:                                    ; preds = %entry
  %3 = load i8, ptr %lines.addr, align 1, !tbaa !8
  %conv3 = zext i8 %3 to i32
  %4 = load i32, ptr %height, align 2, !tbaa !9
  %cmp = icmp ult i32 %conv3, %4
  br i1 %cmp, label %cond.true, label %cond.false

cond.true:                                        ; preds = %land.lhs.true
  %5 = load i8, ptr %lines.addr, align 1, !tbaa !8
  %conv5 = zext i8 %5 to i32
  br label %cond.end

cond.false:                                       ; preds = %land.lhs.true, %entry
  %6 = load i32, ptr %height, align 2, !tbaa !9
  br label %cond.end

cond.end:                                         ; preds = %cond.false, %cond.true
  %cond = phi i32 [ %conv5, %cond.true ], [ %6, %cond.false ]
  store i32 %cond, ptr %by, align 2, !tbaa !9
  call void @llvm.lifetime.start.p0(ptr %blank) #2
  %7 = load i8, ptr %attr.addr, align 1, !tbaa !8
  %conv6 = zext i8 %7 to i32
  %shl = shl i32 %conv6, 8
  %or = or i32 %shl, 32
  %conv7 = trunc i32 %or to i16
  store i16 %conv7, ptr %blank, align 2, !tbaa !10
  call void @llvm.lifetime.start.p0(ptr %r) #2
  %8 = load i8, ptr %top.addr, align 1, !tbaa !8
  %conv8 = zext i8 %8 to i32
  store i32 %conv8, ptr %r, align 2, !tbaa !9
  br label %for.cond

for.cond:                                         ; preds = %for.inc36, %cond.end
  %9 = load i32, ptr %r, align 2, !tbaa !9
  %10 = load i8, ptr %bottom.addr, align 1, !tbaa !8
  %conv9 = zext i8 %10 to i32
  %cmp10 = icmp ule i32 %9, %conv9
  br i1 %cmp10, label %for.body, label %for.cond.cleanup

for.cond.cleanup:                                 ; preds = %for.cond
  store i32 2, ptr %cleanup.dest.slot, align 4
  call void @llvm.lifetime.end.p0(ptr %r) #2
  br label %for.end38

for.body:                                         ; preds = %for.cond
  call void @llvm.lifetime.start.p0(ptr %c) #2
  %11 = load i8, ptr %left.addr, align 1, !tbaa !8
  %conv12 = zext i8 %11 to i32
  store i32 %conv12, ptr %c, align 2, !tbaa !9
  br label %for.cond13

for.cond13:                                       ; preds = %for.inc, %for.body
  %12 = load i32, ptr %c, align 2, !tbaa !9
  %13 = load i8, ptr %right.addr, align 1, !tbaa !8
  %conv14 = zext i8 %13 to i32
  %cmp15 = icmp ule i32 %12, %conv14
  br i1 %cmp15, label %for.body18, label %for.cond.cleanup17

for.cond.cleanup17:                               ; preds = %for.cond13
  store i32 5, ptr %cleanup.dest.slot, align 4
  call void @llvm.lifetime.end.p0(ptr %c) #2
  br label %for.end

for.body18:                                       ; preds = %for.cond13
  %14 = load i32, ptr %r, align 2, !tbaa !9
  %15 = load i32, ptr %by, align 2, !tbaa !9
  %add19 = add i32 %14, %15
  %16 = load i8, ptr %bottom.addr, align 1, !tbaa !8
  %conv20 = zext i8 %16 to i32
  %cmp21 = icmp ule i32 %add19, %conv20
  br i1 %cmp21, label %cond.true23, label %cond.false28

cond.true23:                                      ; preds = %for.body18
  %17 = load i8, ptr @shown, align 1, !tbaa !8
  %18 = load i32, ptr %r, align 2, !tbaa !9
  %19 = load i32, ptr %by, align 2, !tbaa !9
  %add24 = add i32 %18, %19
  %conv25 = trunc i32 %add24 to i8
  %20 = load i32, ptr %c, align 2, !tbaa !9
  %conv26 = trunc i32 %20 to i8
  %call = call ptr @cell(i8 noundef zeroext %17, i8 noundef zeroext %conv25, i8 noundef zeroext %conv26)
  %21 = load i16, ptr %call, align 2, !tbaa !10
  %conv27 = zext i16 %21 to i32
  br label %cond.end30

cond.false28:                                     ; preds = %for.body18
  %22 = load i16, ptr %blank, align 2, !tbaa !10
  %conv29 = zext i16 %22 to i32
  br label %cond.end30

cond.end30:                                       ; preds = %cond.false28, %cond.true23
  %cond31 = phi i32 [ %conv27, %cond.true23 ], [ %conv29, %cond.false28 ]
  %conv32 = trunc i32 %cond31 to i16
  %23 = load i8, ptr @shown, align 1, !tbaa !8
  %24 = load i32, ptr %r, align 2, !tbaa !9
  %conv33 = trunc i32 %24 to i8
  %25 = load i32, ptr %c, align 2, !tbaa !9
  %conv34 = trunc i32 %25 to i8
  %call35 = call ptr @cell(i8 noundef zeroext %23, i8 noundef zeroext %conv33, i8 noundef zeroext %conv34)
  store i16 %conv32, ptr %call35, align 2, !tbaa !10
  br label %for.inc

for.inc:                                          ; preds = %cond.end30
  %26 = load i32, ptr %c, align 2, !tbaa !9
  %inc = add i32 %26, 1
  store i32 %inc, ptr %c, align 2, !tbaa !9
  br label %for.cond13, !llvm.loop !12

for.end:                                          ; preds = %for.cond.cleanup17
  br label %for.inc36

for.inc36:                                        ; preds = %for.end
  %27 = load i32, ptr %r, align 2, !tbaa !9
  %inc37 = add i32 %27, 1
  store i32 %inc37, ptr %r, align 2, !tbaa !9
  br label %for.cond, !llvm.loop !15

for.end38:                                        ; preds = %for.cond.cleanup
  call void @llvm.lifetime.end.p0(ptr %blank) #2
  call void @llvm.lifetime.end.p0(ptr %by) #2
  call void @llvm.lifetime.end.p0(ptr %height) #2
  ret void
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1

; Function Attrs: nounwind
define internal ptr @cell(i8 noundef zeroext %page, i8 noundef zeroext %row, i8 noundef zeroext %col) #0 {
entry:
  %page.addr = alloca i8, align 1
  %row.addr = alloca i8, align 1
  %col.addr = alloca i8, align 1
  %cols = alloca i32, align 2
  store i8 %page, ptr %page.addr, align 1, !tbaa !8
  store i8 %row, ptr %row.addr, align 1, !tbaa !8
  store i8 %col, ptr %col.addr, align 1, !tbaa !8
  call void @llvm.lifetime.start.p0(ptr %cols) #2
  %0 = load i8, ptr @size, align 1, !tbaa !16
  %conv = zext i8 %0 to i32
  store i32 %conv, ptr %cols, align 2, !tbaa !9
  %1 = load i8, ptr %page.addr, align 1, !tbaa !8
  %conv1 = zext i8 %1 to i32
  %rem = srem i32 %conv1, 8
  %arrayidx = getelementptr inbounds [8 x [7920 x i16]], ptr @pages, i32 0, i32 %rem
  %2 = load i8, ptr %row.addr, align 1, !tbaa !8
  %conv2 = zext i8 %2 to i32
  %3 = load i32, ptr %cols, align 2, !tbaa !9
  %mul = mul i32 %conv2, %3
  %4 = load i8, ptr %col.addr, align 1, !tbaa !8
  %conv3 = zext i8 %4 to i32
  %add = add i32 %mul, %conv3
  %5 = load i8, ptr getelementptr inbounds nuw (i8, ptr @size, i32 1), align 1, !tbaa !18
  %conv4 = zext i8 %5 to i32
  %6 = load i32, ptr %cols, align 2, !tbaa !9
  %mul5 = mul i32 %conv4, %6
  %rem6 = urem i32 %add, %mul5
  %arrayidx7 = getelementptr inbounds nuw [7920 x i16], ptr %arrayidx, i32 0, i32 %rem6
  call void @llvm.lifetime.end.p0(ptr %cols) #2
  ret ptr %arrayidx7
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1

attributes #0 = { nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68000" }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { nounwind }

!llvm.module.flags = !{!0, !1}
!llvm.ident = !{!2}
!llvm.errno.tbaa = !{!3}

!0 = !{i32 8, !"PIC Level", i32 2}
!1 = !{i32 7, !"PIE Level", i32 2}
!2 = !{!"clang version 24.0.0git (/tmp/tmp.0BjDFlVxSs/clang 0a5317cedaa0ec24e1f4e206ef2e1a0e4103d738)"}
!3 = !{!4, !5, i64 0}
!4 = !{!"__libc_errno", !5, i64 0}
!5 = !{!"int", !6, i64 0}
!6 = !{!"omnipotent char", !7, i64 0}
!7 = !{!"Simple C/C++ TBAA"}
!8 = !{!6, !6, i64 0}
!9 = !{!5, !5, i64 0}
!10 = !{!11, !11, i64 0}
!11 = !{!"short", !6, i64 0}
!12 = distinct !{!12, !13, !14}
!13 = !{!"llvm.loop.mustprogress"}
!14 = !{!"llvm.loop.unroll.disable"}
!15 = distinct !{!15, !13, !14}
!16 = !{!17, !6, i64 0}
!17 = !{!"", !6, i64 0, !6, i64 1}
!18 = !{!17, !6, i64 1}
