> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/slptree.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/slptree.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/slptree.rs sha256:0fbcdfc17748ef96a7a433afd54467111fc488946acc16673bae5bc68bbc5d80 -->

# slptree

`SLPVectorizer`'s tree: a window of consecutive stores, and the loads,
arithmetic, casts, compares, selects and `llvm.fmuladd` calls that make
their values, become vector code when the cost model says the vectors are
cheaper.

## How it works
`BoUpSLP::buildTree` (l.12052 `buildTreeRec`) starts from the stores' values
and goes up the operands, one entry for each bundle of one lane per store:
the bundle of loads of consecutive cells, of one binary operation, one cast,
one compare, one select, one `fneg`, one `llvm.fmuladd`, or of extracts of
the lanes of one vector (that vector is the bundle), each lane written as
the bundle's operation where it is another (`slpcompatibility`); a bundle
that is none of these (constants, one value in every lane, anything else) is a gather,
the vector built from its scalars. A bundle that repeats a lane is made once
over the distinct lanes and read through a shuffle (`slpgather`). The
operands of a commutative operation are put in the order that makes the
bundles alike (`VLOperands::reorder`, [`crate::slplookahead`](slplookahead.md)).
`getTreeCost` (l.19795) adds each entry's vector cost less its scalar ones
(`getEntryCost` l.16168) and, for each scalar the tree does not use, the
extract of its lane; the tree is taken below the `slp-threshold` of 0.
`vectorizeTree` makes each bundle's vector after its last scalar, and the
vector store at the last store.

DEVIATE SLP1 midend 2027-03-13 (closes with row SLP1, which documents the
gaps and the census): the tree has no reordered or reversed loads, no
alternate-opcode or gather-of-loads entries. A scalar the tree uses as a
gather lane makes a seed, insert or reduction tree not form; in a store tree
its lane is read through the extract of its vector, and in a tree of phis
the lanes of one bundle are a shuffle of its vector. An external user placed
before its bundle's last scalar is moved after the bundle (`slpschedule`),
as `BlockScheduling` does.

DEVIATE SLP3 midend 2027-03-13 cost +3 Ir matmul O3 x86_64 (e65cec65bb
2026-12-20; re-measure by 2027-01-14) (closes with row SLP3):
`slpschedule`'s memory edges are the order of the writes, with no alias
analysis (`calculateDependencies`, `isAliased`), and the copyable elements
of `buildInstructionsState` (`slpcopyable`) are instruction lanes under an
integer operation, fewer than half of a bundle of three or more: an
extractelement lane (`e + 0`), a constant or argument lane, and a bundle
with half or more copyable lanes (`CheckOperand`, L11290-11330) are a
gather, so matmul O3 is 656 against the pin's 653 (`native.py`).
`BlockScheduling`'s dependency graph is otherwise not built: a load that
stands after one of the window's stores must be one that `BasicAA`,
scoped-noalias and TBAA say cannot read its bytes, and nothing else between
the first load and the last store may write memory, nor read it after the
first store. A load or store between the window's stores that `BasicAA`,
scoped-noalias and TBAA say cannot touch their bytes may stay
(`StoreSeparation`); a call may not.

## Runs
Under `slpvectorize`, on a window of stores whose values are not all
constants.

## Used by
`slpvectorize`.

## Example
Four `fmuladd`s of one scalar and four consecutive loads, plus a constant,
stored to four consecutive floats, become one vector chain.

```text
4 x (load c[i]; fmuladd a, c[i], 1.0; fadd 128.5; store out[i])
        =>
load <4 x float>; fmuladd.v4f32 (splat a, v, splat 1.0)
fadd <4 x float>; store <4 x float>
```
