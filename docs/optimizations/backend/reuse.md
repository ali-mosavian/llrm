> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/reuse.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/reuse.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/reuse.rs sha256:f4dae5b8c201caf166ace2f92d8c414c22e80c71229bef9a77c17e8aa7571f02 -->

# reuse

The functions one compile has lowered, kept for the builds its trials make.

A trial builds the module again with one decision reversed, and most
functions come out as they were. A function is taken from an earlier build
where every input its lowering reads is the same:

- its printed IR, header and body (`llrm_mir::print::functions`): the
  attributes, `optsize`/`minsize` and `target-features` among them;
- the headers of the defined functions it names (`text`): a call reads its
  callee's signature, attributes and linkage;
- the module around it (`llrm_mir::print::surroundings`): the data layout,
  types, variables, declarations, metadata;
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
