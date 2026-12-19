# QB-RUNTIME-BUNDLES: runtime objects that link one statement's needs into another's

- Owner: x86-m16. Opened 2026-12-18; review 2027-01-14. Design only, no head.
- Shape: the real-mode and flat links take whole runtime objects. An object that holds the entries of two statements links what each needs into a program that uses one. The DIM, CLOSE and SCREEN entries (once `varargs.asm`) and the bell (once in `console.c`) were split by `perf(qb-runtime): link each statement's entries alone`: −88 KB m16 and −91 KB flat over the 25 bench BASIC programs.
- Method, on the m16 objects: each runtime source's call graph (C compiled with `-S`, assembly by procedure and macro), one closure per public entry over the other objects; the cost is the code of the objects the whole object links and its cheapest entry does not, the objects every bench program links left out. It is an upper bound: a program that uses that entry alone saves at most this much.
- Bench impact of what is left: 540 B, in grep (file below). None of the others is in a bench program's link.

| Object | Entry that needs least | Not needed by it | Upper bound |
|---|---|---|---|
| `gcirc.c` | `B$CASP` | the graphics drivers, `gfx`, the screen code | 19,490 B |
| `gfx.c` | `B$S2R4` | the graphics drivers, the screen code | 15,352 B |
| `events.c` | `B$STIK` | key input, `play`, `tick` | 3,157 B |
| `read.c` | `B$RSTB` (RESTORE) | `fin`, `bigint`, `stcore` (READ of numbers) | 3,054 B |
| `input.c` | `B$LNIN` (LINE INPUT) | `fin`, `bigint` (INPUT of numbers) | 2,827 B |
| `screen.c` | `B$VWPT` (VIEW PRINT) | the text driver, the bell | 2,247 B |
| `dev/dos/m16/tick.asm` | `B$TICKOFF` | `play`, the speaker | 2,241 B |
| `fre.c` | `B$FRSD` | the far heap | 1,382 B |
| `sleep.c` | `B$BEEP` | key input | 867 B |
| `play.c` | `B$MUSICTICK` | `tick` | 602 B |
| `file.c` | `B$DSKI` | key input, the OS file layer | 540 B |
| `datetime.c` | `B$DTSR` | the clock, the ports | 527 B |

- Hosts: the POSIX recipes (`tests/qb_x86_64_host.rs`, `tests/qb_x86_32_host.rs`, `tests/qb_arm64.rs`, `tools/link-qb-sdl.sh`) compile every runtime source into each program, with no archive, so objects do not matter there.
- Host link recipe: with `-ffunction-sections -fdata-sections -Wl,--gc-sections`, x86-64 text is 113,372 -> 40,343 B for sieve (-73 KB) and 113,389 -> 37,760 B for crc (-76 KB). These recipes are test and development links: the bench's host cells count the program's object, its executable sections (`code_bytes`, `tools/sizes.py` through `tools/bench/native.py`), not the linked image.
- Mechanism, if built: split an object where a bench or run-test program pays for it, as that split did (same public symbols, no byte grown at any program); a closure test per split.
- Reopen with a public program whose link carries one of these.

## Switch tables stay in data (2026-12-19)

- switch/bq16 -O2: data 25 B (BC_DATA 6, BC_DS 3, BC_SA 4, BC_CN 12: the SELECT's lookup table) against bc's 19. bc compiles SELECT to compare chains: code 1,128 B against our 508.
- switch/c -Os: data 12 B against bcc's 0. Ours is smaller in total.
- Both win on the verdict's axes (clocks at -O2, total at -Os), so neither is a worse cell. `tools/bench/worse_cells.py` notes data and static; it does not list them.
- Tables in CS cost a `cs:` prefix per use: +1 B per site, and +1 clk per hot site. Dropped.
