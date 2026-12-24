# Decision card: nine markers with no recorded cost, checked 2026-12-24

Pin d1106deb71cc, paths under `llvm/lib`. All nine stay, exit 2027-03-31. Matching the pin needs new code in each, and none has a measured cost, so none gets a row.

| Marker | Pin line read | What ours does | Why it stays |
|---|---|---|---|
| I3 | Transforms/IPO/FunctionAttrs.cpp:1118, Analysis/BasicAliasAnalysis.cpp:1016 | Narrows a call's effect to the bytes the callee's body touches; the pin takes the whole object | More precise than the pin, on the same facts. |
| IAP-1 | CodeGen/InterleavedAccessPass.cpp:408, :442, Target/AArch64/AArch64ISelLowering.cpp:19805, :19824 | Leaves some interleaved loads and stores as shuffles | Correct code; a missing `ldN`/`stN`. |
| M1 | Transforms/Utils/SimplifyLibCalls.cpp:357, :378, :386 | The intrinsic does not take the call's attributes | Loses facts, never adds one. |
| M2 | IR/IRBuilder.h:663 (under `llvm/include/llvm`), Transforms/Utils/SimplifyLibCalls.cpp:1687 | A call on a pointer outside the default address space stays a call | Our intrinsic table names the default space only. |
| M3 | Analysis/TargetLibraryInfo.cpp:387, :801, :802 | `memccpy` and `mempcpy` are known on Windows and PlayStation too | Needs a `Library` that states those triples. |
| SLP8 | Transforms/Vectorize/SLPVectorizer.cpp:21458 | Only a gather equal to a bundle, lane for lane, reuses it | The permuted case changed no byte when tried (2026-12-07); not run again. |
| SLP-RDX1 | Transforms/Vectorize/SLPVectorizer.cpp:32404, :7988, :28428 | One window a chain; integer add, mul, and, or, xor only | The pin's `opt` on `tests/slp/rdx_tree_sdiv.ll` for arm64 still says cost -4, tree size 5. Both make the same reduction. |
| SLP-INSTCOUNT | Transforms/Vectorize/SLPVectorizer.cpp:13116, :13129, :19555 | Counts scalars without the pin's fused and min/max corrections | The marker also said the poor-throughput test was the divide opcodes. It is priced since; that clause is gone. |
| WASM-BF1 | CodeGen/BranchFolding.cpp:1313, :1524, :1706 | A function with a personality is not folded | No C function has one; needs scope membership on the blocks. |
