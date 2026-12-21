# m68k: the pin's invariant sink raises register pressure (card)

Owner m64, review 2027-01-14. A card is not a waiver: the cell stays on the owed list.

- `sinkUnusedInvariants` (pin, every target) is on for m68k. In one corpus program at -Os it moves a three-instruction chain out of an inner-loop preheader: three live-in operands cross the loop where one result did.
- Saved registers go from 7 to 11 (`movem d2-d6/a2-a5` to `d2-d7/a2-a6` plus a spill); one program, +134 B at -Os, +68 B over all levels (36 cells, 16 larger / 20 smaller).
- `M68K-LICM-LIMIT`'s pressure counts values the loop reads; the operands that cross it unread are invisible to it.
- Decision: B (a per-target opt-out) only if the A/B finds three or more independent sites worse on clocks or -Os bytes. Clocks for the program, flag on vs off with A/A, are owed with the release A/B.
