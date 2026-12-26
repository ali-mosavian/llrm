> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/invariantsink.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/invariantsink.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/invariantsink.rs sha256:349274628e4352485c21da3485928b85db65d3ac5113ed030e53255887042377 -->

# invariantsink

A value a loop's preheader computes and the loop never reads, moved to the
loop's exit: LLVM's `IndVarSimplify::sinkUnusedInvariants`.

## How it works
For a loop with one preheader and one exit block, the preheader is walked
backwards. An instruction that has no side effects, does not read memory
and has no user in the preheader or the loop (a phi's use counts at its
incoming block) moves before the first non-phi instruction of the exit. The
walk is backwards, so a chain of such values moves together.

A counter's increment that an inner loop's preheader holds is such a value:
only the outer latch reads it, and it moves there instead of living across
the inner loop.

Sinking trades the result's life across the loop for its operands' lives.
Under `InvariantSink::Guarded` a chain stays where its operands would
start to cross the loop, unless they are fewer than the results that stop;
as many move too where the target takes `ties`.

```text
 outer:  %i.next = add %i, 1           outer:  br label %inner
         br label %inner         ==>   inner:  ...
 inner:  ...                           latch:  %i.next = add %i, 1
 latch:  %go = icmp %i.next, %n                %go = icmp %i.next, %n
```

## Example
From unit test `test_an_increment_only_the_latch_reads_moves_there`.

## Used by
Named by `indvars`.
