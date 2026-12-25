# Working on llrm

For contributors: running tests, finding a miscompile, measuring, and what has broken before.

| Doc | Holds |
|---|---|
| [deviation-card-m16-unmeasured-2026-12-24](deviation-card-m16-unmeasured-2026-12-24.md) | Nine deviation markers with no recorded cost, read against the pin: all stay, exit 2027-03-31 |
| [cross-build](cross-build.md) | Building the llrm binaries for Linux, macOS and Windows on a Linux host: `tools/xbuild.sh`, the tool per target, the fast check, known limits |
| [deviation-card-w9-rowless-2026-12-24](deviation-card-w9-rowless-2026-12-24.md) | 25 arm64 and m68k markers without a row: pin lines read, all stay, exit 2027-03-31 |
| [m68k-sink-live-through-card](m68k-sink-live-through-card.md) | the pin's invariant sink: m68k +9.3% clocks in one Os program, arm64 +2.1% instructions in one Os cell; owner m64, decide by 2027-01-14 |
| [intrinsics-gen-card-2026-12-21](intrinsics-gen-card-2026-12-21.md) | `tools/intrinsics/gen.py` fails at base; `intrinsic_attrs.rs` holds 3 hand-edited rows; owner x87 |
| [m16-builder-libm-card-2026-12-21](m16-builder-libm-card-2026-12-21.md) | The DAG builder misses `_sqrt` at m16: it builds a generic library table, not the target's; decide by 2027-01-14 |
| [arm64-fminnum-card-2026-12-20](arm64-fminnum-card-2026-12-20.md) | arm64 calls fmin/fmax where the pin selects fminnm: FMinNum has no pin opcode; decide by 2027-01-14 |
| [deviation-card-x87-unparsed-2026-12-24](deviation-card-x87-unparsed-2026-12-24.md) | Six owned markers (consthoist, expandmemcmp, mergeicmps) against the pin: what differs and why it stays |
| [watcom-libcall-saves-card-2026-12-20](watcom-libcall-saves-card-2026-12-20.md) | A Watcom float libcall saves ECX/EDX a source call does not: 4 bytes a site; decide by 2027-01-14 |
| [select-group-card-2026-12-20](select-group-card-2026-12-20.md) | SELECT-GROUP (one branch for two selects of one float compare): no repo program changes; revive at three public sites; review 2027-01-14 |
| [x2-card-2026-12-15](x2-card-2026-12-15.md) | X2 (x87 constant merge): no measured benefit; decide by 2026-12-27, else retire |
| [x86-unported-2026-12-24](deviation-card-x86-unported-2026-12-24.md) | six x86 markers for unported code: all stay to 2027-03-31 |
| [llrm-cc-measure](llrm-cc-measure.md) | What llrm-cc costs and emits beside the pin: `tools/cc_cost.py`, method, rows, withdrawn tables |
| [early-taildup-plan](early-taildup-plan.md) | Early Tail Duplication translation: pin functions and lines, what LIR gives it, three steps with dates (2026-11-03..08) |
| [constraint-elimination-plan](constraint-elimination-plan.md) | ConstraintElimination translation: why, the order CE-1 to CE-4 with dates, the oracle |
| [knownbits-plan](knownbits-plan.md) | ValueTracking known bits (qbq-llrm d_faces): per caller against the pin, twelve dated rows (2026-10-24) |
| [f3-plan](f3-plan.md) | F3, `translate::program`: profile by bucket, the pin's counterpart, four rows with dates (2026-10-24) |
| [optimizer-gap-summed](optimizer-gap-summed.md) | Optimizer gap on d_faces -O2: the pin's Ir summed over every call site, ours against it |
| [scheduler-live-intervals](scheduler-live-intervals.md) | MachineScheduler on the shared LiveIntervals: design note, 16.9 M Ir against the pin's 10.4 M |
| [pass-table-dist](pass-table-dist.md) | Optimizer passes on dist, ours against the pin: Ir, runs, excess and owners |
| [presize-plan](presize-plan.md) | Vectors that grow by doubling to a size known up front: sites, growth Ir, capacities (2026-10-24) |
| [f2-plan](f2-plan.md) | F2 `emit_module`: profile, pin counterpart, four rows |
| [alias-stack-plan](alias-stack-plan.md) | Alias stack: module-by-module route to the pin's BasicAA/TBAA/CaptureTracking structure, Ir budget per stage |
| [jpeg-vectorize-plan](jpeg-vectorize-plan.md) | jpeg_single m64: what the pin's LoopVectorize buys per loop, the blockers and the PR order (2026-12-05) |
| [qb-o3-cause-cards-2026-12-06](qb-o3-cause-cards-2026-12-06.md) | QB m64 -O3 against gcc: single.bas (gcc ifcvt budget) and dbl_fn (pin 20% savings bar, variants rejected), closed as cards |
| [count-to-zero-plan](count-to-zero-plan.md) | Count-to-zero cost term in LSR, read from the target cost table: findings and rows AM-CZ-1 (x_bubble m32), AM-CZ-2 (PLASMA m16) |
| [wasm-libc-plan](wasm-libc-plan.md) | wasm: libc per platform and the shared .td generator; owner llrm-target-wasm, due 2026-11-08 |
| [module-ipo-plan](module-ipo-plan.md) | Module walk and IPO against the pin: what `_sift` lacks in `-print-after-all`, rows by 2026-11-09 |
| [frontend-bucket-plan](frontend-bucket-plan.md) | Front end compile-time bucket (qbq-llrm d_faces): attribution and rows F1-F4 (2026-10-23) |
| [loop-bucket-callees](loop-bucket-callees.md) | Loop and scalar buckets: top 10 callees on d_faces -O2 with owner and date |
| [scev-predicates-plan](scev-predicates-plan.md) | SCEV predicates (S3 rank 5, DEVIATE 1): plan (2026-10-23) |
| [stable-loads](stable-loads.md) | D-I: stable-load rematerialization off by default; AM-DI rows, the argument rule, the exit |
| [regclass-on-body](regclass-on-body.md) | register classes carried on the body, as the pin's MRI: the rescans, the creators, the steps |
| [dag-refusals-2026-10-25](dag-refusals-2026-10-25.md) | Every corpus under `--isel=dag`: refusals and failed compiles by cause (0 at m16/m32; m64 `vla`) |
| [x86-64-dag-plan](x86-64-dag-plan.md) | The DAG path at m64, LEA first: D64-0..4 and the D64-1 design (2026-10-24) |
| [clocks-sweep](clocks-sweep.md) | Clocks of every runnable program at m16 -Os, main vs parity: the slower list, method, DOSBox check (2026-10-26) |
| [qb-runtime-contract-plan](qb-runtime-contract-plan.md) | The QB runtime's contract in the DAG path: five dated PRs (2026-10-24) |
| [bench-table-a33fdfff7](bench-table-a33fdfff7.md) | vsgcc bench table at tip a33fdfff7: old and dag selectors against min(gcc, clang) |
| [flip-packet](flip-packet.md) | The default flip to `--isel=dag`: the five conditions, status and evidence per condition |
| [greedy-switchover-plan](greedy-switchover-plan.md) | Switching over to the translated greedy allocator: what the old modules still provide (2026-10-22) |
| [dagisel-target-seam](dagisel-target-seam.md) | The `DagTarget` seam: shared `select_units`, the x86 and m68k implementations, the proof |
| [dagisel-seam-merge](dagisel-seam-merge.md) | Merge order and conflicts of the DAG seam with the shared legalizer stack |
| [m68k-enabler-series](m68k-enabler-series.md) | The shared enablers the m68k backend needs, in landing order |
| [m68k-block-placement-plan](m68k-block-placement-plan.md) | Block placement for m68k: the pin's `MachineBlockPlacement` over the spike's machine function |
| [m68k-dispatch-dup](m68k-dispatch-dup.md) | Computed-jump copies in m68k (QB `exec_loop`): the pin's order, what m68k does, the open gap |
| [m68k parity](../../crates/target/llrm-m68k/PARITY.md) | m68k against the pin: numbered deviations, what the removed overlay bought per piece, open rows |
| [m68k-dispatch-dup-grown](m68k-dispatch-dup-grown.md) | m68k -Os: every module the stack with the early tail duplication grows, as (module, B, cause) |
| [m68k-freestanding-clocks](m68k-freestanding-clocks.md) | m68k clocks of freestanding programs at 68000 and 68020: method, gates, `computed_goto` table |
| [m68k-ecb-after-lsr-grown](m68k-ecb-after-lsr-grown.md) | m68k -Os: every module the empty-block merge after LSR grows, as (module, B, cause) |
| [m68k-os-optsize-fold](m68k-os-optsize-fold.md) | m68k -Os: the branch folder sees optsize; QB bytes and every grown module |
| [z80-expiry-card](z80-expiry-card.md) | z80 deviations with no recorded measure: the measure to take by 2026-12-27 |
| [promoted-among-index-card](promoted-among-index-card.md) | Argument promotion rebuilt module-wide indexes per component (135 Mi on exec.c); landed #11731 (80 Mi), summaries next; due 2026-12-27 |
| [m32-sf-kernels-alias-card-2026-12-19](m32-sf-kernels-alias-card-2026-12-19.md) | x_sf_add/sub/mul/div do not build in the harness: stale `__regcall3__` alias prefix; no fix yet, review 2027-01-14 |
| [m32-ra-invariant-spill-card](m32-ra-invariant-spill-card.md) | m32 -O3 subcalls: S reloaded at the cold-handler call (lowest spill weight; ours < pin, gcc keeps it in ebx); open loss row, exit 2027-03-13; note: m32 -Os cycles move with code layout (no row) |
| [stale-oracle-relation](stale-oracle-relation.md) | `LLRM_CHECK_STALE`: what a held GlobalsAA result is compared with; default settled, `=strict` the pin's |
| [emit-attrs-same-inlining-card](emit-attrs-same-inlining-card.md) | QB m64 -Os +33 B after the emit attrs: seven changed functions not shown pin-equal; controlled same-inlining test; decision 2027-01-14 |
| [loop-fill-one-decision-card](loop-fill-one-decision-card.md) | Two passes price a loop fill by different rules; finish the `LoopIdiomRecognize` port and delete the old loop half; review 2027-01-14 |
| [m64-worse-cells-card](m64-worse-cells-card.md) | m64 bench cells worse than best at d9710a5db3 (single O3, dbl_fn O3, localarr Os, strings Os note): causes, rows, re-measure 2027-01-14 |
| [trial-layer-reuse](trial-layer-reuse.md) | -Os trial builds: the two reuse layers (backend lowering, mid-end walk step) share one `Memo` type and the `LLRM_MEMO_VERIFY` / `LLRM_NO_REUSE` switches; code order and tests |
| [qb-table-m64m32-12-17](qb-table-m64m32-12-17.tsv) | QB against the best of gcc-15 and clang, m64 and m32, O1/O2/O3/Os: bytes, instructions:u, 486 model clocks (m32), compile cost; tip 18b87e7357, one command per cell |
| [qb-table-arm64-12-17](qb-table-arm64-12-17.tsv) | QB against the best of gcc-15 and clang, arm64, O1/O2/O3/Os: bytes, compile cost, bench instructions; tip 74b1a3d260; the O2 gap is the row ARM64-QB-O2-GAP |
| [os-trial-recompile-scoping-2026-12-17](os-trial-recompile-scoping-2026-12-17.md) | -Os trials compile a module up to 16 times (QB -Os compile 10-20x the best): which trials, measured counts, three options, the byte bar |
| [os-trial-cost-cards-2026-12-17](os-trial-cost-cards-2026-12-17.md) | -Os compile cost cards: walk memo refuted by raw time, m32 opcode fetch kept as movzx, trial pruning (nothing general beyond 1%); per-stage cost, flat profile, allocations, startup parse, unroll verdicts, chai_chain -Os |
| [m68k-isa](m68k-isa.md) | The 68k family opcode table: how it is checked against binutils and the manual, numbered limits, sources |
| [m68k-timing](m68k-timing.md) | Clocks per CPU of the 68k family: tables used, how they were checked, numbered limits |
| [m68k-timing-cycles](m68k-timing-cycles.md) | The kernels priced on each CPU of the 68k family |
| [narrowcycle-m68k](narrowcycle-m68k.md) | NARROW-CYCLE on m68k: the 11 cells it moved before its scope fix, its bench and QB cells after |
| [m68k-areg-load-guard](m68k-areg-load-guard.md) | m68k address-register loads: the live-range-overlap guard, its fixture and measure |
| [m68k-unroll-rejudge](m68k-unroll-rejudge.md) | m68k unroll markers: the re-judge plan, cells and harness |
| [wasm-eh](wasm-eh.md) | Wasm exception handling for ON ERROR landing: the stages, the oracle, which touch shared crates |
| [testing](testing.md) | Running the tests |
| [pr-rules](pr-rules.md) | The goal, what a PR carries, how it lands, how to measure, safety |
| [gate](gate.md) | What CI and the gate run, the tiers, what must pass |
| [ci](ci.md) | CI as the gate: parity with `gate.py run`, private tools, instruction counters |
| [pgo](pgo.md) | the profile-guided llrm-c: how it is built, when its profile is renewed, how to measure with it |
| [debugging](debugging.md) | Finding a miscompile in a DOS program, the debug socket and debug symbols |
| [measurement](measurement/readme.md) | How we measure, the instruments, compile time, comparison with gcc |
| [fragility](fragility.md) | What broke, or hid a break, and what guards it |
| [figures](figures.md) | Drawing a figure as mermaid, and the generated pass pages |
| [c1-lanes-plan](c1-lanes-plan.md) | C1: sub-register lanes in live intervals: what differs, the lane model, five steps |
| [codegen-improvements](codegen-improvements.md) | Backend ideas drawn from other compilers |
| [fold](fold.md) | What the Fold pass costs and carries, and the plan to remove it |
| [fold-split](fold-split.md) | The plan splitting the fold work between valuetracking-port and fold-poc |
| [value-tracking-port](value-tracking-port.md) | Evidence for the ValueTracking, KnownBits and ConstantRange port: agreement with LLVM, deviations, owed work |
| [undef-table](undef-table.md) | MIR `undef`: each pass and pin function that treats it apart from poison, and its state |
| [llrm-only-inventory](llrm-only-inventory.md) | Passes and analyses with no pin counterpart in the d_faces -O2 profile: Ir, why, delete or translate first (2026-10-25) |
| [residual-split](residual-split.md) | The 59 M of ledger residual outside the buckets, per item Ir, pin counterpart, verdict (2026-10-25) |
| [llrm-only-rules](llrm-only-rules.md) | One rule per llrm-only site over 2 M: DELETE, REPLACE or DEVIATE, owner, expected M (2026-10-25) |
| [instcombine-like-for-like](instcombine-like-for-like.md) | InstCombine on the same IR against the pin: per function, per run, the cost outside the loop (d_faces -O2, 2026-10-25) |
| [icmp-canonical-cells](icmp-canonical-cells.md) | `canonicalizeICmpPredicate`: the cells that grew when compares took the pin's canonical form, with causes |
| [layout-fidelity](layout-fidelity.md) | Where the pin lays out the blocks its helpers create, and which of ours match; the cells that grew when ours moved |
| [qb-float-rows](qb-float-rows.md) | The 41 QB float rows above main after BC's per-assignment rounding (#3352): the numbers, owner and exit |
| [qb-bars](qb-bars.md) | QB against gcc and clang per target and level: bytes and executed instructions, geomean and worst module (2026-12-04) |
| [slp-multiblock-plan](slp-multiblock-plan.md) | SLP schedules each bundle in its own block in the pin, ours one block per tree: the one-block lift is flat on every cell; the tree builder is the gap; three stages (2026-12-05) |
| [qb-m68k-clock-scoping](qb-m68k-clock-scoping.md) | QB m68k has no clock path for the 14 benches: what they need at runtime, a freestanding subset, the effort (2026-12-17) |
| [qb-table-m68k-12-17](qb-table-m68k-12-17.tsv) | QB m68k table at one tip: bytes, compile instructions and corpus clocks against gcc-15, per CPU and level (2026-12-17) |
| [fo1-scoping](fo1-scoping.md) | FO-1: what the pin's frame layout does that ours lacks, the evidence needed, the smallest PR sequence, dated exit |
| [m68k-trial-recompile-scoping](m68k-trial-recompile-scoping.md) | Why m68k -O1 and -Os cost 7x gcc to compile: module trials re-lower the base side, rewrite trials rebuild each function; three options (2026-12-17) |
| [qb-lalr-handoff](qb-lalr-handoff.md) | The QB front takeover: what landed and what is left |
| [qb-unsupported-lowering](qb-unsupported-lowering.md) | BC output for the lowerings the QB front refused: PALETTE USING, ON ERROR RESUME NEXT, REDIM PRESERVE |
| [qb-currency](qb-currency.md) | The CURRENCY type: what PDS BC calls, the design, three phases |
| [qb-vbdos-forms](qb-vbdos-forms.md) | VBDOS forms: what the front needs for FORM and CONTROL types, and what stays deferred |
| [qcport-os-rows](qcport-os-rows.md) | The corpus modules bigger at -Os after #3369 and after its re-land: numbers, owner and exit |
| [phi-pre-ra-translation](phi-pre-ra-translation.md) | PHIElimination, TwoAddressInstruction and the pass order before greedy, against the pin: same, differs, missing |
| [livevariables-plan](livevariables-plan.md) | The pin's LiveVariables translated for TwoAddress and PHIElimination: functions, callers, dates (2026-10-24) |
| [twoaddress-translation-plan](twoaddress-translation-plan.md) | Translating TwoAddressInstructionPass: the copy-count premise, the data LIR lacks, seven pieces in the pin's order |
| [process-implicit-defs-premise](process-implicit-defs-premise.md) | ProcessImplicitDefs: what the pin's pass does (IMPLICIT_DEF to undef on 16 to 32 widening), ours, the extends compared |
| [vreg-class-field-plan](vreg-class-field-plan.md) | A register class on each virtual register: pin sites, touched types, caller counts, order |
| [local-reassign](local-reassign.md) | `canReassign` in the greedy allocator: the corpus -Os modules that change, vs parity and main |
| [qcport-vs-main](qcport-vs-main.md) | Corpus -Os and -O2, parity against main, per module, with the owner of each module above main |
| [flip-ambt-table](flip-ambt-table.md) | The 22 AM-BT rows by dag/old and dag/pin at m32 -O2: verdict, cause and owner per row (2026-10-25) |
| [flip-ambt-rows-8-14](flip-ambt-rows-8-14.md) | Rows 8-14 re-run on tip c76f9a6a5 with the pin's i486 triple: old, dag and pin llc clocks, instructions and code bytes (2026-10-26) |
| [bsf-bsr-cost-row](bsf-bsr-cost-row.md) | BSF/BSR cost row and the pin's `rep` prefix rule on BSF (2026-10-26) |
| [combine-forward-load-rows.md](combine-forward-load-rows.md) | m16 -Os growers of the load forwarding in combine (#5008) |
| [combine-fsub-rows.md](combine-fsub-rows.md) | Corpus growers of `fsub x, C` -> `fadd x, -C` (#5642) |
| [simplifycfg-resimplify-rows.md](simplifycfg-resimplify-rows.md) | Corpus growers of SimplifyCFG's repeated block visit (#5662) |
| [icmp-mul-constant-rows.md](icmp-mul-constant-rows.md) | Corpus growers of `foldICmpMulConstant` (#5670) |
| [icmp-div-constant-rows.md](icmp-div-constant-rows.md) | Worse cells of `foldICmpDivConstant` and the indexed-global table fold (#8438) |
| [lsr-pin-faithful-rows.md](lsr-pin-faithful-rows.md) | loop-reduce rows at m16 -Os that equal the pin on the same IR: TL-1 tile i6, TL-2 crc.c (#5013) |
| [compile-ledger-w1](compile-ledger-w1.md) | Plan for the regalloc-glue and scalar buckets of the compile ledger: ours vs the pin per pass, callees, levers and dates |
| [unroll-o1-rows](unroll-o1-rows.md) | x_life and x_isqrt against main: the -O1 unroll mechanism and the select diamond, both the pin's |
| [pin-comparison-checklist](pin-comparison-checklist.md) | Five lines every pin comparison states (input stage, target header, optsize, convention, pre-RA difference), and the internal-function convention as a DEVIATE |
| [above-main-rows](above-main-rows.md) | Rows above main |
| [instcombine-toggle-range](instcombine-toggle-range.md) | TOGGLE-RANGE: a masked range test for a one-bit toggle, measured and bounded (2026-12-16) |
| [arm64-class-rows](arm64-class-rows.md) | arm64 backend against the pin's llc on the 126 QB units, per DEVIATE class (2026-12-02) |
| [arm64-qb-fp128-inline-o3](arm64-qb-fp128-inline-o3.md) | A64-DBLFN-O3: a QB bench program at -O3 +0.31% over gcc, traced to one inlining choice (2026-12-16) |
| [expired-marker-card-2026-12-18](expired-marker-card-2026-12-18.md) | eleven expired id-less DEVIATE markers: decision per marker by 2027-01-14, none renewed without a number |
| [deviation-card-6502-2026-12-24](deviation-card-6502-2026-12-24.md) | the 6502 deviations that lapse 2027-01-08: off-versus-on numbers on 168 programs, renewed to 2027-03-13, six where the pin wins at a level |
| [arm64-os-gcc-gaps-card](arm64-os-gcc-gaps-card.md) | ARM64-OS-QB: 33 of 95 -Os objects above gcc, causes and what is not traced (2026-12-16) |
| [x87-select-moves-card](x87-select-moves-card.md) | X87-SELECT-MOVES: a float select through integer moves, built and measured at m16 -O2: −0.009%, one module worse; no head (review 2027-01-14) |
| [m32-os-gcc-gaps-card](m32-os-gcc-gaps-card.md) | M32-OS-QB: 32 of 126 -Os modules above gcc by cause (m64: 54); none a pin gap; trial-order probes, no head (review 2027-01-14) |
| [arm64-inline-artifacts](arm64-inline-artifacts.md) | ctrl_stmt +3760 B and sugg_find +3560 B at arm64 Os: inlining across a cold site, LASTCALL-COLD (2026-12-02) |
| [arm64-llsc-nand](arm64-llsc-nand.md) | arm64 `atomicrmw nand` as the pin's `ldaxr`/`stlxr` loop: what blocks it, what removes it (A64-NAND-CAS, 2026-12-13) |
| [arm64-mssa-loop-updater](arm64-mssa-loop-updater.md) | MSSA-LOOP-UPDATER: the rotation telling MemorySSAUpdater, trial numbers on four QB units, the two oracle bugs (2026-12-16) |
| [accesses-basicaa-plan](accesses-basicaa-plan.md) | MemorySSA Accesses: BasicAA per query (exit of DEVIATE AN1) |
| [backend-rows-plan](backend-rows-plan.md) | Backend rows to translate: 82, 34/83, 90, 84, 42 — w-3, plan note 2026-10-22 |
| [bpi-plan](bpi-plan.md) | BranchProbabilityInfo, MachineBranchProbabilityInfo, MBFI: plan (2026-10-22) |
| [callframe-translation-plan](callframe-translation-plan.md) | Translating X86CallFrameOptimization (slot 50) |
| [codegen-ablation](codegen-ablation.md) | Codegen ablation |
| [codegen-rows-freeze-dynalloca-latecleanup](codegen-rows-freeze-dynalloca-latecleanup.md) | Plan: three codegen rows (funcattrs-port) |
| [codegen-rows-machinecse-combiner](codegen-rows-machinecse-combiner.md) | Plan: Machine CSE and Machine InstCombiner rows (funcattrs-port) |
| [codegenprepare](codegenprepare.md) | CodeGenPrepare: the pin's transforms against ours |
| [commute-load-clock-rows](commute-load-clock-rows.md) | commute-load clock rows (#3874) |
| [count-to-zero-xbubble-trial](count-to-zero-xbubble-trial.md) | x_bubble zero-end counter generator: trial (2026-10-22) |
| [early-machinelicm](early-machinelicm.md) | Early MachineLICM, pressure-gated (codegen row 42) — w-3, plan note 2026-11-06 |
| [fold-retirement](fold-retirement.md) | Retiring `fold` slot by slot |
| [post-parity-tuning](post-parity-tuning.md) | Where llrm may differ from the pin after parity, and how: -Os inlining |
| [forged-sel-2](forged-sel-2.md) | FORGED-SEL-2: what a forged selector reaches |
| [fp-constant-fold-plan](fp-constant-fold-plan.md) | FP binary constant fold: plan (2026-10-22) |
| [fpround-pricing](fpround-pricing.md) | FPRound is priced as one instruction |
| [floatprep-into-selection-plan](floatprep-into-selection-plan.md) | FloatPrep into selection: the plan |
| [gate-coverage](gate-coverage.md) | What the landing gate runs, and what it does not |
| [instruction-gap-vs-pin](instruction-gap-vs-pin.md) | Instructions against the pin's llc, on the same IR |
| [irreducible-counts](irreducible-counts.md) | Irreducible cycles in the corpora (BRIDGE-1) |
| [joins-window](joins-window.md) | joins/fjoins steps over the slope limit at N=128 and N=256 (2026-10-28); the N=64 window rows are in `tools/budgets.toml` |
| [homes-spares](homes-spares.md) | Homes and Spares against the pin's InlineSpiller: what each decides, measured effect, plan to 11-17 |
| [intervals-once](intervals-once.md) | Live intervals built once, as the pin does: three builders today, steps, owners, dates |
| [ivusers-order](ivusers-order.md) | IVUsers user order (IU1) |
| [lazy-annotated-plan](lazy-annotated-plan.md) | Lazy Annotated and the MemorySSA cost: plan |
| [lea-fixup-plan](lea-fixup-plan.md) | X86 LEA Fixup (row 100): plan |
| [ledger-command](ledger-command.md) | The ledger command |
| [cost-centers](cost-centers.md) | Self Ir by symbol (hashing, memcpy, Vec growth, malloc), ours against the pin |
| [algebraic-696-note](algebraic-696-note.md) | algebraic@696 deleted: the pair by bucket, the costs and what is owed |
| [qcport-o2-size](qcport-o2-size.md) | AM-QC-1: corpus -O2 size by cause (unrolling, inlining) and module |
| [cleanup-bucket-by-pass](cleanup-bucket-by-pass.md) | The machine clean-up bucket (172.3 M vs the pin's 49.4) one row per pass, with a proposed owner |
| [gap-like-for-like](gap-like-for-like.md) | The d_faces m32 -O2 gap to the pin by group, with the isel and combine work counted once, and an owner per row |
| [compile-time-plan-scalar-ipo](compile-time-plan-scalar-ipo.md) | Scalar and module/IPO compile time: dated plan to the pin |
| [emit-baselines](emit-baselines.md) | Compile costs measured to an object: old and new |
| [emit-plan](emit-plan.md) | Emit compile-time bucket: dated plan to the pin's AsmPrinter and MC |
| [loops-compile-plan](loops-compile-plan.md) | Loops compile-time bucket: dated plan to 1.0x of the pin |
| [licm-compile-cost](licm-compile-cost.md) | LICM and loop-pass compile cost (w-3, plan note 2026-10-22) |
| [live-range-shrink](live-range-shrink.md) | Live Range Shrink (codegen slot 47) |
| [liveness-reuse-plan](liveness-reuse-plan.md) | One lane solve serving flags: built and dropped, 0.50 M on `d_faces` |
| [llrm-c-reds](llrm-c-reds.md) | The llrm-c lib reds (`cargo test --release -p llrm-c --lib --features toolchain`) |
| [llrm-only-passes](llrm-only-passes.md) | llrm-only MIR passes bucket (d_faces -O2 m32, tip 3b5ac93b68) |
| [lsr-address-registers](lsr-address-registers.md) | LSR address-register term (LU2): tried, not landed |
| [lsr-lu2-drop-2026-12-07](lsr-lu2-drop-2026-12-07.md) | LU2 dropped at x86-32 -O1 to -O3, kept at -Os and in real mode |
| [lsr-callees](lsr-callees.md) | LSR callees against the pin, same IR — w-3, 2026-10-22 |
| [machine-scheduler-plan](machine-scheduler-plan.md) | Machine Instruction Scheduler (codegen row 65) |
| [machine-cleanup-compile-plan](machine-cleanup-compile-plan.md) | Machine clean-up compile time: plan to 1.0x of the pin |
| [shared-liveness-poc](shared-liveness-poc.md) | Shared liveness across the scheduler and allocator: worth under 0.5% of the compile |
| [machinecombiner-translation-plan](machinecombiner-translation-plan.md) | Translating MachineCombiner (slot 40) |
| [old-allocator-modules](old-allocator-modules.md) | Old allocator modules: last callers and the PR that deletes each |
| [peephole-vs-pin](peephole-vs-pin.md) | Peephole cost by sub-pass against the pin on d_faces -O2 (2026-10-25) |
| [pei-plan](pei-plan.md) | Prologue/Epilogue Insertion and Frame Finalization (row 80): plan |
| [phielimination-completion-plan](phielimination-completion-plan.md) | PHIElimination: completing the translation (row 61) |
| [pin-slot-table](pin-slot-table.md) | Pin pipeline slots against llrm's pipeline |
| [premise-peephole-sink-scheduler](premise-peephole-sink-scheduler.md) | Premise tests: Peephole, MachineSink, Machine Scheduler |
| [process-implicit-defs-plan](process-implicit-defs-plan.md) | ProcessImplicitDefs: the translation |
| [qb-host](qb-host.md) | The QB runtime on a Linux or macOS host with SDL: layout, build, what was checked, what is missing (#4669) |
| [x-base64-ties](x-base64-ties.md) | x_base64: the two ties that flip in the shared-LiveIntervals landing |
| [twoaddress-cost-plan](twoaddress-cost-plan.md) | TwoAddress and LiveIntervals compile cost against the pin: callgrind attribution, four steps |
| [twoaddress-rest-plan](twoaddress-rest-plan.md) | Row 62: what of TwoAddressInstructionPass is left |
| [row23-plan](row23-plan.md) | Row 23: CodeGenPrepare translation plan |
| [row43-plan](row43-plan.md) | Row 43: Machine CSE, what is left |
| [earlycse-snapshot-deviate](earlycse-snapshot-deviate.md) | EarlyCse forks the function and context where the pin mutates in place: DEVIATE EC-1, about 6.8 M |
| [first-divergence-m32](first-divergence-m32.md) | First divergence from the pin for 71 programs, m32 -O2, counted by cause (2026-10-25) |
| [row44-plan](row44-plan.md) | Row 44: MachineSink translation plan |
| [row45-cost-plan](row45-cost-plan.md) | The Peephole's compile cost by sub-pass at the tip, the LLVM home of each, rows R45-1 to R45-6 with dates (2026-10-24) |
| [row45-plan](row45-plan.md) | Row 45: PeepholeOptimizer translation plan |
| [fp-stackifier-plan](fp-stackifier-plan.md) | X86FPStackifier: compile-cost plan |
| [mssa-build-plan](mssa-build-plan.md) | MemorySSA build cost: the pin builds as often, 11x cheaper per build |
| [mssa-lazy-refs-design](mssa-lazy-refs-design.md) | MemorySSA clients: references made when asked (design, priced) |
| [row61-deleted-tests](row61-deleted-tests.md) | Row 61: the tests deleted with the non-RFP route |
| [row63-66-plan](row63-66-plan.md) | Rows 63 (RegisterCoalescer) and 66 (RAGreedy): translation plan |
| [row82-plan](row82-plan.md) | Row 82, Control Flow Optimizer: translation plan |
| [scev-predicates-plan](scev-predicates-plan.md) | SCEV predicates (S3 rank 5): plan |
| [scev-s3-stubs](scev-s3-stubs.md) | SCEV stubs (S3), ranked |
| [segment-cast-audit](segment-cast-audit.md) | Casts through the selector space: audit |
| [selectiondag-c2-plan](selectiondag-c2-plan.md) | C2: m16 patterns for the DAG selector |
| [selectiondag-switch-plan](selectiondag-switch-plan.md) | SelectionDAG switch plan, revised 2026-10-22 |
| [selectiondag-builder-gaps](selectiondag-builder-gaps.md) | What the pin's `visit*` has that the DAG builder lacks (sdag-a) |
| [selectiondag-far-builder](selectiondag-far-builder.md) | Far and huge pointers in the DAG builder (sdag-a) |
| [old-selector-reds](old-selector-reds.md) | The 11 old-selector tests ignored since #4992, with the delta and m16 size of each |
| [old-selector-retirement](old-selector-retirement.md) | What the old selector leaves to retire after the DAG flip, surveyed by reading |
| [selectiondag-default-readiness](selectiondag-default-readiness.md) | What must be true to make `--isel=dag` the default (sdag-a) |
| [jumps-profile-d_faces](jumps-profile-d_faces.md) | Line profile of ControlFlow (`jumps`) on d_faces -O2 against the pin's BranchFolder (2026-10-25) |
| [landing-batch-time](landing-batch-time.md) | Where a landing batch's wall clock goes: stages, the long pole, changes that keep the gate (2026-10-25) |
| [d64-4-s3-inventory](d64-4-s3-inventory.md) | D64-4 S3 float programs for tests/llc and the pin asm each must match at m64 (sdag-a) |
| [selectiondag-tail-calls](selectiondag-tail-calls.md) | Tail calls in the DAG path: pin functions, steps, dates (sdag-a) |
| [selectiondag-huge-memmove](selectiondag-huge-memmove.md) | memmove of huge pointers: the pin's behaviour, options, decision date 10-30 (sdag-a) |
| [selectiondag-x87-contract](selectiondag-x87-contract.md) | What the DAG legalizer hands the x87 emitter and stackifier (sdag-b) |
| [setcc-chain-plan](setcc-chain-plan.md) | setcc chain vs branch (x_mergesort, stft bq32, nhstutil leaves) |
| [shared-liveintervals-plan](shared-liveintervals-plan.md) | TwoAddress on a shared LiveIntervals (row 62, row 62b) — owner anyisa, due 2026-11-20 |
| [shared-se](shared-se.md) | One ScalarEvolution across the loop passes — w-3, plan note 2026-10-28 |
| [simplifycfg-jt-cvp-cost](simplifycfg-jt-cvp-cost.md) | SimplifyCFG + JumpThreading + CVP compile cost: ranked callees |
| [struct-copy-rows](struct-copy-rows.md) | Struct-copy rows R2 and R3 (#3621): cause |
| [tail-dup-placement](tail-dup-placement.md) | Tail duplication and block placement: premise tests — w-3, 2026-10-22 |
| [twoaddress-reschedule-plan](twoaddress-reschedule-plan.md) | TwoAddress: rescheduleMIBelowKill and rescheduleKillAboveMI |
| [x86-fixup-passes-plan](x86-fixup-passes-plan.md) | X86 Fixup SetCC (48), EFLAGS copy lowering (54), Byte/Word Instruction Fixup (98): plan (2026-10-22) |
| [divrem-helper-card-2026-12-15](divrem-helper-card-2026-12-15.md) | DIVREM-HELPER (m32 i64 remainder): never measured; decide by 2026-12-27, else retire |
| [6502-expiry-card](6502-expiry-card.md) | 6502 deviations with no recorded measure: the measure to take by 2026-12-27 |

## Docs with the change

A change to a pass, analysis, flag, level, tool, target or runtime updates its doc in the same PR. A pass's `//!` header is its doc; after editing one, run `tools/fmt.sh` (it rewraps header comments), then `python3 tools/docs/docsbuild/build.py --sync` and commit what it writes. A page of `docs/architecture/` joins its readme's Contents list by front matter (`architecture-index:` and `architecture-order:`, tools/docs/docsbuild/archindex.py); `build.py --sync` rewrites the list, and `--check` fails on a stale one. The tests (`pytest tools/docs/docsbuild`, `tests/header_mir.rs`) fail on a stale page, a missing section or a malformed MIR example.
| [selectiondag-plan](selectiondag-plan.md) | Translating SelectionDAG selection (slot row 28): the pin's structure, what replaces each part, the generated matcher, shadow mode then switch then delete, with owners and dates |
| [dag-assert-ext](dag-assert-ext.md) | `AssertZext`/`AssertSext` for extended arguments and results: why the DAG needs them, what drops them, SD43 |
| [regalloc-matrix-profile](regalloc-matrix-profile.md) | LiveRegMatrix cost on d_faces m32 -O2 against the pin: ~10.8 M of the 77.6 M allocator, ~4.5 M over the pin |
| [regpressure-plan](regpressure-plan.md) | Per-set register pressure for the pre-RA scheduler: tracker, limits, deltas; the half w2 calls |
| [alloc-by-caller](alloc-by-caller.md) | Allocation and copy cost of d_faces -O2 by caller: flat, 9.4% of Ir, no single cut; successors/predecessors do not allocate |
| [cgp-switch-type](cgp-switch-type.md) | `optimizeSwitchType`: a switch on i8/i16 is widened to i32 as the pin does; m16 keeps it narrow; byte evidence |
| [scaling-gate-rebaseline-2026-10-28](scaling-gate-rebaseline-2026-10-28.md) | The 43 `test_scaling_gate` tests re-baselined per test against the current step names: old to new mapping, bounds |
| [scev-persistent-se](scev-persistent-se.md) | One persistent SE across the loop passes: trip-count computes 7 -> 3, plan, files, risks |
| [darwin-cause-cards-2026-11-03](darwin-cause-cards-2026-11-03.md) | arm64-macos: cells worse than the best of pin and gcc-13, same-IR check, cause per cell, DOS-flavoured programs (2026-11-03) |
| [darwin-winners-2026-11-03](darwin-winners-2026-11-03.md) | arm64-macos winner table per level (bytes, clocks) from the 440-row matrix, with the cause card of each cell above best |

## Dated notes

A/B runs, cause cards and plans by target, kept for the numbers they hold.

| Doc | Holds |
|---|---|
| [6502-alloca](6502-alloca.md) | 6502-ALLOCA: DynamicStackAlloc at 6502 |
| [6502-frame-operand-lowering](6502-frame-operand-lowering.md) | 6502 frame-operand long ops (call_keeps at -Os): tried, no gain |
| [6502-callkeeps-vehicle](6502-callkeeps-vehicle.md) | 6502-CALLKEEPS-SIZE: which pass closes the last cell over best |
| [6502-byte-multiplier-ab-2026-11-12](6502-byte-multiplier-ab-2026-11-12.md) | 6502: a product by a byte stops at its last set bit (-O2, 2026-11-12) |
| [6502-flag-motion-audit-2026-11-13](6502-flag-motion-audit-2026-11-13.md) | 6502 flag motion audit, 2026-11-13 |
| [6502-float-compare-ab-2026-11-12](6502-float-compare-ab-2026-11-12.md) | 6502 hand-written float compares, A/B (2026-11-12) |
| [6502-gcc-rejudge](6502-gcc-rejudge.md) | 6502 vs gcc: the re-judge after the flag fix |
| [6502-held-splat-ab-2026-11-12](6502-held-splat-ab-2026-11-12.md) | 6502: a sign byte that is held is not splatted again (2026-11-12) |
| [6502-image-bytes](6502-image-bytes.md) | 6502 bytes are linked image bytes, in every column |
| [6502-lto-order-ab-2026-11-12](6502-lto-order-ab-2026-11-12.md) | 6502: whole program internalizes before the mid-end (2026-11-12) |
| [6502-narrowiv-os-ab-2026-11-11](6502-narrowiv-os-ab-2026-11-11.md) | 6502 narrowiv at -Os A/B, 2026-11-11 |
| [6502-narrowiv-speed-ab-2026-11-12](6502-narrowiv-speed-ab-2026-11-12.md) | 6502 narrow counters at speed + LU19/LU22, A/B, 2026-11-12 |
| [6502-revisit-demanded-ab-2026-11-12](6502-revisit-demanded-ab-2026-11-12.md) | A node simplified by demanded bits is revisited (2026-11-12) |
| [6502-scaled-counter-ab-2026-11-12](6502-scaled-counter-ab-2026-11-12.md) | 6502: a constant multiple of a narrow counter steps (LU19, 2026-11-12) |
| [6502-sign-splat-ab-2026-11-12](6502-sign-splat-ab-2026-11-12.md) | 6502: a word shifted right by 15 splats its sign once (2026-11-12) |
| [6502-sink-save-bracket-ab-2026-11-12](6502-sink-save-bracket-ab-2026-11-12.md) | 6502: a literal stored while a is live is stored where a is dead (2026-11-12) |
| [6502-varargs](6502-varargs.md) | 6502-VARARGS: va_start/va_arg/va_end/va_copy at 6502 |
| [6502-whole-program-ab-2026-11-11](6502-whole-program-ab-2026-11-11.md) | 6502 -fwhole-program A/B, 2026-11-11 |
| [6502-widening-multiply-ab-2026-11-12](6502-widening-multiply-ab-2026-11-12.md) | 6502: a product of two words is one 16 x 16 -> 32 multiply (-O2/-O3, 2026-11-12) |
| [x87-expiry-card](x87-expiry-card.md) | x87 deviations with no recorded measure: measured 2026-12-16, results table inside |
| [x87-latch-edges-card](x87-latch-edges-card.md) | x87 phi rotation on an exiting latch: one site, fix or retire by 2027-01-14 |
| [arm64-ldn-stn-rows](arm64-ldn-stn-rows.md) | arm64 ld2/st2/st4 selection (S4): what is left |
| [arm64-vectorization-poc](arm64-vectorization-poc.md) | arm64 vectorization POC: card (2026-11-10, branch alim/arm64-vec-poc, local, no merge) |
| [codegen-slot-table](codegen-slot-table.md) | Codegen slot table: pin pass, state, ours, why |
| [external-comparator-traps](external-comparator-traps.md) | External columns that are not comparisons |
| [m16-x87-stack-card](m16-x87-stack-card.md) | m16 x87: `wait`, control-word switches and fxch against Borland and the pin: counts, no code (2026-12-16) |
| [looprotate-analyses-plan](looprotate-analyses-plan.md) | LoopRotate keeps its analyses: port plan |
| [os-trial-order-card](os-trial-order-card.md) | -Os trials: COMBINER-OS is decided only on the variant the other trials chose; bintree c -Os x86_64 243 B against 241; deciding it also on the base: one site, +1.6% to +2.7% x86 -Os compile, no head (review 2027-01-14) |
| [m16-sieve-os-card](m16-sieve-os-card.md) | sieve c -Os on m16, 120 B against ow 111: a known worse cell, its four parts and why each stays (review 2027-01-14) |
| [m16-open-rows](m16-open-rows.md) | m16 open rows vs the best external (2026-11-08) |
| [m16-stack-check-os-card](m16-stack-check-os-card.md) | m16 -Os stack-check programs above Open Watcom; CSR5 byte-price POC (fix or retire by 2027-01-14) |
| [qb-norecurse-card](qb-norecurse-card.md) | QB test-corpus cells the fixed `__main` norecurse fact moved: two m16 -Os cells larger by 9 and 11 B, m64 O2/O3 vectorized (review 2027-01-14) |
| [m16-qbdos-table](m16-qbdos-table.md) | m16 QB 4.5 bench programs at dbc87ac2adb1 against the best of bc, pds71 and vbdos: no cell worse; O2 priced clocks geomean 0.180, Os bytes 0.680 |
| [m16-margins-card](m16-margins-card.md) | m16 lowest-margin bench cells (floats O2, histo/scroll/tile/huge Os) and the jpeg compile remainder: causes read, no fix applies (review 2027-01-14) |
| [m16-stack-align-card](m16-stack-align-card.md) | m16 misaligned dword operands left at the tip, per cell with cause: B$ENRA frames (grep bq16), unaligned Nib constant tables, no PDS 7.1 phase (2026-12-19, review 2027-01-14) |
| [m16-reference-cells-card](m16-reference-cells-card.md) | m16 reference cells that print no number: huge/tc, stft_single tc/ow (cause not narrowed) |
| [m16-far-long-pack-card](m16-far-long-pack-card.md) | m16 -Os: a `long` made a far pointer packed and taken apart again; retired (2 sites) |
| [m16-scale-sink-card](m16-scale-sink-card.md) | m16: a scaled index sunk into an inner loop it cannot fold into; making it apart grew -Os (review 2027-01-14) |
| [m16-far-winner-card](m16-far-winner-card.md) | m16: far arrays at one index keep a scaled index past the LSR complexity limit; a held-register vote spilled (review 2027-01-14) |
| [m16-index-pointer-card](m16-index-pointer-card.md) | m16: four loop indices on three index registers; one pointer for `i+j` estimated 6% (design only, review 2027-01-14) |
| [m16-wide-address-card](m16-wide-address-card.md) | m16: a 32-bit address in place of index-register juggling; 2 certain sites, both cold (design only, review 2027-01-14) |
| [m16-segment-reload-card](m16-segment-reload-card.md) | m16 -Os: a selector reloaded inside a loop; 0 public sites, no public repro (design only, review 2027-01-14) |
| [qb-runtime-bundles-card](qb-runtime-bundles-card.md) | QB runtime objects whose entries link each other's needs: 12 left, upper bounds, 540 B in the bench (design only, review 2027-01-14) |
| [m32-io-clocks](m32-io-clocks.md) | m32 file programs: clocks against main and gcc/clang |
| [m68k-alloca](m68k-alloca.md) | M68K-ALLOCA: DynamicStackAlloc at m68k |
| [m68k-bitcount-cells](m68k-bitcount-cells.md) | M68K-BITCOUNT: whole-program bytes against the gcc-style call form (68020) |
| [m68k-clocks-table](m68k-clocks-table.md) | m68k executed clocks and bytes: ours against the best of gcc and clang (2026-11-11 00:20Z, m68k-b) |
| [m68k-compile-failures](m68k-compile-failures.md) | M68K-CS: valid programs the m68k selector refused (2026-11-09) |
| [m68k-float-in-memory-loop](m68k-float-in-memory-loop.md) | m68k float_in_memory_loop (2026-11-11) |
| [m68k-inline-sieve-card-2026-11-12](m68k-inline-sieve-card-2026-11-12.md) | m68k sieve -O2: why the inline trial cannot see its loss (2026-11-12) |
| [m68k-known-wrong-align](m68k-known-wrong-align.md) | M68K-KNOWN-WRONG-ALIGN: an over-aligned local is silently misaligned |
| [m68k-medium-pin-pc16](m68k-medium-pin-pc16.md) | The pin's medium model at the 68020 cannot link past 32 KiB (2026-11-09) |
| [m68k-mul-price-worse-cells](m68k-mul-price-worse-cells.md) | 8532 priced multiply decomposition: the cells worse than base |
| [m68k-stack-align-row](m68k-stack-align-row.md) | M68K-STACK-ALIGN: the frame rounds to 4, not the pin's 8 |
| [m68k-va-double-row](m68k-va-double-row.md) | M68K-VA-DOUBLE: a variadic double after an odd-size named argument |
| [m68k-worse-families](m68k-worse-families.md) | m68k: the 478 clock-worse cells by family (2026-11-11 01:25Z, m68k-b) |
| [nib-twin-template](nib-twin-template.md) | Nib reference twins |
| [snapshot-resume-trials](snapshot-resume-trials.md) | Snapshot-resume for trial passes (design note, 2026-11-11) |
| [spill-zext-ab-2026-11-12](spill-zext-ab-2026-11-12.md) | SPILL-ZEXT A/B, 2026-11-12 |
| [wsz-cause-cards-2026-11-11](wsz-cause-cards-2026-11-11.md) | wasm32 cause cards WSZ-6..31 (llrm-wasm-b, 2026-11-11) |
| [z80-alloca](z80-alloca.md) | Z80-ALLOCA: DynamicStackAlloc at z80 |
| [z80-carry-ops-ab-2026-11-10](z80-carry-ops-ab-2026-11-10.md) | z80 carry ops: sweep against the release/next tip (2026-11-10) |
| [z80-commute-ab-2026-11-09](z80-commute-ab-2026-11-09.md) | z80 commute A/B, 2026-11-09 |
| [z80-deviation-rows](z80-deviation-rows.md) | z80 deviations: bytes and T-states with each switched off, 2026-12-02 |
| [z80-fshr1-ab-2026-11-11](z80-fshr1-ab-2026-11-11.md) | z80 FSHR1: a long shifted right by one, A/B (2026-11-11) |
| [z80-long-order-ab-2026-11-10](z80-long-order-ab-2026-11-10.md) | z80 long argument/result order: A/B (2026-11-10) |
| [z80-routine-pricing-card-2026-11-11](z80-routine-pricing-card-2026-11-11.md) | z80 module-level routine pricing: design card, 2026-11-11 |
| [z80-shl32-ab-2026-11-11](z80-shl32-ab-2026-11-11.md) | z80 SHL32 over any two pairs: A/B (2026-11-11) |
| [z80-sp-frame-ab-2026-11-12](z80-sp-frame-ab-2026-11-12.md) | z80 SP-addressed frames: A/B (2026-11-12) |
| [z80-wshift-ab-2026-11-12](z80-wshift-ab-2026-11-12.md) | z80 WSHIFT: a variable i64 shift as an in-place loop, A/B (2026-11-12) |
| [indirectbr-guards-2026-11-20](indirectbr-guards-2026-11-20.md) | indirectbr and blockaddress: each guard and the test that pins it (#10353) |
| [m68k-class-splitting-plan](m68k-class-splitting-plan.md) | m68k register class splitting: scoping plan (2026-11-24) |
| [m68k-trial-clock-estimate-plan](m68k-trial-clock-estimate-plan.md) | m68k trial clock estimate with a layout-dependent weight: scoping (2026-11-24) |
| [m68k-worst-cell-plans](m68k-worst-cell-plans.md) | m68k worst cells ROTATE-WORD, DIV16-CONST and the run plans for the unroll re-judge and the WORDCMP un-fold |
| [m68k-nest-o1-card](m68k-nest-o1-card.md) | UNROLL-NEST-O1: decide the nest refusal in the first trial (no second compile); fix or retire by 2027-01-14 |
| [m68k-dead-store-loop-card](m68k-dead-store-loop-card.md) | DEAD-STORE-LOOP: `zeroed_compound_literal`, a store loop a later memset overwrites; the pin keeps it; survey 1 site; decide by 2027-01-14 |
| [m68k-known-loads-card](m68k-known-loads-card.md) | KNOWN-LOADS-WALKS: name the allocation cause of the extra moves in `known_loads_walks`; first cause by 2027-01-14 |
| [m68k-shift-two-counts-card](m68k-shift-two-counts-card.md) | SHIFT-TWO-COUNTS: `shift_two_counts` 68020 -O2/-O3 1.11x gcc; pin-equal, gcc keeps 0xFF in a register; price by 2027-01-14 |
| [m68k-word-sign-zero-guard-card](m68k-word-sign-zero-guard-card.md) | SIGN-ZERO-GUARD: `word_sign_zero_guard` 68020 -O2/-O3 +13 clk at 18% fewer bytes; three shapes to price by 2027-01-14 |
| [deviation-card-x87-measured-2026-12-24](deviation-card-x87-measured-2026-12-24.md) | 44 deviations measured or re-checked on 2026-12-24: SXS1 converted but for wasm and z80, 43 stay to 2027-03-24 |
| [deviation-card-x87-structural-2026-12-24](deviation-card-x87-structural-2026-12-24.md) | Eleven structural deviations re-read against the pin on 2026-12-24: ten stay to 2027-03-24, VPEE6 retired |
| [open-cells-os-x86](open-cells-os-x86.md) | x86 Os cells over the best bar, QB hostperf |
| [m1-divide-probe-2026-12-02](m1-divide-probe-2026-12-02.md) | M1-MUL multiply chains on a divide-by-constant probe: instructions, clocks, bytes on and off |
| [qb-clock-table-2026-12-02](qb-clock-table-2026-12-02.md) | QB m32 486-model clocks, SD446-MUL on/off and ours against gcc/clang, O1-O3, 14 programs and divide-path probes |
| [sd446-multiply-vsgcc-2026-12-02](sd446-multiply-vsgcc-2026-12-02.md) | SD446 multiply fallback off against on: vsgcc 486 clocks, instructions, bytes |
| [x86-os-inline-finished-trial-plan](x86-os-inline-finished-trial-plan.md) | x86 Os inline trial: build the calls the size guard refused, keep what pays: scoping |
| [z80-module-clock-estimate](z80-module-clock-estimate.md) | Z80 module price: the static clock estimate on smaller modules |
| [inliner-cleanup-qb](inliner-cleanup-qb.md) | What the inliner leaves against the pin on QB: stage and final-IR gaps per function, the prune and worklist fixes, what is left (2026-12-06) |
| [copy-placement-qb](copy-placement-qb.md) | QB backend against the pin on the same IR: instrument, totals per level, tail merge and late address sinking (2026-12-06) |
| [pass-trace-qb](pass-trace-qb.md) | First diverging pass or backend stage per QB function against the pin: `tools/pass_trace_diff.py`, same-input rules, findings (2026-12-06) |
