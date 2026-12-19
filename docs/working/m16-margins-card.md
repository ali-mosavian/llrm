# m16 lowest-margin cells and the jpeg compile remainder (card, 2026-12-19)

Cause reads from the four-language bench table at 84147dfa5f (c, nib, bq16, bas; O1-O3 and Os). No fix applies: each cell below is a property of the program, of the measure, or a single site. Review 2027-01-14. The m16 references are ow, bcc, tc and tcpp for C and bc, pds71 and vbdos for BASIC; m16 has no gcc or clang columns.

| Cell | Ratio to best | Cause |
|---|---|---|
| floats bq16 O2 | 0.895 (bc) | About 110 clocks per iteration, 73 of them the 486's `fdiv`. `fmul` and `fadd` take 21, the store and reload that round the DOUBLE take 11 (QB semantics), and loop control 4. The loop is FDIV-latency bound. |
| histo, scroll, tile bq16 Os | 0.986, 0.981, 0.979 | About 8 KB of the program's own static array is in both totals. Code alone: 218 vs 337, 200 vs 357, 170 vs 340 (0.50 to 0.65). An artifact of the measure. |
| huge bq16 Os | 0.946 (bc) | Code 338 vs 354, mostly the REDIM and ERASE calls, the descriptor zeroing (`rep stosw`, 23 words) and the huge-pointer segment walk. The first nest's outer loop spills four values because `edi` holds the divisor 251. One dead `xor ax, ax` before the second nest: a single site. |

jpeg compile remainder: after the frontend fix in `perf(qb): walk the loop CFG once`, jpeg_single compiles in 3.5 times stft_fixed's time for 2.7 times the code (bench flags, no `-g`). The excess is spread evenly: frontend, register allocation and peephole each take about 4.3 times stft's share. No pass is an outlier.

Nib against plain C at -Os (code bytes, 2026-12-19, 18d07e7956): Nib emits 22 to 52 percent more for the same kernels (grep 763 against 488, stft_fixed 1456 against 1026, jpeg_single 3276 against 2619). Most of it is the language, not a frontend gap, and a C twin that carries the same semantics (`bench/<program>/twin`) closes all but 2 to 14 percent of it:

| Cause | Size | Kind |
|---|---|---|
| Index checks against the array length | twin minus plain C: grep +199, stft_fixed +401, jpeg_single +378 | semantics |
| Zero-initialised locals | matmul's whole +28 (3 `rep stosw`); LLVM's DSE also keeps a memset a later loop overwrites | semantics |
| Checked shifts (`N$ESHF`) | 3 sites in jpeg, about 15 B each | semantics |
| std.io's buffered `File` in place of an extern read | jpeg `next_byte` 150 against 71; 190 B of file calls per program | library |
| A file passed as a parameter where C uses globals | a spill in each call loop of jpeg's `receive` and `get_bit` | program shape |

The frontend gaps found are a scope-end drop of a local bound to a string literal (38 sites) and the copies a moved `File` leaves (two 128 B copies per open).

Parked, 2026-12-19: the moved `File`'s copies. Emptying the source at a move ends in exact zero stores that GVN forwards to the reader's `pos`/`len` loads, which kills the copy loop. Without that emptying, the stores merge into one memset, the loads stay and so does the loop (+88 B at -Os on `io_skeleton`). The pin's `opt -O2` keeps the loop on both inputs, and the pin's m16 clang puts allocas in space 0 (no `A5`) as ours does, so this is no pin gap. The forwarding steps through the reader's `addrspacecast` in both LLVM and ours (`stripAndAccumulateConstantOffsets`), so that cast is not what stops it.
