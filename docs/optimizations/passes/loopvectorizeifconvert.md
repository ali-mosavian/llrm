> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/loopvectorizeifconvert.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/loopvectorizeifconvert.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/loopvectorizeifconvert.rs sha256:8bb8a68640c565d6886f69a0f1e4d9ea1c84286336f8996189e899a5020f8359 -->

# loopvectorizeifconvert

If-conversion of an innermost loop of several blocks into one block.

Translation: LLVM `d1106deb71cc` `VPPredicator`
([VPlanPredicator.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Vectorize/VPlanPredicator.cpp):
`createEdgeMask` L121, `createBlockInMask` L163, `convertPhisToBlends`
L354) and the legality that admits it (`canVectorizeWithIfConvert`
L1449, `blockCanBePredicated` L1398 of `LoopVectorizationLegality.cpp`).
DEVIATE LV-D2 x86-m64 2026-12-31 (exit: the VPlan CFG, VP1): the pin keeps
the blocks in its VPlan and masks them; here the loop is made one block in
the IR first (the planner takes only a single block), and put back where the
plan comes to nothing.

A block that does not dominate the latch runs on some trips only. It may be
flattened when each of its instructions can run on the other trips too
(`is_safe_to_speculate`: no memory, no trap). Each block runs before the
blocks it reaches; a phi outside the header becomes a `select` by the mask
of the edge its second value comes in on (`VPBlendRecipe`: the first value
is the default). DEVIATE LV-D2a x86-m64 2026-12-31 (exit: masked loads and
stores): a block with a load, a store or a call is not flattened. DEVIATE
LV-D2b x86-m64 2026-12-31 (exit: block frequencies in the plan): the scalar
loop's price of a flattened block is not divided by its frequency ratio
(`getPredBlockCostDivisor`, 2 for a branch nothing predicts), so the scalar
loop is priced higher than the pin's (jpeg_single's clamp: 54 against 49.5)
and a borderline loop may be widened that the pin leaves.

## Runs
Inside `loopvectorize`, before legality, on a loop that has such a block.

## Example
```text
head: ..; br %c, then, join          head: ..; %t = fptosi ..
then: %t = fptosi ..; br join   =>         %v = select %c, %t, 0
join: %v = phi [%t, then], [0, head]       br exit_or_head
```
