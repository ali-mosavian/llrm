> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/reads.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/reads.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/reads.rs sha256:69b8c40712b784f98cc53d8545ceb0dc86f12cf778710390052e44dbcbdde7d0 -->

# reads

What the lowering of one function read of the rest of its build: the
recorded reads of `crate::backend::reuse` for the x86 backend.

## How it works
Each reader logs what it was told while a function is lowered (`logged`):
a callee's written registers, whether it takes part, whether anything calls
the function, the stack and object alignment, a callee's memory effects, the
combiner's size rule, the leaf fold's switch, and the constants pool at
entry. A function is taken from an earlier build only where every read
gives the same answer again (`Read::stands`).

## Used by
`assemble::made`, which every assembly of an -Os trial lowers through.

## Example
`f` calls `g`. A trial changes `g`'s body so it writes `cx`; `f`'s text and
`g`'s header are as they were, but `f`'s read of what `g` writes no longer
stands, so `f` is lowered again.
