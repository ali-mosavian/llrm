# FO-1 scoping: the pin's frame layout

Paper only, no change made. Tip `40aa1f1708`, pin `d1106deb71`. The owner of `DEVIATE FO-1`/`FO-2` is x86-m16; the cell that waits on it is CF1 (x86-m32).

## What the pin does
`PEIImpl::run` (`PrologEpilogInserter.cpp:211`) runs in this order: spill callee-saved registers (`:240`), `processFunctionBeforeFrameFinalized` (`:244`), `calculateFrameObjectOffsets` (`:247`), prologue and epilogue (`:255`), `replaceFrameIndices` (`:276`). Every spill, temporary and alloca is a numbered frame object until step 3; instructions carry the index, not a displacement.
- `calculateFrameObjectOffsets` (`:856`): fixed objects first, then callee-saved, then the rest in index order, each through `AdjustStackOffset` (`:709`): add size, align to the object's alignment.
- The total aligns to `getStackAlign` where the function adjusts the stack or has variable-sized objects, else to `getTransientStackAlign`, raised to the largest object alignment (`:1128-1131`); stack size is `Offset` less the local area (`:1159`).
- `X86FrameLowering::orderFrameObjects` (`X86FrameLowering.cpp:4370`) sorts the objects by uses per byte before the layout.

## What we do
- `frame::Frame` hands a slot out when the spiller asks and the displacement goes into the instruction at once (`frame.rs`); the frame is sized after selection (`assemble.rs:1794` reads it).
- `frameobjects.rs` is the translated pass (`calculate_frame_object_offsets:104`, `order_frame_objects:157`) and is called by nothing; `assemble.rs:1794` calls only `oracle_line` under `LLRM_FRAME_ORACLE`, which prints what the pin's layout would give.
- `relayout::ordered` (`assemble.rs:1184-1188`) re-lays the finished body in the pin's use order, only where that leaves fewer far cells.
- Gap that costs: per-function alignment facts. `CalleeFacts::stack_alignment` holds two facts in one accessor (call alignment 16 at sysv32, double alignment 8), so the m32 frame uses the DOS convention's 4 for sysv code (CF1).

## Evidence needed before any layout code
1. `LLRM_FRAME_ORACLE=1` over the m32 and m16 corpora and QB m32 at O1-O3/Os: how many functions where the pin's stack size differs from ours, by how many bytes. This exists already; no code.
2. The same count split by cause: alignment padding, object order, callee-saved position.

## Smallest PR sequence
1. Oracle table (item 1-2 above), docs only. Decides whether anything flips.
2. Frame index operand: `Frame` names objects with size and alignment; a resolve step writes the displacements. Objects byte-identical (legacy layout plugged into the resolve).
3. Switch the layout to `calculate_frame_object_offsets` (+ `order_frame_objects` between objects and offsets). Flips exactly the functions step 1 counted.
4. Split the two alignment facts (call, double); turn on aligned calls at sysv32. This is the CF1 exit.

## Cells and risk
- Flips: unknown until step 1; the known cells are CF1's (`sat_builtins` -O1/-O2 +7/+28 B against the pin; the aligned-calls rerun went 40/68/69/25 to 98/128/124/113 cells above best without FO-1).
- Risk: `frame::Frame` is shared by x86 m32/m16; m16's real-mode word slots, hole under BP and own stack alignment differ from the pin's and are held by the all-8 bar. Step 2 must be byte-identical on m16 before step 3 touches it.
- m16 shares the pass: the frame code and `relayout` are common; a per-target layout policy (the Tti decides, the pass lays out) keeps m16 on its own rules.

## m16 facts (from w12, read from code, not run)
- Keep: real-mode word slots; 32-bit values in 32-bit registers and ops; the hole under BP; `Frame::slot` is the only spill source (`kept_stack_align` clamps MIR allocas only); no function or loop alignment; Os judged by bytes first.
- `relayout::ordered` reaches `order_frame_objects` with no m16 gate (`assemble.rs:1160-1167`); it is skipped when there are no far cells, an over-aligned local, a native frame, or a hole. Count how often m16 hits it (`LLRM_COUNT_RELAYOUT_SKIPS`) before step 3; where it fires, keep the exact order.
- Before step 2: `llrm-x86` and `llrm-codegen` lib tests; the m16 QB corpus at all levels, bytes against the parent; `bench.py --references m16` plain cells (code bytes and clocks).
- w12's unlanded design card `m16-stack-align-card` touches `Frame.bias` and `bytes_below_call`: step 2 must not collide with it.

## Marker
`DEVIATE FO-1`/`FO-2` (`frameobjects.rs`) expired 2026-11-20 and went unflagged: the scan read no exit from the old spelling and the baseline hid it. They become `(owner x86-m32, exit 2027-03-13, review 2027-01-14)` in the deviate parser head; the review is on the step 1 table, which decides whether steps 2-4 are worth a head or the deviation is retired with CF1.
