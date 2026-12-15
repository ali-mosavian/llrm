> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/rangesplit.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/rangesplit.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/rangesplit.rs sha256:8dd0c5db9ecd2babd357495c3ee862337fd1a1a3fdb11d00b4949ca9a89c60fc -->

# rangesplit

A branch on a range test, `(x + c) u< n`, as two branches on `x u>= lo` and
`x u< hi`, for a target whose compare leaves its operand in place.

## How it works
InstCombine and SimplifyCFG join `lo <= x && x < hi` into one unsigned
compare of `x - lo`. Where `x` is read again after the test, the subtract
needs a copy of it (on the 6502 the accumulator holds both, so the value
goes to `x` and back); two compares leave it alone. This pass undoes the
join for the branches whose subtract feeds nothing else; the driver prices
the function with and without it and keeps the cheaper.

DEVIATE 6502-RANGE (owner 6502, exit 2027-01-14): it is not
LLVM's. The pin has the join (`foldRangeChecks`,
`SimplifyBranchOnICmpChain`) and no inverse; llvm-mos keeps the two compares
of `c >= 'a' && c <= 'z'` (k_strupper, 47 B / 412 clocks). Exit: the
target's own cost for the join in SimplifyCFG's `FoldBranchToCommonDest`,
once it can tell a branch from a value.
Renewed 2026-12-15 on k_strupper 47 B / 412 clocks (first recorded in #9836,
2026-11-14); re- measure by 2027-01-07, owner 6502.

## Runs
In the 6502 driver, per function, priced with and without the split
(`rangesplit::unmerged`).

## Example
```text
  %s = add i8 %c, -97                 %g = icmp uge i8 %c, 97
  %t = icmp ult i8 %s, 26     =>      br i1 %g, label %in, label %out
  br i1 %t, label %T, label %F      in: %l = icmp ult i8 %c, 123
                                        br i1 %l, label %T, label %F
```
