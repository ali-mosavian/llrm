# MSSA-LOOP-UPDATER: the loop passes and one MemorySSA

**TL;DR:** the pin keeps one MemorySSA across a loop group; ours builds it again after most loop passes (245 builds on synth, 4.77% of its compile). Telling `MemorySSAUpdater` of the rotation alone recovers 23 builds, costs compile time on three of four units and changes synth's code: not kept. Deviation renewed to 2027-03-13; re-measure by 2027-01-14.

## Trial (2026-12-16, rotation only)

Compile instructions of the arm64 -O2 llc over the unoptimized IR of each unit, against its parent; A/A at most 68 Ki.

| unit | delta | |
|---|---|---|
| synth.c | -218.1 Mi | -1.11%; builds 245 to 222 |
| array.c | +4.4 Mi | +0.16% |
| suggest.c | +8.6 Mi | +0.23% |
| exec.c | +4.4 Mi | +0.08% |

- The next pass of the group (loop-simplifycfg, unswitch, lcssa, the next loop's instsimplify) drops the kept graph before `Licm` reads it, so the units with few loops save no build and pay for the edits (+7 to +16 Mi in `LoopRotate::run`).
- `.text` is the same in 22 of 24 cells (arm64, m64, m32 at O1, O2, O3, Os); synth.c differs at O2 and O3 on arm64 and m64 (-356, -384 B), from the 20th rotation that took the graph (a clone, three splits and a merge, in `voice`). Forgetting every walker answer after each rotation changes nothing, so the cause is not the cached walks.

## Bugs the oracle found in the trial

`LLRM_CHECK_ROTATE_GRAPH` compares the kept graph with one made afresh after every rotation (QB, arm64 and m64, 126 units).

- A switch with several cases to one block: the split moves one edge, the other stays. The graph keeps one incoming value for each predecessor block, so the exit's MemoryPhi was left incomplete ("Incomplete MemoryPhi Node"), and the dominator tree, told of an edge that was still there, panicked on the next split.
- Fix: an edit the graph cannot follow drops it and stops all later edits to it.

## Instruments

`LLRM_CHECK_ROTATE_GRAPH`, `LLRM_ROTATE_GRAPH_FORGET`, `LLRM_ROTATE_GRAPH_WITHOUT=<call>`, `LLRM_ROTATE_GRAPH_LIMIT=<n>`, and `LLRM_DEBUG=rotate-graph` (per rotation: kept, dropped or none, the calls told, answers nearer than fresh).

## What would change the answer

All the passes of the group keeping the graph, not the rotation alone, and a cost for the edits that the small units do not feel. Not started.
