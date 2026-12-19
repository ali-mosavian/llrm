# A64-DBLFN-O3: a QB bench program at -O3 against gcc

**TL;DR:** arm64 -O3, a QB bench program runs +11.8 M instructions (+0.31%) over gcc. gcc inlines one function that ours and the pin keep as a call; no pin rule is missing for it.

## Numbers

Guest instructions under qemu, a QB bench program, -O3: ours 3,848,865,076; gcc 3,837,064,938; clang 3,878,870,974. A/A 0.

## Trace

A 2,000-iteration run, one instruction per translation block, counted per function against the gcc build: the program functions differ by +23.5 instructions an iteration, and 23.5 x 500,000 iterations is the +11.8 M above.

- Ours: caller 2 48, the switch function 46, `__letf2` 26 an iteration (the software fp128 compare in a range-reduction function).
- gcc: caller 2 68; no symbol for the switch function.

## Cause

The switch function is a switch over seven `long double` functions, called from caller 1 and caller 2 with a constant `dbl`. gcc inlines it into both; the compare against a widened double then narrows. Ours prices the call 300 (caller 2) and 315 (caller 1) against the threshold 250 and keeps it; the pinned `opt -O3` on the same IR refuses it too (380, 400). The inline cost of an fp128 operation was 25 short of the pin's (an fp128 operation is a libcall there); that is a separate fix and does not flip this decision.

## Status

Open loss row `A64-DBLFN-O3`. No pin rule closes it; re-measure by 2027-01-14.

## Lever

Design due 2026-12-27: say why gcc inlines the switch function and whether a general rule closes it.

- The pin's `CallAnalyzer::visitSwitchInst` (`InlineCost.cpp:2657`) makes a switch free only when its selector simplifies to a constant (`:2660`). Branches on a constant argument are likewise free, so the constant `dbl` flag already removes one arm's branch.
- Here the switch selector is not constant at either call site (only the `i1` `dbl` flag is), so no switch folds. The flag is worth 15: cost 315 with `dbl` false, 300 with it true, against a threshold of 250.
- A constant-argument bonus or cloning would have to find 50 more points at the `dbl` site. The flag cannot obviously supply them: the body holds eight calls with `fp128` arguments; the split of the 300 between those and the rest is not measured.
- Why gcc inlines (`-fopt-info-inline-all`, `-fdump-ipa-inline-details`, gcc 15 -O3, the bench's flags): its estimator sizes the switch function for the known constant flag (size 60 with the flag known, 108 without; "op2 != 0"), then inlines both sites ("big_speedup", growth 84 then -19, unit growth within budget). The constant argument is the deciding input.
- Our cost split at the caller 2 site (`LLRM_EXP_INLINETRACE`, per-instruction sums; they total 350 against the verdict's 300; the 50 is the call-site credit `analyze` subtracts, 4 arguments x 5, the call 5, `CALL_PENALTY` 25; the dead `dbl` arm is not in the trace at all: 98 instructions at the true site against 105 at the false site, 15 points): `memset` x12 60, the switch 55, `fcmps` fp128 x8 40, `ldexpl` 40, `log2l` 35, branches 25, the rest under 15 each. The fp128 compare is 40 of it, not the cause alone.
- The pin's own costs are higher (380/400), so a pin-equal rule does not close it. The open design question is a known-constant-argument size estimate (gcc's) against the pin's per-instruction simplification.
