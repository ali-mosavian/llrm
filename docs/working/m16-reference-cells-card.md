# M16-REFERENCE-CELLS: reference cells that print no number

- Owner: w12. Opened 2026-12-17. Review 2027-01-14.
- huge, Turbo C (all levels): `tcc` stops with `Array size too large` on the `huge` input, Turbo C's own 64 KB array limit. Not ours; the cell is no bar.
- stft_single: Turbo C prints 231436518 at every level and Open Watcom 489688200 at -O2 only. The oracle, 78803551, is what gcc, clang, Open Watcom -O1 and -Os and llrm print. Same source, input and harness for all. Cause not narrowed (excess x87 precision in the reference's code is a guess, not shown). These seven cells are no bar either way ([m16 table header](qb-table-m16-12-17.tsv)).
