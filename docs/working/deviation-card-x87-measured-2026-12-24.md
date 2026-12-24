# Decision card: measured deviations, 2026-12-24

CSE6 is converted, SXS1 is converted for every port but wasm, and 42 stay to 2027-03-24. Pin d1106deb71cc.

How: a scratch compiler on the tree of #11975 turned each rule off by name. It is not in any head. A made-up name changed nothing. Sizes: 319 C programs (`tests/run/c`, `bench`) and the 126 host BASIC modules, O1 to O3 and Os; x86 ELF sizes at O1 to O3 include alignment. Clocks: the vsgcc harness at m32, `tools/bench` at m16, `tools/6502/ratchet_cells.py` at the 6502. Instructions: `perf` on x86-64 and m32.

## Converted

| Rule | With the pin's form | Decision |
|---|---|---|
| CSE6 | Clocks and instructions equal or lower; modules m32 +48 B at O3, m64 -35 B at Os; no other port changes | The pin's form. |
| SXS1 | 6502 `select_of_constants` -507 to -579 B; z80, m68k, x86 no size change; wasm +83 B over 10 programs | The pin's form, except on wasm. |

## Kept: the pin's form costs clocks or bytes

The figures of a rule with a row are on its row.

| Rule | With the pin's form |
|---|---|
| CB1, CONSTRAINED-CONVERT, CSE7, CSR4, IPRA-OS-TRIAL, LASTCALL-COLD, MEM-OS, ML2, R-BUF1, SELOPT-X87, SINK-X87, SLOTS-LOOPWIDTH, SQ1, TL3, TM-LOOPS, TS1, X1, Z80-TRE-PRICE, 6502-MUL-IMAGE, 6502-RT-VARIANT-OS | See the rows. |
| CCMP-OS | arm64 Os +12 B over 2 programs. |
| CFO-BYTES | m32 Os: +528 B over 91 C programs, +323 B over 60 modules; stackover -O1 +4.6% instructions. |
| FC-AFTER-COALESCE | m32: modules Os +161 B, div8_os -O2 +6.6% instructions. m16 Os: -256 B over 244 linked programs, 5 larger (scroll.bas +16 B). m16 takes the pin's order once none of the five grows. |
| FC-AFTER-SCHEDULER | m64: three recursion programs +0.9% instructions at O2 and O3; modules Os -90 B, best -91 B, worst +35 B. |
| FC-LIVE-AFTER | frames Os: +2.5% clocks at m16, +1.5% at m32. |
| MC1 | m64 O3 +246 B over 13 C programs, m32 O1 +38 B over 6; m32 +269 instructions over 6 programs. |
| MEMCPY-EXACT-TAIL | Modules Os: m32 +38 B, m64 +31 B. |
| MO1 | Os: m32 +660 B over 81 modules, m64 +159 B over 32. |
| R-SSC1 | z80 +711 B Os, +813 B O2. |
| SD213-OS | Os: wrapv_overflow_check +3 B at m16, +1 B at m32; 4 B over 2 modules at m32 and at m64. |
| SD448 | One instruction more in one module, O1 to O3, m32 and m64. |
| TA-9 | m32: x_ld_horner +2.7% to +4.8% clocks, x_ldmath +0.5%. |
| TL4 | m32 Os: exec.c +1,384 B, computed_goto.c +87 B. |
| UP2-X87 | m32 O1 to O3: nbody +6.1% to +6.3% clocks, fpbench +0.7% to +0.8%, +560 to +571 B. |
| X87-SHARE | m32 jpeg_single +4.8% to +5.7% clocks at O1 to O3. |
| 3b-1 | z80: mandel does not assemble, word_compares stops the compiler, the rest is +628 to +710 B. |

## Kept: the pin has no form to switch to

| Rule | Checked |
|---|---|
| 2b | Still reached: one program (`switch_header_marker_loop`, z80 -O1) brings blocks no path reaches to the allocator. |
| T2 | Still reached: one module has a block with more than 150 predecessors, at m32 and m64. |
| C1 | m32, 256 C programs, `lea` count, ours against the pin's clang: 1,363 against 1,428 at Os, 2,718 against 2,369 at O2. |
| LV3, LV4 | Seven passes still stand between PHIElimination and TwoAddress. Cost on the LV3 row. |
| TD-M64 | No port but x86 runs the phase, so its flag does nothing there. |
