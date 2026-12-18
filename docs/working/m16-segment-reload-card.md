# M16-SEGMENT-RELOAD: a selector reloaded inside a loop at -Os

- Owner: x86-m16. Opened 2026-12-18; review 2027-01-14. Design only, no head.
- Shape: two far arrays, loop-invariant in the IR, read in an inner loop whose outer loop makes calls. At -O2 the selectors are loaded into ES, FS and GS in the preheader. At -Os the selectors stay spilled across the outer loop and are reloaded at each use: one segment register alternates between two frame slots every trip while another is free.
- Cause: at -Os the greedy allocator does not split a spilled selector's range around the inner loop.
- Public sites, counted at bcadb35622 over the `os_bytes` corpus (real-mode `tests/run/c` and the bench's C and BASIC, -Os and -O2): none. The scan takes loops with no call that load ES, FS or GS from a frame slot.
- No public repro: four C programs (two far arrays; six; a clamp loop with a conditional block; an outer loop with a call between inner loops) keep their selectors out of the loop at -Os and -O2.
- Beyond the pin: X86 has a `SEGMENT_REG` class (`X86RegisterInfo.td:611`) that no value is allocated to; a segment is an address space fixed to one register (`X86.h:530-532`: 256 GS, 257 FS, 258 SS). A fix would be a deviation and needs three public sites.
- Same page, item 12 (a segment register set again to the value it already holds, after a loop that does not change it): 5 sites in 2 programs, 4 B and about 4 clk each, once per call. textfill (C, -Os and -O2) re-pushes the video segment; idiom_edges (C, -O2) re-pushes `seg _far_a` and `seg _far_b` after a `rep movs`. Under the bar and cold.
- Mechanism, if built: price a reload in the loop against a held segment register through the Profile, in the allocator's split of a spilled range around a loop; for item 12, a known-value fact for segment registers across blocks.
- Reopen with a public program or repro that shows either shape.
