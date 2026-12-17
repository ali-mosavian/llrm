> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/switcharms.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/switcharms.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/switcharms.rs sha256:ea6465d5602bc92b806d4fa10a62b67aa872bafc6db714076d9e9703ea575587 -->

# switcharms

`simplifyDuplicateSwitchArms`
([L8564](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/SimplifyCFG.cpp#L8564)),
`simplifySwitchWhenUMin`
([L8027](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/SimplifyCFG.cpp#L8027))
and `simplifySwitchDefaultBranch`
([L8077](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/SimplifyCFG.cpp#L8077)),
the last steps of `simplifySwitch`.

## How it works
`folded` tries the three in LLVM's order and stops at the first that
changes the switch.
1. Arms that are a jump alone to the same block, with the same phi inputs,
   are one: the switch goes to the first (`mergeIdenticalBBs`, shared with
   `sinkcommon`).
2. A switch on `umin(a, C)` loses the cases above `C`. If its default is
   unreachable and it has the case `C`, that case becomes the default and
   the switch is on `a`.
3. If the switched value is a known constant where the default runs, that
   value gets a case to the default's block and the default becomes
   unreachable.

## Example
```text
  %c = umin i16 %a, 3                      switch i16 %a, label %b3 [
  switch i16 %c, label %unreachable [        i16 0, label %b0
    i16 0, label %b0                         i16 1, label %b1 ]
    i16 1, label %b1
    i16 3, label %b3 ]
```

DEVIATE SWITCHARMS-D1 (owner midend, exit 2027-03-13): no branch weights.
Measured 2026-12-17: 0 of 201 switches in the 153 QB modules (-O0 IR) carry
`!prof`, and the corpus's one `__builtin_expect` test has no switch: an
input with weights (`__builtin_expect`, PGO) loses them here and keeps them
in the pin.

DEVIATE SWITCHARMS-D2 (owner midend, exit 2027-03-13): step 3 has no
`AssumptionCache`, so only bits the value itself fixes are known. 6
`llvm.assume` in the 153 QB modules; not ablated (an omission).

DEVIATE SWITCHARMS-D3 (owner midend, exit 2027-03-13): step 2 also removes
the replaced default edge from the phis of the old default.

## Used by
`switchopt::simplified`.
