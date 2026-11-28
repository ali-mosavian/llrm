> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/cgpunmerge.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/cgpunmerge.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/cgpunmerge.rs sha256:cf2f5df6fbec7451c941a7da610dcd4b3a54e3d61d42585e9d83467aa1b9a5a7 -->

# cgpunmerge

CodeGenPrepare's `tryUnmergingGEPsAcrossIndirectBr`: a pointer that is
live across the edges of an `indirectbr` only to be offset again in the
successors is read through the offset pointer that is already live there.
[CodeGenPrepare.cpp#L8771](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/CodeGenPrepare.cpp#L8771)

## How it works
In a block that ends in an `indirectbr`, `%g = gep %p, C` of one constant
index, read past the block, keeps `%p` from dying there only if `%p` has
readers past the block too. When every such reader is `gep %p, U` of one
constant index of the same element and index types, each becomes
`gep %g, U - C` and `%p` is no longer live on the edges. Each constant
must cost at most a basic instruction to make (`getIntImmCost`).

## Runs
In `cgpaddr`'s run, before addresses are sunk. A target that expands its
`indirectbr` has done so before (`IndirectBrExpand`, as the pin's
`addIRPasses`).

## Example
A computed-goto dispatch: the handlers read the operand after the opcode.

```text
d: %n = gep i8, %pc, 4          d: %n = gep i8, %pc, 4
   indirectbr ...                  indirectbr ...
h: %a = gep i8, %pc, 8      =>  h: %a = gep i8, %n, 4
```
