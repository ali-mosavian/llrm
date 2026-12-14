# arm64 `atomicrmw nand` as the pin's `ldaxr`/`stlxr` loop (card, 2026-12-13)

TL;DR: arm64 expands `nand` to a `casal` loop at every level; the pin does so only at -O0 and uses an `ldaxr`/`stlxr` loop from -O1. Owner arm64, exit 2027-01-31. Row `A64-NAND-CAS` in `docs/working/above-main-rows.md`.

## What blocks the pin's loop
- No exclusive-access lowering: no `llvm.aarch64.ldaxr`/`stlxr` in `llrm-mir` intrinsics, no DAG node or selection of `LDAXR*`/`STLXR*`.
- `llrm-transforms::atomicexpand` has `expandAtomicRMWToCmpXchg` only, not `expandAtomicOpToLLSC` and the target's `emitLoadLinked`/`emitStoreConditional`.

## What removes it
1. MIR intrinsics `llvm.aarch64.ldaxr`/`ldxr`/`stlxr`/`stxr` with `elementtype`, and their DAG nodes selected from the pin's patterns.
2. A Machine hook for the expansion kind (`shouldExpandAtomicRMWInIR`): LLSC from -O1, compare-exchange at -O0; `expandAtomicOpToLLSC` in the shared pass.
3. Fail-first: `fetch_nand` at -O1 is the pin's 7 instructions; the row is deleted.

## Numbers
- Corpus units with `nand`: 1 of 473 (the 378 C files and 95 QB units, pin IR at -O2): `tests/run/c/atomic_rmw_loop.c`; none in QB.
- One uncontended `fetch_nand`, i32, -O1, executed instructions under qemu: pin 7, ours 11 (+4); 28 B against 44 B.
