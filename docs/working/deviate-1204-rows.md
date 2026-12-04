# Deviations renewed 2026-12-04

Structural: no output switch, so nothing to ablate. Exit: converted to the pin form or renewed again.

| Row | Measured | Buys | Owner | Exit |
|---|---|---|---|---|
| MC3-STRUCT | structural: no switch | use counts and defs from the body and one table; LIR has no use-def chains or kill flags | anyisa | 2026-12-31 |
| R2-STRUCT | structural: no switch | bodies fast regalloc does not cover go to greedy | anyisa | 2026-12-31 |
| R3-STRUCT | structural: no switch | LIR keeps `-g` as instruction tags, so no `DBG_VALUE` moves | anyisa | 2026-12-31 |
| TD-M64-OFFX86 | stale text fixed: m16/m32/m64 tables all set `post_ra_tail_duplicate 1`; only non-x86 targets keep it off | the pin's stand-alone tail duplication, x86 | greedy-subreg | 2026-12-31 |
| M1-M2-M3-MEMOPS | structural: `mergeAttributesAndFlags`, `copyFlags`, non-default address spaces and the Windows/PS library tables are not translated; no switch | the rewrite of `memccpy`/`mempcpy`/`memcpy` calls without the pin's attribute merge | anyisa | 2026-12-31 |
| IAP-1-STRUCT | structural: extract/binop users, wide sub-vectors, pointer elements and some 64-bit stores are not translated | interleaved access for the cases translated | anyisa | 2026-12-31 |
| SLP-RDX1-STRUCT | structural: the load-slice path runs first, the tree path after; no reorder or external-use lanes | SLP reduction windows of ordered loads | anyisa | 2026-12-31 |
| W1-STRUCT | structural: no sub-register operands; the narrowed copy of the argument pruning has no switch | the inliner prices a call without the arguments nothing reads | anyisa | 2026-12-31 |
| I3-STRUCT | structural: `initializes` states the bytes read and written, the pin only the must-write bytes; no switch | alias answers through a pointer parameter | anyisa | 2026-12-31 |
| CS1-STRUCT | structural: a select with a constant arm converts at compile time; no switch | x_ldcmp -O2: 1180 `fistp` against 2020 | anyisa | 2026-12-31 |
| UNROLL-ANALYZE-STRUCT | structural: the 10-trip analysis cap meets loops a lower target bar admits; same as the pin where the target keeps the bar | unroll under a lower bar | m68k | 2026-12-31 |
| UJ-EARLY | QB arm64 126 modules O1-O3: 0 B; particle -O3 asm 550 lines with the early jam off, 397 on | unroll-and-jam before the vectorizer, as gcc: particle -O3 16,743 instructions without it, 11,249 with (gcc 12,539; measured 12-02) | arm64 | 2026-12-31 |
| UP1-ARM64 | QB arm64 O2: 8 modules +978 B larger than the pin's rate (keymap.c +254 B); Os, O1, O3: 0 | unroll price 0.5 against the pin's 1.0 clocks a byte: fpbench -O2 -33% instructions | arm64 | 2026-12-31 |
| IPACP-DEPTH-ARM64 | QB arm64 O3: +1,188 B (repl.c +1,252 B, comp.c -64 B); Os, O1, O2: 0 | ipa-cp clone depth 8 (gcc's) against 4: queens -O3 106,088 -> 59,543 instructions | arm64 | 2026-12-31 |
| TL3 | m32 vsgcc 96 cells differ: counting the teardown buys 15,377 clk and costs 3,275 B against not counting (36 cells faster without it, 25 slower; worst recpow -O1 +0.8% clk); QB m32 O3 +1,561 B, m64 O3 +541 B | the pin's return block holds the frame teardown, so its length bound counts it; ours emits it after this pass and counts it here, which mirrors the pin | greedy-subreg | 2026-12-31 |
| FB2 | QB m64 O1: +645 B for the pin's widened byte load (34 modules, suggest.c +96 B); Os, O2, O3: 0 | bytes are strict at -O1/-Os/-Oz: a form longer than the one it replaces is not made | x86-m64 | 2026-12-31 |
| SQ1 | QB m32 Os +7 B, O2 +64 B, O3 +320 B (control.c +192 B) larger with the pin's rule; m64: 0. vsgcc m32 484 cells: 52 differ, the pin's rule is 536 clk faster and 46 B smaller in 11 of them | a select is split into branches only where there is a `cmov` | greedy-subreg | 2026-12-31 |
| CSE6 | vsgcc m32 484 cells: 2 differ (x_jpeg_fixed and x_jpeg_single -O3), the pin's rule 686 clk slower, 46 B smaller; QB m32 O1 +32 B, O3 +48 B | copy propagation does not go into a `lea` | anyisa | 2026-12-31 |
| CSE7 | vsgcc m32 26 cells differ: the pin's rule 6,981 clk slower in 18 (x_life -O3 +5,440 clk), 277 B smaller; QB m32 O1-O3 -143 to -203 B (refs.c -112 to -192 B), m64 Os +18 B | a `lea` counts as cheap for sharing across blocks | anyisa | 2026-12-31 |
| 3B-1 | z80 sweep 146 cells: lowering lanes (the pin's form) +178 B Os, +188 B O2 in 7 cells (overflow_builtins +110 B) and a miscompile: fixed_point_lanes p[0]*p[1] of `_Sat _Accum` reads -110464 for -110592 | the lanes stay off until the split editor copies by lane; the miscompile is the cost of dropping it (tests/run/c/fixed_point_lanes.c) | greedy-subreg | 2026-12-31 |
| R-BUF1 | z80 sweep 147 cells: without it +1,043 B Os (12 cells, fcmp_all +280 B), +918 B O2 (10 cells, fcmp_all +291 B, +82k T) | a load of a call-filled frame buffer is made again, not spilled | greedy-subreg | 2026-12-31 |
| SD2XX-STRUCT | structural: `MatchLoadCombine` runs before legalization only, no vector providers; no switch | a wide value built from byte loads becomes one load (`bswap` where reversed) | anyisa | 2026-12-31 |
| 2B-STRUCT | structural: greedy is not given a block no path reaches (LLVM removes them first) | `from_lir` returns an unreachable block as it was | greedy-subreg | 2026-12-31 |
| R1-STRUCT | structural: static copy hints are one level deep; `traceCopies` follows no chain | fast regalloc (-O0): a chain ending in an argument register is followed to its end | anyisa | 2026-12-31 |
| ML1-STRUCT | structural: the loop's register pressure is counted over its blocks in dominator order, not the pin's live registers per block | MachineLICM hoists with a pressure gate | x86-m32 | 2026-12-31 |
| CSR4 | x86 QB m32 and m64, Os to O3: 0 B (the switch reaches only `csr_spill_first` targets, 6502); the 6502 linked-image number is owed by the 6502 owner | a rematerializable range is not stored when spilled first for a callee-saved register | greedy-subreg | 2026-12-31 |
| TS1 | QB m32 Os -8 B, O2 and O3 +48 B; m64 +27 to +34 B larger with the pin's i64-only rule. vsgcc m32 484 cells: 52 differ, the pin's rule 3,072 clk faster in 8 cells (none slower) and 779 B larger (x_sf_add -Os -384 B) | the shifted-mask test arms apply to an `i32` compare, where the pin stops at `i64`: a 6-byte `test r32, imm32` against a 2-3 byte shift | greedy-subreg | 2026-12-31 |
| SLP-TRIM-PHI | QB m32, m64, arm64, O1-O3 and Os, 126 modules each: 0 B; bench nbody, nbody_single O2/O3: identical code. Unit: trimming the phi tree gives 2 vector phi pairs where the pin's tree gives 4 (`loop_carried_doubles_become_vector_phis`) | a phi tree is not trimmed: ours has 39 entries where the pin's has ~90, so trimming it vectorizes a different first group | anyisa | 2026-12-31 |
