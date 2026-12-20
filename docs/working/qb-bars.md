# QuickrBasic bars, release/next 2588dd95e3

Where the QB product stands against the best of gcc-15 and the pin's clang, per target and level. Regenerate with the commands below; the tables are one run, 2026-12-04.

A module whose object defines different global symbols from a bar's (`nm --defined-only`, T D B R C; statics may be inlined away) is reported as `symbol set differs: ours vs gcc: lacks [...] extra [...]` and listed under `failed:`, never summed: a smaller sum from a lost function is not a better compile (`tools/symbolset.py`). `qbclock.py symsets REF_OUT OUT` does the same for two builds of one tree.

## Bytes

`tools/analysis/qbbars.py ARCH LEVEL DIST` with `QB_TREE=qb-canonical`: every module the QB product build compiles, whole bytes (code plus rodata plus data), ours against the per-module best of gcc-15 and clang (m68k: gcc only, `-msoft-float`). "ratio" is the geomean of ours/best over the modules; "worse" counts modules where ours is larger than the best; "worst" is the module with the largest excess in bytes.

| target | level | modules | ours | best | ratio | worse | worst module |
|---|---|---|---|---|---|---|---|
| m32 | O1 | 126/126 | 462324 | 474318 | 1.0325 | 67 | comp.c +3380 |
| m32 | O2 | 126/126 | 529265 | 510678 | 1.0428 | 70 | synth.c +4930 |
| m32 | O3 | 126/126 | 545620 | 542294 | 1.0170 | 55 | synth.c +2971 |
| m32 | Os | 126/126 | 331306 | 373837 | 0.9677 | 41 | link.c +322 |
| m64 | O1 | 126/126 | 480778 | 474016 | 1.0555 | 79 | comp.c +4742 |
| m64 | O2 | 126/126 | 540115 | 530455 | 1.0478 | 65 | synth.c +5085 |
| m64 | O3 | 126/126 | 582327 | 589803 | 1.0169 | 50 | ast.c +968 |
| m64 | Os | 126/126 | 350730 | 382124 | 0.9933 | 60 | declare.c +507 |
| arm64 | O1 | 126/126 | 484727 | 470393 | 1.0598 | 80 | comp.c +3925 |
| arm64 | O2 | 126/126 | 509887 | 496609 | 1.0536 | 65 | array.c +4572 |
| arm64 | O3 | 126/126 | 544803 | 554105 | 1.0022 | 41 | repl.c +1432 |
| arm64 | Os | 126/126 | 376631 | 408743 | 0.9828 | 46 | pfpu.c +232 |
| m68k-68000 | O1 | 125/126 | 459978 | 458051 | 1.0115 | 68 | comp.c +2669 |
| m68k-68000 | O2 | 125/126 | 525061 | 546756 | 0.9543 | 47 | synth.c +12450 |
| m68k-68000 | O3 | 125/126 | 538926 | 671616 | 0.8123 | 21 | errmsg.c +768 |
| m68k-68000 | Os | 125/126 | 352799 | 402427 | 0.9552 | 35 | link.c +460 |
| m68k-68020 | O1 | 125/126 | 446110 | 447221 | 1.0362 | 74 | comp.c +2949 |
| m68k-68020 | O2 | 125/126 | 493927 | 520550 | 0.9610 | 51 | song.c +780 |
| m68k-68020 | O3 | 125/126 | 507789 | 637446 | 0.8200 | 24 | nheap.c +426 |
| m68k-68020 | Os | 125/126 | 347765 | 389967 | 0.9608 | 40 | link.c +496 |

The m68k rows read 125 of 126 at both CPUs, from different columns: a QB module needs `FE_DOWNWARD` and the other fenv modes, which the m68k `fenv.h` declares only with an FPU. At 68000 it is not buildable by gcc soft-float, the pin's clang (rc 1, same error) or ours, so the 68000 bar excludes it. At 68020 ours and the pin's clang compile it and gcc soft-float does not, so the module has no gcc cell and is excluded there too. The m68k gcc bar is mixed: that QB module goes through llrm-cc and `align8.h` is shared. The m68k libc floor is the 68020, and both columns link the same compiler-rt archive (llrm's), so neither column carries a libgcc. A 68000 build counted on a 68020 CPU is a known limit of the m68k instruction column (none exists yet); no 68000 clocks are claimed.

Units: the tables count the 126 modules of the perf build (`build/hostperf/basic`). The unit-test build (`build/host/unit_tests`) compiles 217 sources, the UI modules with the Makefile's default `-DAC=1` among them; with the perf build that is 219 distinct sources, 312 compiles with their own flags. A combiner hang in a UI module at -O3 sat outside the 126 and no byte bar saw it, so the hang bar below compiles all 312.

The arm64 byte bar reads 0/126 when `PIN_BIN` names a pin build without the AArch64 target: every clang cell fails, and a module counts only with all three columns (2026-12-19). It needs a pin built with AArch64 (`PIN_BIN_ARM64`) or another clang column.

## Hang bar

`tools/analysis/qbhang.py ARCH LEVEL DIST`: every unit above, compiled by `DIST/llrm-cc` under a time cap (120 s) and a memory cap (8 GB); a unit that times out, runs out of memory or crashes fails the bar (exit 1), and one over 10 s is listed. A crash is a signal or an abort or panic in a child's message, as `llrm-cc` exits 1 for a child it lost. Run it for m64, m32 and arm64 at O2, O3 and Os. arm64 needs `LLRM_A64_CLANG` naming a clang with the AArch64 target (one unit has inline asm; the pin build here has no AArch64 and reads it as a refusal).

## Instructions

`tools/analysis/qbclock.py build ARCH LEVEL VARIANT DIST QB_TREE OUT` for ours, gcc and clang, then `qbclock.py bench --instructions OUT_PREFIX` over the 14 `tools/bench/*.bas` programs: executed instructions (x86: `instructions:u` under perf; arm64: guest instructions under `qemu-aarch64`, one per block, the fixed-clock build), median of 3 runs (arm64: one run, the fixed-clock guest count does not move; the A/A column is the check), one cwd, equal-length exe paths, same environment, ASLR off. "ratio" is the geomean of ours/best over the programs; "worse" counts programs above 1 beyond the A/A noise of the same binary under another name; "noise" is the largest A/A spread of the level. Cycles are not judged here.

| target | level | programs | ratio | worse | noise | worst program |
|---|---|---|---|---|---|---|
| m32 | O1 | 14 | 0.8606 | 1 | 0.00016 | single.bas 1.027 |
| m32 | O2 | 14 | 0.9520 | 0 | 0.00002 | subcalls.bas 1.000 |
| m32 | O3 | 14 | 0.9666 | 2 | 0.00001 | single.bas 1.058 |
| m64 | O1 | 14 | 0.8039 | 0 | 0.00046 | strings.bas 0.997 |
| m64 | O2 | 14 | 0.9443 | 0 | 0.00022 | subcalls.bas 0.973 |
| m64 | O3 | 14 | 0.9720 | 2 | 0.00003 | dbl_fn.bas 1.180 |
| arm64 | O1 | 14 | 0.9861 | 4 | 0.00000 | subcalls.bas 1.034 |
| arm64 | O2 | 14 | 0.9573 | 1 | 0.00000 | strings.bas 1.013 |
| arm64 | O3 | 14 | 0.9576 | 2 | 0.00000 | strings.bas 1.013 |
| m68k | all | not measured | | | | not measured: `pfpu.c` (long double + fenv, FE_* needs an FPU) is not buildable at 68000 by gcc soft-float, the pin's clang or ours, and at 68020 not by gcc soft-float (FE_* needs an FPU) |

Os is not measured for instructions (it is judged by bytes).

## Rerun

```
QB_TREE=<qb-canonical> PIN_BIN=<pin clang bin> LLRM_EXPECT_SHA=<sha of the dist> python3 tools/analysis/qbbars.py m64 O2 <dist>
python3 tools/analysis/qbclock.py build [--detclock] m64 O2 ours <dist> <qb tree> <out>-ours   # and gcc, clang; --detclock for arm64
python3 tools/analysis/qbclock.py bench --instructions <out>
QB_TREE=<qb-canonical> PIN_BIN=<pin clang bin> LLRM_EXPECT_SHA=<sha of the dist> python3 tools/analysis/qbhang.py m64 O3 <dist>   # the hang bar
```
