//! DEVIATE ROTATION-TRIAL-ARM64 and ROTATION-HOT-ARM64 (beyond the pin; owner
//! arm64, exit 2027-03-13, review 2027-01-14): the x86 driver's trial
//! (`llrm_codegen::driver::trial`) for the arm64 driver.
//!
//! # How it works
//! At -Os the pass rotates a counted loop whose copied guard does not fold, and
//! leaves an uncounted one (`Tti::rotation_guard_must_fold_at_size`), noting
//! both. A module with a noted loop is compiled again with the decision
//! reversed, and the finished code decides. Every trial here keeps the other
//! compile by the -Os choice (`trial::chooses_at_size`): fewer bytes, a tie
//! broken by the work.
//!
//! DEVIATE OS-INLINE-TRIAL (owner arm64, exit 2026-12-31): the
//! calls the -Os size guard refused and the pin's cost accepts are built
//! inlined in a second compile, group by group (`trial::accepted`), and kept
//! by the -Os choice, a tie broken by the call-weighted work ([`weighted`],
//! [`keeps_inlined`]). The weighting differs on purpose
//! from the trials above, which read `work` per function alone (row
//! ARM64-TRIAL-CALL-REACH): a copy inlined in a loop would otherwise read as
//! that many runs against one run of the callee it replaces.
//!
//! DEVIATE SD535 (owner arm64, exit 2026-12-31): the pin expands a
//! divide by a constant at -Os and keeps it at `minsize`. A module with such a
//! divide is compiled both ways, and the divides are kept by the -Os choice
//! ([`keeps_divided`]).
//!
//! # Price
//! [`price`]: bytes are four a word plus the pool; work is `executed` of each
//! function after allocation: instructions, memory operands, taken branches and
//! jumps, by the branch odds and proven trips. The unrotated decision reads it
//! as laid out ([`add`]): by the odds placement read, a loop's guard entering
//! as often as the loop continues ([`guards`]). Priced before layout, the
//! unrotated recsum read 293 against 136.5 for the same 10005 instructions: a
//! `b` to the next block per trip that placement removes. ROTATION-HOT and
//! GM-TRIAL keep the price before layout their limits were set on. The count
//! the harness reports is what the keep is checked against, not this model.

use llrm_codegen::backend::executed;
use llrm_codegen::model::lir::{BlockOdds, LirBlock, LirBody};
use llrm_support::hash::HashMap;

use crate::emit::Function;
use crate::frame::Lowered;
use crate::layout::Likelihood;
use crate::machine::Platform;
use crate::mc::inst::Inst;
use crate::mfunc::{MBlock, MFunc, Op};

/// What a finished module costs: its bytes and the work it is expected to
/// execute, before layout (`work`: ROTATION-HOT and GM-TRIAL keep what their
/// limits were set on) and as laid out (`laid_out`: the unrotated trial).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Price {
    pub bytes: i64,
    pub work: f64,
    pub laid_out: f64,
    /// Divides executed: slow, so a clock more than a unit of `work`.
    pub divides: f64,
    /// `work` with each function counted as often as the module calls it
    /// ([`weighted`]); NaN where a call could not be read.
    pub weighted: f64,
}

thread_local! {
    static PRICED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static UNMERGED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static MERGED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static WORK: std::cell::Cell<Option<(f64, f64, f64)>> = const { std::cell::Cell::new(None) };
    static SHAPES: std::cell::RefCell<Vec<Shape>> = const { std::cell::RefCell::new(Vec::new()) };
    static DIVIDES_KEPT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the compile that keeps a divide by a constant a divide at -Os is
/// running (SD535).
pub fn divides_kept() -> bool {
    DIVIDES_KEPT.with(std::cell::Cell::get)
}

/// Runs `body` keeping the divides by a constant at -Os.
pub fn keeping_divides<T>(body: impl FnOnce() -> T) -> T {
    let before = DIVIDES_KEPT.with(|cell| cell.replace(true));
    let value = body();
    DIVIDES_KEPT.with(|cell| cell.set(before));
    value
}

/// Whether `module` has a function at -Os (not `minsize`) that divides by a
/// constant: the one the SD535 trial has something to decide for.
pub fn divides_by_constant(module: &llrm_mir::module::Module) -> bool {
    use llrm_mir::module::Operand;
    use llrm_mir::opcode::{Attribute, BinaryOp, Opcode};
    let flagged = |function: &llrm_mir::module::Function, name: &str| {
        function.attrs.iter().any(|attr| matches!(attr, Attribute::Flag(flag) if flag == name))
    };
    module
        .functions()
        .any(
            |(_, _, function)| flagged(function, "optsize")
                && !flagged(function, "minsize")
                && function.layout().iter().flat_map(|block| function.iter_block(*block)).any(|inst| {
                    let inst = function.instruction(inst);
                    matches!(
                        inst.opcode,
                        Opcode::Binary(BinaryOp::SDiv | BinaryOp::UDiv | BinaryOp::SRem | BinaryOp::URem)
                    )
                        && matches!(inst.operands.get(1), Some(Operand::Constant(_)))
                }),
        )
}

/// Clocks a unit of `work` takes on a wide core, and a divide: recsum -Os ran
/// 10 a trip around one `sdiv` and 2.6 a trip around the 8-instruction
/// expansion (modelled, M1).
const CLOCKS_PER_WORK: f64 = 0.3;
const CLOCKS_PER_DIVIDE: f64 = 8.0;

/// Whether the compile that keeps the divides by a constant (`divided`) is
/// kept over the pin's expansion (`expanded`), a tie broken by the clocks.
pub fn keeps_divided(
    expanded: Price,
    divided: Price,
) -> bool {
    chooses(expanded, divided, |price| CLOCKS_PER_WORK * price.work + CLOCKS_PER_DIVIDE * price.divides)
}

/// Whether the compile that merges no global of an `optsize` function is
/// running.
pub fn unmerged() -> bool {
    UNMERGED.with(std::cell::Cell::get)
}

/// Runs `body` with GlobalMerge as the pin has it: nothing at -Os.
pub fn without_merge<T>(body: impl FnOnce() -> T) -> T {
    let before = UNMERGED.with(|cell| cell.replace(true));
    let value = body();
    UNMERGED.with(|cell| cell.set(before));
    value
}

/// Notes `count` globals GM-OPTSIZE merged that the pin would not.
pub fn note_merged(count: usize) {
    MERGED.with(|cell| cell.set(cell.get() + count));
}

/// The globals noted since the last call.
pub fn take_merged() -> usize {
    MERGED.with(|cell| cell.replace(0))
}

/// Bytes of each function by symbol, as [`price`] counts them: what
/// `trial::accepted` compares per group of inlined sites.
pub fn bytes_by_function(functions: &[Function]) -> std::collections::BTreeMap<String, i64> {
    functions
        .iter()
        .map(|function| {
            let words: usize = function.blocks.iter().map(crate::emit::words).sum();
            let pool: usize = function.pool.iter().map(|entry| entry.bytes.len()).sum();
            (function.symbol.clone(), 4 * words as i64 + pool as i64)
        })
        .collect()
}

/// DEVIATE GM-TRIAL: whether the compile that merges nothing at -Os is kept
/// over `kept`, a tie broken by the work. A merged base held across a call
/// took a callee-saved register and a frame (QuickrBasic prnval.c -Os +12 B,
/// nhstutil.c +20 B).
pub fn keeps_unmerged(
    kept: Price,
    other: Price,
) -> bool {
    chooses(kept, other, |price| price.work)
}

/// One finished function for [`weighted`]: its work per call, and the calls it
/// makes with how often each runs per call of it.
#[derive(Clone)]
struct Shape {
    name: String,
    work: f64,
    calls: Vec<(String, f64)>,
}

/// Each function's work times the calls it takes: a callee kept apart runs
/// once per call of it, not once. Summing the functions alone counts a copy
/// inlined at a loop site as that many runs and the callee it replaces as
/// one (gline -Os: `cut` into the clip loop, 144 B smaller, read 3% slower
/// by `work`). A function nothing in the module calls runs once; a function
/// in a cycle is taken once (the back edge is dropped). NaN where the work or
/// a call could not be read.
fn weighted(shapes: &[Shape]) -> f64 {
    let at: HashMap<&str, usize> = shapes.iter().enumerate().map(|(at, shape)| (shape.name.as_str(), at)).collect();
    if shapes.iter().any(|shape| shape.work.is_nan()) {
        return f64::NAN;
    }
    // Callers before callees: a depth-first order over the call edges, a back
    // edge ignored.
    let mut order = Vec::with_capacity(shapes.len());
    let mut state = vec![0u8; shapes.len()];
    for root in 0..shapes.len() {
        if state[root] != 0 {
            continue;
        }
        let mut stack = vec![(root, 0usize)];
        while let Some((now, next)) = stack.pop() {
            if state[now] == 0 {
                state[now] = 1;
            }
            let edges = &shapes[now].calls;
            if let Some(callee) =
                edges.iter().skip(next).enumerate().find_map(|(skip, (name, _))| {
                    at.get(name.as_str()).filter(|&&to| state[to] == 0).map(|&to| (skip, to))
                })
            {
                stack.push((now, next + callee.0 + 1));
                stack.push((callee.1, 0));
            } else {
                state[now] = 2;
                order.push(now);
            }
        }
    }
    order.reverse();
    let mut times = vec![0.0f64; shapes.len()];
    let mut called = vec![false; shapes.len()];
    let position: HashMap<usize, usize> = order.iter().enumerate().map(|(place, &one)| (one, place)).collect();
    for &one in &order {
        for (name, _) in &shapes[one].calls {
            if let Some(&to) = at.get(name.as_str())
                && position[&to] > position[&one]
            {
                called[to] = true;
            }
        }
    }
    for &one in &order {
        let runs = if called[one] { times[one] } else { 1.0 };
        times[one] = runs;
        for (name, per_call) in &shapes[one].calls {
            if let Some(&to) = at.get(name.as_str())
                && position[&to] > position[&one]
            {
                times[to] += runs * per_call;
            }
        }
    }
    shapes.iter().zip(&times).map(|(shape, runs)| shape.work * if *runs > 0.0 { *runs } else { 1.0 }).sum()
}

/// The callee of each call and tail call of `function`, in block order.
fn callees(function: &MFunc) -> Vec<Option<String>> {
    function
        .blocks
        .iter()
        .flat_map(|block| block.ops.iter())
        .filter_map(|op| match op {
            Op::Call { callee, .. } => Some(match callee {
                crate::mfunc::Callee::Symbol(name) => Some(name.clone()),
                crate::mfunc::Callee::Register(_) => None,
            }),
            Op::Return { tail: Some(callee), .. } => Some(match callee {
                crate::mfunc::Callee::Symbol(name) => Some(name.clone()),
                crate::mfunc::Callee::Register(_) => None,
            }),
            // A call the selector made after the ops (a libcall, an atomic
            // helper).
            Op::I(Inst::Branch { link: true, target }) => Some(match target {
                crate::mc::inst::Target::Symbol { name, .. } => Some(name.clone()),
                _ => None,
            }),
            Op::I(Inst::BranchReg { link: true, .. }) => Some(None),
            _ => None,
        })
        .collect()
}

/// Starts summing the work of the functions lowered on this thread.
pub fn start() {
    SHAPES.with(|shapes| shapes.borrow_mut().clear());
    WORK.with(|work| work.set(Some((0.0, 0.0, 0.0))));
}

/// Adds a finished function's work, where [`start`] was called, through the
/// shared `executed` (spill code and reloads counted): the machine function
/// before layout, and the blocks layout placed with the odds it placed them by.
pub fn add(
    function: &MFunc,
    blocks: &[Lowered],
    likelihood: &Likelihood,
) -> Option<Priced> {
    if !pricing() {
        return None;
    }
    let work =
        |body: &LirBody| executed::executed(body).map(|one| one.instructions + one.memory + one.taken + one.jumps);
    let before = crate::lir_body::to_lir(function).ok().map(|lowered| lowered.body);
    let early = before.as_ref().and_then(work);
    // A function the layout cannot be read for is priced as it was.
    // Layout moves jumps, it does not make code run a thousand times more: a
    // laid-out estimate past `LAID_OUT_LIMIT` times the unplaced one is the
    // model's frequency running away (a recursive `chop` read 5e11 for 10300),
    // and the function is priced as it was.
    let placed = finished(function, blocks, likelihood)
        .as_ref()
        .and_then(work)
        .filter(|placed| early.is_none_or(|early| *placed <= LAID_OUT_LIMIT * early.max(1.0)))
        .or(early);
    let is_divide = |one: &llrm_codegen::model::lir::Insn| {
        one.what
            .as_ref()
            .and_then(|what| what.name.as_deref())
            .is_some_and(|name| name.starts_with("SDIV") || name.starts_with("UDIV"))
    };
    let divides = before.as_ref().and_then(|body| executed::count_where(body, &is_divide));
    // The calls the work weighs a callee by: the k-th call of the body is the
    // k-th call op; a count that differs leaves the work unweighted (NaN).
    let calls = before.as_ref().and_then(|body| {
        let runs = executed::executed(body)?;
        // `calls` also lists every return: only a call or a tail jump is one.
        let named: HashMap<i64, bool> = body
            .blocks
            .iter()
            .flat_map(|block| block.insns.iter())
            .map(|one| {
                let name = one.what.as_ref().and_then(|what| what.name.as_deref()).unwrap_or_default();
                (one.at, name.starts_with("CALL") || name.starts_with("TCRETURN") || name == "BL" || name == "BLR")
            })
            .collect();
        let mut at: Vec<(i64, f64)> =
            runs.calls.into_iter().filter(|(at, _)| named.get(at).copied().unwrap_or(false)).collect();
        at.sort_by_key(|(at, _)| *at);
        let names = callees(function);
        (names.len() == at.len()).then(|| {
            names.into_iter().zip(at).filter_map(|(name, (_, per_call))| name.map(|name| (name, per_call))).collect()
        })
    });
    let priced = Priced {
        shape: Shape {
            name: function.name.clone(),
            work: if calls.is_some() { early.unwrap_or(f64::NAN) } else { f64::NAN },
            calls: calls.unwrap_or_default(),
        },
        early,
        placed,
        divides,
    };
    note(&priced);
    Some(priced)
}

/// One function's share of the price [`add`] sums, kept so a function lowered
/// again unchanged adds what it added the first time.
#[derive(Clone)]
pub struct Priced {
    shape: Shape,
    early: Option<f64>,
    placed: Option<f64>,
    divides: Option<f64>,
}

/// Whether [`start`] was called: the functions lowered now are priced.
pub fn pricing() -> bool {
    WORK.with(|work| work.get()).is_some()
}

/// Adds `priced` to the sums since [`start`].
pub fn note(priced: &Priced) {
    PRICED.with(|count| count.set(count.get() + 1));
    SHAPES.with(|shapes| shapes.borrow_mut().push(priced.shape.clone()));
    WORK.with(|cell| {
        // A function with no finite estimate poisons the sum: no work saved is
        // claimed.
        cell.set(cell.get().map(|(one, two, three)| {
            (
                priced.early.map_or(f64::NAN, |now| one + now),
                priced.placed.map_or(f64::NAN, |now| two + now),
                priced.divides.map_or(f64::NAN, |now| three + now),
            )
        }));
    });
}

/// How many times the unplaced work the laid-out work of a function may be:
/// the taken branches and jumps layout adds are a few times the instructions.
const LAID_OUT_LIMIT: f64 = 8.0;

/// The finished `blocks` of `function` as a body: what runs is the placed
/// code's, a loop's test copied into its latch and a `b` to the next block
/// gone, not the selector's order (the unrotated recsum -Os read 293 against
/// the rotated 136.5 for the same 10005 instructions). `None` for a function
/// that jumps through a table, whose edges the blocks do not state, or whose
/// layout kept the selector's order and read no odds.
fn finished(
    function: &MFunc,
    blocks: &[Lowered],
    likelihood: &Likelihood,
) -> Option<LirBody> {
    let indirect = |inst: &Inst| matches!(inst, Inst::Label(_) | Inst::BranchReg { link: false, .. });
    if likelihood.is_empty() || blocks.iter().flat_map(|block| &block.insts).any(indirect) {
        return None;
    }
    let guards = guards(function);
    let mut placed = function.clone();
    placed.alloc_odds = None;
    placed.blocks = blocks
        .iter()
        .map(|block| MBlock {
            label: block.label.clone(),
            ops: block.insts.iter().filter(|inst| !inst.is_directive()).cloned().map(Op::I).collect::<Vec<_>>().into(),
        })
        .collect();
    let mut body = crate::lir_body::to_lir(&placed).ok()?.body;
    let at_of: HashMap<&str, usize> = blocks.iter().enumerate().map(|(at, block)| (block.label.as_str(), at)).collect();
    let mut shaped = Vec::with_capacity(blocks.len());
    for (at, block) in blocks.iter().enumerate() {
        let mut succ: Vec<i64> = block
            .insts
            .iter()
            .filter_map(crate::layout::label_of)
            .filter_map(|label| at_of.get(label))
            .map(|&to| to as i64)
            .collect();
        let ends =
            matches!(
                block.insts.last(),
                Some(Inst::Branch { link: false, .. } | Inst::Ret { .. } | Inst::Brk { .. })
            );
        if !ends && at + 1 < blocks.len() {
            succ.push(at as i64 + 1);
        }
        for &to in &succ {
            let edge = (block.label.clone(), blocks[to as usize].label.clone());
            if let Some(&numerator) = likelihood.get(&edge) {
                body.odds.taken.insert((at as i64, to), numerator);
            }
        }
        // The guard may have taken its preheader in: its edge goes to the
        // preheader or the header itself.
        if let Some(guard) = guards.iter().find(|guard| guard.block == block.label)
            && let Some(&continues) = likelihood.get(&guard.latch)
            && let Some(&into) = succ.iter().find(|&&to| guard.enters.contains(&blocks[to as usize].label))
            && let [one, two] = succ[..]
        {
            let out = if one == into { two } else { one };
            body.odds.taken.insert((at as i64, into), continues);
            body.odds.taken.insert((at as i64, out), (BlockOdds::CERTAIN as u32).saturating_sub(continues));
        }
        let was = &body.blocks[at];
        shaped.push(LirBlock { succ: succ.into(), insns: was.insns.clone(), ..LirBlock::new(was.at, Vec::new()) });
    }
    body.blocks = llrm_codegen::model::lir::shared(shaped);
    Some(body)
}

/// A loop's guard: the block whose branch enters the loop or goes around it,
/// the labels its edge into the loop can have (the preheader, the header), and
/// the latch's edge back to the header.
struct Guard {
    block: String,
    enters: [String; 2],
    latch: (String, String),
}

/// DEVIATE ROTATION-TRIAL-ARM64 (beyond the pin; owner arm64, exit 2027-03-13):
/// the guard in front of a loop enters it as often as the loop continues. The
/// pin's odds give a copied guard's test its zero heuristic (5 in 8) and the
/// header test of an unrotated loop its loop-exit odds (31 in 32), so one loop
/// read 20 trips rotated and 31 unrotated, and the same instructions weighed
/// 1.5 times as much. A guard is the one branch before a loop's preheader
/// (`Loop::getLoopGuardBranch` without its check that the other edge meets the
/// loop's exit: the exit's code may stay out of the zero-trip path).
fn guards(function: &MFunc) -> Vec<Guard> {
    use llrm_codegen::analysis::loops;
    let Ok(lowered) = crate::lir_body::to_lir(function) else { return Vec::new() };
    let body = lowered.body;
    let mut preds: Vec<Vec<i64>> = vec![Vec::new(); body.blocks.len()];
    for block in &body.blocks {
        for &to in block.succ.iter() {
            preds[to as usize].push(block.at);
        }
    }
    let label = |at: i64| function.blocks[at as usize].label.clone();
    let mut out = Vec::new();
    for found in loops::loops(&body.blocks, Some(body.entry)) {
        let &[latch] = found.latches.iter().copied().collect::<Vec<_>>().as_slice() else { continue };
        let outside: Vec<i64> =
            preds[found.header as usize].iter().copied().filter(|one| !found.body.contains(one)).collect();
        let &[pre] = outside.as_slice() else { continue };
        let (&[guard], true) = (preds[pre as usize].as_slice(), body.blocks[pre as usize].succ[..] == [found.header])
        else {
            continue;
        };
        let mut around: Vec<i64> = body.blocks[guard as usize].succ.to_vec();
        around.dedup();
        if around.len() == 2 && !found.body.contains(&guard) {
            out.push(Guard {
                block: label(guard),
                enters: [label(pre), label(found.header)],
                latch: (label(latch), label(found.header)),
            });
        }
    }
    out
}

/// How many function bodies this thread has priced: the cost of the trials'
/// pricing, which a module that noted nothing must not pay (compile time x2.5
/// on nbody -Os before).
pub fn priced() -> usize {
    PRICED.with(std::cell::Cell::get)
}

/// The work summed since [`start`], before layout and laid out.
fn finish() -> (f64, f64, f64) {
    WORK.with(|work| work.replace(None)).unwrap_or((f64::NAN, f64::NAN, f64::NAN))
}

/// What `functions` cost together: bytes as written, and the work [`add`]
/// summed.
pub fn price(functions: &[Function]) -> Price {
    let bytes = functions
        .iter()
        .map(|function| {
            let words: usize = function.blocks.iter().map(crate::emit::words).sum();
            let pool: usize = function.pool.iter().map(|entry| entry.bytes.len()).sum();
            4 * words as i64 + pool as i64
        })
        .sum();
    let (work, laid_out, divides) = finish();
    let weighted = SHAPES.with(|shapes| weighted(&shapes.borrow()));
    Price { bytes, work, laid_out, divides, weighted }
}

/// The -Os choice between `kept` and `other` (`trial::chooses_at_size`), the
/// work saved read by `work`: unpriced (NaN) counts as unknown, which a byte
/// fewer still wins.
fn chooses(
    kept: Price,
    other: Price,
    work: impl Fn(Price) -> f64,
) -> bool {
    llrm_transforms::trial::chooses_at_size(other.bytes - kept.bytes, Some(work(kept) - work(other)))
}

/// Whether `other` is kept over `kept` after a compile that left the loops
/// unrotated, a tie broken by the laid-out work.
pub fn keeps_unrotated(
    kept: Price,
    other: Price,
) -> bool {
    chooses(kept, other, |price| price.laid_out)
}

/// DEVIATE INLINEHINT-GROWTH-TRIAL, declared once in llrm-transforms
/// `trial.rs` (arm64 shares it; recorded measure here: QuickrBasic array.c
/// `arry_esize` into four callers): whether the
/// compile that keeps the calls of `inlinehint` callees the -Os size guard
/// would refuse is kept over `kept`. gcc's `-Os` inlines a declared-`inline`
/// callee only where the unit does not grow; the pin's hint threshold lets it
/// in at any size (QuickrBasic array.c: `arry_esize`, 23 units, into four
/// callers), and what the copies fold to only the object says.
pub fn keeps_unhinted(
    kept: Price,
    other: Price,
) -> bool {
    chooses(kept, other, |price| price.work)
}

/// DEVIATE OS-INLINE-TRIAL: whether the compile that inlines the calls the
/// size guard refused is kept over `kept`, a tie broken by the work with each
/// function counted as often as it is called ([`weighted`]).
pub fn keeps_inlined(
    kept: Price,
    other: Price,
) -> bool {
    chooses(kept, other, |price| price.weighted)
}

/// Whether the compile that also rotates the left loops is kept over `kept`.
pub fn keeps_rotated(
    kept: Price,
    other: Price,
) -> bool {
    chooses(kept, other, |price| price.work)
}

/// Whether `platform`'s target asks for the trial at `size` builds.
pub fn asked(
    platform: Platform,
    size: bool,
) -> Option<bool> {
    if llrm_support::env_flag!("LLRM_ARM64_NO_TRIAL") {
        return None;
    }
    let tti = crate::machine::Arm64Machine { platform };
    let tti = llrm_mir::target::Machine::tti(&tti)?;
    (size && tti.rotation_guard_must_fold_at_size() && tti.rotation_trial_at_size()).then(|| tti.rotation_hot_at_size())
}

#[cfg(test)]
mod size_choice_tests {
    use super::*;

    const KINDS: [&str; 6] =
        ["unrotated", "keep-hinted-calls", "inline-refused", "rotation-hot", "unmerged", "divides"];

    fn price(
        bytes: i64,
        work: f64,
    ) -> Price {
        Price { bytes, work, laid_out: work, divides: 0.0, weighted: work }
    }

    /// Whether the trial `kind`'s compile of `bytes` and `work` replaces a
    /// kept one of 100 B and 1000 work.
    fn chosen(
        kind: &str,
        bytes: i64,
        work: f64,
    ) -> bool {
        let (kept, other) = (price(100, 1000.0), price(bytes, work));
        match kind {
            "unrotated" => keeps_unrotated(kept, other),
            "keep-hinted-calls" => keeps_unhinted(kept, other),
            "inline-refused" => keeps_inlined(kept, other),
            "rotation-hot" => keeps_rotated(kept, other),
            "unmerged" => keeps_unmerged(kept, other),
            "divides" => keeps_divided(kept, other),
            _ => unreachable!(),
        }
    }

    /// The -Os trials weighed clocks against bytes, each by its own rule
    /// (a 1% cap, a share of the bytes saved, bytes per global or a share of
    /// clocks per share of bytes). At -Os bytes decide; clocks only break a
    /// tie (ruling of 2026-11-28).
    #[test]
    fn at_os_a_byte_fewer_wins_whatever_it_costs_in_clocks() {
        for kind in KINDS {
            assert!(chosen(kind, 99, 1e9), "{kind}: 1 B smaller put back");
            assert!(!chosen(kind, 101, 1.0), "{kind}: 1 B larger kept");
        }
    }

    #[test]
    fn at_os_clocks_break_a_tie_in_bytes() {
        for kind in KINDS {
            assert!(chosen(kind, 100, 999.0), "{kind}: as small and faster put back");
            assert!(!chosen(kind, 100, 1001.0), "{kind}: as small and slower kept");
            assert!(!chosen(kind, 100, 1000.0), "{kind}: a full tie replaced the pass's result");
        }
    }

    /// A work the model could not price does not stop a smaller object.
    #[test]
    fn at_os_an_unpriced_smaller_object_still_wins() {
        for kind in KINDS {
            assert!(chosen(kind, 99, f64::NAN), "{kind}: 1 B smaller, unpriced, put back");
        }
    }
}
