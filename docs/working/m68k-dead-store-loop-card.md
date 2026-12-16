# DEAD-STORE-LOOP: a store loop overwritten by a later memset (owner m68k, decision by 2027-01-14)

Cell: `zeroed_compound_literal` 68020 -O2, 1.685x gcc in clocks (1.515 at -O3, 1.293 at -O1). The pin's -O2 IR keeps a 60-trip store loop that a later `memset` of the same bytes overwrites, then a 60-trip loop summing the zeros. gcc deletes the store loop and folds the sum to `report(7)`.

Cause, measured 2026-12-16 on the pin's own `opt`: no pass deletes it. LoopDeletion needs a loop without side effects; DSE (`isOverwrite`) needs a constant offset from a common base and the loop stores at `cells + 4*i`; LoopIdiom cannot form a call for a value that varies. A second O2 run changes nothing. Ours reaches the same IR (DSE is in the O2 pipeline), so this is the pin's gap, not a missed mirror.

Survey, 2026-12-16 (old-tip dist, pin -O2 IR, a scanner that pairs a loop store with a later memset/memcpy on the same root and requires the store block to reach the cover but not the reverse): `tests/run/c` + `bench/jpeg_fixed`: 1 site (this cell). QuickrBasic (126 modules): 3 hits, none a store loop overwritten before any read (`usng_real` copies first and edits after; `diag_at` and `voices` read the buffer between). One independent site, under the bar of three.

Decision: card only, no code. Re-measure by 2027-01-14: rerun the survey (the pin's -O2 IR of each unit; a loop store, then a memset or memcpy of the same root, no read between) over the corpus and QuickrBasic; three independent sites open a trial head ('dead store over memset by range': general, O(loop), a DEVIATE marker with the measured win, a fail-first test, identity elsewhere). Fewer: the row stays an open loss against gcc.
