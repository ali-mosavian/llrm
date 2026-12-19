# ARM64-OS-QB: -Os objects above gcc

**TL;DR:** QuickrBasic arm64 -Os is 5.4% smaller than gcc and clang as a whole, yet 33 of 95 objects are above the per-object best (summed excess 1,236 B, 0.5%). In the five largest, ours is at or below the pin; the gap is to gcc.

- Owner arm64-deviate. Decision 2027-01-14: fix or retire each cause; no lever before three sites are counted on the QB arm64, m32 and m64 -Os corpora with the other targets unmoved.
- `gfxstmt.o` +140 B: `gstm_corners` keeps no 2-trip loop in ours or the pin (the pin's late `LoopUnrollPass` unrolls it; ours looks the same, its success is not logged); `gstm_stmt` is the LASTCALL-COLD deviation, 516 B below the pin.
- A QB module's object +124 B: gcc outlines `pow2`; ours and the pin inline it. The 10-point cost gap (35 against 45) is CONSTRAINED-CONVERT, two folded `sitofp` calls.
- `diag.o` +104 B: gcc folds `upcase` plus a range test; the pin's clang -Os gives ours' `csel` sequence. The pin's IR has 40 such selects in 14 of 126 files. The mask form is smaller in the pin's own -Os output of a 5-line loop: arm64 88 to 64 B, m64 48 to 36, m32 50 to 42, so other targets move (smaller).
- `declare.o` +100 B: `int_level` dispatch is emitted twice, one copy per `rhs == 0` path (pin 368 B, same size); the pin's first SimplifyCFG after InstCombine makes the second switch, and its final IR has two switches as ours does.
- `refs.o` +148 B: `aend` (`refs.c:650`, a 5-case switch that lowers to nine instructions, a bit-mask test) is inlined at 5 sites, as the pin does at the same cost 30 against threshold 50; gcc keeps it out of line (`args` 1,388 B against 1,148 B). Pricing the switch by its lowered size in the -Os guard is net -4 B on QB (`refs.c` -40, `pfil.c` -44, `comp.c` +16, `debuglocals.c` +64): the guard's group rule already prices the dying callee, and the loss is a copy that shrinks after inlining, which no estimate sees. Accepted gap: row ARM64-OS-QB-AEND.
- `program.c` +72 B: the pin inlines `prog_copy` (a `memmove` wrapper) at cost -25 against threshold 75, as ours does; row ARM64-OS-QB-PROGCOPY.
- `symbols.c` +76 B whole (data): SLPVectorizer's four 16 B constants, the pin's too; row ARM64-OS-QB-SLPCONST.
