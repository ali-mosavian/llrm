> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/switchreduce.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/switchreduce.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/switchreduce.rs sha256:8023c5e3bf60c1a53d45f5833dde3eef3d68225371bb36490f4ee019f2683fba -->

# switchreduce

A sparse `switch` made dense: LLVM's
[`reduceSwitchRange`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/SimplifyCFG.cpp#L7925),
a step of `simplifySwitch`
([L8591](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/SimplifyCFG.cpp#L8591)),
with `isSwitchDense`
([L7367](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/SimplifyCFG.cpp#L7367))
and `getDenseSwitchRangeReductionShift`
([L7390](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/SimplifyCFG.cpp#L7390)).

## How it works
With four or more cases on a legal integer of at most 64 bits, and the
sorted case values not already dense (`isSwitchDense`: 10% of the range
used, 40% at `optsize`), find a base and a shift that make them dense:
base 0 if dense at the optsize threshold, else the smallest case.

## Example
```text
  switch i32 %x [ 5, 9, 13, 17 ]    %s = sub i32 %x, 5
                                ==> %r = call i32 @llvm.fshl.i32(i32 %s, i32 %s, i32 30)
                                    switch i32 %r [ 0, 1, 2, 3 ]
```

A rotate right by the shift puts the bits shifted off in the top, so a
value that did not divide cleanly is large and takes the default.

DEVIATE SWITCHREDUCE-D1 (owner midend, exit 2027-03-13): no branch weights
(the pin keeps the switch's own). Measured 2026-12-17: 0 of 201 switches in
the 153 QB modules (-O0 IR) carry `!prof`, and the corpus's one
`__builtin_expect` test has no switch: an input with weights
(`__builtin_expect`, PGO) loses them here and keeps them in the pin.

## Used by
`switchopt::simplified`.
