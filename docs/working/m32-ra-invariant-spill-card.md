# M32-RA-INVARIANT-SPILL: Session* reloaded at the cold-handler call of an indirect-dispatch loop (card, owner m32, exit <= 2027-03-13, re-measure <= 2027-01-14)

TL;DR: QB `subcalls.bas` at m32 -O3 runs about 4% more cycles than gcc (min of 5: gcc 53.6M, ours 55.8M, pin 58.5M; load 25, noise +-3M). Ours is faster than the pin; the cause is the pin's spill weights. Open loss row. Oversight 2026-12-16: no beyond-pin RA change now.

## Cause (measured 2026-12-16, dist ab1b8ed931)
- `exec_loop` keeps ip, sp and fp in EBX, EBP, EDI. `Session *S` has the lowest spill weight of the four (46.6 against 190.4, 98.9, 109.1; `LLRM_GREEDY_DECISIONS`), is evicted from ESI by short handler temporaries (w 88 to 147), then split and spilled.
- At the cold-handler call ours reloads S (`mov 0xc(%esp),%esi`) before the stores and `push %esi`; gcc has S in `%ebx`. The callee `oper_s_ld_v` is byte-identical in both. A source tweak cannot remove the reload.
- Not an instruction-count loss: ours 218.7M instructions, gcc 227.4M. The halt-check reloads are NOT a difference: pin 20 of 22 sites reload S, gcc 23 of 25.
- Per-function cycle splits around the call are skid: only the total is firm.

## Plan
1. Re-measure cycles on a quiet box (A/A, >= 20 runs, load < 16). If the gap is inside A/A the row reads "not settled", not a loss.
2. If it holds: count the sites with the same shape (a loop-carried invariant evicted by short temporaries across a hot dispatch loop) in QB and tests/run/c at m32 and m64 (`LLRM_GREEDY_DECISIONS`, flag an argument vreg of weight >= 20 that a heavier interval of size <= 6 evicts from its register and a split follows). At least 3 independent sites: a general weight trial (identity, QB cycles at all levels); else the card stands.
3. Any fix: general, in the allocator's weight code, with a counter test that fails first.

## Note: m32 -Os cycles move with code layout (2026-12-16, no row)
- After #11738 (-8 B of m32 -Os code) QB bench m32 -Os cycles ours/best went 0.9867 to 1.1006 at identical instructions (1.0000): `intloop` +43% (53.4M to 76.2M), `int_math` +37%.
- Clean window (load 11-14, >= 20 interleaved rounds, A/A max 2.2%): 12-16 binary against the new one 0.8998; #11738 alone (emit-base against emit-head) 0.9056; m32 -O3 control 0.9971.
- `exec_loop` has the same instruction stream in both (0 differing lines with branch targets taken from the function start); it starts 8 B earlier, and the hot dispatch `jmp *table(,%eax,4)` now straddles a 64-B line (offset 0x3c, 7 B).
- `perf stat` on `intloop`, one idle core, median of 6: cycles x1.436, `op_cache_hit_miss.op_cache_miss` x2.457, `ic_tag_hit_miss.instruction_cache_miss` x1.14, indirect-branch mispredicts x1.12. A front-end layout effect on a Zen 5 host; not proven per line.
- The pin emits no -Os function alignment, and neither do we, so the luck can flip with any later size change. The table reports m32 -Os cycles as not settled.
