# Decision card: the 6502 deviations that lapse 2027-01-08, measured 2026-12-24

**TL;DR:** 38 markers carry a fresh off-versus-on number on 168 programs. Each is renewed to 2027-03-13 unless it is listed under *The pin wins*. A-X-ARGS and CALL-ARGS-SKIP have no switch and are decided below.

Instrument: one release build of tip 657263c9c5 with a local patch, not in the tree, that makes the site of each marker take the pin's form when the environment variable `LLRM_DEVIATE_OFF` names its id (the markers that already have a kill switch use it: `LLRM_6502_NO_ROUND2`, `_NO_SAVE_TRIAL`, `_NO_STEP_TRIAL`, `_NO_MUL_CALL`, `_TAILMERGE=0`, `_WIDEN_RETURNS=0`). Then `tools/6502/ours_cr.py` on the 6502, pad 0, `tests/run/c`, 168 programs, levels O1 O2 O3 Os, once with no switch and once per id. A cell is the sum over the programs that move, *switch off minus on* (positive: ours is smaller or faster), then the number of programs that move. Judged as the rulings say: bytes at O1 and Os, clocks + 3 per byte at O2 and O3.

Doubting the switches: the run without a switch was repeated after the last patch edit and is byte-identical at O1 and Os. Each switch moved bytes on at least one program, with two cases worth keeping. `6502-RET-TAIL` moved nothing at first: the return-tail copy is made at two call sites (`peephole::run_with` and `run_pair`), and a switch at one left the other copying. `6502-NEG-SHIFT` moves no corpus program (its row says so) and differs on a small IR of the shape its test uses.

| Marker | Off by | O1 | O2 | O3 | Os |
|---|---|---|---|---|---|
| 6502-ASSERT | `LLRM_DEVIATE_OFF=6502-ASSERT` | +18 B, +26,202 clk (2) | +18 B, +26,687 clk (2) | +18 B, +26,687 clk (2) | +15 B, +26,684 clk (2) |
| 6502-CONSTCOPY-IMM | `LLRM_DEVIATE_OFF=6502-CONSTCOPY-IMM` | +50 B, +74 clk (1) | +50 B, +74 clk (1) | +50 B, +74 clk (1) | +51 B, +76 clk (1) |
| 6502-COPY-PAIRS | `LLRM_DEVIATE_OFF=6502-COPY-PAIRS` | +1 B, +128 clk (1) | +1 B, +128 clk (1) | +1 B, +128 clk (1) | +1 B, +128 clk (1) |
| 6502-DEAD-WRITE | `LLRM_DEVIATE_OFF=6502-DEAD-WRITE` | +2,796 B, +513,020 clk (134) | +2,798 B, +2,771,873 clk (131) | +2,837 B, +2,771,554 clk (130) | +2,022 B, +3,305,183 clk (135) |
| 6502-DIV-16 | `LLRM_DEVIATE_OFF=6502-DIV-16` | +290 B, -4,610 clk (2) | +258 B, +3,300 clk (2) | +258 B, +3,300 clk (2) | 0 |
| 6502-DIVREM-PAIR | `LLRM_DEVIATE_OFF=6502-DIVREM-PAIR` | +1,026 B, +29,149,788 clk (3) | +1,371 B, +32,117,135 clk (3) | +1,371 B, +32,117,135 clk (3) | +1,466 B, -226,578,898 clk (3) |
| 6502-IPRA-RT | `LLRM_DEVIATE_OFF=6502-IPRA-RT` | +9,818 B, -1,523,185 clk (49) | -1,839 B, +2,473,994 clk (41) | -1,847 B, +2,473,738 clk (40) | +6,867 B, +11,317,691 clk (51) |
| 6502-LONG-STEP-TRIAL | `LLRM_6502_NO_STEP_TRIAL=1` | +1,910 B, -4,004,562 clk (15) | 0 | 0 | +2,107 B, -1,760,537 clk (14) |
| 6502-MEM-LIMITS | `LLRM_DEVIATE_OFF=6502-MEM-LIMITS` | +2,299 B, +393,575 clk (3) | +2,499 B, +411,384 clk (3) | +2,499 B, +411,384 clk (3) | 0 |
| 6502-MUL-CALL-TRIAL | `LLRM_6502_NO_MUL_CALL=1` | +1,235 B, -9,467 clk (6) | 0 | 0 | 0 |
| 6502-NEG-SHIFT | `LLRM_DEVIATE_OFF=6502-NEG-SHIFT` | 0 | 0 | 0 | 0 |
| 6502-OUTLINE-COUNTED-TRIPS | `LLRM_DEVIATE_OFF=6502-OUTLINE-COUNTED-TRIPS` | 0 | +332 B, +78,540 clk (8) | +332 B, +78,540 clk (8) | 0 |
| 6502-PAIR-SHIFT | `LLRM_DEVIATE_OFF=6502-PAIR-SHIFT` | +39 B, +166 clk (1) | +37 B, +162 clk (1) | +37 B, +162 clk (1) | +29 B, +702 clk (1) |
| 6502-RET-TAIL | `LLRM_DEVIATE_OFF=6502-RET-TAIL` | +6 B, +269 clk (3) | +6 B, -314 clk (3) | +6 B, -314 clk (3) | +7 B, +478 clk (3) |
| 6502-SAVE-DROP-TRIAL | `LLRM_6502_NO_SAVE_TRIAL=1` | +161 B, -987,633 clk (14) | +21 B, +21,727 clk (7) | +21 B, +21,727 clk (7) | +186 B, -325,037 clk (13) |
| 6502-SC1 | `LLRM_DEVIATE_OFF=6502-SC1` | +4,152 B, +167,613 clk (12) | +3,163 B, +170,300 clk (12) | +3,163 B, +170,300 clk (12) | +4,152 B, +170,442 clk (12) |
| 6502-SHIFTPAIR-MASK | `LLRM_DEVIATE_OFF=6502-SHIFTPAIR-MASK` | +10 B, +69 clk (2) | +0 B, +52 clk (2) | -16 B, -20 clk (3) | -23 B, -3,349 clk (2) |
| 6502-SZ1 | `LLRM_6502_NO_ROUND2=1` | +832 B, +48,817 clk (9) | +6,696 B, +160,566 clk (11) | +6,130 B, +158,244 clk (10) | +928 B, +99,874 clk (5) |
| 6502-TAIL-MERGE | `LLRM_6502_TAILMERGE=0` | +136 B, +21,335 clk (40) | +113 B, +1,395 clk (35) | +118 B, +1,299 clk (35) | +8 B, -267,765 clk (39) |
| 6502-UNROLL-O1 | `LLRM_DEVIATE_OFF=6502-UNROLL-O1` | +1,107 B, -9,275 clk (6) | 0 | 0 | 0 |
| 6502-WIDEN-IMAGE | `LLRM_DEVIATE_OFF=6502-WIDEN-IMAGE` | 0 | 0 | 0 | -29 B, +1,251,928 clk (6) |
| GEP-BYTE-INDEX | `LLRM_DEVIATE_OFF=GEP-BYTE-INDEX` | 0 | 0 | 0 | +30 B, +98 clk (1) |
| ICMPDIV-1 | `LLRM_DEVIATE_OFF=ICMPDIV-1` | -7 B, -292 clk (1) | -7 B, +355 clk (1) | -7 B, +355 clk (1) | -4 B, +3,822 clk (1) |
| INL-O1-TRIAL-6502 | `LLRM_DEVIATE_OFF=INL-O1-TRIAL-6502` | +964 B, +69,907 clk (10) | 0 | 0 | 0 |
| INLINE-UNROLL-TRIAL | `LLRM_DEVIATE_OFF=INLINE-UNROLL-TRIAL` | 0 | +639 B, +73,333 clk (1) | +639 B, +73,333 clk (1) | +654 B, +84,716 clk (1) |
| LSR-N | `LLRM_DEVIATE_OFF=LSR-N` | +3,534 B, +38,240,932 clk (37) | +4,342 B, +40,139,350 clk (33) | +4,342 B, +40,139,350 clk (33) | +2,186 B, +49,868,406 clk (34) |
| MEMLIB-RETURNED | `LLRM_DEVIATE_OFF=MEMLIB-RETURNED` | +1,602 B, -8,944 clk (2) | +1,667 B, +135,599 clk (3) | +1,667 B, +135,599 clk (3) | +2,089 B, +58,572 clk (4) |
| OS-INLINE-TRIAL-6502 | `LLRM_DEVIATE_OFF=OS-INLINE-TRIAL-6502` | +106 B, +6,070 clk (3) | +1,083 B, +146,255 clk (8) | +740 B, +144,494 clk (7) | +776 B, +80,139 clk (4) |
| REASSOC | `LLRM_DEVIATE_OFF=REASSOC` | +68 B, -1,489,319 clk (5) | +44 B, +111,431 clk (3) | +44 B, +111,431 clk (3) | +63 B, -235,660 clk (5) |
| SD257 | `LLRM_DEVIATE_OFF=SD257` | +3 B, +11,152 clk (5) | +154 B, +8,119 clk (4) | +154 B, +8,119 clk (4) | +61 B, +1,344 clk (4) |
| SD258 | `LLRM_DEVIATE_OFF=SD258` | +5 B, +511 clk (1) | +5 B, +511 clk (1) | +5 B, +511 clk (1) | +5 B, +511 clk (1) |
| SINK-COMPARE | `LLRM_DEVIATE_OFF=SINK-COMPARE` | +24 B, -352,511 clk (17) | -2 B, -11,893 clk (15) | -2 B, -11,893 clk (15) | +23 B, +29,919 clk (17) |
| SPILL-COPY-FOLD | `LLRM_DEVIATE_OFF=SPILL-COPY-FOLD` | +254 B, +28,736 clk (21) | +193 B, +120,795 clk (22) | +193 B, +120,795 clk (22) | +155 B, +13,891 clk (20) |
| UNROLL-PRICED-OS | `LLRM_DEVIATE_OFF=UNROLL-PRICED-OS` | 0 | 0 | 0 | +33 B, +343 clk (1) |
| UNROLL-TRIAL | `LLRM_DEVIATE_OFF=UNROLL-TRIAL` | +18,007 B, +13,175,176 clk (27) | +10,091 B, +10,830,699 clk (35) | +6,036 B, +4,149,840 clk (33) | +20,376 B, +14,953,515 clk (26) |
| UNROLL-TRIAL-NEST-OS | `LLRM_DEVIATE_OFF=UNROLL-TRIAL-NEST-OS` | 0 | 0 | 0 | +3,037 B, +1,005,927 clk (1) |
| WIDEN-RETURNS | `LLRM_6502_WIDEN_RETURNS=0` | +513 B, -7,817 clk (7) | -811 B, -2,620 clk (7) | -1,056 B, +14,978 clk (8) | +121 B, +1,006 clk (6) |
| WRITEONLY-LATE | `LLRM_DEVIATE_OFF=WRITEONLY-LATE` | 0 | +506 B, +1,548 clk (1) | +506 B, +1,548 clk (1) | +505 B, +1,648 clk (1) |

## The pin wins at some level

Each is renewed with the loss stated; none is retired (the byte ratchet would refuse the cell that grows). Cells are switch off minus on over the corpus, then the judged value (bytes at O1 and Os; clocks + 3 per byte at O2 and O3; negative: the pin wins).

| Marker | O1 | O2 | O3 | Os | Owner, exit, fix |
|---|---|---|---|---|---|
| 6502-WIDEN-IMAGE | 0 | 0 | 0 | -29 B, +1,251,928 clk: -29 (`fixed_point_lanes` -102 B, `overflow_builtins` +33 B) | 6502, 2027-03-13: widen a product only where the module's bytes fall |
| ICMPDIV-1 | -7 B: -7 | -7 B, +355 clk: +334 | the same: +334 | -4 B, +3,822 clk: -4 (`idioms`) | 6502, 2027-03-13: the fold level-restricted, ours at O2 and O3, the pin's at the size levels |
| 6502-SHIFTPAIR-MASK | +10 B: +10 | +0 B, +52 clk: +52 | -16 B, -20 clk: -68 | -23 B, -3,349 clk: -23 (`signbit_idioms`) | 6502, 2027-03-13: the mask fold level-restricted, ours at O1 and O2, the pin's at O3 and Os |
| WIDEN-RETURNS | +513 B, -7,817 clk: +513 | -811 B, -2,620 clk: -5,053 (`signbit_idioms` -948 B) | -1,056 B, +14,978 clk: +11,810 | +121 B, +1,006 clk: +121 | 6502, 2027-03-13: the widening level-restricted, the pin's at O2 |
| 6502-RET-TAIL | +6 B: +6 | +6 B, -314 clk: -296 | the same: -296 | +7 B, +478 clk: +7 | 6502, 2027-03-13: the pin's at O2 and O3 (the loss is 0.0003% of the clocks) |
| SINK-COMPARE | +24 B: +24 | -2 B, -11,893 clk: -11,899 | the same | +23 B, +29,919 clk: +23 | 6502, 2027-03-13: the pin's at O2 and O3 |

## Without a switch

- `A-X-ARGS`: the argument placement is the ABI that `mos_rt.s` and compiler-rt read, as llvm-mos's `CC_MOS`: the pin has no 6502 target, so there is nothing to switch to. Stays.
- `CALL-ARGS-SKIP`: the 6502 table reads `exact_call_arguments = false` (grep `crates/target/llrm-6502/src/tti.rs`); the exit is a refit of that table with the flag on, not a switch. Stays.

Fail-first: `tools/deviate.py --today 2027-01-08` lists 41 of these markers as expired on the tip and none with this change.
