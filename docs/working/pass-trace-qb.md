# Pass trace of the QB over-best modules (2026-12-06)

TL;DR: `tools/pass_trace_diff.py` finds the first pass after which ours stays over the pin. The listed worst cells are gcc cells: ours is already under the pin's clang on all of them but m32 synth.c and arm64 table.c, so against clang they have no pass to find. Where clang does beat ours, the gap is the inliner (module.c), loop unroll (array.c), or the backend (gdraw.c, pscr.c, most of synth.c).

## Tool

```
cd $QB_TREE; tools/pass_trace_diff.py src/core/mem/module.c --cc-target x86_32-linux --dist DIST --pin-bin PIN/bin -- CC FLAGS
```

Flags are the QB build's own (`make -n -B build/hostperf/basic`, plus the `qbbars.py` row: `-std=c23 -O2 -m32 -march=i486`, `external_flags`), without `-fno-inline-functions`, as the bars use them. `llrm-cc` runs with `--dump` and `LLRM_DEBUG=runs`; a recorder in place of the pin's clang keeps the pre-optimization IR it is asked for, and the pin's `opt -passes='default<On>'` and `llc` run `-print-changed=quiet` on that file. Both sides reduce every dump to instructions per function; our steps map to the pin's passes through the slot registry in `parity.rs`. A row where one side is ahead in time is not compared, and only a gap that stays (no later row under 10% and 3 instructions) is a divergence.

Instrument checks, per run:
- The input is clang's raw output; ours reads it after llrm-cc rewrites the datalayout line and upgrades lifetimes. Sizes agree at ours's first dump for every function.
- Log counts and dump counts agree (`audit: ok`) on all runs but m32/m64 -O1 comp.c and pscr.c: 4, 10 and 1 functions have a `walk.again.` run the dump does not keep.
- Found while building it, each with a test: `uselistorder` lines counted as instructions; a trial recompile read as history; the walk's `trial` runs read as history; inlining named `unseen`; a bump the next pass undoes named the divergence (dimsubs, +17, then +2).
- Needs `LLRM_DEBUG=runs` stage lines (`observe_stages`, llrm-mir): added here, no codegen change.
- gcc has no such trace: `gcc: manual`.

## Which compiler is best (whole bytes, ours / gcc / clang)

| cell | ours | gcc | clang | clang beats ours |
|---|--:|--:|--:|--|
| m64 O1 comp.c | 15720 | 10978 | 17770 | no |
| m64 O2 synth.c | 83303 | 78218 | 84270 | no |
| m64 O2 table.c | 1310 | 606 | 1330 | no |
| m32 O2 synth.c | 82539 | 77529 | 79360 | yes, +3179 of the +5010 |
| m32 O1 comp.c | 14186 | 10808 | 16834 | no |
| arm64 O2 array.c / O1 comp.c | 14572 / 15668 | 10000 / 11743 | 14988 / 16957 | no |
| arm64 O2 table.c | 2104 | 736 | 2064 | +40, not run |
| dbl_fn.bas, single.bas (m64 O3 instr) | 1.18x, 1.05x | best | worse | no: gcc manual |

## Findings (top 3 functions by object bytes, ours minus pin)

| module | functions | first sustained divergence | cause |
|---|---|---|---|
| m32 O2 synth.c | voice +2523 B, render +248, voices +191 | voice: none (IR +303, +1.9%); render: lsr +59 (+19%) | voice: ours instcombine removes 1105 where the pin removes 2281 (opcodes sub +105, icmp +93, and +50); the registry marks combine Partial (sub/and/or/xor visitors): unverified. render: ours unroll +65 against +14, lsr +36 against 0: unverified |
| m64 O2 synth.c | voice +1723, voices +303, sound 0 | voices: after the pin's SLP (-42, ours 0); voice: none (IR +5.1%) | voices: no vectors on x86, SLP is arm64-only per parity.rs: verified. voice: instcombine -1250 against -2292: unverified |
| m64 O1 comp.c | dimsubs +31, comp_flush +21, comp_expected +16 | none (dimsubs lcssa@764 +17, undone next pass) | ours is 2028 B under the pin on the module; the 4742 B over gcc is shared with clang |
| m64 O2 table.c | none over the pin (-4, -9, -26 B) | none | shared with clang; gcc manual below |
| m32 O1 comp.c | comp_hidden +84, comp_proc +15, comp_param +11 | comp_proc: simplifycfg@1438 (+7, +20%); the rest none | comp_hidden: IR -2, bytes +84: backend. comp_proc: pin's SimplifyCFG -4, ours 0: unverified |
| m32 O2 module.c | reach +165, after +156, modu_order +122 | 12-interprocedural / 11-walk: +60, +76, +118 against 0, 0, +39 | ours inlines where the pin does not (reach and after call themselves); thresholds: unverified |
| m32 O2 array.c | arry_keep +108, arry_redim +94, arry_ref +46 | arry_keep: unroll@1476 (+56 against +4); arry_redim: lsr +41 | ours unrolls 438 insts against 90 over the module: unverified |
| m32 O1 gdraw.c / pscr.c | number +112, move_by +88, execute +71 / pscr_text +50 | none (pscr_text IR -71) | backend: `tools/llc_backend_diff.sh` |

Two ours-only effects recur: `loop-strength-reduce` adds instructions where the pin's changes none (+240 over m32 synth.c, +729 over m64), and `instsimplify` after the loop passes removes instructions in the pin only (-163 over m32 synth.c); both are IR counts, not bytes.

## gcc: manual (m64 O2 table.c, tabl_moved)

`gcc-15 -std=c2x -O2 -m64 ... -fdump-tree-all -fdump-rtl-all`: 366 B against 787 (ours) and 813 (pin). Gimple statements (counted by regex, approximate) fall most at ccp1 (-33), modref1 (-44), uncprop1 (-65), slsr to fre5 (-25), fre1 (-11) and cddce1 (-10), to 150 at `optimized`; the LLVM IR is about 260 instructions on both sides. Cause: unverified.

## Not run

arm64 (needs `llrm-arm64-llc` and the aarch64 pin), m68k, -O3 (dbl_fn), and every module outside the list above.
