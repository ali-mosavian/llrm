# m16 lowest-margin cells and the jpeg compile remainder (card, 2026-12-19)

Cause reads from the four-language bench table at 84147dfa5f (c, nib, bq16, bas; O1-O3 and Os). No fix applies: each cell below is a property of the program, of the measure, or a single site. Review 2027-01-14. The m16 references are ow, bcc, tc and tcpp for C and bc, pds71 and vbdos for BASIC; m16 has no gcc or clang columns.

| Cell | Ratio to best | Cause |
|---|---|---|
| floats bq16 O2 | 0.895 (bc) | About 110 clocks per iteration, 73 of them the 486's `fdiv`. `fmul` and `fadd` take 21, the store and reload that round the DOUBLE take 11 (QB semantics), and loop control 4. The loop is FDIV-latency bound. |
| histo, scroll, tile bq16 Os | 0.986, 0.981, 0.979 | About 8 KB of the program's own static array is in both totals. Code alone: 218 vs 337, 200 vs 357, 170 vs 340 (0.50 to 0.65). An artifact of the measure. |
| huge bq16 Os | 0.946 (bc) | Code 338 vs 354, mostly the REDIM and ERASE calls, the descriptor zeroing (`rep stosw`, 23 words) and the huge-pointer segment walk. The first nest's outer loop spills four values because `edi` holds the divisor 251. One dead `xor ax, ax` before the second nest: a single site. |

jpeg compile remainder: after the frontend fix in `perf(qb): walk the loop CFG once`, jpeg_single compiles in 3.5 times stft_fixed's time for 2.7 times the code (bench flags, no `-g`). The excess is spread evenly: frontend, register allocation and peephole each take about 4.3 times stft's share. No pass is an outlier.
