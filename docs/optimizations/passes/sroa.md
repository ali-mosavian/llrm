> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/sroa.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/sroa.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/sroa.rs sha256:2204896aecb7174d88fccd9d56dd78db2ebc6b8b323089b8d96aa43ede39cc9e -->

# sroa

`sroa-real`: scalar replacement of aggregates as LLVM's SROA does it: the
uses of an alloca are cut into slices, the slices into partitions that no
access straddles, each partition becomes an alloca of its own (or the old
one), the accesses are rewritten onto it, and what is then only loaded and
stored whole is promoted to registers. A translation of `SROA.cpp` at
d1106deb71cc (loads, stores, aggregate loads and stores, memset, memcpy and
lifetime intrinsics, phis and selects of pointers, pre-splitting).

DEVIATE, each with its reason (line numbers are SROA.cpp's):
- Two modes, as the pin's slots: `Sroa` is `sroa<preserve-cfg>`
  (`PreserveCFG`, L174: the late slot), where a select whose load is not
  speculatable, a store through a select and a store through a phi on a
  critical edge are not rewritten and the alloca is left; `SroaModifyCfg` is
  the early slots' `ModifyCFG`, which makes the blocks
  (`SplitBlockAndInsertIfThen(Else)`, `SplitBlockPredecessors`). No
  `DomTreeUpdater` either way: the analyses are dropped.
- Vector promotion (`isVectorPromotionViable` L2374, `rewriteVectorized*`
  L3451-L3637) is translated; `rewriteTreeStructuredMerge` L3002 and
  `tryCanonicalizeStructToVector` L5460 are not (`AggregateToVector` is off
  at -O2), and a vector of pointers is no candidate (`is_vector_element`).
- Calls and invokes escape a pointer whatever their attributes
  (`visitCallBase` L1402 looks at read-only, nocapture operands). Owner
  softfloat, kept because: 542 call escapes in tests/run/c + bench, none
  with a call-site nocapture, and `strlen(b)+b[0]` forwards the same as the
  pin at -Os; exit when a cell shows a missed forward, review 2026-12-10.
- Address-space casts abort; pointers in a space that is a selector and an
  offset are not converted to integers (`canConvertValue` L2057).
- Debug records (`migrateDebugInfo` L348, the migration in `splitAlloca`
  L6066): an alloca a `Declare` names is processed like any other, so `-g`
  does not change the code. One that SROA splits loses its `Declare` with
  the alloca (the variable is reported dropped), where LLVM migrates it to
  the new allocas as fragments. DEVIATE SR-G1: 2 of 448 bench C variables
  lose their location at -O1 (190 -> 188 of 437 at -O2, 205 -> 203 of 461 at
  -Os; scope bytes covered unchanged, `tools/dwarf-coverage.sh`). Exit: a
  `Declare` that carries a fragment; owner anyisa; review 2026-11-14.
- `isSafeToLoadUnconditionally` (L1655, L1840) is `dereferenceable` alone:
  an alloca or a sized argument, no alignment, no global, no "a load of it
  already dominates" proof. `mayWriteToMemory` (L1613) counts any call as a
  writer.
- `fixLoadStoreAlign` (L4180): MIR cannot rewrite a load's alignment in
  place, so the loads and stores through a rewritten phi or select keep
  theirs.
- A memset or memcpy keeps no alias metadata of its own (`setAAMetadata`); a
  memmove split to a memcpy keeps its callee (`CreateMemCpy`, L4020); a
  lifetime marker names its size, as MIR's does.
- A memset or memcpy keeps no alignment of its own (`setDestAlignment`,
  `CreateAlignedLoad`); a memmove split to a memcpy keeps its callee
  (`CreateMemCpy`, L4020); a lifetime marker names its size, as MIR's does.
- `AssumptionCache`, `DomTreeUpdater`, statistics, names that follow
  `.sroa.` suffix rules.
- Offsets are `i128` kept in `0..2^index width` after each GEP, as the
  `APInt` of `PtrUseVisitor` wraps; one past the alloca is outside it, and
  so is a negative one, which wraps to a large number.
- `IRBuilder` here makes what it is told and does not fold constants
  (`ConstantFolder`) except the splat of a constant byte; `fold` does that
  after.
- Metadata: an access keeps its metadata where the type and offset are
  unchanged, and loses it otherwise (`adjustForAccess`).

## Example
An alloca of two `i32` fields, each stored and loaded whole, becomes two
allocas and then registers:

```text
%s = alloca { i32, i32 }
store i32 1, ptr %s          ; field 0
%v = load i32, ptr %s        ; becomes the constant 1, the alloca is gone
```

## Used by
Named by `main`, `pipeline`, `pipeline_text`.
