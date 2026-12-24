# Decision card: six x86 markers for unported code, checked 2026-12-24

Pin d1106deb71cc. No marker has a row or a measured cost. Matching the pin needs a port in each case, so all six stay, exit 2027-03-31.

| Marker | Pin line read | Still differs? | Why it stays |
|---|---|---|---|
| F1-SETCC | X86FixupSetCC.cpp:143 `INSERT_SUBREG` | Yes | LIR has no sub-register insert. |
| ML1 | MachineLICM.cpp:1259 `UpdateBackTraceRegPressure` | Yes | We count a loop's pressure once, ahead of its hoists; counting after each hoist cost a walk per hoist. |
| F1-FASTISEL | X86FastISel.cpp:74 includes X86GenFastISel.inc | Yes | Ours is a hand-written subset; no generator. |
| X86V5 | X86ISelLowering.cpp:31374 `FP_TO_SINT` scale multiply | Yes | x86_vshift.rs has no `cvttps2dq` form. The marker's "no legal float vector" was stale and is gone. Its price marker (tti.rs, no uniform-amount flag) still holds. |
| X86V6 | X86ISelLowering.cpp:19252 `PEXTRW` | Yes | Our byte extract does not take half of a `pextrw` word. |
| X86SHUF-SPLIT | X86TargetTransformInfo.cpp:2230 `processShuffleMasks` | Yes | `tti_shuffle.rs` `legalize` still prices no mask of more than 16 `i1` lanes. |

Check: `tools/deviate.py --today 2027-01-08` lists the six as expired before this change and not after.
