> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/reuse.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/reuse.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/reuse.rs sha256:fb7da06581bb8f13a088f47001b0f392b16f53da3c1697357ff6180106cf13b8 -->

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
- the module around them (`llrm_mir::print::around`): the data layout,
  types, metadata;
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
