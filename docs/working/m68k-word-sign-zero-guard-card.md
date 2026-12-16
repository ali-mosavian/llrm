# SIGN-ZERO-GUARD: a 13-clock loss in a program 18% smaller than gcc's (owner m68k, re-measure by 2027-01-14)

Cells: `word_sign_zero_guard` 68020 -O2 and -O3, 1.0005x gcc in clocks (26,222 against 26,209) at 366 B against 448. At -Os the program is 314 B against 422.

First differing decisions, read from the assembly and not yet priced: (1) the join block after a call on both arms of a branch (`move.l taken, %d0; rts`) stays shared and each arm pays a `bra`, where gcc copies the two instructions into both arms; (2) a call is `jsr (f,%pc)` where gcc's is `bsr.l f`; (3) a `short < 1` bool is `sle; moveq #1; and.l` where gcc's is `sle; extb.l; neg.l`.

To do by 2027-01-14: price each of the three on this program (`tools/m68k_clk.py`, 68020 -O2) and keep only the ones worth their bytes. Exit by 2027-03-13: the cell at or under 1.000x without growing the bytes past gcc's, or the row stays an open loss with the price recorded.

Measure: `tools/m68k_clk.py` at 68020 -O2 on `tests/run/c/word_sign_zero_guard.c`, ours against gcc.
