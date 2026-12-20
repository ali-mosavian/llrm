# SELECT-GROUP: two selects of one float compare in two blocks

- Owner: x87. Opened 2026-12-20. Review 2027-01-14, exit 2027-03-13.
- Shape: `c = fcmp a, b` feeds a select in one block and another select in a block it dominates. InstCombine sinks the second select, and CodeGenPrepare copies the compare into its block. Without `cmov` (i486, m16), each select then becomes its own x87 compare and branch diamond.
- Mechanism tried (not landed): an IR pass before CodeGenPrepare moves the later select beside the earlier one, so one branch makes both. It is priced in bytes only (`float_flags` = x87 compare + `sahf`), so it acts at -Os on x86 m16 and m32. Priced in clocks, m32 -O1..-O3 ran more instructions.
- Measured on the repo, -Os: no repo program changes (tests/run/c, bench C, QB), except a test program written for it: 631 -> 615 B at m16, 635 -> 625 B at m32. A few modules outside the repo shrink.
- Revive rule: at least three independent repo programs that shrink.
