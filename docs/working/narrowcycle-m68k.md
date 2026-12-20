# NARROW-CYCLE on m68k, 12-04

Measured as bytes, pass on against `LLRM_NO_NARROWCYCLE=1` (off), one build per table; negative: the pass is smaller.

## Before the scope fix: tests/run/c, 11 of 1578 measured cells differed (ours vs ablated)

| cpu | program | level | bytes ours | bytes ablated | ours vs ablated | clocks ours | clocks ablated | clk ours vs ablated |
|---|---|---|---|---|---|---|---|---|
| 68000 | counter_compare_after_step | Os | 166 | 170 | -4 B | <=9984 | <=10012 | -28 |
| 68000 | div_constants_short | O1 | 4962 | 5000 | -38 B | <=32677850 | <=32706118 | -28268 |
| 68000 | div_constants_short | Os | 3964 | 4036 | -72 B | <=34195470 | <=34223018 | -27548 |
| 68000 | phi_slot_unknown_arm | O1 | 258 | 284 | -26 B | 615990 | 641194 | -25204 |
| 68020 | counter_compare_after_step | O2 | 186 | 180 | +6 B | <=3847 | <=3870 | -23 |
| 68020 | counter_compare_after_step | O3 | 214 | 220 | -6 B | <=3358 | <=3412 | -54 |
| 68020 | counter_compare_after_step | Os | 166 | 170 | -4 B | <=4217 | <=4237 | -20 |
| 68020 | div_constants_short | O2 | 4664 | 4470 | +194 B | <=9216283 | <=9199400 | +16883 |
| 68020 | div_constants_short | O3 | 5062 | 5116 | -54 B | <=9224440 | <=9221709 | +2731 |
| 68020 | div_constants_short | Os | 3874 | 3928 | -54 B | <=9977303 | <=9983348 | -6045 |
| 68020 | phi_slot_unknown_arm | O1 | 246 | 272 | -26 B | <=293778 | <=295880 | -2102 |

None of the 11 differs after the scope fix below (the two cost cells included). 366 further cells (47 programs) did not compile on either side. Clocks are qemu upper bounds.

## After: a piece must be a cycle that is more than a counter (`plan`: `is_cycle`, `is_counter`)

- tests/run/c, 243 programs x 68000/68020 x O1/O2/O3/Os: 1644 cells measured, 0 differ (300 do not compile on either side).
- m68k bench (crates/target/llrm-m68k/bench, 24 programs x 2 CPUs x 4 levels = 184 cells): 8 differ, all crc16: -26 B at O1/O2/O3 and -6 B at Os, on both CPUs.

## QB (qb-canonical, 126 modules, code bytes, scoped pass against off)

| CPU | level | objects | modules that differ (scoped, B) | unscoped pass, B |
|---|---|---|---|---|
| 68000 | O1 | 125 | expr.c -2, pixmem.c -10 | expr.c -2, suggest.c -6, stmts.c +6, exec.c -2, indent.c +2, pixmem.c -10 |
| 68000 | O2 | 125 | pixmem.c -64 | suggest.c +30, stmts.c +6, exec.c -2, play.c -4, pixmem.c -74 |
| 68000 | O3 | 125 | pixmem.c -62 | suggest.c +30, stmts.c +6, exec.c -2, play.c -4, pixmem.c -72 |
| 68000 | Os | 125 | pixmem.c -40 | suggest.c +64, stmts.c +8, exec.c -2, pixmem.c -40 |
| 68020 | O1 | 126 | pixmem.c -44 | pixmem.c -44 |
| 68020 | O2 | 126 | pixmem.c -56 | pixmem.c -56 |
| 68020 | O3 | 126 | pixmem.c -56 | pixmem.c -56 |
| 68020 | Os | 126 | pixmem.c -40 | pixmem.c -40 |

The unscoped pass grew a QB module (+6 to +8 B at 68000, a down counter carried as a byte whose entry became a copy and an `and.b`) and another (+30 B at -O2/-O3, +64 B at -Os, a merge phi); the scoped pass grows nothing. m64: 0 modules differ at all four levels. That QB module does not compile on m68k on either side (125 objects at 68000).

Cause of the 68020 -O2 div_constants_short +194 B: the tail loop's `x` is a merge phi of six forms of the counter, read as a short; narrowing it put an `extl` at each wide use and spilled the loop's other counter to the frame. The pass priced one iteration of the narrowed operations, not that live-set growth, so merge phis are the pin's.
