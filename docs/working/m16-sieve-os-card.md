# sieve c -Os on m16: 120 B against ow's 111 (card, 2026-12-19)

A known worse cell against the best reference (ow), stated in [m16-open-rows](m16-open-rows.md) (M16-SIEVE-RET). No fix exists within the rules: each part below is either the pin's behaviour or has fewer than 3 independent public sites. Review 2027-01-14.

ow's 111 B is reproduced from its own listing with the bench's flags. Each part below was read from the bytes of both objects, not from the bench's counters.

| Part | Bytes | Why it stays |
|---|---|---|
| Entry guards `test dx,dx; je` and `cmp dx,3; jb` | +9 | The pin's: it rotates both loops at optsize (LoopRotation.cpp:80-85; header duplication is off only at minsize), and its `clang -Os` has the same two guards. ow tests at the loop top. |
| 32-bit sum and count in 32-bit registers | +3 | The m16 rule: a 32-bit value uses 32-bit registers and operations. |
| Return split `shld edx,ebx,16; mov ax,bx` | +2 | The EAX hint exists (`copy_hint`), but EAX holds the sum, which shares `rep stosb`'s zero. Among the 40 public sites of this split, 22 have AX busy. The 18 AX-free sites are 3 functions of one phi-join shape, none of them sieve. |
| `jmp` from the outer latch to the exit | +2 | SD103 (two branches for `i<32 && i*i<n`) leaves the inner guard and the rotated latch with the same `cmp; jcc` tail. Tail merging joins them, so the outer latch has no chain-tail predecessor, and the pin's placement puts it after the header. Laying the latch last has 1 site in 292 public C files (sieve). |

The kernel is +18 B in all: the four parts sum to +16, and +2 is net elsewhere in it. `main` is 9 B smaller than ow's, so the cell is +9 B.

SD103 off at -Os gives the pin's shape (rotated inner loop, latch last, no `jmp`) but 126 B against 120: SD103 stays.
