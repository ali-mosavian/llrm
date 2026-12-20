# m68k address-register loads: the live-range-overlap guard

`address_loads` (`crates/target/llrm-m68k/src/addrload.rs`, DEVIATE M68K-AREG-LOAD) gives a loaded pointer an address register when it is
addressed at least twice and more often than it is used as data. QB bytes fell (Os -358 B 68000, -280 B 68020; O2 -1.8 KB). One module grew:
`synth.c` `voice` at -Os on the 68020, frame 540 -> 548 B, +68 B in the module.

## What is known
- `voice` has more live pointers than address registers. The pass promotes more of them; the allocator then reorders its choices from early in
  the function and adds two 4-byte slots. About a third of the 5,400 lines differ after stack offsets are normalised: no single vreg is the cause.
- A cap on the number of promoted registers per function does not fix it (4: equal to the pass; 2: +8 B at 68020 Os, `voice` unchanged).
  The count is the wrong measure: what costs is how many promoted ranges are live together.

## Guard
- Per function, take the candidates in order of (address uses - data uses), then of use count.
- A candidate's range is the span of its definition to its last use in block order.
- Promote a candidate only while the peak number of promoted ranges live at one point stays within the address registers the function can allocate
  (a2-a5 once a0/a1 are the scratch pair and the frame register is out).
- The rest stay in data registers, as before the pass. One rule for every function; no table of names.

## Fail-first fixture
- `crates/target/llrm-m68k/tests/all/an_load.rs`: a function with more simultaneously live pointers than address registers, each addressed twice or
  more in a loop. Assert the frame is no larger than with the pass off, and that a function with few live pointers still gets its `movea`s
  (the pass is not switched off).
- It must fail on the tip: frame grows by 8 B or more.

## Measure
- a QB module at Os, 68020, back to its pre-pass size; all QB `.text` at Os and O1-O3 keeps the gains (-2 KB at O2/O3 on both CPUs).
- Corpus clocks: no cell worse than the pass without the guard.

## Result (2026-12-15): negative, the guard is dropped
The overlap guard was built (liveness over the promoted and existing address-register vregs, promote while no point holds more than N) and run on a QB module at -Os, 68020, with N from 0 to 100 on one binary:

| N | `.text` | `voice` |
|---|---|---|
| pass off (before #11685) | 20,032 | 15,368 |
| 0, 1, 2 | 20,032 | 15,368 (nothing promoted in `voice`) |
| 3, 4 | 20,134 | 15,470 |
| 5, 6, 7, 100 (the pass as landed) | 20,100 | 15,436 |

`voice` grows (+68 B) with any promotion at all; the guard either promotes nothing there (N <= 2) or is worse (+102 B at 3 and 4) or does nothing (N >= 5). The cost is the allocator's reshuffle of one very large function, not pressure on the address registers. A 10-pointer loop fixture also showed no harm unguarded. Negative result, kept: M68K-AREG-LOAD is renewed to exit 2027-01-14 (re-measure by 2027-01-07, owner m68k); the +68 B stays as a known loss against -358 B (68000) and -280 B (68020) over the 125 modules.
