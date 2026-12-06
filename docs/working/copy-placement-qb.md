# Backend copy placement on QB code (2026-12-06)

TL;DR: on the same IR the QB backend is not behind the pin at the coalescer: m64 O2 over the 126 hostperf modules ours is 0.03% under the pin (m32 1.3% under), and the +634 "Coalescer" gap of the pass trace does not reproduce. What is left is `voice` (m64 +439 instr, +2.8%; m32 +70, +0.4%). One real cause found and fixed: tail merge never merged indirect calls.

## Instrument (verified)

The pass trace (`pass-trace-qb.md`) compares ours' LIR with the pin's MIR from different IR: ours' IR is +5.1% (m64) and +1.9% (m32) over the pin's at `voice`, so "ours over the pin at Coalescer" mostly measures the IR. Same-IR method:

- ours: `llrm-cc --dump D` writes the IR the backend takes (`D/NN-constmerge.ll`, the last stage).
- pin: the same file through `llc -O2` (m64: `-relocation-model=pic`; m32: `-mcpu=i486`), after dropping what the pin does not parse (`cc 100N`, `llrm-*` and `"llrm.*"` attributes, `nearcode`).
- ours on that file: `llrm-llc -m64 --no-midend`. At m64 its object equals the product's byte for byte (voice 16088, module 18050 instructions), so the `--no-midend` void warning does not apply. At m32 it needs `-mabi=sysv` (without it the register convention is Watcom's) and then differs from the product by 26 instructions at `voice` (the stripped callee-pop conventions).
- The pin side at m64 needs `dso_local` on every non-internal definition and declaration (what `-fPIE` gives clang): the dumped IR has none, so `llc -relocation-model=pic` reaches globals through the GOT. Without it the pin was +1.2% (5700 against 3759 GOT/PLT relocations).
- Module set: the 126 units of `make -n -B build/hostperf/basic` in `QB_TREE=qb-canonical`, each with its own flags (31 `qbrt` units use `-std=gnu11 -w` and the `qbrt` include dirs). Instructions: every executable section, `objdump -d`, nop/pad/`int3` left out, all functions (pin and ours define the same function set).
- The pin runs LSR again on our IR (`-disable-lsr` takes 140 instructions off its `voice`); not removed here.

## Results (same IR, instructions of the object, padding left out)

| | pin | ours |
|---|--:|--:|
| m64 O2 synth.c `voice` | 15649 | 16088 |
| m64 O2 synth.c `render` | 271 | 260 |
| m32 O2 synth.c `voice` | 17374 | 17444 |
| m32 O2 synth.c `render` | 439 | 448 |
| m64 O2, 126 QB modules, pin with `dso_local` | 111151 | 111122 |
| m32 O2, 126 QB modules, ours = the product object | 129568 | 127870 |

- Per-stage LIR/MIR counts after PhiElimination put ours under the pin through the coalescer (14802 vs 15196 instructions, 1350 vs 1689 copies at m64 `voice`) and at the rewriter (18541 vs 18935). The object is still +439: the stage counts do not count the same things (the pin's include `KILL`/`IMPLICIT_DEF` and fall-through jumps), so no first-diverging stage is claimed.
- Object opcodes at m64 `voice`: reg-to-reg `mov` +84, loads +187, stores +164, `rep` +24 against `call` -24 (memcpy sites). The pin's tail merge saves 976 instructions there (`-enable-tail-merge=false`: 16625); ours saves less. Cause of the rest: unverified (spill/reload count and tail merge are the candidates; `allocate@11` and `jumps@17` are Partial).
- FixedCopies placement is not it: m64 `voice` with the pin's order (`BeforeTwoAddress`) is 16078 against 16088.

## Correction (same day)

The first totals (125171 vs 123777 at m64, 142937 vs 140381 at m32) were wrong twice. The set was 161 sources of the whole tree with one flag set and a directory per basename: 68 were not in the product build (`ui/*`, `lib/*`, `ide32`), 33 of the 126 were missing, and the `string.c`/`window.c`/`pXXX.c` pairs overwrote each other. And the m64 pin side lacked `dso_local` (above). On the 126 with their own flags: m64 pin 112464 without and 111151 with `dso_local`, ours 111122; m32 pin 129568, ours 127870 (the product object; `llrm-llc --no-midend` needs `-mstack-alignment=16`, which the driver passes, and the IR with ` cc 100N` kept: without both it read 126991, a fake -2.0%). Another worker's totals (m64 pin 108830, ours 109749; m32 -0.13%) differ from both in the absolute counts, so their basis is not mine: not reconciled. Worst modules m64: `synth` +435, `refs` +94, `suggest` +65; the m32 per-module list was read off the wrong object and is not redone. The `voice` numbers are unchanged by `dso_local` (`voice` is internal to its module).

## Fixed: indirect calls never tail-merged

`tailmerge::identical` read a call's callee from the table of names, and an indirect call has none, so two arms ending in the same `call [rbx+0x2028]` were different routines. The pin compares the operands. QB `repl.c` m64 O2 `runs_name`: 93 to 65 instructions (pin 64). QB O2 .text -128 B at m64 and at m32 (`repl` -128/-112, `using` -16 at m32). Tests: `test_blocks_ending_in_the_same_indirect_call_share_it` fails with the fix reverted.

## Tail merge against the pin (same IR, 126 modules, O2)

Instructions saved by tail merge (off/on; pin `-enable-tail-merge=false`, ours with the pass skipped): m64 pin 4324, ours 4101; m32 pin 5329, ours 5274. The gap is two functions: `voice` (pin 976, ours 689) and `exec_loop` (965 against 918); of 1984 functions ours saves more in 102 and less in 71. Measured, no difference found that applies to all targets:
- T1 (a last instruction that names a symbol is no candidate) lifted: 0 instructions at m64 and m32.
- `-tail-merge-threshold` 20..100000: `voice` unchanged, so T2 (the 150-predecessor order) is not it; `exec_loop` moves 50 on the pin only.
- The pin's `HoistCommonCode` saves 161 (m64) and 102 (m32) over the 126, block reordering 60 and 56; ours has the hoist for inserted moves only (D20 and `row82-plan.md` item 8). Not translated.
`voice` remains +439 at m64 (+152 with tail merge off on both sides, +287 from the merge). Its cause is not found.

## Fixed: addresses sunk again after the late branches

m32 `oper_f_cmp` (+2 instructions a function over the pin, the `sunkaddr` case): `cgpaddr` ran with each `abs` still a `select`, then `cgpselectarms` (CS2) and the late `selectoptimize` made them branches. The `s + 8` of the entry was now read by a store three blocks later and held in a register (`lea`, one more callee-saved register). The pin's `CodeGenPrepare` never sees those branches (isel makes them). Fix: `CgpAddrAfterBranches` runs the address step of `cgpaddr` again after them. Gate: the options price bytes or optimise for size, the target has no priced scaled index (m16's `sunk_priced` grew `sum_three` 399 to 413 B) and no conditional move (the only targets that make branches late; x86-64 with the second run was +0.6% instr:u). A first version re-ran the whole pass (+88 B on `sfm16_float_add`; `test_m32_o2_a_return_with_a_frame_teardown...` caught it); a second ran on x86-64 too.

QB 126 units, instr:u over the 14 `tools/bench` programs (median of 3, A at two paths for the A/A), after minus before:

| | m32 | m64 |
|---|--:|--:|
| O1 | -0.15% geomean (worst program +0.41%, A/A 0.34%) | 0 (identical objects) |
| O2 | -0.11% (worst program +0.30%, A/A 0.29%) | 0 (second run alone: +0.60%, `subcalls` +2.2%) |
| O3 | -0.11% (worst +0.30%, A/A 0.02%) | 0 (second run alone: +0.64%) |

Static instructions of the m32 objects: O1 -58 (+229 B), O2 -164 (-291 B), O3 -124 (+1 B). Object A/B over the sweep corpus (O2) identical on x86-64, x86-32, arm64, m16, z80, 6502, wasm and m68k. Tests: `x86_m32_address_across_late_branch.rs` fails with the second run removed (`lea esi, [ecx+8]`); `test_a_target_with_a_conditional_move_leaves_its_addresses_after_the_first_run` fails with the cmov gate removed. Deviation C1 has no switch: it says isel does the rest of `CodeGenPrepare`, and the pass already sinks, so this was ordering, not C1; nothing to drop to the pin.

## Small cases that remain (not fixed)

- m64 `string.c` `strcpy` (in `lib/`, not in the hostperf product): the pin tail-calls `memcpy` (`returned` argument), ours called and moved the result (5 vs 11 instructions). Fixed in `acb95212d9`: no change over the 126 at m32 and m64 .text, `arena_grow` +1 instruction at m64 (the pin's 49), objects of the other targets identical.
- m64 `refs.c` `path` (+47) has 33 more `lea`: isel makes `mul 24` as two leas at each use where the pin keeps one pointer.

## Not run

O1 and O3 QB bytes, instr:u, m68k object A/B (clang pin mismatch). Run: workspace `--lib` in release, wasm/z80/6502/arm64/m16/x86 object A/B for `acb95212d9`.
