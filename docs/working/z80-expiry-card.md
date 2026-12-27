# z80 deviations with no recorded measure (card, owner z80, measure by 2026-12-27)

Five markers name no measured gain. Each exits 2026-12-31 unless its measure below is taken by 2026-12-27 and the marker renewed (three months at most) or retired.

Method for all five: the z80 sweep matrix of `z80-deviation-rows.md` (bytes first, then T-states; Os and O2, `ours` only), the deviation switched off minus on, in one build with a knob per id.

| Id | Where | Measure to take |
|---|---|---|
| LU33 | `lsr_use.rs`, `Tti::lsr_global_address_is_free` | off minus on over the matrix; lz4's match copy (the second `ldir`) is the cell it was added for |
| Z80-ARGPUSH | `dagisel/call.rs`, `expand::push_arguments` | off minus on; the pin's call-frame pass runs before allocation, so compare against its pushes by hand on the variadic cells |
| Z80-IMM-USES | `compile::merge_lone_constant_stores` | off minus on over the matrix |
| Z80-LDIR-LOOP | `ldir.rs` | retired 2026-12-15 (see Results) |
| z80-oz-best-of | `driver.rs` `Request::oz_best_of` | -Oz bytes with and without the best-of; its cost is three compiles (+34 ms median, +6.6 s max over the corpus) |

## Rulings (2026-12-15)
- Z80-ARGPUSH: the deviation is where the push pass runs (after allocation); the pin's pass runs before it and is not here. An off arm switches the pass off, so its number is an upper bound for the deviation (the value of pushes), and the renewal says so.

## Results (2026-12-15, sweep: 149 programs per level, A/A 0 cells; rows in `z80-deviation-rows.md`)
- LU33, Z80-ARGPUSH (upper bound), Z80-IMM-USES (merge and threshold), z80-oz-best-of: renewed to 2027-03-13 with their numbers, re-measure by 2027-01-14.
- Z80-LDIR-LOOP: retired 2026-12-15 (marker, pass and row removed; z80 is bytes-first: off is -6 B on lz4 and -8 B on lz4c at -O2, for +19,193 and +19,185 T). Back 2026-12-25 as a priced form, kept only where it is cheaper, with lz4 -O2 at 272 B for the loops' 283 (row in `z80-deviation-rows.md`).
