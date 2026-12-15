# m68k worst-cell cards and measure plans (owner m68k)

Two cards for cells where ours is slower than gcc, and the run plans for UNROLL-M68K-REJUDGE (due 2026-12-27) and the WORDCMP un-fold. Judge: Os bytes; O1-O3 corpus clocks (bytes tie-break); best = gcc only.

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

## WORDCMP un-fold: run plan (due 2026-12-27)
- Cell: `word_compare_branches` (+58,959 clk, 28.5% of the gap, 3 cells): the compare is shared across 8 consumers; `sub.l`/`add.l`/`or.l` between branch tests clobber CCR, so the flags are saved once (`move.w %sr`) and restored before every later Bcc.
- Fix (a): un-fold the memory operand of the shared `cmp.l (%aN),%dM` into a data register and re-emit `cmp.l %dB,%dA` (6 clk) at each restore site, in place of `move.w %dN,%ccr` (12) plus the save (6): about 6-12 clk per site, +4 clk for the load, one more live register. A volatile operand cannot be re-read, so only the register copy is re-emitted.
- Where: `ccrcopy.rs` (copy against duplicate choice) and `cmpdup.rs`; the price model must say when the re-emit wins.
- Run: `tools/m68k_clk.py` on `word_compare_branches.c` and `word_compares.c` (68000 and 68020, O1-O3) before and after; QB Os bytes both CPUs; `llrm-m68k --tests` (release). Regression test: the volatile fixture must keep exactly one load and no `%sr` save.
