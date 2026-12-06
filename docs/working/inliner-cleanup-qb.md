# Inliner stage excess on the QB modules (2026-12-06)

TL;DR: most of the +9764 (m32) / +2436 (m64) "inliner" instructions of `pass_trace_total.py` were the pin's `CloneAndPruneFunctionInto` against our whole copy: the pin never makes what the call's constants kill, ours made it and the Simplify list removed it one stage later. Head 1 prunes the callee before it is planned and copied (m32 O2 stage +9764 to +2089, final IR unchanged). Head 2 orders a recursive component as the pin's inliner does; the 55-instruction cost gap on `expr_args` is that order. Inlining decisions agree with the pin's on 99% of the (caller, callee) pairs.

Instrument: `pass_trace_total.py` at the doc's flags (126 of 126 modules, same pre-opt IR; the `-fno-inline-recursive` run filters that word from the pin's own compile). The `inliner` row is what the splice added before any cleanup (the next stage names an "unseen" bump) against the pin's `InlinerPass` change: the size of the copy, not the decisions. Check by one function: `exec_i_ld_a1f` (m32 O2) was 103 after ours' splice and 42 after jumpthreading; the pin's is 43 after `InlinerPass`, same four calls inlined.

## Causes, separated

| hypothesis | verdict |
|---|---|
| (d) the copy: ours does not prune | verified, head 1 |
| (c) order inside a recursive component | verified, head 2: the pin's worklist takes every member's own calls first and the calls a splice brought after; `expr_args` met `var_leaf` with its own calls taken (pin cost 260) or not (ours 205) |
| (a) decisions: remark multiset (caller, callee) over 126 modules, `-pass-remarks=inline` against `LLRM_INLINE_REMARKS` | m32 O2 before: 6386 pin, 6387 ours, 45 pin-only, 46 ours-only; after head 2: 6386 / 6378, 15 and 7. m64 O2: 6366 / 6204 (bars 150 against 225, INLINE-BARS-M64, not touched) |
| recursion copies (REC-2, REC-7, oversight KEEP 12-04, owner m32-b; not touched) | `module.c` `reach`, `after`, `modu_order` (+60, +76, +115 at the stage); `-fno-inline-recursive` alone takes only 166 of the +9764 |
| (b) cleanup order after a splice | not the cause: the walk's Simplify list runs per function after its splices, as the CGSCC pipeline does |

The pin's cost of `expr_args` (260) against ours (205): the pin's own pre-inline body of `expr_args` (its dump before `InlinerPass`) through `opt -passes='print<inline-cost>'` costs 205, ours. The 55 is the calls `comp_open`, `comp_dim`, `expr_arg`, `comp_close` inlined into it (15 instructions to 25) before `var_leaf` met it.

## Head 1: the callee as the call's constants leave it (`inlineprune::specialized`)

`CloneAndPruneIntoFromInst` ([CloneFunction.cpp L708](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/CloneFunction.cpp#L708)) simplifies each instruction its constants make simple, takes a constant branch or switch, never clones the blocks that leaves dead and joins fall-through blocks. `Plan::inline` now takes the callee with each constant argument in its parameter's place and the same pruning done, and walks and copies that body: a nested call in a killed arm is not planned, priced or copied, by construction. A copy of a callee in itself keeps its unspecialized body (the recursion bounds were taken on it).

Not as the pin: an operand that is a caller instruction is not known, so a branch only the caller's own computation decides stays to the Simplify list after the splice (stage +2089 against +957 when a post-pass over the copies took those too; final IR the same). Stated in `inlineprune.rs`, no DEVIATE row.

## Numbers

Inliner stage deficit, ours minus pin (`pass_trace_total.py`), and the final IR gap, base / head 1 / head 2:

| cell | stage | final IR gap |
|---|--|--|
| m32 O2 | +9764 / +2089 / +2107 | +2351 / +2350 / +2368 |
| m32 O3 | +9466 / +1725 / +1692 | +2134 / +2133 / +2098 |
| m64 O2 | +2437 / -5010 / -4932 | -10979 / -10980 / -10902 |
| m64 O3 | +11581 / +3701 / +3719 | -1357 / -1358 / -1340 |

m64 O2 goes below the pin because its bars are lower (150 against 225): the under-inlining shows once the copies are not inflated.

`.text` bytes over the 126 QB modules (same flags), base to head 1 / head 2: m32 O2 449348, -48 / -224; m64 O2 448615, -928 / -912; m32 O3 464856, +32 / -336; m64 O3 488226, -976 / -1264. Head 1 changes synth.c only. Head 2 also changes expr.c (m32 -112, m64 O3 -112), codegen.c (-96, -64, -80), refs.c (m32 +32, m64 -96), ast.c (m32 O3 -192) and grows array.c +176 at m64 O2.

- synth.c `voice` +34 B at m32 O3 (75194 to 75228): its final IR is 15902 instructions at base and 15901 at head 2; the bytes move in the backend on the same IR. Not traced further.
- array.c `arry_copy_on` +168 B at m64 O2: head 2 inlines `arry_copy_rec` into it, which the pin does too (the m64 bar of 150 kept it out at base).

`tests/run/c`, objects of base (parent 4fce8ec774) against head 2 (md5): x86_64 O2 208 of 208 identical, O3 208 of 208, arm64 O2 205 of 205; A/A (base twice) identical in all; 35 (x86_64) and 38 (arm64) programs compile on neither side. Identical objects, so no instructions:u run was needed.

## Left

- m32 O2 stage +2107: recursion copies (module.c verified; `tree_draw` +58 and `direct_compiled` +25 not checked for recursion), `voice` +596 and `exec_loop` +771 (the caller-instruction folds above, unverified), about +10 in each of 100 functions.
- Not run: Os, m68k, z80, 6502, wasm, the full gates.
