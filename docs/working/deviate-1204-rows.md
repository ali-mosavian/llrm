# Deviations renewed 2026-12-04

Structural: no output switch, so nothing to ablate. Exit: converted to the pin form or renewed again.

| Row | Measured | Buys | Owner | Exit |
|---|---|---|---|---|
| MC3-STRUCT | structural: no switch | use counts and defs from the body and one table; LIR has no use-def chains or kill flags | anyisa | 2026-12-31 |
| R2-STRUCT | structural: no switch | bodies fast regalloc does not cover go to greedy | anyisa | 2026-12-31 |
| R3-STRUCT | structural: no switch | LIR keeps `-g` as instruction tags, so no `DBG_VALUE` moves | anyisa | 2026-12-31 |
| TD-M64-OFFX86 | stale text fixed: m16/m32/m64 tables all set `post_ra_tail_duplicate 1`; only non-x86 targets keep it off | the pin's stand-alone tail duplication, x86 | greedy-subreg | 2026-12-31 |
