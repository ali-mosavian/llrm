> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/mcp.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/mcp.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/mcp.rs sha256:caff41efdc129eaf10f490a8c2e8c8d78101616bbf9e367b4d280519c75139f5 -->

# mcp

LLVM's `MachineCopyPropagation` over one block, generic over the
instructions a target gives it (`Block`).

## How it works
Each block is walked twice and alone, backward then forward, with a
tracker keyed by register units (a set of units is a `Mask`). The tracker
knows, per unit, the copy that last defined it, whether that copy is still
available (neither side written since), the units it defines, and the
instructions that read a copy's source (`src_users`).

Forward (`forwardCopyPropagateBlock`): a copy that repeats an available one
(`ax = bx ... bx = ax` too) is dropped; a read of a copy's destination
reads its source instead; a copy whose destination is read by nothing
before the block ends and is not live out is dead and erased.
Backward (`backwardCopyPropagateBlock`): a copy whose source dies there
(`Y = op ...; Z = Y`) moves into the producer: the producer writes Z, and
the reads of Y between them read Z.

A target answers what each instruction reads and writes, which operands
name which register, and whether a renamed instruction is still one; the
walks are the same for every target.

## Example
```text
  forward:  mov x9, x0; ldrb w8, [x9]   ==>  ldrb w8, [x0]   (x9 read by nothing else)
  backward: add x9, x1, x2; mov x0, x9  ==>  add x0, x1, x2  (x9 dies at the copy)
```

## See also
LLVM `MachineCopyPropagation`
(https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineCopyPropagation.cpp)

## Used by
Named by `machinecp`.
