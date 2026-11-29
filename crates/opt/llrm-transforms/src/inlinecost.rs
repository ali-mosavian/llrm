//! LLVM's inline cost: what inlining one call site costs, and the threshold
//! it is held to, translated from `InlineCost.cpp` and `InlineAdvisor.cpp`.
//!
//! # How it works
//! `inline_cost` is `getInlineCost`: a callee's attributes decide first
//! (`attribute_decision`); else `CallAnalyzer` walks the callee's live blocks
//! from the entry, breadth first, as the call site would leave them (a
//! conditional branch on a constant argument has one live successor, and the
//! blocks only the other reached are dead), adds the cost of every instruction
//! that does not simplify away, and compares it with the threshold:
//!
//! - an instruction costs `INSTR_COST` (5) unless the walk proves it free: it
//!   folds to a constant on the site's arguments, is a free cast or address, a
//!   branch that folds, the first `ret`, a load or store that SROA of a caller
//!   alloca removes, a load of an address loaded before;
//! - a call it cannot fold costs its argument setup and `CALL_PENALTY` (25);
//! - the threshold starts at 225 (`-O2`; 250 `-O3`) and is raised by
//!   `inlinehint` (325), lowered at an `optsize` caller (50) or `minsize` (5)
//!   or a cold site (45), raised at a hot one; half of it again is a bonus
//!   while the callee stays one block, and the last call to a local function
//!   takes 15000 off the cost;
//! - the call and its arguments disappear: `callsite_cost` is taken off.
//!
//! A site is inlined where `cost < max(1, threshold)`. The caller of this
//! module asks `inline_cost` and acts on the verdict; nothing is changed
//! here.
//!
//! # Example
//! A callee of one block, `%a = load @g; %b = add %a, %x; store %b, @g; ret
//! %b`, called from `@f` (not the only call): the single-block bonus raises the
//! threshold to 337 and the load, add and store cost 5 each less the call
//! they replace, which comes to -20, as `opt -passes=inline` says.
//!
//! From unit test `test_a_single_block_callee_costs_what_opt_says` in
//! `inlinecost_tests.rs`.
//!
//! # Runs
//! Off by default. With `LLRM_EXP_INLINECOST` the interprocedural stage prints
//! each site's cost and threshold beside the existing decision; with
//! `LLRM_EXP_INLINEDECIDE` it decides each call site by them.
//!
//! # Deviations from LLVM (numbered, measured when the diff against
//! `opt -passes=inline` has rows)
//! - D1: block frequencies: `BlockFrequencyInfo` over `BranchProbabilityInfo`,
//!   both translated (`llrm_analysis::blockfreq`, `llrm_analysis::bpi`). The
//!   caller passes the site's frequency relative to its entry
//!   (`Site::relative_frequency`), a ratio where LLVM compares
//!   `BlockFrequency`s.
//! - D2: `TargetTransformInfo`: `getInstructionCost`, `isLoweredToCall`,
//!   `getFPOpCost`, `getEstimatedNumberOfCaseClusters` are the generic
//!   (BasicTTIImpl) answers with the x86 legal addressing modes, in
//!   `free_instruction`, `lowered_to_call` and `basic_case_clusters`
//!   (`tti.rs`).
//! - D3: constant folding is integer, float and `select`; vectors and constant
//!   expressions are not folded.
//! - D4: no PGO, ThinLTO, ML advisor, `optnone`, `flatten`, coroutines, strict
//!   FP or target-feature checks, no `call-inline-cost` style string
//!   attributes, no cost-benefit analysis (off by default in LLVM).
//! - D5: ephemeral values (operands only an `llvm.assume` reads) are not
//!   skipped; assumes are free instructions.
//! - D6: `simplifyCmpInstForRecCall` and `llvm.objectsize` / `llvm.is.constant`
//!   are not translated (a missed simplification costs `INSTR_COST`).
//! - D8: -Os and -Oz share one pipeline here, so every caller at -Os is
//!   `optsize` (clang's `OptimizeForSize`, InlineCost.cpp:2125) and none
//!   `minsize` (:2117).
//! - D11: at -Os a callee that stays is inlined only if it does not grow the
//!   code (`Tti::opt_size_inline_by_code_size`, X86: yes): the target's
//!   `CodeSize` of the callee's instructions that the walk did not fold must
//!   not exceed the `CodeSize` of the call and the pushes of its arguments.
//!   LLVM's `OptSizeThreshold` 50 allows growth; a fixed bound (25) copied a
//!   14-instruction loop into ten sites (`idioms.bas`, +690 B). Measured
//!   2026-11-07 (m32 -Os, 176 programs, guard off = the pin's rule): 47 cells
//!   worse, 4 better, +22946 B net (`memory_expansion` 23740 -> 40688,
//!   `div_constants_long` +989, `idioms` +507, `rep_tails` +485); the one gain
//!   is `byvalue_struct_address` 147 -> 16. The guard stays. The last call of a
//!   local callee, which goes with it, is the pin's. No shape of callee but the
//!   loop and the one smaller than its call is tested. A target may say the
//!   guard stands down for an `inlinehint` callee at an `optsize` caller
//!   (`Tti::opt_size_inline_guard_yields_to_inlinehint`, arm64 and x86-m32:
//!   yes): the pin's `updateThreshold` raises the threshold to
//!   `InlineHintThreshold` (325) there, and its cost under that is the verdict
//!   (QuickrBasic operands.c -Os `hot_operand` into `hot_int`, 26 units against
//!   two 3-unit calls: 15,344 -> 10,400 B, the pin's 9,464). The guard still
//!   holds for a callee with no hint.
//! - INLINEHINT-GROWTH-TRIAL (beyond the pin; gcc's `-Os` inliner takes a
//!   callee only while the unit does not grow, `ipa-inline.cc`
//!   `want_inline_small_function_p` over `estimate_edge_growth`; owner
//!   x86-m32-b, exit 2026-11-30): where that yield passes a callee the size
//!   guard (D11) would refuse, the caller is noted and the module compiled
//!   again with the guard binding the hinted callee too
//!   (`trial::with_kept_hinted_calls`, `driver/trial.rs`); the finished object
//!   decides, because the units cannot see what the copies fold to (QB
//!   `sfm16_dbg` -Os: `sf_clz32` inlined at six calls, +388 B).
//! - SZ1-SITE (owner m68k-b, exit 2026-11-24): the size rule (D11) prices a
//!   callee's instruction with the call site's constant arguments, not only a
//!   GEP as `isGEPFree` does (z80 `rotate_small` -O1 922 -> 576 B).
//! - D12 (SZ2): a call the -Os bound (D11) alone refuses, that passes the
//!   address of a stack slot or a global the caller stored a constant to and
//!   whose callee loads through that parameter, is inlined if the caller,
//!   simplified again with the call inlined, is smaller by the target's size
//!   cost (`walk.rs`, callers of at most 300 instructions; the sites of a
//!   private callee that dies with its last call are tried together, its body
//!   credited; so are the sites of a private callee called only from this
//!   caller, whatever they pass). A trial the instruction units refuse stays if
//!   the caller is an eighth or more smaller in bytes by the target's byte
//!   prices (`function_bytes`), at a caller with no byte rate, the callee
//!   staying: the units count a call by its parameters, not the far-pointer
//!   words it pushes (`sum_three` -Os, +38 B). The pin's cost does not follow a
//!   load through a pointer argument, so it never sees the loop or the
//!   arithmetic fold.
//! - D13 (SZ5, owner x86-m32, exit 2026-11-24; extends D12): at -Os the credit
//!   for the callee that goes with its last call (`(k - 1) * size > k * call +
//!   frame`) is not taken in the instruction units; those sites are tried in
//!   bytes (SZ2). The units count the callee's own instructions, not what a
//!   copy carries at the site: QCport `pl_box_axis` (9 arguments, floats), 21
//!   units, ~70 B a copy, inlined three times was +181 B. The pin has no byte
//!   trial; its `OptSizeThreshold` alone decides.
//! - D9: `noipa` (GCC's; LLVM has no IR form) is `Never` before any other
//!   attribute decision.
//! - D7: the minsize loop penalty counts retreating-edge headers, not
//!   `LoopInfo`.
//! - D10 (`-finline-recursive`; on by default at -O2 and -O3 where the target
//!   states bounds (x86), `-fno-inline-recursive` turns it off): a callee that
//!   calls itself is priced as any (LLVM: "recursive", `IsRecursiveCall`,
//!   unless `AllowRecursiveCall`), and `decide` leaves a call of the caller
//!   itself to the copies `walk::SelfInline` makes (gcc's `recursive_inlining`,
//!   ipa-inline.cc:1645: depth `MAX_INLINE_RECURSIVE_DEPTH` 3 against gcc's 8,
//!   `MAX_INLINE_INSNS_RECURSIVE` 150 against 450, the call's frequency above
//!   10%; none at -Os; calls of a function that reads and writes nothing with
//!   the same arguments count once; only a tree, at least one self-call per
//!   call). They follow ipa-cp's second round, as the pin's specializer
//!   precedes its inliner (PassBuilderPipelines.cpp:1228 against :1331), and so
//!   does the tail-call elimination of such a function (the pin: inside its
//!   function simplification, :688). Why: -O2 clocks/bytes, main | this: fib
//!   227171/537 | 154398/392, rectwo 612458/538 | 597725/552, recchop -O3
//!   5946/1450 | 5932/5113; gcc's 8 and 450 cost 3-10x main's bytes. Owner:
//!   w-6. Exit: the copies chosen by gcc's badness heap with its growth limits,
//!   tail-call elimination at the pin's slot; open rows hanoi, bintree,
//!   quicksort, x_mergesort, recsum (docs/architecture/recursion-rows.md). A
//!   recursive callee inlined into another function is also peeled
//!   (ipa-inline.cc:1033): its own calls inlined in the copy while the calls of
//!   it to itself per call, to the power of the copies deep, are below 1 - 1/8
//!   (squared per copy where the body has more than one call to itself), a copy
//!   adds at most 15 `gcc_insns` and the copies of a call at most 450; a tree
//!   is never peeled; not at -Os.
//!
//! # See also
//! [`crate::inline`], the decision this is to replace; the plan is
//! the cgscc plan page in docs/architecture.

use std::collections::BTreeSet;

use llrm_mir::context::{ConstantId, ConstantKind, Context, GlobalId};
use llrm_mir::datalayout::DataLayout;
use llrm_mir::dense::{IdMap, IdSet};
use llrm_mir::module::{BlockId, Function, GlobalKind, InstId, Linkage, Module, Operand, ValueDef, ValueId};
use llrm_mir::opcode::{AtomicKind, Attribute, BinaryOp, CallInfo, CastOp, FloatPredicate, IntPredicate, Opcode};
use llrm_mir::tti::{CastKind, CostKind, Ty};
use llrm_mir::types::{FloatKind, Type};
use llrm_support::hash::HashMap;

use crate::trial;

// InlineCost.cpp:58-186, the `cl::opt` defaults.
/// `inline-instr-cost`.
pub const INSTR_COST: i64 = 5;
/// `inline-call-penalty`.
pub const CALL_PENALTY: i64 = 25;
/// `inlinedefault-threshold` / `inline-threshold`.
pub const DEFAULT_THRESHOLD: i64 = 225;
/// `inlinehint-threshold`.
pub const HINT_THRESHOLD: i64 = 325;
/// `inline-cold-callsite-threshold`.
pub const COLD_CALLSITE_THRESHOLD: i64 = 45;
/// `inlinecold-threshold`.
pub const COLD_THRESHOLD: i64 = 45;
/// `hot-callsite-threshold`.
pub const HOT_CALLSITE_THRESHOLD: i64 = 3000;
/// `locally-hot-callsite-threshold`.
pub const LOCALLY_HOT_CALLSITE_THRESHOLD: i64 = 525;
/// `cold-callsite-rel-freq`, a percentage.
pub const COLD_CALLSITE_REL_FREQ: f64 = 2.0;
/// `hot-callsite-rel-freq`, a multiple.
pub const HOT_CALLSITE_REL_FREQ: f64 = 60.0;
/// `inline-memaccess-cost`.
pub const MEM_ACCESS_COST: i64 = 0;
// InlineCost.h:36-52, `InlineConstants`.
pub const OPT_SIZE_THRESHOLD: i64 = 50;
pub const OPT_MIN_SIZE_THRESHOLD: i64 = 5;
pub const OPT_AGGRESSIVE_THRESHOLD: i64 = 250;
pub const INDIRECT_CALL_THRESHOLD: i64 = 100;
pub const LOOP_PENALTY: i64 = 25;
pub const COLDCC_PENALTY: i64 = 2000;
pub const TOTAL_ALLOCA_SIZE_RECURSIVE_CALLER: u64 = 1024;
pub const MAX_SIMPLIFIED_DYNAMIC_ALLOCA_TO_INLINE: u64 = 1 << 16;
// TargetTransformInfoImpl.h:91-111, the generic answers.
const LAST_CALL_TO_STATIC_BONUS: i64 = 15000;
const VECTOR_BONUS_PERCENT: i64 = 150;
/// `Function::getCallingConv() == Cold`.
const COLD_CC: u32 = 9;

/// `InlineParams` (InlineCost.h:200-240) as `getInlineParams` makes them
/// (InlineCost.cpp:3376-3433, 3435).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InlineParams {
    pub default_threshold: i64,
    /// -O1 (and -Og): the pass prices no byte in clocks (`Options::speed_rate`
    /// off). The only level INL-O1's `inline_never_grows_without_rate` binds.
    pub o1_bound: bool,
    pub hint_threshold: i64,
    pub opt_size_hint_threshold: i64,
    pub cold_threshold: i64,
    pub cold_callsite_threshold: i64,
    pub hot_callsite_threshold: i64,
    pub locally_hot_callsite_threshold: Option<i64>,
    pub opt_min_size_threshold: i64,
    pub opt_size_threshold: i64,
    /// `ComputeFullInlineCost`: the whole cost, past the threshold too (an
    /// optimisation remark asks for it).
    pub compute_full_inline_cost: bool,
    /// `AllowRecursiveCall`: a callee that calls itself is priced, not
    /// refused. The pin's is false; D10 (`-finline-recursive`) sets it.
    pub allow_recursive_call: bool,
    /// With `allow_recursive_call`, the largest recursive callee (`gcc_insns`)
    /// priced rather than refused.
    pub recursive_callee_limit: i64,
    /// With `allow_recursive_call`, the most a recursive callee may grow its
    /// caller (`recursive_edge_growth`, gcc's `max-inline-insns-auto`).
    pub recursive_edge_growth: i64,
    /// The `LastCallToStatic` bonus applies. The pin's always does;
    /// `-fno-inline-functions-called-once` turns it off.
    pub last_call_to_static: bool,
    /// DEVIATE BFS-1 (see `Tuning::cold_site_ignores_sinks`): the
    /// cold-site test reads the frequency in which failure sinks carry no mass.
    /// Off: the pin's.
    pub cold_site_ignores_sinks: bool,
    /// DEVIATE LASTCALL-COLD: the `LastCallToStatic` bonus stays at a cold
    /// call site of a caller optimized for size. Off: the pin's.
    pub last_call_in_cold_site: bool,
    /// DEVIATE LASTCALL-NOGROWTH: the bonus also applies where size growth
    /// is barred (the call's block ends in `unreachable`). Off: the pin's.
    pub last_call_when_growth_barred: bool,
    /// The level's own `DefaultThreshold` where the target's tuning table
    /// states a lower one in `default_threshold`: a speed site the lower bar
    /// refuses and the own bar would inline is `blocked`, for the priced
    /// trial to decide. No pin counterpart. None: no bar was cut.
    pub cut_from: Option<i64>,
    /// The bar is the pin's for the level: the target's tuning table states
    /// none (`Tti::inline_threshold_at_level`, `inline_threshold_override`).
    pub pins_bar: bool,
    /// Which target's answers `getInstructionCost` and its kin give (D2).
    pub tti: Tti,
}

/// The cost model of the target (D2): the generic one is what `opt` has
/// without a triple, the oracle of this translation; `Basic` is
/// `BasicTTIImpl`'s, which every real target extends.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Tti {
    #[default]
    Generic,
    Basic,
}

impl InlineParams {
    /// `getInlineParams(Threshold)`.
    pub fn new(threshold: i64) -> Self {
        Self {
            default_threshold: threshold,
            o1_bound: false,
            hint_threshold: HINT_THRESHOLD,
            opt_size_hint_threshold: HINT_THRESHOLD,
            cold_threshold: COLD_THRESHOLD,
            cold_callsite_threshold: COLD_CALLSITE_THRESHOLD,
            hot_callsite_threshold: HOT_CALLSITE_THRESHOLD,
            locally_hot_callsite_threshold: None,
            opt_min_size_threshold: OPT_MIN_SIZE_THRESHOLD,
            opt_size_threshold: OPT_SIZE_THRESHOLD,
            compute_full_inline_cost: false,
            allow_recursive_call: false,
            recursive_callee_limit: i64::MAX,
            recursive_edge_growth: i64::MAX,
            last_call_to_static: true,
            cold_site_ignores_sinks: false,
            last_call_in_cold_site: false,
            last_call_when_growth_barred: false,
            cut_from: None,
            pins_bar: true,
            tti: Tti::Generic,
        }
    }

    /// `getInlineParamsFromOptLevel(OptLevel)`: the speedup level of the
    /// pipeline (`-Os` and `-Oz` are 2).
    pub fn from_level(speedup: u32) -> Self {
        let mut params = Self::new(if speedup > 2 { OPT_AGGRESSIVE_THRESHOLD } else { DEFAULT_THRESHOLD });
        if speedup > 2 {
            params.locally_hot_callsite_threshold = Some(LOCALLY_HOT_CALLSITE_THRESHOLD);
        }
        params
    }
}

/// What the caller says of its own size, `Function::hasOptSize` and
/// `hasMinSize`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CallerSize {
    #[default]
    Speed,
    OptSize,
    MinSize,
}

/// A call site to price: the caller, the call, the callee and what the module
/// says of them.
pub struct Site<'a> {
    pub module: &'a Module,
    pub layout: &'a DataLayout,
    pub caller: &'a Function,
    pub caller_id: GlobalId,
    pub call: InstId,
    pub callee: &'a Function,
    pub callee_id: GlobalId,
    /// The callee has local linkage and this call is its only use
    /// (`isSoleCallToLocalFunction`).
    pub sole_call_to_local: bool,
    /// The direct calls to the callee in the module.
    pub callee_calls: i64,
    /// The callee has local linkage and its address is not taken: its body
    /// goes once every call of it is inlined.
    pub callee_dies: bool,
    /// The caller calls itself (`IsCallerRecursive`).
    pub caller_recursive: bool,
    /// The callee calls itself from exactly one place
    /// (`inline::linear_recursive`).
    pub callee_linear_recursive: bool,
    pub caller_size: CallerSize,
    /// The site's block frequency over the caller's entry block's (D1).
    pub relative_frequency: Option<f64>,
    /// [`Self::relative_frequency`] with failure sinks carrying no mass
    /// (BFS-1); read by the cold-site test when
    /// `InlineParams::cold_site_ignores_sinks`.
    pub cold_frequency: Option<f64>,
    /// How often the caller runs per run of the program, from the calls to it
    /// up the call graph (read only where the target weighs it,
    /// `Tti::inline_o1_weighs_entry`); none: once.
    pub entry_weight: Option<&'a dyn Fn() -> f64>,
    /// The caller's calls already decided to be inlined in this sweep: the
    /// pin's inliner splices each before it prices the next, so a later site
    /// sees their bodies (`folded_caller_stores`).
    pub planned: Option<&'a IdSet<InstId>>,
    /// The target's LLVM cost model (`Machine::tti`); none: the generic rules.
    pub tti: Option<&'a dyn llrm_mir::tti::Tti>,
}

/// `InlineCost` (InlineCost.h:120-190).
#[derive(Clone, Debug, PartialEq)]
pub enum InlineCost {
    Always(&'static str),
    Never(String),
    /// The cost and threshold the call was held to.
    Cost {
        cost: i64,
        threshold: i64,
        static_bonus: i64,
        /// Refused by the target's -Os bound alone (D11): the pin's threshold
        /// would have allowed it.
        blocked: bool,
        /// Refused by the pin's threshold alone at a site hot enough to try
        /// (INL-HOT): the walk inlines it where the rate pays.
        hot: bool,
    },
}

impl InlineCost {
    /// `explicit operator bool` (InlineCost.h:138): `Cost < Threshold`. The
    /// `std::max(1, Threshold)` is `finalizeAnalysis`'s, which decides whether
    /// the walk succeeded, not whether the verdict pays.
    pub fn is_ok(&self) -> bool {
        match self {
            Self::Always(_) => true,
            Self::Never(_) => false,
            Self::Cost { cost, threshold, .. } => cost < threshold,
        }
    }
}

pub(crate) fn has_flag(
    attrs: &[Attribute],
    name: &str,
) -> bool {
    attrs.iter().any(|one| matches!(one, Attribute::Flag(flag) if flag == name))
}

/// Whether the function `id` is declared `frame_bound`.
fn frame_bound(
    module: &Module,
    id: GlobalId,
) -> bool {
    module.global(id).function().is_some_and(|function| has_flag(&function.attrs, "frame_bound"))
}

fn call_info(
    function: &Function,
    inst: InstId,
) -> Option<&CallInfo> {
    match &function.instruction(inst).opcode {
        Opcode::Call(info) | Opcode::Invoke(info) => Some(info),
        _ => None,
    }
}

/// `getAttributeBasedInliningDecision` (InlineCost.cpp:3191): some verdict the
/// callee's and call's attributes settle, or none.
///
/// D4: no coroutine, target-feature, strict FP, `flatten` checks.
pub fn attribute_decision(site: &Site) -> Option<Result<(), String>> {
    let call = call_info(site.caller, site.call)?;
    let callee_attrs = &site.callee.attrs;
    // D9: GCC's `noipa` keeps a routine out of every interprocedural pass.
    if llrm_mir::facts::opaque(site.callee) {
        return Some(Err("noipa function attribute".into()));
    }
    if has_flag(&call.attrs, "alwaysinline") || has_flag(callee_attrs, "alwaysinline") {
        if has_flag(&call.attrs, "noinline") {
            return Some(Err("noinline call site attribute".into()));
        }
        return Some(inline_viable(site.module, site.callee, site.callee_id));
    }
    if has_flag(callee_attrs, "noinline") {
        return Some(Err("noinline function attribute".into()));
    }
    if has_flag(&call.attrs, "noinline") {
        return Some(Err("noinline call site attribute".into()));
    }
    // Don't inline into a function that has the optnone attribute.
    if site.caller.has_opt_none() {
        return Some(Err("optnone attribute".into()));
    }
    // Don't inline what can be interposed at link time: the body is not the
    // definition that runs.
    if site.module.global(site.callee_id).linkage.is_interposable() {
        return Some(Err("interposable".into()));
    }
    None
}

/// `isInlineViable` (InlineCost.cpp:3320): nothing in the callee stops it
/// being inlined anywhere.
pub fn inline_viable(
    module: &Module,
    callee: &Function,
    callee_id: GlobalId,
) -> Result<(), String> {
    let returns_twice = has_flag(&callee.attrs, "returns_twice");
    for &block in callee.layout() {
        // Disallow inlining of functions which contain indirect branches and
        // of blockaddresses (InlineCost.cpp:3328).
        if callee.ends_in_indirect_branch(block) {
            return Err("contains indirect branches".into());
        }
        if callee.has_address_taken(block) {
            return Err("blockaddress used".into());
        }
        for inst in callee.iter_block(block) {
            let opcode = &callee.instruction(inst).opcode;
            if !matches!(opcode, Opcode::Call(_) | Opcode::Invoke(_)) {
                continue;
            }
            let target = llrm_mir::memory::callee(&module.context, callee, inst);
            if target == Some(callee_id) {
                return Err("recursive call".into());
            }
            let info = call_info(callee, inst).expect("a call");
            if !returns_twice && matches!(opcode, Opcode::Call(_)) && has_flag(&info.attrs, "returns_twice") {
                return Err("exposes returns-twice attribute".into());
            }
            if let Some(name) = target.and_then(|one| module.global(one).name.as_deref()) {
                if name == "llvm.icall.branch.funnel" {
                    return Err("disallowed inlining of @llvm.icall.branch.funnel".into());
                }
                if name == "llvm.localescape" {
                    return Err("disallowed inlining of @llvm.localescape".into());
                }
                if target.is_some_and(|one| frame_bound(module, one)) {
                    return Err("disallowed inlining of a frame-bound call".into());
                }
                if name == "llvm.va_start" {
                    return Err("contains VarArgs initialized with va_start".into());
                }
            }
        }
    }
    Ok(())
}

/// `getCallsiteCost` (InlineCost.cpp:3102): what the call and its argument
/// setup cost, which inlining removes.
pub fn callsite_cost(site: &Site) -> i64 {
    let context = &site.module.context;
    let call = site.caller.instruction(site.call);
    let info = call_info(site.caller, site.call).expect("a call");
    let arguments = call.operands.len().saturating_sub(1);
    let pointer_bits = site.layout.pointer(0).bits as u64;
    let mut cost = 0;
    for index in 0..arguments {
        let byval = info
            .argument_attrs
            .get(index)
            .and_then(
                |attrs| attrs
                    .iter()
                    .find_map(
                        |one| match one {
                            Attribute::Type(name, ty) if name == "byval" => Some(*ty),
                            _ => None,
                        },
                    ),
            );
        match byval {
            Some(ty) => {
                let bits = site.layout.size_bits(&context.types, ty) as u64;
                // Ceiling division; more than 8 stores is an inline memcpy.
                let stores = bits.div_ceil(pointer_bits.max(1)).min(8) as i64;
                cost += 2 * stores * INSTR_COST;
            }
            None => cost += INSTR_COST,
        }
    }
    cost += INSTR_COST;
    cost += CALL_PENALTY;
    cost.min(i64::from(i32::MAX))
}

/// What a callee value is, at this site: a constant, or a value of the caller
/// (`SimplifiedValues`, InlineCost.cpp:375).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Simple {
    Int(u32, u128),
    /// A float of the kind, by its IEEE bits (an x87 extended one by the
    /// double nearest it).
    Float(FloatKind, u64),
    /// A pointer constant by its address: `null`, an `inttoptr` of a constant.
    Pointer(u128),
    Const(ConstantId),
    Caller(Operand),
}

/// `CallAnalyzer` and `InlineCostCallAnalyzer` (InlineCost.cpp:211-1250):
/// one analysis of one site.
struct Analyzer<'a> {
    site: &'a Site<'a>,
    params: InlineParams,
    context: &'a Context,
    callee: &'a Function,
    // CallAnalyzer state.
    simplified: IdMap<ValueId, Simple>,
    sroa_values: IdMap<ValueId, ValueId>,
    enabled_sroa: IdSet<ValueId>,
    offsets: IdMap<ValueId, (Operand, i64)>,
    dead_blocks: BTreeSet<u32>,
    known_successors: HashMap<u32, BlockId>,
    load_addrs: BTreeSet<Operand>,
    enable_load_elimination: bool,
    is_recursive_call: bool,
    exposes_returns_twice: bool,
    has_dynamic_alloca: bool,
    contains_noduplicate_call: bool,
    has_return: bool,
    has_indirect_br: bool,
    has_uninlineable_intrinsic: bool,
    inits_vararg: bool,
    allocated_size: u64,
    instructions: u64,
    vector_instructions: u64,
    /// D11: the target's code size of the callee's instructions that cost
    /// (the ones the walk did not fold), in `CostKind::CodeSize` units.
    size_units: i64,
    // InlineCostCallAnalyzer state.
    load_elimination_cost: i64,
    vector_bonus: i64,
    single_bb_bonus: i64,
    threshold: i64,
    static_bonus_applied: i64,
    /// `updateThreshold` raised the threshold for `inlinehint` at an `optsize`
    /// caller.
    hint_applied: bool,
    cost: i64,
    single_bb: bool,
    decided_by_threshold: bool,
    /// The analysis of an indirect call's known target inside another one
    /// (`onLoweredCall`, :732): the pin's verdict alone, no further boost.
    nested: bool,
    blocked_by_bound: bool,
    /// A loop's exit test compares against a bound that this site's arguments
    /// make constant: the copy knows its trip count (see
    /// `Tti::inline_hints_known_loop_bound`).
    loop_bound_known: bool,
    sroa_arg_costs: IdMap<ValueId, i64>,
}

impl<'a> Analyzer<'a> {
    fn new(
        site: &'a Site<'a>,
        params: InlineParams,
    ) -> Self {
        Self {
            site,
            params,
            context: &site.module.context,
            callee: site.callee,
            simplified: IdMap::new(),
            sroa_values: IdMap::new(),
            enabled_sroa: IdSet::new(),
            offsets: IdMap::new(),
            dead_blocks: BTreeSet::new(),
            known_successors: HashMap::default(),
            load_addrs: BTreeSet::new(),
            enable_load_elimination: true,
            is_recursive_call: false,
            exposes_returns_twice: false,
            has_dynamic_alloca: false,
            contains_noduplicate_call: false,
            has_return: false,
            has_indirect_br: false,
            has_uninlineable_intrinsic: false,
            inits_vararg: false,
            allocated_size: 0,
            instructions: 0,
            vector_instructions: 0,
            size_units: 0,
            load_elimination_cost: 0,
            vector_bonus: 0,
            single_bb_bonus: 0,
            threshold: params.default_threshold,
            static_bonus_applied: 0,
            hint_applied: false,
            cost: 0,
            single_bb: true,
            decided_by_threshold: false,
            nested: false,
            blocked_by_bound: false,
            loop_bound_known: false,
            sroa_arg_costs: IdMap::new(),
        }
    }

    /// `addCost` (:684): a capped `int`.
    fn add_cost(
        &mut self,
        increment: i64,
    ) {
        let increment = increment.clamp(i64::from(i32::MIN), i64::from(i32::MAX));
        self.cost = (self.cost + increment).clamp(i64::from(i32::MIN), i64::from(i32::MAX));
    }

    // ---- values -------------------------------------------------------

    /// `getDirectOrSimplifiedValue<Constant>` (:445): what an operand of the
    /// callee is, if a constant here.
    fn constant(
        &self,
        operand: Operand,
    ) -> Option<Simple> {
        match operand {
            Operand::Constant(id) => Some(match self.context.get(id).kind {
                ConstantKind::Int(bits) => match self.context.types.get(self.context.get(id).ty) {
                    Type::Int(width) => Simple::Int(*width, bits),
                    _ => Simple::Const(id),
                },
                ConstantKind::Null => Simple::Pointer(0),
                ConstantKind::Float(bits) => match self.context.types.get(self.context.get(id).ty) {
                    Type::Float(kind) => Simple::Float(*kind, bits),
                    _ => Simple::Const(id),
                },
                _ => Simple::Const(id),
            }),
            Operand::Value(value) => match self.simplified.get(&value) {
                Some(Simple::Int(width, bits)) => Some(Simple::Int(*width, *bits)),
                Some(Simple::Float(kind, bits)) => Some(Simple::Float(*kind, *bits)),
                Some(Simple::Pointer(bits)) => Some(Simple::Pointer(*bits)),
                Some(Simple::Const(id)) => Some(Simple::Const(*id)),
                _ => None,
            },
            Operand::Block(_) => None,
        }
    }

    fn constant_int(
        &self,
        operand: Operand,
    ) -> Option<(u32, u128)> {
        match self.constant(operand)? {
            Simple::Int(width, bits) => Some((width, bits)),
            _ => None,
        }
    }

    /// `getSROAArgForValueOrNull` (:437).
    fn sroa_arg(
        &self,
        operand: Operand,
    ) -> Option<ValueId> {
        let Operand::Value(value) = operand else { return None };
        let alloca = *self.sroa_values.get(&value)?;
        self.enabled_sroa.contains(&alloca).then_some(alloca)
    }

    /// `disableSROAForArg` (:1476).
    fn disable_sroa_for(
        &mut self,
        alloca: ValueId,
    ) {
        // onDisableSROA (:689)
        if let Some(saved) = self.sroa_arg_costs.remove(&alloca) {
            self.add_cost(saved);
        }
        self.enabled_sroa.remove(&alloca);
        self.disable_load_elimination();
    }

    /// `disableSROA` (:1515).
    fn disable_sroa(
        &mut self,
        operand: Operand,
    ) {
        if let Some(alloca) = self.sroa_arg(operand) {
            self.disable_sroa_for(alloca);
        }
    }

    /// `disableLoadElimination` (:1521).
    fn disable_load_elimination(&mut self) {
        if self.enable_load_elimination {
            // onDisableLoadElimination (:699)
            let saved = self.load_elimination_cost;
            self.add_cost(saved);
            self.load_elimination_cost = 0;
            self.enable_load_elimination = false;
        }
    }

    /// `handleSROA` (:371).
    fn handle_sroa(
        &mut self,
        operand: Operand,
        do_not_disable: bool,
    ) -> bool {
        if let Some(alloca) = self.sroa_arg(operand) {
            if do_not_disable {
                // onAggregateSROAUse (:845)
                if let Some(saved) = self.sroa_arg_costs.get_mut(&alloca) {
                    *saved += INSTR_COST;
                }
                return true;
            }
            self.disable_sroa_for(alloca);
        }
        false
    }

    /// `isGEPFree` (:1562) over the generic TTI's `getGEPCost`
    /// (TargetTransformInfoImpl.h:1348, D2): the address folds into its uses
    /// where the generic `isLegalAddressingMode` takes it: no global base, no
    /// constant offset, at most one variable index and that of stride 1.
    fn gep_free(
        &self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst);
        let Opcode::GetElementPtr { source } = &operation.opcode else { return false };
        let global_base = matches!(
            operation.operands[0],
            Operand::Constant(id) if matches!(self.context.get(id).kind, ConstantKind::Global(_))
        );
        let indices: Vec<Option<i128>> = operation.operands[1..]
            .iter()
            .map(|one| self.constant_int(*one).map(|(width, bits)| signed(width, bits)))
            .collect();
        if indices.is_empty() {
            return !global_base;
        }
        let (offset, variable) = self.site.layout.collect_offset(&self.context.types, *source, &indices);
        // The target's `isLegalAddressingMode` (the base is a register unless
        // it is a global), else the generic one: no global, no offset,
        // scale 0 or 1.
        let legal = |scale: i64| match self.site.tti {
            // A scaled index with instructions of its own is not free.
            Some(tti) => {
                (scale <= 1 || tti.scaled_index_insns() == 0)
                    && tti.is_legal_addressing_mode(global_base, offset as i64, !global_base, scale)
            }
            None => !global_base && offset == 0 && scale <= 1,
        };
        match variable[..] {
            [] => legal(0),
            [(_, scale)] => legal(scale as i64),
            _ => false,
        }
    }

    /// `accumulateGEPOffset` (:1532): the GEP's constant offset, or none.
    fn gep_offset(
        &self,
        inst: InstId,
    ) -> Option<i64> {
        let operation = self.callee.instruction(inst);
        let Opcode::GetElementPtr { source } = &operation.opcode else { return None };
        let indices: Vec<Option<i128>> = operation.operands[1..]
            .iter()
            .map(|one| self.constant_int(*one).map(|(width, bits)| signed(width, bits)))
            .collect();
        if indices.iter().any(Option::is_none) {
            return None;
        }
        let (constant, _) = self.site.layout.collect_offset(&self.context.types, *source, &indices);
        Some(constant as i64)
    }

    /// `stripAndComputeInBoundsConstantOffsets` (:2786): the base of a caller
    /// pointer and its constant offset, if every step is an inbounds GEP.
    fn strip_offsets(
        &self,
        pointer: Operand,
    ) -> Option<(Operand, i64)> {
        let caller = self.site.caller;
        let mut at = pointer;
        let mut offset = 0_i64;
        let mut seen = IdSet::<ValueId>::new();
        loop {
            let Operand::Value(value) = at else { break };
            if !seen.insert(value) {
                break;
            }
            let ValueDef::Instruction(def) = caller.value(value).def else { break };
            let operation = caller.instruction(def);
            let Opcode::GetElementPtr { source } = &operation.opcode else { break };
            if !operation.flags.contains(llrm_mir::opcode::Flags::INBOUNDS) {
                return None;
            }
            let mut indices = Vec::new();
            for index in &operation.operands[1..] {
                let Operand::Constant(id) = index else { return None };
                let ConstantKind::Int(bits) = self.context.get(*id).kind else { return None };
                let Type::Int(width) = self.context.types.get(self.context.get(*id).ty) else { return None };
                indices.push(Some(signed(*width, bits)));
            }
            let (constant, _) = self.site.layout.collect_offset(&self.context.types, *source, &indices);
            offset += constant as i64;
            at = operation.operands[0];
        }
        Some((at, offset))
    }

    // ---- simplification ----------------------------------------------

    /// `simplifyInstruction` (:1820): fold the instruction when every operand
    /// is a constant here. D3: integers and `select`.
    fn simplify(
        &mut self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst);
        let Some(result) = operation.result else { return false };
        let mut operands = Vec::with_capacity(operation.operands.len());
        for operand in &operation.operands {
            match operand {
                Operand::Block(_) => operands.push(None),
                other => match self.constant(*other) {
                    Some(one) => operands.push(Some(one)),
                    None => return false,
                },
            }
        }
        let width_of = |ty| match self.context.types.get(ty) {
            Type::Int(width) => Some(*width),
            _ => None,
        };
        let int = |at: usize| match operands.get(at).copied().flatten() {
            Some(Simple::Int(width, bits)) => Some((width, bits)),
            _ => None,
        };
        let float = |at: usize| match operands.get(at).copied().flatten() {
            Some(Simple::Float(kind, bits)) => Some((kind, bits)),
            _ => None,
        };
        let folded = match &operation.opcode {
            Opcode::Binary(op) => {
                if let (Some((kind, a)), Some((_, b))) = (float(0), float(1)) {
                    fold_float(*op, kind, a, b).map(|bits| Simple::Float(kind, bits))
                } else {
                    let (width, a) = int(0).unwrap_or((0, 0));
                    let (_, b) = int(1).unwrap_or((0, 0));
                    if int(0).is_none() || int(1).is_none() {
                        return false;
                    }
                    fold_binary(*op, width, a, b).map(|bits| Simple::Int(width, bits))
                }
            }
            Opcode::FNeg => float(0).map(|(kind, bits)| Simple::Float(kind, negated(kind, bits))),
            Opcode::ICmp(predicate) => match (int(0), int(1)) {
                (Some((width, a)), Some((_, b))) => Some(Simple::Int(1, u128::from(compare(*predicate, width, a, b)))),
                _ => None,
            },
            Opcode::FCmp(predicate) => match (float(0), float(1)) {
                (Some((kind, a)), Some((_, b))) => {
                    Some(Simple::Int(1, u128::from(compare_float(*predicate, kind, a, b))))
                }
                _ => None,
            },
            Opcode::Cast(op) => {
                let to = width_of(operation.ty);
                let to_float = match self.context.types.get(operation.ty) {
                    Type::Float(kind) => Some(*kind),
                    _ => None,
                };
                let null = match operands.first().copied().flatten() {
                    Some(Simple::Pointer(bits)) => Some(bits),
                    _ => None,
                };
                match (op, int(0), float(0), to, to_float) {
                    (CastOp::PtrToInt, _, _, Some(to), _) if null.is_some() => {
                        Some(Simple::Int(to, mask(to, null.unwrap_or(0))))
                    }
                    (CastOp::Trunc, Some((_, bits)), _, Some(to), _) => Some(Simple::Int(to, mask(to, bits))),
                    (CastOp::ZExt, Some((_, bits)), _, Some(to), _) => Some(Simple::Int(to, bits)),
                    (CastOp::IntToPtr, Some((_, bits)), _, _, _) => Some(Simple::Pointer(bits)),
                    (CastOp::SExt, Some((from, bits)), _, Some(to), _) => {
                        Some(Simple::Int(to, mask(to, signed(from, bits) as u128)))
                    }
                    (CastOp::SIToFP, Some((from, bits)), _, _, Some(kind)) => {
                        Some(Simple::Float(kind, float_of_integer(kind, signed(from, bits))))
                    }
                    (CastOp::UIToFP, Some((_, bits)), _, _, Some(kind)) => {
                        i128::try_from(bits).ok().map(|value| Simple::Float(kind, float_of_integer(kind, value)))
                    }
                    (CastOp::FPToSI | CastOp::FPToUI, _, Some((kind, bits)), Some(to), _) => {
                        integer_of_float(kind, bits, to, matches!(op, CastOp::FPToSI)).map(|bits| Simple::Int(to, bits))
                    }
                    (CastOp::FPTrunc | CastOp::FPExt, _, Some((from, bits)), _, Some(kind)) => {
                        Some(Simple::Float(kind, converted_float(from, bits, kind)))
                    }
                    _ => None,
                }
            }
            Opcode::Select => match int(0) {
                Some((_, cond)) => operands[if cond & 1 == 1 { 1 } else { 2 }],
                None => None,
            },
            _ => None,
        };
        match folded {
            Some(one) => {
                self.simplified.insert(result, one);
                true
            }
            None => false,
        }
    }

    // ---- the walk -----------------------------------------------------

    /// `TTI.getInstructionCost(I, TCK_SizeAndLatency) == TCC_Free` for the
    /// generic target (TargetTransformInfoImpl.h:1464-1700, D2).
    fn free_instruction(
        &self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst);
        let layout = self.site.layout;
        let types = &self.context.types;
        match &operation.opcode {
            Opcode::Freeze | Opcode::ExtractValue(_) => true,
            Opcode::GetElementPtr { .. } => self.gep_free(inst),
            Opcode::Cast(op) if self.site.tti.is_some() => {
                // The target's own price: free when it says 0 under
                // `TCK_SizeAndLatency` (a type it does not model is not free).
                let from = self.operand_type(operation.operands[0]);
                let kind = match op {
                    CastOp::Trunc => Some(CastKind::Trunc),
                    CastOp::ZExt => Some(CastKind::ZExt),
                    CastOp::SExt => Some(CastKind::SExt),
                    CastOp::FPTrunc => Some(CastKind::FPTrunc),
                    CastOp::FPExt => Some(CastKind::FPExt),
                    CastOp::FPToUI => Some(CastKind::FPToUI),
                    CastOp::FPToSI => Some(CastKind::FPToSI),
                    CastOp::UIToFP => Some(CastKind::UIToFP),
                    CastOp::SIToFP => Some(CastKind::SIToFP),
                    CastOp::PtrToInt => Some(CastKind::PtrToInt),
                    CastOp::IntToPtr => Some(CastKind::IntToPtr),
                    CastOp::BitCast => Some(CastKind::BitCast),
                    CastOp::FPRound | CastOp::AddrSpaceCast => None,
                };
                match (self.site.tti, kind, from.and_then(|ty| Ty::of(types, ty)), Ty::of(types, operation.ty)) {
                    (Some(tti), Some(kind), Some(src), Some(dst)) => {
                        let cost = tti.cast_cost(kind, dst, src, CostKind::SizeAndLatency);
                        // BasicTTIImpl.h:1298-1311: the extension of a load
                        // (a volatile one too: the pin's `opt` prices the
                        // `sext` of `load volatile i16` at none, 50 for
                        // parity/algebra's `bench_algebra` where ours read 70).
                        let of_load = match operation.operands[0] {
                            Operand::Value(value) => match self.callee.value(value).def {
                                llrm_mir::module::ValueDef::Instruction(def) => {
                                    matches!(self.callee.instruction(def).opcode, Opcode::Load { .. })
                                }
                                llrm_mir::module::ValueDef::Argument(_) => false,
                            },
                            _ => false,
                        };
                        (cost.valid && cost.value == 0) || (of_load && tti.ext_load_free(kind, dst, src))
                    }
                    _ => false,
                }
            }
            Opcode::Cast(op) => {
                let from = self.operand_type(operation.operands[0]);
                let (source, target) = (
                    from.map_or(0, |ty| layout.size_bits(types, ty)) as u32,
                    layout.size_bits(types, operation.ty) as u32,
                );
                match op {
                    CastOp::IntToPtr => layout.legal_integer(source) && source <= self.pointer_bits_of(operation.ty),
                    CastOp::PtrToInt => {
                        layout.legal_integer(target) && from.is_some_and(|ty| target >= self.pointer_bits_of(ty))
                    }
                    CastOp::BitCast => {
                        from == Some(operation.ty)
                            || (matches!(types.get(operation.ty), Type::Pointer(_))
                                && from.is_some_and(|ty| matches!(types.get(ty), Type::Pointer(_))))
                    }
                    CastOp::Trunc => layout.legal_integer(target),
                    _ => false,
                }
            }
            Opcode::Call(_) | Opcode::Invoke(_) => {
                let target = llrm_mir::memory::callee(self.context, self.callee, inst);
                target.is_some_and(|one| free_intrinsic(self.site.module.global(one).name.as_deref()))
            }
            _ => false,
        }
    }

    /// The bits of a pointer of type `ty`: its address space's.
    fn pointer_bits_of(
        &self,
        ty: llrm_mir::types::TypeId,
    ) -> u32 {
        match self.context.types.get(ty) {
            Type::Pointer(space) => self.site.layout.pointer(*space).bits as u32,
            _ => 0,
        }
    }

    /// The type of an operand of the callee.
    fn operand_type(
        &self,
        operand: Operand,
    ) -> Option<llrm_mir::types::TypeId> {
        match operand {
            Operand::Value(value) => Some(self.callee.value(value).ty),
            Operand::Constant(id) => Some(self.context.get(id).ty),
            Operand::Block(_) => None,
        }
    }

    /// `visitInstruction` (:2722): free to the TTI, or SROA is lost through
    /// every operand.
    fn visit_default(
        &mut self,
        inst: InstId,
    ) -> bool {
        if self.free_instruction(inst) {
            return true;
        }
        let operands = self.callee.instruction(inst).operands.clone();
        for operand in operands {
            self.disable_sroa(operand);
        }
        false
    }

    /// `Base::visit(&I)` for the instruction: whether it cost nothing.
    fn visit(
        &mut self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst).clone();
        match &operation.opcode {
            Opcode::Alloca { .. } => self.visit_alloca(inst),
            Opcode::Phi => self.visit_phi(inst),
            Opcode::GetElementPtr { .. } => self.visit_gep(inst),
            Opcode::Cast(CastOp::BitCast) => self.visit_bitcast(inst),
            Opcode::Cast(CastOp::PtrToInt) => self.visit_ptr_to_int(inst),
            Opcode::Cast(CastOp::IntToPtr) => self.visit_int_to_ptr(inst),
            Opcode::Cast(_) => self.visit_cast(inst),
            Opcode::ICmp(_) | Opcode::FCmp(_) => self.visit_cmp(inst),
            Opcode::Binary(BinaryOp::Sub) => self.visit_sub(inst),
            Opcode::Binary(_) => self.visit_binary(inst),
            Opcode::FNeg => self.visit_fneg(inst),
            Opcode::Load { volatile, .. } => self.visit_load(inst, *volatile),
            Opcode::Store { volatile, .. } => self.visit_store(inst, *volatile),
            // `LoadInst` and `StoreInst` that are not simple,
            // then `visitInstruction`.
            Opcode::Atomic(info) => match info.kind {
                AtomicKind::Load => self.visit_load(inst, true),
                AtomicKind::Store => self.visit_store(inst, true),
                _ => self.visit_default(inst),
            },
            Opcode::ExtractValue(_) | Opcode::InsertValue(_) => self.visit_aggregate(inst),
            Opcode::Call(_) | Opcode::Invoke(_) => self.visit_call(inst),
            Opcode::Ret => {
                let free = !self.has_return;
                self.has_return = true;
                free
            }
            Opcode::Br => {
                if operation.operands.len() == 1 {
                    return true;
                }
                self.constant_int(operation.operands[0]).is_some()
            }
            Opcode::Select => self.visit_select(inst),
            Opcode::Switch => self.visit_switch(inst),
            // `visitIndirectBrInst`: costs like any instruction, and the
            // callee is noted as holding one.
            Opcode::IndirectBr => {
                self.has_indirect_br = true;
                false
            }
            Opcode::Resume => false,
            Opcode::Unreachable => true,
            // CallAnalyzer has no visitor for the lane
            // operations: `visitInstruction`.
            Opcode::LandingPad { .. }
            | Opcode::Freeze
            | Opcode::VaArg
            | Opcode::ExtractElement
            | Opcode::InsertElement
            | Opcode::ShuffleVector(_) => self.visit_default(inst),
        }
    }

    /// `visitAlloca` (:1575).
    fn visit_alloca(
        &mut self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst);
        let Opcode::Alloca { allocated, .. } = &operation.opcode else { return false };
        let base = self.site.layout.alloc_size(&self.context.types, *allocated);
        // The array size operand, when written.
        if let Some(count) = operation.operands.first() {
            if let Some((_, size)) = self.constant_int(*count) {
                self.allocated_size = (size as u64).saturating_mul(base).saturating_add(self.allocated_size);
                if self.allocated_size > MAX_SIMPLIFIED_DYNAMIC_ALLOCA_TO_INLINE {
                    self.has_dynamic_alloca = true;
                }
                return false;
            }
        }
        let is_static = match operation.operands.first() {
            None => true,
            Some(count) => matches!(count, Operand::Constant(_)),
        } && self.in_entry_block(inst);
        if is_static {
            self.allocated_size = self.allocated_size.saturating_add(base);
        } else {
            self.has_dynamic_alloca = true;
        }
        false
    }

    fn in_entry_block(
        &self,
        inst: InstId,
    ) -> bool {
        self.callee.layout().first().is_some_and(|&entry| self.callee.parent(inst) == Some(entry))
    }

    /// `visitPHI` (:1618).
    fn visit_phi(
        &mut self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst).clone();
        let Some(result) = operation.result else { return true };
        let check_sroa = matches!(self.context.types.get(operation.ty), Type::Pointer(_));
        let home = self.callee.parent(inst);
        let mut first_constant: Option<Simple> = None;
        let mut first_pointer: Option<(Operand, i64)> = None;
        let mut first_value: Option<Operand> = None;
        for pair in operation.operands.chunks(2) {
            let (value, Operand::Block(predecessor)) = (pair[0], pair[1]) else { continue };
            if self.dead_blocks.contains(&predecessor.0) {
                continue;
            }
            if let Some(known) = self.known_successors.get(&predecessor.0)
                && Some(*known) != home
            {
                continue;
            }
            if value == Operand::Value(result) {
                continue;
            }
            let constant = self.constant(value);
            let pointer = if constant.is_none() && check_sroa {
                match value {
                    Operand::Value(v) => self.offsets.get(&v).copied(),
                    _ => None,
                }
            } else {
                None
            };
            if constant.is_none() && pointer.is_none() {
                return true;
            }
            if let Some(first) = first_constant {
                if constant == Some(first) {
                    continue;
                }
                return true;
            }
            if first_value.is_some() {
                if first_pointer == pointer {
                    continue;
                }
                return true;
            }
            if constant.is_some() {
                first_constant = constant;
                continue;
            }
            first_value = Some(value);
            first_pointer = pointer;
        }
        if let Some(one) = first_constant {
            self.simplified.insert(result, one);
            return true;
        }
        if let Some(pointer) = first_pointer {
            self.offsets.insert(result, pointer);
            if let Some(alloca) = first_value.and_then(|value| self.sroa_arg(value)) {
                self.sroa_values.insert(result, alloca);
            }
        }
        true
    }

    /// `visitGetElementPtr` (:1732).
    fn visit_gep(
        &mut self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst).clone();
        let Some(result) = operation.result else { return false };
        let sroa = self.sroa_arg(operation.operands[0]);
        let constant_indices = operation.operands[1..].iter().all(|one| self.constant(*one).is_some());
        // simplifyInstruction needs every operand constant, the base too.
        if self.simplify(inst) {
            return true;
        }
        let inbounds = operation.flags.contains(llrm_mir::opcode::Flags::INBOUNDS);
        let folded = inbounds && self.can_fold_inbounds_gep(inst, result);
        if folded || constant_indices {
            if let Some(alloca) = sroa {
                self.sroa_values.insert(result, alloca);
            }
            return true;
        }
        if let Some(alloca) = sroa {
            self.disable_sroa_for(alloca);
        }
        self.gep_free(inst)
    }

    /// `canFoldInboundsGEP` (:1714).
    fn can_fold_inbounds_gep(
        &mut self,
        inst: InstId,
        result: ValueId,
    ) -> bool {
        let base = self.callee.instruction(inst).operands[0];
        let Operand::Value(pointer) = base else { return false };
        let Some((root, offset)) = self.offsets.get(&pointer).copied() else { return false };
        let Some(add) = self.gep_offset(inst) else { return false };
        self.offsets.insert(result, (root, offset + add));
        true
    }

    /// `visitBitCast` (:1867).
    fn visit_bitcast(
        &mut self,
        inst: InstId,
    ) -> bool {
        if self.simplify(inst) {
            return true;
        }
        let operation = self.callee.instruction(inst).clone();
        let Some(result) = operation.result else { return true };
        if let Operand::Value(source) = operation.operands[0]
            && let Some(pointer) = self.offsets.get(&source).copied()
        {
            self.offsets.insert(result, pointer);
        }
        if let Some(alloca) = self.sroa_arg(operation.operands[0]) {
            self.sroa_values.insert(result, alloca);
        }
        true
    }

    /// `visitPtrToInt` (:1887).
    fn visit_ptr_to_int(
        &mut self,
        inst: InstId,
    ) -> bool {
        if self.simplify(inst) {
            return true;
        }
        let operation = self.callee.instruction(inst).clone();
        let Some(result) = operation.result else { return true };
        let width = match self.context.types.get(operation.ty) {
            Type::Int(width) => *width,
            _ => 0,
        };
        let source_bits = self.operand_type(operation.operands[0]).map_or(0, |ty| self.pointer_bits_of(ty));
        if width == source_bits {
            if let Operand::Value(source) = operation.operands[0]
                && let Some(pointer) = self.offsets.get(&source).copied()
            {
                self.offsets.insert(result, pointer);
            }
        }
        if let Some(alloca) = self.sroa_arg(operation.operands[0]) {
            self.sroa_values.insert(result, alloca);
        }
        self.free_instruction(inst)
    }

    /// `visitIntToPtr` (:1917).
    fn visit_int_to_ptr(
        &mut self,
        inst: InstId,
    ) -> bool {
        if self.simplify(inst) {
            return true;
        }
        let operation = self.callee.instruction(inst).clone();
        let Some(result) = operation.result else { return true };
        let source = operation.operands[0];
        if let Operand::Value(value) = source
            && let Some(pointer) = self.offsets.get(&value).copied()
        {
            self.offsets.insert(result, pointer);
        }
        if let Some(alloca) = self.sroa_arg(source) {
            self.sroa_values.insert(result, alloca);
        }
        self.free_instruction(inst)
    }

    /// `visitCastInst` (:1940).
    fn visit_cast(
        &mut self,
        inst: InstId,
    ) -> bool {
        if self.simplify(inst) {
            return true;
        }
        let operation = self.callee.instruction(inst).clone();
        self.disable_sroa(operation.operands[0]);
        // D2: a floating-point cast is a library call on a target with no FPU.
        if matches!(
            operation.opcode,
            Opcode::Cast(
                CastOp::FPTrunc | CastOp::FPExt | CastOp::UIToFP | CastOp::SIToFP | CastOp::FPToUI | CastOp::FPToSI
            )
        ) && self.fp_expensive(operation.ty)
        {
            self.add_cost(CALL_PENALTY);
        }
        self.free_instruction(inst)
    }

    /// `getFPOpCost(ty) == TCC_Expensive` (D2): an FP type the target has no
    /// legal `FADD` on (`Tti::fp_op_expensive`); none: generic, legal.
    fn fp_expensive(
        &self,
        ty: llrm_mir::types::TypeId,
    ) -> bool {
        let Some(tti) = self.site.tti else { return false };
        Ty::of(&self.context.types, ty).is_some_and(|ty| tti.fp_op_expensive(ty))
    }

    /// `visitCmpInst` (:2206).
    fn visit_cmp(
        &mut self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst).clone();
        let (lhs, rhs) = (operation.operands[0], operation.operands[1]);
        if self.simplify(inst) {
            return true;
        }
        // D6: simplifyCmpInstForRecCall.
        if matches!(operation.opcode, Opcode::FCmp(_)) {
            return false;
        }
        let Some(result) = operation.result else { return false };
        if matches!(operation.opcode, Opcode::ICmp(_)) && !self.loop_bound_known {
            self.loop_bound_known = self.tests_a_loop_against_an_argument_bound(inst, lhs, rhs);
        }
        if let Operand::Value(left) = lhs
            && let Some((base, left_offset)) = self.offsets.get(&left).copied()
            && let Operand::Value(right) = rhs
            && let Some((other, right_offset)) = self.offsets.get(&right).copied()
            && base == other
            && let Opcode::ICmp(predicate) = operation.opcode
        {
            let bits = compare(predicate, 64, left_offset as u64 as u128, right_offset as u64 as u128);
            self.simplified.insert(result, Simple::Int(1, u128::from(bits)));
            return true;
        }
        let null_rhs = matches!(
            rhs,
            Operand::Constant(id) if matches!(self.context.get(id).kind, ConstantKind::Null)
        );
        if matches!(
            operation.opcode,
            Opcode::ICmp(IntPredicate::Eq | IntPredicate::Ne)
        ) && null_rhs {
            if self.known_non_null(lhs) {
                let not_equal = matches!(operation.opcode, Opcode::ICmp(IntPredicate::Ne));
                self.simplified.insert(result, Simple::Int(1, u128::from(not_equal)));
                return true;
            }
        }
        self.handle_sroa(lhs, null_rhs)
    }

    /// Whether the compare `inst` ends a loop trip (it sits in a loop header or
    /// in a block that branches back to one) and one side is a value this
    /// site's arguments made constant while the other is not.
    fn tests_a_loop_against_an_argument_bound(
        &self,
        inst: InstId,
        lhs: Operand,
        rhs: Operand,
    ) -> bool {
        let from_arguments =
            |operand: Operand| matches!(operand, Operand::Value(_)) && self.constant(operand).is_some();
        if from_arguments(lhs) == from_arguments(rhs) || (self.constant(lhs).is_some() && self.constant(rhs).is_some())
        {
            return false;
        }
        // The copy folds only where the loop unrolls whole: a bound over the
        // pin's full-unroll threshold (`pin_full_unroll_threshold`, an
        // unrolled body of at least one instruction a trip) leaves the copy
        // as big as the callee (switch -O2: `bench_switch(2000)` kept beside
        // its call, +402 B for the same clocks).
        let bound = if from_arguments(lhs) { lhs } else { rhs };
        if let Some(Simple::Int(_, trips)) = self.constant(bound) {
            if trips > u128::from(crate::loopunrollpass::pin_full_unroll_threshold(3)) {
                return false;
            }
        }
        let Some(block) = self.callee.parent(inst) else { return false };
        let headers = loop_headers(self.callee);
        // the loop the compare ends: its own header, or the header it branches
        // to
        let header = if headers.contains(&block) {
            Some(block)
        } else {
            self.callee.successors(block).into_iter().find(|next| headers.contains(next))
        };
        // Only an innermost loop is copied out whole (`LoopFullUnrollPass`
        // takes a loop with no inner loop): the constant bound of an
        // outer loop leaves its copy as big as the callee (idiv_loop_os -O2:
        // `total(300)` kept beside the call, +128 B).
        let Some(body) = header.and_then(|header| innermost_body(self.callee, header, &headers)) else { return false };
        // The copy folds only where the loop's unrolled size is under the
        // threshold too: the units of one trip's body, as many times as the
        // bound (copy_runs -O2: `sum` inlined at two sites beside the calls).
        if let Some(Simple::Int(_, trips)) = self.constant(bound) {
            let trip: i64 = body
                .iter()
                .flat_map(|&block| self.callee.iter_block(BlockId(block)))
                .map(|inst| self.code_size_of(inst).max(0))
                .sum();
            if trips.saturating_mul(trip.max(1) as u128)
                > u128::from(crate::loopunrollpass::pin_full_unroll_threshold(3))
            {
                return false;
            }
        }
        true
    }

    /// `isKnownNonNullInCallee` (:1974).
    fn known_non_null(
        &self,
        operand: Operand,
    ) -> bool {
        if let Operand::Value(value) = operand {
            if let Some(index) = self.callee.parameters().iter().position(|one| *one == value) {
                let attrs = call_info(self.site.caller, self.site.call).and_then(|info| info.argument_attrs.get(index));
                if attrs.is_some_and(|attrs| has_flag(attrs, "nonnull")) {
                    return true;
                }
            }
            return self.sroa_values.contains_key(&value);
        }
        false
    }

    /// `visitSub` (:2262).
    fn visit_sub(
        &mut self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst).clone();
        if let (Operand::Value(left), Operand::Value(right)) = (operation.operands[0], operation.operands[1])
            && let Some((base, a)) = self.offsets.get(&left).copied()
            && let Some((other, b)) = self.offsets.get(&right).copied()
            && base == other
            && let (Some(result), Type::Int(width)) = (operation.result, self.context.types.get(operation.ty))
        {
            self.simplified.insert(result, Simple::Int(*width, mask(*width, (a - b) as u128)));
            return true;
        }
        self.visit_binary(inst)
    }

    /// `visitBinaryOperator` (:2289).
    fn visit_binary(
        &mut self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst).clone();
        // simplifyBinOp also settles x+0, x*1: the identities with one
        // constant operand (D3).
        if self.simplify(inst) || self.identity(inst) {
            return true;
        }
        self.disable_sroa(operation.operands[0]);
        self.disable_sroa(operation.operands[1]);
        if matches!(self.context.types.get(operation.ty), Type::Float(_)) && self.fp_expensive(operation.ty) {
            self.add_cost(CALL_PENALTY);
        }
        false
    }

    /// The algebraic identities `simplifyBinOp` finds with one constant
    /// operand (D3): `x op 0`, `x * 1`, `x & -1`, `x * 0`, `x & 0`.
    fn identity(
        &mut self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst);
        let Opcode::Binary(op) = operation.opcode else { return false };
        let Some(result) = operation.result else { return false };
        let (a, b) = (self.constant_int(operation.operands[0]), self.constant_int(operation.operands[1]));
        let Type::Int(width) = *self.context.types.get(operation.ty) else { return false };
        let all = mask(width, u128::MAX);
        let is = |one: Option<(u32, u128)>, value: u128| one.is_some_and(|(_, bits)| bits == value);
        let zero_result = match op {
            BinaryOp::Mul | BinaryOp::And => is(a, 0) || is(b, 0),
            _ => false,
        };
        if zero_result {
            self.simplified.insert(result, Simple::Int(width, 0));
            return true;
        }
        match op {
            BinaryOp::Add | BinaryOp::Or | BinaryOp::Xor => is(a, 0) || is(b, 0),
            BinaryOp::Sub | BinaryOp::Shl | BinaryOp::LShr | BinaryOp::AShr => is(b, 0),
            BinaryOp::Mul => is(a, 1) || is(b, 1),
            BinaryOp::And => is(a, all) || is(b, all),
            BinaryOp::UDiv | BinaryOp::SDiv => is(b, 1),
            _ => false,
        }
    }

    /// `visitFNeg` (:2324).
    fn visit_fneg(
        &mut self,
        inst: InstId,
    ) -> bool {
        let operand = self.callee.instruction(inst).operands[0];
        self.disable_sroa(operand);
        false
    }

    /// `visitLoad` (:2343).
    fn visit_load(
        &mut self,
        inst: InstId,
        volatile: bool,
    ) -> bool {
        let pointer = self.callee.instruction(inst).operands[0];
        if self.handle_sroa(pointer, !volatile) {
            return true;
        }
        if self.enable_load_elimination && !self.load_addrs.insert(pointer) && !volatile {
            // onLoadEliminationOpportunity (:1149)
            self.load_elimination_cost += INSTR_COST;
            return true;
        }
        self.add_cost(MEM_ACCESS_COST);
        false
    }

    /// `visitStore` (:2360).
    fn visit_store(
        &mut self,
        inst: InstId,
        volatile: bool,
    ) -> bool {
        let pointer = self.callee.instruction(inst).operands[1];
        if self.handle_sroa(pointer, !volatile) {
            return true;
        }
        self.disable_load_elimination();
        self.add_cost(MEM_ACCESS_COST);
        false
    }

    /// `visitExtractValue` / `visitInsertValue` (:2378, :2396).
    fn visit_aggregate(
        &mut self,
        inst: InstId,
    ) -> bool {
        if self.simplify(inst) {
            return true;
        }
        self.visit_default(inst)
    }

    /// `visitCallBase` (:2473).
    fn visit_call(
        &mut self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst).clone();
        let info = call_info(self.callee, inst).expect("a call").clone();
        let arguments = operation.operands.len().saturating_sub(1);
        if has_flag(&info.attrs, "returns_twice") && !has_flag(&self.callee.attrs, "returns_twice") {
            self.exposes_returns_twice = true;
            return false;
        }
        if matches!(operation.opcode, Opcode::Call(_)) && has_flag(&info.attrs, "noduplicate") {
            self.contains_noduplicate_call = true;
        }
        let direct = llrm_mir::memory::callee(self.context, self.callee, inst);
        // `getSimplifiedValue<Function>` (:2490): an indirect call through a
        // value this site makes a function of the call's type is a call of it.
        let target = direct.or_else(|| self.known_function(&operation, &info));
        let indirect = direct.is_none() && target.is_some();
        let Some(target) = target else {
            // Indirect: argument setup, the memory it may write.
            self.add_cost(arguments as i64 * INSTR_COST);
            if !only_reads_memory(&info) {
                self.disable_load_elimination();
            }
            return self.visit_default(inst);
        };
        // `F == Call.getCalledFunction()`: "This flag will fully abort the
        // analysis" unless the params allow a recursive call (:2481).
        if target == self.site.callee_id
            && (!self.params.allow_recursive_call
                || if self.peels_linear_recursion() {
                    // DEVIATE REC-9: gcc's bar for a copy of a small function;
                    // the rest is the peeling's own caps.
                    crate::inline::gcc_insns(self.callee) - 1 > crate::inline::MAX_INLINE_INSNS_AUTO
                } else {
                    crate::inline::gcc_work(self.callee) > self.params.recursive_callee_limit
                        || crate::inline::recursive_edge_growth(self.callee) > self.params.recursive_edge_growth
                })
        {
            self.is_recursive_call = true;
            return false;
        }
        // simplifyCallSite: D3, no library folding.
        let name = self.site.module.global(target).name.clone();
        // A declaration flagged `frame_bound` (the QB error-handler
        // registration): its effect belongs to the frame that runs it, so the
        // callee is not copied into another frame (the `returns_twice` rule of
        // `visitCallBase`, InlineCost.cpp:2473).
        if frame_bound(self.site.module, target) {
            self.has_uninlineable_intrinsic = true;
            return false;
        }
        if let Some(name) = name.as_deref().filter(|name| name.starts_with("llvm.")) {
            let family = |prefix: &str| name.starts_with(prefix);
            if family("llvm.load.relative") {
                self.add_cost(3 * INSTR_COST);
                return false;
            }
            if family("llvm.memset") || family("llvm.memcpy") || family("llvm.memmove") {
                self.disable_load_elimination();
                return false;
            }
            if family("llvm.icall.branch.funnel") || family("llvm.localescape") {
                self.has_uninlineable_intrinsic = true;
                return false;
            }
            if family("llvm.va_start") {
                self.inits_vararg = true;
                return false;
            }
            if family("llvm.launder.invariant.group") {
                if let Some(alloca) = self.sroa_arg(operation.operands[0])
                    && let Some(result) = operation.result
                {
                    self.sroa_values.insert(result, alloca);
                }
                return true;
            }
            if family("llvm.is.constant") {
                if let Some(result) = operation.result {
                    let known = self.constant(operation.operands[0]).is_some();
                    self.simplified.insert(result, Simple::Int(1, u128::from(known)));
                }
                return true;
            }
            if !only_reads_memory(&info) && !free_intrinsic(Some(name)) {
                self.disable_load_elimination();
            }
            return self.visit_default(inst);
        }
        if lowered_to_call(self.site.module, target) {
            // onLoweredCall (:732).
            self.add_cost(arguments as i64 * INSTR_COST);
            if indirect && !self.nested {
                let bonus = self.indirect_call_bonus(inst, target);
                self.add_cost(-bonus);
            } else {
                self.add_cost(CALL_PENALTY);
            }
        }
        let target_reads_only = indirect
            && matches!(
                &self.site.module.global(target).kind,
                GlobalKind::Function(function) if !llrm_mir::memory::stated(&function.attrs).writes
            );
        if !(only_reads_memory(&info) || target_reads_only) {
            self.disable_load_elimination();
        }
        self.visit_default(inst)
    }

    /// The function an indirect call calls at this site: its callee operand is
    /// a function constant here, of the call's type.
    fn known_function(
        &self,
        operation: &llrm_mir::module::Instruction,
        info: &CallInfo,
    ) -> Option<GlobalId> {
        let Some(Simple::Const(id)) = self.constant(*operation.operands.last()?) else { return None };
        let ConstantKind::Global(global) = self.context.get(id).kind else { return None };
        match &self.site.module.global(global).kind {
            GlobalKind::Function(function) if function.ty == info.function_type => Some(global),
            _ => None,
        }
    }

    /// `onLoweredCall`'s indirect branch (:741): pretend to inline the known
    /// target into this call with `IndirectCallThreshold` as the threshold;
    /// what that leaves of the threshold, never below zero, comes off the cost.
    fn indirect_call_bonus(
        &self,
        inst: InstId,
        target: GlobalId,
    ) -> i64 {
        let module = self.site.module;
        let GlobalKind::Function(function) = &module.global(target).kind else { return 0 };
        let frequencies = caller_frequencies(module, self.site.layout, self.callee);
        let block = self.callee.parent(inst);
        let site = Site {
            module,
            layout: self.site.layout,
            caller: self.callee,
            caller_id: self.site.callee_id,
            call: inst,
            callee: function,
            callee_id: target,
            // The call is indirect: no sole call to a local function.
            sole_call_to_local: false,
            callee_calls: 0,
            callee_dies: false,
            caller_recursive: false,
            callee_linear_recursive: false,
            caller_size: self.site.caller_size,
            relative_frequency: block.and_then(|block| relative_to_entry(&frequencies, block)),
            cold_frequency: block.and_then(|block| cold_relative_to_entry(&frequencies, block)),
            entry_weight: None,
            planned: None,
            tti: self.site.tti,
        };
        let params = InlineParams { default_threshold: INDIRECT_CALL_THRESHOLD, ..self.params };
        let mut nested = Analyzer::new(&site, params);
        nested.nested = true;
        if nested.analyze().is_ok() && !nested.verdict_is_over_threshold() {
            (nested.threshold - nested.cost).max(0)
        } else {
            0
        }
    }

    /// `visitSelectInst` (:2585).
    fn visit_select(
        &mut self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst).clone();
        let Some(result) = operation.result else { return false };
        let check_sroa = matches!(self.context.types.get(operation.ty), Type::Pointer(_));
        let (condition, yes, no) = (operation.operands[0], operation.operands[1], operation.operands[2]);
        let (yes_constant, no_constant) = (self.constant(yes), self.constant(no));
        let condition_constant = self.constant_int(condition);
        let Some((_, condition_bits)) = condition_constant else {
            if yes_constant.is_some() && yes_constant == no_constant {
                self.simplified.insert(result, yes_constant.expect("some"));
                return true;
            }
            if !check_sroa {
                return self.visit_default(inst);
            }
            let (a, b) = (self.pointer_of(yes), self.pointer_of(no));
            if a.is_some() && a == b {
                self.offsets.insert(result, a.expect("some"));
                if let Some(alloca) = self.sroa_arg(yes) {
                    self.sroa_values.insert(result, alloca);
                }
                return true;
            }
            return self.visit_default(inst);
        };
        let selected = if condition_bits & 1 == 1 { yes } else { no };
        if let Some(one) = self.constant(selected) {
            self.simplified.insert(result, one);
            return true;
        }
        if !check_sroa {
            return true;
        }
        if let Some(pointer) = self.pointer_of(selected) {
            self.offsets.insert(result, pointer);
            if let Some(alloca) = self.sroa_arg(selected) {
                self.sroa_values.insert(result, alloca);
            }
        }
        true
    }

    fn pointer_of(
        &self,
        operand: Operand,
    ) -> Option<(Operand, i64)> {
        match operand {
            Operand::Value(value) => self.offsets.get(&value).copied(),
            _ => None,
        }
    }

    /// `visitSwitchInst` (:2657) with `onFinalizeSwitch` (:762).
    fn visit_switch(
        &mut self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst).clone();
        if self.constant_int(operation.operands[0]).is_some() {
            return true;
        }
        let cases: Vec<i128> = operation.operands[2..]
            .chunks(2)
            .filter_map(|pair| match pair[0] {
                Operand::Constant(id) => {
                    match (&self.context.get(id).kind, self.context.types.get(self.context.get(id).ty)) {
                        (ConstantKind::Int(bits), Type::Int(width)) => Some(signed(*width, *bits)),
                        _ => None,
                    }
                }
                _ => None,
            })
            .collect();
        let for_size = self.site.caller_size != CallerSize::Speed;
        let index_bits = self.site.layout.pointer(0).bits;
        let (clusters, table) = match self.site.tti {
            Some(tti) => tti.estimated_number_of_case_clusters(&cases, index_bits, for_size),
            None if self.params.tti == Tti::Generic => (cases.len() as u64, 0),
            None => llrm_mir::tti::basic_case_clusters(&cases, index_bits, for_size),
        };
        let default_unreachable = match operation.operands[1] {
            Operand::Block(default) => self
                .callee
                .terminator(default)
                .is_some_and(|last| matches!(self.callee.instruction(last).opcode, Opcode::Unreachable)),
            _ => false,
        };
        let unreachable = i64::from(default_unreachable);
        if table > 0 {
            if !default_unreachable {
                self.add_cost(2 * INSTR_COST);
            }
            self.add_cost(table as i64 * INSTR_COST + 2 * INSTR_COST);
        } else if clusters <= 3 {
            self.add_cost((clusters as i64 - unreachable) * 2 * INSTR_COST);
        } else {
            let compares = 3 * clusters as i64 / 2 - 1;
            self.add_cost(compares * 2 * INSTR_COST);
        }
        if let Some(tti) = self.site.tti {
            let view = tti.inline_size_view();
            self.size_units += view.as_deref().unwrap_or(tti).switch_code_size(clusters, table);
        }
        false
    }

    // ---- the analysis ---------------------------------------------------

    /// `findDeadBlocks` (:2876).
    fn find_dead_blocks(
        &mut self,
        current: BlockId,
        next: BlockId,
    ) {
        let callee = self.callee;
        let edge_dead = |dead: &BTreeSet<u32>, known: &HashMap<u32, BlockId>, from: BlockId, to: BlockId| {
            dead.contains(&from.0) || known.get(&from.0).is_some_and(|one| *one != to)
        };
        let newly_dead = |dead: &BTreeSet<u32>, known: &HashMap<u32, BlockId>, block: BlockId| {
            !dead.contains(&block.0)
                && callee.predecessors(block).iter().all(|&from| edge_dead(dead, known, from, block))
        };
        for successor in callee.successors(current) {
            if successor == next || !newly_dead(&self.dead_blocks, &self.known_successors, successor) {
                continue;
            }
            let mut pending = vec![successor];
            while let Some(dead) = pending.pop() {
                if self.dead_blocks.insert(dead.0) {
                    for follower in callee.successors(dead) {
                        if newly_dead(&self.dead_blocks, &self.known_successors, follower) {
                            pending.push(follower);
                        }
                    }
                }
            }
        }
    }

    /// DEVIATE D11 (size units only): a load of a constant global at a constant
    /// address is no code in the copy. The pin's `visitLoad` prices it
    /// (`CallAnalyzer` does not fold loads), but `simplifyLoadInst`
    /// (`ConstantFoldLoadFromConstPtr`) removes it right after the inline, so
    /// the size guard must not count it: `control(cw)`'s `modes[cw >> 10 & 3]`
    /// is a constant once `cw` is.
    fn load_folds_after_inlining(
        &self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst);
        let Opcode::Load { volatile: false, .. } = operation.opcode else { return false };
        let layout = self.site.layout;
        let globals = &self.site.module.globals;
        // The address: a constant, or constant-index geps down to a global.
        let mut at = operation.operands[0];
        let mut offset = 0_i64;
        while let Operand::Value(value) = at {
            let llrm_mir::module::ValueDef::Instruction(def) = self.callee.value(value).def else { return false };
            let Some(step) = self.gep_offset(def) else { return false };
            offset += step;
            at = self.callee.instruction(def).operands[0];
        }
        let Operand::Constant(object) = at else { return false };
        llrm_mir::constantfolding::constant_fold_load_from_global_object(
            self.context,
            layout,
            globals,
            object,
            Some(offset),
            operation.ty,
        )
        .is_some()
    }

    /// `shouldStop` (:1138).
    fn should_stop(&mut self) -> bool {
        if self.params.compute_full_inline_cost || self.cost < self.threshold {
            return false;
        }
        self.decided_by_threshold = true;
        true
    }

    /// `analyzeBlock` (:2745).
    fn analyze_block(
        &mut self,
        block: BlockId,
    ) -> Result<(), String> {
        for inst in self.callee.iter_block(block) {
            // D5: no ephemeral values; a debug intrinsic costs nothing and is
            // not counted (:2750).
            if let Some(target) = llrm_mir::memory::callee(self.context, self.callee, inst)
                && self.site.module.global(target).name.as_deref().is_some_and(|name| name.starts_with("llvm.dbg."))
            {
                continue;
            }
            let before = self.cost;
            self.instructions += 1;
            if matches!(
                self.context.types.get(self.callee.instruction(inst).ty),
                Type::Vector { .. }
            ) {
                self.vector_instructions += 1;
            }
            if !self.visit(inst) {
                // onMissedSimplification (:835)
                self.add_cost(INSTR_COST);
                if !self.load_folds_after_inlining(inst) {
                    self.size_units += self.code_size_of(inst);
                }
            } else if self.free_but_encoded(inst) {
                self.size_units += self.code_size_of(inst);
            }
            if llrm_support::env_flag!("LLRM_EXP_INLINETRACE") {
                eprintln!(
                    "[inlinetrace] {} {} {}",
                    self.site.module.global(self.site.callee_id).name.as_deref().unwrap_or("?"),
                    match llrm_mir::memory::callee(self.context, self.callee, inst) {
                        Some(target) => format!(
                            "call:{}",
                            self.site.module.global(target).name.as_deref().unwrap_or("?").trim_matches('"')
                        ),
                        None => self.callee.instruction(inst).opcode.mnemonic().to_owned(),
                    },
                    self.cost - before
                );
            }
            if self.is_recursive_call {
                return Err("recursive".into());
            } else if self.exposes_returns_twice {
                return Err("exposes returns twice".into());
            } else if self.has_dynamic_alloca {
                return Err("dynamic alloca".into());
            } else if self.has_indirect_br {
                return Err("indirect branch".into());
            } else if self.has_uninlineable_intrinsic {
                return Err("uninlinable intrinsic".into());
            } else if self.inits_vararg {
                return Err("varargs".into());
            }
            if self.site.caller_recursive && self.allocated_size > TOTAL_ALLOCA_SIZE_RECURSIVE_CALLER {
                return Err("recursive and allocates too much stack space".into());
            }
            if self.should_stop() {
                return Err("Call site analysis is not favorable to inlining.".into());
            }
        }
        Ok(())
    }

    /// `updateThreshold` (:2073) and `onAnalysisStart` (:1153).
    fn start(&mut self) -> Result<(), String> {
        // updateThreshold
        let allow_growth = self.allow_size_growth();
        if !allow_growth {
            self.threshold = 0;
            // DEVIATE LASTCALL-NOGROWTH (gcc `-finline-functions-called-once`,
            // `Tti::inline_last_call_when_growth_barred`): the pin returns here
            // with no last-call bonus, so a static function called
            // once before a noreturn call stays a call; gcc inlines
            // it wherever the call is.
            if self.params.last_call_when_growth_barred
                && self.params.last_call_to_static
                && self.site.caller_size == CallerSize::OptSize
                && self.site.sole_call_to_local
            {
                self.add_cost(-LAST_CALL_TO_STATIC_BONUS);
                self.static_bonus_applied = LAST_CALL_TO_STATIC_BONUS;
            }
        } else {
            let mut single_bb_percent = 50;
            let mut vector_percent = VECTOR_BONUS_PERCENT;
            let mut last_call_bonus = if self.params.last_call_to_static { LAST_CALL_TO_STATIC_BONUS } else { 0 };
            let caller_size = self.site.caller_size;
            match caller_size {
                CallerSize::MinSize => {
                    self.threshold = self.threshold.min(self.params.opt_min_size_threshold);
                    single_bb_percent = 0;
                    vector_percent = 0;
                }
                CallerSize::OptSize => self.threshold = self.threshold.min(self.params.opt_size_threshold),
                CallerSize::Speed => {}
            }
            if caller_size != CallerSize::MinSize {
                let hint = if caller_size == CallerSize::OptSize {
                    self.params.opt_size_hint_threshold
                } else {
                    self.params.hint_threshold
                };
                if has_flag(&self.callee.attrs, "inlinehint") {
                    self.hint_applied = caller_size == CallerSize::OptSize && hint > self.threshold;
                    self.threshold = self.threshold.max(hint);
                }
                let frequency = self.site.relative_frequency;
                let locally_hot = self
                    .params
                    .locally_hot_callsite_threshold
                    .filter(|_| frequency.is_some_and(|ratio| ratio >= HOT_CALLSITE_REL_FREQ));
                if caller_size != CallerSize::OptSize && locally_hot.is_some() {
                    self.threshold = locally_hot.expect("some");
                } else if (if self.params.cold_site_ignores_sinks { self.site.cold_frequency } else { frequency })
                    .is_some_and(|ratio| ratio < COLD_CALLSITE_REL_FREQ / 100.0)
                {
                    single_bb_percent = 0;
                    vector_percent = 0;
                    if !(self.params.last_call_in_cold_site && caller_size == CallerSize::OptSize) {
                        last_call_bonus = 0;
                    }
                    self.threshold = self.threshold.min(self.params.cold_callsite_threshold);
                }
            }
            // adjustInliningThreshold and the multiplier: 0 and 1 (D2).
            self.single_bb_bonus = self.threshold * single_bb_percent / 100;
            self.vector_bonus = self.threshold * vector_percent / 100;
            if self.site.sole_call_to_local {
                self.add_cost(-last_call_bonus);
                self.static_bonus_applied = last_call_bonus;
            }
        }
        // onAnalysisStart
        self.threshold += self.single_bb_bonus + self.vector_bonus;
        let call_cost = callsite_cost(self.site);
        self.add_cost(-call_cost);
        if self.callee.calling_convention == COLD_CC {
            self.add_cost(COLDCC_PENALTY);
        }
        if self.cost >= self.threshold && !self.params.compute_full_inline_cost {
            return Err("high cost".into());
        }
        Ok(())
    }

    /// `allowSizeGrowth` (:1996).
    fn allow_size_growth(&self) -> bool {
        let caller = self.site.caller;
        let call = caller.instruction(self.site.call);
        let unreachable = |block: Option<BlockId>| {
            block
                .and_then(|one| caller.terminator(one))
                .is_some_and(|last| matches!(caller.instruction(last).opcode, Opcode::Unreachable))
        };
        match call.opcode {
            Opcode::Invoke(_) => match call.operands.iter().rev().find_map(|one| match one {
                Operand::Block(block) => Some(*block),
                _ => None,
            }) {
                // The normal destination is the first block operand.
                _ => {
                    let normal = call
                        .operands
                        .iter()
                        .find_map(
                            |one| match one {
                                Operand::Block(block) => Some(*block),
                                _ => None,
                            },
                        );
                    !unreachable(normal)
                }
            },
            _ => !unreachable(caller.parent(self.site.call)),
        }
    }

    /// `analyze` (:2916) and `finalizeAnalysis` (:1080).
    fn analyze(&mut self) -> Result<(), String> {
        if llrm_support::env_flag!("LLRM_EXP_INLINETRACE") {
            eprintln!(
                "[inlinetrace-start] {} <- {}",
                self.site.module.global(self.site.callee_id).name.as_deref().unwrap_or("?"),
                self.site.module.global(self.site.caller_id).name.as_deref().unwrap_or("?")
            );
            eprint!("{}", llrm_mir::print::body(self.context, self.callee));
        }
        self.start()?;
        if self.callee.layout().is_empty() {
            return Ok(());
        }
        // Arguments: simplified values, constant-offset pointers, SROA allocas.
        let call = self.site.caller.instruction(self.site.call);
        for (index, &parameter) in self.callee.parameters().iter().enumerate() {
            let Some(&argument) = call.operands.get(index) else { break };
            let known = match argument {
                Operand::Constant(_) => self.constant(argument).unwrap_or(Simple::Caller(argument)),
                other => Simple::Caller(other),
            };
            self.simplified.insert(parameter, known);
            // `stripAndComputeInBoundsConstantOffsets` (:2786) is of a pointer.
            let argument_type = match argument {
                Operand::Value(v) => Some(self.site.caller.value(v).ty),
                Operand::Constant(id) => Some(self.context.get(id).ty),
                Operand::Block(_) => None,
            };
            let pointer = argument_type.is_some_and(|ty| matches!(self.context.types.get(ty), Type::Pointer(_)));
            if pointer && let Some((base, offset)) = self.strip_offsets(argument) {
                {
                    self.offsets.insert(parameter, (base, offset));
                    if let Operand::Value(root) = base
                        && let ValueDef::Instruction(def) = self.site.caller.value(root).def
                        && matches!(
                            self.site.caller.instruction(def).opcode,
                            Opcode::Alloca { .. }
                        )
                    {
                        // onInitializeSROAArg (:837): getCallerAllocaCost is 0
                        // (D2).
                        self.sroa_values.insert(parameter, root);
                        self.enabled_sroa.insert(root);
                        self.sroa_arg_costs.insert(root, 0);
                    }
                }
            }
        }
        let entry = self.callee.layout()[0];
        let mut worklist = vec![entry];
        let mut queued = IdSet::<u32>::new();
        queued.insert(entry.0);
        let mut at = 0;
        while at < worklist.len() {
            if self.should_stop() {
                break;
            }
            let block = worklist[at];
            at += 1;
            if self.callee.block(block).is_empty() {
                continue;
            }
            // The blockaddress may escape the function, and inlining then makes
            // an invalid cross-function reference (InlineCost.cpp:3001).
            if self.callee.has_address_taken(block) {
                return Err("blockaddress used".into());
            }
            // onBlockStart: CostAtBBStart unused without cost-benefit (D4).
            self.analyze_block(block)?;
            let terminator = self.callee.terminator(block);
            let mut folded = None;
            if let Some(last) = terminator {
                let operation = self.callee.instruction(last);
                match operation.opcode {
                    Opcode::Br if operation.operands.len() == 3 => {
                        if let Some((_, condition)) = self.constant_int(operation.operands[0]) {
                            if let Operand::Block(next) = operation.operands[if condition & 1 == 1 { 1 } else { 2 }] {
                                folded = Some(next);
                            }
                        }
                    }
                    Opcode::Switch => {
                        if let Some((width, value)) = self.constant_int(operation.operands[0]) {
                            let chosen = operation.operands[2..].chunks(2).find_map(|pair| match (pair[0], pair[1]) {
                                (Operand::Constant(id), Operand::Block(target))
                                    if self.constant(Operand::Constant(id)) == Some(Simple::Int(width, value)) =>
                                {
                                    Some(target)
                                }
                                _ => None,
                            });
                            folded = chosen.or(match operation.operands[1] {
                                Operand::Block(default) => Some(default),
                                _ => None,
                            });
                        }
                    }
                    _ => {}
                }
            }
            if let Some(next) = folded {
                if queued.insert(next.0) {
                    worklist.push(next);
                }
                self.known_successors.insert(block.0, next);
                self.find_dead_blocks(block, next);
                continue;
            }
            for successor in self.callee.successors(block) {
                if queued.insert(successor.0) {
                    worklist.push(successor);
                }
            }
            // onBlockAnalyzed (:855)
            if self.single_bb && self.callee.successors(block).len() > 1 {
                self.threshold -= self.single_bb_bonus;
                self.single_bb = false;
            }
        }
        if !self.site.sole_call_to_local && self.contains_noduplicate_call {
            return Err("noduplicate".into());
        }
        self.finalize()
    }

    /// The target's `CostKind::CodeSize` of `inst` of the callee.
    /// Whether an instruction the analyzer prices at nothing still encodes
    /// bytes in the spliced body. The pin counts phis, jumps, the first
    /// return and free casts as free because they cost no work, not because
    /// they vanish; only a folded result (a known constant, an SROA'd
    /// address) vanishes. The byte view prices what stays.
    fn free_but_encoded(
        &self,
        inst: InstId,
    ) -> bool {
        let operation = self.callee.instruction(inst);
        let stays = match &operation.opcode {
            Opcode::Phi | Opcode::Cast(_) => true,
            Opcode::Br => operation.operands.len() == 1,
            Opcode::Ret => true,
            _ => false,
        };
        stays
            && self.measured()
            && operation
                .result
                .is_none_or(|result| self.simplified.get(&result).is_none() && self.offsets.get(&result).is_none())
    }

    /// The target's byte view of the callee's code, for a speed caller only: a
    /// size caller keeps the units its -Os bound was fitted in (DEVIATE
    /// INL-O1 SIZE, owner m32-o1-small, exit 2026-11-14). The view's lowering
    /// is the -O2/-O3 one: -O1 keeps the pricing its bound was fitted in.
    fn size_view(&self) -> Option<std::rc::Rc<dyn llrm_mir::tti::Tti>> {
        let tti = self.site.tti?;
        let speed = self.site.caller_size == CallerSize::Speed;
        tti.inline_size_view_at(speed && !self.params.o1_bound).filter(|_| !tti.inline_size_view_is_measured() || speed)
    }

    /// Whether the size view is the measured one
    /// (`inline_size_view_is_measured`) and serves this caller.
    fn measured(&self) -> bool {
        self.size_view().is_some() && self.site.tti.is_some_and(|tti| tti.inline_size_view_is_measured())
    }

    fn code_size_of(
        &self,
        inst: InstId,
    ) -> i64 {
        let Some(tti) = self.site.tti else { return 0 };
        if let Some(size) = self.body_call_size(inst) {
            return size;
        }
        let view = self.size_view();
        if self.site.caller_size != CallerSize::Speed
            && let Some(units) = memory_expansion_units(
                self.context,
                &self.site.module.globals,
                self.callee,
                inst,
                tti,
                self.site.layout,
                &|length| match self.constant(length)? {
                    Simple::Int(_, bits) => u64::try_from(bits).ok(),
                    _ => None,
                },
                Some(UnknownLength::Guard),
            )
        {
            return units;
        }
        llrm_mir::instructioncost::instruction_cost_known(
            view.as_deref().unwrap_or(tti),
            self.context,
            self.site.layout,
            &self.site.module.globals,
            self.callee,
            inst,
            &self.callee.instruction(inst).operands,
            llrm_mir::tti::CostKind::CodeSize,
            &|operand| self.site_constant_info(operand),
        )
        .value
    }

    /// What a callee operand is at this site when the call's constant arguments
    /// fix it (`SimplifiedValues`), for a size priced as the copy would be: a
    /// shift by 5 is not a library call of a variable amount.
    ///
    /// DEVIATE SZ1-SITE (owner m68k-b, exit 2026-11-24): the pin prices only a
    /// GEP with the site's constants (`isGEPFree`); the byte size view
    /// prices every instruction the analysis could not fold. Exit: the
    /// pin's flat `InstrCost` there, or keep with the measured numbers.
    fn site_constant_info(
        &self,
        operand: Operand,
    ) -> Option<llrm_mir::tti::OperandInfo> {
        match self.constant(operand)? {
            Simple::Int(width, bits) => Some(llrm_mir::tti::OperandInfo::constant(bits as i128, width)),
            _ => None,
        }
    }

    /// The target's code size of the call and the pushes of its arguments,
    /// where the target says a call is bigger than the instruction it is
    /// counted as.
    fn call_size(&self) -> i64 {
        let Some(tti) = self.site.tti else { return 0 };
        if let Some(sequence) = self.call_sequence(llrm_mir::tti::CostKind::CodeSize) {
            return sequence;
        }
        let view = self.size_view();
        let size = llrm_mir::instructioncost::instruction_cost(
            view.as_deref().unwrap_or(tti),
            self.context,
            self.site.layout,
            &self.site.module.globals,
            self.site.caller,
            self.site.call,
            llrm_mir::tti::CostKind::CodeSize,
        )
        .value;
        let size = size - self.unread_arguments_cost(llrm_mir::tti::CostKind::CodeSize);
        let percent = if self.measured() {
            view.as_deref().unwrap_or(tti).call_code_size_percent()
        } else {
            tti.call_code_size_percent()
        };
        (size * percent + 50) / 100 + self.byval_copy_size()
    }

    /// What the arguments of parameters the callee never reads add to the
    /// call's price: `deadargelim` removes them after the walk (the pin's
    /// order), so the code the inline replaces has no setup for them. The
    /// pin's own cost keeps them; the guards below price the call the code
    /// will contain, so an inline's verdict does not turn on a parameter that
    /// is about to go (x_jpeg_fixed -O2: `emit`'s constant `out`).
    fn unread_arguments_cost(
        &self,
        kind: llrm_mir::tti::CostKind,
    ) -> i64 {
        let Some(tti) = self.site.tti else { return 0 };
        let linkage = self.site.module.global(self.site.callee_id).linkage;
        if !matches!(
            linkage,
            llrm_mir::module::Linkage::Internal | llrm_mir::module::Linkage::Private
        ) {
            return 0;
        }
        let parameters = self.callee.parameters();
        let unread = self.unread_parameters().iter().filter(|&&one| one).count() as i64;
        if unread == 0 {
            return 0;
        }
        let all = parameters.len() as i64;
        let with = tti.direct_call_cost(all, kind);
        let without = tti.direct_call_cost(all - unread, kind);
        if with.valid && without.valid { (with.value - without.value).max(0) } else { 0 }
    }

    /// Per parameter: nothing reads it and `deadargelim` will drop it (an
    /// internal or private callee).
    fn unread_parameters(&self) -> Vec<bool> {
        unread_parameters_of(self.site.module, self.site.callee_id)
    }

    /// The by-value arguments' copy onto the stack, which the call's flat
    /// price leaves out and inlining removes: a load and a store per word.
    fn byval_copy_size(&self) -> i64 {
        let Some(shape) = self.call_shape() else { return 0 };
        let word = (i64::from(self.site.layout.pointer(0).bits) / 8).max(1);
        shape
            .arguments
            .iter()
            .filter_map(|argument| argument.byval_bytes)
            .map(|bytes| 2 * ((bytes as i64 + word - 1) / word))
            .sum()
    }

    /// The call site as the target's call sequence sees it.
    fn call_shape(&self) -> Option<llrm_mir::tti::CallShape> {
        use llrm_mir::tti::CallShape;
        // an argument for a parameter nothing reads is gone once `deadargelim`
        // runs after the walk
        let unread = self.unread_parameters();
        let arguments = self.call_arguments(self.site.caller, self.site.call, &unread)?;
        let caller = self.site.caller;
        let caller_frame_bytes = caller
            .layout()
            .first()
            .map(|&entry| {
                caller
                    .iter_block(entry)
                    .filter_map(|inst| match &caller.instruction(inst).opcode {
                        Opcode::Alloca { allocated, .. } if caller.instruction(inst).operands.is_empty() => {
                            Some(self.site.layout.alloc_size(&self.context.types, *allocated))
                        }
                        _ => None,
                    })
                    .sum()
            })
            .unwrap_or(0);
        Some(CallShape { arguments, callee_frame_bytes: self.allocated_size, caller_frame_bytes })
    }

    /// The arguments of `call` in `function`, but those `unread` says nothing
    /// reads.
    fn call_arguments(
        &self,
        function: &Function,
        call: InstId,
        unread: &[bool],
    ) -> Option<Vec<llrm_mir::tti::CallArgument>> {
        use llrm_mir::tti::{CallArgument, Ty};
        let operands = &function.instruction(call).operands;
        let info = call_info(function, call)?;
        Some(
            (0..operands.len().saturating_sub(1))
                .filter(|&index| !unread.get(index).copied().unwrap_or(false))
                .map(|index| {
                    let byval = info
                        .argument_attrs
                        .get(index)
                        .and_then(
                            |attrs| attrs
                                .iter()
                                .find_map(
                                    |one| match one {
                                        Attribute::Type(name, ty) if name == "byval" => Some(*ty),
                                        _ => None,
                                    },
                                ),
                        );
                    let ty = llrm_mir::instructioncost::operand_type(self.context, function, operands[index])
                        .and_then(|ty| Ty::of(&self.context.types, ty));
                    CallArgument {
                        ty,
                        byval_bytes: byval.map(|ty| self.site.layout.alloc_size(&self.context.types, ty)),
                    }
                })
                .collect(),
        )
    }

    /// What a direct call in the callee's body adds to the caller once the
    /// body is copied there (`Tti::body_call_cost`), where the target states
    /// it: the flat price of one unit and one per argument stands for a site
    /// that `call_sequence` prices as bytes, and a body that calls then
    /// looked smaller than the call it replaced.
    fn body_call_size(
        &self,
        inst: InstId,
    ) -> Option<i64> {
        let tti = self.site.tti?;
        let target = llrm_mir::memory::callee(self.context, self.callee, inst)?;
        if !lowered_to_call(self.site.module, target)
            || self.site.module.global(target).name.as_deref()?.starts_with("llvm.")
        {
            return None;
        }
        let shape = llrm_mir::tti::CallShape {
            arguments: self.call_arguments(self.callee, inst, &[])?,
            callee_frame_bytes: 0,
            caller_frame_bytes: 0,
        };
        tti.body_call_cost(&shape, llrm_mir::tti::CostKind::CodeSize).map(|cost| cost.value)
    }

    /// The target's price of the call and its argument setup
    /// (`Tti::call_sequence_cost`), or none where it states none.
    fn call_sequence(
        &self,
        kind: llrm_mir::tti::CostKind,
    ) -> Option<i64> {
        let tti = self.site.tti?;
        tti.call_sequence_cost(&self.call_shape()?, kind).map(|cost| cost.value)
    }

    /// What the callee's frame costs (`Tti::callee_frame_cost`) where inlining
    /// removes it: none where the caller has no frame to put it in.
    fn callee_frame(
        &self,
        kind: llrm_mir::tti::CostKind,
    ) -> i64 {
        let Some(tti) = self.site.tti else { return 0 };
        let Some(shape) = self.call_shape() else { return 0 };
        if shape.caller_frame_bytes == 0 {
            return 0;
        }
        tti.callee_frame_cost(&shape, kind).map_or(0, |cost| cost.value)
    }

    /// What a caller with no frame builds for the callee's static allocas
    /// where the callee stays: the callee keeps its own frame, so the inline
    /// adds one (`callee_frame` has the case where the callee goes with its
    /// frame, which moves).
    fn frame_built_in_caller(
        &self,
        kind: llrm_mir::tti::CostKind,
    ) -> i64 {
        let Some(tti) = self.site.tti else { return 0 };
        let Some(shape) = self.call_shape() else { return 0 };
        if self.site.callee_dies
            || shape.caller_frame_bytes != 0
            || shape.callee_frame_bytes == 0
            || !tti.inline_callee_that_stays_adds_a_caller_frame()
        {
            return 0;
        }
        tti.callee_frame_cost(&shape, kind).map_or(0, |cost| cost.value)
    }

    /// DEVIATE REC-9 (gcc's peeling, ipa-inline.cc:1033; the pin refuses a
    /// recursive callee): the callee calls itself from one place
    /// (a linear recursion) and this is another function's call of it, on a
    /// target that peels (`Tti::peels_linear_recursion`) with recursive
    /// inlining on. The copy is peeled (`inline::Plan`: depth 8, 15 `gcc_insns`
    /// a copy, 450 in all, the calls of it to itself per call below 1 -
    /// 1/8), so the call's latency is not what it saves: it removes a call,
    /// frame and return per level, which `grows_more_than_it_saves` does
    /// not count (recpow -O2: growth x rate 2.0 M against saved x frequency 93
    /// k). A tree (two self-calls) keeps REC-1.
    fn peels_linear_recursion(&self) -> bool {
        self.params.allow_recursive_call
            && self.site.tti.is_some_and(|tti| tti.peels_linear_recursion())
            && self.site.caller_id != self.site.callee_id
            && self.site.callee_linear_recursive
    }

    /// Whether inlining leaves the module's code bigger. A callee that stays
    /// grows it by its unfolded size less the call it replaces, per site. One
    /// that dies with its calls (local, address not taken) is also removed:
    /// all `k` calls inlined cost `k * size` against `size + k * call`, so
    /// `(k - 1) * size > k * call` (two calls of a 19-unit callee, 10-unit
    /// calls: 19 > 20 does not grow).
    fn grows_the_code(&self) -> bool {
        let (size, call, k) = (self.size_units - self.folded_caller_stores(), self.call_size(), self.site.callee_calls);
        // the callee's frame goes once, with the callee
        let frame = self.callee_frame(llrm_mir::tti::CostKind::CodeSize);
        // D13: where the target says the units undercount a copy
        // (`inline_dying_credit_at_os`), -Os takes no credit for the
        // callee that goes (a 9-argument float callee, 21 units against
        // ~70 B a copy, inlined three times was +193 B at x86-m16).
        let hot = self.site.relative_frequency.is_some_and(|ratio| ratio >= HOT_CALLSITE_REL_FREQ)
            && self.site.tti.is_some_and(|tti| tti.inline_hot_dying_credit_at_os());
        let credit = self.site.callee_dies
            && k >= 2
            && (self.site.caller_size == CallerSize::Speed
                || self.site.tti.is_none_or(|tti| tti.inline_dying_credit_at_os())
                || hot);
        if credit {
            (k - 1) * size > k * call + frame
        } else {
            size + self.frame_built_in_caller(llrm_mir::tti::CostKind::CodeSize) > call
        }
    }

    /// DEVIATE OS-OUTLINE-TRIAL (`Tti::opt_size_inline_outline_trial`): a cold
    /// site the size bound accepts, of a callee that goes with its calls,
    /// is noted for a second compile that keeps the call, and kept there when
    /// the finished code is smaller. The units count a copy the lowering
    /// makes bigger (constants folded into a loop of byte stores). True in
    /// that second compile for the sites it outlines.
    fn outlined_by_trial(&self) -> bool {
        let Some(tti) = self.site.tti else { return false };
        // a site in a loop is the speed side's
        // (`inline_hot_dying_credit_at_os`)
        if !tti.opt_size_inline_outline_trial()
            || self.site.caller_size == CallerSize::Speed
            || !self.site.callee_dies
            || self.site.callee_calls < 2
            || self.site.relative_frequency.is_some_and(|ratio| ratio > 1.0)
        {
            return false;
        }
        // a copy the site folds away to nothing is free: nothing to outline
        // (QB exec.c: 430 such sites of `hot_size`/`hot_fsize`, the trial
        // compile +9016 B and a quarter of the trial's compile cost)
        if tti.opt_size_inline_outline_skips_folded_copies() && self.size_units - self.folded_caller_stores() <= 0 {
            return false;
        }
        let name = |id: GlobalId| self.site.module.global(id).name.as_deref().unwrap_or_default().to_owned();
        let site = crate::trial::Site { caller: name(self.site.caller_id), callees: vec![name(self.site.callee_id)] };
        if crate::trial::outlines(&site.caller, &site.callees) {
            return true;
        }
        crate::trial::note_accepted(site);
        false
    }

    /// Bytes of the caller's stores into a local that the callee reads only
    /// through uses SROA resolves (`enabled_sroa` at the end of the walk): once
    /// inlined they have no reader, as `getCallerAllocaCost`'s sibling
    /// `SROACostSavings` counts on the callee's side. Only a local whose every
    /// use in the caller is a store, an offset of it, this call or a lifetime
    /// marker: any other use keeps the stores.
    fn folded_caller_stores(&self) -> i64 {
        let Some(tti) = self.site.tti else { return 0 };
        let view = self.size_view();
        let caller = self.site.caller;
        let mut total = 0;
        for root in self.enabled_sroa.iter() {
            let mut derived = IdSet::<ValueId>::new();
            derived.insert(root);
            let mut stores = Vec::new();
            let mut folded_by_calls;
            let mut sound = true;
            loop {
                let before = derived.len();
                stores.clear();
                folded_by_calls = 0;
                for &block in caller.layout() {
                    for inst in caller.iter_block(block) {
                        let operation = caller.instruction(inst);
                        let uses = |derived: &IdSet<ValueId>| {
                            operation.operands.iter().any(|one| matches!(one, Operand::Value(v) if derived.contains(v)))
                        };
                        if !uses(&derived) {
                            continue;
                        }
                        match &operation.opcode {
                            Opcode::GetElementPtr { .. } => {
                                if let Some(result) = operation.result {
                                    derived.insert(result);
                                }
                            }
                            Opcode::Store { volatile: false, .. }
                                if matches!(
                                    operation.operands[1],
                                    Operand::Value(v) if derived.contains(&v)
                                ) && !matches!(
                                    operation.operands[0],
                                    Operand::Value(v) if derived.contains(&v)
                                ) =>
                            {
                                stores.push(inst);
                            }
                            Opcode::Call(_) if inst == self.site.call => {}
                            Opcode::Call(_) if self.planned_stores(inst, &derived).is_some() => {
                                folded_by_calls += self.planned_stores(inst, &derived).unwrap_or(0);
                            }
                            Opcode::Call(_)
                                if llrm_mir::memory::callee(self.context, caller, inst).is_some_and(|callee| {
                                    self.site
                                        .module
                                        .global(callee)
                                        .name
                                        .as_deref()
                                        .is_some_and(|name| name.starts_with("llvm.lifetime."))
                                }) => {}
                            _ => sound = false,
                        }
                    }
                }
                if !sound || derived.len() == before {
                    break;
                }
            }
            if !sound {
                continue;
            }
            total += folded_by_calls;
            for &inst in &stores {
                total += llrm_mir::instructioncost::instruction_cost(
                    view.as_deref().unwrap_or(tti),
                    self.context,
                    self.site.layout,
                    &self.site.module.globals,
                    caller,
                    inst,
                    llrm_mir::tti::CostKind::CodeSize,
                )
                .value;
            }
        }
        total
    }

    /// The bytes of the stores a call of the caller, decided to be inlined,
    /// makes through the pointers it is given from `derived`, where its
    /// callee only stores through them: once spliced they are in the caller
    /// with no reader. None for any other call.
    fn planned_stores(
        &self,
        call: InstId,
        derived: &IdSet<ValueId>,
    ) -> Option<i64> {
        if !self.site.planned.is_some_and(|planned| planned.contains(&call)) {
            return None;
        }
        let tti = self.site.tti?;
        let view = self.size_view();
        let caller = self.site.caller;
        let callee_id = llrm_mir::memory::callee(self.context, caller, call)?;
        let llrm_mir::module::GlobalKind::Function(callee) = &self.site.module.global(callee_id).kind else {
            return None;
        };
        let mut bytes = 0;
        for (index, one) in caller.instruction(call).operands.iter().enumerate() {
            if !matches!(one, Operand::Value(v) if derived.contains(v)) {
                continue;
            }
            let parameter = *callee.parameters().get(index)?;
            for inst in stores_through(callee, parameter)? {
                bytes += llrm_mir::instructioncost::instruction_cost(
                    view.as_deref().unwrap_or(tti),
                    self.context,
                    self.site.layout,
                    &self.site.module.globals,
                    callee,
                    inst,
                    llrm_mir::tti::CostKind::CodeSize,
                )
                .value;
            }
        }
        Some(bytes)
    }

    /// `Tti::inline_o1_hot_growth_percent`: a locally hot site (the pin's
    /// `HotCallSiteRelFreq`, the test of its `LocallyHotCallSiteThreshold`)
    /// whose growth is within that share of the call sequence it removes.
    fn hot_site_within_growth_budget(&self) -> bool {
        let Some(percent) = self.site.tti.and_then(|tti| tti.inline_o1_hot_growth_percent()) else { return false };
        self.site.relative_frequency.is_some_and(|ratio| ratio >= HOT_CALLSITE_REL_FREQ)
            && self.growth_per_site() * 100 <= self.call_size() * percent
    }

    /// DEVIATE SZ1-HOT (`Tti::opt_size_inline_hot_growth_percent`): a locally
    /// hot site the -Os bound would hold, whose growth is within that share of
    /// the call sequence it removes.
    fn hot_site_within_size_growth_budget(&self) -> bool {
        let Some(percent) = self.site.tti.and_then(|tti| tti.opt_size_inline_hot_growth_percent()) else {
            return false;
        };
        let hot = self.site.relative_frequency.is_some_and(|ratio| ratio >= HOT_CALLSITE_REL_FREQ);
        hot && self.growth_per_site() * 100 <= self.call_size() * percent
    }

    /// Bytes one inlined site adds to the module: the callee's unfolded size
    /// less the call, spread over the sites when the callee dies with them.
    fn growth_per_site(&self) -> i64 {
        let (size, call, k) = (self.size_units - self.folded_caller_stores(), self.call_size(), self.site.callee_calls);
        let frame = self.callee_frame(llrm_mir::tti::CostKind::CodeSize);
        if self.site.callee_dies && k >= 2 {
            ((k - 1) * size - k * call - frame) / k
        } else {
            size + self.frame_built_in_caller(llrm_mir::tti::CostKind::CodeSize) - call
        }
    }

    /// Whether a speed caller's inline costs more in bytes than it saves in
    /// clocks: the growth at the target's price of a byte against the call's
    /// latency, weighted by the site's frequency. Off where the target does
    /// not trade bytes for clocks.
    fn grows_more_than_it_saves(&self) -> bool {
        let Some(tti) = self.site.tti else { return false };
        let rate = tti.inline_policy().by_rate;
        // DEVIATE UNROLL-SPEED-TRIAL: the compile that takes no inline that
        // adds bytes; a compile of the pin's decisions notes each
        // growing inline it takes, for a driver to try that variant.
        let rate = if rate > 0 && trial::speed_unroll().is_some_and(trial::SpeedUnroll::refuses_inline_growth) {
            trial::NO_GROW_RATE
        } else if trial::pinning_inlines() {
            0
        } else {
            rate
        };
        let grows =
            self.grows_more_than_it_saves_at(rate, tti.inline_o1_unit_bytes_milli(), tti.inline_o1_weighs_entry());
        // Under the pin's own bar its verdict stands where the target says so;
        // under a bar of the target's, and in the no-growth trial variant, the
        // rate still refuses.
        let cuts = rate == trial::NO_GROW_RATE
            || self.params.o1_bound
            || !self.params.pins_bar
            || tti.inline_policy().rate_cuts_under_bar;
        if (!grows || !cuts)
            && rate > 0
            && !self.params.o1_bound
            && trial::speed_unroll().is_none()
            && tti.unroll_speed_trial()
            && self.may_add_bytes_to_price()
        {
            trial::note_speed_inline();
        }
        grows && cuts
    }

    /// Whether the inline may add bytes the estimate cannot see: it prices the
    /// operations alone, a floor (fib -O2: `bench_fib` inlined into `main` is
    /// 2 B estimated, 8 B built: the call's argument stays for the call the
    /// body makes, and the sign extension has its register moves), so a growth
    /// under the call's size is still tried and the module price decides.
    fn may_add_bytes_to_price(&self) -> bool {
        self.growth_per_site() > 0 && !self.site.sole_call_to_local && !self.peels_linear_recursion()
    }

    /// Whether the inline's growth is one the byte rate prices: over the call
    /// it removes, not a dying callee's sole site, not the peel of a linear
    /// recursion.
    fn adds_bytes_to_price(&self) -> bool {
        self.growth_per_site() > self.call_size() && !self.site.sole_call_to_local && !self.peels_linear_recursion()
    }

    /// [`Self::grows_more_than_it_saves`] at a byte rate of the caller's
    /// choosing, in thousandths of a clock.
    fn grows_more_than_it_saves_at(
        &self,
        rate: i64,
        unit_bytes_milli: i64,
        weigh_entry: bool,
    ) -> bool {
        let Some(tti) = self.site.tti else { return false };
        let growth = self.growth_per_site();
        // Growth under one call's size is inside the estimate's resolution: the
        // sites of a dying callee fold differently and must not split.
        // the variant that takes no growth refuses what the estimate may have
        // under-counted, as the trial noted it
        let adds = if rate == trial::NO_GROW_RATE { self.may_add_bytes_to_price() } else { self.adds_bytes_to_price() };
        if rate == 0 || !adds {
            return false;
        }
        let saved = self
            // -O1 keeps the flat price of the call: its rate was fitted to it
            // (INL-O1) and the level is strict on bytes.
            .call_sequence(llrm_mir::tti::CostKind::Latency)
            .filter(|_| !self.params.o1_bound)
            .unwrap_or_else(|| {
                llrm_mir::instructioncost::instruction_cost(
                    tti,
                    self.context,
                    self.site.layout,
                    &self.site.module.globals,
                    self.site.caller,
                    self.site.call,
                    llrm_mir::tti::CostKind::Latency,
                )
                .value
            })
            .saturating_add(self.callee_frame(llrm_mir::tti::CostKind::Latency))
            .max(1);
        let mut frequency = self.site.relative_frequency.unwrap_or(1.0).max(0.0);
        if weigh_entry && let Some(entry) = self.site.entry_weight {
            frequency *= entry();
        }
        let grows = (growth * unit_bytes_milli / 1000 * rate) as f64 > saved as f64 * 1000.0 * frequency;
        if llrm_support::debug::enabled("inline") {
            eprintln!(
                "inline:   bytes-vs-clocks: growth={growth} (stores folded {}) rate={rate} saved={saved} frequency={frequency:.2} -> {}",
                self.folded_caller_stores(),
                if grows { "grows" } else { "pays" }
            );
        }
        grows
    }

    /// Whether the cost reached the pin's threshold, however it stopped.
    fn verdict_is_over_threshold(&self) -> bool {
        self.cost >= self.threshold.max(1)
    }

    fn finalize(&mut self) -> Result<(), String> {
        if self.site.caller_size == CallerSize::MinSize {
            let loops = loop_headers(self.callee).iter().filter(|header| !self.dead_blocks.contains(&header.0)).count();
            self.add_cost(loops as i64 * LOOP_PENALTY);
        }
        if self.vector_instructions <= self.instructions / 10 {
            self.threshold -= self.vector_bonus;
        } else if self.vector_instructions <= self.instructions / 2 {
            self.threshold -= self.vector_bonus / 2;
        }
        if llrm_support::debug::enabled("inline") {
            eprintln!(
                "inline:   size={} call={} frame={} k={} dies={}",
                self.size_units - self.folded_caller_stores(),
                self.call_size(),
                self.callee_frame(llrm_mir::tti::CostKind::CodeSize),
                self.site.callee_calls,
                self.site.callee_dies
            );
        }
        // D11: the analysis above stops at LLVM's threshold; at -Os the verdict
        // is also held to the callee's code size against the call's.
        let pin = self.threshold.max(1);
        let at_o1 = self.site.caller_size == CallerSize::Speed && self.params.o1_bound;
        let unpriced = at_o1 && self.site.tti.is_some_and(|tti| tti.inline_never_grows_without_rate());
        // -O1 keeps the pin's threshold alone where the target's rate binds at
        // -O2 and -O3 only.
        let rate_off = at_o1 && self.site.tti.is_some_and(|tti| !tti.speed_inline_rate_at_o1());
        let mut outlined = false;
        let grows = if self.nested {
            false
        } else if self.site.caller_size == CallerSize::Speed && !unpriced && !rate_off {
            self.grows_more_than_it_saves()
                && !(self.loop_bound_known && self.site.tti.is_some_and(|tti| tti.inline_hints_known_loop_bound()))
        } else if unpriced {
            // INL-O1: a growing inline stays only where the call's clocks, at
            // the site's frequency, pay for the bytes at the target's -O1 rate
            // (`inline_o1_milliclocks_per_byte`).
            let rate = self.site.tti.map_or(0, |tti| tti.inline_o1_milliclocks_per_byte());
            !self.site.sole_call_to_local
                && self.grows_the_code()
                && !(rate > 0
                    && !self.grows_more_than_it_saves_at(
                        rate,
                        self.site.tti.map_or(1000, |tti| tti.inline_o1_unit_bytes_milli()),
                        self.site.tti.is_some_and(|tti| tti.inline_o1_weighs_entry()),
                    ))
        } else {
            // `yields`: whether the hint's yield stands at this site; the trial
            // compile that keeps the calls of a hinted callee does not take it.
            let bound_with = |yields: bool, negative: bool| {
                !self.site.sole_call_to_local
                    && self.site.tti.is_some_and(|tti| {
                        (!at_o1 || tti.opt_size_inline_rule_at_o1())
                            && tti.inline_policy().by_size.is_some_and(|rule| {
                                self.site.callee_calls >= rule.min_sites
                                    && !(negative && rule.yields_to_negative_cost && self.cost < 0)
                                    && !(yields && rule.yields_to_inlinehint && self.hint_applied)
                            })
                    })
            };
            // A site in a loop is the speed side's: the yields stand there
            // except in the loop trial (INLINEHINT-LOOP-TRIAL), a bundle of
            // its own; the cold trials leave it as `outlined_by_trial` does.
            let in_loop = self.site.relative_frequency.is_some_and(|ratio| ratio > 1.0);
            let (hint_yields, negative_yields) = if in_loop {
                let stands = !crate::trial::keeping_loop_calls();
                (stands, stands)
            } else {
                (!crate::trial::keeping_hinted_calls(), !crate::trial::keeping_negative_calls())
            };
            let bound = bound_with(hint_yields, negative_yields);
            // DEVIATE HOT-INLINE-TRIAL: the hot-site yield stands except in the
            // trial compile that keeps those calls; each it lets through is
            // noted for that trial.
            let mut hot_yield = bound && !at_o1 && self.grows_the_code() && self.hot_site_within_size_growth_budget();
            if hot_yield && crate::trial::keeping_hot_calls() {
                hot_yield = false;
            } else if hot_yield {
                crate::trial::note_hot_yield(
                    self.site.module.global(self.site.caller_id).name.as_deref().unwrap_or_default(),
                );
            }
            let grows =
                bound && self.grows_the_code() && !(at_o1 && self.hot_site_within_growth_budget()) && !hot_yield;
            // INLINEHINT-GROWTH-TRIAL: noted where only the yield let a growing
            // call through at -Os, outside a loop.
            if !bound && !at_o1 && self.grows_the_code() {
                let name = || self.site.module.global(self.site.caller_id).name.as_deref().unwrap_or_default();
                let yielded =
                    (self.hint_applied && bound_with(false, true)) || (self.cost < 0 && bound_with(false, false));
                if yielded && in_loop {
                    crate::trial::note_loop_yield(name());
                } else if self.hint_applied && bound_with(false, true) {
                    crate::trial::note_hint_yield(name());
                } else if self.cost < 0 && bound_with(false, false) {
                    crate::trial::note_negative_yield(name());
                }
            }
            // The outline trial's cold sites are the size bound's too where
            // only a yield let them through.
            outlined = (bound || bound_with(false, false)) && !grows && self.outlined_by_trial();
            grows
        };
        self.blocked_by_bound = grows && self.cost < pin;
        if grows || outlined {
            // The verdict is `cost < threshold`: the call stays.
            self.threshold = self.threshold.min(self.cost);
        }
        self.decided_by_threshold = true;
        if self.cost < self.threshold.max(1) && !grows && !outlined {
            Ok(())
        } else {
            Err("Cost over threshold.".into())
        }
    }
}

/// Which count prices a `memcpy`, `memmove` or `memset` of unknown length that
/// stays a call.
#[derive(Clone, Copy)]
pub(crate) enum UnknownLength {
    /// The -Os size guard (`Tti::size_caller_memory_call_units`).
    Guard,
    /// The SZ2 trial's body sizes (`Tti::size_trial_memory_call_units`).
    Trial,
}

/// D11-MEM: the loads and stores a constant-length `memcpy`, `memmove` or
/// `memset` at `inst` becomes (`length_at`: its length, constant at the call
/// site where the arguments fix it), or the call it stays, in the units of the
/// call the size guard holds the inline against
/// (`Tti::size_caller_memory_units`). The pin counts the intrinsic as one
/// instruction, so `them_dark` (`them_set(n)`: a store and a 48-byte copy, 2
/// units against a call of 3) inlined its copy of 37 bytes for a 10-byte call.
/// For a size-optimized caller only.
pub(crate) fn memory_expansion_units(
    context: &llrm_mir::context::Context,
    globals: &[llrm_mir::module::GlobalValue],
    function: &Function,
    inst: InstId,
    tti: &dyn llrm_mir::tti::Tti,
    layout: &llrm_mir::datalayout::DataLayout,
    length_at: &dyn Fn(Operand) -> Option<u64>,
    unknown_length: Option<UnknownLength>,
) -> Option<i64> {
    let operation = function.instruction(inst);
    if !matches!(operation.opcode, Opcode::Call(_)) {
        return None;
    }
    let callee = llrm_mir::memory::callee(context, function, inst)?;
    let family = globals.get(callee.0 as usize)?.name.as_deref()?.strip_prefix("llvm.")?.split('.').next()?;
    if !matches!(family, "memcpy" | "memmove" | "memset") {
        return None;
    }
    let length = length_at(*operation.operands.get(2)?);
    let expanded = length.and_then(|length| tti.size_caller_memory_units(family, length));
    expanded.or_else(|| {
        // A copy or fill only between the callee's own stack objects is what
        // SROA and `memcpyopt` delete once the site's constants reach it
        // (`stack_arrays_copy`: `bench(63)` folds to a constant), so it stays
        // the pin's one instruction.
        let query = llrm_mir::valuetracking::Query::bare(context, function, layout);
        let local = operation
            .operands[..if family == "memset" { 1 } else { 2 }]
            .iter()
            .all(
                |&pointer| matches!(
                    llrm_mir::valuetracking::underlying::get_underlying_object(&query, pointer, 0),
                    Operand::Value(root) if matches!(
                        function.value(root).def,
                        llrm_mir::module::ValueDef::Instruction(def)
                            if matches!(function.instruction(def).opcode, Opcode::Alloca { .. })
                    )
                ),
            );
        match unknown_length {
            Some(UnknownLength::Guard) if !local => tti.size_caller_memory_call_units(),
            Some(UnknownLength::Trial) if !local => tti.size_trial_memory_call_units(),
            _ => None,
        }
    })
}

/// Per parameter of `callee`: nothing reads it and `deadargelim` will drop it
/// (an internal or private callee). The one rule the inline guard and the size
/// trial price a call by.
pub(crate) fn unread_parameters_of(
    module: &Module,
    callee: GlobalId,
) -> Vec<bool> {
    let global = module.global(callee);
    let GlobalKind::Function(body) = &global.kind else { return Vec::new() };
    let droppable = matches!(
        global.linkage,
        llrm_mir::module::Linkage::Internal | llrm_mir::module::Linkage::Private
    );
    body.parameters().iter().map(|&value| droppable && body.users(value).is_empty()).collect()
}

/// The stores of `function` through `value` (a pointer), directly or through
/// offsets of it; none where it also reads or passes the pointer on.
fn stores_through(
    function: &Function,
    value: ValueId,
) -> Option<Vec<InstId>> {
    let mut derived = IdSet::<ValueId>::new();
    derived.insert(value);
    loop {
        let before = derived.len();
        let mut stores = Vec::new();
        for &block in function.layout() {
            for inst in function.iter_block(block) {
                let operation = function.instruction(inst);
                if !operation.operands.iter().any(|one| matches!(one, Operand::Value(v) if derived.contains(v))) {
                    continue;
                }
                match &operation.opcode {
                    Opcode::GetElementPtr { .. } => {
                        if let Some(result) = operation.result {
                            derived.insert(result);
                        }
                    }
                    Opcode::Store { volatile: false, .. }
                        if matches!(
                            operation.operands[1],
                            Operand::Value(v) if derived.contains(&v)
                        ) && !matches!(
                            operation.operands[0],
                            Operand::Value(v) if derived.contains(&v)
                        ) =>
                    {
                        stores.push(inst);
                    }
                    _ => return None,
                }
            }
        }
        if derived.len() == before {
            return Some(stores);
        }
    }
}

/// Whether the call passes at least one argument and every one is a constant:
/// the callee's copy may fold whole (a pure function of constants), which the
/// cost does not follow past a loop. A trial costs the caller's cleanup list
/// once more, so only such a site earns one.
fn every_argument_is_constant(site: &Site) -> bool {
    let operands = &site.caller.instruction(site.call).operands;
    let arguments = &operands[..operands.len().saturating_sub(1)];
    !arguments.is_empty() && arguments.iter().all(|one| matches!(one, llrm_mir::module::Operand::Constant(_)))
}

/// `getInlineCost` (InlineCost.cpp:3265): what the call costs, or why it is
/// always or never to be inlined.
pub fn inline_cost(
    site: &Site,
    params: InlineParams,
) -> InlineCost {
    if let Some(decision) = attribute_decision(site) {
        return match decision {
            Ok(()) => InlineCost::Always("always inline attribute"),
            Err(why) => InlineCost::Never(why),
        };
    }
    let mut analyzer = Analyzer::new(site, params);
    let verdict = analyzer.analyze();
    if analyzer.decided_by_threshold {
        // The target's cut bar refused a speed site the level's own bar
        // inlines: the priced trial decides it (`InlineParams::cut_from`).
        let cut_refused = verdict.is_err()
            && !analyzer.blocked_by_bound
            && !params.o1_bound
            && site.caller_size == CallerSize::Speed
            && every_argument_is_constant(site)
            && params.cut_from.is_some_and(|own| {
                let mut pin = Analyzer::new(site, InlineParams { default_threshold: own, cut_from: None, ..params });
                // Inlined at the own bar, or held there by the rate alone.
                pin.analyze().is_ok() || pin.blocked_by_bound
            });
        return InlineCost::Cost {
            cost: analyzer.cost,
            threshold: analyzer.threshold,
            static_bonus: analyzer.static_bonus_applied,
            blocked: analyzer.blocked_by_bound || cut_refused,
            hot: !analyzer.blocked_by_bound
                && !cut_refused
                && analyzer.verdict_is_over_threshold()
                && (!params.o1_bound || site.caller_size != CallerSize::Speed)
                && site
                    .tti
                    .and_then(|tti| {
                        // a speed caller's INL-HOT trial, or at a size build
                        // the hot loop INL-SPEED-OS
                        // keeps (switch_peeled_table -Os:
                        // `pick` over the -Os threshold, 29429 T inlined at -O1
                        // against 88421 T called)
                        if site.caller_size == CallerSize::Speed {
                            tti.inline_hot_trial_frequency()
                        } else {
                            tti.inline_hot_trial_at_size().then(|| tti.inline_trial_speed_at_size()).flatten()
                        }
                    })
                    .is_some_and(|least| site.relative_frequency.is_some_and(|ratio| ratio >= least as f64)),
        };
    }
    match verdict {
        Ok(()) => InlineCost::Always("empty function"),
        Err(why) => InlineCost::Never(why),
    }
}

// ---- constants and the generic target (D2, D3) ---------------------------

fn mask(
    width: u32,
    bits: u128,
) -> u128 {
    if width >= 128 { bits } else { bits & ((1_u128 << width) - 1) }
}

fn signed(
    width: u32,
    bits: u128,
) -> i128 {
    if width == 0 || width >= 128 {
        return bits as i128;
    }
    let bits = mask(width, bits);
    if bits >> (width - 1) & 1 == 1 { (bits as i128) - (1_i128 << width) } else { bits as i128 }
}

fn compare(
    predicate: IntPredicate,
    width: u32,
    a: u128,
    b: u128,
) -> bool {
    let (ua, ub, sa, sb) = (mask(width, a), mask(width, b), signed(width, a), signed(width, b));
    match predicate {
        IntPredicate::Eq => ua == ub,
        IntPredicate::Ne => ua != ub,
        IntPredicate::Ugt => ua > ub,
        IntPredicate::Uge => ua >= ub,
        IntPredicate::Ult => ua < ub,
        IntPredicate::Ule => ua <= ub,
        IntPredicate::Sgt => sa > sb,
        IntPredicate::Sge => sa >= sb,
        IntPredicate::Slt => sa < sb,
        IntPredicate::Sle => sa <= sb,
    }
}

/// `ConstantFoldInstOperands` for an integer binary operator (D3); none where
/// the result is poison or undefined (division by zero).
fn fold_binary(
    op: BinaryOp,
    width: u32,
    a: u128,
    b: u128,
) -> Option<u128> {
    let (a, b) = (mask(width, a), mask(width, b));
    let (sa, sb) = (signed(width, a), signed(width, b));
    let bits = match op {
        BinaryOp::Add => a.wrapping_add(b),
        BinaryOp::Sub => a.wrapping_sub(b),
        BinaryOp::Mul => a.wrapping_mul(b),
        BinaryOp::UDiv => a.checked_div(b)?,
        BinaryOp::SDiv => (sa.checked_div(sb)?) as u128,
        BinaryOp::URem => a.checked_rem(b)?,
        BinaryOp::SRem => (sa.checked_rem(sb)?) as u128,
        BinaryOp::Shl => {
            if b >= u128::from(width) {
                return None;
            }
            a << b
        }
        BinaryOp::LShr => {
            if b >= u128::from(width) {
                return None;
            }
            a >> b
        }
        BinaryOp::AShr => {
            if b >= u128::from(width) {
                return None;
            }
            (sa >> b) as u128
        }
        BinaryOp::And => a & b,
        BinaryOp::Or => a | b,
        BinaryOp::Xor => a ^ b,
        _ => return None,
    };
    Some(mask(width, bits))
}

/// Intrinsics the generic cost model makes free (D2): the list of
/// `getIntrinsicInstrCost` (TargetTransformInfoImpl.h:924).
fn free_intrinsic(name: Option<&str>) -> bool {
    name.is_some_and(|name| {
        [
            "llvm.allow.runtime.check",
            "llvm.allow.ubsan.check",
            "llvm.annotation",
            "llvm.assume",
            "llvm.sideeffect",
            "llvm.pseudoprobe",
            "llvm.arithmetic.fence",
            "llvm.dbg.",
            "llvm.invariant.start",
            "llvm.invariant.end",
            "llvm.launder.invariant.group",
            "llvm.is.constant",
            "llvm.lifetime.start",
            "llvm.lifetime.end",
            "llvm.experimental.noalias.scope.decl",
            "llvm.objectsize",
            "llvm.ptr.annotation",
            "llvm.var.annotation",
            "llvm.experimental.gc.result",
            "llvm.experimental.gc.relocate",
            "llvm.coro.",
            "llvm.threadlocal.address",
            "llvm.experimental.widenable.condition",
            "llvm.ssa.copy",
        ]
        .iter()
        .any(|prefix| name.starts_with(prefix))
    })
}

/// `TTI.isLoweredToCall(F)` (TargetTransformInfoImpl.h:223, D2): a call to
/// anything but an intrinsic, a local function or a library routine the
/// target lowers to one node or smaller code.
fn lowered_to_call(
    module: &Module,
    target: GlobalId,
) -> bool {
    let global = module.global(target);
    if matches!(&global.kind, GlobalKind::Variable(_)) {
        return true;
    }
    let Some(name) = global.name.as_deref() else { return true };
    if name.starts_with("llvm.") {
        return false;
    }
    if local_linkage(global.linkage) {
        return true;
    }
    const NODE: [&str; 17] = [
        "copysign", "fabs", "fmin", "fmax", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh",
        "tanh", "sqrt", "exp10", "pow",
    ];
    let stem = name.strip_suffix('f').or_else(|| name.strip_suffix('l')).unwrap_or(name);
    if NODE.contains(&name) || NODE.contains(&stem) {
        return false;
    }
    !matches!(
        name,
        "exp2" | "exp2l" | "exp2f" | "floor" | "floorf" | "ceil" | "round" | "ffs" | "ffsl" | "abs" | "labs" | "llabs"
    )
}

fn only_reads_memory(info: &CallInfo) -> bool {
    !llrm_mir::memory::stated(&info.attrs).writes
}

/// The blocks of the natural loop of `header` where it holds no other loop.
fn innermost_body(
    function: &Function,
    header: BlockId,
    headers: &IdSet<BlockId>,
) -> Option<llrm_support::hash::HashSet<u32>> {
    let blocks: Vec<BlockId> = function.layout().to_vec();
    let mut predecessors: HashMap<u32, Vec<BlockId>> = HashMap::default();
    for &block in &blocks {
        for next in function.successors(block) {
            predecessors.entry(next.0).or_default().push(block);
        }
    }
    let mut reached: llrm_support::hash::HashSet<u32> = llrm_support::hash::HashSet::default();
    let mut stack = vec![header];
    while let Some(block) = stack.pop() {
        if reached.insert(block.0) {
            stack.extend(function.successors(block));
        }
    }
    let mut body: llrm_support::hash::HashSet<u32> = llrm_support::hash::HashSet::from_iter([header.0]);
    let mut work: Vec<BlockId> =
        predecessors.get(&header.0).into_iter().flatten().copied().filter(|latch| reached.contains(&latch.0)).collect();
    while let Some(block) = work.pop() {
        if body.insert(block.0) {
            work.extend(
                predecessors.get(&block.0).into_iter().flatten().copied().filter(|one| reached.contains(&one.0)),
            );
        }
    }
    body.iter().all(|&block| block == header.0 || !headers.contains(&BlockId(block))).then_some(body)
}

/// The headers of the callee's loops: targets of a retreating edge (D7).
pub(crate) fn loop_headers(function: &Function) -> IdSet<BlockId> {
    let Some(&entry) = function.layout().first() else { return IdSet::new() };
    let mut headers = IdSet::new();
    let mut state: HashMap<u32, u8> = HashMap::default();
    let mut stack = vec![(entry, function.successors(entry).into_iter().collect::<Vec<_>>())];
    state.insert(entry.0, 1);
    while let Some((block, successors)) = stack.last_mut() {
        match successors.pop() {
            Some(next) => match state.get(&next.0).copied() {
                None => {
                    state.insert(next.0, 1);
                    let following = function.successors(next).into_iter().collect::<Vec<_>>();
                    stack.push((next, following));
                }
                Some(1) => {
                    headers.insert(next);
                }
                _ => {}
            },
            None => {
                state.insert(block.0, 2);
                stack.pop();
            }
        }
    }
    headers
}

/// A call target's linkage, for the caller of this module: the callee has
/// local linkage.
pub fn local_linkage(linkage: Linkage) -> bool {
    matches!(linkage, Linkage::Internal | Linkage::Private)
}

/// The cost of every direct call site of `module` at `-O2`'s threshold, one
/// line each on stderr (`LLRM_EXP_INLINECOST`), to be set beside `opt
/// -passes=inline`'s remarks; nothing is decided from it.
///
/// `counts` is `inline::call_counts` (direct calls by callee) and
/// `addressed` the functions whose address is taken.
pub fn shadow(
    module: &Module,
    layout: &DataLayout,
    counts: &crate::inline::Counter,
    addressed: &BTreeSet<GlobalId>,
    params: InlineParams,
) {
    for (at, global) in module.globals.iter().enumerate() {
        let GlobalKind::Function(caller) = &global.kind else { continue };
        if caller.layout().is_empty() {
            continue;
        }
        let caller_id = GlobalId(at as u32);
        let frequencies = caller_frequencies(module, layout, caller);
        let caller_recursive = caller
            .layout()
            .iter()
            .any(
                |&block| caller
                    .iter_block(block)
                    .any(|inst| llrm_mir::memory::callee(&module.context, caller, inst) == Some(caller_id)),
            );
        let mut ordinal: HashMap<GlobalId, usize> = HashMap::default();
        for &block in caller.layout() {
            for inst in caller.iter_block(block) {
                let Some(callee_id) = llrm_mir::memory::callee(&module.context, caller, inst) else { continue };
                let callee_global = module.global(callee_id);
                let GlobalKind::Function(callee) = &callee_global.kind else { continue };
                let k = ordinal.entry(callee_id).or_insert(0);
                *k += 1;
                if callee.layout().is_empty() {
                    continue;
                }
                let site = Site {
                    module,
                    layout,
                    caller,
                    caller_id,
                    call: inst,
                    callee,
                    callee_id,
                    sole_call_to_local: local_linkage(callee_global.linkage)
                        && counts.get(&callee_id).copied() == Some(1)
                        && !addressed.contains(&callee_id),
                    callee_calls: counts.get(&callee_id).copied().unwrap_or(0),
                    callee_dies: local_linkage(callee_global.linkage) && !addressed.contains(&callee_id),
                    caller_recursive,
                    // No target in the shadow: nothing peels.
                    callee_linear_recursive: false,
                    caller_size: CallerSize::Speed,
                    relative_frequency: caller.parent(inst).and_then(|block| relative_to_entry(&frequencies, block)),
                    cold_frequency: caller.parent(inst).and_then(|block| cold_relative_to_entry(&frequencies, block)),
                    entry_weight: None,
                    planned: None,
                    // The shadow is the oracle's: opt without a triple prices
                    // generically.
                    tti: None,
                };
                let leaf = !callee
                    .layout()
                    .iter()
                    .any(
                        |&block| callee
                            .iter_block(block)
                            .any(
                                |one| llrm_mir::memory::callee(&module.context, callee, one).is_some_and(|inner| {
                                    matches!(
                                        &module.global(inner).kind,
                                        GlobalKind::Function(body) if !body.layout().is_empty()
                                    )
                                }),
                            ),
                    );
                let verdict = inline_cost(&site, params);
                let line = describe(&verdict);
                eprintln!(
                    "[inlinecost] {} -> {} #{}: {line}{}",
                    caller_global_name(module, caller_id),
                    callee_global.name.as_deref().unwrap_or("?"),
                    k,
                    if leaf { " leaf" } else { "" }
                );
            }
        }
    }
}

/// A verdict as `LLRM_DEBUG=inline` and `LLRM_EXP_INLINECOST` print it:
/// `cost=90 threshold=225 inline`, set beside `clang -Rpass=inline`.
pub fn describe(verdict: &InlineCost) -> String {
    match verdict {
        InlineCost::Always(why) => format!("always ({why})"),
        InlineCost::Never(why) => format!("never ({why})"),
        InlineCost::Cost { cost, threshold, .. } => {
            format!("cost={cost} threshold={threshold} {}", if verdict.is_ok() { "inline" } else { "no" })
        }
    }
}

/// `opt -pass-remarks=inline`'s line for a decided site (InlineAdvisor.cpp
/// `emitInlinedInto`, Inliner.cpp's missed remark); `spliced` says whether
/// the copy was made, which a decision to inline may still be refused.
pub fn remark(
    caller: &str,
    callee: &str,
    cost: &InlineCost,
    spliced: bool,
) -> String {
    let priced = match cost {
        InlineCost::Always(why) => format!("(cost=always): {why}"),
        InlineCost::Never(why) => format!("(cost=never): {why}"),
        InlineCost::Cost { cost, threshold, .. } => format!("(cost={cost}, threshold={threshold})"),
    };
    match (spliced, cost.is_ok()) {
        (true, _) => format!("'{callee}' inlined into '{caller}' with {priced}"),
        (false, true) => format!("'{callee}' not inlined into '{caller}' because the copy was not made {priced}"),
        (false, false) if matches!(cost, InlineCost::Never(_)) => {
            format!("'{callee}' not inlined into '{caller}' because it should never be inlined {priced}")
        }
        (false, false) => format!("'{callee}' not inlined into '{caller}' because too costly to inline {priced}"),
    }
}

/// `BlockFrequencyInfo` of `caller` as the inliner's `GetBFI` gives it: over
/// `BranchProbabilityInfo` (D1).
pub fn caller_frequencies(
    module: &Module,
    layout: &DataLayout,
    caller: &Function,
) -> llrm_analysis::blockfreq::BlockFrequencies {
    llrm_analysis::entryweight::caller_frequencies(module, layout, caller)
}

/// The frequency of each instruction of `function` over its entry's; none
/// where the entry's is 0.
pub fn call_frequencies(
    module: &Module,
    layout: &DataLayout,
    function: &Function,
) -> llrm_support::hash::SparseIdMap<InstId, f64> {
    let found = caller_frequencies(module, layout, function);
    let mut frequencies = llrm_support::hash::SparseIdMap::default();
    if found.get_entry_freq().get_frequency() > 0 {
        for (_, inst) in function.walk() {
            if let Some(block) = function.parent(inst) {
                frequencies.insert(inst, found.relative_to_entry(block));
            }
        }
    }
    frequencies
}

/// `block`'s frequency over the entry's, as `isColdCallSite` and
/// `getHotCallSiteThreshold` compare them; none where the entry's is 0.
fn cold_relative_to_entry(
    frequencies: &llrm_analysis::blockfreq::BlockFrequencies,
    block: BlockId,
) -> Option<f64> {
    (frequencies.get_entry_freq().get_frequency() > 0).then(|| frequencies.sink_free_relative_to_entry(block))
}

fn relative_to_entry(
    frequencies: &llrm_analysis::blockfreq::BlockFrequencies,
    block: BlockId,
) -> Option<f64> {
    llrm_analysis::entryweight::relative_to_entry(frequencies, block)
}

/// [`llrm_analysis::entryweight::entry_weight`].
fn caller_entry_weight(
    module: &Module,
    layout: &DataLayout,
    function: GlobalId,
    addressed: &BTreeSet<GlobalId>,
) -> f64 {
    llrm_analysis::entryweight::entry_weight(module, layout, function, addressed)
}

fn caller_global_name(
    module: &Module,
    id: GlobalId,
) -> &str {
    module.global(id).name.as_deref().unwrap_or("?")
}

// ---- float constants (D3): IEEE single and double; x87 by the double ----

fn as_f64(
    kind: FloatKind,
    bits: u64,
) -> f64 {
    match kind {
        FloatKind::Float => f64::from(f32::from_bits(bits as u32)),
        _ => f64::from_bits(bits),
    }
}

fn from_f64(
    kind: FloatKind,
    value: f64,
) -> u64 {
    match kind {
        FloatKind::Float => u64::from((value as f32).to_bits()),
        _ => value.to_bits(),
    }
}

fn negated(
    kind: FloatKind,
    bits: u64,
) -> u64 {
    match kind {
        FloatKind::Float => bits ^ 0x8000_0000,
        _ => bits ^ (1 << 63),
    }
}

/// `ConstantFoldBinaryInstruction` for the float operators, rounding as the
/// kind does.
fn fold_float(
    op: BinaryOp,
    kind: FloatKind,
    a: u64,
    b: u64,
) -> Option<u64> {
    if kind == FloatKind::Float {
        let (x, y) = (f32::from_bits(a as u32), f32::from_bits(b as u32));
        let r = match op {
            BinaryOp::FAdd => x + y,
            BinaryOp::FSub => x - y,
            BinaryOp::FMul => x * y,
            BinaryOp::FDiv => x / y,
            BinaryOp::FRem => x % y,
            _ => return None,
        };
        return Some(u64::from(r.to_bits()));
    }
    let (x, y) = (f64::from_bits(a), f64::from_bits(b));
    let r = match op {
        BinaryOp::FAdd => x + y,
        BinaryOp::FSub => x - y,
        BinaryOp::FMul => x * y,
        BinaryOp::FDiv => x / y,
        BinaryOp::FRem => x % y,
        _ => return None,
    };
    Some(r.to_bits())
}

fn compare_float(
    predicate: FloatPredicate,
    kind: FloatKind,
    a: u64,
    b: u64,
) -> bool {
    let (x, y) = (as_f64(kind, a), as_f64(kind, b));
    let unordered = x.is_nan() || y.is_nan();
    match predicate {
        FloatPredicate::False => false,
        FloatPredicate::True => true,
        FloatPredicate::Ord => !unordered,
        FloatPredicate::Uno => unordered,
        FloatPredicate::Oeq => !unordered && x == y,
        FloatPredicate::Ogt => !unordered && x > y,
        FloatPredicate::Oge => !unordered && x >= y,
        FloatPredicate::Olt => !unordered && x < y,
        FloatPredicate::Ole => !unordered && x <= y,
        FloatPredicate::One => !unordered && x != y,
        FloatPredicate::Ueq => unordered || x == y,
        FloatPredicate::Ugt => unordered || x > y,
        FloatPredicate::Uge => unordered || x >= y,
        FloatPredicate::Ult => unordered || x < y,
        FloatPredicate::Ule => unordered || x <= y,
        FloatPredicate::Une => unordered || x != y,
    }
}

fn float_of_integer(
    kind: FloatKind,
    value: i128,
) -> u64 {
    match kind {
        FloatKind::Float => u64::from((value as f32).to_bits()),
        _ => (value as f64).to_bits(),
    }
}

/// `fptosi` / `fptoui`: none where the value does not fit (poison in LLVM).
fn integer_of_float(
    kind: FloatKind,
    bits: u64,
    width: u32,
    signed_result: bool,
) -> Option<u128> {
    let value = as_f64(kind, bits);
    if value.is_nan() || width >= 64 {
        return None;
    }
    let truncated = value.trunc();
    let (low, high) = if signed_result {
        (-(2_f64.powi(width as i32 - 1)), 2_f64.powi(width as i32 - 1))
    } else {
        (0.0, 2_f64.powi(width as i32))
    };
    if truncated < low || truncated >= high {
        return None;
    }
    Some(mask(width, truncated as i128 as u128))
}

fn converted_float(
    from: FloatKind,
    bits: u64,
    to: FloatKind,
) -> u64 {
    from_f64(to, as_f64(from, bits))
}

/// The call sites of `caller` that LLVM would inline (`shouldInline`,
/// InlineAdvisor.cpp:412 with `getInlineCost` as the cost), each with the copy
/// to splice: the decision of `LLRM_EXP_INLINEDECIDE`, replacing the per-callee
/// budget. A site `inline::cloneable` refuses stays out whatever its cost.
///
/// D4: no `shouldBeDeferred` yet (D7).
pub fn sites(
    module: &Module,
    layout: &DataLayout,
    caller_id: GlobalId,
    counts: &crate::inline::Counter,
    addressed: &BTreeSet<GlobalId>,
    recursive: &BTreeSet<GlobalId>,
    linear_recursive: &BTreeSet<GlobalId>,
    params: InlineParams,
    size: CallerSize,
    always_only: bool,
    tti: Option<&dyn llrm_mir::tti::Tti>,
    decided: Option<&mut Vec<(InstId, GlobalId, InlineCost)>>,
) -> llrm_support::hash::SparseIdMap<InstId, crate::inline::Candidate> {
    sites_with_trials(
        module,
        layout,
        caller_id,
        counts,
        addressed,
        recursive,
        linear_recursive,
        params,
        size,
        always_only,
        tti,
        decided,
        None,
    )
}

/// `sites`, and the sites the target's -Os bound alone refused whose call
/// passes a constant or a stack slot, or whose private callee has no call but
/// these (SZ2): `trials`
/// takes their copies, for the walk to try inlined against not.
#[allow(clippy::too_many_arguments)]
pub fn sites_with_trials(
    module: &Module,
    layout: &DataLayout,
    caller_id: GlobalId,
    counts: &crate::inline::Counter,
    addressed: &BTreeSet<GlobalId>,
    recursive: &BTreeSet<GlobalId>,
    linear_recursive: &BTreeSet<GlobalId>,
    params: InlineParams,
    size: CallerSize,
    always_only: bool,
    tti: Option<&dyn llrm_mir::tti::Tti>,
    mut decided: Option<&mut Vec<(InstId, GlobalId, InlineCost)>>,
    mut trials: Option<&mut llrm_support::hash::SparseIdMap<InstId, crate::inline::Candidate>>,
) -> llrm_support::hash::SparseIdMap<InstId, crate::inline::Candidate> {
    let mut out = llrm_support::hash::SparseIdMap::default();
    let GlobalKind::Function(caller) = &module.global(caller_id).kind else { return out };
    let context = DecideContext { counts, addressed, recursive, linear_recursive, params, size, always_only, tti };
    let frequencies = caller_frequencies(module, layout, caller);
    // The calls to each callee here: a private callee all of whose calls are
    // here goes with the last one inlined.
    let mut here: llrm_support::hash::IndexMap<GlobalId, i64> = Default::default();
    if trials.is_some() {
        for (_, inst) in caller.walk() {
            if let Some(callee) = llrm_mir::memory::callee(&module.context, caller, inst) {
                *here.entry(callee).or_default() += 1;
            }
        }
    }
    // DEVIATE LOOP-COPY-TRIAL (`Tti::inline_loop_copy_trial`): the sites of
    // each callee here, for the copies a trial compile may refuse
    let mut sites: llrm_support::hash::IndexMap<GlobalId, i64> = Default::default();
    if tti.is_some_and(|tti| tti.inline_loop_copy_trial()) {
        for (_, inst) in caller.walk() {
            if let Some(callee) = llrm_mir::memory::callee(&module.context, caller, inst) {
                *sites.entry(callee).or_default() += 1;
            }
        }
    }
    let mut planned = IdSet::<InstId>::new();
    for (_, inst) in caller.walk() {
        let Some(decision) = decide(module, layout, caller_id, inst, &context, &frequencies, Some(&planned)) else {
            continue;
        };
        // a callee that holds a loop, at one of several sites of a loop of the
        // caller: the registers its copy needs next to the caller's are
        // not in the cost
        if decision.inline && sites.get(&decision.callee).is_some_and(|&here| here >= 2) {
            let in_loop = caller.parent(inst).is_some_and(|block| frequencies.relative_to_entry(block) >= 2.0);
            let holds_loop =
                module.global(decision.callee).function().is_some_and(|callee| !loop_headers(callee).is_empty());
            if in_loop && holds_loop {
                if crate::trial::refusing_loop_copies() {
                    continue;
                }
                crate::trial::note_loop_copy();
            }
        }
        if decision.inline {
            planned.insert(inst);
        }
        if let Some(decided) = decided.as_deref_mut() {
            decided.push((inst, decision.callee, decision.cost.clone()));
        }
        let blocked = matches!(decision.cost, InlineCost::Cost { blocked: true, .. });
        // INL-HOT: a caller that goes with its one call is inlined where its
        // arguments are known, and that site decides
        // (x_spill_store_order -O2: `pack_ref` into `run_main` first: +40%
        // clk).
        let leaving = local_linkage(module.global(caller_id).linkage)
            && !addressed.contains(&caller_id)
            && counts.get(&caller_id) == Some(&1);
        let hot = matches!(decision.cost, InlineCost::Cost { hot: true, .. }) && !leaving;
        let worth = (blocked || hot) && trials.is_some() && if size == CallerSize::Speed { !always_only } else { true };
        if !decision.inline && !worth {
            continue;
        }
        let GlobalKind::Function(callee) = &module.global(decision.callee).kind else { continue };
        // A callee that calls itself may have those calls peeled in the
        // copy (D10): the frequencies of its calls say how deep.
        let own: Vec<InstId> = callee
            .walk()
            .map(|(_, one)| one)
            .filter(|&one| llrm_mir::memory::callee(&module.context, callee, one) == Some(decision.callee))
            .collect();
        let candidate = crate::inline::Candidate {
            body: std::rc::Rc::new((**callee).clone()),
            frame: crate::inline::grown(&module.context, layout, callee),
            moved: false,
            last_call: local_linkage(module.global(decision.callee).linkage)
                && !addressed.contains(&decision.callee)
                && counts.get(&decision.callee) == Some(&1),
            callee: Some(decision.callee),
            self_sites: own.len(),
            hot,
            self_calls: (!own.is_empty()).then(|| {
                let frequencies = call_frequencies(module, layout, callee);
                own.iter().map(|one| frequencies.get(one).copied().unwrap_or(0.0)).sum()
            }),
        };
        if decision.inline {
            out.insert(inst, candidate);
        } else if let Some(trials) = trials.as_deref_mut() {
            trials.insert(inst, candidate);
        }
    }
    out
}

/// What `decide` reads of the module besides the site.
pub struct DecideContext<'a> {
    /// Direct calls by callee (`inline::call_counts`).
    pub counts: &'a crate::inline::Counter,
    /// The functions whose address is taken.
    pub addressed: &'a BTreeSet<GlobalId>,
    pub recursive: &'a BTreeSet<GlobalId>,
    /// Those of `recursive` that call themselves from one place
    /// (`inline::linear_recursive`).
    pub linear_recursive: &'a BTreeSet<GlobalId>,
    pub params: InlineParams,
    pub size: CallerSize,
    /// `-fno-inline-functions`: only `alwaysinline` is inlined.
    pub always_only: bool,
    pub tti: Option<&'a dyn llrm_mir::tti::Tti>,
}

thread_local! {
    /// Set while the other sites of a callee are being priced, so that their
    /// own verdicts do not ask the same question back.
    static PROBING_SITES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether every direct call of `callee_id` but `except` is inlined on its
/// own verdict (not refused by the bound, the threshold or a caller that
/// cannot take a copy).
fn other_sites_inline(
    module: &Module,
    layout: &DataLayout,
    callee_id: GlobalId,
    except: (GlobalId, InstId),
    context: &DecideContext,
) -> bool {
    let before = PROBING_SITES.with(|flag| flag.replace(true));
    let mut all = true;
    'callers: for (at, global) in module.globals.iter().enumerate() {
        let GlobalKind::Function(other) = &global.kind else { continue };
        if other.layout().is_empty() {
            continue;
        }
        let other_id = GlobalId(at as u32);
        let calls: Vec<InstId> = other
            .walk()
            .map(|(_, one)| one)
            .filter(|&one| llrm_mir::memory::callee(&module.context, other, one) == Some(callee_id))
            .filter(|&one| (other_id, one) != except)
            .collect();
        if calls.is_empty() {
            continue;
        }
        let frequencies = caller_frequencies(module, layout, other);
        for one in calls {
            let inlined = decide(module, layout, other_id, one, context, &frequencies, None).is_some_and(|decision| {
                decision.inline && !matches!(decision.cost, InlineCost::Cost { blocked: true, .. })
            });
            if !inlined {
                all = false;
                break 'callers;
            }
        }
    }
    PROBING_SITES.with(|flag| flag.set(before));
    all
}

/// One call site's verdict.
#[derive(Clone, Debug, PartialEq)]
pub struct Decision {
    pub callee: GlobalId,
    pub inline: bool,
    pub cost: InlineCost,
}

/// `InlinerPass`'s question of the call `call` in `caller`: whether to
/// inline it and at what cost (`getInlineCost`, `shouldInline`).
/// `frequencies` is `caller_frequencies` of the caller as it stands. None
/// where `call` is no direct call of a body that can be copied.
pub fn decide(
    module: &Module,
    layout: &DataLayout,
    caller_id: GlobalId,
    call: InstId,
    context: &DecideContext,
    frequencies: &llrm_analysis::blockfreq::BlockFrequencies,
    planned: Option<&IdSet<InstId>>,
) -> Option<Decision> {
    let GlobalKind::Function(caller) = &module.global(caller_id).kind else { return None };
    let callee_id = llrm_mir::memory::callee(&module.context, caller, call)?;
    let callee_global = module.global(callee_id);
    let GlobalKind::Function(callee) = &callee_global.kind else { return None };
    // A call of the caller itself is `walk`'s bounded self-inlining, not a
    // site priced here.
    if callee.layout().is_empty() || callee_id == caller_id || !crate::inline::copyable(module, callee) {
        return None;
    }
    let entry_weight = || caller_entry_weight(module, layout, caller_id, context.addressed);
    let mut site = Site {
        module,
        layout,
        caller,
        caller_id,
        call,
        callee,
        callee_id,
        sole_call_to_local: local_linkage(callee_global.linkage)
            && context.counts.get(&callee_id).copied() == Some(1)
            && !context.addressed.contains(&callee_id),
        callee_calls: context.counts.get(&callee_id).copied().unwrap_or(0),
        callee_dies: local_linkage(callee_global.linkage) && !context.addressed.contains(&callee_id),
        caller_recursive: context.recursive.contains(&caller_id),
        callee_linear_recursive: context.linear_recursive.contains(&callee_id),
        caller_size: context.size,
        relative_frequency: caller.parent(call).and_then(|block| relative_to_entry(frequencies, block)),
        cold_frequency: caller.parent(call).and_then(|block| cold_relative_to_entry(frequencies, block)),
        entry_weight: Some(&entry_weight),
        planned,
        tti: context.tti,
    };
    let mut cost = inline_cost(&site, context.params);
    // gcc's `estimate_growth`: a private callee dies with its last call, and
    // the order the sites are met in does not change what is left. A site the
    // size bound alone refuses is priced as that last call when every other
    // site is inlined on its own verdict, as it is once they are gone.
    if matches!(cost, InlineCost::Cost { blocked: true, .. })
        && site.callee_dies
        && site.callee_calls >= 2
        && context.size != CallerSize::Speed
        && !PROBING_SITES.with(std::cell::Cell::get)
        && other_sites_inline(module, layout, callee_id, (caller_id, call), context)
    {
        site.sole_call_to_local = true;
        cost = inline_cost(&site, context.params);
    }
    if llrm_support::debug::enabled("inline") {
        eprintln!(
            "inline: {} -> {}: {} (site frequency {:?})",
            caller_global_name(module, caller_id),
            callee_global.name.as_deref().unwrap_or("?"),
            describe(&cost),
            site.relative_frequency
        );
        // The callee's whole body in the size view's units (bytes where the
        // target has a byte view): what the estimate is checked against the
        // callee's symbol size with.
        if let Some(tti) = context.tti {
            let view = tti.inline_size_view();
            let bytes: i64 = callee
                .layout()
                .iter()
                .flat_map(|&block| callee.iter_block(block))
                .map(|inst| {
                    llrm_mir::instructioncost::instruction_cost(
                        view.as_deref().unwrap_or(tti),
                        &module.context,
                        layout,
                        &module.globals,
                        callee,
                        inst,
                        llrm_mir::tti::CostKind::CodeSize,
                    )
                    .value
                })
                .sum();
            eprintln!("inline:   callee-size {} {bytes}", callee_global.name.as_deref().unwrap_or("?"));
        }
    }
    // `-fno-inline-functions`: clang's pipeline is the always-inliner
    // alone.
    let inline =
        if context.always_only { matches!(cost, InlineCost::Always("always inline attribute")) } else { cost.is_ok() };
    Some(Decision { callee: callee_id, inline, cost })
}
