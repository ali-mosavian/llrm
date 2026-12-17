# Trial layer: two reuse layers, one memo type

Status: agreed with m68k (w9) 2026-12-17; code waits for the QB table. Owners: x86 trial layer (`driver/trial.rs`) m64; m68k hook w9.

## Rule
The trial decides (which decision to reverse, price, order, cap: per target behind `Tti`); the memo reuses (was this exact input
built already). A trial never reads a memo; no target keeps its own copy.

## Layers
- Backend lowering, below the mid-end: `backend::reuse::Memo<T, R>` (exists: x86 `assemble::memoized`, arm64, 6502). m68k joins
  it first (w9), byte-neutral, then ONE-BUILD at O1.
- Mid-end walk, above it (new, m64): the CGSCC step per SCC, the same `Memo` shape: `lowered(name, key, stands, same, make)`:
  key = printed bodies of the SCC and the headers of the functions it names, `surroundings`, settings (`InlineParams`, level,
  the trial knob); `reads` = the facts of other walk state the step read (callee use counts and deletion, `settled`,
  `PromotionIndex`, `ModuleAnalyses` facts), checked again at the take; the memoised value is the step's delta (bodies + those
  updates).

## One type, one convention
`Memo`, `Key`, `Lowered`, `without` move from `llrm-codegen::backend::reuse` to `llrm_support::memo` (it needs only the hash map
and `env_flag!`), `backend::reuse` re-exports them; `llrm-transforms` cannot depend on `llrm-codegen`. Same switches for both
layers: `LLRM_MEMO_VERIFY=1` (every take is made again and compared by `same`; a difference panics) and `LLRM_NO_REUSE=1`
(nothing is taken: the oracle a build with reuse must equal byte for byte). No new env name.

## Tests
Fixture module, N trials: the walk steps made equal the distinct inputs, not the trials; the object equals the `LLRM_NO_REUSE`
one. A test lists the walk's inputs against the key and `reads` so an input added without a key entry fails. Fail-first: the same
test with the memo bypassed shows more steps. Gate: `LLRM_MEMO_VERIFY=1` over QB 126 at m32/m64 -Os, 0 mismatches.
