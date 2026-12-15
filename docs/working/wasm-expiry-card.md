# wasm-3 deviations with no recorded measure (card, owner wasm-3, measure by 2026-12-27)

Two markers name no dated, numbered measure. Each exits 2026-12-31 unless its measure below is taken by 2026-12-27 and the marker renewed (three months at most) or retired.

| Id | Where | Measure to take |
|---|---|---|
| LSPLIT | `loopsplit.rs`, `Tti::loop_split` (true on m68k) | pass on minus off, -O3, m68k and arm64; `split_loops` (gcc four instructions a trip against six) is the cell it was added for |
| LSPLIT-SIZE | `loopsplit.rs` `split_loop` | cap on minus off; idioms -O3 doubled without it (m68k 1544 -> 3008 B, arm64 10052 -> 19184 B): date that number |
