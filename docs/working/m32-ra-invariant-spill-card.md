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
