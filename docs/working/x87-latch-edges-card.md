# x87 phi rotation on an exiting latch (card, owner x87, fix or retire by 2027-01-14)

A loop whose header phis rotate x87 values (`a0 <- a1 <- ... <- a9 <- a0`) and whose latch also exits keeps the
back-edge copies in the latch, as the pin's `PHIElimination` does (`SplitPHIEdges` skips a loop's own back edge).
The rotation then runs on the exit too, and a value only the exit reads joins the header's x87 stack bundle: `fldz`
before the loop, `fstp st(0)` every trip. gcc puts the copies on the back edge (`tree-outofssa`) and lays that
block out as the loop top.

A trial split the back edge in `phielimination.rs` `edges_to_split` where an x87 header phi reads another header
phi. `tests/run/c/x87rotate.c` main, instructions per call, ours before / after / gcc-15 at m32: O1 269 / 239 /
263, O2 270 / 240 / 254, O3 270 / 241 / 236.

No other source changed: the float C programs under `tests/run/c` and `bench`, the BASIC programs, and the C run
programs and bench objects with the x87 test dropped (integer rotations). Splitting every x87 back edge without the
rotation test lost: recfloat -O2 +12%, x87_arguments +6%.

Fix condition: three independent hot sites with a gain, then a `Tti` query for "a copy of this class is a stack
rotation" shared with PHI-SHARE, and a DEVIATE row with its numbers. Otherwise retire this card on 2027-01-14.
