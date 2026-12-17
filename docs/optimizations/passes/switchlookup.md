> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/switchlookup.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/switchlookup.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/switchlookup.rs sha256:e1ac705389cd4f17f055c9d9f1a50a846ab8915ae0ab0acd92e39347a2cf06ee -->

# switchlookup

`simplifySwitchLookup`: a switch whose only job is to give constants to the
phis of one common block becomes arithmetic on its condition, behind a range
check where the default can run. A step of `simplifySwitch`
([L8591](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/SimplifyCFG.cpp#L8591)).

## LLVM structure
| LLVM | here |
|---|---|
| [`simplifySwitchLookup`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/SimplifyCFG.cpp#L7567) | `folded`, `Plan::of`, `Plan::apply` |
| [`getCaseResults`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/SimplifyCFG.cpp#L6641), `constantFold`, `lookupConstant` | `case_results` |
| [`SwitchReplacement`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/SimplifyCFG.cpp#L7007) | `Replacement` |
| [`shouldBuildLookupTable`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/SimplifyCFG.cpp#L7429), `isTypeLegalForLookupTable`, `isSwitchDense`, `wouldFitInRegister` | `should_build_lookup_table` and friends |
| [`shouldUseSwitchConditionAsTableIndex`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/SimplifyCFG.cpp#L7466) | `condition_is_index` |
| [`reuseTableCompare`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/SimplifyCFG.cpp#L7502) | `table_compare_reused` |

The legality questions (`isTypeLegal`, `fitsInLegalInteger`) are asked of
the target (`Tti::is_type_legal`) and
the data layout, not answered here.

## How it works
Each case is walked to the common block, folding what the case block
computes from the condition (`case_results`). A table of the results is
sized (`condition_is_index`, the offset of the lowest case), priced
(`should_build_lookup_table`) and, per phi, found to be one value, linear
in the index, a bit map in a register or cells of an array global. The phis
then take the arithmetic, behind a range check or, for holes with a default
that is not a constant, a bit mask.

## Example
```text
  switch i16 %x, label %d [ 0, a  1, b  2, c  3, e ]    %0 = icmp ult i16 %x, 4
  phi [10, a] [13, b] [16, c] [19, e] [0, d]        =>  %1 = mul nsw i16 %x, 3
                                                        %2 = add nsw i16 %1, 10
                                                        br i1 %0, label %lookup, label %d
```

DEVIATE SWITCHLOOKUP-D1 (owner midend, exit 2027-03-13): a table is a
private constant from `Declared::table`, named `switch.table.N`,
deduplicated, without the function's name (the pin's is
`switch.table.<function>`); `shouldBuildLookupTablesForConstant` is not
asked and a constant MIR cannot hold is not offered. Only the symbol name
differs in the object; no byte of code changes in QB or the corpus.

DEVIATE SWITCHLOOKUP-D2 (owner midend, exit 2027-03-13): no branch weights
on the range check (`setFittedBranchWeights`). Measured 2026-12-17: 0 of 201
switches in the 153 QB modules (-O0 IR) carry `!prof`, and the corpus's one
`__builtin_expect` test has no switch: an input with weights
(`__builtin_expect`, PGO) loses them here and keeps them in the pin.

DEVIATE SWITCHLOOKUP-D4 (owner midend, exit 2027-03-13): a hole at index 0
of a table whose holes are poison takes the first result as the linear
offset; the pin `cast<ConstantInt>`s the poison and faults.

## Used by
[`crate::switchopt`](switchopt.md), step 6 of `simplifySwitch`, under
`convert_switch_to_arithmetic` or `convert_switch_to_lookup_table`.
