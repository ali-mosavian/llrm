# m68k unroll markers: the re-judge (card UNROLL-M68K-REJUDGE, owner m68k, due 2026-12-27)

Markers: UNROLL-OS-TRIAL-M68K, UNROLL-O1-TRIAL, UNROLL-O1-M68K, UNROLL-NEST-TRIAL, UNROLL-ANALYZE, UNROLL-MUL-CALL (exit 2027-01-14), UNROLL-OS-TRIAL-ANALYZED.

## Question
With each switched off, do the m68k results stay within the gain the marker claims? Keep, renew with a review date of three months or less, or retire.

## Cells
- QB: the 125 compilable modules of the QB tree at 68000 and 68020, Os, O1, O2, O3: `.text` bytes against gcc.
- Corpus: `tests/run/c`, every program that compiles, at 68000 and 68020, O1, O2, Os: qemu-traced clocks and bytes against gcc.
- Compile cost: instructions:u of `llrm-cc -c` over the QB modules, same levels, on and off.

## Switches
- `LLRM_NO_UNROLL_TRIAL=1`: the trials (OS-TRIAL-M68K, O1-TRIAL, NEST-TRIAL).
- The others (UNROLL-O1-M68K, UNROLL-ANALYZE, UNROLL-MUL-CALL) have none: one build per marker with its knob off (m68k `Tti` default), same tip.

## Harness
- Bytes: `tools/analysis/qbbars.py m68k-68000 Os DIST` (and `m68k-68020`, O1-O3), best = gcc only.
- Clocks: `tools/m68k_clk.py --cc DIST/llrm-cc --cpus 68000,68020 --levels O1,O2,Os tests/run/c/*.c` with `GCC_M68K` set and `cycles` built from the checkout.
- Judge: Os bytes; O1-O3 clocks (bytes tie-break); one table per marker with the worst module and the worst cell.

## Output
Verdict and renewal date in the marker text, the table in the PR body, in one head.

## Results (2026-12-15)
One build, a knob per id, `tests/run/c` clocks and QuickrBasic bytes, off minus on; A/A 0 cells.
- UNROLL-O1-M68K: renewed, exit 2027-03-13, re-measure 2027-01-14. -O1 clocks: 68000 +9.08 M, 68020 +314 K with it off; QB code 4,568 / 5,402 B larger with it, compile +9.8 / +12.1%.
- UNROLL-ANALYZE: renewed on the pair with the unroll trials off (they unroll the same loops: the knob reads zero with them on). 68020 O2 +3,591 clk, O3 +43,896 clk with it off; the 68000 is identical.
- UNROLL-NEST-O1: net clocks favour off (68000 -251 K, 68020 -222 K) through one cell, memfuncs_runtime (+138 B, +691,494 clk with it on). Cause: the trial prices a nest 1-3% faster, the copies lengthen the live ranges of the hot inlined loops and spill, and the clocks do not move. The 4 nests that shrink gained 93-99%. Fix in progress: at -O1 a nest unroll is kept only where the module does not grow; retire head by 2026-12-28 if it does not land.
- UNROLL-OS-TRIAL-ANALYZED (2026-12-17, tip a5caae9350): renewed, exit 2027-03-13. Off minus on: Os +2,554 B (68000) / +2,316 B (68020), 8 programs larger, none smaller; Os clocks +10.2 M / +2.0 M; O1 clocks +3.14 M / +0.53 M (10 of 12 and 11 of 13 changed cells slower; worst `mul_constants` +2.9 M, +2,260 B). QB Os: no module differs; QB O1: three of four changed modules are smaller off (68000 -602, -940, -228, +168 B), but -O1 is judged by clocks.
