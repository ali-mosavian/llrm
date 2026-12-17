# -Os trial builds: compile-cost scoping (x86 m32/m64)

TL;DR: at -Os the module is built up to ~16 times (m32 `suggest.c`: 16 mir walks, 22 assembles, 8.9 s vs 0.4 s at -O2);
QB -Os compile is 10.4x (m64) / 20.0x (m32) of the best of gcc/clang. A fix must keep the -Os byte bar.

## What exists (`crates/codegen/llrm-codegen/src/driver/trial.rs`, `trialrun.rs`)
- `Dimension::of`: up to 12 trials, each reverses one decision and keeps it if the finished object prices better:
  unrotate, keep-switch, keep-copy-loop, keep-latch, keep-hinted-calls, keep-loop-calls, unroll-os, rotate-more
  (rotation-hot), skip-lsr, free-csr, outline-calls, outline-hot-calls. Plus leaf-fold / ipra / combiner-os.
- `trialrun::run`: each trial built alone against the base; the ones that pay are stacked (each later one built on the code
  so far); a trial that paid nothing alone is built once more on that code. Worst case ~2 builds per dimension.
- Cap: `Tti::trial_builds(size, largest_function_insts, full)`: all builds up to a per-target instruction cap, then decays
  with the largest function (`trial_insts_max_at_size`, `trial_decay_milli`). The cap reads the largest function only.
- Each mid-end trial re-runs the WHOLE module (every function), even when the trial differs in 1-17 functions
  (`trial: N of the functions differ`), because `optimized_program(module)` is rebuilt whole.
- Backend-only trials (`is_backend`: skip-lsr, free-csr, rotation-hot) reuse the mid-end program, so cost = assemble only.

## Measured (dist 18b87e7357, `LLRM_DEBUG=trial` / `LLRM_DEBUG=time`)
| module | mid-end builds | trial results | functions that differ per build |
|---|---|---|---|
| m32 `suggest.c` -Os | 16 mir walks (O2: 1) | 21 (kept: unrotated -165 B, keep-hinted -40 B, skip-lsr, free-csr) | 1..17 of 50 |
| m32 `codegen.c` -Os | 15 mir walks | 16 (kept: unroll-os, keep-hinted -375 B) | 0..15 |
| m64 `suggest.c` -Os | 8 mir walks, 11 assembles | 10 | 9..17 |
Cost is flat across passes (perf top symbol 1.7%): it is the multiplier, not a slow pass.

## What the pin does
One compile at -Os, no trials (clang -Os: ~1x the -O2 cost, 35.7G total over the 126 QB modules at m64).
The trials are beyond-pin DEVIATE items bought for bytes; the pin has no equivalent.

## Options (expected mid-end builds on `suggest.c` m32 / `codegen.c`)
1. **Per-function trial**: re-run the mid-end only on the functions the trial changes (`differ` set, 1..17 of 50), splice
   into the base module; costs scale with changed functions, not the module. Expected 16 walks -> ~16 x (differ/total)
   ~ 5 module-equivalents on suggest.c, ~4 on codegen.c. Risk: inter-procedural passes (inline, ipsccp, globalopt) read
   other functions; the per-function result must equal the whole-module trial (assert in a test).
2. **Cap by module cost, not largest function**: budget = f(total live instructions), so 50-function modules get <=4 builds.
   Expected 16 -> 4-6. Risk: loses the kept trials (bytes), the Os byte bar is the judge.
3. **Order by yield**: skip dimensions that never kept in the QB corpus at that target (e.g. keep-switch, keep-latch: put
   back in every trace above); needs a table (row-shaped) unless derived from the noted counts.

## Byte bar
Os bytes of ours/best: m64 0.910 whole, m32 0.877 whole (this table). Any option is A/B'd with `qbbars.py m64|m32 Os`
before/after: total bytes must not grow (0 modules worse by >0 B vs the same-tip base), then the compile cell
re-measured with `qbcompiletime.py`.
