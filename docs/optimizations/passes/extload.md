> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/extload.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/extload.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/extload.rs sha256:be5af5ab4ed367a5882ce17835fba88d33a2b31576349732896ce5759c4c1184 -->

# extload

One extending load for a narrow load and its extension: LLVM's
DAGCombiner
[`ExtendUsesToFormExtLoad`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L15365)
and
[`ExtendSetCCUses`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L15421),
as the rewrite of MIR before isel.

## How it works
For a load whose value `E = sext/zext L` is made in the same block, the
compares of `L` with a constant in that block compare `E` instead, with the
constant extended the same way; the same extension made again is `E`, and a
reader in the load's own block reads `trunc E`; any other reader leaves the
load alone. `L` is then read only by `E`, and isel selects the pair as one
`movsx`/`movzx` from memory: the compare is on the wide register, not on a
byte register that `E` must extend again.

A `zext` is not made where a signed compare reads `L` (its sign bits would
be lost). `E` is moved to just after `L`, so that it precedes the compares
it now feeds.

DEVIATE EXTLOAD-D1 (owner midend, exit 2027-03-13): done on MIR before isel,
not in the DAG: isel selects one instruction at a time (`isel/combined.rs`)
and has no combine stage. Revisit when isel gains one.

DEVIATE EXTLOAD-D2 (owner midend, exit 2027-03-13): a reader of the load
that is neither a compare with a constant in the load's block, the same
extension again nor in the load's own block (a store or a call in another
block) leaves the load alone. The pin gives it `trunc E` (`isTruncateFree`);
there the narrow value lives beside the wide one: bench/grep.nib `_main`
grew 58 B of spills. Revisit when isel can fold the trunc.

## Example
Before:

```mir
b0:
  %c = load i8, ptr %p
  %lt = icmp sgt i8 %c, 0
  %w = sext i8 %c to i16
  br i1 %lt, label %b1, label %b2
```

After:

```mir
b0:
  %c = load i8, ptr %p
  %w = sext i8 %c to i16
  %lt = icmp sgt i16 %w, 0
  br i1 %lt, label %b1, label %b2
```

From unit test `test_a_compare_of_a_loaded_byte_compares_its_extension` in
`extload_tests.rs`.

## Runs
Once per body, after `cgpaddr`, where the other passes that make the
forms isel sees run (the pin has none: its DAGCombiner does it). With
`wanted("extload")`.

## Needs
Nothing.

## Keeps
Blocks, dominators and loops.

## See also
Tests: `extload_tests.rs`. Levels: `docs/reference/levels.md`.
