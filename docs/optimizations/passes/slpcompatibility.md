> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/slpcompatibility.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/slpcompatibility.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/slpcompatibility.rs sha256:e02a7b7153f0bfac614e13f3e05295ddfa788bb3f127853d5d84167ad687d6b0 -->

# slpcompatibility

`SLPCompatibilityAnalysis`: whether the scalars of a bundle are one
operation, each written as the operation it stands in for.

## How it works
An operation with a constant can be another one: `x << 3` is `x * 8`, `x -
5` is `x + -5`, and `x | 0` is any operation with its identity.
`Side` keeps the operations every lane so far can be, and those a lane is
already (`BinOpSameOpcodeHelper`): the bundle's operation must be both, for
no operation is made that no lane has. A lane that shares none of them
starts the one alternate operation a bundle may take. An integer compare is
exchanged the same way (`compare_forms`, `CmpSamePredicateHelper`):
`x == 0` is `x <u 1`. `converted` and `compared` are the operands of a
lane written as the bundle's operation, `converted_flags` the flags that
survive it.

DEVIATE SLP9 (owner midend, exit 2027-03-31): a `sub` that only compares
with zero, `abs` or `fabs` read is not commutative here (`isCommutative`),
so its constant left operand is not exchanged. Exit: port it with
`VLOperands`' use of the same rule.

## Runs
Under `slptree` and `slplookahead`, for each bundle and each pair of
operands they match.

## Used by
`slptree`, `slplookahead`.

## Example
Three products and a shift are one product:

```text
[a * 3, b * 5, c << 2, d * 7]  =>  mul <4 x i32> [a, b, c, d], [3, 5, 4, 7]
```
