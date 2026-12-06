> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/inlineprune.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/inlineprune.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/inlineprune.rs sha256:176c231677ef43138389c7d208da46857a7a9f7ef6b3c63bf66f179c874e97e0 -->

# inlineprune

The tail of `CloneAndPruneIntoFromInst`
([CloneFunction.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/CloneFunction.cpp#L708)):
the copy of a callee that the call's constants leave dead is not handed to
the Simplify list whole.

## How it works
Over the blocks the copies of one `expanded_all` stand in, in the pin's
order: every instruction a constant makes simple is replaced by what it
equals (`simplifyInstruction`), a conditional branch or switch on a
constant becomes a branch (`ConstantFoldTerminator`), the copy's blocks the
entry no longer reaches are deleted, and a block its predecessor alone
branches to joins it. The pin runs this once, after a clone that already
folded constants block by block; the copy here is made whole, so the steps
repeat until nothing changes.

## Example
`@pick(i1 %w, i32 %v)` is `%w ? %v + 1 : %v * 3`; called with `true`, the
copy is one `add`, not a diamond and a phi.

## Deviations
- DEVIATE INLINE-PRUNE-LATE midend 2026-12-31: the pin prunes while it
  clones, so a call in an arm the constants kill is never copied or priced;
  the inliner's plan names a nested call by its place in the callee and
  counts its size and frame, so the copy is made whole and pruned after. A
  call of a pruned arm was inlined into it and goes with it. Exit: the plan
  prunes the callee as it walks it.

## Provides
`pruned`.
