; ModuleID = 'struct_returns_callees.c'
source_filename = "struct_returns_callees.c"
target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

%struct.s3 = type { [3 x i8] }
%struct.s5 = type { [5 x i8] }
%struct.s6 = type { [3 x i16] }
%struct.s12 = type { i32, i32, i32 }
%struct.s16 = type { i32, i32, i32, i32 }
%struct.sbig = type { [40 x i8] }

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef i8 @mk1(i32 noundef %0) local_unnamed_addr #0 {
  %2 = trunc i32 %0 to i8
  ret i8 %2
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef i16 @mk2(i32 noundef %0) local_unnamed_addr #0 {
  %2 = trunc i32 %0 to i16
  ret i16 %2
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(argmem: write)
define dso_local void @mk3(ptr dead_on_unwind noalias nofree writable writeonly sret(%struct.s3) align 1 captures(none) initializes((0, 3)) %0, i32 noundef %1) local_unnamed_addr #1 {
  %3 = trunc i32 %1 to i8
  store i8 %3, ptr %0, align 1, !tbaa !8
  %4 = getelementptr inbounds nuw i8, ptr %0, i32 1
  %5 = add i8 %3, 1
  store i8 %5, ptr %4, align 1, !tbaa !8
  %6 = getelementptr inbounds nuw i8, ptr %0, i32 2
  %7 = add i8 %3, 2
  store i8 %7, ptr %6, align 1, !tbaa !8
  ret void
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef i32 @mk4(i32 noundef returned %0) local_unnamed_addr #0 {
  ret i32 %0
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(argmem: write)
define dso_local void @mk5(ptr dead_on_unwind noalias nofree writable writeonly sret(%struct.s5) align 1 captures(none) initializes((0, 5)) %0, i32 noundef %1) local_unnamed_addr #1 {
  %3 = trunc i32 %1 to i8
  store i8 %3, ptr %0, align 1, !tbaa !8
  %4 = getelementptr inbounds nuw i8, ptr %0, i32 1
  %5 = add i8 %3, 1
  store i8 %5, ptr %4, align 1, !tbaa !8
  %6 = getelementptr inbounds nuw i8, ptr %0, i32 2
  %7 = add i8 %3, 2
  store i8 %7, ptr %6, align 1, !tbaa !8
  %8 = getelementptr inbounds nuw i8, ptr %0, i32 3
  %9 = add i8 %3, 3
  store i8 %9, ptr %8, align 1, !tbaa !8
  %10 = getelementptr inbounds nuw i8, ptr %0, i32 4
  %11 = add i8 %3, 4
  store i8 %11, ptr %10, align 1, !tbaa !8
  ret void
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(argmem: write)
define dso_local void @mk6(ptr dead_on_unwind noalias nofree writable writeonly sret(%struct.s6) align 2 captures(none) initializes((0, 6)) %0, i32 noundef %1) local_unnamed_addr #1 {
  %3 = trunc i32 %1 to i16
  store i16 %3, ptr %0, align 2, !tbaa !9
  %4 = getelementptr inbounds nuw i8, ptr %0, i32 2
  %5 = add i16 %3, 1
  store i16 %5, ptr %4, align 2, !tbaa !9
  %6 = getelementptr inbounds nuw i8, ptr %0, i32 4
  %7 = add i16 %3, 2
  store i16 %7, ptr %6, align 2, !tbaa !9
  ret void
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local i64 @mk8(i32 noundef %0) local_unnamed_addr #0 {
  %2 = add nsw i32 %0, 1
  %3 = zext i32 %2 to i64
  %4 = zext i32 %0 to i64
  %5 = shl nuw i64 %4, 32
  %6 = or disjoint i64 %5, %3
  ret i64 %6
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(argmem: write)
define dso_local void @mk12(ptr dead_on_unwind noalias nofree writable writeonly sret(%struct.s12) align 2 captures(none) initializes((0, 12)) %0, i32 noundef %1) local_unnamed_addr #1 {
  store i32 %1, ptr %0, align 2, !tbaa !11
  %3 = getelementptr inbounds nuw i8, ptr %0, i32 4
  %4 = add nsw i32 %1, 1
  store i32 %4, ptr %3, align 2, !tbaa !13
  %5 = getelementptr inbounds nuw i8, ptr %0, i32 8
  %6 = add nsw i32 %1, 2
  store i32 %6, ptr %5, align 2, !tbaa !14
  ret void
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(argmem: write)
define dso_local void @mk16(ptr dead_on_unwind noalias nofree writable writeonly sret(%struct.s16) align 2 captures(none) initializes((0, 16)) %0, i32 noundef %1) local_unnamed_addr #1 {
  store i32 %1, ptr %0, align 2, !tbaa !15
  %3 = getelementptr inbounds nuw i8, ptr %0, i32 4
  %4 = add nsw i32 %1, 1
  store i32 %4, ptr %3, align 2, !tbaa !17
  %5 = getelementptr inbounds nuw i8, ptr %0, i32 8
  %6 = add nsw i32 %1, 2
  store i32 %6, ptr %5, align 2, !tbaa !18
  %7 = getelementptr inbounds nuw i8, ptr %0, i32 12
  %8 = add nsw i32 %1, 3
  store i32 %8, ptr %7, align 2, !tbaa !19
  ret void
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef float @mkf(i32 noundef %0) local_unnamed_addr #0 {
  %2 = bitcast i32 %0 to float
  ret float %2
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef i32 @mku(i32 noundef returned %0) local_unnamed_addr #0 {
  ret i32 %0
}

; Function Attrs: nofree norecurse nosync nounwind memory(argmem: write)
define dso_local void @mkbig(ptr dead_on_unwind noalias nofree writable writeonly sret(%struct.sbig) align 1 captures(none) %0, i32 noundef %1) local_unnamed_addr #2 {
  br label %4

3:                                                ; preds = %4
  ret void

4:                                                ; preds = %2, %4
  %5 = phi i32 [ 0, %2 ], [ %9, %4 ]
  %6 = add nsw i32 %5, %1
  %7 = trunc i32 %6 to i8
  %8 = getelementptr inbounds nuw i8, ptr %0, i32 %5
  store i8 %7, ptr %8, align 1, !tbaa !8
  %9 = add nuw nsw i32 %5, 1
  %10 = icmp eq i32 %9, 40
  br i1 %10, label %3, label %4, !llvm.loop !20
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local i64 @mkcf(i32 noundef %0) local_unnamed_addr #0 {
  %2 = add nsw i32 %0, 1
  %3 = zext i32 %2 to i64
  %4 = zext i32 %0 to i64
  %5 = shl nuw i64 %4, 32
  %6 = or disjoint i64 %5, %3
  ret i64 %6
}

attributes #0 = { mustprogress nofree norecurse nosync nounwind willreturn memory(none) "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68020" "target-features"="+isa-68881" }
attributes #1 = { mustprogress nofree norecurse nosync nounwind willreturn memory(argmem: write) "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68020" "target-features"="+isa-68881" }
attributes #2 = { nofree norecurse nosync nounwind memory(argmem: write) "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68020" "target-features"="+isa-68881" }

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
