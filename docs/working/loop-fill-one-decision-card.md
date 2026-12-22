# LOOP-FILL-ONE-DECISION: two passes decide whether a loop becomes a fill

- Owner: x86-m16. Opened 2026-12-21; review 2027-01-14.
- Today: `loopidiom@737` (the `LoopIdiomRecognize` port) prices a fill with `fills_pay`. `loopidioms@737` runs right after it, takes the loops it left, and prices them with its own `_pays`. A loop the first refuses the second may still fill, so a rule changed in one place does not hold.
- Seen in: `tests/fill_loop_at_os.rs`, x86_16-wat -Os. With the size rule of `fills_pay` forced to refuse, the loop of two stores still became `rep stosb`, from `loopidioms`. Under `"no-builtins"` (x86_16-dos) that pass does not run and the loop stayed.
- Fix: finish steps L2 and L6 of the [port plan](../architecture/loopidiom-port.md): the loop half of `loopidioms` goes and `fills_pay` is the one decision. A rule shared by both passes would be work on code that is to be deleted.
- First step: per target, the loops only `loopidioms` fills, in bytes at -Os and clocks at speed. Tiled fills (D2 of the plan) are the known group.
- With it: `fills_pay` at -Os compares bytes and lets clocks break a tie, so the amount of `size_milliclocks_per_byte` does not matter there. Only whether it is above 0 does: it turns the check on. That becomes a yes/no the target states. The divide expansion still uses the rate.
- Tests: the two fill tests stay; the PR adds one where `fills_pay` refuses and the loop is still a loop in the output.
