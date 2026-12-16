# x87 deviations with no recorded measure (card, owner x87, measure by 2026-12-27)

Six markers name no dated, numbered measure. Each exits 2026-12-31 unless its measure below is taken by 2026-12-27 and the marker renewed (three months at most) or retired.

| Id | Where | Measure to take |
|---|---|---|
| TL1 | `latetaildup.rs` | structural (a copy keeps no callee): count the cells where the pin copies a tail with a call; none, retire |
| WIDE-ZERO-REMAT | `coalescer/pass.rs` | guard off minus on over the corpus; jpeg_fixed m64 -Os +42 B is the cell it was added for |
| 6502-LONG-SHIFT | `llrm-6502/src/dagisel/combine.rs` | the 81 programs at every level, bytes and clocks, long-shift forms off minus on |
| 6502-UNROLL-RATE | `llrm-6502/src/driver.rs` | the judge's rate against an infinite rate, -O2 and -O3, bytes and clocks |
| UP1-CALL-O1 | `Tti::unroll_o1_prices_calls` | m68k -O1 unroll, call priced as the pin's `estimate_num_insns` minus the size-neutral rule; date the cell |
| X87-FCMP-AH | `statustest.rs`, `keeps_sahf_where_bytes_are_held` | `sahf` against `test ah` at m32 -O1: x_ld_cmp3 184 -> 180 B is the cell; clocks on the 486 (2 against 1) |

## Results, 2026-12-16

One knob build off tip ab1b8ed931, each arm reach-checked, A/A 0 cells at every sweep.

| Id | Result | Outcome |
|---|---|---|
| TL1 | the pin's pass after allocation copied 0 tails holding a call in 417 compiles (i686, x86_64; -O2, -Os); the counter sees returns (11 to 20 copied) | marker retired (text) |
| WIDE-ZERO-REMAT | the guard is reached (up to 174 times a program) but removing it moves 0 of 217 programs and 0 of 126 QuickrBasic modules at m64 and m32 -Os | guard retired (code head) |
| 6502-LONG-SHIFT | off minus on, 162 programs: -O1 +547 B / +11,537 clk, -O2 +953 B / +17.16 M clk, -O3 +1,109 B / +17.16 M clk; -Os -219 B / +50,342 clk | renewed for -O1 to -O3; -Os form off (code head) |
| 6502-UNROLL-RATE | off minus on: -O2 -10,820 B / +1,089,214 clk, -O3 -10,752 B / +1,106,527 clk, 19 cells each | renewed |
| UP1-CALL-O1 | a synthetic file of loops with a call differs (537 against 536 instructions); 0 of 280 corpus cells and 0 of 252 QuickrBasic module texts move | retired (code head) |
| X87-FCMP-AH | m32 -O1 and -O2, 7 cells: `test ah` is +132 B and +47 executed instructions; at most 170 clk saved on the 486 | retired (code head) |
| X87ROTATE-ADDM | the row's value and 9, 30, 99 give equal bytes and clocks at tip | confirmed (note in `i386.toml`) |
