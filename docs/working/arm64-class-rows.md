# arm64 class rows: ours vs the pin's llc, 126 QB units (2026-12-02)

TL;DR: on the IR our mid-end hands the backend, our backend is smaller than the pin's: Os -11788 B (-3.8%), O2 -1182 ins (-1.1%), O3 -4974 ins (-4.1%). Vector classes are near zero; the differences are scalar (MISC, LOOP).

## What is measured
- ours = the real `llrm-cc` arm64-glibc compile of each unit (QB_TREE qb-canonical, bar_flags, -fPIE, -Os/-O2/-O3). The IR is the last `LLRM_MIR_STAGES` stage (`54-constmerge`) of that same compile.
- pin = `llc -O2 (Os,O2) / -O3 -relocation-model=pic` on that IR with `target triple` added.
- ONLY the backend is compared: both sides get OUR optimized IR. Pin mid-end decisions (LoopVectorize, SLP, unroll, LICM, inline) are not measured; vector IR in the input is ours, so VEC/SLP rows show lowering differences only. The cached pin clang has no AArch64 target, so a full-pin compile was not possible.
- Our GlobalMerge/IPRA run in the backend, as the pin's do: included.

## Instrument checks
- 126 of 126 units compile at Os, O2, O3 on both sides (make.log: 0 refused/FAILED; pin llc: 0 failures).
- Os: 26 units got no stage dump (the arm64 trial driver dumps only a re-made kept compile). Their IR is from `LLRM_ARM64_NO_TRIAL=1`; all 26 objects are byte-identical to the trial build's, so the IR is the one compiled.
- Identical-case check: 2 units are identical at each level (disassembly with relocations equal AND raw .text bytes equal). Equal size without identical text: Os 10 units, so size alone is not used. Unit totals equal the sum of per-function counts exactly (296776 B both ways).
- Pin determinism: 3 units re-run, byte-identical.
- Printer defects worked around in the pin input only (no codegen effect): bare `allocsize`, `allockind` (args dropped) and bare `llrm-end-biased` are stripped. Worth a ticket.
- Pin llc: a d1106deb71cc AArch64 build with assertions on (the cached pin llc is x86-only); codegen is unaffected.
- llrm: tip 66481cfebf merged into 2b0106129a, release build; the pin llc is a d1106deb71cc AArch64 build with assertions (codegen unaffected).

## Totals (units differing / of 126)
| level | ours | pin | net | differing units | units ours bigger / smaller |
|---|---|---|---|---|---|
| Os (B) | 296776 | 308564 | -11788 | 124 | 9 / 105 |
| O2 (ins) | 106658 | 107840 | -1182 | 124 | 47 / 61 |
| O3 (ins) | 115460 | 120434 | -4974 | 124 | 13 / 96 |

## Per class (differing functions; net = ours minus pin; worst = most in the pin's favour)
Os (bytes):
- VEC: 2 units, 2 funcs, -60 B; worst using.o usng_round_to +4
- SLP: 1 unit, 1 func, 0; module.o modu_drop +0
- VLEG: 4 units, 5 funcs, -4 B; worst image.o imag_read +40
- LOOP: 109 units, 553 funcs, -3908 B; worst stmts.o data_module +60
- MISC: 115 units, 1647 funcs, -7816 B; worst debug.o probe +32 (best synth.o voice -1532)
O2 (instructions):
- VEC: 10 units, 34 funcs, +214; worst comp/suggest.o sugg_follow +40
- SLP: 3 units, 3 funcs, +6; gdraw.o move_by +6
- VLEG: 4 units, 7 funcs, +3; helpfile.o hlf_open +3
- LOOP: 108 units, 603 funcs, +7; synth.o envelope_run +26
- MISC: 111 units, 1276 funcs, -1412; song.o song_play +18
O3 (instructions):
- VEC: 10 units, 33 funcs, +100; suggest.o sugg_follow +41
- SLP: 3 units, 3 funcs, +5; stmts.o stmt_sti +5
- VLEG: 4 units, 5 funcs, -35; pscr.o pscr_fill +1
- LOOP: 109 units, 622 funcs, -2953; indent.o indt_events +24
- MISC: 110 units, 1214 funcs, -2091; cngfx.o gfx_write +6

## How a function got its class (heuristic, by content, not by cause)
1. Computational vector ops (v-register arrangement or lane op; `movi`, q ldp/stp/ldr/str and whole-register `mov` are zero-fill/copy idioms and do not count) on either side:
   only lane ops (ins, umov, dup, ext, zip, uzp, xtn, uxtl...) = VLEG; else a backward branch = VEC; else SLP.
2. Else mul/madd/msub counts differ = MISC (MUL-MADD-OS, SK1).
3. Else a backward branch on either side = LOOP; else MISC.
A first version counted `movi`/q copies as vector and put 1852 B in VLEG; the refined rule moved them to scalar rows. Counts of classes 2 and 3 mix frame/IPRA/GlobalMerge/inline-lowering effects: they cannot split LOOP ids (IPRA, GM, UNROLL-PRICE, LICM-FRAME) from each other.
Differing functions with computational vector ops: Os 8, O2 44, O3 41 on each side (same functions: both lower the same vector IR).

## Reading for the rows
- VEC/SLP/VLEG: at Os nothing to charge (+-60 B in 7 functions). At O2/O3 ours is behind by +214/+100 ins over 10 units. Net of all vector classes small against -1182/-4974 total.
- LOOP/MISC carry the whole gap and it is in ours' favour in bytes; the rows' "wanted" claim is about the pin's mid-end, which this run does not test.
- Largest single-function swings are ours smaller (exec_loop, voice: -1280, -1532 B at Os); not investigated.


## Caveat
The -3.8% at Os includes our -Os trials and the deviations together, so a condition on it is class-level by design. Pin mid-end ids (LV-*, SLP*, VP5, UP1-RUNS, ARM64-UNROLL-PRICE, LICM-FRAME, REC-1/9, VI*, VT3) are not tested here: both sides compile our optimized IR.

## ARM64-BYTE-COSTS: measure by 2026-12-27 (owner arm64)
Cells: the functions of the 126 units with an `ADRP`+`ADD` global address or a `movz`/`movk` run of a wide constant; per function the bytes `function_bytes` prices against the bytes of the object (`objdump`), ours and the pin's llc on the same IR. A function whose price is under the object's by more than one instruction is a cell. No cell that moves a decision: the deviation is retired.

Measured 2026-12-26 (Os IR of the 126 units, `function_bytes` at the final IR with `byte_costs`, against `nm -S` function sizes of the object; 125 units, 2267 functions, 296764 B of object):
- 927 functions hold an `adrp` or a `movk`; 167 of them (65 units) are priced under their object by more than one instruction, 3188 B in all. Their `adrp`+`movk` count, at 4 B each, explains 1568 B of it.
- Over all 927 the price is 257736 B against 207152 B of object: the price is above the object by 24%, not below it.
- Not tested: whether any of the 167 moves an unroll, inline-growth or call-overhead decision. The deviation stays until it is.
