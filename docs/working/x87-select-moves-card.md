# X87-SELECT-MOVES: a float select through general registers (card, 2026-12-20)

**TL;DR:** Choosing one of two spilled floats with integer moves (Open Watcom's form) instead of the x87 diamond saved 0.009% of a program outside the repo at m16 -O2, and made one of its four changed modules slower. No head. Review and exit 2027-01-14.

**Shape.** An x87 select whose two values were spilled: `fld [A]; jcc L; fstp st(0); fld [B]; L: fmul st, st(i)`. The pin emits the same diamond. Open Watcom copies the chosen value with `mov eax, [A]` or `mov eax, [B]`, stores it to a temporary, and multiplies from memory (`fmul dword [T]`).

**Hand price, 486, per selected value:** the diamond is 22 clocks when the branch is taken and 26 when not, 12 B. Integer moves are 18–19 clocks, 15 B, so the change is for -O2 and -O3 only.

**Motive.** The user asked for it on 2026-12-20: "... min/max with integer moves" (quoting a status list; the elided words name a function of that program). Public sites: 0 of the 311 tests/run/c and bench programs at m16 and m32, -Os and -O2. An authored test of a box against planes shows the shape six times at m16.

**Built and measured** (not landed): after allocation, before the stackifier, each spilled load of the select became a dword copy into a frame cell through a free register, and the reader took the cell as its memory operand. It reused the register search of `floatslotcopy`. Taken where the 486 clocks saved outweighed the bytes added; never at -O1 or -Os.

- Authored test: fires once at m16 -O2, never at -Os; the m32 run output is unchanged.
- The program outside the repo, m16 -O2, block profile priced on the 486, against the same build without the pass: 1,852,555,505 → 1,852,386,685 clocks (−168,820, −0.009%). Four modules changed: one −360,782, one −5,876, one +842, and one **+195,236**.

**Why one module got slower.** Its else arm runs rarely. The pass priced both arms as running equally often, because the code after allocation carries no block frequencies. And the stackifier then added an `fxch` before the memory multiply, which cannot be known when the pass decides.

**Revive when** both exist: block frequencies after allocation, and a price that knows the stack order the stackifier will choose.
