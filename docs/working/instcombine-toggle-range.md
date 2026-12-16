# TOGGLE-RANGE: a range test over a one-bit toggle

**TL;DR:** `is_letter(upcase(c))` and any range test after a select that moves the value by one bit becomes `and`/`or`, `add`, one compare; QuickrBasic -Os is 12 B (arm64), 165 B (m64) and 176 B (m32) smaller.

- Owner arm64-deviate; review 2027-01-14, exit 2027-03-13. Beyond the pin, which keeps the select (gcc folds it).
- Guard: K a power of two, the tested interval clear of wrap and inside one half-block of 2K with the bit clear (or set for the `or` form); proved for every x at i8 and i16, with seven refused shapes that each differ.
- Fires on the 5-line letters loop on all four targets: m16 170 to 162 B, m32 528 to 520, m64 1000 to 984, arm64 928 to 904.
- The gain at run time is `lexr_init`, a startup routine (-1,237 Ir of 1.7e8); it is not per program.
- `tests/run/c` has about one file with the idiom, so its identity (0 of 211 to 220 files change) is weak evidence.
- Not measured: m16 QuickrBasic (does not compile at m16); m16 bars.
