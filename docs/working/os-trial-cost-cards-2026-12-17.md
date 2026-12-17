# -Os compile cost and the m32 opcode fetch: three cards

Owner: m64 worker. Context: [os-trial-recompile-scoping-2026-12-17](os-trial-recompile-scoping-2026-12-17.md),
[trial-layer-reuse](trial-layer-reuse.md). Numbers: the `-Os` build of the QB module set (`QB_TREE=qb-canonical`, 126 modules).

## Card 1: walk memo, refuted by raw time (review 2027-01-14)

TL;DR: a memo of the walk's Simplify calls saves at most 18% (m32) / 12% (m64) of the `suggest.c` -Os compile; replay is not built.

A measure-only probe (not landed) keyed each Simplify call on the stage, the function's printed text, the module surroundings, the
bodies of the functions it reaches by name, and the trial knobs the call read. Every call ran anyway; its output (function text,
globals added) was compared with the twin's.

| module (-Os) | calls | would hit | mismatches | hit calls' time / wall |
|---|---|---|---|---|
| `suggest.c` m32 | 1777 | 1106 (62%) | 0 | 1.63 s / 9.0 s = 18% |
| `suggest.c` m64 | 873 | 456 (52%) | 0 | 0.50 s / 4.3 s = 12% |
| QB 126, m32 | 49751 | 70.7% | 0 | |
| QB 126, m64 | 27414 | 60.9% | 0 | |

- A/A: instructions:u 74.183 / 74.183 Gi (m32), 37.324 / 37.324 Gi (m64); wall 9.0 / 8.5 s and 4.3 / 4.3 s.
- Negative controls: without the trial knobs in the key, 73 mismatches on `suggest.c` m32 (the probe can fail); without the callee
  bodies, 0 (that input is unproven necessary).
- The call count overstates the time: hits are the small functions (62% of calls, 36% of the Simplify time).

| side effect a skipped step must replay | replay |
|---|---|
| trial notes (rotated, left, eligible, nested, latch, copy, yields, site lists, counters) | from the step's recorded delta |
| analysis invalidation (`body_edited`, after `Declared::place`) | from the recorded preserved set |
| globals `Declared::place` adds | needs a key input: the module's global-name order |
| per-function analysis state (`LastRunTracking`, the combine's early exit) | cannot: stop sign |

Ceiling: cost proportional to the changed functions in every stage (about 1 + 16 x 0.3 builds instead of 16) is at most 2.8x of the
10.4x (m64) / 20x (m32) -Os compile gap; the gap stays near 6-7x. The cap on trial builds changes bytes: not taken.

## Card 2: m32 opcode fetch, `movzx` kept (review 2027-01-28)

TL;DR: gcc fetches the interpreter's opcode as `xor eax,eax; mov al,[ebp]` (2 clocks, 486 model); ours is `movzx eax,[ebx]` (3 clocks), as the pin's clang. gcc's sequence costs +8.7% instructions:u: not taken.

- Site: the QB interpreter's threaded dispatch, 247 `movzx` in our m32 O3 object (gcc: 6 `movzx`, 323 `xor r,r`; clang: 256 `movzx`).
- `single.bas`: 13.54M fetches in 155.52M instructions (gcc 159.76M); the xor adds 13.54M: ratio to gcc 0.9735 -> about 1.058.
- 486 model clocks: -1 per fetch, about -4.5% of `single`'s 304.1M (gcc 276.2M).
- Why not: the x86 O1-O3 judge is instructions:u, the sequence deviates from the pin, no waiver.

## Card 3: trial pruning, nothing general beyond 1% (review 2027-01-14)

TL;DR: the only skippable re-runs are retries, they pay in bytes, and the one sound rule skips about 1% of builds.

- Builds per module (QB 126, -Os, 117 modules with trials): 8.3 at m32, 5.6 at m64. Retries (a trial that paid nothing alone, built again on the accepted code) are 30% / 25% of builds.
- Retries flip to kept in 9.4% (27 of 287, m32) / 4.3% (7 of 163, m64): skipping them by a rate or prior changes -Os bytes.
- Outcome of trial k equals trial k-1 in 53% of pairs; modules keeping 0 / 1 / 2 or more trials: m32 25 / 32 / 60, m64 30 / 46 / 41.
- Sound rule: a retry of a mid-end trial cannot change its verdict if its changed functions (and their callers and callees) are disjoint from those of every accepted trial, and every accepted trial is a mid-end one. It skips 12 of 287 retries (m32), 5 of 163 (m64); 0 flipped.
- Trap: a backend trial (`free-csr`, `skip-lsr`, `rotation-hot`) touches every function. Counting its empty changed-set as "disjoint" gave 3 false flips; the rule must treat it as touching everything.
