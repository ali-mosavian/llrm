# Pass trace of the QB over-best modules (2026-12-06)

TL;DR: `tools/pass_trace_diff.py` finds the first pass after which ours stays over the pin. The listed worst cells are gcc cells: ours is already under the pin's clang on all of them but m32 synth.c and arm64 table.c, so against clang they have no pass to find. Where clang does beat ours, the gap is the inliner (module.c), loop unroll (array.c), or, not tested on one input, the backend (gdraw.c, pscr.c). On synth.c voice the object gap (m64 +941 instructions, m32 +564) is part mid-end and part backend: on one input the backend is +439 (m64, +2.8%) and +188 (m32), the rest is the IR (`--backend`, same-input tables). Over all modules the porting list is the inliner, instcombine, the instsimplify pair, indvarsimplify and LSR (deficit table).

## Tool

```
cd $QB_TREE; tools/pass_trace_diff.py src/core/mem/module.c --cc-target x86_32-linux --dist DIST --pin-bin PIN/bin -- CC FLAGS
```

Flags are the QB build's own (`make -n -B build/hostperf/basic`, plus the `qbbars.py` row: `-std=c23 -O2 -m32 -march=i486`, `external_flags`), without `-fno-inline-functions`, as the bars use them. `llrm-cc` runs with `--dump` and `LLRM_DEBUG=runs`; a recorder in place of the pin's clang keeps the pre-optimization IR it is asked for, and the pin's `opt -passes='default<On>'` (`-print-changed=quiet -print-loop-func-scope`) and `llc` (`-print-after-all`) run on that file. Both sides reduce every dump to instructions per function; our steps map to the pin's passes through the slot registry in `parity.rs`. A row where one side is ahead in time is not compared, and only a gap that stays (no later row under 10% and 3 instructions) is a divergence.

Instrument checks, per run:
- The input is clang's raw output; ours reads it after llrm-cc rewrites the datalayout line and upgrades lifetimes. Sizes agree at ours's first dump for every function.
- Each run prints an `audit:` line: log against dump counts (m32/m64 -O1 comp.c and pscr.c: 4, 10 and 1 functions have a `walk.again.` run the dump does not keep), pin dumps without a function body, and the pin llc object against clang's own object in instructions (padding left out).
- Found while building it, each with a test: `uselistorder` lines counted as instructions; a trial recompile read as history; the walk's `trial` runs read as history; inlining named `unseen`; a bump the next pass undoes named the divergence (dimsubs, +17, then +2); and, found by review of the first version, the pin's loop-pass dumps carry no `define` so their deltas were lost (every LSR, indvars and loop-instsimplify change read as zero: the old "LSR adds where the pin's changes none" and "render first sustained at lsr" lines were that bug), the pin object was built with a different relocation model than clang's, `--backend` compared each side's own IR (now one file, both llcs), the pin's MIR dumps counted every `Frame Objects:` line (`  fi#3: ...`, 1140 in m64 voice) as an instruction, `slotindexes` MIR lines were not counted, nop padding was counted, and alwaysinline/ipsccp were split from the inliner.
- Needs `LLRM_DEBUG=runs` stage lines (`observe_stages`, llrm-mir): added here, no codegen change.
- gcc has no such trace: `gcc: manual`.

## Which compiler is best (whole bytes, ours / gcc / clang)

| cell | ours | gcc | clang | clang beats ours |
|---|--:|--:|--:|--|
| m64 O1 comp.c | 15720 | 10978 | 17770 | no |
| m64 O2 synth.c | 83303 | 78218 | 84270 | no |
| m64 O2 table.c | 1310 | 606 | 1330 | no |
| m32 O2 synth.c | 82539 | 77529 | 79360 | yes, +3179 of the +5010 |
| m32 O1 comp.c | 14186 | 10808 | 16834 | no |
| arm64 O2 array.c / O1 comp.c | 14572 / 15668 | 10000 / 11743 | 14988 / 16957 | no |
| arm64 O2 table.c | 2104 | 736 | 2064 | +40, not run |
| dbl_fn.bas, single.bas (m64 O3 instr) | 1.18x, 1.05x | best | worse | no: gcc manual |

## Findings (top 3 functions by object bytes, ours minus pin)

| module | functions | first sustained divergence | cause |
|---|---|---|---|
| m32 O2 synth.c | voice +2523 B, render +248, voices +191 | voice: none (IR +303, +1.9%); render: unroll@1476 (+65 against +14) | voice: ours instcombine removes 1105 where the pin removes 2281 (opcodes sub +105, icmp +93, and +50); the registry marks combine Partial (sub/and/or/xor visitors): unverified. render: ours unroll +65 against +14, lsr +36 against +17: unverified |
| m64 O2 synth.c | voice +1723, voices +303, sound 0 | voices: after the pin's SLP (-42, ours 0); voice: none at 10% (IR +5.1%); at 2%, SimplifyCFG after the walk, `decide@832` (+463, 3%) | voices: no vectors on x86, SLP is arm64-only per parity.rs: verified. voice: instcombine -1250 against -2292: unverified |
| m64 O1 comp.c | dimsubs +31, comp_flush +21, comp_expected +16 | none (dimsubs lcssa@764 +17, undone next pass) | ours is 2028 B under the pin on the module; the 4742 B over gcc is shared with clang |
| m64 O2 table.c | none over the pin (-4, -9, -26 B) | none | shared with clang; gcc manual below |
| m32 O1 comp.c | comp_hidden +84, comp_proc +15, comp_param +11 | comp_proc: simplifycfg@1438 (+7, +20%); the rest none | comp_hidden: IR -2, bytes +84: backend (not tested on one input). comp_proc: pin's SimplifyCFG -4, ours 0: unverified |
| m32 O2 module.c | reach +165, after +156, modu_order +122 | 12-interprocedural / 11-walk: +60, +76, +118 against 0, 0, +39 | ours inlines where the pin does not (reach and after call themselves); thresholds: unverified |
| m32 O2 array.c | arry_keep +108, arry_redim +94, arry_ref +46 | arry_keep: unroll@1476 (+56 against +4); arry_redim: cgpaddr (+39, after an unroll transient) | ours unrolls 438 insts against 90 over the module: unverified |
| m32 O1 gdraw.c / pscr.c | number +112, move_by +88, execute +71 / pscr_text +50 | none (pscr_text IR -71) | backend, not tested on one input: `--backend` or `tools/llc_backend_diff.sh` |

One effect recurs: ours' `loop-strength-reduce` adds more than the pin's (m64 synth.c +655 against +414, m32 +24 against +11 in voices), and ours' `loopinstsimplify` adds instructions where the pin's removes them (see the deficit table: read it with `instsimplify`); both are IR counts, not bytes.

## gcc: manual (m64 O2 table.c, tabl_moved)

`gcc-15 -std=c2x -O2 -m64 ... -fdump-tree-all -fdump-rtl-all`: 366 B against 787 (ours) and 813 (pin). Gimple statements (counted by regex, approximate) fall most at ccp1 (-33), modref1 (-44), uncprop1 (-65), slsr to fre5 (-25), fre1 (-11) and cddce1 (-10), to 150 at `optimized`; the LLVM IR is about 260 instructions on both sides. Cause: unverified.


## Backend on one input (`--backend`)

Both llcs read one file: ours' post-midend IR (the last stage file of `--dump`, a triple line from clang's output, ours' own attribute words removed), the pin's `llc -print-after-all` and `llrm-llc --no-midend` with `ISEL_DUMP=1`. The tool prints the file's sha256 and stops if the two reads differ. Same input: every `[machine]` table, the `backend` line and the `OBJECT` line. Not same input: the `[IR]` tables and the bytes in their headers (each side's own mid-end; clang's and llrm-cc's own objects). `--percent 2`.

Object instructions (padding left out), m64 and m32 O2 synth.c; the gap splits into the mid-end (the pin's llc on ours' IR against on its own IR) and the backend (ours against the pin, same IR):

| function | pin, own IR | gap | mid-end | backend (same input) | other |
|---|---|--:|--:|--:|--:|
| m64 voice | 15147 | +941 | +502 | +439 (+2.8%) | 0 |
| m64 voices, sound | 587, 538 | +38, +10 | +40, +16 | -2, -6 | 0 |
| m32 voice | 17055 | +564 | +319 | +188 (+1.1%) | +57 |
| m32 render | 390 | +78 | +49 | +21 (+4.8%) | +8 |
| m32 voices | 507 | +56 | -2 | +45 (+8.9%) | +13 |

`other` is the product's object against `llrm-llc --no-midend` on the same file: 0 at m64, 4 functions and 80 of 19844 instructions at m32. Over all of synth.c on one input: m64 pin 17615 / ours 18050 (+2.5%, all of it voice).

- The first backend stage where ours is over the pin, on one input: m64 voice, `FixedCopies` (+494, an ours-only stage; the pin makes those copies elsewhere), then `RegAlloc` (+121) and from the pin's rewriter on (+782; sustained at `ReserveCallFrame`, +847). m32 voice: `FixedCopies` (+321), `RegAlloc` (+95). Before that ours is under the pin: PhiElimination -861 and Coalescer -322 (m64), -1351 and -1154 (m32).
- The rows after the allocator overstate ours: its LIR count falls 684 (m64) and 1171 (m32) between the last stage and the object, where the pin's MIR count equals its object (-51). Only the `(objdump)` row is exact there: +439 and +188.
- The copy counts are still ours' to look at: PhiElimination adds 6605 against 4768 (m64 voice), coalescing removes 9448 against 10316, FixedCopies adds 816 (m32: 7213 against 5228, 9102 against 9440, 1475). Registry: `fixedcopies@9`, `coalesce@10`, `allocate@11` are Partial. Cause unverified.
- ISel is 2525 (m64) and 3270 (m32) under the pin: the two stages count different things (unverified), so the curves are comparable from PhiElimination on, where ours is under the pin.
- Oversight's measure of the same thing over 147 QB modules (the pin's llc on ours' IR against `--no-midend`): ours -1.1% at m64 O2, voice the exception. This tool reproduces voice (+439), not the module sum.
- Retracted: the earlier "+634 at Coalescer" and "2,578 more copies" (m64 voice) compared each side's own IR, so the mid-end's +502 sat in them, and the pin's counts included `fi#` frame-object lines (see Instrument checks).

## Deficit by pass over all 126 QB modules (`pass_trace_total.py`, pin's clang side)

Instructions each pass adds (+) or removes (-) in its own pipeline position, over the functions both outputs hold; deficit = ours minus pin; `registry` is what `parity.rs` says of the slots for that pass. `inliner` is always-inline, the walk, ipsccp and the interprocedural stage together. Run: m64 and m32, O1 and O2, 126 of 126 modules each, about 1 minute per cell.

| pass | registry | m64 O2 pin / ours / deficit | m32 O2 pin / ours / deficit |
|---|---|---|---|
| inliner | none | +89922 / +92358 / +2436 | +86955 / +96719 / +9764 |
| instcombine | Old, Partial | -13446 / -11349 / +2097 | -12339 / -10584 / +1755 |
| loopinstsimplify | Translated | -277 / +1172 / +1449 | -277 / +1141 / +1418 |
| instsimplify | Translated | -1441 / -66 / +1375 | -1221 / -54 / +1167 |
| indvarsimplify | Partial | +666 / +1842 / +1176 | +414 / +1674 / +1260 |
| loopstrengthreduce | Translated | +2662 / +3714 / +1052 | +1934 / +2899 / +965 |
| backthread (ours only) | none | 0 / +422 / +422 | |
| sccp | Translated | -6739 / -6597 / +142 | -6578 / -5895 / +683 |
| loopunroll | Partial | | +3370 / +3975 / +605 |
| codegenprepare | none | | +3280 / +3718 / +438 |
| memcpyopt | Partial, Translated | -279 / -131 / +148 | -293 / -172 / +121 |
| slpvectorizer | Partial | -476 / -338 / +138 | |
| dse | Partial | -360 / -339 / +21 | -358 / -253 / +105 |

Net over all passes (the final IR gap): m64 O2 -10952 (ours is smaller), m32 O2 +2351. Ours is ahead in jumpthreading (-5367, -5758), earlycse (-2249, -2124), licm (-1576, -1561), and at m64 lcssa and loopvectorize.

Deficit by registry kind (positive deficits only), m64 / m32 O2:

| kind | m64 | m32 |
|---|--:|--:|
| Partial, Old/Partial, Partial/Translated | 3619 (34%) | 3998 (21%) |
| Translated | 4116 | 4345 |
| none (inliner, backthread, codegenprepare, selectoptimize, ree) | 2985 | 10302 |

Which Partial slots carry it: `combine@677/768/801/837/1242/1403/1464/1499` (instcombine, +2097 / +1755), `indvars@738/753` (+1176 / +1260), `unroll@1476` (m32 +605), `merge@818` memcpyopt, `dse@820`, `slp@1455` (arm64 only per parity.rs), `loop-vectorize@1354`, `aggressive-instcombine@678`. In the backend table, `coalesce@10`, `fixedcopies@9`, `allocate@11`.

Reading it:
- `instsimplify` and `loopinstsimplify` are read together: possibly misattributed (ours names an unseen change by the next stage), unverified. Together: pin -1718, ours +1106 at m64 O2 (deficit 2824); m32 +2585. A loop-instsimplify that adds 1172 instructions looks like another pass's change; one look at `arry_ref` (m32 O2) shows `loop-instsimplify@715` at +0 there, so the +61 over array.c and the 1172 over the QB sit in other functions, not yet located: `--function` on the largest contributor is the next step.
- LSR is Translated but ours adds 40% more than the pin's (+3714 against +2662): a slot to compare, not a missing one.
- `inliner` has no slot; at m32 it is half of the positive deficit (module.c: ours inlines where the pin does not).
- -O1 is not a porting list: the sums are dominated by canonicalization that later passes undo (lcssa +5839, loopsimplify +3153, loopinstsimplify +2080, instsimplify +1899, looprotate +1391 at m64; net -33443), and the pin side is weaker there (below).

Instrument limits, per cell: 2 of the 126 pin dumps hold no function body; the llc object differs from clang's own in instructions by 1213 (460 functions) at m64 O2, 43 at m32 O2, but by 9318 (569 functions) at m64 O1 and 3982 at m32 O1, since clang's -O1 object is not `opt default<O1>` plus `llc` (low confidence in the O1 sums); the walk's log and dump counts disagree for 193 (m64) and 173 (m32) functions at O1.

Porting priority from this: inliner decisions (m32 +9764), instcombine's remaining visitors (`combine@*`), the instsimplify pair (find what it is first), indvarsimplify (`indvars@738/753`), loopunroll (m32), sccp (m32), LSR parity, then SLP.

## gcc: manual recipe (m64 O2 synth.c, voice)

```
cd $QB_TREE; gcc-15 -std=c2x -D__cdecl= -D_DEFAULT_SOURCE -DARENA_AT_ZERO=0 -DPFIL_PATH=4096 -Isrc/plat/host/include -Isrc -Isrc/core \
  -O2 -m64 -fno-unwind-tables -w -fPIE -fcf-protection=none -fomit-frame-pointer -fno-stack-protector -fno-stack-clash-protection \
  -U_FORTIFY_SOURCE -fno-asynchronous-unwind-tables -fzero-init-padding-bits=standard \
  -fdump-tree-all -fdump-rtl-all -c src/plat/synth/synth.c -o $OUT/synth.o      # the dumps land beside -o: 215 files, 665 MB, 9 s
nm -S $OUT/synth.o | sort -k2 -r | head                                          # voice.part.0 (ipa-split), 70280 B
```
Then, per dump in pass order, count the function's instructions: `^(insn`, `^(jump_insn`, `^(call_insn` lines of RTL (gimple: the indented statements), inside its `;; Function voice.part.0` section, and read the passes where the count falls.
To test a cause, rerun the compile without the dumps and with `-fdisable-rtl-<pass>` (or `-fdisable-tree-<pass>`) and compare `size`.

Result: 70280 B (pin 72964, ours 74687); 14568 RTL insns at `dfinish` against 15147 (pin) and 16088 (ours) object instructions, so gcc is 3.8% under the pin and 9.4% under ours. Gimple: ccp1 25861 to 14457, fre1 -436, dse1 -302, cddce1 -796, then at `optimized` about 16000. RTL: combine -324, postreload -667 and late_combine2 -340, ree to cmpelim -1561, pro_and_epilogue to dse2 -1798, jump2 -488. The counter is a regex; some dumps list a function twice and read doubled, so only the large single steps are quoted. Cause, partly verified: with a pass turned off (`-fdisable-rtl-<pass>`, same flags, whole module 78218 B) the object grows by 448 B (ree), 592 B (combine), 640 B (late_combine2), 16 B (postreload), 0 (dse2); so the late RTL cleanup pays 1.7 KB in gcc itself. That clang lacks the same cleanup is unverified; m64 table.c (above) is the same shape at 2.2x.

## Not run

arm64 (needs `llrm-arm64-llc` and the aarch64 pin), m68k, -O3, the backend trace on modules outside synth.c, the deficit sums for the gcc side, and a per-pass backend deficit over the 126 modules (the per-stage curves exist only for the three synth.c functions).
