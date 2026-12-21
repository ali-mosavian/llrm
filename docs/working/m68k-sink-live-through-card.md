# m68k: the pin's invariant sink raises register pressure (card)

Owner m64, review 2027-01-14. A card is not a waiver: the cell stays on the owed list.

- `sinkUnusedInvariants` (pin, every target) is on for m68k. In one corpus program at -Os it moves a three-instruction chain out of an inner-loop preheader: three live-in operands cross the loop where one result did.
- Saved registers go from 7 to 11 (`movem d2-d6/a2-a5` to `d2-d7/a2-a6` plus a spill); one program, +134 B at -Os, +68 B over all levels (36 cells, 16 larger / 20 smaller).
- `M68K-LICM-LIMIT`'s pressure counts values the loop reads; the operands that cross it unread are invisible to it.
- Decision: B: a general pressure guard in `sinkUnusedInvariants` (all targets with a register limit), only if the A/B finds three or more independent sites worse on clocks or -Os bytes. Clocks (qemu `cycles`, 68000, flag off vs on at stamp 02191f9aa2, A/A 0.000% on all 36 cells): the program +9.3% at -Os (419,820 vs 384,076); a second -Os cell +7.0%; one program +6.9% at O1 and O2 (-70 B at O1, +20 B at O2); one program +0.12..0.17% at O1/O2/Os; the rest within +0.02% or equal. At O1-O3 two programs move more than 0.1%, so B is not yet met by the three-site rule; the cells stay owed.
