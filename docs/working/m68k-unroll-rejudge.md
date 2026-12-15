# m68k unroll markers: the re-judge (card UNROLL-M68K-REJUDGE, owner m68k, due 2026-12-27)

Markers: UNROLL-OS-TRIAL-M68K, UNROLL-O1-TRIAL, UNROLL-O1-M68K, UNROLL-NEST-TRIAL, UNROLL-ANALYZE (exit 2026-12-31), UNROLL-MUL-CALL (exit 2026-12-20).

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
