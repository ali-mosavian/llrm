> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/lftr.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/lftr.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/lftr.rs sha256:c45e5a77c1b73c7038de1428b874a7e7c6e89de648ab2eec1d6cd4e6b5747bb6 -->

# lftr

A loop's exit test is rewritten to compare a counter with the value it has
when the loop's trip count is spent. LLVM's `linearFunctionTestReplace` and
its kin (`IndVarSimplify.cpp`).

## How it works
For each loop, innermost first, and each exiting block that ends in a
conditional branch and belongs to the loop itself:

- `needsLFTR`: the test is not already `==`/`!=` of a simple counter with a
  loop-invariant value.
- The block's exact exit count is known, is not zero, is cheap to expand
  (`isHighCostExpansion`, `Tti::cheap_expansion_budget`) and is safe to
  expand.
- `FindLoopCounter` picks a header phi that is a counter (a unit stride, or
  a constant one that cannot wrap where the target sets
  `Tuning::lftr_any_stride`: DEVIATE LFTR1) at least as wide as the count,
  with a concrete start, preferring one that counts from zero or is wider,
  and not one that only this test keeps alive.
- `genLoopLimit` writes the counter's value after the count (a post-inc
  value where the test is in the latch) before the branch, and the branch
  tests `counter != limit` (`==` where the loop is left on true). A counter
  wider than the count is compared by a truncation, or the limit is extended
  (`wide.trip.count`) where that equals it.

The test it replaces is left to `dead`.

DEVIATE LFTR-SPARE (6502): a test already `==` or `!=` whose counter only
the test reads moves to another counter of the loop: `i == 4` becomes
`offset == 16`, and `i` dies.

DEVIATE LFTR1 (owner anyisa; review 2026-12-20; `Tuning::lftr_any_stride`,
x86 m16/m32/m64, arm64, m68k and z80; the pin's `isLoopCounter`
(IndVarSimplify.cpp#L913, `m_scev_One`) takes a step of one): a loop that
steps by two, `for (o = 0; o <= 3998; o += 2)`, kept `ult` for the pin's
LSR, which turns only equality tests into zero-ending counters. A step that
cannot wrap reaches `start + count * step` exactly, so `!=` holds on the
trip the original test ended (gcc's `iv_elimination_compare` relies on the
same). Removing it was tried 2026-11-09 and is worse on x86: m64 jpeg_single
+16 B (O1, O2, O3), m16 jpeg_fixed/single +4 B (all four levels), m32
heapsort +1.8% clk, ld_horner +2.7%, with idioms -16 B and x_idioms -455 clk
the only gains; other targets get the pin. A wider counter with a step other
than one is skipped (wasm32 `idioms` +77 B at -O2: a `trunc` and mask the
narrow test never paid). Fail-first tests:
strides 2, 3, 4, 8 and -2 in `lftr_tests.rs` with the knob on, and the
pin's refusal with it off.

## Example
`for (i = 0; i < n; i++)` with `n` an `i32`: the test `i slt n` becomes
`%exitcond = icmp ne i32 %i.next, %n` in the latch.

## Used by
[`crate::indvars`](indvars.md) runs `replaced` after the exit steps, as
`IndVarSimplify::run` does.

## See also
`linearFunctionTestReplace`, `FindLoopCounter`, `genLoopLimit`,
`needsLFTR`, `docs/architecture/scev-port.md`.
