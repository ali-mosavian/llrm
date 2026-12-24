//! What analyses may ask of the target, which MIR does not state: the
//! driver names one for its program (`program::Program::target`), as
//! LLVM's `TargetMachine` gives its analyses `TargetTransformInfo`.

use std::collections::BTreeSet;

use crate::spaces::Spaces;

/// What a reference to a spilled value adds in clocks when it folds into a
/// memory operand, against the register form, and what one split copy costs
/// (`Tuning::spill_fold`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpillFoldClocks {
    /// A read folded (`add r, [slot]` for `add r, r2`).
    pub read: i64,
    /// A read and write of the same value folded (`inc [slot]` for `inc r`).
    pub update: i64,
    /// A write folded (`mov [slot], r`).
    pub store: i64,
    /// One split copy: the reload or store a region split inserts.
    pub copy: i64,
    /// What a copy of a value wider than the target's word adds (the
    /// operand-size prefix of real-mode code); a folded form carries the same
    /// prefix as the register form and adds nothing.
    pub wide_copy: i64,
}

/// The tuning limits of a target: one default (the pin's value, which every
/// target without an entry takes) and the overrides a target description
/// states. The names are the pin's `TargetLoweringBase` fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tuning {
    /// DEVIATE SD-REPFILL: at size, a constant fill whose stores take more
    /// bytes than a `rep stos` fill is the fill. None: the pin's stores.
    pub size_fill: Option<SizeFill>,
    /// `MaxStoresPerMemset`, and at size `MaxStoresPerMemsetOptSize`.
    pub max_stores_per_memset: usize,
    pub max_stores_per_memset_opt_size: usize,
    /// `MaxStoresPerMemcpy` and `...OptSize`: the load and store pairs of a
    /// constant copy.
    pub max_stores_per_memcpy: usize,
    pub max_stores_per_memcpy_opt_size: usize,
    /// `MaxStoresPerMemmove` and `...OptSize`.
    pub max_stores_per_memmove: usize,
    pub max_stores_per_memmove_opt_size: usize,
    /// Clocks a byte of code is worth, in thousandths, where a decision is
    /// made for size; 0: bytes alone decide.
    pub size_milliclocks_per_byte: i64,
    /// What a byte is worth in thousandths of a clock at speed; 0: bytes and
    /// clocks are not traded.
    pub speed_milliclocks_per_byte: i64,
    /// A fill is weighed against its loop on the target's prices at every
    /// level (`loopidioms::fills_pay`): strictly where the rate is 0 (neither
    /// clocks nor bytes may grow), by the rate where it is not. false: the
    /// pin's, which forms the memset whenever the stores allow.
    pub price_fills: bool,
    /// DEVIATE SD446-MUL-M16: a multiply by a constant the pin leaves an `imul`
    /// is the clock chain where `speed_milliclocks_per_byte` pays for its
    /// bytes (m16 -O2); false: the pin's `imul`.
    pub multiply_chains_at_speed: bool,
    /// DEVIATE MEMSET-PATTERN-SPEED (owner x86, exit 2026-12-31): isel fills a
    /// word or dword pattern with `rep stosw`/`rep stosd`, so
    /// `LoopIdiomRecognize` forms the fill with no `memset_pattern16` and the
    /// pre-ISel store loop is not made, at the speeds the fill's price pays
    /// (`Machine::fills_by_pattern` is the same at -Os for m16). false: the
    /// pin's loop.
    pub fills_pattern_at_speed: bool,
    /// DEVIATE PO1 (owner x86-m32, exit 2026-12-31 for the targets that keep
    /// it): at -Os the arguments of a call are popped into a dead register
    /// in place of `add sp,N` (one byte shorter, up to 7 clocks slower a
    /// call). false: the pin's, which pops only at `minsize`
    /// (X86FrameLowering.cpp:4116).
    pub pops_arguments_at_size: bool,
    /// Whether the call frame's phase is chosen for its calls and the
    /// push-or-reserve verdict priced in encoded bytes (`callframe.rs`).
    /// false: the pin's, phase 0 and ~3-byte estimates.
    pub call_frames_in_bytes: bool,
    /// Whether a zero-extending byte or word load is priced as one instruction
    /// (the pin's: `movzx` always, never `xor r,r; mov rl,m`), not by the
    /// 486's clocks. The x86 `-O1`..`-O3` judge counts executed instructions.
    /// false: priced by the timing table (`Profile::widens_load`).
    pub extension_by_count: bool,
    /// With `pops_arguments_at_size`: only in a block that runs at most once a
    /// call of the function. A pop is 4 clocks on the 486, the add 1: in a
    /// loop the pops cost more than the bytes they save.
    pub pops_arguments_cold_only_at_size: bool,
    /// DEVIATE PAD1 (owner x86-m32, exit 2026-12-31): at -Os a `sub sp,4`
    /// that is not the frame's is a push of a dead register (gcc's `i386.md`
    /// peephole2: `sub esp,4` is 3 bytes, `push eax` 1; a clock each). false:
    /// the pin keeps the `sub` (clang -Oz too).
    pub pushes_pad_at_size: bool,
    /// An x87 compare keeps `sahf` where bytes are held (-O1, size): `test ah,
    /// mask` is 2 bytes longer. DEVIATE X87-FCMP-AH names the target's own
    /// choice; the pin keeps `sahf` everywhere, so it is false there.
    pub keeps_sahf_where_bytes_are_held: bool,
    /// The target has a libc `memcpy` to call, so LoopIdiomRecognize forms a
    /// copy of run-time length whatever its size, as the pin does. false:
    /// DEVIATE (loopidioms.rs `variable_copy_pays`): the copy stays a loop
    /// where the inline `rep movs` that replaces it is more bytes.
    pub libc_memcpy: bool,
    /// DEVIATE SD446: a divide by a constant is chosen against the
    /// multiply-high sequence, in size-optimized code, by clocks plus bytes at
    /// `size_milliclocks_per_byte` (`hardware_divide_wins`); false, and at
    /// speed: the clocks and margin alone.
    pub divide_by_bytes: bool,
    /// A divide by a constant of a type narrower than a word keeps its `div`
    /// (DIV-OPTSIZE-1) only while at most this many values are live across it;
    /// 0: always. The `div` pins eax, edx and the divisor's register, the
    /// narrow multiply sequence none. m16 sets it (DIV-LIVE-M16); m32's
    /// DIV-LIVE is dropped 2026-12-01: ablated, 0 of 126 QB modules
    /// at O1, O2, O3 and Os and 0 of 484 vsgcc cells change.
    pub narrow_divide_live_limit: u32,
    /// The widest divide (in bits) `narrow_divide_live_limit` governs: 31 is
    /// "narrower than a word" on a 32-bit target; a 16-bit target whose `div
    /// edx:eax` pins the same registers at 32 bits sets 32.
    pub narrow_divide_live_max_bits: u32,
    /// Whether `narrow_divide_live_limit` also holds at -Os (false: -O1 only).
    pub narrow_divide_live_at_size: bool,
    /// DEVIATE SINK-EXT (owner x86-m32, exit 2027-03-13; measured #8008
    /// 2026-11-07: x_idioms -Os -61 B; other programs identical; re-measure by
    /// 2027-01-14): at size, MachineSink leaves an instruction where it is
    /// when moving it would replace its one result by more operands that
    /// die at it, across a later instruction that clobbers registers (more
    /// values spilled). false: the pin's sink. Measured 2026-12-01 by
    /// ablation (the pin's value for this id, stamp 4d95b42c51), the pin's
    /// minus ours: QB m32 Os whole -3 B (link.c); vsgcc Os x_idioms +6 B,
    /// clocks equal. Row M32-SINK-EXT. Exit 2026-12-21: re- measured; it
    /// goes when the pin's is no worse.
    pub sink_spares_ranges: bool,
    /// DEVIATE VASTART-PROMOTE (owner x86-m32, exit 2027-03-13; measured #8029
    /// 2026-11-07: m32 -Os sum/walk/after_struct 46/22/33 -> 27/9/20 B;
    /// re-measure by 2027-01-14): the target's `va_list` is one pointer, so
    /// `llvm.va_start` of it is a store of the first variadic argument's
    /// address (`llrm.vararg.address`) the mid-end can keep in a register.
    /// false: the pin's `va_start`, which leaves the list in memory.
    /// Measured 2026-12-01 by ablation (the pin's value for this id, stamp
    /// 4d95b42c51), the pin's minus ours: `os_va_list_promoted.c` (`sum`, a
    /// `va_arg` loop) .text 36 B against 23 B; no QB or vsgcc program has one
    /// (0 of 126 modules and 0 of 484 cells change). Exit 2026-12-21: re-
    /// measured; it goes when the pin's is no worse.
    pub promote_va_list: bool,
    /// DEVIATE SETCC-TREE-BRANCH (owner x86-m32, exit 2027-03-13; measured
    /// #8034 2026-11-07: sfm16_dbg m32 -Os 3073 -> 3051 B, no cell worse;
    /// re-measure by 2027-01-14, measured 2026-11-30 QB m32 -Os: ours is
    /// -41 B vs the pin in 4 modules): at -Os a sum `x + zext(c)` whose `c`
    /// is an `and`/`or` of two or more word compares is a branch around `x
    /// + 1` (the byte price of the `setcc` chain decides), where the pin
    /// keeps the `setcc`/`or`/`movzx` chain. false: the pin's lowering.
    pub branch_compare_trees_at_size: bool,
    /// DEVIATE CTPOP-LIBCALL-OS (owner x86-m64, exit 2027-03-12): in a function
    /// tuned for size, a population count with no `popcnt` instruction is a
    /// call of libgcc's `__popcountsi2`/`__popcountdi2`, where the pin expands
    /// the bit-twiddle inline. Only where the link has those routines. false:
    /// the pin's expansion.
    pub ctpop_libcall_at_size: bool,
    /// At -O1 (`OptLevel` 1) a full unroll is made only where its cost after
    /// the folding the analysis simulates does not exceed the rolled loop's
    /// size (gcc's size-neutral complete unroll); false: the pin's thresholds.
    pub unroll_never_grows_at_o1: bool,
    /// DEVIATE UNROLL-O1: a loop that can leave early (a search) keeps a
    /// compare and an exit in every copy, so unrolling it grows the code and
    /// saves little; under the byte price at speed it was taken anyway (QB m32
    /// -O1: 6,287 B). false: the byte price alone.
    pub unroll_early_exits_never_grow_at_o1: bool,
    /// UNROLL-O1-TRIAL: the unrolled
    /// size, in the unroll units, up to which a loop the -O1 rule above
    /// refused is unrolled on trial; the driver compiles the module again
    /// and keeps the unroll only if neither its bytes nor its executed work
    /// grow (`Tti::unroll_trial_threshold`). `None`: no trial.
    pub unroll_trial_at_o1: Option<u32>,
    /// Whether that trial takes only a step of a nest of known trips (a lone
    /// loop the -O1 rule refused did not pay on x86-m32: 1 of 46 programs).
    /// False: any refused loop under the threshold, which is what the 6502
    /// and m68k trials were fit on (float_in_place_update: 9441 B at -O1
    /// against 19 B).
    pub unroll_trial_nests_only: bool,
    /// DEVIATE UNROLL-OS-TRIAL (owner x86-m32, exit 2027-03-13): the unrolled
    /// size, in the unroll units, up to which a loop the -Os threshold
    /// refused is unrolled on trial; kept where the finished object is
    /// smaller, or grows by a few bytes a function and runs less
    /// (`Tti::unroll_trial_at_size`). `None`: no trial.
    /// Measured 2026-12-01 by ablation (the pin's value for this id, stamp
    /// 4d95b42c51), the pin's minus ours: QB m32 Os whole +12 B (2 modules);
    /// vsgcc Os +27 B, clocks x1.56 (x_life x2.05). Re-measured 2026-12-14
    /// (tip f9e241400d, trial off by ablation, QB qb-canonical 126 modules):
    /// the trial saves 12 B whole at m32 and at m64 (0.004%) and costs 3.2%
    /// (m32) and 5.7% (m64) of the -Os compile; global symbol sets equal. Its
    /// clocks are not re-measured. Exit 2027-03-13: it goes unless a clocks
    /// run shows the vsgcc gain still stands.
    pub unroll_trial_at_size: Option<u32>,
    /// A function that binds locally (external linkage, hidden or protected,
    /// or default visibility in code that is not shared-library code) takes
    /// part in the callee-written-registers facts, as GCC's `-fipa-ra` uses
    /// every definition no other definition can replace; the pin's
    /// `RegUsageInfoCollector` takes local linkage only
    /// (`isSafeForNoCSROpt`) and is off by default. No target sets it: m64
    /// had it until 2026-11-22 (QB core, IPRA on minus off: Os +112 B, O2
    /// +542 B, no executed-instruction gain; row IPRA-DSO-LOCAL). The
    /// environment variable `LLRM_IPRA_BINDS_LOCAL` turns it on for a run.
    pub ipra_binds_local: bool,
    /// DEVIATE IPRA-OS-TRIAL (beyond the pin; owner x87, exit
    /// 2026-12-31): at -Os a module where a function calls a locally binding
    /// one is assembled again with `ipra_binds_local` and the smaller object
    /// kept. QB m64 Os -396 B over 126 objects (15 better, 0 worse;
    /// 2026-12-02), tests/c Os -190 B, none worse. false: the pin's.
    pub ipra_trial_at_size: bool,
    /// Whether the -Os inliner counts the saving of a callee that goes with its
    /// last call in instruction units, as the pin does. False (D13): the
    /// saving is not taken, because a copy carries more bytes than its
    /// units where an argument is several words (x86-m16:
    /// corpus function, 21 units, ~70 B a copy, three copies +181 B).
    pub inline_dying_credit_at_os: bool,
    /// `Tti::inline_trial_keeps_shrinking_copy`: a priced inline trial keeps a
    /// copy that leaves the module no larger and saves clocks, though no
    /// callee goes with it.
    pub inline_trial_keeps_shrinking_copy: bool,
    /// `Tti::inline_trial_groups_sites`.
    pub inline_trial_groups_sites: bool,
    /// `Tti::inline_trial_skips_rejected`.
    pub inline_trial_skips_rejected: bool,
    /// `Tti::frame_slot_add_with_saved`.
    pub frame_slot_add_with_saved: bool,
    /// `Tti::inline_trial_cold_margin`.
    pub inline_trial_cold_margin: i64,
    /// DEVIATE INL-O1-TRIAL-M64 (owner x86-m64, exit 2026-12-31, measured
    /// 2026-12-02 by ablation on QB m64 -O1: -36,337 B whole, synth.c -36,576 B
    /// (101,188 -> 65,572; gcc-15 78,980, the pin's clang 105,306), 15 files
    /// worse (max +240 B), 22 better; instructions:u of the 14 bench programs
    /// +0.39% geomean, for_int +4.15%): `inline_size_bytes` at -O1 alone (the
    /// byte-measured size view, the second round, and the trial of a callee the
    /// bound refused, kept where the caller comes out smaller); the -O2 and
    /// -O3 callers keep the units. False: the bound's verdict stands. arm64
    /// (DEVIATE INL-O1-TRIAL-ARM64) has no byte view: the second round and the
    /// trial run in units.
    pub inline_trials_at_o1: bool,
    /// DEVIATE RL-EXITING-LATCH (owner x86-m32, exit 2027-03-13, re-measure by
    /// 2027-01-14, measured 2026-12-01 by ablation (the pin's value for
    /// this id, stamp d41ccca1c3), the pin's minus ours: mandel m32 -O1
    /// +1.9% clk (+11,253), -O2/-O3 +1.8%, the pin 40 B smaller; goes when
    /// the pin's is no worse):
    /// `Tti::rotation_of_exiting_latch_when_guard_folds`.
    pub rotate_exiting_latch_when_guard_folds: bool,
    /// DEVIATE INL-O1 SIZE (owner m32-o1-small, exit 2026-11-14): the inliner
    /// counts a callee in bytes of encoded code by instruction kind
    /// (`Tti::inline_size_view`), not in the pin's units of one per
    /// instruction. false: the pin's units.
    pub inline_size_bytes: bool,
    /// DEVIATE SWITCH-LOOKUP-TRIAL (owner x86-m32, exit 2027-03-13; measured
    /// #10225 2026-11-17: x_switch_ranges Os 207 -> 174 B, gcc 203; re-measure
    /// by 2027-01-14, measured 2026-11-30 QB m32 -Os: ours is -24 B vs the
    /// pin 2 of 126 modules): at -Os the module is compiled again with the
    /// switches `simplifySwitchLookup` turned into a lookup table left as
    /// switches (compares, or the backend's own jump table) and the smaller
    /// object kept. false: the pin's.
    pub switch_lookup_trial_at_size: bool,
    /// DEVIATE LSR-OFF-TRIAL (owner x86-m32, exit 2027-03-10, row
    /// LSR-OFF-TRIAL; measured 2026-12-10 QB m32 -Os, 126 modules, whole
    /// bytes: -1,122 B, exec.c -618 B; the pin's `-disable-lsr` is smaller too:
    /// exec.c -1,056 B): at -Os the module is compiled again with
    /// LoopStrengthReduce skipped where it rewrote a loop, and the smaller
    /// object kept. false: the pin's.
    pub lsr_off_trial_at_size: bool,
    /// DEVIATE PINLESS-INLINE-LOOPSITE (owner x86-m64, exit 2027-03-12, row
    /// PINLESS-INLINE-LOOPSITE; measured 2026-12-12 QB m64 -O3, 54 programs
    /// geomean 0.9936; -O3 only: at -O2 it gained nothing, 54 programs 1.0001):
    /// at a speed site whose frequency over the caller's entry
    /// is at least the first number, the callee's threshold and the recursive
    /// edge growth bar are the second and third numbers, in percent of the
    /// pin's / the target's (gcc's `want_inline_small_function_p` raises the
    /// auto limit by `param_inline_heuristics_hint_percent` for a call in a
    /// loop, and `big_speedup_p`). None: the pin's.
    pub inline_loop_site_credit: Option<(u32, u32, u32)>,
    /// DEVIATE PINLESS-INLINE-CONSTARG (owner x86-m64, exit 2027-03-12, row
    /// PINLESS-INLINE-CONSTARG; measured 2026-12-12 QB m64 -O3: a QB bench
    /// program at -11.3%, 55 programs geomean 0.9977): the percent of the
    /// speed inline threshold a callee gets at a site where a constant
    /// argument folds one of its branches, switches or selects (gcc's
    /// ipa-fnsummary predicate). 0: the pin's.
    pub inline_constarg_credit_percent: u32,
    /// DEVIATE CSR-OS-TRIAL (owner x86-m64, exit 2027-03-10): at -Os the module
    /// is compiled again with a callee-saved register's first use costing
    /// nothing in the allocator (the pin weighs it by block frequency and
    /// spills a value live across a call on a cold path), and the smaller
    /// object kept. false: the pin's.
    pub csr_trial_at_size: bool,
    /// gcc `estimate_growth`: an -Os SZ2 trial that only the dying callee's
    /// credit made acceptable by the instruction count must also leave the
    /// bytes no larger (`Tti::opt_size_inline_credit_gate`).
    pub inline_trial_credit_gate: bool,
    /// DEVIATE LIR-COPY-TRIAL (owner x86-m32, exit 2027-03-13; measured #10220
    /// 2026-11-17: x_radix Os 310 -> 288 B, gcc 287; re-measure by 2027-01-14,
    /// measured 2026-11-30 QB m32 -Os: ours is -45 B vs the pin in 1
    /// module): at -Os the module is compiled again with the copy loops of
    /// a count the loop alone knows left as loops (no `memcpy` call) and
    /// the smaller object kept. false: the pin's, which always calls.
    pub loop_idiom_copy_trial_at_size: bool,
    /// DEVIATE JT-LATCH-TRIAL (owner x86-m32, exit 2027-03-13; measured #10218
    /// 2026-11-17: x_radix Os 306 -> 294 B, x_prefix 167 -> 153; no cell worse;
    /// re-measure by 2027-01-14, measured 2026-11-30 QB m32 -Os: ours is
    /// -55 B vs the pin in 4 modules): at -Os the module is compiled again
    /// without the copies of a loop latch JumpThreading made (gcc's
    /// backward threader refuses a path through the latch) and the smaller
    /// object kept. false: the pin's.
    pub jump_threading_latch_trial_at_size: bool,
    /// DEVIATE OB1: see `Tti::unroll_object_bound`.
    pub unroll_object_bound: Option<u32>,
    /// Thousandths of a byte one unit of the inliner's code size is: the
    /// units count instructions (one each, a call 3 to 5), the bytes a callee
    /// takes are 3.5 to 5 times that on x86 (22 callees of the m32 O1 corpus:
    /// median 3.99 bytes per unit). Scales the growth the -O1 bytes-vs-clocks
    /// check compares with its per-byte rate; 1000: one byte a unit.
    /// DEVIATE INL-O1 unit scale (owner x86-m32, exit 2026-12-05). Stated cost,
    /// exit 2026-11-15 (strict -O1 clocks, not waived): x_sf_cmp64 81196 ->
    /// 93965 clk (best gcc/clang 90307), x_sf_div 146540 -> 152986 (149453),
    /// x_sf_mul 82587 -> 88263 (88107). Recovery: weigh callee size against
    /// the site's frequency and loop depth.
    pub inline_o1_unit_bytes_milli: i64,
    /// DEVIATE INL-O2 (rate; owner x86-m32, exit 2026-12-31, measured
    /// 2026-12-03 by ablation, m32 -O1: the pin's threshold is QB +14,213 B,
    /// vsgcc +10,086 B and +0.11% instructions; row INL-O2): what a byte of
    /// growth is worth, in thousandths of a clock, to a speed caller's inline
    /// (`Tti::speed_inline_milliclocks_per_byte`; the pin has no such rule).
    /// m32 keeps it for trials only (`speed_inline_rate_cuts_under_bar`).
    /// 0: the pin's threshold alone.
    pub speed_inline_milliclocks_per_byte: i64,
    /// `Tti::speed_inline_rate_at_o1`: whether that rate binds at -O1 too
    /// (false by default; m32's -O1 has its own rule, INL-O1).
    pub speed_inline_rate_at_o1: bool,
    /// `Tti::speed_inline_rate_cuts_under_bar`.
    pub speed_inline_rate_cuts_under_bar: bool,
    /// `Tti::callee_saved_clocks`: (scratch registers, preserved registers,
    /// clocks to save and restore one). None: not priced.
    pub callee_saved: Option<(i64, i64, i64)>,
    /// DEVIATE SD-DIVMAG (owner x86, exit 2027-03-10, row SD-DIVMAG): a signed
    /// divide by a negative constant is the negation of the divide by its
    /// magnitude, so it shares the multiply-high of the remainder (`x % -c`
    /// is `x % c`); the pin multiplies twice (div_constants_long -O2 +4.1%
    /// clk over gcc). 11-24 instrs:u, ON vs OFF: m64 -2.1%, m32 -1.8%,
    /// outputs equal; 0 of 126 QB -Os modules touched. Gated cycles due
    /// before the exit; a regression over 1% retires it.
    /// false: the pin's `BuildSDIV`.
    pub sdiv_by_magnitude: bool,
    /// What one call costs in clocks when the inliner prices its latency
    /// (`Tti::call_sequence_cost`): the call and return, each argument word
    /// pushed, and the caller's pop of them. The pin prices the call as one
    /// instruction (4 on x86), which at 486 prices (call 3, ret 5, a push and
    /// a pop each) is a third of the sequence. 0 fixed: the pin's flat price.
    pub call_sequence_fixed_clocks: i64,
    pub call_sequence_argument_clocks: i64,
    pub call_sequence_pop_clocks: i64,
    /// DEVIATE INL-O1 ENTRY (owner x86-m32, exit 2026-11-15): the -O1
    /// bytes-vs-clocks check weighs a site's frequency by how often its
    /// function runs (the calls to it up the call graph), not by the
    /// function's entry alone: the bottom-up walk prices a helper in the
    /// function that calls it, which a hot loop up the graph runs 30 times
    /// more. false: the site's own frequency. Costs at m32 -O1 (A/B
    /// e09ff5f2a4^..e09ff5f2a4): x_jpeg_fixed +2.2% clk for -33% B (8415 ->
    /// 5647), x_sf_mul +22 clk (0.03%) over the best external. Closes: jpeg
    /// re-run against the best external (not yet measured); mul by the
    /// frequency of the call's own loop depth, or the row stays to the exit.
    pub inline_o1_weighs_entry: bool,
    /// IPSCCP runs a second time after ArgumentPromotion changed a body (the
    /// pin runs it once; DEVIATE SD443, interprocedural.rs).
    pub second_ipsccp: bool,
    /// The backend's `mergeConsecutiveStores` widens adjacent stores, as the
    /// pin's does, so the mid-end leaves them narrow (the inliner and the
    /// passes after it price the stores the pin's IR has). False: the
    /// mid-end's `mergestores` does (DEVIATE M1-MERGESTORES).
    pub stores_merge_in_backend: bool,
    /// DEVIATE LFTR1 (owner anyisa, review 2026-12-20): `FindLoopCounter` takes
    /// a counter with any constant step that cannot wrap, and a limit that
    /// costs one operation at most for it, not the pin's step of one
    /// (`isLoopCounter`, `m_scev_One`). x86 only: a step of two or `--i` kept
    /// its `ult`/signed test for the pin's LSR, and removing the rewrite is
    /// worse on every x86 width (m64 jpeg_single +16 B, m16 jpeg +4 B x8,
    /// m32 heapsort +1.8% clk, ld_horner +2.7%; 0 cells better at m64/m16,
    /// 2026-11-09). false: the pin's.
    pub lftr_any_stride: bool,
    /// At -Os a multiply by a constant stays an `imul` (the pin's `hasMinSize`
    /// rule, which the pin applies at -Oz only): the chain is no smaller.
    /// A constant `memset` past the store limit is `rep stos` at `-Os`
    /// (alignment or not), not the library call: the setup is 9-11 B against
    /// the call's 12-16. DEVIATE REP-OS (owner x86, exit 2027-03-13; measured
    /// #8277 2026-11-08: os_more -Os Dag 228 -> 214 B or less at m32 and m64,
    /// no cell larger; re-measure by 2027-01-14): the pin calls `memset`
    /// unless the destination is dword aligned and the size within 128
    /// bytes.
    pub rep_stos_at_size: bool,
    /// The largest constant fill (bytes) of less than dword alignment
    /// `rep_stos_at_size` takes; a larger one is the pin's `memset` call
    /// (`emitConstantSizeRepstos`: `Size > MaxInlineSizeThreshold`, 128). Like
    /// `rep_movs_at_size_max`. DEVIATE REP-STOS-OS (owner x86-m32, exit
    /// 2027-03-13; measured #9750 2026-11-13: m32 -Os counted cells 25 -> 23,
    /// none lost; re-measure by 2027-01-14, measured 2026-11-30 QB m32 -Os:
    /// ours is -167 B vs the pin in 12 modules, -O2 none): bounds itself to
    /// the pin's limit.
    pub rep_stos_at_size_max: u64,
    /// DEVIATE TRIAL-CAP anyisa 2027-01-14 (recorded in rows
    /// X86-M32-TRIAL-CAP: d_faces 5,111 -> 5,215 B, compile instructions
    /// 0.23x, and M68K-OS-TRIAL-CAP: suggest.c cap 3,000 -> 2,000 +160 B on
    /// 68000, user ruling 2026-11-26; re-measure by 2027-01-07, owner anyisa):
    /// bytes saved per G of compile re-measured; where it is poor the trial set
    /// shrinks, the cap does not move: a size bound on the trials, read
    /// through [`Tuning::trial_builds`]. A trial builds the module or the
    /// function again (8-14x a build on QB arm64 -Os); a function past this
    /// many instructions in the first build leaves fewer, by
    /// [`Tuning::trial_decay_milli`]. Each target counts in its own unit:
    /// arm64 emitted words, x86 IR instructions, m68k machine instructions.
    /// m68k: 5,000 (synth.c at -O1, 21 builds of a 17,000-instruction
    /// function: 311 s, 20 s capped); x86 and arm64 2,000 (a QB module -Os
    /// built 7 times, 59.6 G against 2.5 G for clang). `None`: the pin's,
    /// which builds once.
    pub trial_insts_max: Option<usize>,
    /// `trial_insts_max` for a build that wants size, where it differs: the
    /// speed builds' trials can pay for a big function what the size builds'
    /// do not (a QB module m68k: the -O1 trials shrink it by a third, the -Os
    /// ones by nothing). `None`: `trial_insts_max`.
    pub trial_insts_max_at_size: Option<usize>,
    /// How the trial builds fall past the cap ([`Tuning::trial_builds`]):
    /// `full * (cap / largest) ^ (decay / 1000)`. `None` (infinite): none past
    /// it, the cliff. arm64 170 (0.17), the exponent of one build's compile
    /// instructions in its largest function: fit on QB arm64 -Os at
    /// 53738e4df1, 71 modules, `instr ~ largest^0.17 * module^0.68`, R^2
    /// 0.972.
    pub trial_decay_milli: Option<u32>,
    /// At `-Os` a constant `rep stos` takes the unit with the fewest bytes
    /// (value setup, count, string op and the inline tail), where the pin's
    /// unit is the destination's alignment: a `rep stosb` is a 2-byte `mov
    /// al` and a 2-byte op, a `rep stosq` of 0xEE.. is a 10-byte
    /// `movabs`, a 3-byte op and a tail store. DEVIATE REP-STOS-UNIT (owner
    /// x86-m64, exit 2026-12-31 or when the pin's is no larger on QB m64 Os
    /// whole bytes; measured 2026-12-01 at 8839355d1e, the pin's minus ours:
    /// QB m64 Os whole +106 B): `X86SelectionDAGInfo::emitConstantSizeRepstos`
    /// takes the alignment's unit. Assumes ERMS/FSRM: `rep stosb` is no slower
    /// than `rep stosq` plus a tail (measured 24..4000 B, Zen 5); a target
    /// whose CPUs lack it must not set this. false: the pin's.
    pub rep_stos_priced_unit: bool,
    /// The narrowest unit (bytes) a constant `rep stos` of whole such units
    /// takes at any alignment, where the pin's is the alignment's: 2 at m16,
    /// where a misaligned word store counts as no penalty on 486/P5 (a 16 KB
    /// clear at byte alignment is 8192 `stosw` trips, not 16384 `stosb`).
    /// DEVIATE REP-STOS-UNIT-MIN (owner m16). 1: the pin's.
    pub rep_stos_unit_min: u64,
    /// A constant `memcpy` is `rep movsb` at `-Os` (any alignment, up to
    /// `rep_movs_at_size_max`), not the library call: the setup is a few
    /// bytes against the call's push and pop. DEVIATE REP-MOVS-OS (owner
    /// x86, exit 2027-03-10, row REP-MOVS-OS): the pin does this at `-Oz` only
    /// (`EmitTargetCodeForMemcpy`, `hasMinSize`).
    pub rep_movs_at_size: bool,
    /// The largest constant copy (bytes), of any alignment,
    /// `rep_movs_at_size` takes; a larger one is the pin's `memcpy` call
    /// (`emitConstantSizeRepmov`: `Size > MaxInlineSizeThreshold`, 128). The
    /// library copies by dwords, twice as fast as `rep movsw` of a 2-aligned
    /// block (scroll -Os, 4000 B: 682,269 against 533,965 clk). DEVIATE
    /// REP-MOVS-OS bounds itself to the pin's limit (owner x86, exit
    /// 2027-03-10), aligned or not: a longer `rep movs` fixed ESI/EDI/ECX at
    /// exec.c's entry and the interpreter pc spilled in every handler.
    pub rep_movs_at_size_max: u64,
    /// The largest constant copy (bytes) a `-O2`/`-O3` build does with `rep
    /// movs` of the pointer's width when the blocks are aligned, past the
    /// pin's 128-byte limit (`emitConstantSizeRepmov`), instead of the
    /// `memcpy` call. 0: the pin's. DEVIATE REP-MOVS-SPEED (owner x86-m64,
    /// exit 2026-12-31 or when the pin's instructions:u on scroll are within
    /// 1%; measured 2026-12-01 at 8839355d1e, native m64 bench, the pin's
    /// instructions:u over ours on scroll: O1 1.169, O2 1.370, O3 1.377): gcc's
    /// generic `memcpy`
    /// strategy is `rep movsq` up to 8192 bytes, which `perf` counts as one
    /// instruction against the library's ~190 for 4000 bytes (scroll O2).
    pub rep_movs_at_speed_max: u64,
    /// A signed divide by a power of two stays an `idiv` at `-Os` (and `-Oz`,
    /// or a `minsize` function, always). The pin expands at `-Os`
    /// (`isIntDivCheap`, [X86ISelLowering.cpp#L65389]: x86 answers yes at
    /// `minsize` only; clang `-Os` does not set `minsize`), so no target
    /// sets this. m32 did from #8672 to 2026-11-11: stft_fixed `-Os` 96.8M ->
    /// 188.9M clk (+95%) and jpeg_fixed +64% against main, for -127 B and -790
    /// B; `-Os` is strict per axis.
    ///
    /// [X86ISelLowering.cpp#L65389]:
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L65389
    pub sdiv_pow2_stays_at_size: bool,
    /// Functions with the same body become one at `-Os` (`MergeFunctions`,
    /// `llrm_transforms::mergefunc`): a local copy is dropped, an exported
    /// one is a `jmp` to the other. DEVIATE MERGEFUNC-OS (owner x86-m32, exit
    /// 2027-03-13; measured #8896 2026-11-11: m32 -Os 17 programs smaller, 0
    /// larger, -2826 B; re-measure by 2027-01-14): the pin's default pipeline
    /// does not run the pass (`-enable-merge-functions` is off), gcc folds
    /// them at `-Os` (`-fipa-icf`).
    pub merge_functions_at_size: bool,
    pub imul_at_size: bool,
    /// A 32-bit multiply by a constant stays an `imul` where the pin's
    /// `combineMul` makes two or more instructions of it. `x * {3,5,9}` stays
    /// one `lea`, and a product `{3,5,9} << {1,2,3}` summed into an `add`
    /// keeps the pin's chain, whose last step folds into the `add`. DEVIATE
    /// SD447 (owner x86-m64, exit 2027-03-13): an `imul` is one instruction.
    pub imul_over_chains: bool,
    /// At `-Os` a multiply by a constant in a block that runs more than once
    /// per run of the program (its frequency over its function's entry times
    /// how often the function's direct callers run it) is decomposed as the pin
    /// does at `-Os` (`Tti::mul_chains_hot_at_size`); the `imul` stays in the
    /// blocks that run once. No target sets it since 2026-12-01: m32's MUL-HOT
    /// is dropped, ablated 0 of 126 QB modules at four levels and 0 of 484
    /// vsgcc cells change (MUL-OS makes the chain everywhere).
    pub mul_chains_hot_at_size: bool,
    /// `UnrollingPreferences::Threshold` and `MaxPercentThresholdBoost` of the
    /// full-unroll pass; none: the pass's own, by optimization level.
    pub unroll_threshold: Option<u32>,
    pub unroll_max_percent_threshold_boost: Option<u32>,
    /// `Threshold` of the full unroll at `-O3` alone (the pin's is 300): a
    /// loop of 32 trips and a dozen operations is unrolled where the pin
    /// keeps it, as gcc and clang 20 do. No target sets it: x86_64's 400
    /// grew spill_store_order -O3's compile 15x (row X64-UNROLL-O3); none:
    /// the pass's own.
    pub unroll_threshold_at_o3: Option<u32>,
    /// The code-size cost of a scalar divide or remainder by a constant
    /// (`X86TTIImpl::getArithmeticInstrCost`: 5 or 6, and 2 more for size, in
    /// the pin). LLVM 20 priced it 4: a 32-trip loop with a `srem` by a
    /// constant (loop_interchange's `checksum`) was 259 units against the
    /// threshold 300 there and 386 in the pin, so clang 20 unrolls it and the
    /// pin does not. DEVIATE DIVCONST-SIZE (owner x86-m64, exit 2027-03-10, row
    /// DIVCONST-SIZE; the pin's is no larger on QB m64 Os whole bytes
    /// (2026-12-10: holds, ours wins 69 B net with recmany -88 B); measured
    /// 2026-12-01 at 8839355d1e, the pin's minus ours: QB m64 Os whole +4
    /// B, channel.c); none: the pin's.
    pub div_by_constant_size_cost: Option<u32>,
    /// The code-size cost of a scalar divide or remainder by a variable: the
    /// pin's X86 table says 2, LLVM 20 priced every divide 4. A loop whose
    /// divisors the unroll turns into constants (div8_os: four divides by the
    /// loop's `b`) is then 450 units in LLVM 20, which keeps it, and 302 in the
    /// pin, which unrolls it at the raised -O3 threshold into four
    /// multiply-high sequences per trip: 130,449 executed instructions against
    /// clang's 116,608. DEVIATE DIVVAR-SIZE (owner x87, exit 2027-01-31, or
    /// when the pin's cost is within 0.2% instructions on div_constants_long
    /// m64 -O2). Measured 2026-12-01, pin's cost vs this: m64 -O2
    /// div_constants_long +0.70% instructions and +2,769 B, short +0.18%,
    /// ulong -0.14%; -O3 u64_divide_wide_divisor -0.10% and +924 B; QB pscr
    /// +48 B at -O2/-O3. None: the pin's.
    pub div_by_variable_size_cost: Option<u32>,
    /// gcc's `-fsplit-paths` (on at `-O3`): the join block of a loop's latch
    /// diamond is copied into its arm (`splitpaths.rs`). DEVIATE SP-O3
    /// (owner x86-m64, exit 2027-03-10, row SP-O3, or when the pin's
    /// instructions:u on bintree are within 1%; measured 2026-12-01 at
    /// 8839355d1e, native m64 bench, the pin's instructions:u over ours: O3
    /// 1.044 (bintree 1.133)): a target takes it once measured; false: the
    /// pin's, none.
    pub split_paths_at_o3: bool,
    /// `funcspec-min-function-size` at -O3 (the pin's is 500 instructions: a
    /// smaller function is never specialized). DEVIATE FUNCSPEC-O3 (owner
    /// x86-m64, exit 2026-12-31, cost +1080 B O3 m64 stackdeep; row
    /// FUNCSPEC-O3): the small recursive functions of a speed program are the
    /// ones it pays for (m64 -O3 instructions:u rectwo 0.49, fib 0.92, frames
    /// 0.98; 250 cells geomean 0.9965, worst +0.12%). None: the pin's.
    pub funcspec_min_function_size_at_o3: Option<u32>,
    /// `UnrollingPreferences::PartialThreshold`: what a partly unrolled loop
    /// (the runtime unroll, the unroll-and-jam outer count) may total; none:
    /// the pass's own, 150.
    pub unroll_partial_threshold: Option<u32>,
    /// The `PartialThreshold` the unroll-and-jam (D1) counts the outer loop
    /// against; none: `unroll_partial_threshold`'s. The outer loop holds the
    /// inner one, which stays rolled, so a loop-buffer sized threshold
    /// refuses every nest.
    pub unroll_jam_partial_threshold: Option<u32>,
    /// `ConstantHoisting` runs after LSR, as the pin's `addIRPasses` does for
    /// every target (CH-STAGED: enabled target by target, each with its A/B).
    pub constant_hoisting: bool,
    /// DEVIATE ZIMM-M64 (owner x86-m64, exit 2026-12-31): a 64-bit constant of
    /// 32 leading zeros costs one instruction to materialize (`mov r32,
    /// imm32` zero-extends), not the pin's two (`getIntImmCost(int64_t)`
    /// takes `isInt<32>` only). false: the pin's.
    /// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86TargetTransformInfo.cpp#L6882>
    pub zext_imm_is_basic: bool,
    /// How many values the x87 register stack holds (8) where floats live
    /// there (a target without SSE2 floating point); none: floats are not
    /// held on a stack. The loop unroll caps its copies by it.
    pub x87_stack_slots: Option<u32>,
    /// A float product of a value by a constant, where the same value times
    /// the negated constant is made too, is made once: `a + v*(-C)` is
    /// `a - v*C`, exact in IEEE (DEVIATE X87-SHARE, x87 targets only).
    pub x87_share_negated_products: bool,
    /// At `-Os` a zero fill of eight bytes or more is `fldz` and one `fst
    /// qword` per double, not two `mov dword` zero stores: 4 bytes a double
    /// at a short displacement against 8 (DEVIATE X87-ZERO-FILL, x87 targets
    /// only; the pin's `getOptimalMemOpType` is `i32` without SSE).
    pub x87_zero_fill_at_size: bool,
    /// A stack slot a loop holds in a register is shared only by what is as
    /// wide (`slots::width_rule_allows`); false: the pin's `ColorSlot`,
    /// which shares any two slots whose ranges do not overlap.
    pub slots_loop_width_rule: bool,
    /// DEVIATE LSR-CONST (owner x86-m64, exit 2026-12-31): a constant in a
    /// formula's setup costs one, as in LLVM 20.1.8 (`getSetupCost`); the pin
    /// charges it by `getIntImmCost` (a free 0 costs nothing), which makes
    /// `{0,+,1}` beat `{-1,+,1}` where clang 20 keeps the post-incremented
    /// index.
    pub lsr_constant_setup_is_one: bool,
    /// Deviations CARRY-SI-M16 (exit 2026-12-31) and CARRY-SI-M64 (its own
    /// exit, at its site): the coalescer's slot indexes reach the allocator
    /// through the pre-RA scheduler with the entries its erased and moved
    /// instructions left empty (the pin's one `SlotIndexes`), so range
    /// sizes, and the dequeue and spill weights that divide by them, are
    /// the pin's. false: the function is numbered afresh after the
    /// scheduler, as the x86 numbers were tuned (A/B 2026-11-07: x86_32 O1
    /// 14 cells +704 B worse). m16, measured 2026-12-02 against true: -Os
    /// +152 B over 18 of 230 programs (worst known_loads_walks +38 B); bench
    /// -O1 +38 B, -O2 +35 B, -O3 +78 B over 20 to 22 of 110 cells, clocks
    /// geomean 0.13% worse (worst grep C +10.6% clk, +4 B). m64, true minus
    /// false, measured 2026-12-03 (QB 126 modules, 14 bench programs): O1 -23
    /// B, O2 -998 B (synth -944), O3 -863 B, Os +15 B; instructions:u +0.17%
    /// to +0.19% at O1-O3 (worst strings +0.9%).
    pub carry_slot_indexes: bool,
    /// DEVIATE RA-CLK (x86 m16; owner x86-m16, exit 2026-12-31): the spill
    /// weight of a value that is an address component (the base, index or
    /// selector of a memory operand) is this many thousandths of a reference
    /// alike; 1000: the pin's `getSpillWeight`, which weighs every reference
    /// alike. Spilled, such a value is reloaded into one of the few registers
    /// 16-bit addressing allows (bx, bp, si, di) before the access, where any
    /// other value is folded or moves through any register. Applies only where
    /// fewer registers address than hold a value. A/B 2026-11-09 vs 1000, 141
    /// bench cells at -O1/-O2/-Os, outputs identical: -Os +235 B, -O2 +80 B
    /// (12 worse, 5 better), -O1 as below (strict on both axes). Weights 3000,
    /// 4000 and 6000 give the same code on the 14-program sample.
    /// -O1 cells (bytes, clocks; 3000 -> 1000): w1000 better 8: sfm16_float
    /// 2248/176044 -> 2236/174044, sfm16_float_{add,div,f2i,i2f,mul,sub}
    /// 1893/16016 -> 1888/16016, 1905/44772 -> 1900/44772, 1920/17338 ->
    /// 1915/17338, 1868/11229 -> 1863/11229, 1898/19595 -> 1893/19595,
    /// 1898/17195 -> 1893/17195, stft_fixed 1074/48760 -> 1064/48760; worse 7:
    /// jpeg_fixed 2967/74028620 -> 2973/74062036, jpeg_single 2817/86293387
    /// -> 2823/86326803, matmul 293/23467 -> 299/23531, recchop 177/11429 ->
    /// 183/11556, sfm16_float_cmp 1993/44039 -> 1994/45240, shellsort
    /// 172/11672 -> 176/11993, stft_single 842/49421 -> 844/49421;
    /// trades 2: grep 497/49952 -> 523/49865, quicksort 252/319777 ->
    /// 261/303228. Closed Os row M16-OS-MATMUL-DIVISOR: matmul -Os 289 B/23807
    /// clk against 284/23679 at 1000 is this weight's price, not a defect.
    /// The heavier address component evicts v91 from ECX, adding 3 stack
    /// moves (+5 B at -Os, -6 B at -O1); dists cc 381b0a8398f2, llc
    /// 16601539e87f. Re-measured 2026-12-01 against 1000: -Os +728 B over 43
    /// of 230 programs; C and Nib bench -O2 +184 B, -O3 +201 B over 25 of 110
    /// cells, clocks geomean 0.09% better; worst cell stft_fixed C -O2, +2.5%
    /// clk, +10 B.
    pub address_reference_milliweight: u32,
    /// DEVIATE BACKTHREAD-REL (owner x86-m64, exit 2027-02-15):
    /// backward threading also reads the compares of one pair of values as
    /// relations (`a < b` taken: `a <= b` taken), and runs before the first
    /// SimplifyCFG that makes selects of the branches
    /// (`backwardthreading.rs`). The pin has neither; gcc's `threadfull1` and
    /// `vrp1` do both. false: the pin's pipeline.
    pub threads_by_relation: bool,
    /// DEVIATE BACKTHREAD-M32 (owner x86-m32, exit 2027-01-14): backward
    /// threading (`backwardthreading.rs`, no LLVM pass) runs. false at m32:
    /// of 121 programs it changes 13 at -O2/-O3 and moves none by more than
    /// 0.2% in clocks, while its copies of a peeled ladder cost x_ld_matmul
    /// -O3 +8.1% clocks and 1,615 B, queens -O3 +8.3% and 3,706 B (A/B
    /// 2026-11-18, detail at the m32 target); re-measure by 2027-01-07, owner
    /// x86-m32.
    pub backward_threading: bool,
    /// `sinkCommonInsts` in every `SimplifyCFG` of a function that is
    /// optimized for size, as the pin's `-sink-common-insts` (its default is
    /// the late slot only). Where a function is inlined many times, the
    /// copies' identical write-backs are one (gcc `-fcrossjumping`, on at
    /// size).
    pub sink_common_at_size: bool,
    /// DEVIATE LATE-MEMCPYOPT-SIZE (owner x86-m32, exit 2027-03-13): at
    /// size, `MemCpyOpt` and `DSE` run once more after the simplification
    /// pipeline (the pin: one `MemCpyOpt`, before the sink and phi folds
    /// shape a compound literal's `memset` and `memcpy`).
    /// Renewed 2026-12-15 on the targets' QB Os figures (arm64 -116 B, m64 -119
    /// B, no file worse); re-measure (on/off at m32, m64, arm64 Os) by
    /// 2027-02-15.
    pub late_memcpyopt_at_size: bool,
    /// What each phi a size-optimized sink creates costs, in instructions per
    /// arm (`sink_common_at_size`): the sink pays where the instructions it
    /// saves (`arms - 1` per column) outnumber the moves of its phis (one per
    /// arm each). 0: any sink (the pin).
    pub sink_common_phi_cost: usize,
    /// DEVIATE SPILL-FOLD (owner x86-m16, review 2027-01-14, exit 2027-03-13):
    /// the clocks a spilled value costs where its references fold into
    /// memory operands, which `tryRegionSplit` weighs against the split's
    /// copies. The pin splits any range with a compact region and never
    /// prices the spill, which charges a reload and a store per reference
    /// (`calcSpillCost`) even where `foldMemoryOperand` makes them memory
    /// operands. none: the pin's. Re-measured 2026-12-18 against none: not
    /// reached at -O1 or size (bytes strict); bench -O2 (C and BAS, 110
    /// cells) priced clocks geomean 0.24% better, 30 cells changed; best grep
    /// C -27.9%, worst lru C +8.7% (row SPILL-FOLD).
    pub spill_fold: Option<SpillFoldClocks>,
    /// DEVIATE SUBREG-SPILL (owner x87, exit 2027-03-13): a def of part of a
    /// spilled register folds into a store of that part. The pin's x86 never
    /// folds one ("Don't fold subreg spills", X86InstrInfo.cpp#L7969): a load
    /// of the whole slot after it cannot forward from the narrow store. The
    /// 486 clocks have no such stall: the fold saves a reload. false: the
    /// pin's.
    pub folds_subreg_spills: bool,
    /// DEVIATE SUBREG-SPILL in size-optimized functions only: the narrow store
    /// is shorter than a register and a whole store.
    pub folds_subreg_spills_at_size: bool,
    /// `-unswitch-threshold` of the non-trivial loop unswitch (-O3): the cost
    /// (loop size times copies) a candidate must stay under; none: 50.
    pub unswitch_threshold: Option<i64>,
    /// gcc's `empty_bb_or_one_feeding_into_p` (`tree-ssa-phiopt.cc`): a
    /// two-entry phi folds to a select only when each arm is empty or one
    /// statement that feeds the phi alone, so a nested diamond stays branches.
    /// The pin's `foldTwoEntryPHINode` speculates up to its cost bar.
    pub phiopt_one_feeding_statement: bool,
    /// `InlineParams::DefaultThreshold`, the inliner's bar for a caller not
    /// optimized for size; none: 225, or 250 at -O3.
    pub inline_threshold: Option<i64>,
    /// `DefaultThreshold` at -O1, -O2 and -O3 each; none: `inline_threshold`,
    /// then the level's own (225, 225, 250). The level a size caller or -Os
    /// runs at has no entry: its bar is `OptSizeThreshold`.
    pub inline_threshold_o1: Option<i64>,
    pub inline_threshold_o2: Option<i64>,
    pub inline_threshold_o3: Option<i64>,
    /// PINLESS PINLESS-X86-CSR-SCALE (owner x86-m64, review 2027-03-13):
    /// `TargetRegisterInfo::getCSRCostScale`, the percentage of the push and
    /// pop of a callee-saved register's first use that greedy charges before it
    /// splits a range instead (the pin's default 30). x86-64 at -O1..-O3: 70,
    /// so a call on a cold arm (cons_putc) no longer pushes three registers;
    /// the size path keeps 30.
    pub csr_cost_scale: u32,
    /// DEVIATE BFS-1 (owner x86-m16, exit 2026-12-31): the inliner's
    /// cold-call-site test reads the site's frequency from a flow in which
    /// edges into `unreachable`-ended failure blocks carry no mass, where the
    /// block has another successor. The pin reads the full flow, in which
    /// checks (`!prof` 2^-20 failure edges) in deep loop nests leak most of
    /// the mass and make the code after them cold (threshold 45, no bonuses).
    ///
    /// Measured 2026-11-26 on the m16 corpus (C, Nib, BASIC at -O1..-Os, 776
    /// cells): 8 differ. With the pin's rule jpeg_fixed and jpeg_single grow
    /// 5..199 B at every level (-Os +23 and +19 B) for -0.15%..+0.07% clocks,
    /// so the deviation stays.
    /// false: the pin's.
    pub cold_site_ignores_sinks: bool,
    /// DEVIATE LASTCALL-COLD (owner x87, exit 2026-12-31): a local
    /// function with one call keeps the `LastCallToStatic` bonus where the
    /// call site is cold. GCC's `-finline-functions-called-once` inlines it
    /// whatever the site's frequency (inlining it removes the body and the
    /// call: bytes). false: the pin's, which drops the bonus and uses the cold
    /// threshold.
    pub inline_last_call_in_cold_site: bool,
    /// Read-only data (a private constant, a jump table) that one procedure
    /// only loads from follows that procedure in its code segment and is read
    /// through `cs:`, as `TargetLoweringObjectFile::getSectionForConstant`
    /// puts it in the text section on a target whose data segment is scarce
    /// (real mode: DS is DGROUP, code segments are not). false: the pin's
    /// data section. Not when tuned for size: the `cs:` byte at every load
    /// site outweighs the table's data bytes.
    pub read_only_in_code: bool,
    /// `getMinimumJumpTableDensity`, in percent, at every level; none: the
    /// pin's 10 (40 when tuned for size).
    pub min_jump_table_density: Option<u64>,
    /// LP1-FP, no target sets it since 2026-11-30 (the pin is faster at -O3:
    /// x_jpeg_single -1.44% model clk, nbody_single -0.26%, x_nbody_f -0.02%,
    /// x_matmul_f equal): the float registers
    /// LICM may fill with hoisted float loads and GVN with float loads it
    /// carries around a loop (`Tti::licm_float_register_limit`); none: both
    /// do every one, as the pin.
    pub licm_float_register_limit: Option<u32>,
    /// DEVIATE JT-BYTES (owner x86-m32, exit 2027-03-13; measured #11105
    /// 2026-12-01: QB m32 Os whole -513 B, .text +591 (tables in .data);
    /// re-measure by 2027-01-14): tuned for size, a jump table is built
    /// only where its bytes (slots and dispatch) are no more than the
    /// compares of the clusters it replaces. A percentage of the
    /// compares (GCC's `jump-table-max-growth-ratio-for-size`,
    /// SWITCH-SIZE-RATIO) is dropped: on QB m32 -Os it measured +67 B `.text`
    /// and -1 B whole, against -513 B whole for this. Exit 2026-12-21: the
    /// pin's density rule is measured again, QB m32 -Os whole; it goes when
    /// that is no larger. false: the pin's density alone.
    pub jump_table_by_bytes: bool,
    /// Two compares joined by `and`/`or` stay two branches at every level, as
    /// the pin does at optsize; false: the pin's cost rule decides.
    pub split_merged_conditions: bool,
    /// DEVIATE SD103-M32 (owner x86-m32, exit 2027-03-13, re-measure by
    /// 2027-01-14, measured 2026-12-01 by ablation (the pin's value for
    /// this id, stamp d41ccca1c3), the pin's minus ours: sieve m32
    /// -O1/-O2/-O3 +20.7% clk (+5,095), +9 B; corpus m32 -O3 +172 B, m64
    /// -O2 +294, -O3 +384; goes when the pin's is no worse):
    /// clocks a merged `a && b` costs over two branches where the pin's
    /// latency rule does not see them: a `setcc` per compare, the logic op
    /// and a `test`, less the branch the merge saves.
    /// `getJumpConditionMergingParams`' base cost is lowered by it, except
    /// where the DAG folds the pair into one compare (`foldLogicOfSetCCs`).
    /// 0: the pin's budget.
    pub merged_condition_clocks: i64,
    /// Clocks of a multiply the CPU executes (`imul`); with
    /// `loop_carried_clocks` it prices reducing an outer loop's multiply to a
    /// counter (LSR-OUTER). 0 on every target that has this table: the pin.
    pub multiply_clocks: i64,
    /// Clocks a value held across an inner loop costs each outer trip: a store
    /// and a load.
    pub loop_carried_clocks: i64,
    /// LSR-OUTER: the compare a counter stepped by an element size
    /// takes over as the loop's exit test (`lftr`), saved each trip besides
    /// the scaled index. 0: the pin (no outer-loop reduction).
    pub counter_exit_compare_clocks: i64,
    /// DEVIATE EXT-LOAD-COST (owner llrm-target-x86-m16, exit 2026-12-31):
    /// the clocks a load that widens (`movzx`) costs over the plain load. CGP's
    /// `optimizeExt` moves an extension next to its load, as the pin does where
    /// the extending load is legal; above 0 an extension in another block
    /// stays there, the load narrow: the extension is made only where it is
    /// read, not on every path through the load's block (grep m16 -O2: the
    /// i486 `movzx` is 3 clocks against 1, and the hit test runs every
    /// trip). 0: the pin. Measured 2026-12-03, 0 against this, 608 m16 bench
    /// cells: clocks geomean +0.17% to +0.19% (-O1 to -Os), 19 cells slower,
    /// worst grep +12.8%.
    pub ext_load_extra_clocks: i64,
    /// The inliner's D11 bound holds a caller optimized for size on this target
    /// (the real-mode description's `inline_size_guard` is the same bound
    /// at m16): a callee that stays is copied only if it does not grow the
    /// code, summed over its sites. false: the pin's `OptSizeThreshold` 50
    /// alone decides, which allows the growth.
    pub inline_size_guard_at_size: bool,
    /// DEVIATE OS-OUTLINE-TRIAL (see `Tti::opt_size_inline_outline_trial`):
    /// an -Os module the size bound let inline a callee that goes with its
    /// calls is compiled again with those sites kept as calls, the smaller
    /// finished code kept. false: the bound's verdict stands.
    pub inline_outline_trial_at_size: bool,
    /// With `inline_outline_trial_at_size`: the most candidate callees a module
    /// has and is still tried (`Tti::opt_size_inline_outline_max_callees`).
    pub inline_outline_trial_max_callees: Option<usize>,
    /// DEVIATE OS-OUTLINE-HOT (see `Tti::opt_size_inline_outline_hot_sites`).
    pub inline_outline_trial_hot_sites: bool,
    /// With `inline_size_guard_at_size`, the bound also holds an -O1 caller.
    /// false: -O1 keeps the pin's threshold alone, where clang inlines a small
    /// callee that grows the code and clocks are the bar.
    pub inline_size_guard_at_o1: bool,
    /// With `inline_size_guard_at_size`, the bound holds a callee with one
    /// site too (otherwise only two or more: the pin's single-site inline
    /// stands). A callee that stays and is copied once only grows the code.
    pub inline_size_guard_single_site: bool,
    /// With `inline_size_guard_at_size`, the bound stands down for an
    /// `inlinehint` callee (C's `inline`) the pin's raised threshold (325)
    /// passes: its cost under that is the verdict.
    pub inline_size_guard_yields_to_inlinehint: bool,
    /// DEVIATE MEMSET-GAP (owner x86-m64, exit 2026-12-31): at
    /// size, `MemCpyOpt` joins two memsets of one byte whose gap later stores
    /// of another value overwrite whole, into one memset placed before the
    /// first of them. SROA splits a zeroed aggregate's memset where a field is
    /// then set, and each piece is a `rep stos` of its own (QB `forloop`: two
    /// of 73 and 23 bytes; gcc clears the 104 once and stores the fields).
    /// Measured 2026-12-01 over the 126 QuickrBasic modules at -Os: m32 -149 B,
    /// m64 -302 B.
    /// false: the pin's ranges, which end at a store of another value.
    pub memset_gap_merge_at_size: bool,
    /// An -Os caller's SZ2 trial also inlines the sites its splice brings,
    /// priced by the ordinary rules, before it measures: `foo` into `main`
    /// and then `bar` into that copy meet the constants together, as the
    /// pin's callee-first order gives. One round.
    pub inline_chain_trial: bool,
    /// DEVIATE LFTR-SIZE (owner x86-m64, exit 2027-03-10, row LFTR-SIZE, or
    /// when the pin's is no larger on QB m64 Os whole bytes; measured
    /// 2026-12-01 at 8839355d1e, the pin's minus ours: QB m64 Os whole +142
    /// B): the operations `IndVarSimplify`'s test replacement may spend on
    /// a loop's exit limit in a function built for size
    /// (`Tti::lftr_expansion_budget`; the pin's `SCEVCheapExpansionBudget`
    /// is 4). gcc keeps `i < n` where the zero-test form needs `smax(n, 1)`
    /// (fib `k`: cmp, mov, cmovl = 8 B before the loop).
    pub lftr_size_budget: u32,
    /// DEVIATE LSR-SIZE-M32 (owner x86-m32, exit 2027-03-13; measured ablation
    /// 2026-12-01, stamp 4d95b42c51: dropping it: QB m32 Os whole +107 B (29
    /// modules larger, 10 smaller); re-measure by 2027-01-14): see
    /// `Tti::lsr_size_model` (`LsrSizeModel::X86`).
    /// Measured 2026-12-01 by ablation (the pin's value for this id, stamp
    /// 4d95b42c51), the pin's minus ours: QB m32 Os whole +107 B (39 modules:
    /// 29 larger, 10 smaller); vsgcc Os +60 B in 21 cells, clocks +0.11%. Exit
    /// 2026-12-21: re-measured; it goes when the pin's is no worse.
    pub lsr_size_order: bool,
    /// Price vectors of float lanes (memory, `fadd`..`fneg`, the casts to and
    /// from integer lanes) with the pin's x86-64 rows
    /// (`tti_vector_oracle.txt`), so the loop vectorizer forms them. A
    /// capability, not a deviation: only the x86-64 profile has vector
    /// values, and its target sets this. Off: such a loop stays scalar.
    pub vector_float_costs: bool,
    /// The loop vectorizer widens the groups of strided accesses, priced by
    /// `getInterleavedMemoryOpCost`. A capability, not a deviation: only the
    /// x86-64 profile has vector values (`vector_values`), and its target sets
    /// this; the other targets do not read it.
    pub interleave_groups: bool,
    /// DEVIATE LSR-DROP-AT-SIZE (owner x86-m64): see
    /// `Tti::lsr_drops_worse_solution_at_size`.
    pub lsr_drop_worse_at_size: bool,
    /// `visitADD`'s `(add a, b)` -> `(or disjoint a, b)` for operands that
    /// share no bits, which runs before the target's `combineAdd` (so
    /// `pushAddIntoCmovOfConsts` meets only the adds that stay adds). Off:
    /// x86's rows until judged per target (DEVIATE ADD-TO-OR-DISJOINT-OFF,
    /// owner anyisa, exit 2027-01-14).
    pub add_to_or_disjoint: bool,
    /// `visitSUB`'s algebraic folds (`a - (b - c)` is `a + (c - b)`, the
    /// cancelling pairs, the constants that meet). The pin folds on every
    /// target. DEVIATE SUB-ALGEBRA (owner x86-m64, exit 2027-03-13): off for
    /// x86 m16/m32 and 6502 (m16: +14% instrs on one program; 6502: Os +86 B;
    /// m32: +3,000 instrs:u on one divide program against our default, at or
    /// below the pin); m68k: turning them on costs bytes, 68000 +2 B at Os/O1,
    /// 68020 +2..+8 B (QB 126), clocks unchanged.
    pub sub_algebra_folds: bool,
    /// `LoopVectorize` widens an `optsize` loop whose trip count VF divides
    /// (`isScalarEpilogueAllowed`). false: DEVIATE LV-OS (owner
    /// x86-m64, exit 2027-03-12), the loop stays scalar: the pin's rule is
    /// +1,337 B on QB m64 -Os and +6,332 B on the C corpus (2026-12-12).
    pub vectorize_at_size: bool,
    /// The backend selects a vector `icmp`, `fcmp` and `select`
    /// (`Tti::selects_vector_compares`): the loop vectorizer widens the
    /// compares of a loop. false where the selector lacks them.
    pub vector_compares: bool,
    /// `shouldMaximizeVectorBandwidth(RGK_FixedWidthVector)`: `LoopVectorize`
    /// sizes the widest VF by the smallest type of the loop. false: the pin's
    /// x86 (the widest type, so a byte sum into an `i64` stays at VF 2).
    /// DEVIATE LV-BW (owner x86-m64, exit 2027-03-31, row LV-BW): ON beats the
    /// pin, which is OFF on x86 (`LoopVectorizationPlanner.cpp` L171, pin
    /// d1106deb71cc). Not a pin analogue. Instructions:u, one binary,
    /// 225 corpus and bench cells, off against on at a19f0b2ee6: on is
    /// ahead on 8 at -O2 (early_exit_widths 1.82x, dot 3.13x, scroll 1.20x,
    /// matmul 1.25x, loop_epilogue_sum 1.05x, rep_count 1.04x, recchop
    /// 1.03x, licm_duplicate_phi_input 1.01x) and behind on quicksort (-0.5%:
    /// the pin's own choice under the option, +0.4% forced on the pin). QB m64
    /// bytes on +64 B at -O2 and -O3, equal at -Os; compile time on +4 to 7%
    /// (llrm-cc -O2, 110 QB units). Revisit with the pin's own VF selection if
    /// the compile cost grows. Stamp: pin d1106deb71cc, gcc-15, 2026-12-10.
    pub maximize_vector_bandwidth: bool,
    /// `Tti::shift_loop_counts`: the shift-loop count idioms form
    /// (`ctlz`/`cttz` are one instruction). Wasm and x86-64 say true
    /// (LI-18).
    pub shift_loop_counts: bool,
    /// DEVIATE LSR-DERIVED: with `lsr_size_order`, a recurrence the loop as
    /// written derives from its counter in one instruction a trip (`i <<
    /// 4`) pays no setup bytes. Only a target whose byte model was checked
    /// sets it: m16 grew 28 corpus modules and `huge` +27% B without (#9587).
    pub lsr_derived_setup_free: bool,
    /// With `lsr_size_order`: price the code in x86-64's encodings (REX.W,
    /// `llrm_x86::encoding`) and the exit test's compare.
    pub lsr_size_x86_64: bool,
    /// DEVIATE X64-PIE-SCALE (owner llrm-target-x86-m64-b, exit 2027-03-10, row
    /// X64-PIE-SCALE): at x86-64 position independent, a symbol takes a
    /// scaled index (`[sym + i*4]`, the symbol formed by a `lea` the loop
    /// shares). The pin's `isLegalAddressingMode` refuses a scale above 1
    /// beside a symbol, so every array of a stride past 1 gets its own
    /// counter; gcc keeps one.
    pub pie_scaled_symbol: bool,
    /// `Tti::lsr_users_in_use_list_order`: LLVM's order.
    pub lsr_users_in_use_list_order: bool,
    /// DEVIATE LSR-PHI (owner x86-m32, exit 2027-03-13, re-measure by
    /// 2027-01-14, measured 2026-12-01 by ablation (the pin's value for
    /// this id, stamp d41ccca1c3), the pin's minus ours: x_cordic m32 -O3
    /// +1.9% clk (+500), +12 B; corpus m32 -O1 +38 B, -O2 +81, -Os -15;
    /// goes when the pin's is no worse): see `Tti::lsr_phi_operand_uses`.
    pub lsr_phi_operand_uses: bool,
    /// DEVIATE LU14 (on a flat target; owner x86-m16, exit 2027-03-13,
    /// re-measure by 2027-01-14; m32 dropped it 2026-11-30: with the pin's
    /// order QB m32 is -103 B at -O2 and -53 B at -Os, clocks equal on 14
    /// programs): LSR's search also takes the uses in the opposite order
    /// and keeps that solution where it saves an instruction. Real mode
    /// always does (`Tti::lsr_solves_both_use_orders`). The pin's
    /// `SolveRecurse` rates a use against the registers the uses before it
    /// chose, so which use comes first hides cheaper combinations; with the
    /// use-list order of IU1 the first is edit history (x_dct -Os: `sum +=
    /// blk[i][i]` kept a pointer and a counter, 3 instructions, where the
    /// count to zero over the other order is 2).
    pub lsr_both_use_orders: bool,
    /// DEVIATE IU1-PHI (owner x86-m64): see `Tti::lsr_phi_users_first`.
    pub lsr_phi_users_first: bool,
    /// UP1 for the floats of an x87 target: the register file a promoted
    /// float array's elements must fit is the x87 stack (`x87_stack_slots`,
    /// 8), which holds nothing across the nest's inner loops. Ints keep the
    /// rule above. false: floats are free (DEVIATE UP1-X87, owner x87, exit
    /// 2027-01-31: see the unroll price).
    pub unroll_promotion_fits_x87_stack: bool,
    /// A size build rotates a loop only when the header's exit test folds in
    /// the preheader (RS1): an unfolded copy is a compare and a branch, more
    /// than the loop-closing jump it removes. false: the pass's header limit
    /// alone.
    pub rotation_guard_must_fold_at_size: bool,
    /// DEVIATE ROTATION-TRIAL: see `Tti::rotation_trial_at_size`.
    pub rotation_trial_at_size: bool,
    /// DEVIATE ROTATION-HOT: see `Tti::rotation_hot_at_size`.
    pub rotation_hot_at_size: bool,
    /// DEVIATE GVN-PRE-OPTSIZE: see `Tti::load_pre_off_at_size`.
    pub load_pre_off_at_size: bool,
    /// DEVIATE PACK-PUSH: see `Tti::packs_words_by_push_at_size`.
    pub packs_words_by_push_at_size: bool,
    /// A size build rotates a loop only when the copied header is no bigger
    /// than the branches the rotation removes (the loop-closing jump and
    /// the exit test), in `CodeSize` (arm64's w15 rule). false: the header
    /// limit alone.
    pub rotation_header_priced_at_size: bool,
    /// Header instructions a size build's loop rotation may copy
    /// (`RotationMaxHeaderSize`), where the machine states none itself
    /// ([`Machine::size_rotation_header_limit`] wins). None: the pin's 16.
    pub size_rotation_header_limit: Option<u32>,
    /// A constant offset of an address is a displacement the access folds;
    /// SimplifyCFG's sinking of two such accesses behind a phi of the offsets
    /// is refused (it costs the displacement). false: the pin's.
    pub keep_constant_displacements: bool,
    /// DEVIATE LU30: a static alloca is the frame register and a
    /// displacement, not a register: LSR leaves it out of a formula's
    /// registers where an address takes `[frame + index + displacement]`
    /// (x86-m16: `[bp+si+disp]`). false: the pin's.
    pub frame_slot_is_free_base: bool,
    /// DEVIATE LU31, see `Tti::lsr_address_fewest_registers`.
    pub lsr_address_fewest_registers: bool,
    /// DEVIATE SINK-CONST-PHI: a constant operand of an arithmetic instruction
    /// is not made a phi by sinking (the pin: cheap), except at size.
    pub keep_constant_arith_operands: bool,
    /// DEVIATE REC-2: (depth, callee `gcc_insns`) of the recursion copied at
    /// speed, gcc's `max-inline-recursive-depth` and
    /// `max-inline-insns-recursive` (`Tti::recursive_inlining`); none: the
    /// pin's inliner.
    pub recursive_inlining: Option<(u32, i64)>,
    /// gcc's `max-inline-insns-auto` at -O2 and -O3 (15, 30 of its size
    /// units) as the most `gcc_insns` a recursive callee may have for
    /// `recursive_inlining` to run on it, calibrated per target; none: no
    /// such bar.
    pub recursive_edge_growth: Option<(i64, i64)>,
    /// DEVIATE REC-2: what the copies of a recursive function in itself may add
    /// at (-O2, -O3), in `gcc_insns` (gcc's `max-inline-insns-recursive`, 450);
    /// none: `inline::MAX_INLINE_INSNS_RECURSIVE`.
    pub recursive_inlining_growth: Option<(i64, i64)>,
    /// DEVIATE REC-7: the copies' depth at (-O2, -O3), where the target wants
    /// a depth apart from `recursive_inlining`'s; none: that one's.
    pub recursive_inlining_depth: Option<(u32, u32)>,
    /// What a byte of a recursion's copies is worth in thousandths of a clock
    /// (`Tti::recursion_milliclocks_per_byte`); none: 0, gcc's depth.
    pub recursion_milliclocks_per_byte: Option<i64>,
    /// DEVIATE REC-2: at (-O2, -O3) a tree recursion's tail calls are
    /// eliminated before it is copied into itself (gcc:
    /// `pass_tail_recursion` runs early, `passes.def` before
    /// `pass_ipa_inline`), not after (D10).
    pub recursive_tre_first: (bool, bool),
    /// DEVIATE IPACP-O3 (no target states it since 2026-11-26): ipa-cp clones
    /// at -O3, as gcc's `-fipa-cp-clone` is on there; the pin makes none
    /// (`Tti::ipa_cp_clones_at_speed`). At -O2 neither gcc nor the pin clones
    /// (`Tti::ipa_cp_clones_at_o2`; IPACP-O2 ended 2026-11-18).
    pub ipa_cp_clones_at_speed: bool,
    /// DEVIATE IPACP-DEPTH: the most clones ipa-cp makes of one function.
    pub ipa_cp_max_clones: usize,
    /// DEVIATE LSR-SPILL-PRICE (owner x86-m32, exit 2026-12-31, measured
    /// 2026-12-03: without it QB m32 is +1,936, +288, +64 B at -O1..-O3): a
    /// loop whose other values need this many registers more than the
    /// target has keeps its pressure in the cost, so an induction variable
    /// held in memory is priced as the spill it is. The pin's LSR searches
    /// again with the pressure cut (LU3b); gcc's ivopts charges
    /// `estimate_reg_pressure_cost`. none: the pin's.
    pub lsr_spill_pressure_margin: Option<u32>,
    /// DEVIATE PL6: the first iteration of an innermost loop is peeled where
    /// its entry constants fold enough of the body to pay the copy at the
    /// speed rate (`Tti::peels_folded_entry`). false: the pin's
    /// `computePeelCount`.
    pub peel_folded_entry: bool,
    /// DEVIATE UP1: a full unroll the pin's threshold allows is made only
    /// where the clocks it saves repay the bytes it adds at this rate in
    /// thousandths of a clock a byte (`Tti::unroll_milliclocks_per_byte`) at
    /// -O2/-O3. 0: the pin's threshold alone.
    pub unroll_milliclocks_per_byte: i64,
    /// DEVIATE UP1-NEST
    /// (`Tti::unroll_prices_nest_loops_without_outer_counter`).
    pub unroll_prices_nest: bool,
    /// DEVIATE PHICONST-2 (`Tti::folds_phi_constant_chains`).
    pub phi_constant_chains: bool,
    /// DEVIATE CS2: where there is no conditional move, a select's arm only
    /// it reads is made on its own path (`Tti::sinks_select_arms`). false: the
    /// pin's, both operands before the branch.
    pub sink_select_arms: bool,
    /// DEVIATE CS2 (`Tti::sinks_select_arms_needs_other_operand`): with
    /// `sink_select_arms`, only an arm that reads the select's other operand is
    /// sunk.
    pub sink_select_arms_needs_other_operand: bool,
    /// DEVIATE SELBR-SPEED (`Tti::sinks_select_arms_at_speed`): at speed, where
    /// there is a conditional move, a select's arm on its other operand is made
    /// on its own path. false: the pin's, a `cmov` after both operands.
    pub sink_select_arms_at_speed: bool,
    /// DEVIATE SELOPT-SIZE (`Tti::select_branch_smaller_at_size`): at -Os,
    /// where there is a conditional move, a select's arm only it reads is made
    /// on its own path. false: the pin's, a `cmov` after both operands.
    pub select_branch_smaller_at_size: bool,
    /// DEVIATE SELOPT-C (`selectoptimize::SelectOptimizePass`): SelectOptimize
    /// runs at -O2/-O3 with constant-arm selects included. false: the
    /// pin's, which runs it nowhere.
    pub branch_constant_arm_selects: bool,
    /// DEVIATE SELECT-OPT-I486 (`Tti::select_optimize_penalty`): the clocks a
    /// taken branch costs over a fallen-through one. `Some`: where there is
    /// no conditional move, `SelectOptimize` runs at -O2/-O3, pricing
    /// a mispredicted branch at it. `None`: the pin's `llc`, which leaves the
    /// pass off.
    pub select_optimize_penalty: Option<u64>,
    /// DEVIATE IND-PREFIX (`Tti::narrow_counter_is_taxed`): 16-bit counters
    /// are widened like illegal ones, for the operand-size prefix.
    pub prefixed_16_bit_counters: bool,
    /// DEVIATE MEM-OS (owner anyisa, exit 2026-12-31), the neighbour of SD541:
    /// tuned for size, a constant `memcpy`/`memmove` whose load and store
    /// pieces take more bytes than the call of the library routine (`mov
    /// edx, n` and the call) is the call, at the target's `CopyPrice`. The pin
    /// counts pieces (`MaxStoresPerMemcpyOptSize`). gcc -Os calls from 32 B
    /// (mv64 10 B against the pin's 31). None: the pin's pieces.
    pub size_copy_price: Option<CopyPrice>,
    /// DEVIATE REC5-1 (owner x86, exit 2026-12-31): IPSCCP widens a range that
    /// keeps growing to its half-line, keeping the sign, not to overdefined
    /// (the pin). recpow -O2: `i % 97` of a loop counter was a signed divide
    /// all the way into the callee.
    pub ipsccp_widen_keeps_sign: bool,
    /// REC5-1 also at -Os. m32 leaves it off (bytes-strict): the unsigned
    /// remainder is `xor edx, edx; div`, a byte over `cdq; idiv` (recgcd,
    /// frames, recmany, switch: 2..5 B).
    pub ipsccp_widen_keeps_sign_at_size: bool,
}

/// Encoded bytes of a constant fill, stores against `rep stos`. Each pair or
/// triple is [frame object, global]: a short displacement against an absolute
/// address.
/// The bytes a constant copy tuned for size is priced in
/// (`Tuning::size_copy_price`): the library call (`mov edx, n` and the call)
/// against the load and store pieces, a wide one (16 or 8 bytes) or a narrower
/// one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CopyPrice {
    pub call: u64,
    pub wide_piece: u64,
    pub narrow_piece: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeFill {
    /// A dword, word and byte store of an immediate.
    pub store: [[u64; 3]; 2],
    /// The value in `eax` for zero, all ones and any other byte.
    pub value: [u64; 3],
    /// `lea`/`mov edi`, `mov ecx` and the `rep stos`.
    pub setup: [u64; 2],
    /// One `fst qword` of the x87 zero fill.
    pub fst: [u64; 2],
}

impl Tuning {
    /// The most stores a constant fill is expanded to; one of more is the
    /// target's fill.
    ///
    /// DEVIATE SD223: at the speed rate the stores are priced against the fill,
    /// so the pin's count (`MaxStoresPerMemset`) is the limit, not the target's
    /// fitted one: a 32-byte clear is eight stores where the fill loses (parity
    /// -O2: `rep stosd` 46 clk over the stores). Owner llrm-target-x86-m16.
    #[must_use]
    pub fn memset_store_limit(
        &self,
        at_size: bool,
    ) -> usize {
        if at_size {
            self.max_stores_per_memset_opt_size
        } else if self.speed_milliclocks_per_byte > 0 {
            self.max_stores_per_memset.max(Self::PIN.max_stores_per_memset)
        } else {
            self.max_stores_per_memset
        }
    }

    /// How many of `full` trial builds a module or function whose largest
    /// function has `largest` instructions makes: all up to the cap
    /// (`trial_insts_max_at_size` for a size build, where set), past it
    /// `full * (cap / largest) ^ trial_decay_milli/1000` rounded up, none where
    /// the decay is infinite. The trials kept are the first in the caller's
    /// order.
    #[must_use]
    pub fn trial_builds(
        &self,
        at_size: bool,
        largest: usize,
        full: usize,
    ) -> usize {
        let cap = if at_size { self.trial_insts_max_at_size.or(self.trial_insts_max) } else { self.trial_insts_max };
        match cap {
            Some(cap) if largest > cap => self.trial_decay_milli.map_or(0, |milli| {
                (full as f64 * (cap as f64 / largest as f64).powf(f64::from(milli) / 1000.0)).ceil() as usize
            }),
            _ => full,
        }
    }

    /// X86ISelLowering.cpp: 16/8, 8/4, 8/4 stores; no clock price for a byte.
    pub const PIN: Tuning = Tuning {
        size_fill: None,
        max_stores_per_memset: 16,
        max_stores_per_memset_opt_size: 8,
        max_stores_per_memcpy: 8,
        max_stores_per_memcpy_opt_size: 4,
        max_stores_per_memmove: 8,
        max_stores_per_memmove_opt_size: 4,
        size_milliclocks_per_byte: 0,
        speed_milliclocks_per_byte: 0,
        price_fills: false,
        multiply_chains_at_speed: false,
        fills_pattern_at_speed: false,
        libc_memcpy: false,
        pops_arguments_at_size: true,
        call_frames_in_bytes: false,
        extension_by_count: false,
        pops_arguments_cold_only_at_size: false,
        pushes_pad_at_size: false,
        keeps_sahf_where_bytes_are_held: false,
        divide_by_bytes: false,
        narrow_divide_live_limit: 0,
        narrow_divide_live_max_bits: 31,
        narrow_divide_live_at_size: true,
        sink_spares_ranges: false,
        promote_va_list: false,
        branch_compare_trees_at_size: false,
        ctpop_libcall_at_size: false,
        unroll_never_grows_at_o1: false,
        unroll_early_exits_never_grow_at_o1: false,
        unroll_trial_at_o1: None,
        unroll_trial_nests_only: false,
        unroll_trial_at_size: None,
        ipra_binds_local: false,
        ipra_trial_at_size: false,
        inline_dying_credit_at_os: true,
        inline_trial_keeps_shrinking_copy: false,
        inline_trial_groups_sites: false,
        inline_trial_skips_rejected: false,
        frame_slot_add_with_saved: false,
        inline_trial_cold_margin: 0,
        inline_trials_at_o1: false,
        rotate_exiting_latch_when_guard_folds: false,
        jump_threading_latch_trial_at_size: false,
        switch_lookup_trial_at_size: false,
        lsr_off_trial_at_size: false,
        inline_loop_site_credit: None,
        inline_constarg_credit_percent: 0,
        csr_trial_at_size: false,
        inline_trial_credit_gate: false,
        loop_idiom_copy_trial_at_size: false,
        unroll_object_bound: None,
        inline_size_bytes: false,
        inline_o1_unit_bytes_milli: 1000,
        speed_inline_milliclocks_per_byte: 0,
        sdiv_by_magnitude: false,
        speed_inline_rate_at_o1: false,
        speed_inline_rate_cuts_under_bar: true,
        callee_saved: None,
        call_sequence_fixed_clocks: 0,
        call_sequence_argument_clocks: 0,
        call_sequence_pop_clocks: 0,
        inline_o1_weighs_entry: false,
        second_ipsccp: false,
        stores_merge_in_backend: false,
        lftr_any_stride: false,
        imul_at_size: false,
        imul_over_chains: false,
        mul_chains_hot_at_size: false,
        rep_stos_at_size: false,
        rep_stos_at_size_max: 128,
        trial_insts_max: None,
        trial_insts_max_at_size: None,
        trial_decay_milli: None,
        rep_stos_priced_unit: false,
        rep_stos_unit_min: 1,
        rep_movs_at_size: false,
        rep_movs_at_size_max: 128,
        rep_movs_at_speed_max: 0,
        sdiv_pow2_stays_at_size: false,
        merge_functions_at_size: false,
        unroll_threshold: None,
        unroll_max_percent_threshold_boost: None,
        unroll_threshold_at_o3: None,
        div_by_constant_size_cost: None,
        div_by_variable_size_cost: None,
        split_paths_at_o3: false,
        funcspec_min_function_size_at_o3: None,
        unroll_partial_threshold: None,
        unroll_jam_partial_threshold: None,
        constant_hoisting: false,
        zext_imm_is_basic: false,
        x87_stack_slots: None,
        x87_share_negated_products: false,
        x87_zero_fill_at_size: false,
        slots_loop_width_rule: false,
        carry_slot_indexes: true,
        lsr_constant_setup_is_one: false,
        address_reference_milliweight: 1000,
        threads_by_relation: false,
        backward_threading: true,
        sink_common_at_size: false,
        late_memcpyopt_at_size: false,
        sink_common_phi_cost: 0,
        spill_fold: None,
        folds_subreg_spills: false,
        folds_subreg_spills_at_size: false,
        unswitch_threshold: None,
        phiopt_one_feeding_statement: false,
        inline_threshold: None,
        inline_threshold_o1: None,
        csr_cost_scale: 30,
        inline_threshold_o2: None,
        inline_threshold_o3: None,
        cold_site_ignores_sinks: false,
        inline_last_call_in_cold_site: false,
        read_only_in_code: false,
        min_jump_table_density: None,
        licm_float_register_limit: None,
        jump_table_by_bytes: false,
        split_merged_conditions: false,
        merged_condition_clocks: 0,
        multiply_clocks: 0,
        loop_carried_clocks: 0,
        counter_exit_compare_clocks: 0,
        ext_load_extra_clocks: 0,
        inline_size_guard_at_size: false,
        inline_outline_trial_at_size: false,
        inline_outline_trial_max_callees: None,
        inline_outline_trial_hot_sites: false,
        inline_size_guard_at_o1: false,
        inline_size_guard_single_site: false,
        inline_size_guard_yields_to_inlinehint: false,
        memset_gap_merge_at_size: false,
        inline_chain_trial: false,
        lftr_size_budget: 4,
        lsr_size_order: false,
        vector_float_costs: false,
        interleave_groups: false,
        lsr_drop_worse_at_size: false,
        add_to_or_disjoint: false,
        sub_algebra_folds: false,
        vectorize_at_size: true,
        vector_compares: false,
        maximize_vector_bandwidth: false,
        shift_loop_counts: false,
        lsr_derived_setup_free: false,
        lsr_size_x86_64: false,
        pie_scaled_symbol: false,
        lsr_users_in_use_list_order: false,
        lsr_phi_operand_uses: false,
        lsr_both_use_orders: false,
        lsr_phi_users_first: false,
        unroll_promotion_fits_x87_stack: false,
        rotation_guard_must_fold_at_size: false,
        rotation_trial_at_size: false,
        rotation_hot_at_size: false,
        load_pre_off_at_size: false,
        packs_words_by_push_at_size: false,
        rotation_header_priced_at_size: false,
        size_rotation_header_limit: None,
        keep_constant_displacements: false,
        frame_slot_is_free_base: false,
        lsr_address_fewest_registers: false,
        keep_constant_arith_operands: false,
        recursive_inlining: None,
        recursive_edge_growth: None,
        recursive_inlining_growth: None,
        recursive_inlining_depth: None,
        recursion_milliclocks_per_byte: None,
        recursive_tre_first: (false, false),
        ipa_cp_clones_at_speed: false,
        ipa_cp_max_clones: 4,
        lsr_spill_pressure_margin: None,
        peel_folded_entry: false,
        unroll_milliclocks_per_byte: 0,
        unroll_prices_nest: false,
        phi_constant_chains: false,
        sink_select_arms: false,
        sink_select_arms_needs_other_operand: false,
        sink_select_arms_at_speed: false,
        select_branch_smaller_at_size: false,
        branch_constant_arm_selects: false,
        select_optimize_penalty: None,
        prefixed_16_bit_counters: false,
        size_copy_price: None,
        ipsccp_widen_keeps_sign: false,
        ipsccp_widen_keeps_sign_at_size: false,
    };
}

/// What a target says of `GlobalMerge`
/// ([GlobalMerge.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/CodeGen/GlobalMerge.cpp));
/// a target that merges nothing answers none.
#[derive(Clone, Copy, Debug)]
pub struct GlobalMerge {
    /// The reach of a base register's immediate: `MaxOffset`.
    pub max_offset: u64,
    /// `OnlyOptimizeForSize`: only uses in `minsize` functions count.
    pub size_only: bool,
    /// DEVIATE ARM64-GM-OPTSIZE arm64 2026-12-31 (closes when ours is at or
    /// under the pin at Os bytes and O3 instrs: class row CLASS-LOOP): with
    /// `size_only`, uses in `optsize` functions count too, not
    /// only `minsize` ones (the pin's `-Os` merges nothing; gcc's section
    /// anchors do: stft_fixed -Os 15 `adrp` against gcc's 5). False: the
    /// pin.
    pub optsize_counts: bool,
    /// DEVIATE ARM64-GM-INDEXED arm64 2027-01-14 (closes when the skip is
    /// weighed by loop frequency and huffman_decode O3 is within the pin's
    /// instructions; cost +10 Ir O3 arm64): a global stays unmerged when a
    /// loop indexes it by a value that is neither invariant nor an affine
    /// recurrence: `base + offset + index` has no addressing mode, so each
    /// access pays an `add` that an unmerged global's register-offset form
    /// does not (`grep` -O3: 20 instructions per iteration against 19 at
    /// -O2; gcc keeps them apart). Recorded measure: huffman_decode O3
    /// instructions, +10 Ir; re-measure by 2027-01-07, owner arm64. False: the
    /// pin.
    pub keep_data_indexed: bool,
    /// The object format is Mach-O: the merged struct is `internal`, not
    /// `private`.
    pub mach_o: bool,
    /// `MergeExternalByDefault` (GlobalMerge.cpp: `!MachO` on arm64): defined
    /// external globals merge too, each name an alias at its member's offset
    /// (`Alias::offset`). The writer must emit aliases: false where it cannot
    /// (assembly text), as the target's own flag.
    pub external: bool,
}

/// Declares [`Machine`] and [`Wraps`] from one list of methods, so that a
/// machine wrapping another cannot leave one out: a method added here is
/// forwarded by every wrapper. A wrapper that did not answered the default for
/// every BASIC and Nib compile, whatever the target said (19 of 43 methods).
macro_rules! machine {
    (
        $(#[$of:meta])*
        trait $machine:ident wrapped by $wraps:ident;
        required {
            $($(#[$one:meta])* fn $name:ident(&$this:ident $(, $argument:ident: $type:ty)* $(,)?) $(-> $answer:ty)?;)*
        }
        provided {
            $($(#[$more:meta])* fn $other:ident(&$self_:ident $(, $parameter:ident: $kind:ty)* $(,)?) $(-> $result:ty)? $default:block)*
        }
    ) => {
        $(#[$of])*
        pub trait $machine {
            $($(#[$one])* fn $name(&$this $(, $argument: $type)*) $(-> $answer)?;)*
            $($(#[$more])* fn $other(&$self_ $(, $parameter: $kind)*) $(-> $result)? $default)*
        }

        /// A machine that answers as the one it wraps, but where it says
        /// otherwise. What the wrapped machine derives from its own answers
        /// does not see an override.
        pub trait $wraps {
            fn wrapped(&self) -> &dyn $machine;
            $(fn $name(&self $(, $argument: $type)*) $(-> $answer)? {
                self.wrapped().$name($($argument),*)
            })*
            $(fn $other(&self $(, $parameter: $kind)*) $(-> $result)? {
                self.wrapped().$other($($parameter),*)
            })*
        }

        impl<Wrapper: $wraps> $machine for Wrapper {
            $(fn $name(&self $(, $argument: $type)*) $(-> $answer)? {
                $wraps::$name(self $(, $argument)*)
            })*
            $(fn $other(&self $(, $parameter: $kind)*) $(-> $result)? {
                $wraps::$other(self $(, $parameter)*)
            })*
        }
    };
}

machine! {
    /// Where the target keeps no program data, as linear addresses: old
    /// `abi::machine::Machine::foreign_span`. A real-mode target has some (its
    /// video memory and ROM); any other none.
    trait Machine wrapped by Wraps;
    required {
        /// The linear bytes that `width`-byte accesses at `selectors` and
        /// `offsets` (unsigned words) reach, where foreign memory holds them
        /// all.
        fn foreign_span(
            &self,
            selectors: (i64, i64),
            offsets: (i64, i64),
            width: i64,
        ) -> Option<(i64, i64)>;

        /// The address spaces by role: the numbers the target's description
        /// gives them.
        fn spaces(&self) -> Spaces;

        /// What each operation costs on this target, for profitability.
        fn costs(&self) -> OperationCosts;

        /// How many integer values fit in registers at once.
        fn registers(&self) -> i64;

        /// Of `registers`, how many survive a call.
        fn call_registers(&self) -> i64;

        /// The indexed addresses a memory access may use, native form first.
        fn address_forms(&self) -> Vec<AddressForm>;
    }
    provided {
        /// Whether the target's pipeline takes vector values. None does yet
        /// (vectors are deferred, not designed out): a function holding one is
        /// refused before the mid-end, which assumes scalars.
        fn has_vector_mir(&self) -> bool {
            false
        }

        /// The alignment this target's frames really keep; none: whatever the
        /// IR asks. An `alloca` of more (up to [`Machine::max_alloca_align`])
        /// is clamped to it at pipeline entry, so the optimizer never assumes
        /// an alignment the frame does not give.
        fn kept_stack_align(&self) -> Option<u64> {
            None
        }

        /// The ABI alignments a defined global is emitted at, as datalayout
        /// specs laid over the module's own: the pin's backend emits a global
        /// by its own datalayout (`getGVAlignment`: max(stated, ABI)), not the
        /// module's. None: the module's.
        fn emitted_global_alignments(&self) -> Option<&'static str> {
            None
        }

        /// An `alloca` aligned beyond this is kept at its alignment, the frame
        /// realigning the stack pointer for it, instead of clamped to
        /// [`Machine::kept_stack_align`]; none: every excess is clamped.
        fn realigned_above(&self) -> Option<u64> {
            None
        }

        /// The largest `alloca` alignment this target accepts; none: it
        /// realigns its stack. A larger one is a named refusal at pipeline
        /// entry.
        fn max_alloca_align(&self) -> Option<u64> {
            None
        }

        /// Whether a dynamic `alloca` (a variable size, or outside the entry
        /// block) keeps the alignment it asks for: `DYNAMIC_STACKALLOC` masks
        /// the address, so it needs neither the clamp to
        /// [`Machine::kept_stack_align`] nor the refusal at
        /// [`Machine::max_alloca_align`], which are for the frame's own
        /// objects. False: clamped and refused like every other
        /// `alloca`.
        fn honors_dynamic_alloca_align(&self) -> bool {
            false
        }

        /// LLVM's per-instruction cost model of this target, for the passes
        /// that translate LLVM's (InlineCost, the SCEV expander, loop strength
        /// reduction); none: they price by the generic rules.
        fn tti(&self) -> Option<std::rc::Rc<dyn crate::tti::Tti>> {
            None
        }

        /// The library functions the target's runtime has and the widths
        /// of `int` and `size_t` (`TargetLibraryInfo`'s `initialize` of the
        /// triple); none: the pin's defaults for an unknown OS, `int` as wide
        /// as a pointer.
        fn library(&self) -> Option<std::rc::Rc<dyn crate::libfunc::Library>> {
            None
        }

        /// The target's `TargetLowering` facts, for the passes that translate
        /// code reading them; none: the base class's answers.
        fn lowering(&self) -> Option<std::rc::Rc<dyn crate::lowering::Lowering>> {
            None
        }

        /// Whether a loop that stores one word or dword to every cell of an
        /// object is a `memset.pattern` fill at -Os, which isel makes `rep
        /// stosw` or
        /// `rep stosd` (DEVIATE: the pin leaves it a loop).
        fn fills_by_pattern(&self) -> bool {
            false
        }

        /// `isOperationLegal(ISD::SHL, pointer)`: whether a shift of a
        /// pointer-wide value by a variable count is an instruction, not a call
        /// or a loop. False: a switch builds no bit tests (`1 << x` and a
        /// mask).
        fn variable_shift_legal(&self) -> bool {
            true
        }

        /// The target's tuning limits: the pin's values, with this target's
        /// overrides. A target with no entry here takes `Tuning::PIN`.
        fn tuning(&self) -> Tuning {
            Tuning::PIN
        }

        /// Clocks a byte of code is worth, in thousandths, where a decision is
        /// made for size: the smaller form is kept while the clocks it costs
        /// are under this per byte saved. None: bytes alone decide.
        fn size_milliclocks_per_byte(&self) -> i64 {
            self.tuning().size_milliclocks_per_byte
        }

        /// What each operation costs in code bytes, for a decision made for
        /// size; by default the same prices.
        fn size_costs(&self) -> OperationCosts {
            self.costs()
        }

        /// What each operation costs in real code bytes, for the decisions that
        /// weigh bytes against clocks at a rate
        /// (`Tti::*_milliclocks_per_byte`): unit prices there are bytes of a
        /// fixed-width target only if this says so. Not the pin's thresholds,
        /// which read instruction units. By default
        /// `size_costs`.
        fn byte_costs(&self) -> OperationCosts {
            self.size_costs()
        }

        /// The prices of the speed inline trial's growth (`function_bytes` of
        /// the copy against the call it replaces, weighed against the clocks it
        /// saves at a rate). By default `byte_costs`.
        fn speed_trial_costs(&self) -> OperationCosts {
            self.byte_costs()
        }

        /// The prices of the Os inline trial's byte estimate
        /// (`function_bytes`), which may be calibrated against the bytes
        /// written where `size_costs` is not. By default `size_costs`.
        fn trial_costs(&self) -> OperationCosts {
            self.size_costs()
        }

        /// Whether a division by a constant stays a divide instruction on
        /// `bits`-bit values, `size` saying the build is for size
        /// (`isIntDivCheap`, read the other way): the remainder is then the
        /// divide's own, not `x - (x / c) * c`. By default no: a division is a
        /// multiply.
        fn keeps_division(
            &self,
            bits: u32,
            size: bool,
        ) -> bool {
            let _ = (bits, size);
            false
        }

        /// How many floating values fit in registers at once: the depth of a
        /// register stack, or a file of their own. None: floating values share
        /// `registers`, or the target does not say.
        fn float_registers(&self) -> i64 {
            0
        }

        /// Registers an access through a pointer wider than its offset takes
        /// for its selector, besides those its address names.
        fn far_access_registers(&self) -> i64 {
            0
        }

        /// Header instructions loop rotation may copy in a size build
        /// (`RotationMaxHeaderSize`): none stated, the pin's 16.
        fn size_rotation_header_limit(&self) -> Option<u32> {
            None
        }

        /// Segment registers a far pointer's selector can be held in, besides
        /// `registers`: none where the target has none.
        fn segment_registers(&self) -> i64 {
            0
        }

        /// Whether an arithmetic result is made in the register of its first
        /// operand (x86: `sub dst, src`), so a first operand that stays live is
        /// copied before the result is made.
        fn two_address(&self) -> bool {
            false
        }

        /// Whether a call followed by a return can be emitted as a tail call
        /// (LLVM's `TargetLowering::mayBeEmittedAsTailCall`), which is what
        /// makes
        /// `CodeGenPrepare` copy the return into the call's block. Not wasm.
        fn may_be_emitted_as_tail_call(&self) -> bool {
            true
        }

        /// Whether the target has several registers a comparison's result can
        /// be kept in (LLVM's `hasMultipleConditionRegisters`), so that one
        /// made in a block and read by a branch in another is held there. Not
        /// where the result is the flags, one register that anything arithmetic
        /// overwrites: x86.
        fn multiple_condition_registers(&self) -> bool {
            false
        }

        /// Of `registers`, how many an address's pointer and index may be held
        /// in, where only some can: none where any can.
        fn address_registers(&self) -> i64 {
            0
        }

        /// Of `registers`, how many survive a call to `callee`, named where the
        /// call is direct: its own contract may keep more than any call does.
        fn kept_across(
            &self,
            _callee: Option<&str>,
        ) -> i64 {
            self.call_registers()
        }

        /// The convention a function nothing outside the program reaches takes,
        /// where the target states one.
        fn private_convention(&self) -> Option<PrivateConvention> {
            None
        }

        /// The convention a function in `convention` takes when its callers'
        /// cleanup of the stack arguments moves to the function: C's own,
        /// `fastcc`, by default; a target whose description states more says
        /// which.
        fn callee_pop(
            &self,
            convention: u32,
        ) -> Option<u32> {
            (convention == 0).then_some(crate::opcode::FAST)
        }

        /// The bytes of stack the `arguments` take under `convention`, where
        /// the target knows; else every argument is on it.
        fn stack_argument_bytes(
            &self,
            _convention: u32,
            _arguments: &[Argument],
        ) -> Option<i64> {
            None
        }

        /// How `GlobalMerge` runs at `-O3` (`aggressive`) or below; none where
        /// the target does not run it.
        fn global_merge(
            &self,
            _aggressive: bool,
        ) -> Option<GlobalMerge> {
            None
        }

        /// Whether a `width`-byte load at an address a multiple of `align` may
        /// trap wherever it points. By default any may: only one known
        /// dereferenceable runs where the program would not have run it.
        fn load_may_trap(
            &self,
            _width: u64,
            _align: u64,
        ) -> bool {
            true
        }

        /// Whether the module is single-threaded, so every object is
        /// thread-local
        /// ([`Triple::getDefaultThreadModel`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/TargetParser/Triple.cpp#L2546)
        /// is `Single` for wasm, `POSIX` for every other triple here). LICM's
        /// `isThreadLocalObject` reads it.
        fn single_threaded(&self) -> bool {
            false
        }

        /// Where `Intrinsic::Window` makes a huge pointer far: the far
        /// pointers' space, and the bytes from the one it makes that no
        /// displacement carries out of. None where the target has no such
        /// window.
        fn huge_window(&self) -> Option<(u32, i64)> {
            None
        }

        /// The width in bits of the index an indexed addressing mode adds to a
        /// base register, where the target has one narrower than its pointers
        /// (the 6502's `lda (base),y`: 8); `None` for a target that adds a full
        /// offset. Loop passes that split a pointer into a base and an index
        /// read it.
        fn index_register_bits(&self) -> Option<u32> {
            None
        }

        /// Whether an I/O access to a port in the inclusive range `ports` may
        /// read or write memory. By default any may.
        fn port_touches_memory(
            &self,
            _ports: (i64, i64),
        ) -> bool {
            true
        }
    }
}

/// What advancing a pair pointer in a carrying space costs, given the price
/// of its instructions: the offset widened, the displacement added, the
/// carry copied and shifted down and up by the stride, added to the
/// selector, and the offset and selector copied out.
pub const fn carry_cost(
    extend: i64,
    add: i64,
    shift: i64,
    r#move: i64,
) -> i64 {
    extend + 2 * add + 2 * shift + 3 * r#move
}

/// What advancing a pair pointer in a carrying space by a constant costs:
/// the offset's sum, its carry spread to a mask, the mask cut to the
/// selector's stride, and added to the selector.
pub const fn step_cost(add: i64) -> i64 {
    4 * add
}

/// Machine-neutral costs a MIR profitability decision may compare.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct OperationCosts {
    /// The target's native integer width in bits where an operation on a wider
    /// integer is several of the native one (an 8-bit machine adds an `i32` in
    /// four byte adds): the prices of `add`, `load`, `store`, `move` and
    /// `shift` are per native word and `profit::operation` multiplies them by
    /// [`OperationCosts::words`]. 0: a price is for the operation as the type
    /// has it, as on every target but the 6502.
    pub native_bits: i64,
    pub add: i64,
    pub multiply: i64,
    pub divide: i64,
    /// The same on a dword where the target's own word is smaller
    /// (`imul`/`idiv` r32 in real mode, before the operand-size prefix);
    /// equal to `multiply`/`divide` elsewhere.
    pub multiply_long: i64,
    pub divide_long: i64,
    /// An integer product wider than the target's word (an `i64` on a 32-bit
    /// CPU), where the CPU's own multiply is narrower: the CPU's whole
    /// sequence. 0: priced as `multiply_long`.
    pub multiply_wide: i64,
    /// The product of two values extended from the word (`i32` by `i32` into
    /// `i64`), the form a fixed-point multiply expands to. 0: priced as
    /// `multiply_wide`.
    pub multiply_widening: i64,
    /// An integer shifted by a variable count when it is wider than the
    /// target's word (an `i64` on a 32-bit CPU): the CPU's whole sequence,
    /// both halves and the count's test against the word. 0: priced as `shift`
    /// per word.
    pub shift_wide: i64,
    /// Percent by which a constant divide's multiply-high sequence must cost
    /// more than the divide for the divide to stay (`isIntDivCheap`,
    /// priced); 0 where the target states none.
    pub divide_margin: i64,
    /// The multiply-high of a constant divide's sequence: the product's upper
    /// half, where the CPU's multiply ends early on a short multiplier (the
    /// 486's 13..42) and the multiplier is the dividend, whose value the
    /// selector does not know: priced at the minimum, as gcc's
    /// `mul_highpart_cost` prices a non-constant multiplier (`mult_init`).
    pub multiply_high: i64,
    pub shift: i64,
    pub address: i64,
    /// What an index register in the address adds to it (the 486's `lea`: one
    /// clock); 0 where the target states none.
    pub address_index: i64,
    /// What a `lea` of dwords costs where a prefix widens it (real mode: the
    /// operand-size and address-size prefixes, `66 67 8D ModRM` and a SIB byte
    /// or a displacement); 0 where the target states none, and the price is
    /// then `address` plus the prefixes' prices.
    pub address_dword: i64,
    /// What a third part of that address (a base, an index and a
    /// displacement: the SIB byte and the displacement both) adds to
    /// `address_dword`; 0 where the target states none.
    pub address_third: i64,
    /// An address advanced in a space whose displacement carries into its
    /// selector (a huge pointer's): the offset's sum, its carry, and the
    /// selector stepped by it.
    pub carry: i64,
    /// The same advance by a constant (`step_cost`).
    pub carry_step: i64,
    pub load: i64,
    pub store: i64,
    /// A constant stored to memory: the register store, plus the immediate
    /// in code bytes.
    pub store_immediate: i64,
    pub memory_update: i64,
    pub branch: i64,
    pub prefix: i64,
    pub r#move: i64,
    pub call: i64,
    pub return_: i64,
    /// What one argument word costs around a call: pushed by the caller, read
    /// by the callee.
    pub argument: i64,
    /// Where the target passes the first words of the arguments in registers:
    /// how many, and what a word past them costs (a push the caller builds
    /// and the callee reads), where it is not `argument`. 0: every word is
    /// `argument`.
    pub argument_registers: i64,
    pub argument_stacked: i64,
    /// What a caller pays to take `n` words of arguments off the stack: the
    /// cheaper of `n` pops (`pop` each) and one `adjust` of the stack
    /// pointer.
    pub pop: i64,
    pub adjust: i64,
    /// What a return popping its callee's arguments costs more than a plain
    /// one.
    pub return_pops: i64,
    pub float_add: i64,
    pub float_multiply: i64,
    pub float_divide: i64,
    pub float_load: i64,
    /// What a floating load costs more than the operation that reads it where
    /// the target folds it into that operation's memory form (x87 `fmul
    /// m32`): the load moved out of a loop saves this much each trip, not
    /// `float_load`.
    pub float_load_folded: i64,
    /// Whether a price counts a load its one reader takes from memory at
    /// `float_load_folded`, as the pass that moves loads asks (`hoist`); the
    /// description never states it, and the passes that price a body
    /// by its loads count each as an instruction.
    pub folds_loads: bool,
    pub float_store: i64,
    /// What dropping a floating value from the register stack costs once its
    /// last reader is past (x87 `fstp st(0)`): one held across a loop is
    /// released after it.
    pub float_release: i64,
    /// A float converted to an integer (`fistp` under the control word that
    /// truncates, and the word back); 0 where the target converts in one cheap
    /// instruction.
    pub float_to_int: i64,
    /// A float compare whose answer is in a register (x87 `fcom`, `fnstsw`,
    /// `sahf`); 0 where the target states none.
    pub float_compare: i64,
    pub extend: i64,
    /// A comparison held as a value (`setcc`), before it is extended.
    pub set: i64,
    pub fill: i64,
    pub fill_cell: i64,
    /// What of `fill` is the save and restore of a segment register around the
    /// string instruction; 0 where the fill needs none.
    pub fill_segment: i64,
    /// `Tuning::max_stores_per_memset` for these prices: a constant memset of
    /// at most that many stores is stores, not a fill; 0: the table does not
    /// say.
    pub memset_stores: i64,
    /// The code bytes of the routine a fill through a huge pointer is laid
    /// down as, in a table priced by bytes; 0 where there is none.
    pub huge_fill: i64,
    /// The same for a copy or move through huge pointers: the smaller of the
    /// upward and downward routines.
    pub huge_copy: i64,
    /// `rep movs` as a copy sets it up (ES, the two addresses, the count) and
    /// what each cell costs it; `direction` is `std` and `cld` around a
    /// backward one.
    pub copy: i64,
    pub copy_cell: i64,
    /// What a copy of a length known only at run time adds to `copy`: the
    /// count in dwords and the odd bytes after it, a second `rep movs`.
    pub copy_variable: i64,
    /// The code bytes of the library routine a copy as a call links in, once
    /// per program: paid by the first call, not the next; 0 where the copy is
    /// an instruction.
    pub copy_member: i64,
    pub direction: i64,
    /// How many operations a completely unrolled loop may total before the work
    /// it saves is boosted (`peelsize::Limits`); 0: the target states none
    /// and the pass's own is used.
    pub unroll_budget: i64,
    /// gcc's by-pieces ratios for a constant memset (`SET_RATIO` for a
    /// nonzero byte, `CLEAR_RATIO` for zero; the `_size` ones when tuned for
    /// size): stores while their number is under it, else a fill. 0: the
    /// target states none for the CPU.
    pub pieces_set: i64,
    pub pieces_clear: i64,
    pub pieces_set_size: i64,
    pub pieces_clear_size: i64,
    /// Bytes of the widest store a constant memset expands to; 0: the
    /// target's pointer width, a dword at least.
    pub memset_store: i64,
    /// The fewest case values for which a switch is a jump table (gcc's
    /// `case_values_threshold`); 0: the target has no table jump.
    pub jump_table: i64,
    /// The bytes every function has beyond its operations (a callee-saved
    /// register saved and restored): added once to a function's size
    /// estimate; 0 where the table states none.
    pub function: i64,
    /// Percent a function's estimate (operations plus `function`) is scaled
    /// by for what the lowering adds that no operation names (spills, branch
    /// relaxation), measured against objects; 100: none.
    pub function_scale: i64,
    /// What a size caller's -Os trial adds to `function` and scales
    /// `function_scale` by (percent), where the estimate is calibrated for it
    /// and the -O1 trial's bar was fitted without: 0 and 100 state none.
    pub size_caller_function: i64,
    pub size_caller_scale: i64,
    /// Whether `function_bytes` scales the prices by [`OperationCosts::words`]
    /// (an `i32` add on an 8-bit machine is four byte adds). False: one
    /// price per operation, the table the other byte decisions read.
    pub width_scaled: bool,
    /// Whether `function_bytes` prices a call's arguments (every operand but
    /// the callee, which is last). False: all but the first operand, which
    /// leaves the first argument out and counts the callee as a word, as the
    /// 6502 table was fit. m68k reads it exactly: it counts one word per
    /// operand, so both reads agree.
    ///
    /// DEVIATE CALL-ARGS-SKIP (owner 6502, exit 2027-03-13, measured 2026-12-24
    /// in deviation-card-6502-2026-12-24): its `function_bytes` and
    /// `operation_counts` have read the call this way since SZ2; its table
    /// was fit with it. Exit: refit with the flag on.
    pub exact_call_arguments: bool,
    /// Whether `function_bytes` prices a shift by a constant of whole native
    /// words as the moves of the words that stay (an `i64` shifted by 32 on a
    /// 16-bit machine is two register pairs renamed), and the rest of the
    /// amount as `shift` on them. Needs `width_scaled`.
    pub constant_word_shifts: bool,
    /// Whether a GEP with only constant indices costs nothing: the displacement
    /// is part of the load or store that reads the address (`ldy #offset`,
    /// an absolute address plus a constant). False: priced as `address`.
    pub constant_offsets_fold: bool,
    /// Whether the branch is priced with its compare (the `branch` snippet is a
    /// compare and a jump, which `ICmp` already prices): a `br` costs
    /// nothing, as an unconditional jump is mostly a fall-through. False:
    /// `branch` each.
    pub branch_in_compare: bool,
    /// What a load from a global or a stack slot costs per native word (an
    /// absolute address, no pointer to form); 0: what any load does.
    pub direct_load: i64,
    /// The same for a store.
    pub direct_store: i64,
    /// Whether a call to an intrinsic the cost model calls free
    /// (`llvm.lifetime.*`, `llvm.assume`) is 0 bytes in a function's
    /// estimate. False: priced as a call, which is what the inlining bars of
    /// the targets fit before this field were calibrated on (x86 m16: a
    /// stack-record call stopped being inlined when it was 0).
    pub free_intrinsics: bool,
    /// Whether a fixed-point or saturating intrinsic
    /// (`llvm.{s,u}mul.fix[.sat]`, `llvm.{s,u}shl.sat`) is priced as the
    /// operations it expands to, on this target's table, in a function's
    /// estimate. False: priced as a call.
    pub expanded_intrinsics: bool,
    /// Bytes of one line of the CPU's data cache (its first level); 0: the
    /// target states none (no cache, or not known).
    pub cache_line: i64,
    /// Clocks to fill one such line from memory; 0: not stated.
    pub line_fill_clocks: i64,
    /// Block placement at -Os/-Oz is `MachineBlockPlacement`'s
    /// `-apply-ext-tsp-for-size` (Ext-TSP over unit counts), which the pin
    /// ships off. DEVIATE EXT-TSP-SIZE (owner x86-m32, exit 2027-03-13; m16
    /// since 2026-12-21; review 2027-01-14).
    pub ext_tsp_for_size: ExtTspForSize,
}

/// Whether and how Ext-TSP orders a function's blocks at -Os/-Oz.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ExtTspForSize {
    Off,
    /// Every block and jump counts alike, as the pin's `OptForSize`.
    Units,
    /// `Units`, or the order by frequency where that is no larger.
    UnitsOrFrequency(FrequencyOrder),
}

/// The functions whose blocks are also ordered by frequency, and the estimate
/// the two orders are compared by.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct FrequencyOrder {
    /// A jump runs more often than this per call: a loop.
    pub runs: u64,
    pub most_blocks: usize,
    pub bytes: JumpBytes,
}

/// The bytes a block order is estimated with.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct JumpBytes {
    /// An average instruction.
    pub instruction: u64,
    /// A jump in short range.
    pub short: u64,
    /// The farthest a short jump reaches.
    pub reach: u64,
    /// A jump out of short range, and a conditional one.
    pub near: u64,
    pub near_conditional: u64,
}

impl OperationCosts {
    /// An integer product wider than the word: `multiply_wide`, else
    /// `multiply_long`.
    pub fn wide_product(&self) -> i64 {
        if self.multiply_wide > 0 { self.multiply_wide } else { self.multiply_long }
    }

    /// The product of two word-wide values in a double-wide result:
    /// `multiply_widening`, else [`Self::wide_product`].
    pub fn widening_product(&self) -> i64 {
        if self.multiply_widening > 0 { self.multiply_widening } else { self.wide_product() }
    }

    /// The ratio under which a constant memset of `zero` bytes, or of any other
    /// byte, is stores; 0 where none is stated. `size`: tuned for size.
    pub fn pieces(
        &self,
        size: bool,
        zero: bool,
    ) -> i64 {
        match (size, zero) {
            (true, true) => self.pieces_clear_size,
            (true, false) => self.pieces_set_size,
            (false, true) => self.pieces_clear,
            (false, false) => self.pieces_set,
        }
    }

    /// How many native words an integer of `bits` bits is: one where the
    /// target states no native width.
    pub fn words(
        &self,
        bits: u32,
    ) -> i64 {
        if self.native_bits > 0 { (i64::from(bits) + self.native_bits - 1) / self.native_bits } else { 1 }.max(1)
    }

    /// What a caller pays to take `words` words of arguments off the stack.
    pub fn cleanup(
        &self,
        words: i64,
    ) -> i64 {
        (words * self.pop).min(self.adjust)
    }

    /// `price` for an operation on `width`-byte values where the code's own
    /// operand size is `operand` bytes: a word or dword that is not that
    /// size runs under the operand-size prefix (a dword in real mode, a word in
    /// flat code).
    pub fn sized(
        &self,
        price: i64,
        width: i64,
        operand: i64,
    ) -> i64 {
        price + if width != operand && width > 1 { self.prefix } else { 0 }
    }
}

/// What a `lea`'s address is made of, as its price reads it.
#[derive(Clone, Copy, Debug)]
pub struct LeaParts {
    /// The index register's scale.
    pub scale: i64,
    /// How many it names: the registers and the displacement.
    pub count: usize,
    /// Whether one is an index register.
    pub indexed: bool,
}

/// What one `lea` of `width`-byte values costs, where the target has an
/// address form for it. A `word` one is a plain address (a base and an
/// index, unscaled, no prefix); any other takes a form that scales, which
/// costs its address-size prefix, and runs under the operand-size prefix a
/// dword does.
pub fn three_operand_of(
    costs: &OperationCosts,
    forms: &[AddressForm],
    width: i64,
    operand: i64,
    word: bool,
    parts: LeaParts,
) -> Option<i64> {
    let address = costs.address + if parts.indexed { costs.address_index } else { 0 };
    if word {
        return forms.iter().any(|form| !form.secondary && form.index_width == 2).then_some(address);
    }
    let form = forms.iter().find(|form| form.index_width == 4 && form.scales.contains(&parts.scale))?;
    if costs.address_dword > 0 && width != operand {
        return Some(
            costs.address_dword + costs.address_third * parts.count.saturating_sub(2) as i64 + form.use_cost
                - costs.prefix,
        );
    }
    Some(costs.sized(address, width, operand) + form.use_cost)
}

/// [`three_operand_of`] for a base and an index.
pub fn three_operand(
    costs: &OperationCosts,
    forms: &[AddressForm],
    width: i64,
    operand: i64,
    scale: i64,
    word: bool,
) -> Option<i64> {
    three_operand_of(costs, forms, width, operand, word, LeaParts { scale, count: 2, indexed: true })
}

impl Default for OperationCosts {
    fn default() -> Self {
        Self {
            native_bits: 0,
            add: 1,
            multiply: 1,
            divide: 1,
            multiply_long: 1,
            divide_long: 1,
            multiply_wide: 0,
            multiply_widening: 0,
            shift_wide: 0,
            divide_margin: 0,
            multiply_high: 1,
            shift: 1,
            address: 1,
            address_index: 0,
            address_dword: 0,
            address_third: 0,
            carry: 1,
            carry_step: 1,
            load: 1,
            store: 1,
            store_immediate: 1,
            memory_update: 1,
            branch: 1,
            prefix: 0,
            r#move: 1,
            call: 1,
            return_: 1,
            argument: 2,
            argument_registers: 0,
            argument_stacked: 0,
            pop: 1,
            adjust: 1,
            return_pops: 0,
            float_add: 1,
            float_multiply: 1,
            float_divide: 1,
            float_load: 1,
            float_load_folded: 1,
            folds_loads: false,
            float_store: 1,
            float_release: 0,
            float_to_int: 0,
            float_compare: 0,
            extend: 1,
            set: 1,
            fill: 1,
            fill_cell: 1,
            fill_segment: 0,
            memset_stores: 0,
            huge_fill: 0,
            huge_copy: 0,
            copy: 1,
            copy_cell: 1,
            copy_variable: 0,
            copy_member: 0,
            direction: 1,
            unroll_budget: 0,
            pieces_set: 0,
            pieces_clear: 0,
            pieces_set_size: 0,
            pieces_clear_size: 0,
            memset_store: 0,
            jump_table: 0,
            function: 0,
            function_scale: 100,
            size_caller_function: 0,
            size_caller_scale: 100,
            exact_call_arguments: false,
            constant_word_shifts: false,
            width_scaled: false,
            constant_offsets_fold: false,
            branch_in_compare: false,
            direct_load: 0,
            direct_store: 0,
            free_intrinsics: false,
            expanded_intrinsics: false,
            cache_line: 0,
            line_fill_clocks: 0,
            ext_tsp_for_size: ExtTspForSize::Off,
        }
    }
}

/// One legal indexed-address family and its costs above the native form.
///
/// Machine-neutral: MIR may know an address can use a four-byte index with
/// scales 1/2/4/8, never how x86 spells it.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct AddressForm {
    pub index_width: i64,
    pub scales: BTreeSet<i64>,
    pub extra_bytes: i64,
    pub use_cost: i64,
    pub extension_cost: i64,
    pub secondary: bool,
    // How many distinct bases one index can pair with at once; None is any.
    pub partners: Option<i64>,
    // The registers an address takes as its base and as its index, where an
    // address is one of each: a register is of one class or the other. None is
    // any.
    pub bases: Option<i64>,
    pub indices: Option<i64>,
    // Compatibility name for `secondary`; both views stay identical.
    pub fallback: Option<bool>,
}

impl AddressForm {
    /// The dataclass constructor and `__post_init__`.
    pub fn new(
        index_width: i64,
        scales: BTreeSet<i64>,
        extra_bytes: i64,
        use_cost: i64,
        extension_cost: i64,
        secondary: bool,
        fallback: Option<bool>,
    ) -> Result<Self, String> {
        if fallback.is_some() && secondary && fallback != Some(secondary) {
            return Err("an address form cannot disagree about whether it is secondary".to_owned());
        }
        let selected = fallback.unwrap_or(secondary);
        Ok(Self {
            index_width,
            scales,
            extra_bytes,
            use_cost,
            extension_cost,
            secondary: selected,
            partners: None,
            bases: None,
            indices: None,
            fallback: Some(selected),
        })
    }

    /// How many registers can each hold an address alone: the one that
    /// pairs and its partners. None is any.
    pub fn address_registers(&self) -> Option<i64> {
        self.partners.map(|partners| partners + 1)
    }

    /// The classes of an address's two registers, where the form has them.
    pub fn register_classes(&self) -> Option<(i64, i64)> {
        self.bases.zip(self.indices)
    }

    /// Whether this form is cheap enough to try before a frame spill.
    pub fn before_spill(
        &self,
        costs: &OperationCosts,
    ) -> bool {
        let direct = self.extension_cost + self.use_cost <= costs.load;
        let amortized = self.extension_cost <= costs.r#move
            && self.extension_cost + self.use_cost <= costs.shift + costs.address + costs.r#move + costs.store;
        !self.secondary || direct || amortized
    }
}

/// What an argument is, for where a convention puts it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Argument {
    pub bytes: i64,
    pub integer: bool,
    pub pointer: bool,
    pub floating: bool,
    /// A 128-bit vector: a vector register's width.
    pub vector: bool,
    /// The front end passes it in memory whatever it is (a struct by value).
    pub memory: bool,
}

/// The convention the target gives a private function, and those a function
/// must have for it to take it: a marked function (Pascal's, an interrupt's)
/// keeps the protocol its marker names.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct PrivateConvention {
    pub to: u32,
    pub from: Vec<u32>,
}

/// A target that states nothing: no foreign memory, unit prices, and no
/// registers, which leaves pressure unpriced.
pub struct Neutral;

impl Machine for Neutral {
    fn spaces(&self) -> Spaces {
        Spaces::FLAT
    }

    fn foreign_span(
        &self,
        _: (i64, i64),
        _: (i64, i64),
        _: i64,
    ) -> Option<(i64, i64)> {
        None
    }

    fn costs(&self) -> OperationCosts {
        OperationCosts::default()
    }

    fn registers(&self) -> i64 {
        0
    }

    fn call_registers(&self) -> i64 {
        0
    }

    /// An address adds one index, unscaled and free.
    fn address_forms(&self) -> Vec<AddressForm> {
        vec![AddressForm::new(2, BTreeSet::from([1]), 0, 0, 0, false, None).expect("no fallback to disagree")]
    }
}

#[cfg(test)]
mod operand_size_tests {
    use super::*;

    fn form(
        index_width: i64,
        secondary: bool,
        use_cost: i64,
    ) -> AddressForm {
        AddressForm::new(index_width, BTreeSet::from([1, 2, 4, 8]), 0, use_cost, 0, secondary, None).expect("a form")
    }

    /// The operand-size prefix is for the size that is not the code's own: a
    /// dword in real mode, a word when flat.
    #[test]
    fn the_prefix_is_for_the_size_that_is_not_the_codes_own() {
        let costs = OperationCosts { prefix: 1, ..OperationCosts::default() };
        assert_eq!(
            (
                costs.sized(5, 4, 2),
                costs.sized(5, 2, 2),
                costs.sized(5, 4, 4),
                costs.sized(5, 2, 4),
                costs.sized(5, 1, 4)
            ),
            (6, 5, 5, 6, 5)
        );
    }

    /// A flat target's dword address has no prefix and its price is the
    /// `lea`'s; it had none, because only the prefixed (secondary) form was
    /// looked for. A word address needs a form of index width 2.
    #[test]
    fn a_native_dword_address_is_priced_and_a_word_one_needs_a_word_form() {
        let costs = OperationCosts { address: 2, prefix: 1, ..OperationCosts::default() };
        let flat = [form(4, false, 0)];
        assert_eq!(three_operand(&costs, &flat, 4, 4, 2, false), Some(2));
        assert_eq!(three_operand(&costs, &flat, 2, 4, 1, true), None);
        let real = [form(2, false, 0), form(4, true, 1)];
        assert_eq!(three_operand(&costs, &real, 4, 2, 2, false), Some(2 + 1 + 1));
        assert_eq!(three_operand(&costs, &real, 2, 2, 1, true), Some(2));
    }

    /// `lea eax,[ebx+edx*2]` was priced as `lea eax,[ebx+4]`: the 486 takes a
    /// clock more for the index register.
    #[test]
    fn an_index_register_adds_its_price_to_a_lea() {
        let costs = OperationCosts { address: 1, address_index: 1, prefix: 1, ..OperationCosts::default() };
        let forms = [form(2, false, 0), form(4, false, 0)];
        let plain = LeaParts { scale: 1, count: 2, indexed: false };
        for word in [false, true] {
            assert_eq!(three_operand_of(&costs, &forms, 4, 4, word, plain), Some(1));
            assert_eq!(three_operand_of(&costs, &forms, 4, 4, word, LeaParts { indexed: true, ..plain }), Some(2));
        }
    }

    /// Real mode's `lea`: 3 bytes in words (`8D 40 07`), 5 as dwords behind the
    /// two prefixes (`67 66 8D 40 07`), 6 with a base, an index and a
    /// displacement (`67 66 8D 44 01 07`); all three read as one price
    /// (`address` plus the prefixes) before `address_dword`, so a fold that
    /// replaced `inc` and `add` (5 bytes) by the six-byte form looked free.
    #[test]
    fn a_dword_lea_is_priced_by_its_parts_and_a_word_one_is_not() {
        let costs =
            OperationCosts { address: 6, prefix: 1, address_dword: 10, address_third: 2, ..OperationCosts::default() };
        let real = [form(2, false, 0), form(4, true, 1)];
        let three = LeaParts { scale: 1, count: 3, indexed: true };
        assert_eq!(three_operand_of(&costs, &real, 2, 2, true, three), Some(6));
        assert_eq!(three_operand(&costs, &real, 4, 2, 1, false), Some(10));
        assert_eq!(three_operand_of(&costs, &real, 4, 2, false, three), Some(12));
        let unstated = OperationCosts { address: 6, prefix: 1, ..OperationCosts::default() };
        assert_eq!(three_operand_of(&unstated, &real, 4, 2, false, three), Some(8));
    }
}

#[cfg(test)]
mod tests {
    use super::Tuning;

    /// X86ISelLowering.cpp:2936-2941 and the clock-free default: a target with
    /// no entry in its description takes exactly these.
    #[test]
    fn the_default_tuning_is_the_pins() {
        let pin = Tuning::PIN;
        assert_eq!((pin.max_stores_per_memset, pin.max_stores_per_memset_opt_size), (16, 8));
        assert_eq!((pin.max_stores_per_memcpy, pin.max_stores_per_memcpy_opt_size), (8, 4));
        assert_eq!((pin.max_stores_per_memmove, pin.max_stores_per_memmove_opt_size), (8, 4));
        assert_eq!(pin.size_milliclocks_per_byte, 0);
        assert_eq!(
            (pin.unroll_threshold, pin.unroll_max_percent_threshold_boost, pin.unroll_partial_threshold),
            (None, None, None)
        );
        assert_eq!(pin.unroll_threshold_at_o3, None);
        assert_eq!(pin.div_by_constant_size_cost, None);
        assert_eq!(pin.div_by_variable_size_cost, None);
        assert!(!pin.split_paths_at_o3);
        assert_eq!(pin.funcspec_min_function_size_at_o3, None);
        assert_eq!(pin.x87_stack_slots, None);
        assert!(!pin.x87_share_negated_products);
        assert!(!pin.unroll_promotion_fits_x87_stack);
        assert!(!pin.x87_zero_fill_at_size);
        assert!(!pin.slots_loop_width_rule);
        assert!(pin.carry_slot_indexes);
        assert_eq!(pin.address_reference_milliweight, 1000);
        assert!(!pin.folds_subreg_spills && !pin.folds_subreg_spills_at_size);
        assert_eq!(pin.inline_threshold, None);
        assert_eq!((pin.inline_threshold_o1, pin.inline_threshold_o2, pin.inline_threshold_o3), (None, None, None));
    }
}

#[cfg(test)]
mod trial_builds_tests {
    use super::Tuning;

    fn capped(decay: Option<u32>) -> Tuning {
        Tuning { trial_insts_max: Some(2000), trial_decay_milli: decay, ..Tuning::PIN }
    }

    /// An infinite decay is the cliff it replaced: every build up to the cap,
    /// none past it.
    #[test]
    fn an_infinite_decay_is_the_cliff() {
        let tuning = capped(None);
        assert_eq!(tuning.trial_builds(true, 2000, 12), 12);
        assert_eq!(tuning.trial_builds(true, 2001, 12), 0);
        assert_eq!(Tuning::PIN.trial_builds(true, 1_000_000, 12), 12, "no cap, every build");
    }

    /// A finite decay keeps `full * (cap / largest) ^ decay`, rounded up: one
    /// word past the cap loses nothing (suggest.c's cliff), ten times the cap
    /// keeps 0.676 of 12 at 0.17.
    #[test]
    fn a_finite_decay_falls_with_the_largest_function() {
        let tuning = capped(Some(170));
        assert_eq!(tuning.trial_builds(true, 2029, 12), 12);
        assert_eq!(tuning.trial_builds(true, 20_000, 12), 9);
        assert_eq!(tuning.trial_builds(true, 2000, 12), 12);
    }
}
