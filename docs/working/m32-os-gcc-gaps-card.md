# M32-OS-QB: -Os modules above gcc (card, 2026-12-19)

**TL;DR:** QuickrBasic m32 -Os is 0.877 of the per-module best as a whole (327,975 B against 373,837 B), yet 32 of 126 modules are above it, 1,868 B in total. gcc is the best in 31 of them. In every function sampled, ours equals the pin's clang or is smaller, so none is a pin gap. No head. Review 2027-01-14.

Measured at bf42a808c8 by whole bytes (text, rodata, data) against the best of gcc-15 and the pin's clang. The causes, by group:

1. **Small inline helpers, 4 modules, +273 B.** gcc keeps one local copy and calls it. The pin's cost model inlines each site (cost -10 to -15 against threshold 487), and so does ours. OS-OUTLINE-TRIAL keeps them as calls alone, but it is priced last, on the code the other trials made (+3 B), and put back. Both outline trials built together on the base are 8 B smaller in one module.
   - Keeping the smallest variant that passed its own acceptance (no extra build): 0 objects change on the public C files (263 x86_64, 263 x86_32-linux, 298 x86_32-wat); compile instructions +0.15%, +0.29%, +0.24%.
   - Building the outline pair on the base (one extra build): 0 public objects change; one QB module is -8 B; compile instructions +3.30% x86_32-linux, +3.05% x86_32-wat, +3.23% on the QB modules. x86_64 is unchanged: the pair is never active there.
2. **gcc IPA clones, 14 modules, +1,262 B.** IPA-CP, IPA-SRA and partial inlining (`.constprop`, `.isra`, `.part`). The pin has none of them; not built.
3. **Code equal to the pin's, 14 modules, +333 B.** One example: a field reloaded after a store through a pointer to it. gcc's alias analysis drops the reload; the pin keeps it, as ours does.
