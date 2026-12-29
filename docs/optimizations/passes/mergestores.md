> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/mergestores.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/mergestores.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/mergestores.rs sha256:eeb7cf17a34ea373c3d1d9ae30053b7adb21380abf6a6526606594d09caddb05 -->

# mergestores

Adjacent stores become wider ones: LLVM's
`DAGCombiner::mergeConsecutiveStores` for stores of constants
(`tryStoreMergeOfConstants`, `merged_constants`) and of loaded values
(`tryStoreMergeOfLoads`, `merged_copies`).

## How it works
Constants: stores of integer constants to adjacent cells of one object are
one store of their bytes, in the target's byte order, when the bytes are a
legal integer (`getConsecutiveStores` finds the run of cells of one width,
the widest legal prefix is taken, and a store made is a candidate again, so
a byte pair and a word beside it become a dword). A load of any of the
cells, another store, a call or a volatile store ends the span; stores that
overlap leave the object alone.

Loads:
In straight-line code, a store of a value another instruction loaded, the
only use of that load, is a copy of a cell. Copies of adjacent cells to
adjacent cells, `a[0] = b[0]; a[1] = b[1]`, are one wider load and one wider
store when the bytes they make are a legal integer (`getConsecutiveStores`
finds the run, the widest legal prefix is taken, the rest is tried again):

```text
  %x = load i16, ptr %b            %w = load i32, ptr %b
  store i16 %x, ptr %a      =>     store i32 %w, ptr %a
  %y = load i16, ptr %b2
  store i16 %y, ptr %a2
```

Between the first and the last of the copies of a span nothing else may
touch memory (a call, a store of anything else, a load whose value goes
elsewhere ends the span), and no object may be read in the span that is also
written in it, so the wider load and store can stand anywhere among the
narrow ones. The wider load goes before the load of the lowest address and
the wider store before the last of the narrow stores.

DEVIATE M1-MERGESTORES (owner x86-m64, exit 2027-02-15): the pin widens
stores in the DAG, not the mid-end, and finds candidates through a shared
chain root and checks cycles through operands (`getStoreMergeCandidates`,
`checkMergeStoreCandidatesForDependencies`); MIR has no chains, so a span of
straight-line code with no other memory operation, in objects that are told
apart (`MemRef::object`), is the same fact. A target whose backend merges
(`Tti::stores_merge_in_backend`: x86 m64 and m32) leaves the stores narrow
here, as the pin's IR is. The pass stays where the DAG's merge is worse
(row M1-MERGESTORES: m16 Os +208 B without it).

DEVIATE M3 (pinned by `constants_that_cannot_be_one_wider_store_are_kept`):
a wider constant store starts at a multiple of its size, unless the target
says an unaligned one is fast (`Tti::merges_unaligned_stores`, AArch64:
`allowsMisalignedMemoryAccesses`). Exit 11-12: the other targets' answers.

DEVIATE M4 (rows, `sum_three -Os`): tuned for size, a merge is made only
where the one store is no more code bytes than the ones it replaces, a
constant stored more than once being held in a register (a dword immediate
with its operand-size prefix in 16-bit code is more than two register
stores). LLVM has no such price.

DEVIATE M2 (no number): no vector types, no rotate of a reversed pair, no
truncating store; the target has none of them for integers here
(`TLI.isTypeLegal` is `largest_legal_integer`), and a load or store of
any alignment is fast on x86.

## Example
A struct of two words copied field by field in 16-bit code is a dword load
and a dword store.

## Runs
In `Merge`, after the scalar passes have settled.

## Used by
The `merge@818` slot of `pipeline`.
