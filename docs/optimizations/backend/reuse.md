> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/reuse.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/reuse.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/reuse.rs sha256:04c24fd995e6b03bad91dd61dd9a2a00ac246afba3f1270389a52421a8a1c248 -->

# reuse

The functions one compile has lowered, kept for the builds its trials make.

A trial builds the module again with one decision reversed, and most
functions come out as they were. A function is taken from an earlier build
where every input its lowering reads is the same:

- its printed IR, header and body: the attributes, `optsize`/`minsize` and
  `target-features` among them;
- the headers of the defined functions it names, the variables and the
  declarations (`Texts::text`), and no other global of the module: a trial
  that adds a table or drops a declaration leaves the rest as they were;
- the metadata nodes up to the last those texts name (`llrm_mir::nodes`): a
  trial that marks a loop adds a node after them;
- the module around them (`llrm_mir::print::Parts`): the data layout, types,
  and the nodes listed by name;
- the target's settings for the build (`Key::settings`): the level and each
  trial switch the backend reads;
- each fact of another function its lowering read (a callee's written
  registers, a constant pool's state), checked again at the take.

`LLRM_MEMO_VERIFY=1`: every function a build would take is lowered again
and must come out equal; a difference panics. `LLRM_NO_REUSE=1`: nothing
is taken, what a build with reuse must give the same bytes as (a read
missed in a function's replay shows only there).

## Used by
`llrm_arm64::lowered` and `assemble::memoized` (x86), for every -Os
trial build; the 6502's `tail`.

## Example
An -Os trial that unrolls one loop of `f` changes `f`'s text alone: its
build lowers `f` again and takes every other function from the base
build. Where the new `f` writes other registers, each caller of `f` is
lowered again too: its read of them no longer stands.
