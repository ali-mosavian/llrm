# Decision card: 25 arm64 and m68k markers without a row, checked 2026-12-24

Pin d1106deb71cc. Each marker's exit moves from 2026-12-31 to 2027-03-31. All stay: matching the pin is a code change that gives up a stated gain, or a large translation, and no cost here is new. Costs are the ones in each marker's comment; none was re-measured.

| Marker | Pin line read | Still differs? | Why it stays |
|---|---|---|---|
| EV1 | DAGCombiner.cpp:25912, :25689; SelectionDAG.cpp:8733 | Yes | The pin folds extract of bitcast, shuffle, concat and freeze; ours folds five source forms. Large. |
| EV2 | DAGCombiner.cpp:26163 `VecOp.hasOneUse()` | Yes | Ours needs every reader to be a constant-lane extract. The marker's `hasNUsesOfValue(1, 0)` is not at that line. |
| VEC7-SHUFFLE | DAGCombiner.cpp:29412, :29433, :29325, :29100, :29248 | Yes | No commuted undef first operand and no splat helpers. Large. |
| NN1 | SelectionDAG.cpp:6350, :6160; TargetLowering.cpp:4207 | Yes | The pin proves NaN-freedom by known FP class; ours answers "may be NaN". Large. |
| SV1 | LegalizeVectorTypes.cpp:4736 `SplitVecOp_STORE`, :1375 | Yes | Truncating vector stores are refused by name. Large. |
| VL2 | LegalizeVectorTypes.cpp:3098, :3142 | Yes | No peeking through input shuffles. Large. |
| ARM64-GM-OPTSIZE | CodeGen/GlobalMerge.cpp `SizeOnly && !hasMinSize()` | Yes | `optsize` uses also count; stft_fixed -Os 15 `adrp` vs 5 for gcc. Small, owed after a measurement. |
| 1 (consthoist) | ConstantHoisting.cpp:84 `cl::init(false)` | No | The pin's default is also off; only the option is not translated. |
| M68K-EXITVAL-SPEED | LoopUtils.cpp:1876 | Yes | Gate on library-call wide multiplies; the marker's loss at speed is 4-trip loops. |
| VP9 | LoopVectorize.cpp:2916, :2985 | Yes | Opt-in, off by default; the open question is the -O2 cost model. |
| NRW-1 | CorrelatedValuePropagation.cpp:903, :940 | Yes | Ours also takes SCEV ranges; m68k clocks in the marker. |
| NRW-2 | none (nearest DAGCombiner.cpp:4908) | Yes | The pin has no range-based multiply narrowing; numbers at NRW-1. |
| MUL-MADD-OS | AArch64ISelLowering.cpp:21531 | Yes | Ours keeps the multiply at optsize so madd/msub forms. |
| FR-LOW | AArch64PrologueEpilogue.cpp:638 | Yes | Saved registers lowest on ELF; the layout feeds unwind. Large. |
| ARM64-IPRA, ARM64-IPRA-OS | TargetPassConfig.cpp:60 `EnableIPRA` false | Yes | Ours is on; one return value in `interprocedural_register_use`, gate by the Os corpus. |
| REC-11-ARM64 | none (InlineCost.cpp:383 has no price) | Yes | A byte price for recursion copies; matching the pin removes REC-1. |
| M68K-ACC-COMMUTE | TwoAddressInstructionPass.cpp:648; M68kInstrArithmetic.td:264 | Yes | Virtual accumulators are marked commutative; 1.1-2.7% slower without. |
| C-ADDA | M68kInstrArithmetic.td:284-311 | Yes | The pin has `ADDA32` only; the marker said none. Text corrected. Word `adda`/`suba` rows stay. |
| M68K-BTST-MEM | M68kInstrBits.td:142; M68kISelLowering.cpp:1696 | Yes | The pin's byte patterns never match; no cost measured. |
| M68K-BTST | M68kISelLowering.cpp:1731 | Yes | Single bits below 31 take `btst`; QB -Os +22 B in the marker. |
| M68K-EXT-USES-TRUNC-FREE | DAGCombiner.cpp:15361; TargetLowering.h:3222 | Yes | The hook returns true; QB -Os +116 B in the marker. |
| M68K-CGP-STAGED | CodeGenPrepare.cpp:2315 | Yes | `OverflowMath` is skipped; costs in the marker. |
| SINK-COMMON-SIZE-M68K | PassBuilderPipelines.cpp:836, :1445 (not :2376) | Yes | The pin sinks in the mid and vector slots, not the late one; the marker said late only. Text corrected. No cost measured. |
| MERGEFUNC-OS-M68K | PassBuilderPipelines.cpp:191 | Yes | MergeFunctions is off in the pin; without it -Os +2.7 KB on the corpus. |

Not in this card: ARM64-BYTE-COSTS (a measurement is owed by 2026-12-27) and the 25 markers that have a row.

Fail-first: `tools/deviate.py --today 2027-01-08` listed these ids as expired before this change and does not after.
