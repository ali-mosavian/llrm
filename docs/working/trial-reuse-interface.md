# Trial reuse: one interface

Proposal for the m64 trial layer (`driver/trial.rs`, `llrm_transforms::trial`) and the m68k backend trials. Status: to agree with the m64 worker before code.

## Rule
The trial decides; the cache reuses. A trial names a dimension, builds the variant, prices it and keeps or puts it back. It never reads a cache itself. The cache answers "was this exact input built already" and nothing else. No target copies it.

## Interface (`llrm_transforms::trial::reuse`)
- `Reuse<V>`: `get_or_build(key: u128, build: impl FnOnce() -> V) -> V` (`V: Clone`), a hit counter and a build counter (`builds()`, `hits()`).
- Key: what the build is a pure function of, hashed by the caller with `llrm_mir::print::fingerprint(function)` plus the options that change the output (cpu, level, the dimension's switches). A key that leaves out an input is the one bug this layer can have, so:
- Assert mode (`LLRM_TRIAL_REUSE_ASSERT=1`): every hit also rebuilds and compares with `==` (`V: PartialEq + Debug`); a difference panics naming the key. The gate runs the trial tests in this mode.
- Scope: one `Reuse` per compile, owned by the trial driver and passed down; no global state (the m68k driver already clears its trial state per module).

## Consumers
- m64 (owner: the m64 worker): the mid-end walk re-run per trial. `V` = the walk's result for an SCC, key = fingerprint of the SCC's functions + the dimension.
- m68k (owner: w9): the backend lowering of a function, `lower(&module, &cut)` in `llrm-m68k/src/driver.rs` and the first build of `compile.rs`. `V` = the function's `Vec<Item>`, key = fingerprint + `Options` + cpu. The base side of every module trial, and the first build of every rewrite trial, become hits.

## Who owns what
- `Reuse` and its assert mode: the m64 worker if they already have a memo type (path to be named), else w9 writes it in `llrm-transforms/src/trial.rs` and m64 adopts it. One type either way.
- Callers' keys: each consumer.

## Test shape
A fixture module with N trials asserts `builds()` equals the number of distinct inputs (not the number of trials) and that the output bytes equal the uncached compile. Fail-first: the same test against the compile with the cache bypassed shows more builds.
