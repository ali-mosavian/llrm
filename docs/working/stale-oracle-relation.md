# `LLRM_CHECK_STALE`: what a held GlobalsAA result is compared with

The pin never recomputes GlobalsAA between its recompute points: it is required before the CGSCC and the module simplification pipelines (PassBuilderPipelines.cpp:997, :2284), recomputed once by `RecomputeGlobalsAAPass` before the late function passes (:1567), shrunk on a deletion (`DeletionCallbackHandle::deleted`, GlobalsModRef.cpp:207) and dropped only when a pass abandons it (sanitizers, LowerEmuTLS). Between those points the held result is stale by design.

`LLRM_CHECK_STALE` recomputes every held result after each pass that says it adds no memory operation and asserts the held result still covers it. Compared with the pin's own recompute it refuses facts the pin never sees, so the default compares with a **settled** fresh result:

- a call that touches only inaccessible memory (and may not call back into the module) reaches no global (LangRef): `llvm.assume`, `llvm.experimental.noalias.scope.decl` add nothing;
- a constant global is never written: where its address goes, and what reads it, claims nothing.

Everything else still trips: a new load or store of a tracked global, a tracked global's address escaping, a function that has come to write, a call to a declaration that lacks the attributes its library states (a new `bcmp` without them). The relation is by memory effects and `constant`, never by name.

What the relation can no longer see: a callee declared `memory(inaccessiblemem: ...)` that in fact reads or writes a named global, and a write to a global declared `constant`. Both break the attribute's or the linkage's contract (LangRef: inaccessible memory is not reachable by name; a write to constant memory is undefined). The pin takes the same word: its declaration arm reads only the attributes (GlobalsModRef.cpp:538-556) and its held result is never rechecked against a body, so it cannot see either. A wrong attribute is a frontend or declaration bug; the verifier does not check it and neither does this oracle.

`LLRM_CHECK_STALE=strict` compares with the pin's result, as before; a sweep that wants every divergence runs strict.

| Case | Strict | Default |
|---|---|---|
| `llvm.assume` added to a function | trips | covered |
| `noalias.scope.decl` added by the inliner | trips | covered |
| a constant global's address passed on (alloca of a constant replaced) | trips | covered |
| new `bcmp` declared without its attributes | trips | trips |
| a tracked global loaded, escaped, or a function that writes | trips | trips |

Tests: `globalsmodref_settled_tests.rs` (each row), `the_stale_check_compares_with_the_settled_result_and_strict_with_the_run` (the switch). Row AM-GA-1 in [above-main-rows](above-main-rows.md).
