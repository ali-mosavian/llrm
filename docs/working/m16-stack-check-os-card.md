# M16-STACK-CHECK-OS: a -fsanitize=stack program above Open Watcom at m16 -Os

- Owner: m16-hotloops. Opened 2026-12-16. Fix or retire by 2027-01-14.
- Object code bytes (llrm before G3 / after G3; Open Watcom `-os -ol -ecc`): stackover 112/115, OW 111. stackdeep 91/94, OW 88.
- Cause of the +3: the greedy instruction split puts the recursion argument into callee-saved `di` across the call. The pin keeps it in `ebx` the same way. Before, the reload folded into `movsx ax, byte [bp+6]`.
- CSR5 at m16 -Os (callee-saved first use priced in bytes, the reload folded again) gives 111/92: stackover ties Open Watcom, stackdeep stays 4 above.
- stackdeep's rest is the stack-check prologue: `sub sp; jb; cmp sp, [LL$STACK_LOW]; jb` against Open Watcom's `__STK` call.
