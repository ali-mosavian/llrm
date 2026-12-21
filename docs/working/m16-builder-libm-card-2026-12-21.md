# The DAG builder misses `_sqrt` at m16

- Owner: x87. Opened 2026-12-21. Decide by 2027-01-14.
- Shape: `SelectionDAGBuilder::visitCall` turns a call of `sqrt`, `sin`, `cos` and the other routines of `float_libcall` into a node (`fsqrt` on x87). At m16 the call is `_sqrt` and stays a call.
- Cause: `library_for` in `crates/codegen/llrm-codegen/src/backend/selectiondag/builder/mathops.rs` builds a generic table by pointer width, not the target's library, so it reads no `Decoration`.
- Fix to make: the builder takes the target's `TargetLibraryInfo`, as the optimizer's passes do.
- Moot under `-ffreestanding` ("no-builtins"), which every m16 row sets; it matters to a hosted m16 build.
