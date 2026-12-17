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
- `compile.rs` keeps each function's stages (`Prefixes`: emitted, early, late, first build) for its own rewrite trials.
- m68k is the one backend that does not use `crates/codegen/llrm-codegen/src/backend/reuse.rs` (`Memo::lowered`, keyed on the function's printed IR, the headers of the functions it names, the module surroundings and the build's settings, with `LLRM_MEMO_VERIFY=1` as the assert mode and `LLRM_NO_REUSE=1` as the oracle). x86 (`assemble::memoized`), arm64 and the 6502 use it for their -Os trial builds. The base side of every m68k module trial, and every function the kept side shares, is recomputed.

## Options
1. **Put the module trials' `lower` on `backend::reuse::Memo`** (the layer below the m64 worker's mid-end StepMemo; one type per layer, no m68k copy). Output identical by construction; `LLRM_MEMO_VERIFY=1` over QB 68000/68020 at -O1/-Os must show 0 mismatches. Byte-bar risk: none. Gain: the repeated base-side lowerings, measured (hits, builds) before it is claimed. Fail-first test: a fixture module with two trials asserts the lowering count equals the distinct inputs.
2. **ONE-BUILD at -O1**: the -O2/-O3 ruling applied to -O1. Changes the output (rewrites no longer tried both ways): O1 bytes and clocks ablated over QB 68000/68020 and the corpus; the M68K-ONE-BUILD marker renewed with the numbers.
3. **Rewrite trials from one shared state at -Os**: `Prefixes` already shares the stages before the options each rewrite reads (`before_allocation`, `before_late_stage`); what remains per rewrite is allocation and later. Measure what the rewrites change (Os bytes identical on QB and the corpus, or each difference explained per function) before cutting more.

Oversight order: 2 (O1), then 3 (Os); 1 is the shared reuse the m64 worker's card names.
