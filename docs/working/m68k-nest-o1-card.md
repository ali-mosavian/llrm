# UNROLL-NEST-O1: decide the nest refusal in the first trial (owner m68k, fix or retire by 2027-01-14)

At -O1 the nest trial unrolls loops with a subloop up to the pin's threshold and keeps the module where the price says so. Four nests shrink and gain 93-99%; nests that grew the module gained 0.3-2.2% in the price and lost clocks when run (one program: +691,494 clk on the 68000 for +138 B).

Now: a trial whose nests grow the module runs again with the nests refused (`trial::with_nests_refused`), so the loops beside the nests are judged as before. Cost, QuickrBasic -O1 compile instructions: +8.80% (68000) / +8.25% (68020) over the set, median 0, five modules (+86%, +72%, +61%, +45%, +43%).

To do: make the refusal inside the first trial compile, per loop, so no second compile runs (the IR-level estimate of the nest's unrolled size against its rolled size, or the finished size of each unrolled loop by function). Exit: the second compile gone with the corpus result unchanged (two cells, -695,838 clk on the 68000), or NEST-O1 retired. If the fix is not in by 2027-01-14 the refusal goes back to dropping the whole trial where a nest grows (no compile cost; five small wins lost, +14.7 K clk on the 68000).

Measure: `tools/m68k_clk.py` at -O1 on `tests/run/c` before and after, and the instructions:u of `llrm-cc -c` over the QB modules.

## Tried 2026-12-17 (no head)

- IR estimate per loop (`never_grows` on the nest in the first trial compile): refused a nest that shrinks (`rotate_smalls_nest_over_its_tables_is_unrolled_at_o1_too` fails). The pin's cost analysis skips a loop with a subloop, so only finished code shows the folding.
- Per function after lowering: keep the one trial compile, take the base build's version of each nested function whose own bytes grow, then run the same verdict on the mixed cut. No second compile; QuickrBasic -O1 compile instructions -7.1% (68000) / -6.9% (68020), five modules -46%, -25%, -22%, -16%, -5%. Not identical at -O1: 3 corpus programs and 3 QuickrBasic modules differ on each CPU. Clocks: `known_loads_walks` +0.47% (-102 B), `int64_divmod_edges` +0.03%, `shift_two_counts` -0.9% (68000); QuickrBasic code -82 and -126 B in two modules, +4 B in one. -O2, -O3, -Os identical.
- Blocked on the mechanism: the function came across by printing its body and parsing it into the other build's module. No IR function import between modules exists (`clone_function` is within one module), so the structural form is a larger change; it is not built.

Choice (owner m68k): build the import for -7% compile at -O1 with clocks within 0.5%, or keep today's second compile until 2027-01-14.
