> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/inlineprune.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/inlineprune.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/inlineprune.rs sha256:48d449e3fa5538032152a3bd06f3ac6219497f3c44c3ad941be00420036adfb5 -->

# inlineprune

`CloneAndPruneFunctionInto`
([CloneFunction.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/CloneFunction.cpp#L77)):
the callee as a call's constants leave it, so that what they kill is
neither copied nor priced nor planned.

## How it works
`specialized` takes the callee with each parameter that the call passes a
constant replaced by it, then, as the pin's clone does block by block:
every instruction a constant makes simple is replaced by what it equals
(`simplifyInstruction`), a conditional branch or switch on a constant
becomes a branch (`ConstantFoldTerminator`), the blocks the entry no longer
reaches are deleted, and a block its predecessor alone branches to joins
it. The pin does this in one walk of the blocks the entry reaches, a
folded condition deciding which successor is cloned; here the steps repeat
until nothing changes. The inliner's plan walks this body, so a nested call
in a killed arm is not planned, and `splice` copies it whole.

## Example
`@pick(i1 %w, i32 %v)` is `%w ? %v + 1 : %v * 3`; called with `true`, the
body that is copied is one `add`, not a diamond and a phi.

## Deviations
- The pin simplifies with the call's operands as they are, an instruction of
  the caller included; here only an operand that is a constant is known, so
  a branch decided by the caller's own computation (`x == x`) stays to the
  Simplify list after the splice.

## Provides
`specialized`.
