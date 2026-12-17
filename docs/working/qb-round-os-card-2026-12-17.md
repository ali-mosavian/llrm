# QB rounding at -Os: decision card (2026-12-17)

BASIC rounds each SINGLE and DOUBLE assignment to its type, as BC does (#11766). Without it, `x87_assign_round.bas`, real_print and real_print_wide print digits BC does not. The rounding is a store per assignment, and the -Os bytes rule (net growth 0 over `tools/os_bytes.py` x86-m16) refuses it.

- Growth, x86-m16 -Os .EXE: floats +16, fpbench +48, jpeg_single +32, nbody +16, nbody_single +48, stft_single +32 B; net +192 B. No other program changes.
- Cause: 31 added `fstp [bp-n]` (3 B each, 93 B of code) and the reloads after them. Folding a reload into its reader saves about 2 B; a value read twice or more is smaller kept in a register. No assignment in the six is exact in its type, so none can be elided.
- BC 4.5 /O with BCOM45.LIB, same sources, .EXE: 26436, 30370, 47482, 29970, 26932, 36006 B. All six stay at a third to a half of BC's size.
- QB 187 programs, -Os code: +0.71% m16, +0.40% m32.

Decision for the user, by 2027-01-14:
1. Rounding stays the default, and the -Os bytes rule excuses programs whose growth is the rounding store.
2. Rounding is the default at -O1 to -O3 only; -Os keeps 80-bit values and prints BC's digits only where no excess precision reaches them.

Owner: x87.
