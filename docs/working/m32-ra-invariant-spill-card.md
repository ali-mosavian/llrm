# M32-RA-INVARIANT-SPILL: a loop-invariant pointer spilled across an indirect-dispatch loop (card, owner m32, due 2026-12-27)

TL;DR: QB `subcalls.bas` at m32 -O3 runs 5.8% more cycles than gcc (ours 56.3M, gcc 53.0M; A/A 0.4%, instrs -3.8%). The pin has the same spill as ours; only gcc differs. Open loss row (beat the best of gcc and clang), no pin lever known yet.

## Cause (read, tip ab1b8ed931)
- `exec_loop` (QB VM) keeps the `Session *S` live across 6 to 80 calls per handler path, with the bytecode cursor and the stack pointer.
- x86-32 has four callee-saved registers (ebx, esi, edi, ebp). The greedy allocator gives S a stack slot: every handler head reloads it, `mov 0xc(%esp),%eax; cmpb $0x0,0x3e(%eax)` (the halt check), 18 sites.
- Pin clang: the same 18 reloads from the same slot (`0xc(%esp)`). gcc: 0 reloads, S stays in `%ebx` (`mov 0x3e(%ebx),%al`); it spills other values instead (714 `%esp` references against ours 231, clang 518).
- Cycles: gcc 53.0M, ours 56.3M, pin clang 58.4M (ours beats the pin). 22.4% of ours' cycles sit in the reload at the handler head.

## Plan
1. Minimal repro: a 6-handler dispatch loop with the halt check, `clang -S` (pin) and `gcc -S`, m32 -O3. If both reproduce the split at small scale, name the heuristic the pin would need (spill weight, region split or hint) and bring it to the coordinator.
2. If the pin and gcc do not differ at small scale, the row stays `gcc-only, no pin lever`, with the asm above.
3. Any fix: general, in the allocator's weight or split code, with a counter test that fails first.
