# Decision card: six unparsed markers, checked 2026-12-24

Pin d1106deb71cc, source `llvm/lib/Transforms/Scalar`. Each marker now has an owner (midend) and exit 2027-03-31. All six stay: matching the pin needs a code change, and none carries a measured cost, so none gets a row.

| Marker | Pin line read | Still differs? | Why it stays |
|---|---|---|---|
| CONSTHOIST-BLOCKFREQ | ConstantHoisting.cpp:78 (`cl::init(true)`), :111 | No in behaviour, only the option is not translated | The pin's default is the one we always run. |
| CONSTHOIST-OPTSIZE | ConstantHoisting.cpp:937 `shouldOptimizeForSize(..., PSI, BFI)` | Yes | We have no profile summary; function `optsize`/`minsize` only. |
| E1 | ExpandMemCmp.cpp:790 `Builder.getInt32Ty()` for the 1- and 2-byte sub | Yes | The result is the call's own type, so a 16-bit `int` takes the `ucmp` path instead of a wrapping sub. Same code where `int` is 32 bits. |
| E2 | ExpandMemCmp.cpp:425 `CreateConstGEP1_64`, :434/:440 constant fold | Yes | Our GEP index has the pointer's index width, not `i64`, and a load at an offset from a constant global is not folded. |
| E3 | ExpandMemCmp.cpp:1088 `SimplifyInstructionsInBlock`, :1068 `DomTreeUpdater` | Yes | We run neither; the combine after the pass cleans the expansion and the dominator tree is invalidated. Matching needs a new utility call plus a test: not a text change. |
| MERGEICMPS-PROF | MergeICmps.cpp:623-:633 `computeMergedBranchWeights`, :746 | Yes, for runs of two or more blocks | A one-block run copies the branch weights as the pin does (mergeicmps.rs:703); the disjunction of several blocks' weights is untranslated. |

Fail-first: `tools/deviate.py` listed all six as unparsed before this change and lists them with owner and exit after. The baseline lost E1-E3.

Not in this card: consthoist 1, mergeicmps 1-3 and E4 (other owners).
