; ModuleID = 'data_rt/ld_fp.c'
source_filename = "data_rt/ld_fp.c"
target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-f80:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

; Function Attrs: nounwind
define dso_local x86_fp80 @ld_fp_use(x86_fp80 noundef %0) local_unnamed_addr #0 {
  %2 = tail call x86_fp80 @floorl(x86_fp80 noundef %0) #3
  %3 = tail call x86_fp80 @sinl(x86_fp80 noundef %0) #3
  %4 = fadd x86_fp80 %2, %3
  ret x86_fp80 %4
}

declare x86_fp80 @floorl(x86_fp80 noundef) local_unnamed_addr #1

declare x86_fp80 @sinl(x86_fp80 noundef) local_unnamed_addr #1

; Function Attrs: nounwind
define dso_local x86_fp80 @ld_fp_via(ptr nofree noundef readonly captures(none) %0, x86_fp80 noundef %1) local_unnamed_addr #0 {
  %3 = tail call x86_fp80 %0(x86_fp80 noundef %1) #3
  ret x86_fp80 %3
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none)
define dso_local noundef x86_fp80 @ld_fp_pass(x86_fp80 noundef returned %0) local_unnamed_addr #2 {
  ret x86_fp80 %0
}

attributes #0 = { nounwind "no-builtins" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68020" "target-features"="+isa-68881" }
attributes #1 = { "no-builtins" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68020" "target-features"="+isa-68881" }
attributes #2 = { mustprogress nofree norecurse nosync nounwind willreturn memory(none) "no-builtins" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68020" "target-features"="+isa-68881" }
attributes #3 = { nobuiltin nounwind "no-builtins" }

!llvm.module.flags = !{!0, !1, !2}
!llvm.ident = !{!3}
!llvm.errno.tbaa = !{!4}

!0 = !{i32 1, !"long-double-type", !"x86_fp80"}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{!"clang version 24.0.0git (/tmp/tmp.0BjDFlVxSs/clang 0a5317cedaa0ec24e1f4e206ef2e1a0e4103d738)"}
!4 = !{!5, !6, i64 0}
!5 = !{!"__libc_errno", !6, i64 0}
!6 = !{!"int", !7, i64 0}
!7 = !{!"omnipotent char", !8, i64 0}
!8 = !{!"Simple C/C++ TBAA"}
