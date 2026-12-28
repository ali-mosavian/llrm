# SLP across the blocks of a region: plan

TL;DR: the one-block rule of `schedulable_phis` is lifted and changes no cell, so it was not the cause of the nbody-class gap (SLP6 row). The cause is the tree builder; that comes first, then store-chain alias analysis. Exit 2026-12-31.

## What the pin does

`BoUpSLP` keeps one `BlockScheduling` per basic block (`BlocksSchedules`, `SLPVectorizer.cpp` L5391). A bundle is checked and scheduled in the block of its first scalar (`tryScheduleBundle`, L26616); bundles of one tree may stand in different blocks. A phi bundle takes one operand column per incoming block (`buildTreeRec` PHI, L12434; at most 128 operands, L354), and `vectorizeTree` emits the vector phi at the top of its block and each incoming vector at the end of the incoming block (L23593).

| LLVM piece | pin | ours |
|---|---|---|
| `BlocksSchedules` (one scheduler per block) | L5391 | one block per tree (`Tree::block`); `slpschedule::ordered`/`schedule` take one block |
| `tryScheduleBundle`, `extendSchedulingRegion` (region from first to last lane, budget 100000, minimum 16) | L26616, L27176, L183, L351 | `ordered` builds the region between the first and last lane of the one block; no budget |
| `calculateDependencies`: def-use edges, memory edges with `BatchAA`, scan capped at `MaxMemDepDistance` 160 | L27297, L347 | the same (`slpschedule::Dependences`), with the default alias analyses and both caps (`MaxMemDepDistance`, `AliasedCheckLimit`) |
| `scheduleBlock` (ready list in original order, bundles whole) | L27687 | `slpschedule::schedule` (topological, earliest first) for the whole block |
| phi bundle with N incoming blocks | L12434 | `slpphi.rs` windows of phis of one header; `schedulable_phis` checks each block's bundles in that block (lifted 12-05) |
| emission: vector at the last scalar of its bundle in its block | L23250 | `emit` places at the last scalar of the bundle, one block; every tree is rescheduled |

## Measured (12-05, one binary, switch only)

Lifting the rule (bundles in any block, any number of incoming blocks, the cycle check per block) leaves every cell identical: bench + `tests/run/c` at m64, m32 and arm64, O2 and O3 (580 cells each; the refusals are the same on both sides), and the 126 QB modules at m64, m32, arm64, O2, O3 and Os. nbody_single m64 O3 stays at 803,777 instructions (clang 757,771). So the lift lands as a general, pin-faithful change with a fail-first test (a loop of two blocks), and carries no cost.

The pin's `-Rpass=slp-vectorizer` on nbody_single: trees of 53, 65, 7, 6 entries, costs -76,000, -72,998, -25,000, -11,994. Ours, rule lifted: phi trees of 4 entries (`Phi`, `FAdd`, two `Gather`) priced +3,003. Ours stops where the pin keeps building (loads, subs, muls, the divide under the lanes).

## What ours declines on the SLP6 cells (m64, `LLRM_DEBUG=slp`)

| cell | `a write stands among the loads` |
|---|--:|
| nbody_single O3 | 0 |
| nbody_single O2 | 16 |
| nbody O2 | 6 |
| fpbench O2 | 16 |
| fpbench O3 | 0 |

At O2 the store-chain path declines `a write stands among the loads` (SLP3): an alias question. Removing slpschedule's memory edges moves nbody_single O3 by +279 instructions of 803,777.

## Stages

1. Lift the one-block rule (this PR), SLP-BUILDER row opened.
2. Tree builder: name the first lane list ours gathers where the pin builds (the 53-entry root of nbody_single), the cause class, one general fix mirroring `buildTreeRec`'s order and caps, fail-first IR test.
3. Alias analysis in the memory edges (`BatchAA`, capped at `MaxMemDepDistance` 160): done 2026-12-27. SLP6 is left with the run-time alias checks (`versionBlocksForRuntimeChecks`).

Each stage is A/B-measured on bench, `tests/run/c` and the 126 QB modules at m64 O2/O3 (m32, arm64 where shared), instructions:u for runs, bytes for QB, with the control column for the per-run offset.
