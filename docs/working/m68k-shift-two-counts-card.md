# SHIFT-TWO-COUNTS: why a masked-count shift pair costs 11% more than gcc at 68020 -O2 (owner m68k, re-measure by 2027-01-14)

Cells: `shift_two_counts` 68020 -O2 1.106x and -O3 1.092x gcc in clocks (250 B / 98,571 clk against 206 B / 89,093); 68000 -O2 and -O3 1.01x.

The pin's IR is ours: `0xFF << (7 - (x & 7)) & 0xFF` becomes `lshr exact 32640, (x & 7)` then `and 255`. Ours is the pin's llc instruction for instruction in `masks` (two spill moves where the pin has a `movem`), so no deviation from the pin is open here: the loss is against gcc only.

First differing decision, read from the assembly and not yet tried: gcc keeps `0xFF` in one register (`moveq #0` + `not.b`) and shifts it with `lsl`/`asr`; ours builds `move.l #32640` (a long immediate) and ends each count with `and.l #255`.

To do by 2027-01-14: price the two shapes with `tools/m68k_clk.py` (68020 -O2), and decide between a constant-pool register for a constant used by two shifts and `and.b`/`move.b` for the byte mask. Exit by 2027-03-13: a fix with the cell at or under 1.00x, or the row stays an open loss with the price recorded.

Measure: `tools/m68k_clk.py` at 68020 -O2 on `tests/run/c/shift_two_counts.c`, ours against gcc.
