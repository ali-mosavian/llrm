# 6502 deviations with no recorded measure (card, owner 6502)

Eight markers name no measured gain. Each exits 2026-12-31 unless its measure below is taken by 2026-12-27 and the marker renewed (three months at most) or retired.

Method for all eight: `tests/run/c` at Os, O1 and O2, code bytes first and then clocks (sim65), the deviation switched off minus on, in one build with a knob per id; the corpus A/B form of the `6502-*-ab` notes in this directory.

| Id | Where | Measure to take |
|---|---|---|
| 6502-ALLOCA-ALIGN | `driver.rs` | off minus on over the programs that call `alloca` with an alignment |
| 6502-DL-S | `machines/datalayout.toml` | the datalayout string against the pin's default: bytes and clocks of the whole corpus |
| 6502-SHIFT-CHAIN | `peephole.rs` | off minus on over the programs with a constant shift chain |
| 6502-SHL-PIECES | `dagisel/combine.rs` | off minus on over the programs with a wide shift |
| MCP1, MCP2, MCP3, MCP4 | `copyprop.rs` | each rule off minus on over the corpus; the pin asks the register allocator for these copies |

## Rulings (2026-12-15)
- 6502-DL-S: renewed on the marker's figure (2026-11-09: 176 programs at -O2 and -Os with and without `S8`, 128 compiled with identical bytes, 48 refused identically); re-measure by 2027-01-14.
- MCP2, MCP3: correctness constraints with no off arm, exit 2027-03-13. The pin's copies are flag-free, and its registers cannot be aliased by a store, so both stay deviations; the call clobber, block starts and jumps in MCP3 are the pin's own rules and are no longer claimed.
- Measured 2026-12-15 (6502 sim65, `tests/run/c`, 162 programs per level, one build with a knob per id, A/A 0 of 162 cells at Os, O1 and O2; off minus on, bytes / clocks):

| Id | Os | O1 | O2 |
|---|---|---|---|
| 6502-ALLOCA-ALIGN | +2,835 B / -49 K | +1,296 B / -622 K | +803 B / +1.45 M |
| 6502-SHIFT-CHAIN | +92 B / +10 K | +279 B / +18 K | +322 B / +1.46 M |
| 6502-SHL-PIECES | 0 cells | 0 cells | 0 cells |
| MCP1 | +108 B / +257 K | +116 B / +330 K | +200 B / -621 K |
| MCP4 | +24 B / +5 K | +7 B / +0.9 K | -1 B / +0.7 K |

- All five renewed to exit 2027-03-13, re-measure by 2027-01-14. 6502-SHL-PIECES has no corpus shape; the knob reaches the compiler on four hand shapes (86 asm lines on, 89 off). Its first hand case (`(unsigned short)x << 7`) was identical on and off, so the all-zero column is the corpus, not a dead knob.
