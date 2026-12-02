# QB m32 486-model clock table, 2026-12-02

Detclock QB m32 build, 14 bench programs scaled to ~4-5M in-exe instrs, qemu-i386 per-instruction trace priced by the compiler's 486 table (vsgcc harness.cost; imul r,r/m,imm by its immediate, other mul/imul bounded lo/hi), outside-exe excluded. Stamps: on = fa512e229f (clean), off = fa512e229f + local 2-line edit (SD446-MUL fallbacks removed), pure = ede6cde8d9 + divide fallback only removed (O2), gcc-15 / clang pin by qbclock. 

```
O1: ratios of 486-model clocks (lo=unknown multipliers at the least, hi=at the most), in-exe instrs, perf instr:u; per program, then geomean/worst
prog         on_clk_lo    off/on     aa/on    aa2/on    gcc/on  clang/on   hi:off/on  insn:off/on perf:off/on  unkmul bad
arrays         8367860    1.0014    1.0000    1.0001    1.5900    1.2611      1.0014     0.9984     0.9986     120 0
arrparam       6799030    1.0017    1.0000    1.0001    1.4346    1.1859      1.0017     0.9985     0.9987     142 0
calls          9025854    1.0013    1.0000    1.0001    1.2753    1.2451      1.0013     0.9988     0.9989     153 0
dbl_fn         2444512    1.0049    1.0000    1.0003    1.3608    1.1812      1.0049     0.9936     0.9959     152 0
for_int        5973919    1.0020    1.0000    1.0001    2.5274    1.4985      1.0019     0.9984     0.9986      93 0
int_index      5835388    1.0020    1.0000    1.0001    2.9248    1.7019      1.0020     0.9983     0.9985      94 0
int_math       8960968    1.0013    1.0000    1.0001    2.6144    1.3895      1.0013     0.9984     0.9986      89 0
intloop        8327535    1.0014    1.0000    1.0001    2.5257    1.3774      1.0014     0.9983     0.9985      85 0
localarr       5263861    1.0022    1.0000    1.0001    1.3955    1.0963      1.0022     0.9981     0.9985     112 0
locelem        8005860    1.0015    1.0000    1.0001    1.5435    1.1980      1.0015     0.9983     0.9985     167 0
single         6696823    1.0018    1.0000    1.0001    1.6003    1.1190      1.0018     0.9983     0.9985     117 0
sng_math       8140764    1.0015    1.0000    1.0001    1.9820    1.2318      1.0014     0.9983     0.9985     123 0
strings        8736563    1.0014    1.0000    1.0001    1.6003    1.0455      1.0014     0.9986     0.9989      99 0
subcalls       6099578    1.0019    1.0000    1.0001    1.2768    1.1329      1.0019     0.9985     0.9987     123 0
GEOMEAN                   1.0019    1.0000    1.0001    1.7582    1.2511      1.0019     0.9981     0.9984
off/on worst-for-on dbl_fn 1.0049, best-for-on calls 1.0013
```

```
O2: ratios of 486-model clocks (lo=unknown multipliers at the least, hi=at the most), in-exe instrs, perf instr:u; per program, then geomean/worst
prog         on_clk_lo    off/on     aa/on    aa2/on    gcc/on  clang/on   hi:off/on  insn:off/on perf:off/on  unkmul bad
arrays         8363986    1.0014    1.0000    1.0001    1.3903    1.1918      1.0014     0.9984     0.9986     110 0
arrparam       6809684    1.0017    1.0000    1.0001    1.2773    1.1705      1.0017     0.9985     0.9986     132 0
calls          9044858    1.0013    1.0000    1.0001    1.1381    1.1233      1.0013     0.9988     0.9989     143 0
dbl_fn         2441229    1.0049    1.0000    1.0003    1.1772    1.1671      1.0049     0.9935     0.9991     133 0
for_int        5971856    1.0019    1.0000    1.0001    2.2443    1.0959      1.0019     0.9984     0.9986      90 0
int_index      5831998    1.0020    1.0000    1.0001    2.6008    1.1953      1.0020     0.9983     0.9985      91 0
int_math       8958074    1.0013    1.0000    1.0001    2.3822    1.0876      1.0013     0.9983     0.9986      86 0
intloop        8326306    1.0014    1.0000    1.0001    2.2835    1.1146      1.0014     0.9983     0.9985      82 0
localarr       5014248    1.0023    1.0000    1.0001    1.2605    1.1705      1.0023     0.9981     0.9985     109 0
locelem        8001298    1.0015    1.0000    1.0001    1.3711    1.1629      1.0015     0.9983     0.9985     157 0
single         6693878    1.0018    1.0000    1.0001    1.3478    1.1969      1.0018     0.9983     0.9985     106 0
sng_math       8137475    1.0014    1.0000    1.0001    1.7213    1.1193      1.0014     0.9982     0.9985     113 0
strings        8033926    1.0015    1.0000    1.0001    1.3218    1.0757      1.0015     0.9985     0.9988      96 0
subcalls       6115567    1.0019    1.0000    1.0001    1.1803    1.0827      1.0019     0.9985     0.9987     120 0
GEOMEAN                   1.0019    1.0000    1.0001    1.5525    1.1388      1.0019     0.9980     0.9986
off/on worst-for-on dbl_fn 1.0049, best-for-on calls 1.0013
```

```
O3: ratios of 486-model clocks (lo=unknown multipliers at the least, hi=at the most), in-exe instrs, perf instr:u; per program, then geomean/worst
prog         on_clk_lo    off/on     aa/on    aa2/on    gcc/on  clang/on   hi:off/on  insn:off/on perf:off/on  unkmul bad
arrays         8362664    1.0015    1.0000    1.0001    1.2785    1.1749      1.0015     0.9985     0.9986     110 0
arrparam       6808206    1.0018    1.0000    1.0001    1.2004    1.1202      1.0018     0.9985     0.9987     132 0
calls          9043238    1.0013    1.0000    1.0001    1.0109    1.1132      1.0013     0.9989     0.9990     143 0
dbl_fn         2439949    1.0051    1.0000    1.0003    1.0861    1.1199      1.0051     0.9938     1.0011     133 0
for_int        5970649    1.0020    1.0000    1.0001    0.9878    1.0807      1.0020     0.9984     0.9986      93 0
int_index      5830695    1.0021    1.0000    1.0001    2.2223    1.1797      1.0021     0.9984     0.9986      91 0
int_math       8956812    1.0013    1.0000    1.0001    1.8058    1.0774      1.0013     0.9984     0.9986      86 0
intloop        8325068    1.0014    1.0000    1.0001    1.7462    1.1037      1.0014     0.9984     0.9986      85 0
localarr       5012738    1.0024    1.0000    1.0001    1.2433    1.1469      1.0024     0.9981     0.9986     109 0
locelem        7999797    1.0016    1.0000    1.0001    1.2663    1.1515      1.0016     0.9984     0.9986     157 0
single         6692592    1.0018    1.0000    1.0001    0.9644    1.1728      1.0018     0.9984     0.9986     106 0
sng_math       8136196    1.0015    1.0000    1.0001    1.0335    1.1081      1.0015     0.9983     0.9985     113 0
strings        8032627    1.0016    1.0000    1.0001    1.1297    1.0642      1.0016     0.9986     0.9989      96 0
subcalls       6114080    1.0020    1.0000    1.0001    1.0160    1.0678      1.0020     0.9986     0.9988     122 0
GEOMEAN                   1.0019    1.0000    1.0001    1.2430    1.1194      1.0019     0.9981     0.9988
off/on worst-for-on dbl_fn 1.0051, best-for-on calls 1.0013
```

## Divide-reaching probes (O2, same instrument)

Probes: TIMER (dev_clock_fine), TIME$/DATE$, TIME$=/DATE$=, BEEP (B_BEEP), LOCATE/COLOR (cn_*), PRINT. Reached differing functions: dev_clock_fine (TIMER, 201,000 executions), B_BEEP, headless_clock_set; pclk_jiffies and B_SLEP are not reached (SLEEP spins the simulated clock, 500M instrs, dropped). cn_* differ only by call offsets. Columns: clocks / on.
```
prog        on_clk      off/on   pure/on   aa/on   aa2path/on  gcc/on clang/on | insn off/on pure/on
d_beep         162313  1.0696  1.0001  1.0000  1.0038      1.595 1.774 | 0.9360 0.9999
d_console     1933146  1.0058  1.0000  1.0000  1.0003      1.238 1.161 | 0.9946 1.0000
d_print       1601073  1.0071  1.0000  1.0000  1.0004      0.996 1.138 | 0.9925 1.0000
d_timedate    2395673  1.1214  1.0000  1.0000  1.0003      1.258 1.207 | 0.9512 1.0000
d_timer       1696633  1.1225  1.0654  1.0000  1.0004      1.240 1.245 | 0.8896 0.9098
d_timeset     1385431  1.0642  1.0065  1.0000  1.0004      1.163 1.219 | 0.9691 0.9898
```
## Hardware cycles:u (sanity bound)
`perf stat -e cycles:u`, `setarch -R`, `taskset` core 3, min of 7, load1 14-17 (start 14.2, end 16.7). Runs at load 36-43 were unusable (same build twice: 0.57..1.49).

| level | A/A geomean (min..max) | off/on geomean (min..max) | gcc/on | clang/on |
|---|---|---|---|---|
| O1 | 1.0015 (0.988..1.020) | 0.996 (0.982..1.007) | 1.303 | 1.034 |
| O2 | 0.9996 (0.973..1.023) | 1.000 excl. localarr (0.978..1.014) | 1.269 | 1.015 |
| O3 | 0.9967 (0.988..1.006) | 0.997 (0.983..1.009) | 1.194 | 1.016 |

- A/A spread is up to 2-3% per program: the column bounds nothing finer; off and on are equal within it.
- O2 `localarr` read off/on 1.39 once; a rerun (9 runs, on/off/aa twice) gave 1.00, so it was noise.
- Rank order on hardware (gcc slowest, clang ~on) matches the model's order but not its size (model gcc/on 1.76 / 1.55 / 1.24, clang 1.25 / 1.14 / 1.12): the 486 table is not a Zen clock.
- Divide-reaching probes, off/on: beep 0.950, console 0.988, print 0.998, timedate 0.975, timer 0.987, timeset 1.008; `pure` (divide fallback only) 0.948 / 1.000 / 1.006 / 0.990 / 0.990 / 1.007, aa 0.944 / 0.991 / 1.009 / 0.989 / 1.000 / 1.004. Off is not slower anywhere beyond the A/A spread; the model's 6-12% on the probes is not seen on hardware.
- Verdict: no hardware gain from SD446-MUL or the divide fallback. Under the 12-31 rule the model's own-table gain (+0.19%) is not a clear gain: both drop unless a 486-accurate reader shows one.

## Instrument notes
- The first replay priced every `imul` at the 13-clock minimum (its multiplier is unknown in a trace) and showed SD446-MUL off 0.02% faster, which favours `imul`. Now `imul r, r/m, imm` is priced by its immediate and the other `mul`/`imul` (82-157 executions per program) are bounded by the least and the most; both bounds agree.
- The clocks come from the same table the compiler prices with, so a gain of the priced form is partly by construction. A 486 model and a Zen 5 flipped ours against clang in 2 of 3 trivial loops; the table is the judge, hardware a sanity bound.
