# KNOWN-LOADS-WALKS: name the register-allocation cause (owner m68k, first named cause by 2027-01-14)

Cell: `known_loads_walks` 68000 -O2, 1.230x gcc in clocks. One function of about 250 blocks of nested loops on bytes. Instructions: ours 1174, the pin's llc 1254, gcc 815. `move` is 386 against gcc's 171; loop bounds are reloaded from the stack, and an `i1` stays a byte across loops (`seq`, `and.b #1`, `beq`).

The gap to gcc is not one pass and has no fix that mirrors the pin: ours is already 6% below the pin.

To do by 2027-01-14: name the allocation or coalescing decision that makes the extra moves (count `move` by origin: split copies, rematerialised constants, copies at block boundaries; `LLRM_DEBUG=counts` on this unit), and open one fix card per named cause. Exit by 2027-03-13: a fix for the named cause with the instruction count down, or the row stays an open loss against gcc with the cause recorded.

Measure: `tools/m68k_clk.py` at 68000 -O2 on `tests/run/c/known_loads_walks.c`, ours against gcc.
