# jpeg_single m64: what the pin's LoopVectorize buys, and the PRs to get it

Measured 2026-12-05, `instructions:u` of one run (the 2nd call in a process fails "not a JPEG", so one call per run),
O2, `setarch -R`, one dir, equal-length exe names, A/A (ours twice) = 2 instructions. Ours `target/fast` of
f0cc4622a2: 11,387,474. Pin (d1106deb71cc, `-fPIE -fcf-protection=none`): 7,274,827 (+56.5%).

## Ablation: where the pin's win sits
`#pragma clang loop vectorize(disable)` on one loop of the pin's build; `-Rpass=loop-vectorize` confirms each pragma removed
exactly its loop's remark.

| loop (jpeg_single.c) | pin plan | pin without it | worth |
|---|---|---|---|
| 135 first IDCT nest (VF 2) | cost 361 vs 271 scalar | 7,215,635 | -59 K (nothing; do not chase) |
| 143 second IDCT nest (VF 4) | 60 vs 49.5 scalar | 9,082,769 | 1,808 K |
| 163 `convert` (VF 16) | 939/16 = 58.7 vs 59.5 | 8,359,817 | 1,085 K |
| all three off | | 10,162,529 | 2,888 K |

- The brief's "two IDCT nests" is half wrong: the second mover is `convert` (163), not nest 135.
- With LV off the pin is still 1.22 M (12%) under ours: scalar codegen, no LV PR closes it (not planned here).

## Blockers, in the order a loop meets them (ours: `LLRM_DEBUG=loop-vectorize,loop-vectorize-recipes`)
1. **LV-D2** (143, 163, 9 more loops: "Control flow cannot be substituted for a select").
   Pin: `canVectorizeWithIfConvert` (LoopVectorizationLegality.cpp L1449) + `blockCanBePredicated` (L1398) admit a block
   that does not dominate the latch; `VPPredicator::createEdgeMask` (VPlanPredicator.cpp L121) / `convertPhisToBlends`
   (L354) turn the join phi into a BLEND (select by edge mask). The scalar loop is priced with the predicated block
   halved (`getPredBlockCostDivisor`, LoopVectorize.cpp L2494).
   Ours: legality admits only blocks that dominate the latch (`can_vectorize_with_if_convert`); `run` then refuses any
   multi-block loop (`loopvectorize.rs`, "needs the VPlan CFG (VP1)"). Not a VPlan: flatten in place (below).
2. **Planner gate** (143: "VF 4 not taken"): ours' LV-SPLIT `taken` (`loopvectorizeplan.rs iteration_cost`) refuses a
   `<4 x i8>` store (32 bits). The pin has no such gate (`TypeWidenVector`). `selects_sub_register_vectors()` already
   exists, true on x86-64, and only the later `fills_registers` gate reads it: make both read it.
3. **Backend**: probe (IR to `llrm-llc --no-midend`): `fptosi <4 x float>` is `CannotSelect("FpToSInt")`
   (`lower_fp_to_int` returns None for a vector; the pin's `LowerFP_TO_INT` L22157 returns `Op` via `isLegalConversion`
   L20604). `trunc <4 x i32> to <4 x i8>` selects but via the stack (13 insts; the pin packs): follow-up.
4. **163 only**: factor-3 i8 interleaved store group at VF 16, `uitofp i8`, three clamp triangles; the margin is 0.8
   cost units, so every price must match (`-debug-only=loop-vectorize` of the pin's assertions-on `opt`).
5. **135**: VF 2 is `<2 x float>` (sibling w10/legalize-v2f32) and a scalarized `i64` load (unpriced). Worth nothing: skip.

## PRs, in order
| # | PR | moves | status |
|---|---|---|---|
| A | x86-64 `fptosi/fptoui <4 x float>` selected (`cvttps2dq`), test: C `__builtin_convertvector` | no cell alone (143 would CannotSelect) | w11/fptosi-v4 (b5fd9cc725) |
| B | shared LV-D2: if-convert speculable triangles/diamonds in place (restore on failure, reusing the `narrowing` clone), the predicated scalar price is not halved (LV-D2b), one gate hook | 143: -967 K at O2 (11,387,474 to 10,420,179), 0 at O3; of 290 cells x 6 configs only this object changed (rest identical, or failing before and after) | w11/lv-d2 |
| C | generic `trunc (extract_vector_elt)` fold and `reduceBuildVecToShuffle`; x86 `lowerVECTOR_SHUFFLE` for the compaction masks (`packuswb`, `packssdw`) | 143: -350,206 at O2 (10,420,178 to 10,069,972; pin 7,274,828); the rest of the loop is `minps` and the zero select (row VEC-BV) | w11/trunc-v4i8 |
| D | 163: factor-3 interleave store, `uitofp i8`, price parity | 163: up to -1.1 M | not started; the backend comes first (findings after C) |
A before B (B alone crashes the backend on 143). The sibling's `<2 x float>` and shuffle-cost work is not needed by 143.

## Findings after C (what D needs)
- Probe: the pin's VF 16 `convert` loop (its `opt -O2` output) through `llrm-llc --no-midend` stops at "vector with no register
  class"; piece by piece, `<16 x float>` arithmetic, `uitofp <16 x i8>`, `fptosi` + `trunc <16 x i32> to <16 x i8>` and a
  `<16 x i1>` select all select. The factor-3 byte interleave does not: `Legalize(Unsupported { op: Store, ty: <48 x i8>,
  "widen store" })`, and its shuffles (`<32 x i8>` to `<48 x i8>`) are not a compaction mask, so they would be `Expand`
  (the stack). The pin's vector body is 460 instructions for 16 pixels (SSE2, no `pshufb`).
- LV refuses `convert` at the recipes: the chroma index `zext (lshr (trunc iv), s)` feeding a GEP is "a cast result used
  other than by a store or an operation" (a loop that reads the luma plane and writes two unit-stride byte arrays widens at VF 16).
  The pin replicates the chain and prices each scalarized load 207 (VF 16); the factor-3 group is 204, `uitofp` 16, `trunc`
  7, a blend 2: the plan is 939 against 16 x 59.5 = 952, a margin of 13.
- Order: (1) backend: `<48 x i8>` store legalization and `lowerV16I8Shuffle` for the interleave on SSE2 (X86V3 whole);
  (2) LV: replicate recipes for the address chain; (3) the prices recipe by recipe against `-debug-only=loop-vectorize`.

## Findings after B
- O3 (ours 11,109,343 before and after B; pin 7,487,852): the pin still widens 163, 142 and 135 there
  (`-fno-slp-vectorize` 7,526,443, `-fno-vectorize` 9,868,261): it is LoopVectorize, not SLP. Ours unrolls x 8 inside the
  y loop; the planner rejects it ("a recipe has no vector price") at a scalarized `i8` store of stride 256 and 15
  scalarized loads. O3 PR: price those scalarizations (`scalarization_overhead`), then re-measure.
- What B leaves on 143 (about 0.84 M): `trunc <4 x i32> to <4 x i8>` and the `<4 x i8>` select go through the stack (22
  instructions where the pin packs in about 6): PR C.
- LV-D2b: the scalar price of a flattened block is not halved (54 against the pin's 49.5): no other loop was newly widened in the A/B.

## Method notes
- Doubt each cause until a switch moves the count: stage 1 reports before/after for A+B and for B with the gate
  forced off.
- Pin O3 flags: add the bench's `external_flags` (no unwind tables, no stack clash) to the pin column.
