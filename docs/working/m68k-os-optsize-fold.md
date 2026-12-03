# m68k -Os: the branch folder sees optsize

The pin's branch folder merges a two-instruction tail at `optsize` (`ProfitableToMerge`, BranchFolding.cpp#L737; `hasOptSize`,
MachineSizeOpts.cpp#L41). The folder here read `MFunction::optimize_for_size`, which no target set. m68k now sets it from
`llrm_spike_mf::mfunc::built_for_size(level, function)`.

Test: `optsize_tail_merge` (pin run in its header: one `bra` with `optsize`, two without).

## Bytes

QB, 126 objects (qb-canonical), -Os, whole bytes, one dist, flag off against on. Off equals the original base `0286c25f47`.

| CPU | off | on | net | grown | shrunk |
|---|---|---|---|---|---|
| 68000 | 363,717 | 363,569 | -148 | 6 | 14 |
| 68020 | 358,317 | 358,199 | -118 | 8 | 13 |

## Every grown module: (module, B, cause)

A word branch is `bcc.s` turned `bcc.w`: +2 B each.

68000:

- `comp_suggest.c` +6: `sugg_find` +2 word branches, +1 instruction.
- `qbxfile.c` +4: `qbxf_is` inlines `upcase` (+5 instructions); `qbxf_read` +5 word branches.
- `mem_alloc.c` +4: `allo_grow` +2 word branches.
- `using.c` +4: `usng_field` +2 word branches.
- `pfil.c` +4: `on_name` +1 word branch, +1 instruction.
- `declare.c` +2: `int_atom` shares other tails (the sign-negate path), +1 instruction.

68020:

- `comp_suggest.c` +8: `sugg_find` +3 word branches, +1 instruction.
- `synth.c` +8: `voice` +16 (+7 word branches, +1 instruction), `envelope_run` -6, `limit` -2.
- `qbxfile.c` +4: as at 68000.
- `mem_alloc.c` +4: `allo_grow` +2 word branches.
- `using.c` +4: `usng_field` +2 word branches.
- `pfil.c` +4: `on_name` +1 word branch, +1 instruction.
- `gdraw.c` +4: `execute` +2 word branches.
- `declare.c` +2: as at 68000.

Function sizes and branch widths from `nm -S` and `objdump -d` of the two object sets.
