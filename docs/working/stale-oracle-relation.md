# `LLRM_CHECK_STALE`: what a held GlobalsAA result is compared with

The pin never recomputes GlobalsAA between its recompute points: it is required before the CGSCC and the module simplification pipelines (PassBuilderPipelines.cpp:997, :2284), recomputed once by `RecomputeGlobalsAAPass` before the late function passes (:1567), shrunk on a deletion (`DeletionCallbackHandle::deleted`, GlobalsModRef.cpp:207) and dropped only when a pass abandons it (sanitizers, LowerEmuTLS). Between those points the held result is stale by design.

`LLRM_CHECK_STALE` recomputes every held result after each pass that says it adds no memory operation and asserts the held result still covers it. Compared with the pin's own recompute it refuses facts the pin never sees, so the default compares with a **settled** fresh result:

- a call that touches only inaccessible memory (and may not call back into the module) reaches no global (LangRef): `llvm.assume`, `llvm.experimental.noalias.scope.decl` add nothing;
- a constant global is never written: where its address goes, and what reads it, claims nothing.

Everything else still trips: a new load or store of a tracked global, a tracked global's address escaping, a function that has come to write, a call to a declaration that lacks the attributes its library states (a new `bcmp` without them). The relation is by memory effects and `constant`, never by name.

Why the default excuses them. Recomputed from scratch, the pin's declaration arm gives a declaration that is neither `readnone` nor `readonly` `ModRef`, plus `mayReadAnyGlobal` unless it only accesses argument memory (GlobalsModRef.cpp:538-556), and so it would widen a function that gained an `llvm.assume`. The pin never does that recompute between its points (above): it keeps the held result across the insertion. The default oracle compares with the result the pin would hold, so it does not demand more than the pin gives. This rests on the pin's behaviour, not on what a corpus happens to trip. Strict mode is the recompute.

Known limits of the default (the oracle cannot see them):

- A callee declared `memory(inaccessiblemem: ...)` that in fact reads or writes a named global.
- A write to a global declared `constant`.

Both break a contract (LangRef: inaccessible memory is not reachable by name; a write to constant memory is undefined). The pin's held result is never rechecked against a body either (the declaration arm reads only attributes, GlobalsModRef.cpp:538-556), so neither does ours. A wrong attribute is a frontend or declaration bug; the verifier does not check it. A sweep that wants every divergence runs strict.

`LLRM_CHECK_STALE=strict` compares with the pin's recompute, as before.

| Case | Strict | Default |
|---|---|---|
| `llvm.assume` added to a function | trips | covered |
| `noalias.scope.decl` added by the inliner | trips | covered |
| a constant global's address passed on (alloca of a constant replaced) | trips | covered |
| new `bcmp` declared without its attributes | trips | trips |
| a tracked global loaded, escaped, or a function that writes | trips | trips |

Tests: `globalsmodref_settled_tests.rs` (each row), `the_stale_check_compares_with_the_settled_result_and_strict_with_the_run` (the switch). Row AM-GA-1 in [above-main-rows](above-main-rows.md).
