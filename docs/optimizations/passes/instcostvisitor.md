> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/instcostvisitor.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/instcostvisitor.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/instcostvisitor.rs sha256:5c548efdf1f8ca128eb641b42b2bf133c3aee850e6dd9e2dc9f1934a5622149b -->

# instcostvisitor

`InstCostVisitor` of the function specializer: what a specialisation saves
when formal arguments are known constants. A translation of the class in
[`FunctionSpecialization.cpp`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/IPO/FunctionSpecialization.cpp)
and its header (d1106deb71cc).

## How it works
`InstCostVisitor::get_code_size_savings_for_arg` walks the users of the
formal: each user that folds to a constant with the argument known adds its
code size and passes its constant on to its own users; a `switch` or a
conditional branch on a known value adds the blocks only it kept alive
(`estimateBasicBlocks`). A phi with a not yet known input waits in
`PendingPHIs` for
`InstCostVisitor::get_code_size_savings_from_pending_phis`.
`InstCostVisitor::get_latency_savings_for_known_constants` then prices
every folded instruction by latency, weighted by its block's frequency.

The owner of the cost model of one candidate function; the specializer
(`FunctionSpecializer::findSpecializations`) creates one per specialisation.

## Example
`%n = fneg float %x` then `%r = fadd float %n, 1.0` with `%x` = 3.0 save 2
of code size and 6 of latency: unit test `an_fneg_of_a_known_float_folds` in
`crates/opt/llrm-transforms/src/instcostvisitor_tests.rs`.

## See also
- Uses: [`llrm_mir::instructioncost`](https://github.com/ali-mosavian/llrm/blob/main/crates/ir/llrm-mir/src/instructioncost.rs), [`llrm_mir::constantfolding`](https://github.com/ali-mosavian/llrm/blob/main/crates/ir/llrm-mir/src/constantfolding.rs),
  [`llrm_mir::simplify`](https://github.com/ali-mosavian/llrm/blob/main/crates/ir/llrm-mir/src/simplify.rs), [`llrm_mir::valuelattice`](https://github.com/ali-mosavian/llrm/blob/main/crates/ir/llrm-mir/src/valuelattice.rs)
- Used by: [`crate::functionspecialization`](functionspecialization.md)

## Used by
Named by `functionspecialization`.
