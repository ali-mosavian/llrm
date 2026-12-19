# QB m68k clocks: scoping (option B)

Cycles are blind for QuickrBasic on m68k: `tools/analysis/qbclock.py` builds m32, m64 and arm64 only, and the m68k QB build's 68000 clocks are unmeasured under qemu (`docs/working/m68k-freestanding-clocks.md`). The table's clock row is the `tests/run/c` corpus (`clocks_corpus`) until this is built.

## What the 14 benches run
- `tools/bench/*.bas`: 14 programs, 31 lines in all (`calls`, `intloop`, `strings`, ...). Each is run as `build/hostperf/basic PROG.bas`: `src/app/basic32.c` (`main`) plus the host platform (`src/plat/host`), the core, and `qbrt`. The hot path is the QB runtime executing the program, which is the code the table's bytes cover.
- The product build links libc, libm and libdl (`make -n build/hostperf/basic`). It uses open/read/write/poll, `signal` + `setitimer` (SIGALRM tick), `clock_gettime`, and `dlopen` (`pext.c`). `insns.c` reads `QB_INSNS`.

## What exists for m68k
- `tools/m68k_exec`: `crt.c` (`report`), `mem.c` (memset/memcpy/memmove/memcmp), `os.c` (the `llrm_os_*` file API over raw `trap #0` syscalls, a `printf`). The qemu trace plus the `cycles` model (`tools/m68k_clk.py`) price a freestanding exe on 68000 or 68020.
- Missing: malloc, stdio, libm (soft float), signals/timers, dlopen, a clock.

## Plan
1. Subset first: `intloop`, `for_int`, `int_math`, `int_index`, `calls`, `subcalls` (integer loops and calls; no strings, no float, no files). Build the runtime on the `llrm_os` platform instead of `plat/host`, with a fixed-step clock (`tools/execcount.py`'s `detclock.c` idea) and no tick thread.
2. Link with the `m68k_exec` stubs, run under `qemu-m68k -cpu m68000|m68020`, price with `cycles`. Positive control: the empty program.
3. Then `strings`, `arrays`, `localarr`, `locelem`, `arrparam` (need a heap: a bump allocator in `mem.c`), then the float benches (`single`, `sng_math`, the QB bench program; soft float from the compiler-rt archive).
4. Column parity: gcc-15 `-msoft-float` with the same flags (`tools/external_flags.py`); same stubs and archive on both sides.

## Effort and risk
- Steps 1-2: about two days. The runtime's host dependencies (heap, clock, tick) must be cut without changing the code under test: the build must differ only in platform files, so the m68k column of `qbbars` still names the same modules.
- Risk: the `qbrt` entry points and the `plat` seam are unread here. Confirm they are small enough before committing to step 3.
