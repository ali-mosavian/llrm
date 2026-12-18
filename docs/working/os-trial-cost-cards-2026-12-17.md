# -Os compile cost, profile and unroll verdicts: nine cards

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

## Card 4: per-stage cost against LLVM (review 2027-01-14)

TL;DR: llrm is a uniform ~2x slower than LLVM per build at every stage; -Os runs the module 8-10 times; no stage has a general cause.

Module: QB `core/comp/bind.c`, O2 and Os, medians of 5, existing release build, load ~13.

| | ours | clang (pin) | ratio |
|---|---|---|---|
| Gi m32 O2 (A/A 0.625 / 0.624 / 0.624) | 0.625 | 0.267 | 2.34x |
| Gi m32 Os (4.941 x3) | 4.941 | 0.227 | 21.8x |
| Gi m64 O2 (0.638 x3) / Os (2.999 x3) | 0.638 / 2.999 | 0.283 / 0.239 | 2.25x / 12.5x |
| mid-end, one build, m32 O2 (ms) | 39.7 | 17.3 | 2.3x |
| backend, one build, m32 O2 (ms) | 38.4 | 20.6 | 1.9x |
| instruction selection | 13.1 | 7.2 | 1.8x |
| register allocation | 4.6 | 1.7 | 2.7x |
| GVN / EarlyCSE | 2.15 / 1.35 | 1.5 / 0.8 | 1.4x / 1.7x |
| combine (4 instances) / InstCombine | ~7.9 | 4.9 | 1.6x |
| scheduler | 1.0 | 0.7 | 1.5x |
| inliner | 1.25 | 1.3 | 1.0x |

Os reproduction: Os/O2 ours is 7.9x in Gi and 8.2x in wall; the module runs 10 mir walks and 13 assemblies at m32 (7 and 9 at m64);
the corpus mean is 7.5 walks and 8.3 builds (m32), 4.5 and 5.6 (m64). An Os mid-end pass costs 47 ms against the O2 build's 45 ms.

## Card 5: flat profile, no single container or allocator cause (review 2027-01-14)

TL;DR: ours/clang is 2.34x / 2.25x / 2.19x in instructions at m32 / m64 / arm64: shared infrastructure. Allocation, copy and drop are 28% of the excess; hashing is not a cause.

- Profile: 30-compile loops under `perf record -F 19000 -e instructions:u`, two per target, the pin's clang in the same view; top symbol 2.3% (`__rust_alloc`); A/A top-10 overlap 8-9 of 10, shares within 0.23 pp.
- Per-compile absolute (Minstr, ours vs clang, m32 / m64 / arm64): allocator 48 / 48 / 52 vs 10 / 11 / 9.5; copy and move 35 / 35 / 37 vs 5.5 / 6.1 / 4.8; drop 13 / 13 / 14 vs 1.9 / 2.6 / 2.5; hash and map 49 / 53 / 44 vs 28 / 30 / 33.
- Allocations per compile (callgrind): ours 719,219 + 57,147 realloc (m32), 710,121 + 57,971 (m64); clang 38,554 + 1,195 and 44,213 + 1,299: about 19x and 16x.
- cache-misses per Ginstr: ours 11.4, clang 10.8 (m32): no cache effect.
- Bound: removing all allocation, copy and drop excess gives 0.625 -> about 0.55 Gi, 1.14x, at every level.
- Fixed cost (an empty file, 100-compile loop): 0.0247 Gi through `llrm-cc` against clang's 0.0134. clang 47% (0.0117 Gi), `llrm-llc` 44% (0.0109 Gi), `llrm-cc` 8%. `llrm-llc --version` alone is 0.0014 Gi; the rest is the TOML parse of the machine descriptions at startup (`toml_parser` lexer, `SplitWhitespace`, serde) and dynamic relocation. About 4% of an O2 compile of `bind.c`, constant per run.
- Micro-items, each under 1.5% of ours and none a 2x: `Function::instruction` 1.2-1.5% (indexed lookup in the IR walks); the `Vec<Attribute>` clone 0.4-0.5%; the IR text lex 0.4% (about 2.5 Minstr of 625: `llrm-llc` re-parses clang's text IR; it scales with the module and is not the fixed cost above).

## Card 6: allocations by caller, no five-change head (review 2027-01-28)

TL;DR: 784,549 allocations per O2 compile of `bind.c` at m32 (767,955 at arm64) spread over 2,414 (2,151) call sites; the largest is 2.2%, the top 30 about 25%. No five changes carry half.

- Counts: callgrind, A/A identical (m32 719,223 alloc + 57,147 realloc + 8,179 zeroed, both runs).
- Attribution: callgrind has no source-level inlining in these builds (no DWARF), so the leaf wrappers (`finish_grow` 22.8%, `String::clone` 11.3%, hash-table growth 3.2%) are walked up the call edges to the first llrm function, split by edge call counts. The sum of listed sites equals the total by construction; the split across callers of one wrapper is an estimate.
- Largest sites (m32): `cpu_prices` 2.2% (+ its `cost_model` closure 1.1%), `sites_with_trials` 1.8%, `simplify_instruction_with` 1.5%, `SelectionDAG::intern` 1.3%, `sccp::detached` 1.2%, GVN value numbering 1.2%, peephole `gap` 1.1%, IR lexer 0.9%. arm64: `Op::for_each_register` 2.8%, `from_lir` 1.7%, region split 1.3%.
- By structure (m32 / arm64): SelectionDAG nodes and lists 12.7% / 10.0%; analyses (facts, domtree, SCEV, SCCP, simplify) 15.2% / 17.6%; LIR and machine instructions 9.2% / 19.2%; strings 6.7% / 6.8%; hash tables 4.2% / 4.4%; operand and use lists 3.5% / 3.6%; other 48% / 38%.
- LLVM: operands inline in the `User`, intrusive use list (no allocation per use), `SmallVector` with inline capacity for per-node and per-block lists, `BumpPtrAllocator` for DAG nodes and machine instructions, `StringRef` and `Twine` instead of owned strings. LLVM chooses inline, intrusive and bump storage; we choose a per-site `Vec`. The copies are a per-site conversion (inline vectors where a list is short), not one container change.
- Bound: 1.14x if every allocation, copy and drop cost went away (profile card above).
- Plan if wanted: a campaign of about 2,000 sites, converted piecemeal with `alloc_count` tests (allocations of a fixed body before and after), each site its own fail-first test.

## Card 7: startup description parse, below the 5% bar (review 2027-01-14)

TL;DR: parsing the machine descriptions costs 0.0109 Gi per `llrm-llc` run, 3.0% of the median QB module at m32 O2; no head.

- Share of module Gi (QB 126, m32 O2, `llrm-cc` instructions:u): p10 0.097 Gi 11.2%; p50 0.361 Gi 3.0%; p90 1.718 Gi 0.6%. Corpus total 100.2 Gi: 126 parses are 1.4%.
- All fixed cost (0.0247 Gi, includes clang's own start): 25.5% / 6.8% / 1.4%.
- Once per process, so -Os (several builds per module) dilutes it further.
- Candidate if wanted: parse at build time into a compiled table; objects identical by construction.

## Card 8: unroll verdicts against the pin, no cost-analysis gap (review 2027-01-28)

TL;DR: on the same pin-front-end IR, the loop-unroll verdicts match on 275 of 325 modules at m64 -O3; the 11-07 `dot` card's cost-analysis theory was wrong.

- Method: the pin's clang IR (no passes) into the instrumented pin `opt default<O3> -debug-only=loop-unroll` and into `llrm-llc -O3` with `LLRM_DEBUG=unroll`; per module the multiset of (full or partial, count). QB canonical 126 + `tests/run/c` 251 = 377 programs, 52 not applicable to x86-64 (compile errors: 16-bit, far pointers, arm-only).
- 177 modules have an unrolled loop; events pin 1,916, ours 1,866; 275 modules identical, 50 differ (46 pin-only full, 54 pin-only partial, 30 ours-only full, 20 ours-only partial).
- `dot` O3: the pin never reaches `analyzeLoopUnrollCost` (every verdict is the plain size test, `LoopUnrollPass.cpp` size < threshold 300); ours gives the same four verdicts. The 11-07 card named the cost analysis; it was wrong, and its symptom is gone.
- `object_extent_loop_f32` O3: rolled 792 both, unrolled 384 (pin) vs 406 (ours), same verdict (full by 3): a cost delta that flips nothing.
- One named class: a loop holding a `<N x i1>` bitcast or a variable-index `extractelement`/`insertelement` has no CodeSize cost in ours (`unroll: no cost for ...`), so `can_unroll()` is false ("loop size not computed"), where the pin unrolls it fully (bool_vector_mask `select_8`, `select_16`, `fold8`, `fold16`: pin full 8 and 16, ours none). 17 of 37 modules with a no-cost loop differ in verdict; no-cost opcodes: call 30 modules, select 8, insertelement 8, extractelement 2.
- Where the no-cost comes from (m64): `Tti::vector_instr_cost` (default `None`, `llrm-mir/src/tti.rs`), the x86 impl in `llrm-x86/src/tti.rs` returns `None` for a variable index and when the vector-cost tuning is off, and `tti_vector.rs` `lane_cost` has no row for an i1 lane or an i8 insert. The pin (`X86TargetTransformInfo.cpp`): `getVectorInstrCost` l.5364; a variable index is a store of the vector plus a load of the scalar (l.5381-5395); a constant-index extract of a `vXi1` is 1 (l.5405-5408). The arm64 twin landed (#9916, #10120).
- Bytes at stake (QB and `tests/run/c`, `.text`, ours vs the pin's clang): `bool_vector_mask` O3 1,045 vs 1,526; `known_loads_walks` O3 5,268 vs 5,486; `bool_vector_memory` O3 11,156 vs 10,131; at -Os ours is smaller in all three. Unrolling more would grow bytes at O3 in two of three; instructions:u unmeasured.
- Class B, corrected: `the remainder loop could not be generated` (`loopunrollpass.rs:2241`) is `unroll_runtime_loop_remainder` returning `None` (`loopunrollruntime.rs:259` "multiple exits", `:265` "could not compute the exit block SCEV"; debug channel `unroll-runtime`). In `sugg_program` four runtime unroll attempts fail this way (%174, %352, %415: no exit count; %207: multiple exits); the pin's `UnrollRuntimeLoopRemainder` declines the same shapes (`LoopUnrollRuntime.cpp:722-741`: more than one exit unless `canProfitablyRuntimeUnrollMultiExitLoop` l.539-596, which needs a deopt exit or a known-unlikely branch; l.754 `SE->getExitCount(L, Latch)`). It is therefore not a verdict gap in those loops; the verdict gap in `sugg_program` is the full-7 loops (class A) and one runtime-by-4 loop (%366) ours unrolls and the pin does not (not read).
- Class A is one shared row, not x86: `llrm-mir/src/instructioncost.rs` `Opcode::Select` goes to `select_cost`, whose `Ty::of` is `None` for any vector type, so a vector `select` is `INVALID` on every target before the target is asked; the compare arm has a vector path (`vector_cmp_sel_cost`), the select arm does not. In `sugg_*` the selects are `select <16 x i1>, <16 x i8>` and `select <8 x i1>, <8 x i8>` of our own vectorizer. The pin: `getCmpSelInstrCost` (`X86TargetTransformInfo.cpp:3843`). A change adds the vector branch (a shared-default change in `llrm-mir`).
- Runtime unroll by 4 of `sugg_program` %366: the pin enables runtime unrolling in `BasicTTIImpl.h` `getUnrollingPreferences` (l.745-790: a scheduling model with `LoopMicroOpBufferSize`, and no call lowered to a call); `LoopUnrollPass.cpp:1169` returns 0 without it. Ours mirrors both (`has_calls`, `loopunrollpass.rs:1922`), so the gate is not the difference; the pin's loop has another shape at its unroll pass (not read).
- Bytes, `suggest.c` -O3 `.text`, ours / pin clang: module 24,402 / 26,777 (-8.9%); `sugg_program` 2,691 / 3,564; `sugg_events` 1,045 / 1,585; `sugg_names` 1,266 / 2,222; `sugg_follow` 4,868 / 5,317; `sugg_keys` 2,446 / 1,940 (+506, where ours has two runtime-by-4 loops against the pin's one; not isolated). instructions:u unmeasured.
- Status: a head adds the vector arm to the `Select` cost (the feeding compare's predicate to `vector_cmp_sel_cost`); the A/B and its bars are in its PR. Implementers: x86 m64 (SSE2) and arm64 answer `Select`; m32 and m16 are `i486` (no SSE2, `vector_values()` false) and stay `INVALID`; m68k, z80, 6502 and wasm keep the default.
- Record (12-17): no landed or open PR adds a vector arm to `Opcode::Select`; neighbours: arm64 vector compares at CodeSize (#9916, #10120), arm64 LVI select (#9473), the DAG's vector selects (#10010, #10085, #11538), LV recipe prices (#11546).
- Minimal repro: a 4-trip loop of `load <16 x i8>; icmp eq; select <16 x i1>, <16 x i8>; store`. The pin (`opt loop-unroll<O3>`): `size 38 < threshold 300`, completely unrolled by 4. Ours: `no cost for "select"`, `cannot unroll: loop size not computed or not duplicatable`. x86 prices it (`compare_cost`, `llrm-x86/src/tti.rs:2185`, `{ 2, 2, 3, 3 }` per xmm register, the pin's `SSE2CostTbl` l.4058-4070); the SSE4.1/AVX rows were not read.

## Card 9: chai_chain -Os against gcc 15.2.0, no head (review 2027-01-14)

TL;DR: `chai_chain` is +199 B (+25%) as a function but the module is +74 B (+3.3%): smaller helpers offset it; no one pass explains the function.

Bar: gcc 15.2.0 (Ubuntu 15.2.0-4ubuntu4), `-Os -m64 -fno-unwind-tables -fcf-protection=none -fPIE`; ours `llrm-cc -Os` on QB `src/core/vm/chain.c`.

- Module `.text`: ours 2,343 B; gcc-15 2,191 + 78 in `.text.unlikely` = 2,269 B.
- Per function (ours / gcc-15): `chai_chain` 978 / 779; `put_string` 74 / 126; `get_string` 105 / 163; `fault_error` 42 / 78; `arry_esize` 146 / 123; `grow_room` 120 / 110; `chai_cmn` 661 / 657.
- `chai_chain` by class, ours vs gcc-15: reg-reg `mov` 159 B vs 90 (+69); stack-slot ops 122 vs 74 (+48); address adds and zero-extends and memory moves +79; `cmp`/`test` +19; `jcc`/`jmp` +6; `lea` -17; `call` -5. The extra movs are mostly call-argument setup from callee-saved registers (3 B each against gcc's 4-7 B `lea`).
- Hoister: the geps are absent before the walk, created by inlining `save()`, hoisted by LICM; the pin's LICM hoists GEPs too, and the pin's `lea base+disp` is rematerializable only for a non-virtual base (`X86InstrInfo.cpp:950-969`).
- Site scan (QB 126, m64 -Os): 21 spilled-`lea` sites with two or more reloads, in 8 functions of 7 modules; rematerializing them would save 142 B net, but `chai_chain` itself would grow 15 B, `sugg_find` 3 B and `declare_program` 3 B: fails the three-sites-none-worse bar.
- Withdrawn: an earlier model (4 x 12 B spills + 15 x 5 B reloads = about 120 B) was never measured and the scan contradicts it; the spilled `lea` is not the function's gap.
- Not select-shaped: the `set_file` loop is 61 B ours against 66 B gcc-15.
