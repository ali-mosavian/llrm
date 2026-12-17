# M16-STACK-CHECK-OS: two -fsanitize=stack programs above Open Watcom at m16 -Os

- Owner: m16-hotloops. Opened 2026-12-16. Fix or retire by 2027-01-14.
- Code bytes, llrm (before G3 / after G3) against Open Watcom `-os -ol -ecc`: stackover 112/115 vs 111 (+4), stackdeep 91/94 vs 88 (+6).
- +3 of each is the pin's rule: the recursion argument stays in callee-saved `di` across the call (push/pop, then `mov ax, di; movsx ax, al`). Our callee-saved first-use price is the pin's (`getCSRFirstUseCost` 2, `getCSRCostScale` 30%), and the pin's `clang -Os` (d1106deb71cc, i386) keeps `n` in `ebx` the same way. The regparm3 cells G3 grew (+6, +2 B) are this rule too, and are 4317 and 4084 B below Open Watcom; their rows are closed.
- Not the pin's, and what is left: (a) the stack-check prologue `sub sp; jb; cmp sp, [LL$STACK_LOW]; jb`, where Open Watcom calls `__STK`; (b) `lea ax, [bx+si+1]` takes a second callee-saved register, `si` (push/pop and a move, 4 B), where the pin does `incl %eax`.
- CSR5 POC (callee-saved first use priced in bytes at -Os): stackover 111, stackdeep 92. Against G3 with the remat fixes it saves 12 B on os_bytes and 65 B on QCport, and costs 14 B on sizes.py.
- CSR5 grows lru.nib +20: the byte price refuses `di` to a frame-address value, `di` is used later anyway, and the argument is then reloaded 5 times. Dropped; retry once the lru case is understood, and re-measure.
