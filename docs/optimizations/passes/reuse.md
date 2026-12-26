> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/reuse.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/reuse.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/reuse.rs sha256:4d1a969b43a6e872b14882687f7b1359911502e380f87757cf7ff715e9f598f2 -->

# reuse

The function pipelines one compile has run, kept for the builds its trials
make.

A trial compiles the module again with one decision reversed, and most
bodies go through their pipeline as they did before. A run is taken from an
earlier build, not made again, where all it reads is the same:

- the body it starts from, every arena slot of it
  (`Function::is_the_same_as`);
- the list of passes and its options;
- the module around it as `settled::slice` numbers it (each global the body
  names: its declaration, what a callee does to memory, its summary, what
  the globals' analyses hold), those named through a constant's initializer
  among them, each by its id and name; the metadata nodes up to the last the
  body names;
- each trial switch the run read (`trial::Settings`): a run that never asked
  for a switch is the same under either setting;
- each loop it asked the trial about, and the answer (`trial::left_out`);
- each name it asked the module for, and the answer (`Declared::answers`).

What a run left besides the body is left again: the globals and nodes it
declared, the notes the driver's trials are chosen by.

Ids are compared, not text, so the builds share one numbering of types and
constants (`Context::join`): a build gets what the earlier ones interned. A
pass that drops globals renumbers the constants that name them, so there is
a numbering for each point between two such passes; an id that names another
constant than it did there (`Numbering::split`) keeps the bodies that hold
it out.

`LLRM_MEMO_VERIFY=1`: a run that would be taken is made and must come out
equal; a difference panics. `LLRM_NO_REUSE=1`: nothing is taken.

## Used by
`pipeline::Fixed`, inside `memoized`: the -Os trials of
`llrm_codegen::driver::trial` and `llrm_arm64::driver`.

## Example
A trial that keeps the calls of an `inlinehint` callee changes the callers
that had inlined it. Each other function's Simplify list is taken from the
base build.
