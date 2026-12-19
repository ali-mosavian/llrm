# QB m64 -O3: two gaps against gcc, closed as cards

Instructions:u, one cwd, `setarch -R`, A/A 0. No hook was built for either.

## single.bas: 156.73M vs gcc 149.20M (+4.8%)

- Gap is one handler, `sngl_cmp` in `exec_loop`: gcc keeps `test; js` branches, we emit `cmovns`.
- The pin's clang on `src/core/vm/exec.c` emits 15 `cmovns` and 3 `js`; ours 16 and 3; gcc 0 and 20. Same as the pin.
- gcc's choice is the RTL if-conversion budget of the whole block (`noce_*`, chained selects against `branch_cost`), late on RTL. It is not an arm-cost rule on one select.
- `X86CmovConversion` cannot fire: the dispatch has no natural loop and no loads. `SelectOptimize` is ported (`selectoptimize.rs`) but the pin's llc leaves it off.
- A "cheap-arm select stays a branch" hook would be fitted to this cell and loses where gcc cmovs a single key. The general lever is a translation of gcc's ifcvt, a pass outside the pin: not scheduled.

## A QB bench program: 141.39M vs gcc 121.41M (+16.5%)

- `exec_loop` 59.05M vs 58.05M and `dubl_fn` 29.5M vs 30.0M: no gap.
- The gap is a 3-argument switch function in a QB module, a 7-case switch called with `dbl=false` and `dbl=true`. gcc inlines it into both callers; we keep it out of line (22.5M plus the call). The pin's clang keeps it out of line too.
- FunctionSpecializer sees savings 6 of 37 (16%) per call, under the pin's 20% bar (`min-codesize-savings`).
- Variants measured with a temporary env, one binary on/off, none kept:
  - Bar 20% -> 0: the QB bench program -12.0% (124.39M), but QB host bytes +7.1% (`.text+.rodata+.data`, 126 objects, 580,923 -> 621,980), 32 of 287 C cells change at O3 (+12.4% bytes, 6 cells worse: bintree +0.70%, vla_callee_constant +0.63%, loop_fusion +0.55%). Rejected.
  - Bar relaxed only when the original ends dead (local, not address-taken, every call redirected, clones no bigger than the original): refuses the switch function (two clones of 31 against an original of 37); C cells byte-identical, QB 3 of 150 modules differ by -48 B in total. Does nothing for the QB bench program.
- Cause: the pin's 20% bar, plus two clones costing more than the one original. Only inlining removes it.

## SLP min-bitwidth (`computeMinimumValueSizes`): no cell owned

- The pin's extra byte/word SIMD in `memfuncs_runtime`, `memory_expansion`, `early_exit_index` and `stft_fixed` was in its IR before SLP ran (82, 4,588, 13 and 26 integer vector ops, SLP-new 0): LoopVectorize, not SLP.
