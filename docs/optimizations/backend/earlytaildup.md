> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/earlytaildup.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/earlytaildup.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/earlytaildup.rs sha256:a89b7942f81e62c4f2d0ccf6c07a632208f73ce94bc9eb689119c0fd8e4a269f -->

# earlytaildup

Which blocks early tail duplication may copy, and into which predecessors:
`shouldTailDuplicate`, `isSimpleBB`, `canCompletelyDuplicateBB` and
`canTailDuplicate` of
[TailDuplicator.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/TailDuplicator.cpp)
with `PreRegAlloc` set and `LayoutMode` clear.

## How it works
A block is a candidate when it cannot fall through (a jump to the block
laid out next is a fall-through: the pin's selection emits none), is no
single-block loop,
holds at most two instructions counting its jump (one at `-Os`; twenty if it
ends in an indirect jump), and none of them is a call, a return or not
duplicable. A block with more than 16 predecessors and more than 16
successors is out when it or a successor has a phi. Past those, an indirect
jump or a block of one jump is taken as it is; any other block only if every
predecessor goes to it alone, by a jump with no condition
(`canCompletelyDuplicateBB`).

```text
  b1: ... jmp b3        b1: ... <b3's instructions> jmp b4      (b3 has two
  b2: ... jmp b3   ==>  b2: ... <b3's instructions> jmp b4       instructions
  b3: x; jmp b4         b3 is gone when nothing else reaches it)  or fewer)
```

`tail_duplicate` is `tailDuplicate` and `tailDuplicateAndUpdate`: each
predecessor that goes to the tail alone loses its jump to it and takes a
copy of its instructions (values the tail defines are new in each copy; a
phi of the tail is what it reads from that predecessor), the successors'
phis read from the predecessor what they read from the tail
(`updateSuccessorsPHIs`), a value the tail defined and others read is
defined again in each copy (the SSA update), the tail's edge odds move to
the predecessor, and the tail goes when nothing reaches it. A block with
more than 16 predecessors and more than 16 successors that has a phi, or
whose successor has one, stays: an interpreter's dispatch is copied after
allocation (`latetaildup`).

DEVIATE ET3 (no number): LIR blocks end in explicit jumps, so the pin's
predecessor that falls through into the tail is the one that jumps to it
from the block just before it; it is left for last and takes the copy only
when it is the tail's one predecessor left (the pin's merge into the
previous block), which has the same result.

DEVIATE ET2 (no number): a block's instructions are not duplicable here if
one says so (`Insn::not_duplicable`, the pin's `isNotDuplicable`) or they
carry a group, a barrier or data (the placement's version adds a call's
record and a symbol, which only exist after allocation); the pin's
`isConvergent` has no counterpart. LIR has no
`INLINEASM_BR`, EH pads or subregister phi operands, so those tests are not
made.

DEVIATE ET4 (owner arm64, exit 2027-01-14; row TAILDUP-INDIRECT-OS): under
the function's optsize a block ending in an indirect jump keeps the size
limit of one instruction. The pin raises it to `TailDupIndirectBranchSize`
(20) before allocation whatever the size (TailDuplicator.cpp L582-L609), a
speed rule for branch prediction; at -Os bytes decide (computed_goto -Os
arm64: 296 B kept, 348 B copied). Renewed 2026-12-15: computed_goto -Os
arm64 is 65 instructions, 392 B of text here and 98, 580 B from the pin.
Recorded measure: those two counts; re-measure by 2027-01-07, owner arm64.

## Example
The unit tests: a join of two arms with one `mov` is a candidate;
the same block with a call, or with two, is not.

## Used by
`flow::machine_with`, first of the machine phases.
