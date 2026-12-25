> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/constanthoisting.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/constanthoisting.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/constanthoisting.rs sha256:a8720f9dc30223be4badae88839a5351f2d1aa68653943f0c80d9adbe240c837 -->

# constanthoisting

An integer constant too costly to be an immediate is made once, where
every use can read it, as LLVM's `ConstantHoisting`.

## How it works
A translation of LLVM
[`ConstantHoisting.cpp`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/ConstantHoisting.cpp)
at d1106deb71cc. The integer constants the target prices above one
instruction (`getIntImmCostInst`, or `getIntImmCostIntrin` for an
intrinsic) are collected with their uses, a constant read through a cast
counting as read by the cast's user. They are sorted by type and value and
cut into runs where each is an `add` immediate (and an addressing-mode
offset, for a memory access) from the run's smallest. The run's base is the
constant of the greatest cumulative cost (at `optsize`, the one that leaves
most uses in range of a cheap immediate). A base with more than one use is
made as `bitcast iN C to iN` in the blocks of least total frequency that
dominate the uses, and each use is rebased: it reads the base, or
`add base, offset` made before it.

## Example
```text
 before                          after
 b0: store i64 K, ptr %p         b0: %const = bitcast i64 K to i64
 b1: store i64 K, ptr %q             store i64 %const, ptr %p
                                 b1: store i64 %const, ptr %q
```

DEVIATE 1 (exit 2027-03-31,
[`consthoist-gep`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/ConstantHoisting.cpp#L84)):
constant `gep` expressions are not hoisted. The pin's option is off by
default and a MIR operand is never a constant expression.

DEVIATE CONSTHOIST-BLOCKFREQ (owner midend, exit 2027-03-31, checked
2026-12-24, card docs/working/deviation-card-x87-unparsed-2026-12-24.md,
[`consthoist-with-block-frequency`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/ConstantHoisting.cpp#L78)):
block frequencies are always used; the option is on by default, so the
dominator-only insertion point search is not translated.

DEVIATE CONSTHOIST-OPTSIZE (owner midend, exit 2027-03-31, checked
2026-12-24, card docs/working/deviation-card-x87-unparsed-2026-12-24.md,
[`optsize`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/ConstantHoisting.cpp#L937)):
`shouldOptimizeForSize` reads the function's `optsize` or `minsize`; there
is no profile summary.

## Parity slot
None yet: the pin runs it in `addIRPasses`
([TargetPassConfig.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/TargetPassConfig.cpp#L895)),
before CodeGenPrepare, which the pipeline does not wire.

## Keeps
Blocks and edges are unchanged: dominators and loops are preserved.

## Used by
Named by `parity`, `pipeline`.
