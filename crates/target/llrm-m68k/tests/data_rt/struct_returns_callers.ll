; ModuleID = 'struct_returns_callers.c'
source_filename = "struct_returns_callers.c"
target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

%struct.s3 = type { [3 x i8] }
%struct.s5 = type { [5 x i8] }
%struct.s6 = type { [3 x i16] }
%struct.s12 = type { i32, i32, i32 }
%struct.s16 = type { i32, i32, i32, i32 }
%struct.sbig = type { [40 x i8] }

; Function Attrs: nounwind
define dso_local range(i32 -128, 128) i32 @use1(i32 noundef %0) local_unnamed_addr #0 {
  %2 = tail call i8 @mk1(i32 noundef %0) #3
  %3 = sext i8 %2 to i32
  ret i32 %3
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1

declare i8 @mk1(i32 noundef) local_unnamed_addr #2

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1

; Function Attrs: nounwind
define dso_local range(i32 -32768, 32768) i32 @use2(i32 noundef %0) local_unnamed_addr #0 {
  %2 = tail call i16 @mk2(i32 noundef %0) #3
  %3 = sext i16 %2 to i32
  ret i32 %3
}

declare i16 @mk2(i32 noundef) local_unnamed_addr #2

; Function Attrs: nounwind
define dso_local range(i32 -384, 382) i32 @use3(i32 noundef %0) local_unnamed_addr #0 {
  %2 = alloca %struct.s3, align 1
  call void @llvm.lifetime.start.p0(ptr nonnull %2) #3
  call void @mk3(ptr dead_on_unwind nonnull writable sret(%struct.s3) align 1 %2, i32 noundef %0) #3
  %3 = load i8, ptr %2, align 1, !tbaa !8
  %4 = sext i8 %3 to i32
  %5 = getelementptr inbounds nuw i8, ptr %2, i32 1
  %6 = load i8, ptr %5, align 1, !tbaa !8
  %7 = sext i8 %6 to i32
  %8 = add nsw i32 %7, %4
  %9 = getelementptr inbounds nuw i8, ptr %2, i32 2
  %10 = load i8, ptr %9, align 1, !tbaa !8
  %11 = sext i8 %10 to i32
  %12 = add nsw i32 %8, %11
  call void @llvm.lifetime.end.p0(ptr nonnull %2) #3
  ret i32 %12
}

declare void @mk3(ptr dead_on_unwind writable sret(%struct.s3) align 1, i32 noundef) local_unnamed_addr #2

; Function Attrs: nounwind
define dso_local i32 @use4(i32 noundef %0) local_unnamed_addr #0 {
  %2 = tail call i32 @mk4(i32 noundef %0) #3
  ret i32 %2
}

declare i32 @mk4(i32 noundef) local_unnamed_addr #2

; Function Attrs: nounwind
define dso_local range(i32 -640, 636) i32 @use5(i32 noundef %0) local_unnamed_addr #0 {
  %2 = alloca %struct.s5, align 1
  call void @llvm.lifetime.start.p0(ptr nonnull %2) #3
  call void @mk5(ptr dead_on_unwind nonnull writable sret(%struct.s5) align 1 %2, i32 noundef %0) #3
  %3 = load i8, ptr %2, align 1, !tbaa !8
  %4 = sext i8 %3 to i32
  %5 = getelementptr inbounds nuw i8, ptr %2, i32 1
  %6 = load i8, ptr %5, align 1, !tbaa !8
  %7 = sext i8 %6 to i32
  %8 = add nsw i32 %7, %4
  %9 = getelementptr inbounds nuw i8, ptr %2, i32 2
  %10 = load i8, ptr %9, align 1, !tbaa !8
  %11 = sext i8 %10 to i32
  %12 = add nsw i32 %8, %11
  %13 = getelementptr inbounds nuw i8, ptr %2, i32 3
  %14 = load i8, ptr %13, align 1, !tbaa !8
  %15 = sext i8 %14 to i32
  %16 = add nsw i32 %12, %15
  %17 = getelementptr inbounds nuw i8, ptr %2, i32 4
  %18 = load i8, ptr %17, align 1, !tbaa !8
  %19 = sext i8 %18 to i32
  %20 = add nsw i32 %16, %19
  call void @llvm.lifetime.end.p0(ptr nonnull %2) #3
  ret i32 %20
}

declare void @mk5(ptr dead_on_unwind writable sret(%struct.s5) align 1, i32 noundef) local_unnamed_addr #2

; Function Attrs: nounwind
define dso_local range(i32 -98304, 98302) i32 @use6(i32 noundef %0) local_unnamed_addr #0 {
  %2 = alloca %struct.s6, align 2
  call void @llvm.lifetime.start.p0(ptr nonnull %2) #3
  call void @mk6(ptr dead_on_unwind nonnull writable sret(%struct.s6) align 2 %2, i32 noundef %0) #3
  %3 = load i16, ptr %2, align 2, !tbaa !9
  %4 = sext i16 %3 to i32
  %5 = getelementptr inbounds nuw i8, ptr %2, i32 2
  %6 = load i16, ptr %5, align 2, !tbaa !9
  %7 = sext i16 %6 to i32
  %8 = add nsw i32 %7, %4
  %9 = getelementptr inbounds nuw i8, ptr %2, i32 4
  %10 = load i16, ptr %9, align 2, !tbaa !9
  %11 = sext i16 %10 to i32
  %12 = add nsw i32 %8, %11
  call void @llvm.lifetime.end.p0(ptr nonnull %2) #3
  ret i32 %12
}

declare void @mk6(ptr dead_on_unwind writable sret(%struct.s6) align 2, i32 noundef) local_unnamed_addr #2

; Function Attrs: nounwind
define dso_local i32 @use8(i32 noundef %0) local_unnamed_addr #0 {
  %2 = tail call i64 @mk8(i32 noundef %0) #3
  %3 = lshr i64 %2, 32
  %4 = trunc nuw i64 %3 to i32
  %5 = trunc i64 %2 to i32
  %6 = add nsw i32 %4, %5
  ret i32 %6
}

declare i64 @mk8(i32 noundef) local_unnamed_addr #2

; Function Attrs: nounwind
define dso_local i32 @use12(i32 noundef %0) local_unnamed_addr #0 {
  %2 = alloca %struct.s12, align 2
  call void @llvm.lifetime.start.p0(ptr nonnull %2) #3
  call void @mk12(ptr dead_on_unwind nonnull writable sret(%struct.s12) align 2 %2, i32 noundef %0) #3
  %3 = load i32, ptr %2, align 2, !tbaa !11
  %4 = getelementptr inbounds nuw i8, ptr %2, i32 4
  %5 = load i32, ptr %4, align 2, !tbaa !13
  %6 = add nsw i32 %5, %3
  %7 = getelementptr inbounds nuw i8, ptr %2, i32 8
  %8 = load i32, ptr %7, align 2, !tbaa !14
  %9 = add nsw i32 %6, %8
  call void @llvm.lifetime.end.p0(ptr nonnull %2) #3
  ret i32 %9
}

declare void @mk12(ptr dead_on_unwind writable sret(%struct.s12) align 2, i32 noundef) local_unnamed_addr #2

; Function Attrs: nounwind
define dso_local i32 @use16(i32 noundef %0) local_unnamed_addr #0 {
  %2 = alloca %struct.s16, align 2
  call void @llvm.lifetime.start.p0(ptr nonnull %2) #3
  call void @mk16(ptr dead_on_unwind nonnull writable sret(%struct.s16) align 2 %2, i32 noundef %0) #3
  %3 = load i32, ptr %2, align 2, !tbaa !15
  %4 = getelementptr inbounds nuw i8, ptr %2, i32 4
  %5 = load i32, ptr %4, align 2, !tbaa !17
  %6 = add nsw i32 %5, %3
  %7 = getelementptr inbounds nuw i8, ptr %2, i32 8
  %8 = load i32, ptr %7, align 2, !tbaa !18
  %9 = add nsw i32 %6, %8
  %10 = getelementptr inbounds nuw i8, ptr %2, i32 12
  %11 = load i32, ptr %10, align 2, !tbaa !19
  %12 = add nsw i32 %9, %11
  call void @llvm.lifetime.end.p0(ptr nonnull %2) #3
  ret i32 %12
}

declare void @mk16(ptr dead_on_unwind writable sret(%struct.s16) align 2, i32 noundef) local_unnamed_addr #2

; Function Attrs: nounwind
define dso_local i32 @usef(i32 noundef %0) local_unnamed_addr #0 {
  %2 = tail call float @mkf(i32 noundef %0) #3
  %3 = bitcast float %2 to i32
  ret i32 %3
}

declare float @mkf(i32 noundef) local_unnamed_addr #2

; Function Attrs: nounwind
define dso_local i32 @useu(i32 noundef %0) local_unnamed_addr #0 {
  %2 = tail call i32 @mku(i32 noundef %0) #3
  ret i32 %2
}

declare i32 @mku(i32 noundef) local_unnamed_addr #2

; Function Attrs: nounwind
define dso_local i32 @usebig(i32 noundef %0) local_unnamed_addr #0 {
  %2 = alloca %struct.sbig, align 1
  call void @llvm.lifetime.start.p0(ptr nonnull %2) #3
  call void @mkbig(ptr dead_on_unwind nonnull writable sret(%struct.sbig) align 1 %2, i32 noundef %0) #3
  br label %4

3:                                                ; preds = %4
  call void @llvm.lifetime.end.p0(ptr nonnull %2) #3
  ret i32 %10

4:                                                ; preds = %1, %4
  %5 = phi i32 [ 0, %1 ], [ %11, %4 ]
  %6 = phi i32 [ 0, %1 ], [ %10, %4 ]
  %7 = getelementptr inbounds nuw i8, ptr %2, i32 %5
  %8 = load i8, ptr %7, align 1, !tbaa !8
  %9 = sext i8 %8 to i32
  %10 = add nsw i32 %6, %9
  %11 = add nuw nsw i32 %5, 1
  %12 = icmp eq i32 %11, 40
  br i1 %12, label %3, label %4, !llvm.loop !20
}

declare void @mkbig(ptr dead_on_unwind writable sret(%struct.sbig) align 1, i32 noundef) local_unnamed_addr #2

; Function Attrs: nounwind
define dso_local i32 @usecf(i32 noundef %0) local_unnamed_addr #0 {
  %2 = tail call i64 @mkcf(i32 noundef %0) #3
  %3 = lshr i64 %2, 32
  %4 = trunc nuw i64 %3 to i32
  %5 = trunc i64 %2 to i32
  %6 = add nsw i32 %4, %5
  ret i32 %6
}

declare i64 @mkcf(i32 noundef) local_unnamed_addr #2

attributes #0 = { nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68020" "target-features"="+isa-68881" }
attributes #1 = { mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68020" "target-features"="+isa-68881" }
attributes #3 = { nounwind }

!llvm.module.flags = !{!0, !1}
!llvm.ident = !{!2}
!llvm.errno.tbaa = !{!3}

!0 = !{i32 8, !"PIC Level", i32 2}
!1 = !{i32 7, !"PIE Level", i32 2}
!2 = !{!"clang version 24.0.0git (/tmp/tmp.0v1ardkrIQ/clang 2a4703efb5955495181054738caa53a3729fe193)"}
!3 = !{!4, !5, i64 0}
!4 = !{!"__libc_errno", !5, i64 0}
!5 = !{!"int", !6, i64 0}
!6 = !{!"omnipotent char", !7, i64 0}
!7 = !{!"Simple C/C++ TBAA"}
!8 = !{!6, !6, i64 0}
!9 = !{!10, !10, i64 0}
!10 = !{!"short", !6, i64 0}
!11 = !{!12, !5, i64 0}
!12 = !{!"s12", !5, i64 0, !5, i64 4, !5, i64 8}
!13 = !{!12, !5, i64 4}
!14 = !{!12, !5, i64 8}
!15 = !{!16, !5, i64 0}
!16 = !{!"s16", !5, i64 0, !5, i64 4, !5, i64 8, !5, i64 12}
!17 = !{!16, !5, i64 4}
!18 = !{!16, !5, i64 8}
!19 = !{!16, !5, i64 12}
!20 = distinct !{!20, !21, !22}
!21 = !{!"llvm.loop.mustprogress"}
!22 = !{!"llvm.loop.unroll.disable"}
