# SLP across the blocks of a region: plan

TL;DR: `slptree` takes a phi or seed tree only where every bundle stands in the root's one block (`schedulable_phis`, DEVIATE SLP6); the pin schedules each bundle in its own block. The nbody-class cells it costs are in the SLP6 row of `above-main-rows.md`. Three stages, one PR each, exit 2026-12-31.

## What the pin does

`BoUpSLP` keeps one `BlockScheduling` per basic block (`BlocksSchedules`, `SLPVectorizer.cpp` L5391). A bundle is checked and scheduled in the block of its first scalar (`tryScheduleBundle`, L26616); bundles of one tree may stand in different blocks. A phi bundle takes one operand column per incoming block (`buildTreeRec` PHI, L12434; at most 128 operands, L354), and `vectorizeTree` emits the vector phi at the top of its block and each incoming vector at the end of the incoming block (L23593).

| LLVM piece | pin | ours |
|---|---|---|
| `BlocksSchedules` (one scheduler per block) | L5391 | one block per tree (`Tree::block`); `slpschedule::acyclic`/`schedule` take one block |
| `tryScheduleBundle`, `extendSchedulingRegion` (region from first to last lane, budget 100000, minimum 16) | L26616, L27176, L183, L351 | `acyclic` builds the region between the first and last lane of the one block; no budget |
| `calculateDependencies`: def-use edges, memory edges with `BatchAA`, scan capped at `MaxMemDepDistance` 160 | L27297, L347 | def-use edges; memory edges are the order of the writes (DEVIATE SLP6, `memory_edges`); the store-chain path uses `StoreSeparation` (alias analysis) |
| `scheduleBlock` (ready list in original order, bundles whole) | L27687 | `slpschedule::schedule` (topological, earliest first) for the whole block |
| phi bundle with N incoming blocks | L12434 | `slpphi.rs` windows of phis of one header; `schedulable_phis` needs two incoming blocks, one of them the header itself |
| emission: vector at the last scalar of its bundle in its block | L23250 | `emit` places at the last scalar of the bundle, one block; `reschedule` only for `reschedule` trees |

## What ours declines on the SLP6 cells (m64, `LLRM_DEBUG=slp`)

| cell | `loop is not one block` | `a bundle outside the loop's block` | `not schedulable` (every path) | `a write stands among the loads` |
|---|--:|--:|--:|--:|
| nbody_single O3 | 15 | 3 | 18 | 0 |
| nbody_single O2 | 18 | 5 | 39 | 16 |
| nbody O2 | 8 | 2 | 17 | 6 |
| fpbench O2 | 18 | 13 | 47 | 16 |
| fpbench O3 | 15 | 4 | 19 | 0 |

At O3 the block rule is the whole story: removing slpschedule's memory edges moves nbody_single O3 by +279 instructions of 803,777. At O2 a second decline appears, `a write stands among the loads` (the store-chain path's `schedulable`, SLP3): an alias question, not a block one. nbody O3 shows neither (its declines are `no tree`, gathers), so its +0.9% at O2 is the memory kind and its O3 cell is not in this plan.

## Stages

1. This note, with the SLP6 renewal to 2026-12-31 and the cost row (landed with the markers).
2. Schedule across blocks behind the existing gate: `acyclic` and `schedule` take a bundle's own block and run per block; the memory-edge pairs of the store-chain path use alias analysis (`StoreSeparation`) in the same places the pin asks `BatchAA`, capped at 160. Gate unchanged, so no tree changes: A/B must be byte-identical on bench, `tests/run/c` and QB at m64 O2/O3.
3. Lift the one-block rule in `schedulable_phis`: a phi bundle with any number of incoming blocks, every bundle in its own block, vectors emitted at the top of the phi block and at the end of each incoming block. Fail-first test: a loop whose body has a diamond, phis of four lanes, packs.

Each stage is A/B-measured on bench, `tests/run/c` and the 126 QB modules at m64 O2/O3, instructions:u for runs, bytes for QB, with the control column for the per-run offset.
