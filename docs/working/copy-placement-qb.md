# Backend copy placement on QB code (2026-12-06)

TL;DR: on the same IR the QB backend is not behind the pin at the coalescer: m64 O2 over 147 modules ours is 1.1% under the pin, and the +634 "Coalescer" gap of the pass trace does not reproduce. What is left is `voice` (m64 +439 instr, +2.8%; m32 +70, +0.4%). One real cause found and fixed: tail merge never merged indirect calls.

## Instrument (verified)

The pass trace (`pass-trace-qb.md`) compares ours' LIR with the pin's MIR from different IR: ours' IR is +5.1% (m64) and +1.9% (m32) over the pin's at `voice`, so "ours over the pin at Coalescer" mostly measures the IR. Same-IR method:

- ours: `llrm-cc --dump D` writes the IR the backend takes (`D/NN-constmerge.ll`, the last stage).
- pin: the same file through `llc -O2` (m64: `-relocation-model=pic`; m32: `-mcpu=i486`), after dropping what the pin does not parse (`cc 100N`, `llrm-*` and `"llrm.*"` attributes, `nearcode`).
- ours on that file: `llrm-llc -m64 --no-midend`. At m64 its object equals the product's byte for byte (voice 16088, module 18050 instructions), so the `--no-midend` void warning does not apply. At m32 it needs `-mabi=sysv` (without it the register convention is Watcom's) and then differs from the product by 26 instructions at `voice` (the stripped callee-pop conventions).
- The pin runs LSR again on our IR (`-disable-lsr` takes 140 instructions off its `voice`); not removed here.

## Results (same IR, instructions of the object, padding left out)

| | pin | ours |
|---|--:|--:|
| m64 O2 synth.c `voice` | 15649 | 16088 |
| m64 O2 synth.c `render` | 271 | 260 |
| m32 O2 synth.c `voice` | 17374 | 17444 |
| m32 O2 synth.c `render` | 439 | 448 |
| m64 O2, 147 QB modules | 125171 | 123777 |
| m32 O2, 146 QB modules (sysv, stripped IR) | 142937 | 140381 |

- Per-stage LIR/MIR counts after PhiElimination put ours under the pin through the coalescer (14802 vs 15196 instructions, 1350 vs 1689 copies at m64 `voice`) and at the rewriter (18541 vs 18935). The object is still +439: the stage counts do not count the same things (the pin's include `KILL`/`IMPLICIT_DEF` and fall-through jumps), so no first-diverging stage is claimed.
- Object opcodes at m64 `voice`: reg-to-reg `mov` +84, loads +187, stores +164, `rep` +24 against `call` -24 (memcpy sites). The pin's tail merge saves 976 instructions there (`-enable-tail-merge=false`: 16625); ours saves less. Cause of the rest: unverified (spill/reload count and tail merge are the candidates; `allocate@11` and `jumps@17` are Partial).
- FixedCopies placement is not it: m64 `voice` with the pin's order (`BeforeTwoAddress`) is 16078 against 16088.

## Fixed: indirect calls never tail-merged

`tailmerge::identical` read a call's callee from the table of names, and an indirect call has none, so two arms ending in the same `call [rbx+0x2028]` were different routines. The pin compares the operands. QB `repl.c` m64 O2 `runs_name`: 93 to 65 instructions (pin 64). QB O2 .text -128 B at m64 and at m32 (`repl` -128/-112, `using` -16 at m32). Tests: `test_blocks_ending_in_the_same_indirect_call_share_it` fails with the fix reverted.

## Small cases that remain (not fixed)

- m64 `string.c` `strcpy`: the pin tail-calls `memcpy` (`returned` argument), ours calls and moves the result (5 vs 11 instructions).
- m64 `refs.c` `path` (+47) has 33 more `lea`: isel makes `mul 24` as two leas at each use where the pin keeps one pointer.
- m32 `oper_f_cmp_*` (+10, +27%): the pin's CodeGenPrepare sinks a `gep` into its use block (`sunkaddr`), ours holds it in a register (`cgpaddr` DEVIATE C1).

## Not run

O1 and O3 QB bytes, instr:u, m68k and wasm object A/B, the other implementer libs.
