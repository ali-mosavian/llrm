# M32-OS-QB: -Os modules above gcc (card, 2026-12-19)

**TL;DR:** QuickrBasic m32 -Os is 0.877 of the per-module best as a whole (327,975 B against 373,837 B), yet 32 of 126 modules are above it, 1,868 B in total. gcc is the best in 31 of them. Two modules are above the pin's clang, +6 B (see Correction). No head. Review 2027-01-14.

Measured at bf42a808c8 by whole bytes (text, rodata, data) against the best of gcc-15 and the pin's clang. The causes, by group:

1. **Small inline helpers, 4 modules, +273 B.** gcc keeps one local copy and calls it. The pin's cost model inlines each site (cost -10 to -15 against threshold 487), and so does ours. OS-OUTLINE-TRIAL keeps them as calls alone, but it is priced last, on the code the other trials made (+3 B), and put back. Both outline trials built together on the base are 8 B smaller in one module.
   - Keeping the smallest variant that passed its own acceptance (no extra build): 0 objects change on the public C files (263 x86_64, 263 x86_32-linux, 298 x86_32-wat); compile instructions +0.15%, +0.29%, +0.24%.
   - Building the outline pair on the base (one extra build): 0 public objects change; one QB module is -8 B; compile instructions +3.30% x86_32-linux, +3.05% x86_32-wat, +3.23% on the QB modules. x86_64 is unchanged: the pair is never active there.
2. **gcc IPA clones, 14 modules, +1,262 B.** IPA-CP, IPA-SRA and partial inlining (`.constprop`, `.isra`, `.part`). The pin has none of them; not built.
3. **Code equal to the pin's, 14 modules, +333 B.** One example: a field reloaded after a store through a pointer to it. gcc's alias analysis drops the reload; the pin keeps it, as ours does.

## m64

Measured at bf42a808c8, as above. m64 -Os is 0.910 of the per-module best (347,737 B against 382,124 B). 54 of 126 modules are above it, 3,678 B in total; gcc is the best in 51. Modules above the pin's clang: see Correction.

1. **Small inline helpers, 3 modules, +232 B.**
2. **gcc IPA clones, 22 modules, +2,662 B.**
3. **Other, 29 modules, +784 B.** In one QB module gcc inlines a 29 B two-site helper, making one function 43 B. Ours keeps the calls: 82 B (the pin's: 74 B).

The inline choice differs in both directions: on m32 gcc keeps helpers we inline (group 1), and here it inlines one we keep. A rule that moves the choice one way would lose the other. No head.

## Correction, 2026-12-20

The claims that no module is above the pin came from sampled functions. A whole-module check against the pin's clang at bd331706f4 finds:

- m32 -Os: 2 modules, +6 B. One (+1 B) lacked known bits for `bsr`; with them ported it is below the pin. The other (+5 B) splits a branch on an `or` of two conditions that the pin keeps as one: DEVIATE SD103 at optsize. Its function's IR is the pin's.
- m64 -Os: 6 modules, +33 B; 5 (+31 B) after the `bsr` port. Not traced.

m32 -O1 to -O3 by bytes, above the pin's clang: O1 18 modules, +5,550 B; O2 40, +3,245 B; O3 33, +3,618 B. These levels are judged by instructions, and QB bench instructions:u are below the best of gcc and the pin's clang in all 14 programs at each level. Two causes:

1. At -O1 our inliner takes callees the pin keeps as calls; one module is 72% of the O1 excess.
2. At -O2 and -O3 the largest functions make the pin's calls with 2-3 times its blocks. Read as unrolling or peeling; not proven.

Revive on an instructions:u regression, or a per-function executed count that shows a gap.
