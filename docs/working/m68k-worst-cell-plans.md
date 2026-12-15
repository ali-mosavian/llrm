# m68k worst-cell cards and measure plans (owner m68k)

Two cards for cells where ours is slower than gcc, and the run plan for UNROLL-M68K-REJUDGE (due 2026-12-27); the WORDCMP un-fold was tried and dropped. Judge: Os bytes; O1-O3 corpus clocks (bytes tie-break); best = gcc only.

## ROTATE-WORD (measure by 2026-12-28, review 2027-03-13)
- Cell: `rotate_small` 68000 Os, 37,166 clk against gcc 28,510 (1.30x).
- Cause: an i16 rotate by a register count expands to `lsl`/`lsr`/`or` plus `and.l #65535`; gcc emits `rol.w`/`ror.w %dN,%dM`. i8 already selects `rol.b`/`ror.b`.
- Lever: select the word rotate for a funnel shift of one i16 value, as for i8.
- Measure: `tools/m68k_clk.py --cc DIST/llrm-cc --cpus 68000,68020 --levels O1,O2,Os tests/run/c/rotate_small.c`, before and after; QB `.text` unchanged or smaller.

## DIV16-CONST (measure by 2026-12-28, review 2027-03-13)
- Cell: `counter_compare_after_step` 68000 O1 (clocks of `__divsi3` are data-dependent, so the ratio is a bound; the cause is not).
- Cause: `x/3` of a short calls `__divsi3`/`__udivsi3`; gcc emits `muls.w #21846,%d0; clr.w %d0; swap %d0` plus a sign fix.
- Lever: divide an operand known to fit 16 bits by a constant with the 16x16->32 multiply high part.
- Measure: as above on `counter_compare_after_step.c`; libcall count must drop to 0 in the object (`nm`).

## UNROLL-M68K-REJUDGE: run plan (due 2026-12-27)
Markers: UNROLL-OS-TRIAL-M68K, UNROLL-O1-TRIAL, UNROLL-NEST-TRIAL (all by `LLRM_NO_UNROLL_TRIAL=1`), UNROLL-O1-M68K, UNROLL-NEST-O1 and UNROLL-ANALYZE (a `Tti` hook each in `machine.rs`: one build per marker with the hook returning its off value).
1. Build the tip `llrm-cc` and `llrm-m68k-llc` once (one nice-19 `-j4` job, own target dir).
2. Bytes: for CPU in 68000 68020 and LEVEL in Os O1 O2 O3, `QB_TREE=<qb-canonical> PIN_BIN=<pin bin> LLRM_EXPECT_SHA=<stamp> tools/analysis/qbbars.py m68k-CPU LEVEL DIST`, with and without `LLRM_NO_UNROLL_TRIAL=1`; 125 modules.
3. Clocks: `GCC_M68K=<root> tools/m68k_clk.py --cc DIST/llrm-cc --cpus 68000,68020 --levels O1,O2,Os tests/run/c/*.c`, on and off; compare per cell.
4. Compile cost: instructions:u of `llrm-cc -c` over the QB modules, on and off.
5. Per marker one table (bytes, clocks, Gi on/off, worst module, worst cell) and a verdict: keep with a dated measure, or retire in the same head (knob to its off value, narrow test, identity).

## WORDCMP un-fold: tried 2026-12-15, mixed, dropped
- Cell: `word_compare_branches`: eight branches read one compare of two words; the codes are saved once (`move.w %sr`) and restored (`move.w %dN, %ccr`, 12 clk) before each later branch.
- Tried: `IsProfitableToFold` refuses a load into a compare whose codes have more than one reader, so the emitter runs the compare again (`cmp.l %dB, %dA`, 6 clk) per reader. The fixture function went from 6 restores and 3 saves to 2 and 2 (42 to 38 instructions); the two left cross a block edge, which the per-block re-emit does not reach.
- Result, clocks (68000 / 68020): `word_compare_branches` -2.2% / -1.8% at O1, -2.2% (O2, O3) on the 68000, +3.4% at O2 and O3 on the 68020; `word_compares` +98 B and +1.2% at O2 and O3 on the 68000. The gap shrinks about 5%; keeping both operands live costs the restores back at O2 and O3.
- Dropped: a reader-count floor would be tuned on these two cells. Next try: the restores that cross a block edge (rematerialize the compare in the successor), not the fold.
