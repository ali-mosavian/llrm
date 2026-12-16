# ARM64-OS-QB: -Os objects above gcc

**TL;DR:** QuickrBasic arm64 -Os is 5.4% smaller than gcc and clang as a whole, yet 33 of 95 objects are above the per-object best (summed excess 1,236 B, 0.5%). In the five largest, ours is at or below the pin; the gap is to gcc.

- Owner arm64-deviate. Decision 2027-01-14: fix or retire each cause; no lever before three sites are counted on the QB arm64, m32 and m64 -Os corpora with the other targets unmoved.
- `gfxstmt.o` +140 B: `gstm_corners` keeps no 2-trip loop in ours or the pin (the pin's late `LoopUnrollPass` unrolls it; ours looks the same, its success is not logged); `gstm_stmt` is the LASTCALL-COLD deviation, 516 B below the pin.
- `pfpu.o` +124 B: gcc outlines `pow2`; ours and the pin inline it. The 10-point cost gap (35 against 45) is CONSTRAINED-CONVERT, two folded `sitofp` calls.
- `diag.o` +104 B: gcc folds `upcase` plus a range test; the pin's clang -Os gives ours' `csel` sequence. The pin's IR has 40 such selects in 14 of 126 files. The mask form is smaller in the pin's own -Os output of a 5-line loop: arm64 88 to 64 B, m64 48 to 36, m32 50 to 42, so other targets move (smaller).
- `declare.o` +100 B: `int_level` dispatch is emitted twice, one copy per `rhs == 0` path (pin 368 B, same size); the pin's first SimplifyCFG after InstCombine makes the second switch, and its final IR has two switches as ours does.
- `refs.o` +148 B: `args` 1,388 B against gcc 1,148 B (cold part included), ours 584 B below the pin; IR is near the pin's (376 against 392 instructions, 44 calls each), so the gap to gcc is below the IR; not traced further.
