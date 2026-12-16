# m16 x87: waits, control-word switches, fxch (card, owner w12, exit 2027-03-14)

Compared with the pin only; the best-of-all table (gcc, clang, Open Watcom) is pending (docs/working/x87-best-of-all-card.md).

Measured on the QCport m16 -Os exe built at tip d9710a5db3 (static `ndisasm` counts, exe totals only: per-function counts of the Borland build are unusable, inlining differs). Pin d1106deb71cc. No deviation, no row.

- **`wait`**: our C output has none; the only emitter is the BASIC-module `fistp` bracket (`floatassign.rs:210`, [native-fpu-waits](../reference/semantics/native-fpu-waits.md)). The 183 `wait` in the exe are in the linked library code; Borland's 2,425 are its per-operation `fwait`. No option is built until the user answers whether BASIC is meant.
- **`fnstsw`**: 1,013 against Borland's 920, compare results that branches read; not switchable.
- **`fnstcw`/`fldcw`**: 435 against 6, but Borland converts in a helper (3 control-word insns plus a call, 164 call sites). Ours: 293 conversions in 142 regions, hoisting already present (`_truncating`, `floatalloc.rs`), about half Borland's switches per conversion and call-free.
- **Open**: 26 of 142 regions (18%) are followed by the next region in one branch-free stretch, 24 with a rounding op between. Upper bound 26 pairs = 52 of 435 control-word insns (12%), legality unchecked, ~4 clk per removed pair on the 486, small against frame time: low value, no code.
- **`fxch` / `fld st(i)`**: Borland 124 / 87 against our 1,166 / 493, but against the pin on the same IR we are at or below it. fxch pin/ours: 150/77, 144/126, 146/136; fld st(i): 29/35, 33/34, 69/75 (three modules: pin `opt default<O2>` (functions marked optsize) then `llc -O2`, i486; ours `llc -O2 -march=i486 --isel=dag`). Borland keeps values in memory (3,558 stores against 2,633), so its fxch count is not a bar.
- **Caveat**: the IR went through a scratch shim that flattened the far-pointer address space for the stock pin `llc` (only ` addrspace(1)` removed and `addrspacecast ptr to ptr` rewritten; every other line identical). Totals only.
- **Timing**: no clock or millisecond figure is claimed here; a benchmark time quoted for this exe was not produced or re-run by w12.
