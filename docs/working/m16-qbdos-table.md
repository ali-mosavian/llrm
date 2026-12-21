# m16 QB-DOS table at e732e3ba63 (2026-12-21)

The QB 4.5 programs of the bench (`bench.py --lang bq16`), 32 of them, built by llrm-qb at e732e3ba63; every cell is the same as at dbc87ac2adb1. O2 is judged by priced clocks, Os by bytes (the m16 owner table's total: code plus static), as tools/verdict.py rules. `tools/bench/worse_cells.py` judges both: 32 cells at each level, none worse; `--ratios` prints the list.

The references (bc, pds71, vbdos) have one level, /O, stored as O2, so an Os cell of ours is held to the best reference's /O total.

Geomean of ours over the best: O2 0.180 (0.233 without hanoi), Os 0.680 (0.687 without hanoi). hanoi's O2 cell is a fold, read from the linked image: its pegs are unused, so dead-argument elimination drops them, the two recursive calls become one, and the kernel runs 14 calls; it prints 8191. clang does the same at -O1. Compile ms is llrm-qb's wall time with the bench's arguments at -O2, median of three, at dbc87ac2adb1; parity was not timed.

| Program | O2 priced clocks | best | ratio | Os bytes | best | ratio | compile ms |
|---|---|---|---|---|---|---|---|
| bintree | 200,178 | 1,040,329 (bc) | 0.192 | 431 | 876 (pds71) | 0.492 | 30.0 |
| crc | 1,897 | 17,065 (pds71) | 0.111 | 235 | 376 (bc) | 0.625 | 14.0 |
| dot | 62,796 | 305,444 (bc) | 0.206 | 299 | 527 (pds71) | 0.567 | 23.8 |
| fib | 323,232 | 4,487,821 (bc) | 0.072 | 162 | 256 (pds71) | 0.633 | 12.7 |
| floats | 110,199 | 123,127 (bc) | 0.895 | 233 | 270 (bc) | 0.863 | 16.1 |
| fpbench | 187,314 | 277,346 (bc) | 0.675 | 716 | 1,151 (bc) | 0.622 | 31.1 |
| frames | 10,374,483 | 99,493,514 (pds71) | 0.104 | 240 | 492 (pds71) | 0.488 | 23.7 |
| grep | 38,331,075 | 507,399,145 (pds71) | 0.076 | 1,036 | 1,677 (pds71) | 0.618 | 49.3 |
| hanoi | 210 | 3,555,285 (bc) | 0.000 | 144 | 300 (pds71) | 0.480 | 11.5 |
| histo | 201,039 | 441,498 (pds71) | 0.455 | 8,937 | 9,060 (bc) | 0.986 | 21.7 |
| huge | 2,468,200 | 27,825,062 (pds71) | 0.089 | 351 | 371 (bc) | 0.946 | 21.0 |
| jpeg_fixed | 126,754,126 | 1,050,720,706 (bc) | 0.121 | 32,935 | 35,590 (vbdos) | 0.925 | 305.9 |
| jpeg_single | 120,394,522 | 482,198,993 (pds71) | 0.250 | 33,233 | 35,699 (vbdos) | 0.931 | 313.3 |
| lru | 194 | 1,139 (pds71) | 0.170 | 448 | 715 (pds71) | 0.627 | 17.2 |
| mandel | 1,127,027 | 9,050,419 (pds71) | 0.125 | 315 | 508 (pds71) | 0.620 | 16.5 |
| matmul | 25,809 | 93,470 (pds71) | 0.276 | 500 | 721 (pds71) | 0.693 | 27.2 |
| nbody | 411,931 | 687,228 (bc) | 0.599 | 661 | 1,213 (bc) | 0.545 | 29.5 |
| nbody_fixed | 6,316,917 | 36,265,146 (pds71) | 0.174 | 655 | 1,069 (bc) | 0.613 | 28.3 |
| nbody_single | 9,204,123 | 14,456,225 (bc) | 0.637 | 577 | 847 (pds71) | 0.681 | 24.7 |
| parity/parity | 1,205 | 2,104 (bc) | 0.573 | 217 | 336 (bc) | 0.646 | - |
| particle | 292,297 | 926,883 (pds71) | 0.315 | 1,762 | 2,103 (pds71) | 0.838 | 25.3 |
| queens | 352,248 | 1,272,260 (pds71) | 0.277 | 369 | 480 (pds71) | 0.769 | 27.4 |
| quicksort | 292,570 | 1,051,004 (pds71) | 0.278 | 424 | 731 (pds71) | 0.580 | 30.1 |
| ring | 77,246 | 317,879 (bc) | 0.243 | 207 | 308 (bc) | 0.672 | 15.0 |
| scroll | 520,731 | 3,733,200 (pds71) | 0.139 | 8,213 | 8,376 (bc) | 0.981 | 17.8 |
| shellsort | 16,298 | 103,760 (pds71) | 0.157 | 353 | 614 (pds71) | 0.575 | 20.8 |
| sieve | 35,452 | 84,639 (pds71) | 0.419 | 304 | 375 (pds71) | 0.811 | 20.0 |
| stft_fixed | 26,232,327 | 144,766,051 (pds71) | 0.181 | 6,021 | 7,513 (pds71) | 0.801 | 55.1 |
| stft_single | 260,458,329 | 440,737,010 (bc) | 0.591 | 5,889 | 6,811 (bc) | 0.865 | 54.0 |
| switch | 509,914 | 4,084,687 (pds71) | 0.125 | 410 | 1,089 (pds71) | 0.376 | 21.4 |
| textfill | 54,132 | 140,710 (bc) | 0.385 | 201 | 373 (bc) | 0.539 | 15.1 |
| tile | 10,278 | 48,700 (pds71) | 0.211 | 8,375 | 8,553 (pds71) | 0.979 | 18.1 |
