> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/combine_loadstore.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/combine_loadstore.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/combine_loadstore.rs sha256:c001bc4447f3b3c6720570cde73723e0de69889997bad80859abcdfe1a233a74 -->

# combine_loadstore

InstCombine's stores and allocas: the store that cannot matter is erased,
the one that cannot execute stores poison; an alloca's count is an array
type and a zero-size alloca is one at the top of the entry block. Translated
from `visitAllocaInst`
([:509](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/InstCombine/InstCombineLoadStoreAlloca.cpp#L509)),
`simplifyAllocaArraySize` (:182) and `visitStoreInst`
([InstCombineLoadStoreAlloca.cpp:1473](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/InstCombine/InstCombineLoadStoreAlloca.cpp#L1473))
with `equivalentAddressValues` (:1452) and `canSimplifyNullStoreOrGEP`
(:1022).

## How it works
A volatile store is left alone. Otherwise the store is erased when it writes
an alloca nothing else reads (directly or through a one-use GEP), when a
store of the same type to the same address stands within the 6 instructions
before it with nothing that touches memory between (that earlier store is
erased instead), when it writes back the value just loaded from that
address, or when it stores `undef`. A store to null (or a GEP of null) in an
address space where null is not defined stores poison.

```text
store i16 1, ptr %p      ; erased
%x = add i16 %a, 1
store i16 %x, ptr %p
```

MIRROR: every check and its order, the scan of 6 and what ends it.

`mergeStoreIntoSuccessor` (:1639, called from `visitUncondBrInst`): a store
before an unconditional branch whose successor has two edges, and the
other predecessor stores the same address (last in an if/else arm, or in
the block that branches to this one: the triangle), becomes a `storemerge`
phi and one store in the successor.

Stores of two types that are bit-or-pointer castable merge: the other
store's value is cast to this store's type before the `phi`.

DEVIATE COMBINE-STORE-AAMD (owner midend, exit 2027-01-31): of the
metadata a kind both stores carry as one node is kept; two different
nodes are dropped where `AAMDNodes::merge` and `intersectAccessGroups`
build a merged node. The combine holds the module's metadata read-only
and cannot add a node.

DEVIATE 1: `unpackStoreToAggregate` and `replaceGEPIdxWithZero` are the
next slices of this file, not yet translated; `combineStoreToValueType`
has its `bitcast` case only (`likeBitCastFromVector` is not translated).

DEVIATE 2: a store to constant memory (`!isModSet(AA->getModRefInfoMask)`)
is not erased: the combine holds no alias analysis.

DEVIATE 3: a store to an `undef` pointer is not a marker that removes what
follows (`handleUnreachableFrom` is a CFG edit this pass does not make, see
the module doc of `combine`); the store stays.

DEVIATE 4: `simplifyNonNullOperand` on the pointer and the byte and
protected-field rewrites are not made (MIR has no byte type or
`llvm.protected.field.ptr`; the non-null rewrite is a later slice).

DEVIATE 5: what ends the scan of 6 is a load, a store, a call, an invoke or
a resume: MIR has no other instruction that reads memory, writes it or
throws.

DEVIATE 6 is on `replace_alloca_copied_from_constant`
(`isOnlyCopiedFromConstantMemory`; `PointerReplacer` is not needed, there
is one address space); `visitAllocSite` has DEVIATE 7 on
`alloc_site_removable`. MIR's scalar alloca has no count operand, so a
count of 1 is dropping the operand.

`visitLoadInst`'s store-to-load forwarding: a load whose value one of the 6
instructions before it in its block stored (`FindAvailableLoadedValue`) is
that value, cast to the load's type.

`combineLoadToOperationType` (:691): a load read once by a `bitcast` loads
the cast's type.

DEVIATE 8: the rest of `visitLoadInst` is not translated, and the load CSE
of `FindAvailableLoadedValue` (an earlier load of the address) is left to
GVN: the combine holds no metadata to merge (`combineMetadataForCSE`).
The alias analysis is BasicAA with its dominator tree off, not the
pipeline's chain; the stores skipped are those it proves disjoint. Exit:
the rest of `visitLoadInst`.

## Used by
`combine` (its `visit`).

## Example
The first store is overwritten before anything reads it:
```mir
store i16 1, ptr %p
store i16 2, ptr %p
```
After, one store: `store i16 2, ptr %p`.
