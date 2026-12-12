target triple = "x86_64-unknown-linux-gnu"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"

define i32 @main() nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" {
entry:
  %call = tail call i64 @nested()
  tail call void @report(i64 noundef %call)
  ret i32 0
}

declare void @report(i64 noundef) "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic"

define internal i64 @nested() noinline nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" nearcode llrm-end-biased {
entry:
  br label %for.body

for.body:
  %0 = phi i8 [ %49, %for.end ], [ 1, %entry ]
  %1 = phi i64 [ %48, %for.end ], [ 0, %entry ]
  %2 = phi i64 [ 1, %entry ], [ %46, %for.end ]
  %3 = phi i64 [ 3, %entry ], [ %47, %for.end ]
  %4 = phi i64 [ 0, %entry ], [ %add15, %for.end ]
  %5 = phi i64 [ 0, %entry ], [ %38, %for.end ]
  %indvars.iv7 = trunc i64 %3 to i2
  %6 = zext i2 %indvars.iv7 to i64
  %7 = and i64 %3, -4
  %8 = mul nuw nsw i64 %2, 3
  %9 = call ptr @llvm.stacksave.p0()
  %vla = alloca i8, i64 %8, align 16
  %10 = icmp eq i64 %1, 0
  br i1 %10, label %for.body4.epil.preheader, label %for.body.new

for.body.new:
  br label %for.body4

for.body4:
  %11 = phi i64 [ 0, %for.body.new ], [ %27, %for.body4 ]
  %12 = add i64 %1, %11
  %13 = add i64 %12, 1
  %14 = getelementptr i8, ptr %vla, i64 %11
  %tmp3 = trunc i64 %13 to i8
  store i8 %tmp3, ptr %14, align 4, !tbaa !12
  %15 = add i64 %1, %11
  %16 = add i64 %15, 2
  %17 = getelementptr i8, ptr %vla, i64 %11
  %18 = getelementptr i8, ptr %17, i64 1
  %tmp2 = trunc i64 %16 to i8
  store i8 %tmp2, ptr %18, align 1, !tbaa !12
  %19 = add i64 %1, %11
  %20 = add i64 %19, 3
  %21 = getelementptr i8, ptr %vla, i64 %11
  %22 = getelementptr i8, ptr %21, i64 2
  %tmp1 = trunc i64 %20 to i8
  store i8 %tmp1, ptr %22, align 2, !tbaa !12
  %23 = add i64 %1, %11
  %24 = add i64 %23, 4
  %25 = getelementptr i8, ptr %vla, i64 %11
  %26 = getelementptr i8, ptr %25, i64 3
  %tmp = trunc i64 %24 to i8
  store i8 %tmp, ptr %26, align 1, !tbaa !12
  %27 = add nuw i64 %11, 4
  %28 = icmp eq i64 %7, %27
  br i1 %28, label %for.end.unr-lcssa, label %for.body4, !llvm.loop !13

for.end.unr-lcssa:
  %29 = and i64 %3, 3
  %lcmp.mod = icmp eq i64 %29, 0
  br i1 %lcmp.mod, label %for.end, label %for.body4.epil.preheader

for.body4.epil.preheader:
  %.epil.init = phi i64 [ 0, %for.body ], [ %27, %for.end.unr-lcssa ]
  %30 = and i64 %3, 3
  %lcmp.mod1 = icmp ne i64 %30, 0
  call void @llvm.assume(i1 %lcmp.mod1)
  %31 = getelementptr i8, ptr %vla, i64 %.epil.init
  %32 = trunc i64 %.epil.init to i8
  %33 = add i8 %0, %32
  %34 = zext i8 %33 to i64
  br label %for.body4.epil

for.body4.epil:
  %epil.iter = phi i64 [ 0, %for.body4.epil.preheader ], [ %epil.iter.next, %for.body4.epil ]
  %35 = add i64 %34, %epil.iter
  %36 = getelementptr i8, ptr %31, i64 %epil.iter
  %tmp4 = trunc i64 %35 to i8
  store i8 %tmp4, ptr %36, align 1, !tbaa !12
  %epil.iter.next = add i64 %epil.iter, 1
  %epil.iter.cmp = icmp eq i64 %6, %epil.iter.next
  br i1 %epil.iter.cmp, label %for.end, label %for.body4.epil

for.end:
  %tobool = icmp eq i64 %5, 0
  %37 = ptrtoint ptr %vla to i64
  %38 = select i1 %tobool, i64 %37, i64 %5
  %sub = sub nsw i64 %38, %37
  %cmp5 = icmp sgt i64 %sub, 32
  %39 = zext i1 %cmp5 to i64
  call void @report(i64 noundef %39)
  %40 = getelementptr i8, ptr %vla, i64 %8
  %41 = getelementptr i8, ptr %40, i64 -1
  %42 = load i8, ptr %41, align 1, !tbaa !12
  %43 = sext i8 %42 to i64
  %44 = trunc nuw nsw i64 %2 to i32
  %call = call i32 @vla(i32 noundef %44)
  %45 = sext i32 %call to i64
  %add13 = add nsw i64 %45, %43
  %add15 = add nsw i64 %4, %add13
  call void @llvm.stackrestore.p0(ptr %9)
  %46 = add nuw nsw i64 %2, 1
  %47 = add i64 %3, 3
  %48 = add i64 %1, 1
  %49 = add nuw nsw i8 %0, 1
  %exitcond1 = icmp eq i64 %46, 7
  br i1 %exitcond1, label %for.end18, label %for.body, !llvm.loop !15

for.end18:
  ret i64 %add15
}

declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare ptr @llvm.stacksave.p0() nocallback nofree nosync nounwind willreturn

define internal range(i32 -128, 128) i32 @vla(i32 noundef range(i32 0, 7) %n) nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" nearcode memory(none) nofree nosync norecurse {
entry:
  %0 = zext nneg i32 %n to i64
  %vla = alloca i8, i64 %0, align 16
  %1 = icmp eq i32 %n, 0
  br i1 %1, label %for.end, label %for.body

for.body:
  store i8 0, ptr %vla, align 16, !tbaa !12
  %2 = icmp eq i32 %n, 1
  br i1 %2, label %for.end, label %3, !llvm.loop !16

3:
  %4 = getelementptr inbounds nuw i8, ptr %vla, i64 1
  store i8 1, ptr %4, align 1, !tbaa !12
  %5 = icmp eq i32 %n, 2
  br i1 %5, label %for.end, label %6, !llvm.loop !16

6:
  %7 = getelementptr inbounds nuw i8, ptr %vla, i64 2
  store i8 2, ptr %7, align 2, !tbaa !12
  %8 = icmp eq i32 %n, 3
  br i1 %8, label %for.end, label %9, !llvm.loop !16

9:
  %10 = getelementptr inbounds nuw i8, ptr %vla, i64 3
  store i8 3, ptr %10, align 1, !tbaa !12
  %11 = icmp eq i32 %n, 4
  br i1 %11, label %for.end, label %12, !llvm.loop !16

12:
  %13 = getelementptr inbounds nuw i8, ptr %vla, i64 4
  store i8 4, ptr %13, align 4, !tbaa !12
  %14 = icmp eq i32 %n, 5
  br i1 %14, label %for.end, label %15, !llvm.loop !16

15:
  %16 = getelementptr inbounds nuw i8, ptr %vla, i64 5
  store i8 5, ptr %16, align 1, !tbaa !12
  br label %for.end

for.end:
  %17 = getelementptr i8, ptr %vla, i64 %0
  %18 = getelementptr i8, ptr %17, i64 -1
  %19 = load i8, ptr %18, align 1, !tbaa !12
  %conv3 = sext i8 %19 to i32
  ret i32 %conv3
}

declare void @llvm.stackrestore.p0(ptr) nocallback nofree nosync nounwind willreturn

declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.assume(i1 noundef) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: write)

!llvm.module.flags = !{!0, !1, !2}
!llvm.ident = !{!3}
!llvm.errno.tbaa = !{!4}

!0 = !{i32 8, !"PIC Level", i32 2}
!1 = !{i32 7, !"PIE Level", i32 2}
!2 = !{i32 7, !"uwtable", i32 2}
!3 = !{!"clang version 24.0.0git (https://github.com/llvm/llvm-project.git d1106deb71cc81016406a1917d0508d2df296266)"}
!4 = !{!5, !6, i64 0}
!5 = !{!"__libc_errno", !6, i64 0}
!6 = !{!"int", !7, i64 0}
!7 = !{!"omnipotent char", !8, i64 0}
!8 = !{!"Simple C/C++ TBAA"}
!9 = !{!10, !10, i64 0}
!10 = !{!"long", !7, i64 0}
!11 = !{!6, !6, i64 0}
!12 = !{!7, !7, i64 0}
!13 = distinct !{!13, !14}
!14 = !{!"llvm.loop.mustprogress"}
!15 = distinct !{!15, !14}
!16 = distinct !{!16, !14}
