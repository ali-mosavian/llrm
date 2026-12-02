# arm64 Os: ctrl_stmt and sugg_find are inlining artifacts (2026-12-02)

TL;DR: the two largest "ours bigger" functions of the pin-mid-end class table (ctrl_stmt +3760 B, sugg_find +3560 B) are single-caller callees that we inline and the pin keeps out of line. Per unit and per group ours is smaller. The cause is the deviation LASTCALL-COLD, not a pin rule.

## Instrument
- QB qb-canonical, arm64 -Os, ours against the pin's `opt default<O2>`+optsize then `llc`; triple `aarch64-unknown-linux-gnu`, datalayout `e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32`, `optsize` on every function, `target-cpu=generic +fp-armv8,+neon,+outline-atomics,+v8a`; pin d1106deb71cc.
- The table compares per function. Where one side inlines a callee, its bytes move into the caller and read as growth there; judge by the unit or the caller plus callees.

## ctrl_stmt (core/comp/control.c)
- Ours inlines 21 one-call handlers (dimpublic ... declare); the pin keeps them as calls.
- `objdump -t`: pin ctrl_stmt 656 B + handlers 5212 B = 5868 B; ours ctrl_stmt 4416 B. Group -1452 B; unit control.o 10552 B ours, 12132 B pin (-1580 B).

## sugg_find (core/comp/suggest.c)
- Ours inlines sugg_follow, sugg_keys, sugg_program, sugg_vars, sugg_types (one caller each). Pin: sugg_find 3748 B + 5464 B for the five; ours 7308 B. Six functions: -1904 B.
- The pin's only vector code in it is a 4-lane compare (~24 B); the VEC tag on the row is spurious.

## Cause
- Every callee sits in a cold switch case. The pin's `isColdCallSite` gives threshold 45 and no `LastCallToStatic` bonus (InlineCost.cpp, `updateThreshold`): "not inlined, cost=75..2465, threshold=45".
- Ours keeps the bonus: DEVIATE LASTCALL-COLD (`inline_last_call_in_cold_site`, arm64 `tti.rs`), row LASTCALL-COLD in above-main-rows.md. This is a deviation, not the pin's rule.
- Off, arm64 Os QB is +1,693 B (8 objects, all larger; control +869, suggest +348). The row carries the figure; its exit stays with its owner.
