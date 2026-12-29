//! UNROLL-O1-TRIAL (the targets that state it carry the deviation) and
//! DEVIATE ROTATION-TRIAL (beyond the pin; owner x86-m32, exit 2027-03-13): a
//! module compiled again with one decision of a pass reversed, kept only if the
//! finished object prices better.
//!
//! # How it works
//! At -O1 a target that states a trial size (`Tti::unroll_trial_threshold`)
//! refuses, in the pass, any full unroll that grows the loop by the analysis'
//! count (`unroll_never_grows_at_o1`), and notes the function. If the compile
//! noted any, the module is compiled again with every loop under the trial size
//! unrolled by the pin's threshold, and `keeps_at_o1` decides between
//! the two on exact numbers: the caller's object bytes and the expected
//! executed work of the finished bodies. The static rule cannot see what an
//! unroll frees: the rolled 3x3 nest of x_life spills to the stack, the
//! unrolled one does not (-15 B, -62% clk), while matmul's (+1601 B) is put
//! back. A module with no refused loop is compiled once.
//!
//! At -Os a target that states `Tti::rotation_trial_at_size` rotates, as RS1
//! does, a counted loop whose copied guard does not fold, and notes the
//! function. If the compile noted any, the module is compiled again with those
//! loops unrotated (gcc's `-Os` shape) and `trial::chooses_at_size` keeps it
//! only if the object is smaller. What rotating costs or frees is in the passes
//! after it (x_prefix -12 B unrotated, x_transpose +34 B), so the finished code
//! decides.
//!
//! A rotation is priced with the heuristic's trips in both shapes
//! (`executed_unproven`): the copied guard gives a rotated nest two exits,
//! which neither SCEV nor the induction proof counts, so priced with its proven
//! trips the rotated shape weighed 3.9x the unrotated one (x_prefix -Os, 12,810
//! against 3,297) while it ran 14% faster, and ROTATION-HOT never kept it. An
//! unroll takes the loop away and keeps its proven counts.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use llrm_mir::program::Program;
use llrm_transforms::trial::{self, differing};

use super::trialrun::{Candidate, Trials, run};
use super::{Options, assembled, compiled_module, optimized_program, stage_files};
use crate::backend::cpu::Profile;
use crate::backend::{combiner, executed, masm};

/// The -O1 trial's loop-size limit, on a target that states one.
fn o1_unroll_limit(options: &Options) -> Option<u32> {
    if !options.pipeline.at_o1() {
        return None;
    }
    options.cpu().ok().and_then(|cpu| cpu.target().tti())?.unroll_trial_threshold()
}

/// A reversible decision of the -Os mid-end. The module is compiled again with
/// one reversed and the finished code decides whether it stays.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Dimension {
    /// DEVIATE ROTATION-TRIAL: leave unrotated the counted loops RS1 rotated.
    Unrotate,
    /// DEVIATE ROTATION-HOT: rotate the loops of an unfolded guard and
    /// uncounted trips RS1 left.
    RotateMore,
    /// DEVIATE UNROLL-OS-TRIAL: unroll the loops under this size that the -Os
    /// threshold refused.
    Unroll { limit: u32 },
    /// DEVIATE JT-LATCH-TRIAL: JumpThreading does not copy a loop latch.
    KeepLatch,
    /// DEVIATE SWITCH-LOOKUP-TRIAL: no switch becomes a lookup table.
    KeepSwitch,
    /// DEVIATE LIR-COPY-TRIAL: a copy loop of an unknown count stays a loop.
    KeepCopyLoop,
    /// DEVIATE INLINEHINT-GROWTH-TRIAL (owner x86-m64, exit 2027-03-13, row
    /// INLINEHINT-GROWTH-TRIAL): the -Os size guard binds an `inlinehint`
    /// callee too.
    KeepHintedCalls,
    /// DEVIATE INLINEHINT-LOOP-TRIAL: the same at a site in a loop, its own
    /// bundle under the same cap.
    KeepLoopCalls,
    /// DEVIATE OS-OUTLINE-TRIAL: a callee the size bound let inline, that goes
    /// with its calls, stays a call.
    OutlineCalls,
    /// DEVIATE OS-OUTLINE-HOT: the same at a site in a loop, its own bundle
    /// priced on the code the cold sites' bundle made.
    OutlineHotCalls,
    /// DEVIATE LSR-OFF-TRIAL: LoopStrengthReduce does not run.
    SkipLsr,
    /// DEVIATE CSR-OS-TRIAL: a callee-saved register's first use costs the
    /// allocator nothing. A backend decision: the mid-end is the base's.
    FreeCsr,
}

/// What the base compile noted for each dimension.
struct Noted {
    unroll: trial::Candidates,
    rotated: Vec<String>,
    left: (Vec<String>, usize),
    latched: Vec<String>,
    lookups: usize,
    /// The functions LoopStrengthReduce rewrote.
    lsr_rewrote: usize,
    copied: Vec<String>,
    hinted: Vec<String>,
    looped: Vec<String>,
    /// The distinct callees of the cold sites the size bound accepted, which
    /// the trial could keep as calls.
    accepted: usize,
    /// The same for the sites in a loop.
    accepted_hot: usize,
    /// The callee-saved first-use decisions the base's allocator made; set
    /// once the base is assembled.
    csr: usize,
}

impl Noted {
    /// Takes what the compile just made noted and forgets it.
    fn take() -> Noted {
        Noted {
            unroll: trial::take(),
            rotated: trial::take_rotated(),
            left: trial::take_left(),
            latched: trial::take_latch_copies(),
            lookups: trial::take_lookup_tables(),
            lsr_rewrote: trial::take_lsr_rewrites(),
            copied: trial::take_copy_calls(),
            hinted: trial::take_hint_yields(),
            looped: trial::take_loop_yields(),
            accepted: trial::take_accepted().iter().flat_map(|site| site.callees.iter()).collect::<BTreeSet<_>>().len(),
            accepted_hot: trial::take_accepted_hot()
                .iter()
                .flat_map(|site| site.callees.iter())
                .collect::<BTreeSet<_>>()
                .len(),
            csr: 0,
        }
    }

    fn has(
        &self,
        dimension: Dimension,
    ) -> bool {
        match dimension {
            Dimension::Unrotate => !self.rotated.is_empty(),
            Dimension::RotateMore => !self.left.0.is_empty(),
            Dimension::Unroll { .. } => !self.unroll.is_empty(),
            Dimension::KeepLatch => !self.latched.is_empty(),
            Dimension::KeepSwitch => self.lookups > 0,
            Dimension::SkipLsr => self.lsr_rewrote > 0,
            Dimension::FreeCsr => self.csr > 0,
            Dimension::KeepCopyLoop => !self.copied.is_empty(),
            Dimension::KeepHintedCalls => !self.hinted.is_empty(),
            Dimension::KeepLoopCalls => !self.looped.is_empty(),
            Dimension::OutlineCalls => self.accepted > 0,
            Dimension::OutlineHotCalls => self.accepted_hot > 0,
        }
    }
}

impl Dimension {
    /// The dimensions `options` has, in the order they are tried.
    fn of(options: &Options) -> Vec<Dimension> {
        if options.pipeline.at_o1() || !options.pipeline.for_size {
            return Vec::new();
        }
        let Some(tti) = options.cpu().ok().and_then(|cpu| cpu.target().tti()) else { return Vec::new() };
        let mut all = Vec::new();
        if tti.rotation_guard_must_fold_at_size()
            && tti.rotation_trial_at_size()
            && !llrm_support::env_flag!("LLRM_NO_UNROTATE_TRIAL")
        {
            all.push(Dimension::Unrotate);
        }
        if tti.switch_lookup_trial_at_size() && !llrm_support::env_flag!("LLRM_NO_SWITCH_LOOKUP_TRIAL") {
            all.push(Dimension::KeepSwitch);
        }
        if tti.loop_idiom_copy_trial_at_size() && !llrm_support::env_flag!("LLRM_NO_LIR_COPY_TRIAL") {
            all.push(Dimension::KeepCopyLoop);
        }
        if tti.jump_threading_latch_trial_at_size() && !llrm_support::env_flag!("LLRM_NO_JT_LATCH_TRIAL") {
            all.push(Dimension::KeepLatch);
        }
        if tti.opt_size_inline_guard_yields_to_inlinehint() && !llrm_support::env_flag!("LLRM_NO_INLINEHINT_TRIAL") {
            all.push(Dimension::KeepHintedCalls);
            if !llrm_support::env_flag!("LLRM_NO_INLINEHINT_LOOP_TRIAL") {
                all.push(Dimension::KeepLoopCalls);
            }
        }
        if let Some(limit) = tti
            .unroll_trial_at_size()
            .filter(|_| !NO_SIZE_UNROLL.with(|one| one.get()) && !llrm_support::env_flag!("LLRM_NO_SIZE_UNROLL_TRIAL"))
        {
            all.push(Dimension::Unroll { limit });
        }
        if tti.rotation_guard_must_fold_at_size()
            && tti.rotation_trial_at_size()
            && tti.rotation_hot_at_size()
            && !llrm_support::env_flag!("LLRM_NO_ROTATE_MORE_TRIAL")
        {
            all.push(Dimension::RotateMore);
        }
        if tti.lsr_off_trial_at_size() && !llrm_support::env_flag!("LLRM_NO_LSR_OFF_TRIAL") {
            all.push(Dimension::SkipLsr);
        }
        if tti.csr_trial_at_size() && !llrm_support::env_flag!("LLRM_NO_CSR_TRIAL") {
            all.push(Dimension::FreeCsr);
        }
        if tti.opt_size_inline_outline_trial() && !llrm_support::env_flag!("LLRM_NO_OUTLINE_TRIAL") {
            all.push(Dimension::OutlineCalls);
            if tti.opt_size_inline_outline_hot_sites() {
                all.push(Dimension::OutlineHotCalls);
            }
        }
        all
    }

    /// Runs `body` with this decision reversed.
    fn compile<T>(
        self,
        body: impl FnOnce() -> T,
    ) -> T {
        match self {
            Dimension::Unrotate { .. } => trial::with_unrotated(body),
            Dimension::RotateMore { .. } => trial::with_more_rotation(body),
            Dimension::Unroll { limit } => trial::with(limit, body),
            Dimension::KeepLatch => trial::with_kept_latches(body),
            Dimension::KeepSwitch => trial::with_refused_lookup_tables(body),
            Dimension::SkipLsr => trial::with_skipped_lsr(body),
            Dimension::FreeCsr => crate::greedy::greedy::with_free_csr(body),
            Dimension::KeepCopyLoop => trial::with_kept_copy_loops(body),
            Dimension::KeepHintedCalls => trial::with_kept_hinted_calls(body),
            Dimension::KeepLoopCalls => trial::with_kept_loop_calls(body),
            Dimension::OutlineCalls => trial::with_outlined_all(body),
            Dimension::OutlineHotCalls => trial::with_outlined_hot(body),
        }
    }

    /// DEVIATE LSR-OFF-TRIAL: whether the dimension is tried in a module whose
    /// largest function is past the target's cap (`Tuning::trial_builds`): one
    /// build of the module, where the loop of a long interpreter function is
    /// the whole gain (QB m32 exec.c -Os: -618 B).
    fn is_tried_past_the_cap(self) -> bool {
        matches!(self, Dimension::SkipLsr)
    }

    /// Whether the dimension changes the backend only: the mid-end's program is
    /// the base's, and the backend runs under it.
    fn is_backend(self) -> bool {
        matches!(self, Dimension::FreeCsr)
    }

    /// Whether the two compiles are priced with the loops' proven trip counts.
    /// An unroll takes the loop away, and the count it was unrolled for is
    /// what pays. A rotation leaves the loop and may hide its count
    /// (the copied guard gives it two exits), so a rotation is priced with the
    /// heuristic's trips in both shapes.
    fn prices_proven_trips(self) -> bool {
        matches!(self, Dimension::Unroll { .. })
    }

    /// Whether the two compiles are priced with each callee's body weighted by
    /// the calls that reach it. A trial that moves work between a function and
    /// its callees (a hinted callee kept as a call, a table the callee holds)
    /// is not priced by the function alone.
    fn prices_called_work(self) -> bool {
        matches!(
            self,
            Dimension::KeepLatch
                | Dimension::KeepSwitch
                | Dimension::KeepHintedCalls
                | Dimension::KeepLoopCalls
                | Dimension::OutlineCalls
                | Dimension::OutlineHotCalls
        )
    }

    /// How `rotation_work` prices its compiles: `proven` and `called`.
    fn prices(self) -> (bool, bool) {
        (self.prices_proven_trips(), self.prices_called_work())
    }

    /// Whether this is an outline dimension (OS-OUTLINE-TRIAL, OS-OUTLINE-HOT):
    /// priced last, and again on the finished modules.
    fn is_outline(self) -> bool {
        self.outline_rank() > 0
    }

    /// 0 for a dimension priced before the outlines, 1 for the cold sites'
    /// outlines, 2 for those of the sites in a loop, which are tried on the
    /// code the cold ones made.
    fn outline_rank(self) -> u8 {
        match self {
            Dimension::OutlineCalls => 1,
            Dimension::OutlineHotCalls => 2,
            _ => 0,
        }
    }

    /// The name the trial's verdict is logged under.
    fn name(self) -> &'static str {
        match self {
            Dimension::Unrotate => "unrotated",
            Dimension::RotateMore => "rotation-hot",
            Dimension::Unroll { .. } => "unroll-os",
            Dimension::KeepLatch => "keep-latch",
            Dimension::KeepSwitch => "keep-switch",
            Dimension::SkipLsr => "skip-lsr",
            Dimension::FreeCsr => "free-csr",
            Dimension::KeepCopyLoop => "keep-copy-loop",
            Dimension::KeepHintedCalls => "keep-hinted-calls",
            Dimension::KeepLoopCalls => "keep-loop-calls",
            Dimension::OutlineCalls => "outline-calls",
            Dimension::OutlineHotCalls => "outline-hot-calls",
        }
    }
}

/// `body` with every dimension of `all` reversed at once.
fn compiled_with<T>(
    all: &[Dimension],
    body: impl FnOnce() -> T,
) -> T {
    match all.split_first() {
        None => body(),
        Some((one, rest)) => one.compile(|| compiled_with(rest, body)),
    }
}

/// The words a copy of unknown length is priced at: the trips the frequency
/// model gives a loop of unknown count (a branch to stay of 31 in 32).
const UNKNOWN_COPY_WORDS: f64 = 32.0;

/// The clocks the library's copy routines take that `done` calls, which the
/// module does not define and the work would otherwise price as a call and
/// return alone: `memcpy` is `rep movsd` (startup, then a cell a word) over the
/// words a loop of unknown count runs, so a copy loop and the call LoopIdiom
/// made of it are priced alike.
fn library_cycles(
    one: &masm::Procedure,
    done: &executed::Executed,
    cpu: &Profile,
) -> f64 {
    let (Ok(startup), Ok(cell)) = (cpu.cost("rep_movs"), cpu.cost("rep_movs_cell")) else { return 0.0 };
    let runs: f64 = done
        .calls
        .iter()
        .filter_map(|(at, runs)| one.callees.get(at).map(|callee| (callee.name.trim_start_matches('_'), runs)))
        .filter(|(name, _)| matches!(*name, "memcpy" | "memmove"))
        .map(|(_, runs)| runs)
        .sum();
    runs * (startup as f64 + cell as f64 * UNKNOWN_COPY_WORDS)
}

/// What a finished module is expected to execute: instructions and memory
/// operands as `executed::work`, the branches, jumps and x87 exchanges at their
/// clocks on the CPU (a rotation trades a taken `jmp` for a copied guard, and
/// can add `fxch`es to the loop, which the work alone does not see). `None`
/// where the model has no answer.
fn rotation_work(
    built: &masm::Module,
    options: &Options,
    proven: bool,
    called: bool,
) -> Option<f64> {
    let cpu = options.cpu().ok()?;
    let own = |one: &masm::Procedure| -> Option<(f64, Vec<(String, f64)>)> {
        let done = if proven { executed::executed(&one.body)? } else { executed::executed_unproven(&one.body)? };
        let jumps = done.jump_cycles(cpu).ok()?;
        let exchanges = done.exchange_cycles(cpu).ok()?;
        let work =
            done.instructions - done.branches - done.jumps + done.memory + jumps + exchanges + done.call_cycles(cpu);
        let work = work + library_cycles(one, &done, cpu);
        let calls = done
            .calls
            .iter()
            .filter_map(|(at, runs)| one.callees.get(at).map(|callee| (callee.name.clone(), *runs)))
            .collect();
        Some((work, calls))
    };
    let each = built.procedures.iter().map(own).collect::<Option<Vec<_>>>()?;
    if !called {
        return Some(each.iter().map(|(work, _)| work).sum());
    }
    // Each function's work weighted by how often a call of the module's roots
    // runs it: a callee body is paid once for every call that reaches it. A
    // function nothing in the module calls is a root; a call along a cycle
    // adds nothing (the weights are made in one pass, callers first).
    let at: std::collections::BTreeMap<&str, usize> =
        built.procedures.iter().enumerate().map(|(index, one)| (one.name.as_str(), index)).collect();
    let mut callers = vec![0usize; each.len()];
    for (index, (_, calls)) in each.iter().enumerate() {
        for (callee, _) in calls {
            if let Some(&to) = at.get(callee.as_str()).filter(|&&to| to != index) {
                callers[to] += 1;
            }
        }
    }
    // A module that defines `main` is a program: what runs is what `main`
    // reaches, and a function nothing in the module calls is not run at all
    // (a library's other entries: a bench's driver calls one of them).
    let entry = at.get("main").copied();
    let root = |index: usize| entry.map_or(true, |main| index == main);
    let mut weight: Vec<f64> =
        callers.iter().enumerate().map(|(index, &n)| if n == 0 && root(index) { 1.0 } else { 0.0 }).collect();
    let mut ready: Vec<usize> = (0..each.len()).filter(|&index| callers[index] == 0).collect();
    while let Some(index) = ready.pop() {
        for (callee, runs) in &each[index].1 {
            let Some(&to) = at.get(callee.as_str()).filter(|&&to| to != index) else { continue };
            weight[to] += weight[index] * runs;
            callers[to] -= 1;
            if callers[to] == 0 {
                ready.push(to);
            }
        }
    }
    // What a cycle left unreached is paid once.
    let paid = |index: usize, weight: f64| {
        if weight != 0.0 {
            weight
        } else if entry.is_none() || callers[index] > 0 {
            1.0
        } else {
            0.0
        }
    };
    if llrm_support::debug::enabled("trialwork") {
        for (index, ((work, _), weight)) in each.iter().zip(&weight).enumerate() {
            eprintln!(
                "trialwork {} work={work} weight={weight} paid={}",
                built.procedures[index].name,
                paid(index, *weight)
            );
        }
    }
    Some(each.iter().zip(&weight).enumerate().map(|(index, ((work, _), weight))| work * paid(index, *weight)).sum())
}

/// The unpadded bytes of a finished module: its functions' code and its data
/// sections' images.
#[derive(Clone, Copy)]
pub struct Sizes {
    pub code: i64,
    pub data: i64,
}

impl Sizes {
    fn total(self) -> i64 {
        self.code + self.data
    }
}

thread_local! {
    static PRICED: Cell<Priced> = const { Cell::new(Priced { built: 0, sized: 0, clocked: 0 }) };
}

/// How many modules this thread's trials finished, and how many times one was
/// sized and its work priced.
#[derive(Clone, Copy, Debug)]
pub struct Priced {
    pub built: usize,
    pub sized: usize,
    pub clocked: usize,
}

/// This thread's counts, for a test that a module is priced once.
pub fn priced() -> Priced {
    PRICED.with(Cell::get)
}

fn count(more: impl FnOnce(&mut Priced)) {
    PRICED.with(|held| {
        let mut now = held.get();
        more(&mut now);
        held.set(now);
    });
}

/// A finished module and what it is worth, each price made when first asked
/// for.
#[derive(Clone)]
struct Finished {
    module: masm::Module,
    sizes: OnceCell<Option<Sizes>>,
    /// `rotation_work`, by its `proven` and `called`.
    work: RefCell<BTreeMap<(bool, bool), Option<f64>>>,
}

impl Finished {
    fn new(module: masm::Module) -> Self {
        count(|now| now.built += 1);
        Self { module, sizes: OnceCell::new(), work: RefCell::default() }
    }

    fn bytes(
        &self,
        unpadded: &dyn Fn(&masm::Module) -> Option<Sizes>,
    ) -> Option<i64> {
        self.sizes
            .get_or_init(|| {
                count(|now| now.sized += 1);
                unpadded(&self.module)
            })
            .map(Sizes::total)
    }

    fn work(
        &self,
        options: &Options,
        proven: bool,
        called: bool,
    ) -> Option<f64> {
        *self
            .work
            .borrow_mut()
            .entry((proven, called))
            .or_insert_with(
                || {
                    count(|now| now.clocked += 1);
                    rotation_work(&self.module, options, proven, called)
                },
            )
    }
}

/// A compiled variant of the module: its code, the program the backend took
/// (the leaf-fold pair assembles it again) and whether the backend folded a
/// leaf.
#[derive(Clone)]
struct Variant {
    built: Finished,
    program: Program,
    folded: bool,
    /// A function calls a locally binding callee the facts skip.
    ipra: bool,
    /// The combiner left a chain alone for its -Os size rule.
    chain: bool,
    /// Built with CSR-OS-TRIAL: assembled again under it.
    free_csr: bool,
}

/// `program` assembled, noting whether the backend folded a leaf.
fn built(
    program: Program,
    name: &str,
    options: &Options,
) -> Result<Variant, String> {
    let _ = crate::backend::leaffold::take_folded();
    let _ = trial::take_ipra_matters();
    let _ = combiner::left_at_size();
    let built = Finished::new(assembled(&program, name, options)?);
    let ipra = trial::take_ipra_matters();
    let chain = combiner::left_at_size();
    Ok(Variant {
        built,
        program,
        folded: crate::backend::leaffold::take_folded(),
        ipra,
        chain,
        free_csr: crate::greedy::greedy::csr_free(),
    })
}

/// DEVIATE LEAF-FOLD-TRIAL: where the backend folded a leaf's constant into the
/// branching block, the module is assembled again without the fold and the
/// smaller one kept. Decided once, on the variant the other trials chose,
/// not in each of them: the pair doubled every variant's assembly.
fn with_leaf_trial(
    variant: Variant,
    name: &str,
    options: &Options,
    unpadded: &dyn Fn(&masm::Module) -> Option<Sizes>,
) -> Result<Finished, String> {
    let mut variant = variant;
    let smaller_than = |first: &Finished, second: &Finished| {
        matches!(
            (first.bytes(unpadded), second.bytes(unpadded)),
            (Some(a), Some(b)) if b < a
        )
    };
    // The module assembled again under each trial's setting; a trial kept stays
    // on for the ones after it.
    let (mut ipra_on, mut chain_on) = (false, false);
    let remade = |ipra_on: bool, chain_on: bool| {
        let again = || {
            if variant.free_csr {
                crate::greedy::greedy::with_free_csr(|| assembled(&variant.program, name, options))
            } else {
                assembled(&variant.program, name, options)
            }
        };
        combiner::rebuilding(chain_on, || if ipra_on { trial::with_ipra_binds_local(again) } else { again() })
            .map(Finished::new)
    };
    // DEVIATE IPRA-OS-TRIAL: the module assembled with the locally binding
    // callees' register facts, kept where the object is smaller.
    if variant.ipra && ipra_trial(options) {
        let second = remade(true, false)?;
        ipra_on = smaller_than(&variant.built, &second);
        if llrm_support::debug::enabled("trial") {
            eprintln!("trial ipra-local: {}", if ipra_on { "kept" } else { "put back" });
        }
        if ipra_on {
            variant.built = second;
        }
    }
    // COMBINER-OS-TRIAL: where the combiner left a chain
    // for its size rule, the module is assembled with the rule lifted and kept
    // where it is smaller (clocks break a tie).
    if variant.chain && combiner_trial(options) {
        let second = remade(ipra_on, true)?;
        chain_on = pays(&variant.built, &second, options, (false, false), unpadded);
        if llrm_support::debug::enabled("trial") {
            eprintln!("trial combiner-os: {}", if chain_on { "kept" } else { "put back" });
        }
        if chain_on {
            variant.built = second;
        }
    }
    if !variant.folded || !leaf_fold_trial(options) {
        if ipra_on || chain_on {
            stage_files(options, "", &variant.built.module)?;
        }
        return Ok(variant.built);
    }
    let second = crate::backend::leaffold::without(|| remade(ipra_on, chain_on))?;
    let smaller = smaller_than(&variant.built, &second);
    if llrm_support::debug::enabled("trial") {
        eprintln!("trial leaffold: {}", if smaller { "put back" } else { "kept" });
    }
    let chosen = if smaller { second } else { variant.built };
    stage_files(options, "", &chosen.module)?;
    Ok(chosen)
}

/// Whether `second` replaces `first`: `trial::chooses_at_size_priced` on the
/// unpadded bytes, the clocks (`rotation_work`, by `proven` and `called`)
/// priced only on a tie.
fn pays(
    first: &Finished,
    second: &Finished,
    options: &Options,
    (proven, called): (bool, bool),
    unpadded: &dyn Fn(&masm::Module) -> Option<Sizes>,
) -> bool {
    let (Some(kept), Some(other)) = (first.bytes(unpadded), second.bytes(unpadded)) else { return false };
    trial::chooses_at_size_priced(other - kept, || {
        let priced = |one: &Finished| one.work(options, proven, called);
        priced(first).zip(priced(second)).map(|(was, is)| was - is).ok_or(())
    })
    .unwrap_or(false)
}

/// Whether the module is assembled with and without COMBINER-OS-TRIAL: a size
/// build.
fn combiner_trial(options: &Options) -> bool {
    options.cpu().is_ok_and(|cpu| cpu.size) && !combiner::trial_off()
}

/// Whether the module is assembled with and without IPRA-OS-TRIAL: a size
/// build on a target that has it.
fn ipra_trial(options: &Options) -> bool {
    options.cpu().is_ok_and(|cpu| cpu.size && cpu.target().tti().is_some_and(|tti| tti.ipra_trial_at_size()))
        && !llrm_support::env_flag!("LLRM_NO_IPRA_TRIAL")
}

/// Whether the module is assembled with and without LEAF-FOLD-OS: a size build
/// on a target that folds.
fn leaf_fold_trial(options: &Options) -> bool {
    options.cpu().is_ok_and(|cpu| cpu.size) && options.arch.leaf_fold_at_size()
}

/// How many of `full` -Os trial builds `module` makes (`Tti::trial_builds`):
/// an -Os dimension re-runs the mid-end over the whole module, so the bound is
/// read on its largest function, counted on its own IR.
fn trial_builds(
    module: &llrm_mir::module::Module,
    options: &Options,
    full: usize,
) -> usize {
    let largest = module.functions().map(|(_, _, function)| function.live_instructions()).max().unwrap_or(0);
    options
        .cpu()
        .ok()
        .and_then(|cpu| Some((cpu.size, cpu.target().tti()?)))
        .map_or(full, |(size, tti)| tti.trial_builds(size, largest, full))
}

/// `module` compiled as `compiled_module` does and, where the target has
/// trials, again with one decision reversed at a time, each kept if the
/// finished code prices better: at -O1 UNROLL-O1-TRIAL
/// (`Tti::unroll_trial_threshold`), at -Os the dimensions of [`Dimension`].
/// `bytes` is the size of a compiled module as the caller will write it,
/// `unpadded` the same without the padding between functions (a layout shift of
/// one function is not a code-size win); `None` leaves the first compile.
pub fn compiled_module_trying(
    module: llrm_mir::module::Module,
    name: &str,
    options: &Options,
    bytes: &dyn Fn(&masm::Module) -> Option<i64>,
    unpadded: &dyn Fn(&masm::Module) -> Option<Sizes>,
) -> Result<masm::Module, String> {
    if let Some(limit) = o1_unroll_limit(options) {
        return compiled_module_at_o1(module, name, options, limit, bytes);
    }
    let dimensions = Dimension::of(options);
    // Each dimension is built alone and again with the others kept.
    let budget = trial_builds(&module, options, 2 * dimensions.len());
    // Past the cap only the dimensions that cost one build each are tried.
    let (dimensions, budget) = if budget == 0 {
        let single: Vec<Dimension> = dimensions.into_iter().filter(|one| one.is_tried_past_the_cap()).collect();
        let builds = single.len();
        (single, builds)
    } else {
        (dimensions, budget)
    };
    if dimensions.is_empty() {
        if !leaf_fold_trial(options) && !ipra_trial(options) && !combiner_trial(options) {
            return compiled_module(module, name, options);
        }
        return crate::backend::assemble::memoized(|| {
            let variant = built(optimized_program(module, options)?, name, options)?;
            Ok(with_leaf_trial(variant, name, options, unpadded)?.module)
        });
    }
    crate::backend::assemble::memoized(|| compiled_module_at_size(module, name, options, &dimensions, budget, unpadded))
}

/// UNROLL-O1-TRIAL: the loops under the trial size unrolled by the pin's
/// threshold, kept if the object is no larger and the code does no more work.
fn compiled_module_at_o1(
    module: llrm_mir::module::Module,
    name: &str,
    options: &Options,
    limit: u32,
    bytes: &dyn Fn(&masm::Module) -> Option<i64>,
) -> Result<masm::Module, String> {
    let _ = trial::take();
    let kept = optimized_program(module.clone(), options)?;
    if trial::take().is_empty() {
        return assembled(&kept, name, options);
    }
    let mut again = options.clone();
    again.dump = None;
    let other = trial::with(limit, || optimized_program(module.clone(), &again))?;
    let kept = assembled(&kept, name, options)?;
    let other = assembled(&other, name, &again)?;
    let price = |built: &masm::Module| -> Option<(i64, f64)> {
        let work = built.procedures.iter().map(|one| executed::work(&one.body)).sum::<Option<f64>>()?;
        Some((bytes(built)?, work))
    };
    let (Some(kept_price), Some(other_price)) = (price(&kept), price(&other)) else { return Ok(kept) };
    let added = other_price.0 - kept_price.0;
    let saved = (kept_price.1 - other_price.1).round() as i64;
    let rate = options.cpu().ok().and_then(|cpu| cpu.target().tti()).map_or(0, |tti| tti.unroll_milliclocks_per_byte());
    let pays = trial::keeps_at_o1(saved, added, rate);
    if llrm_support::debug::enabled("trial") {
        eprintln!("trial unroll: {added:+} bytes, {saved:+} work saved: {}", if pays { "kept" } else { "put back" });
    }
    if pays && options.dump.is_some() {
        // The stage files are the compile that was put back: the kept one is
        // dumped.
        trial::with(limit, || optimized_program(module, options))?;
    }
    Ok(if pays { other } else { kept })
}

/// The x86 side of [`run`]: a state is the dimensions accepted, built as one
/// compile with every one of them reversed.
struct Size<'a> {
    module: &'a llrm_mir::module::Module,
    name: &'a str,
    options: &'a Options,
    again: &'a Options,
    unpadded: &'a dyn Fn(&masm::Module) -> Option<Sizes>,
    /// The code before OS-OUTLINE-TRIAL was kept, decided on the finished
    /// modules.
    without_outline: Option<Variant>,
    /// The base compile the dimensions are priced against.
    base: Variant,
}

impl Size<'_> {
    /// The work `one`, a build of `dimension`, saves over the base; 0 where
    /// either is unpriced.
    fn saved(
        &self,
        dimension: Dimension,
        one: &Variant,
    ) -> f64 {
        let (proven, called) = dimension.prices();
        let work = |one: &Variant| one.built.work(self.options, proven, called);
        work(&self.base).zip(work(one)).map_or(0.0, |(base, now)| base - now)
    }

    /// `Trials::extend` for `dimension`, timed by its caller.
    fn extended(
        &mut self,
        dimension: Dimension,
        accepted: &Vec<Dimension>,
        best: &Variant,
        alone: bool,
    ) -> Result<Option<Candidate<Vec<Dimension>, Variant>>, String> {
        let mut next = accepted.clone();
        next.push(dimension);
        // A backend dimension leaves the mid-end's program as the code so far
        // made it.
        let program = if dimension.is_backend() {
            best.program.clone()
        } else {
            compiled_with(&next, || optimized_program(self.module.clone(), self.again))?
        };
        let _ = Noted::take();
        if alone && !dimension.is_backend() {
            let cut = differing(&best.program.modules[0], &program.modules[0]);
            if llrm_support::debug::enabled("trial") {
                eprintln!("trial: {} of the functions differ: {cut:?}", cut.len());
            }
            if cut.is_empty() {
                return Ok(None);
            }
        }
        let backend: Vec<Dimension> = next.iter().copied().filter(|one| one.is_backend()).collect();
        let variant = compiled_with(&backend, || built(program, self.name, self.again))?;
        Ok(Some(Candidate { state: next, built: variant }))
    }
}

impl Trials for Size<'_> {
    type Trial = Dimension;
    type State = Vec<Dimension>;
    type Built = Variant;

    fn extend(
        &mut self,
        dimension: Dimension,
        accepted: &Vec<Dimension>,
        best: &Variant,
        alone: bool,
    ) -> Result<Option<Candidate<Vec<Dimension>, Variant>>, String> {
        llrm_support::debug::timed_by(
            || format!("trial {}", dimension.name()),
            || self.extended(dimension, accepted, best, alone),
        )
    }

    fn keeps(
        &self,
        dimension: Dimension,
        kept: &Variant,
        now: &Variant,
        _alone: bool,
    ) -> bool {
        let pays = pays(&kept.built, &now.built, self.options, dimension.prices(), self.unpadded);
        if llrm_support::debug::enabled("trial") {
            let bytes = |one: &Variant| one.built.bytes(self.unpadded);
            eprintln!(
                "trial {}: {:?} -> {:?} bytes: {}",
                dimension.name(),
                bytes(kept),
                bytes(now),
                if pays { "kept" } else { "put back" }
            );
        }
        pays
    }

    /// The least added over the base, the most work saved breaking a tie.
    fn order(
        &self,
        (first, one): (Dimension, &Variant),
        (second, other): (Dimension, &Variant),
    ) -> std::cmp::Ordering {
        // Each is priced: it was kept over the base.
        let bytes = |variant: &Variant| variant.built.bytes(self.unpadded).unwrap_or(i64::MAX);
        bytes(one).cmp(&bytes(other)).then_with(|| self.saved(second, other).total_cmp(&self.saved(first, one)))
    }

    /// The outlines last, the sites in a loop after the cold ones.
    fn rank(
        &self,
        dimension: Dimension,
    ) -> u8 {
        dimension.outline_rank()
    }

    /// A dimension with no function differing is not built again.
    fn retries_unchanged(&self) -> bool {
        false
    }

    fn adopted(
        &mut self,
        dimension: Dimension,
        before: &Variant,
    ) {
        // the code before the first outline that stayed
        if dimension == Dimension::OutlineCalls || (dimension.is_outline() && self.without_outline.is_none()) {
            self.without_outline = Some(before.clone());
        }
    }
}

/// The -Os trials. The base compile notes what each dimension could reverse.
/// Each noted dimension is compiled against the base alone, priced on the
/// whole module (its unchanged functions taken from the base's build,
/// `assemble::memoized`) and kept or put back; the dimensions that stay are
/// added one at a time and priced against the code so far. The mid-end runs `1
/// + k` times for `k` noted dimensions, plus one for each that stays after the
/// first, where nesting them ran it `2^k` times.
fn compiled_module_at_size(
    module: llrm_mir::module::Module,
    name: &str,
    options: &Options,
    dimensions: &[Dimension],
    budget: usize,
    unpadded: &dyn Fn(&masm::Module) -> Option<Sizes>,
) -> Result<masm::Module, String> {
    let _ = Noted::take();
    let (mut noted, base) = llrm_support::debug::timed("trial base", || {
        let base_program = optimized_program(module.clone(), options)?;
        let noted = Noted::take();
        let _ = crate::greedy::greedy::take_csr_decisions();
        let base = built(base_program, name, options)?;
        Ok::<_, String>((noted, base))
    })?;
    noted.csr = crate::greedy::greedy::take_csr_decisions();
    // OS-OUTLINE-TRIAL's compile cost grows with its candidates, its gain does
    // not: a module of many candidate callees is not tried
    // (`Tti::opt_size_inline_outline_max_callees`).
    let outline_callees =
        options.cpu().ok().and_then(|cpu| cpu.target().tti()).and_then(|tti| tti.opt_size_inline_outline_max_callees());
    let active: Vec<Dimension> = dimensions
        .iter()
        .copied()
        .filter(|one| noted.has(*one))
        .filter(|one| match one {
            Dimension::OutlineCalls => outline_callees.is_none_or(|most| noted.accepted <= most),
            Dimension::OutlineHotCalls => outline_callees.is_none_or(|most| noted.accepted_hot <= most),
            _ => true,
        })
        .collect();
    if active.is_empty() {
        return Ok(with_leaf_trial(base, name, options, unpadded)?.module);
    }
    let mut again = options.clone();
    again.dump = None;
    let mut search =
        Size { module: &module, name, options, again: &again, unpadded, without_outline: None, base: base.clone() };
    // The first dimension kept is the variant priced against the base, the
    // largest saving first; each further one is added to it and priced
    // against the code so far (x_popcount: the unrotated loops and the hot
    // rotations each paid alone and cost clocks together). A dimension that
    // saved nothing alone is tried once more there (a QB module at arm64: the
    // loop calls, -144 B once the hinted calls are kept). OS-OUTLINE-TRIAL
    // stays last: it is decided again on the finished modules, against the
    // code the others made.
    let (accepted, chosen) = run(&mut search, &active, Vec::new(), base, budget)?;
    let without_outline = search.without_outline;
    if accepted.is_empty() {
        return Ok(with_leaf_trial(chosen, name, options, unpadded)?.module);
    }
    // The stage files written so far are the base compile's: the module the
    // kept decisions made is dumped again.
    if options.dump.is_some() {
        compiled_with(&accepted, || optimized_program(module.clone(), options))?;
    }
    stage_files(options, "", &chosen.built.module)?;
    let Some(without) = without_outline else {
        return Ok(with_leaf_trial(chosen, name, options, unpadded)?.module);
    };
    let (without, with) =
        (with_leaf_trial(without, name, options, unpadded)?, with_leaf_trial(chosen, name, options, unpadded)?);
    let smaller = matches!(
        (without.bytes(unpadded), with.bytes(unpadded)),
        (Some(a), Some(b)) if a < b
    );
    if llrm_support::debug::enabled("trial") {
        eprintln!("trial outline-calls finished: {}", if smaller { "put back" } else { "kept" });
    }
    let picked = if smaller { without } else { with }.module;
    stage_files(options, "", &picked)?;
    Ok(picked)
}

thread_local! {
    static NO_SIZE_UNROLL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `body` with UNROLL-OS-TRIAL off: the compile it would be compared with.
pub fn without_size_unroll<T>(body: impl FnOnce() -> T) -> T {
    let before = NO_SIZE_UNROLL.with(|one| one.replace(true));
    let made = body();
    NO_SIZE_UNROLL.with(|one| one.set(before));
    made
}

#[cfg(test)]
mod tests {
    use llrm_transforms::trial::chooses_at_size_priced;

    /// Whether a compile `added` bytes larger that saves `saved` work replaces
    /// the kept one, whatever the dimension.
    fn chosen(
        added: i64,
        saved: Option<f64>,
    ) -> bool {
        chooses_at_size_priced(added, || saved.ok_or(())).unwrap_or(false)
    }

    /// The -Os trials weighed clocks against bytes, each by its own rule:
    /// m32 put back an unrotated `mv` 3 B smaller for +54% work, and kept
    /// rotations and unrolls that grew the object for less work. At -Os bytes
    /// decide; clocks only break a tie (ruling of 2026-11-28).
    #[test]
    fn at_os_a_byte_fewer_wins_whatever_it_costs_in_clocks() {
        assert!(chosen(-1, Some(-1e9)), "1 B smaller put back");
        assert!(chosen(-1, None), "1 B smaller, unpriced, put back");
        assert!(!chosen(1, Some(999.0)), "1 B larger kept");
    }

    #[test]
    fn at_os_clocks_break_a_tie_in_bytes() {
        assert!(chosen(0, Some(1.0)), "as small and faster put back");
        assert!(!chosen(0, Some(-1.0)), "as small and slower kept");
        assert!(!chosen(0, Some(0.0)), "a full tie replaced the pass's result");
        assert!(!chosen(0, None), "an unpriced tie replaced the pass's result");
    }
}
