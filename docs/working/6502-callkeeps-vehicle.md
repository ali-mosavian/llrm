# 6502-CALLKEEPS-SIZE: which pass closes the last cell over best

Owner: 6502. Opened 2026-12-06 (oversight: pick the vehicle by abstraction first). Row: 6502-CALLKEEPS-SIZE.

Tip 8fdb307fd8, 81 programs, O1/O2/O3/Os, pad 0, linked image, best of cc65/sdcc/llvm-mos: 2 of 316 cells are over best, both `call_keeps` (Os +238 B, O1 +231 B, against cc65). The next worst cell is 0.

## (a) MachineOutliner: exists, cannot reach it
- Translated: `outline.rs` (suffix tree over the finished text, benefit = bytes less call, body, frame). llvm-mos has no outlining hook for MOS (`grep -n utlin llvm/lib/Target/MOS`: none), so the pin does not outline on this target; ours already goes past it.
- On `call_keeps`: `LLRM_6502_NO_OUTLINE=1` against default, product link: Os 1,383 B against 1,372 B (outliner saves 11 B), O1 1,402 B both. It cannot reach 238 B: the long chain steps of `churn` differ in their cells, and a sequence is a repeat only when opcode and operand match.
- A matcher with the operand as a parameter is not the pin's outliner: new pass, no pin counterpart.

## (b) DAG lowering of a long ALU op with a frame-object operand
- Reach, measured with the withdrawn text-level prototype (2026-12-03, 81 programs, pad 0): `call_keeps` 1,402 to 1,123 B at O1 and 1,372 to 1,123 B at Os (under cc65's 1,171 and 1,134); no other program moved at any level; O2/O3 untouched. Cost: +53 to +60% clocks on `call_keeps`, a bytes-first trade at O1/Os.
- Right level: instruction selection (the op selects a call of a shared routine that reads its operand through `(rc0),y`), the frame object made by `frame.rs`, the form priced by the finished image like the other size trials. Allocation then sees the call; no second code generator.
- Not keyed to one program: any function with long chains whose operands outnumber the zero-page cells takes it; at present one program in the corpus does.

## Decision
(a) is exhausted: 11 B. (b) is the only lever, one cell, days of work, +50% clocks on it. Start only on oversight's word. Reopen condition in the row: the over-best queue is otherwise empty (it is now) and time is free, or a second counted cell gains from the same lowering.
