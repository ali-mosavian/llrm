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
- QB Os 68020 `synth.c` back to its pre-pass size; all QB `.text` at Os and O1-O3 keeps the gains (-2 KB at O2/O3 on both CPUs).
- Corpus clocks: no cell worse than the pass without the guard.
