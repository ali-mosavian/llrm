# M16-SCALE-SINK: a scaled index sunk into an inner loop it cannot fold into

- Owner: x86-m16. Opened 2026-12-17; review 2027-01-14.
- Repro: `bench/fpbench/fpbench.c` lines 25-26, `x86_16-dos -O2` and `-Os`. The inner `o` loop reads `px[b]` and `py[b]` in its `o != b` block and makes `mov di,bx; shl di,2` on every trip; the pin folds the scale into the access (`-132(%ebp,%esi,4)`).
- Cause: address sinking (`cgpaddr`) moves `b*4` into the inner block because m16 reports scale 4 as a legal address; the access holds no scale, so isel makes the `shl` there, each trip.
- Tried, not landed: make the scaling once where the `gep` is (`cgpscale`, DEVIATE SHL2), only for a loop with no call.
  - fpbench -7 B at -Os, -5 B at -O2, no `shl` in the loop; nbody_single -3 B, nbody_fixed +2 B: one program family.
  - os_bytes over 236 programs: net -2 B; word_compare_branches -4 B, word_compares +2 B.
  - The hot-loop corpus: -Os byte-identical; -O2 one function -3 B (two moves gone, two added). The profile could not price it: byte-identical modules change clocks between runs (timer-paced frames).
- Not taken: -Os grows (word_compares), and the sites are under 3 independent programs.
- Growth cause: the scaling made apart is live beside its index through the loop; two values held there spill (word_compares: a reload each trip).
- Reopen with a third independent site and no -Os growth.
