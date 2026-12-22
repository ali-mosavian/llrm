> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/trial.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/trial.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/trial.rs sha256:a2a73c600181b55396bc46fd7b3e46502622421fc284c650895af19919e0b9f4 -->

# trial

The state a target's driver and a pass share for a trial compile: the module
is compiled again with one decision of the pass reversed, and the driver
keeps whichever result it prices smaller or cheaper. Two trials use it,
UNROLL-TRIAL and ROTATION-TRIAL.

DEVIATE UNROLL-TRIAL (beyond the pin; owner 6502, exit 2026-12-31): the
state the target's driver and the pass share for a trial unroll.

The pin decides a full unroll by a threshold and by what the loop's own
body folds (`analyzeLoopUnrollCost`, at most ten trips). A loop whose
copies fold the loads of a later loop (an array filled by one loop and read
by the next) is seen by neither: the pin unrolls it only because its
threshold is large in its own units. Here the pass notes that it refused a
loop the target's trial size admits; the driver then compiles the program
again with every loop under that size unrolled and keeps whichever
assembly it prices cheaper.

The trial compile keeps the unroll's own order: the pass revisits the loops
it made (`Run::revisit`) and `indvars` follows on them after the chain
(`PerLoop::trial_follow`), where the compile outside a trial runs the loop
pass manager's worklist (new sibling loops run the chain before the loops
waiting, as the pin's `addSiblingLoops`). On the worklist the trial left
rotate_small's 3 x 16 nest rolled at -O2 (766 B, 74,626 clocks against 80 B,
693). That order goes with the trial's exit.

## Example
A loop the pass refused to unroll is noted; the driver compiles again with
it unrolled and keeps the cheaper assembly.

```text
pass:   loop refused by the threshold -> noted (ELIGIBLE)
driver: compile 1 (loop kept) vs compile 2 (loop unrolled)
        -> keeps whichever assembly it prices cheaper
```

## Used by
Named by `assemble`, `inlinecost`, `jumpthreading`, `llc`, `looprotate`, `loopunrollpass`, `lsr_pass`, `pipeline`, `price`, `process`, `reuse`, `simpleloopunswitch`, `switchlookup`, `trialrun`, `tti`, `walk`.
