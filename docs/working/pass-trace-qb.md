# Pass trace of the QB over-best modules (2026-12-06)

TL;DR: `tools/pass_trace_diff.py` finds the first pass after which ours stays over the pin. The listed worst cells are gcc cells: ours is already under the pin's clang on all of them but m32 synth.c and arm64 table.c, so against clang they have no pass to find. Where clang does beat ours, the gap is the inliner (module.c), loop unroll (array.c), or the backend (gdraw.c, pscr.c, most of synth.c).

## Tool

```
cd $QB_TREE; tools/pass_trace_diff.py src/core/mem/module.c --cc-target x86_32-linux --dist DIST --pin-bin PIN/bin -- CC FLAGS
```

Flags are the QB build's own (`make -n -B build/hostperf/basic`, plus the `qbbars.py` row: `-std=c23 -O2 -m32 -march=i486`, `external_flags`), without `-fno-inline-functions`, as the bars use them. `llrm-cc` runs with `--dump` and `LLRM_DEBUG=runs`; a recorder in place of the pin's clang keeps the pre-optimization IR it is asked for, and the pin's `opt -passes='default<On>'` and `llc` run `-print-changed=quiet` on that file. Both sides reduce every dump to instructions per function; our steps map to the pin's passes through the slot registry in `parity.rs`. A row where one side is ahead in time is not compared, and only a gap that stays (no later row under 10% and 3 instructions) is a divergence.

Instrument checks, per run:
- The input is clang's raw output; ours reads it after llrm-cc rewrites the datalayout line and upgrades lifetimes. Sizes agree at ours's first dump for every function.
- Log counts and dump counts agree (`audit: ok`) on all runs but m32/m64 -O1 comp.c and pscr.c: 4, 10 and 1 functions have a `walk.again.` run the dump does not keep.
- Found while building it, each with a test: `uselistorder` lines counted as instructions; a trial recompile read as history; the walk's `trial` runs read as history; inlining named `unseen`; a bump the next pass undoes named the divergence (dimsubs, +17, then +2).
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
| m32 O2 synth.c | voice +2523 B, render +248, voices +191 | voice: none (IR +303, +1.9%); render: lsr +59 (+19%) | voice: ours instcombine removes 1105 where the pin removes 2281 (opcodes sub +105, icmp +93, and +50); the registry marks combine Partial (sub/and/or/xor visitors): unverified. render: ours unroll +65 against +14, lsr +36 against 0: unverified |
| m64 O2 synth.c | voice +1723, voices +303, sound 0 | voices: after the pin's SLP (-42, ours 0); voice: none (IR +5.1%) | voices: no vectors on x86, SLP is arm64-only per parity.rs: verified. voice: instcombine -1250 against -2292: unverified |
| m64 O1 comp.c | dimsubs +31, comp_flush +21, comp_expected +16 | none (dimsubs lcssa@764 +17, undone next pass) | ours is 2028 B under the pin on the module; the 4742 B over gcc is shared with clang |
| m64 O2 table.c | none over the pin (-4, -9, -26 B) | none | shared with clang; gcc manual below |
| m32 O1 comp.c | comp_hidden +84, comp_proc +15, comp_param +11 | comp_proc: simplifycfg@1438 (+7, +20%); the rest none | comp_hidden: IR -2, bytes +84: backend. comp_proc: pin's SimplifyCFG -4, ours 0: unverified |
| m32 O2 module.c | reach +165, after +156, modu_order +122 | 12-interprocedural / 11-walk: +60, +76, +118 against 0, 0, +39 | ours inlines where the pin does not (reach and after call themselves); thresholds: unverified |
| m32 O2 array.c | arry_keep +108, arry_redim +94, arry_ref +46 | arry_keep: unroll@1476 (+56 against +4); arry_redim: lsr +41 | ours unrolls 438 insts against 90 over the module: unverified |
| m32 O1 gdraw.c / pscr.c | number +112, move_by +88, execute +71 / pscr_text +50 | none (pscr_text IR -71) | backend: `tools/llc_backend_diff.sh` |

Two ours-only effects recur: `loop-strength-reduce` adds instructions where the pin's changes none (+240 over m32 synth.c, +729 over m64), and `instsimplify` after the loop passes removes instructions in the pin only (-163 over m32 synth.c); both are IR counts, not bytes.

## gcc: manual (m64 O2 table.c, tabl_moved)

`gcc-15 -std=c2x -O2 -m64 ... -fdump-tree-all -fdump-rtl-all`: 366 B against 787 (ours) and 813 (pin). Gimple statements (counted by regex, approximate) fall most at ccp1 (-33), modref1 (-44), uncprop1 (-65), slsr to fre5 (-25), fre1 (-11) and cddce1 (-10), to 150 at `optimized`; the LLVM IR is about 260 instructions on both sides. Cause: unverified.


## Backend: the first stage where ours is over the pin (`--backend`)

`ISEL_DUMP=1` (ours, every machine stage) against the pin's `llc -print-changed` MIR dumps, instructions per function, the object's own count (padding left out) as the last row; stages align by name (ours are named for the pin's classes). `--percent 2` here; the IR gap is the mid-end table above.

| function | IR gap | ours over the pin first at | then | object instructions, pin / ours |
|---|---|---|---|---|
| m64 O2 synth.c voice | +788 (+5.1%) | TwoAddress (+44), Coalescer (+637) | FixedCopies +1453 (ours-only: the pin's isel emits those copies), RegAlloc -72, then +470 to +670 from the pin's rewriter on; sustained at ReserveCallFrame | 15263 / 16088 (+5.4%) |
| m32 O2 synth.c voice | +303 (+1.9%) | FixedCopies (+716; Coalescer was -687) | RegAlloc -615, then +464 after the pin's rewriter and machine-cp, +370 to +560 to the end | 17055 / 17619 (+3.3%) |
| m32 O2 synth.c render | -362 up to SplitParamRanges | PhiElimination (+23): ours inserts 147 copies, the pin 98 | +30 to +58 through TwoAddress, RegAlloc, BranchFolder | 390 / 468 (+20%) |

Ours selects 10 to 17% fewer instructions in `voice` (ISel -1661 m64, -2791 m32); phi elimination then inserts 6605 against 4843 (m64) and 7213 against 5462 (m32), and the pin's register rewriter and copy propagation take out 600 (m64) to 1100 (m32) that our RegAlloc leaves (unverified: the copy placement of phielim and RegAlloc). The m32 voice bytes follow the instructions: 73702 against 70759 B by objdump mnemonic with the pin's 451 nops removed, +3.3% instructions for +4.2% bytes.

## Deficit by pass over all 126 QB modules (`pass_trace_total.py`, pin's clang side)

Instructions each pass adds (+) or removes (-) in its own pipeline position, over the functions both outputs hold; deficit = ours minus pin; `registry` is what `parity.rs` says of the slots for that pass. `inliner` is always-inline, the walk, ipsccp and the interprocedural stage together.

| pass | registry | m64 O2 pin / ours / deficit | m32 O2 pin / ours / deficit |
|---|---|---|---|
| inliner | none | +89922 / +92358 / +2436 | +86955 / +96719 / +9764 |
| loopstrengthreduce | Translated | 0 / +3714 / +3714 | 0 / +2899 / +2899 |
| instcombine | Old, Partial | -13302 / -11349 / +1953 | -12073 / -10584 / +1489 |
| indvarsimplify | Partial | 0 / +1842 / +1842 | 0 / +1674 / +1674 |
| instsimplify | Translated | -1363 / -66 / +1297 | -1190 / -54 / +1136 |
| loopinstsimplify | Translated | 0 / +1172 / +1172 | 0 / +1141 / +1141 |
| loopunroll | Partial | | +3197 / +3975 / +778 |
| sccp | Translated | -6731 / -6597 / +134 | -6577 / -5895 / +682 |
| memcpyopt | Partial, Translated | -279 / -131 / +148 | -293 / -172 / +121 |
| slpvectorizer | Partial | -476 / -338 / +138 | |
| dse | Partial | | -358 / -253 / +105 |

Net over all passes: m64 O2 -10889 (ours is smaller), m32 O2 +2375. Ours is ahead in jumpthreading (-5367, -5758), simplifycfg (-3772, -4798), earlycse (-2249, -2124).

Reading it: the Partial slots carry 4141 of 14055 positive deficit at m64 O2 (29%) and 4319 of 20609 at m32 (21%); instcombine and indvarsimplify are most of it. The Translated passes carry more, but two of them are IR-count effects, not necessarily bytes: LSR and loop-instsimplify add instructions the pin's do not, and instsimplify removes 1.1k to 1.3k in the pin where ours is idle (a Translated slot that does not fire: check first). At -O1 the same sums are dominated by canonicalization that later passes undo (lcssa +5839, loopsimplify +3153, looprotate +2970 at m64, net -33354), so they are not a priority; the pin-only shrinkers there are instsimplify (+1801), memcpyopt (+141), reassociate (+99). The sums are in pipeline order, so a pass that works on what an earlier one left carries that one's gap (instsimplify after the pin's vectorizer, which ours lacks).

Porting priority from this: inliner decisions (m32 +9764), instcombine's remaining visitors, indvarsimplify, why the translated instsimplify slot is idle, loopunroll and sccp at m32, then SLP.

## gcc: manual recipe (m64 O2 synth.c, voice)

```
cd $QB_TREE; gcc-15 -std=c2x -D__cdecl= -D_DEFAULT_SOURCE -DARENA_AT_ZERO=0 -DPFIL_PATH=4096 -Isrc/plat/host/include -Isrc -Isrc/core \
  -O2 -m64 -fno-unwind-tables -w -fPIE -fcf-protection=none -fomit-frame-pointer -fno-stack-protector -fno-stack-clash-protection \
  -U_FORTIFY_SOURCE -fno-asynchronous-unwind-tables -fzero-init-padding-bits=standard \
  -fdump-tree-all -fdump-rtl-all -c src/plat/synth/synth.c -o $OUT/synth.o      # the dumps land beside -o: 215 files, 665 MB, 9 s
nm -S $OUT/synth.o | sort -k2 -r | head                                          # voice.part.0 (ipa-split), 70280 B
```
Then, per dump in pass order, count the function's instructions: `^(insn`, `^(jump_insn`, `^(call_insn` lines of RTL (gimple: the indented statements), inside its `;; Function voice.part.0` section, and read the passes where the count falls.

Result: 70280 B (pin 72964, ours 74687); 14568 RTL insns at `dfinish` against 15263 (pin) and 16088 (ours) object instructions, so gcc is 4.6% under the pin and 9.4% under ours. Gimple: ccp1 25861 to 14457, fre1 -436, dse1 -302, cddce1 -796, then at `optimized` about 16000. RTL: combine -324, postreload -667 and late_combine2 -340, ree to cmpelim -1561, pro_and_epilogue to dse2 -1798, jump2 -488. The counter is a regex; some dumps list a function twice and read doubled, so only the large single steps are quoted. Cause (unverified): gcc's late RTL cleanup (ree, post-reload dse, combine) removes what the pin's rewriter, machine-cp and peephole leave, and ours more; m64 table.c (above) is the same shape at 2.2x.

## Not run

arm64 (needs `llrm-arm64-llc` and the aarch64 pin), m68k, -O3, the backend trace on modules outside synth.c, and the deficit sums for the gcc side.
