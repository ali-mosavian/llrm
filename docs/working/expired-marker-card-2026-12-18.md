# Eleven expired id-less DEVIATE markers: decisions due 2027-01-14

**TL;DR:** none of the eleven has a measured win in the repo today, so none is renewed. Each is a port (retire by matching the pin) or needs one on/off first. Markers keep their dated state until then; no deletion before a number.

Pin lines read at d1106deb71cc. arm64 O1-O3 is judged by instructions, so a bytes-only size is "unmeasured", not "no loss".

| # | marker (file) | pin | decision | next |
|---|---|---|---|---|
| 1 | `fold_add_of_mul_of_add` drops the wrap flags (`dag_combiner.rs`) | DAGCombiner.cpp:3179-3205 sets nuw/nsw | retire by port | set the flags; fail-first test; all targets |
| 2 | `add_to_or_disjoint` off by default (`dag.rs`) | DAGCombiner.cpp:3317-3320, guarded by `!LegalOperations \|\| legal(OR)`; ours has no guard | port the guard, then default on | per-target object A/B (x86 m16/m32, arm64, m68k, z80, 6502) |
| 3 | `use_aa` off for arm64 (`dag.rs`) | AArch64Subtarget.cpp:52 `init(true)`, :596 | card | pin clang use-aa 0/1: O2 -24 B, Os +100 B (QB 126 modules): gap under 0.03% of bytes; guest instructions unmeasured; port only if an instruction cell shows it |
| 4 | `relative_jump_tables` x86-64 only (`dag.rs`) | X86ISelDAGToDAG.cpp:1976 `matchWrapper` | card | m32/m16 keep the static table; jump-table modules in QB m32 O2 are +48 B (`control.c`) and -45 B (`keymap.c`) against the pin; instructions and clocks unmeasured |
| 5 | `sub_algebra_folds` off (`dag_combiner.rs`) | DAGCombiner.cpp:4279, :4432 | re-measure | on/off per target; the only number is x86_16 `div_constants_long` 2062 -> 2066 |
| 6 | `sub_of_sign_extended_bool` (`dag_combiner.rs`) | not in the pin; the pin does the opposite at :3534, :4551 | re-measure | m68k QB bytes on/off; renew with an id and a row, or retire |
| 7 | `lane_moves` hint (`llrm-spike-mf/regalloc.rs`) | TwoAddressInstructionPass.cpp:2035 | check the lane model | if it landed, retire; else renew with 6502 and z80 numbers |
| 9 | `CALL_CLOBBERS = [NZCV]` (arm64 `dag/call.rs`) | ScheduleDAGRRList.cpp:1289, :1387 | port | caller-saved list; instructions A/B |
| 10 | `or_xor_chain` ignores `hasMinSize` (arm64 `dag/combine.rs`) | AArch64ISelLowering.cpp:12819 | retire by port | read minsize; test at -Oz |
| 11 | `remove_redundant_copies` runs past one block (`llrm-spike-mf/fold.rs`) | MachineCopyPropagation.cpp:634 is block-local | re-measure | on/off per caller (m68k, 6502): m68k `x87_arguments` -Os +4 B is the only number |
| 12 | `taildup.rs` refuses blocks with CFI or a label | TailDuplicator.cpp:393 copies CFI; jump-table label handling not found | count, then port | refusal counter at the tip, then copy CFI |

Order: 3 and 4 (done), 6, 5, 11 (one on/off each), then ports 1, 10, 9, 12, 2.
