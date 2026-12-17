# m68k trial recompiles: scoping

Trace only (`LLRM_DEBUG=time,trial,builds`, code reading); no change made. Tip `74b1a3d260`, QB `qb-canonical`, m68k-68000.

## Cost
- `qbcompiletime` (instructions:u, ours / gcc-15): O1 6.97, Os 7.68, O2 1.76, O3 1.46 (68020: 7.13, 6.66, 2.09, 1.66).
- `suggest.c` -O1: 41.5 G against 5.0 G at -O2. `lexer.c` -Os: 26.4 G against 1.84 G at -O2 (gcc 0.73 G).
- The time is the backend: `m68k allocate`, `prealloc`, `postalloc`, `expand` run 736x on `suggest.c` -O1 and 378-449x on `lexer.c` -Os, for 4 and 6 lowerings of each function (`m68k fn NAME` count).

## Two layers multiply
1. Module trials (`crates/target/llrm-m68k/src/driver.rs`, `lowered`): the module is compiled again with one decision reversed (`UNROLL-O1-TRIAL`, `UNROLL-OS-TRIAL`, `INLINEHINT-*`, `OS-OUTLINE-*`). Only the functions that differ are lowered again (`trial::differing`), but both sides are lowered each time: `lower(&other, &cut)` and `lower(&base, &cut)`. The base side is the same function with the same options every trial and is not remembered. `lexer.c` -Os runs 4 module trials: `lexr_line` is lowered 6 times.
2. Function rewrite trials (`compile.rs`, `items_with`): `first_build`, then one `items_once` per rewrite the first build touched (`mul`, `address_data_uses`, `class_split`, `tail_dup`, `return_dup`, `global_copies`, `remat`, `compare_destinations`, shared CSE), each a full function backend build, kept if `trial::keeps`. `lexr_line` makes 23 builds per lowering (138 `[builds]` lines over 6). `suggest.c` -O1: 777 verdict lines (621 keeps, 104 prefers_without, 52 faster) against one module trial.
   DEVIATE M68K-ONE-BUILD (owner m68k, exit 2027-01-31) already keeps the first build at -O2/-O3 (the pin builds a function once). -O1 and the size builds still try every rewrite both ways, bounded by `Tuning::trial_builds` (TRIAL-CAP).

The pin lowers a function once (SelectionDAG, then one register allocation).

## Reuse today
- Module trials lower only differing functions: a function whose IR did not change is not lowered again.
- Nothing remembers a lowering. The base side of every module trial, and every function the kept side shares, is recomputed. A function's lowering is a pure function of its IR and `Options`.

## Options
1. **Memo of function lowerings** at the trial layer: key = (function body fingerprint, cpu, `Options`), value = the items. Output is identical by construction; an assert mode recomputes and compares (byte-for-byte), the same way the m64 worker's rotation memo does. Share one mechanism (`llrm_transforms::trial`), not two. Byte-bar risk: none. Gain: the repeated base-side lowerings (about one of two per module trial), measured as memo hit rate before it is claimed.
2. **ONE-BUILD at -O1**: the -O2/-O3 ruling applied to -O1. Changes the output (rewrites no longer tried both ways): O1 bytes and clocks must be ablated over QB 68000/68020 and the corpus; any cell that grows past the known +540 B (68000 O1) is a refusal.
3. **Shared prefix for the rewrite trials**: build instruction selection once and run only allocation and later per rewrite; the rewrites that change selection (`mul`, `compare_destinations`) keep their own build. Larger change; output identical if the split is exact; needs the same assert mode.

Order: 1 (no byte risk, shared with m64), then 2 measured, 3 only if the gap remains.
