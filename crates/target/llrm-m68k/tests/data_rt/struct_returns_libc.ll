; ModuleID = 'struct_returns_libc.c'
source_filename = "struct_returns_libc.c"
target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

%struct.lldiv_t = type { i64, i64 }

; Function Attrs: mustprogress nofree nosync nounwind willreturn memory(none)
define dso_local i32 @use_div(i32 noundef %0, i32 noundef %1) local_unnamed_addr #0 {
  %3 = tail call i64 @div(i32 noundef %0, i32 noundef %1) #3
  %4 = lshr i64 %3, 32
  %5 = trunc nuw i64 %4 to i32
  %6 = trunc i64 %3 to i32
  %7 = mul nsw i32 %5, 100
  %8 = add nsw i32 %7, %6
  ret i32 %8
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(ptr captures(none)) #1

; Function Attrs: mustprogress nofree nosync nounwind willreturn memory(none)
declare i64 @div(i32 noundef, i32 noundef) local_unnamed_addr #0

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #1

; Function Attrs: mustprogress nofree nosync nounwind willreturn memory(none)
define dso_local i32 @use_ldiv(i32 noundef %0, i32 noundef %1) local_unnamed_addr #0 {
  %3 = tail call i64 @ldiv(i32 noundef %0, i32 noundef %1) #3
  %4 = lshr i64 %3, 32
  %5 = trunc nuw i64 %4 to i32
  %6 = trunc i64 %3 to i32
  %7 = mul nsw i32 %5, 100
  %8 = add nsw i32 %7, %6
  ret i32 %8
}

; Function Attrs: mustprogress nofree nosync nounwind willreturn memory(none)
declare i64 @ldiv(i32 noundef, i32 noundef) local_unnamed_addr #0

; Function Attrs: mustprogress nofree nosync nounwind willreturn memory(none)
define dso_local i32 @use_lldiv(i64 noundef %0, i64 noundef %1) local_unnamed_addr #0 {
  %3 = alloca %struct.lldiv_t, align 2
  call void @llvm.lifetime.start.p0(ptr nonnull %3) #4
  call void @lldiv(ptr dead_on_unwind nonnull writable sret(%struct.lldiv_t) align 2 %3, i64 noundef %0, i64 noundef %1) #5
  %4 = load i64, ptr %3, align 2, !tbaa !8
  %5 = trunc i64 %4 to i32
  %6 = mul nsw i32 %5, 100
  %7 = getelementptr inbounds nuw i8, ptr %3, i32 8
  %8 = load i64, ptr %7, align 2, !tbaa !11
  %9 = trunc i64 %8 to i32
  %10 = add nsw i32 %6, %9
  call void @llvm.lifetime.end.p0(ptr nonnull %3) #4
  ret i32 %10
}

; Function Attrs: mustprogress nounwind willreturn memory(argmem: readwrite)
declare void @lldiv(ptr dead_on_unwind writable sret(%struct.lldiv_t) align 2, i64 noundef, i64 noundef) local_unnamed_addr #2

attributes #0 = { mustprogress nofree nosync nounwind willreturn memory(none) "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #1 = { mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { mustprogress nounwind willreturn memory(argmem: readwrite) "no-trapping-math"="true" "stack-protector-buffer-size"="8" }
attributes #3 = { nounwind willreturn memory(none) }
attributes #4 = { nounwind }
attributes #5 = { nounwind willreturn memory(argmem: readwrite) }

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
!8 = !{!9, !10, i64 0}
!9 = !{!"", !10, i64 0, !10, i64 8}
!10 = !{!"long long", !6, i64 0}
!11 = !{!9, !10, i64 8}
