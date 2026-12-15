# 6502 deviations with no recorded measure (card, owner 6502, measure by 2026-12-27)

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
- Still to measure by 2026-12-27: 6502-ALLOCA-ALIGN, 6502-SHIFT-CHAIN, 6502-SHL-PIECES, MCP1, MCP4.
