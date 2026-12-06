# 6502 frame-operand long ops (call_keeps at -Os): tried, no gain

Owner: 6502. Tried 2026-12-06, parked the same day on oversight's ruling (row 6502-CALLKEEPS-SIZE). The code (branch alim/6502-frame-operand, `2666811c8f`) is not in the tree.

## What was built
A long add/sub/and/or/xor whose right operand lives in a frame object is one call of a shared routine reading it through `(rc0),y` (`ldy #off; jsr __addeaxy`, 5 B), the left operand and result in A:X:rc2:rc3. Done at the right level: a `MOSISD::*32F` node from the DAG lowering, a frame-index address operand (as a store's), the allocator expanding it as the long multiply is, the frame laid out by `frame.rs`. A module trial wrote the program again with the form and kept the smaller linked image (-Os/-Oz only).

## Result (call_keeps, -Os, 1,457 B in the trial's measure with the chain)
- Every site (162): 1,968 B, +511 B.
- Operand stored once per value, only where read twice (106 sites): 1,657 B, +200 B.
- The trial keeps the chain: shipped gain 0 B.

## Why
- The carry chain is cheap when both longs are in zero-page cells: `adc rcN` is 2 B a byte, 8-10 B an op. The 25 B figure was a chain over operands in memory.
- The frame form costs four byte stores (`lda; ldy; sta (rc0),y`, 24 B) to put the operand there, 5 B for the call, and the copies into A:X:rc2:rc3; the call clobbers rc2..rc7, so the other live longs spill.
- It pays only for operands that are not in cells.

## Why the prototype won
The 1,123 B text prototype (withdrawn 2026-12-03) kept every long in the frame: `__ldeaxy`, op, `__steaxy` per op, cc65's stack-machine shape. That is a different allocation strategy (values resident in memory), not a right operand in the frame. Not built: no evidence beyond one hand-linked program.

## Reopen
Only as values-resident-in-frame long chains, with a second counted cell that would gain.
