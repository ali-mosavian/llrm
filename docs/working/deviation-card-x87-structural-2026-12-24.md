# Decision card: eleven structural markers, checked 2026-12-24

Pin d1106deb71cc, source `llvm/lib/CodeGen`. Ten stay to 2027-03-24: matching the pin needs a structure or a translation we do not have. One is retired. No cost is claimed; only VSEL2 was compiled on both sides.

| Marker | Pin line read | Still differs? | Decision |
|---|---|---|---|
| MC3 | MachineCombiner.cpp:160 `getUniqueVRegDef`; TargetInstrInfo.cpp:976, :1008 `hasOneNonDBGUse` | Only in how the answer is found | Stays: LIR has no use-def chains and no kill flags; the counts come from the body. |
| R1 | RegAllocFast.cpp:904 `traceCopyChain`, `ChainLengthLimit` 3 | Yes | Stays: our copy hints are one level deep. -O0 only. |
| R2 | RegAllocFast.cpp:1895 `runOnMachineFunction`, no fallback | Yes | Stays: regallocfast.rs refuses a body at each `fail` (x87 and segment registers, a pinned value across blocks, a def narrower than its value, others); greedy takes it. |
| R3 | RegAllocFast.cpp:230 `LiveDbgValueMap`, :609 | Yes | Stays: LIR has no `DBG_VALUE`; `-g` is a tag on the instruction. |
| SD2xx | DAGCombiner.cpp:10198, :10359 `allowsMemoryAccess`; `calculateByteProvider` :9742, :9852 `EXTRACT_VECTOR_ELT` | Yes | Stays: ours runs before legalization only, takes every access as fast and has no vector providers. |
| VSEL1 | DAGCombiner.cpp:14698 `visitVSELECT` | Yes | Stays: ours has the `not` flip, the constant masks, `combineVSelectWithAllOnesOrZeros` and `combineSelectToPseudoMinMax`; the folds between are untranslated. |
| VSEL2 | the `ugt` function of `llrm-arm64/tests/vselect_zero_arm.rs`: `llc -O2` against `llrm-arm64-llc -S -O2` | Yes: 11 instructions, ours 13 | Stays until the combine that leaves one `bic` is found: ours has two `mvn` and an `and`. |
| FS1 | DAGCombiner.cpp:15972 `foldSextSetcc`, its `IsFreeToExtend` arm | Yes | Stays: that arm is for a vector compare whose operands extend for free; untranslated. |
| SD213 | SelectionDAG.cpp:5938 `canCreateUndefOrPoison`; hooks at X86ISelLowering.cpp:46463, AArch64ISelLowering.cpp:36184 | Yes | `ctls`, `fminnum` and `fmaxnum` now match. The rest stays: those nodes have no opcode here, and no target hook exists. |
| SC1 | TargetPassConfig.cpp:1351, StackColoring.cpp:1208 `StackColoring::run` | Yes, in where it runs | Stays: ours groups the allocas on the IR before selection, the pin merges frame objects on MIR after it. |
| VPEE6 | LoopVectorize.cpp:407 `-enable-early-exit-vectorization` | No | Retired: x86-64 and arm64 both vectorize these loops, and no other port has vector registers. |

The four `-STRUCT` rows (MC3, R1, R2, R3) take the same date.
