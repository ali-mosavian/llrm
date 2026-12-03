# m68k freestanding clocks (68000 and 68020)

The QB build links glibc and runs `movew %sr,%d2` (flag save, 68000 only), which qemu's 68020 rejects (exception 8, before the program runs): 68000 clocks of QB programs are unmeasured. A freestanding program has no glibc and runs under `qemu-m68k -cpu m68000`.

Method: `tests/run/c/NAME.c` through `llrm-cc` (`LLRM_CC_TARGET=m68k-68000|m68k-68020`) and through `m68k-linux-gnu-gcc -O2 -msoft-float` (the bar), linked with this `_start` and `report`, libgcc last:

```
_start: jsr main; move.l %d0,%d1; moveq #1,%d0; trap #0
report(v): write(1, decimal(v) + "\n") by `trap #0`, no division (libgcc's is 68020-only)
m68k-linux-gnu-ld -static -o x start.o prog.o stub.o $(m68k-linux-gnu-gcc -m68000 -print-libgcc-file-name)
CYCLES_CPUS=68000 setarch -R target/release/examples/cycles --exe x     # clocks, instructions
```

A program counts only if its stdout equals `NAME.out` on every build (gate); the empty program is priced as the positive control (a real program runs 100 to 10,000 instructions above it); the first 25 programs are priced twice (A/A: 0 difference, the model is deterministic).

`computed_goto.c` -O2 (clk, instructions, text B):

| build | 68000 | 68020 |
|---|---|---|
| gcc 15 | 4,050 / 309 / 210 | 1,490 / 262 / 176 |
| stack beneath #11203 | 3,916 / 328 / 356 | 1,580 / 293 / 328 |
| #11203 alone | 4,124 / 359 / 390 | 1,716 / 324 / 370 |
| #11203 + symbol `lea` CSE | 3,988 / 338 / 362 | 1,634 / 303 / 338 |
| pin clang -O2 | 4,780 / 408 / 480 | 1,978 / 395 / 478 |
