# M64-WORSE-CELLS: the m64 bench cells still worse than best (card, owner m64, re-measure 2027-01-14, exit 2027-03-13)

TL;DR: QB bench instrs:u at tip d9710a5db3, m64: four cells worse than best beyond the A/A noise (0.00000): single.bas O3 +5.0% (gcc), the QB bench program at O3 +1.2% (gcc), strings.bas Os +3.8% (pin), localarr.bas Os +1.2% (pin). Os is judged by bytes, O3 by instructions.

## single.bas, -O3, 156.73M vs gcc 149.20M (+5.0%): row QB-O3-SINGLE-IFCVT
Traced: see `qb-o3-cause-cards-2026-12-06.md`. One handler (`sngl_cmp` in `exec_loop`): gcc keeps `test; js`, we and the pin emit `cmovns`. gcc's choice is RTL if-conversion (`noce_*`), a pass outside the pin.
Counted at 8a4e3b03e4 (callgrind, per mnemonic): the handler runs 1,504,500 times and costs +5.0 instructions per dispatch (156.46M v 148.94M). Ours runs the abs-select as `mov; neg; test; cmovns` twice, always; gcc `test; js` and skips the `neg`. Ours also has the tail-merged `jmp` into the shared cell (one more `jmp` per dispatch). A cheap-arm select-to-branch rule would be fitted to instrs:u (clocks may favour the cmov): parked, owner m64b, re-measure 2027-01-14.
The pin's llc -O3 on our `exec_loop` IR emits the same `and; mov; neg; test; cmovns` (15 cmovns, ours 16): parity; gcc's `test; js` is beyond the pin. exec_loop also keeps 14 cmov-LE where the pin has 17 (cmov 32 v 34): the pin's llc on our IR gives the pin's 17, so the cause is our backend. One BranchFolder merge more (29 v 28 cmovs) and two dispatch tails of 11-12 instructions that placement does not copy (limit 10, `TailDuplicator.cpp:617-618`; the pin copies them, its MIR holds fewer). Limit 10/11/12 on `single`: 157,452,300 / 149 / 260 instructions, no lever.

## A QB bench program, -O3, 122.89M vs gcc 121.41M (+1.2%): row QB-O3-DBLFN-BODY
FUNCSPEC-O3 took it from 141.39M (+16.5%). Residual: the switch function is inlined into its two callers by both compilers (no symbol for it in either binary). The second caller is 115.1M ours against gcc 101.8M plus its `control.constprop` clones 7.3M (clones of `control`, not of the switch function): the inlined body is +5.5% on ours, hidden in the total by cheaper `dubl_fn` and `exec_loop`. Untraced beyond that perf split; no first differing pass.

## localarr.bas, -Os, 174.94M vs pin 172.85M (+1.2%), bytes +371 vs gcc: row QB-OS-LOCALARR
The units `stmts.c` (`stmt_dim`) and `array.c` (`arry_dim`) are +109 B and +262 B over gcc (5076 vs 4967, 6005 vs 5743) and 457 B and 1293 B under the pin. Instructions: `stmt_dim` + `exec_loop` 173M ours, `stmt_dim` + `arry_dim` + `exec_loop` 173M pin, split differently by inlining; the DIM loop is 22 instructions per iteration ours, 23 pin. Untraced beyond that perf split.
The pin's llc -O2 on our final IR is larger: `array.c` 8675 B v ours 8137, `stmts.c` 7788 v 7516. The instruction gap is the inlining split (the pin inlines `arry_dim` into `stmt_dim`), not the backend; Os is judged by bytes.

## strings.bas, -Os, 295.11M vs pin 284.23M (+3.8%): no row
Bytes win on its units (`string.c` 1864 B vs gcc 2019 and pin 2328; whole host text 324712 vs gcc 366110 and pin 420810). The instruction cost is the D11 size guard: `exec_pop`, a 5-instruction accessor with 20 call sites, stays out of line (18% of the instructions) where the pin inlines it. Family: QB-OS-STRINGS-INLINE, D11-MEM.

## switch* rows kept without ablation (owner midend, review 2027-01-28)
switchlookup D1 and D4, switchvalue D2, switchdead D2, switchpow2 D2, switcharms D3 change behaviour, but no QB or corpus input exercises them and no knob ablates them (0 of 201 QB -O0 switches carry `!prof`). Measure when an input exists; drop the row if it never changes an object.

## m32 select of two constants (diff 2) as setcc arithmetic (review 2027-01-28)
`setcc; add r,r; add r,K` where gcc branches; the pin emits the same as ours (`llc -mcpu=i486 -O3`), so pin parity. Saves 2 to 3 model clocks per execution against a branch: `single` 0.99-1.48% of its clocks (1,504,507 executions), `arrays` 0.57-0.85%, `locelem` 0.56-0.83%, `arrparam` 0.40-0.60%, `localarr` 0.21-0.32%, the other nine 0%. One interpreter code shape (the compare handlers of `exec_loop`), not three programs: no head. Taken ratio of the select's condition is not in callgrind's data; the range is the assumption.
