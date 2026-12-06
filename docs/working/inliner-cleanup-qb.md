# Inliner stage excess on the QB modules (2026-12-06)

TL;DR: most of the +9764 (m32) / +2436 (m64) "inliner" instructions of `pass_trace_total.py` were pruning booked to the wrong stage: the pin's `CloneAndPruneFunctionInto` never makes the arms a call's constants kill; ours made them and the Simplify list removed them one stage later. Pruning the copy (head 1) takes the m32 O2 stage deficit to +957; the final IR gap does not move (+2351 to +2350) and the bytes move in two modules only. Inlining decisions already agree with the pin's.

Instrument: `pass_trace_total.py` at the doc's flags (126 of 126 modules, same pre-opt IR; the `-fno-inline-recursive` runs filter that word from the pin's own compile). The `inliner` row counts what the splice added before any cleanup (the next stage names an "unseen" bump), against the pin's `InlinerPass` change; so it reads the copy's size, not the inliner's decisions. Verified by one function: `exec_i_ld_a1f` (m32 O2) is 103 after ours' splice and 42 after jumpthreading; the pin's is 43 after `InlinerPass`, with the same four calls inlined.

## Causes, separated

| hypothesis | verdict |
|---|---|
| (d) the copy: ours does not prune (`fold_entry_allocas` doc: "the Simplify list that follows does") | verified, head 1 |
| (a) decisions: remark multiset of (caller, callee) over 126 modules, `-pass-remarks=inline` against `LLRM_INLINE_REMARKS` | m32 O2: 6386 pin, 6387 ours, 45 pin-only, 46 ours-only; m32 O3: 6420 / 6419; m64 O2: 6366 / 6207 (the m64 bars 150 against 225, INLINE-BARS-M64, not touched) |
| recursion copies (REC-2, REC-7, oversight KEEP 12-04, owner m32-b; not touched) | `module.c` `reach`, `after`, `modu_order` (+60, +76, +114): the pin never copies a recursive callee; `-fno-inline-recursive` alone takes only 166 of the +9764 |
| (b) cleanup order after a splice | not the cause: the walk's Simplify list runs per function after its splices, as the CGSCC pipeline does |
| (c) callee order | not the cause: decisions agree |

The m32 O2 residual after head 1 is +957 over 126 modules: the recursion copies (module.c verified; `tree_draw` and `direct_compiled`, pin 0 and 0, ours 58 and 25 at the stage, not checked for recursion), `voice` +486 and `exec_loop` +481 (unverified), and about 20 instructions in the five callers below.

## Decision differences left (m32 O2, unverified cause)

- `expr_args` is inlined into `var_leaf` by ours at cost 205, threshold 225; the pin refuses it twice at cost 260. The callee is 25 instructions on both sides at that point, so the 55 is in the cost analysis (`inlinecost.rs`), not the body. `var_leaf` ends 60 instructions over the pin (196, 256).
- `expr.c` `fn_node`, `xfn_node`, `refs.c` `arrayarg`, `recarg` get the callee inlines the pin makes in them from `parse` and `args` in ours (45 pin-only, 46 ours-only): cause not traced (unverified: a recursive component, where the pin and ours order the members differently).
- 1226 of 4883 shared pairs differ in cost by a multiple of 5 (one instruction); none changes a verdict except the one above.

## Head 1: prune the copy (`inlineprune.rs`)

`CloneAndPruneIntoFromInst` ([CloneFunction.cpp L708](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/CloneFunction.cpp#L708)) ends with `simplifyInstruction` over the copy, `ConstantFoldTerminator`, deletion of the copy's unreachable blocks and the merge of single-predecessor fall-through blocks. `expanded_all` now does the same over the blocks that hold the copies, after the last copy and the entry merge. DEVIATE INLINE-PRUNE-LATE: the pin prunes while it clones; the plan names nested calls by their place in the callee, so the copy is made whole first, and a call in a killed arm is inlined into it and goes with it.

Inliner stage deficit, ours minus pin (`pass_trace_total.py`), before / after:

| cell | before | after | final IR gap before / after |
|---|--:|--:|--|
| m32 O2 | +9764 | +957 | +2351 / +2350 |
| m32 O3 | +9466 | +593 | +2134 / +2133 |
| m64 O2 | +2437 | -6210 | -10979 / -10989 |
| m64 O3 | +11581 | +2457 | -1357 / -1367 |

m64 O2 goes below the pin because its bars are lower (150 against 225): the masked under-inlining shows. Bytes (`.text`, 126 modules, same flags, `LLRM_NO_PRUNE` knob against head): m32 O2 -48, m32 O3 +32, m64 O2 -688, m64 O3 -944; every other module is identical; the changes are synth.c (all four) and suggest.c (m64 -96, -80). The +32 B of synth.c at m32 O3 is unexplained.

`tests/run/c`, objects of base (parent 4fce8ec774) against head, md5: x86_64 O2 208 of 208 identical, O3 208 of 208, arm64 O2 205 of 205; A/A (base twice) identical in all; 35 (x86_64) and 38 (arm64) programs compile on neither side. Identical objects, so no instructions:u run was needed.

Not run: Os (no cell: the prune is the same code, the bytes were not measured), m68k, z80, 6502, wasm, the full gates.
