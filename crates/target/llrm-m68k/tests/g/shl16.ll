source_filename = "s1.c"
target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

; Function Attrs: nounwind
define dso_local i32 @f(i32 noundef %0) #0 !dbg !12 {
  %2 = alloca i32, align 2
  store i32 %0, ptr %2, align 2, !tbaa !18
    #dbg_declare(ptr %2, !17, !DIExpression(), !19)
  %3 = load i32, ptr %2, align 2, !dbg !20, !tbaa !18
  %4 = shl i32 %3, 16, !dbg !21
  ret i32 %4, !dbg !22
}

attributes #0 = { nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68020" "target-features"="+isa-68881" }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5}
!llvm.ident = !{!6}
!llvm.errno.tbaa = !{!7}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 24.0.0git (https://github.com/llvm/llvm-project.git db3e292d64c03d9bafb37921e3b7ee81589ad68a)", isOptimized: true, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "s1.c", directory: ".", checksumkind: CSK_MD5, checksum: "4e0f21a146a36444fb398b6d0fe501d7")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 8, !"PIC Level", i32 2}
!5 = !{i32 7, !"PIE Level", i32 2}
!6 = !{!"clang version 24.0.0git (https://github.com/llvm/llvm-project.git db3e292d64c03d9bafb37921e3b7ee81589ad68a)"}
!7 = !{!8, !9, i64 0}
!8 = !{!"__libc_errno", !9, i64 0}
!9 = !{!"int", !10, i64 0}
!10 = !{!"omnipotent char", !11, i64 0}
!11 = !{!"Simple C/C++ TBAA"}
!12 = distinct !DISubprogram(name: "f", scope: !1, file: !1, line: 1, type: !13, scopeLine: 1, flags: DIFlagPrototyped | DIFlagAllCallsDescribed, spFlags: DISPFlagDefinition | DISPFlagOptimized, unit: !0, retainedNodes: !16, keyInstructions: true)
!13 = !DISubroutineType(types: !14)
!14 = !{!15, !15}
!15 = !DIBasicType(name: "unsigned int", size: 32, encoding: DW_ATE_unsigned)
!16 = !{!17}
!17 = !DILocalVariable(name: "x", arg: 1, scope: !12, file: !1, line: 1, type: !15)
!18 = !{!9, !9, i64 0}
!19 = !DILocation(line: 1, column: 21, scope: !12)
!20 = !DILocation(line: 1, column: 33, scope: !12)
!21 = !DILocation(line: 1, column: 35, scope: !12, atomGroup: 1, atomRank: 2)
!22 = !DILocation(line: 1, column: 26, scope: !12, atomGroup: 1, atomRank: 1)
