> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/loopslots.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/loopslots.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/loopslots.rs sha256:c53d2fe8182198b04c9f676941b04b99ddef68a980d27a43cfa61d8ab607c5de -->

# loopslots

Moves a loop's invariant loads, of a spill slot or of a constant, out of
the loop to its entry edges.

## How it works
Allocation spills a value across its whole range, and reloads it in the
loop. A register whose every write inside a natural loop loads one source
the loop never writes (a spill slot, or a constant) and which nothing reads
before that load keeps one load, placed at the loop's entry edges; the
other loads of it are dropped and their values renamed to the first's.
Segment registers qualify too: this is what keeps `ES` set once ahead of a
loop of string moves (`pushw DGROUP; pop es` is a physical definition that
MachineLICM does not hoist, and the pin has no 16-bit target to say).
Loops are taken innermost first; a loop that overlaps one already taken is
skipped.

DEVIATE LS1-HOIST (owner x86-m16, exit 2026-12-31): the pin's post-RA
MachineLICM (`HoistRegionPostRA`, run by `TargetPassConfig` to "hoist
reloads / remats") moves a spill-slot reload or a constant whose register
the loop defines once, asking by register unit. Beyond it here: several
loads of one source become one, segment registers qualify, and the load
goes on the entry edges where the pin makes a preheader. Off against on,
measured 2026-12-03: clocks geomean +0.035% (Os +0.017%), 5 cells slower,
worst quicksort/c +3.6%; bench code 0; runtime +3 B; `os_bytes` 0.

## Example
A loop of two string moves sets `ES` ahead of the loop, once, not before
each move (`isel_tests::test_near_string_ops_set_es_once_and_save_none`).

## Runs
After `peephole` (spill traffic is final), before `schedule`. Always on;
loops that qualify are rewritten and others are left as they are.
`LLRM_DEBUG=traffic` prints the spill traffic by cause first.

## Needs
[`crate::backend::liveness`](liveness.md) for what each instruction writes and what is
live into the header and the exits, and the loop forest and block
frequencies from `analysis`.
