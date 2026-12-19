# QB: what the fixed norecurse fact moved (card, 2026-12-19)

- Owner: m16-hotloops. Review 2027-01-14.
- Since #10248 (2026-11-17) the fact that `__main` does not recurse went to the module's first SUB or FUNCTION: function and callable ids are numbered apart. A recursive one miscompiled (a SHARED variable localized into it). Fixed by stating the fact by function id.
- These are test-corpus cells, not judged QB or bench cells: the bench's 336 bq16 and bas cells build the same objects before and after.
- Larger at -Os, from callable 1 losing a fact the pin cannot state that early: m16 ivproc +11 B, sum_three +9 B; m32 sum_three +21 B (a spill to `[bp-2]` in SUMTHREE).
- Larger at O2 and O3 on m64, from `__main` now carrying its fact: GlobalOpt localizes main's variables and its loops vectorize, as the pin does. fillw_counts O2 +4,129 B, pattern_fill O3 +6,475 B. Speed levels, pin-faithful.
