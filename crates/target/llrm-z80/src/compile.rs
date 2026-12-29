//! A function from IR to sdasz80 text: the shared DAG stages, then the Z80
//! machine function, allocation, expansion and printing.

use std::borrow::Cow;

use llrm_codegen::coalescer::PinnedCopies;
use llrm_lir::registers::{RegId, Regs};
use llrm_spike_mf::cfg::Cfg;
use llrm_spike_mf::regalloc::{Assignment, Target, eliminate_phis_with, two_address};
use llrm_spike_mf::tolir::allocate_greedy;
use llrm_transforms::trial::UnrollDecisions;

use crate::dagisel::pipeline::{GENERIC_FORM, ILP};
use crate::driver::Level;
use crate::driver::{Request, selections_with_alternatives};
use crate::expand::{self, Line, finish};
use crate::mfunc::{Block, Inst, Kind, MFunction, Operand, Phi, Reg, emit, moves_stack_pointer, stack_pointer_uses};
use crate::regalloc::Z80Registers;
use crate::{REGISTER_INFO, reg};

/// The machine function after selection and emission, before allocation.
pub fn machine_function(
    ir: &str,
    name: &str,
    request: &Request,
) -> Result<MFunction, String> {
    machine_function_with(&cached_selections(ir, request)?, name, true)
}

thread_local! {
    /// Times the mid-end and selection ran since the last
    /// [`take_selection_runs`].
    static SELECTION_RUNS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The runs of the mid-end and selection on this thread since the last call.
pub fn take_selection_runs() -> usize {
    SELECTION_RUNS.with(|one| one.replace(0))
}

thread_local! {
    /// Times a module's text was compared with the one held since the last
    /// [`take_text_compares`].
    static TEXT_COMPARES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The comparisons of a module's text with the one held on this thread since
/// the last call: each costs the length of the module.
pub fn take_text_compares() -> usize {
    TEXT_COMPARES.with(|one| one.replace(0))
}

/// A module run through the mid-end and selection once, for the functions of
/// that module in turn ([`text_in`]): no comparison of its text per function.
pub struct Prepared {
    selections: Selections,
    /// The functions that call `__mulsi3`, selected with the multiplies
    /// decomposed.
    alternatives: Selections,
    /// With `-g`: the source file and start line of each function, from one
    /// parse of the module.
    sources: llrm_support::hash::HashMap<String, (String, Option<u32>)>,
    /// The level the module is compiled at: -Os for a module `oz_best_of` found
    /// smaller there.
    level: Level,
}

impl Prepared {
    /// The functions the module defines.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.selections.iter().map(|(name, ..)| name.as_str())
    }
}

/// `ir` through the mid-end and selection, for `request`.
pub fn prepare(
    ir: &str,
    request: &Request,
) -> Result<Prepared, String> {
    let best_of = request.level == Level::Oz && request.oz_best_of;
    let request = &effective(ir, request)?;
    SELECTION_RUNS.with(|runs| runs.set(runs.get() + 1));
    let sources = if request.debug { crate::driver::sources_of(ir) } else { Default::default() };
    // -Oz has just compiled the module both ways (`effective`) and holds both:
    // the one it keeps is not selected again
    let (selections, alternatives) = if best_of {
        cached_both(ir, request)?
    } else {
        let (selections, alternatives) = selections_with_alternatives(ir, request)?;
        settled(Selections::new(selections), Selections::new(alternatives), request)
    };
    Ok(Prepared { selections, alternatives, sources, level: request.level })
}

type SelectionKey = (String, &'static str);

/// Each function selected with the DAG scheduled by `Source` and by `ILP`.
type Selections = std::rc::Rc<
    Vec<(
        String,
        Result<crate::dagisel::function::Selection, String>,
        Result<crate::dagisel::function::Selection, String>,
    )>,
>;

/// Selections as the key of what was made of them, equal to themselves alone.
/// It holds them: the address of dropped ones is given to the next, and recpow
/// -Oz printed the lines of the -Os module it had refused (671 B for 656).
#[derive(Clone)]
struct Held(Selections);

impl PartialEq for Held {
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Held {}

impl std::hash::Hash for Held {
    fn hash<H: std::hash::Hasher>(
        &self,
        state: &mut H,
    ) {
        std::rc::Rc::as_ptr(&self.0).hash(state);
    }
}

thread_local! {
    /// The modules most recently run through the mid-end and selection (-O3
    /// compiles a module under the variants of two levels), most recent first,
    /// with what each was run for.
    static SELECTED: std::cell::RefCell<Vec<(String, SelectionKey, Selections, Selections, (UnrollDecisions, Option<crate::driver::Fingerprint>), crate::driver::Digests)>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// The lines `module_priced` allocated, kept for the module it chose:
    /// (selection, function, number) -> lines. The choice allocates every
    /// function at both levels; the one kept is not allocated a third time for
    /// its text.
    static KEPT_LINES: std::cell::RefCell<llrm_support::hash::HashMap<(Held, String, usize), Vec<Line>>> =
        std::cell::RefCell::new(llrm_support::hash::HashMap::default());
    /// The request `effective` chose for the module most recently asked about.
    static CHOSEN: std::cell::RefCell<Option<(String, SelectionKey, Request)>> = const { std::cell::RefCell::new(None) };
    /// The request `effective` chose for the module most recently asked about,
    /// after its variants.
    static COPY_CHOICE: std::cell::RefCell<Option<(String, SelectionKey, Request)>> =
        const { std::cell::RefCell::new(None) };
}

thread_local! {
    /// The data text of the six modules most recently compiled, by what each
    /// was compiled with.
    static DATA_TEXT: std::cell::RefCell<Vec<(String, SelectionKey, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The data text of `ir` compiled with `request`: the one its selection made,
/// else `make`'s.
pub(crate) fn kept_data_text(
    ir: &str,
    request: &Request,
    make: impl FnOnce() -> Result<String, String>,
) -> Result<String, String> {
    let key = selection_key(request);
    let held = DATA_TEXT.with(|held| {
        held.borrow().iter().find(|(text, was, _)| text == ir && *was == key).map(|(.., data)| data.clone())
    });
    if let Some(data) = held {
        return Ok(data);
    }
    let data = make()?;
    keep_data_text(ir, request, Ok(data.clone()));
    Ok(data)
}

/// Keeps `data` (an error is not kept) as the data text of `ir` compiled with
/// `request`.
fn keep_data_text(
    ir: &str,
    request: &Request,
    data: Result<String, String>,
) {
    let Ok(data) = data else { return };
    let key = selection_key(request);
    DATA_TEXT.with(|held| {
        let mut held = held.borrow_mut();
        held.retain(|(text, was, _)| !(text == ir && *was == key));
        held.insert(0, (ir.to_owned(), key, data));
        held.truncate(8);
    });
}

/// What a compile of `ir` reads besides the text: the request and the LLRM_ and
/// Z80_ switches of the environment.
fn selection_key(request: &Request) -> SelectionKey {
    (
        format!(
            "{:?}",
            (
                request.level,
                &request.passes,
                request.debug,
                request.cpu as u8,
                request.slot_by_conflicts,
                request.flat_loop_trips,
                request.oz_best_of,
                request.optsize_only,
                request.unroll_variant,
                request.lsr_alternate
            )
        ),
        environment(),
    )
}

/// The request `ir` is compiled with. DEVIATE z80-oz-best-of (see
/// `Request::oz_best_of`): at -Oz, the -Os one where the module is smaller in
/// bytes (the runtime it reaches included), else the request itself. Each
/// candidate is priced as it is finally compiled (`refined`: the unroll and LSR
/// trials of its own level): an -Os priced before them is 244 B high
/// (long_shift_by_bits: 4510 B, 4266 B as kept) and loses to an -Oz that is
/// not.
fn best_of_level(
    ir: &str,
    request: &Request,
) -> Result<Request, String> {
    let key = selection_key(request);
    let held = CHOSEN.with(|held| {
        held.borrow().as_ref().filter(|(text, was, _)| text == ir && *was == key).map(|(.., chosen)| chosen.clone())
    });
    let chosen = match held {
        Some(chosen) => chosen,
        None => {
            // -Oz, then -Os as the functions say (`minsize` kept), then -Os as
            // clang makes it (`minsize` dropped): a compile that is
            // refused, or whose lines are, is not a candidate; a tie keeps the
            // earlier
            let candidates: Vec<Result<Request, String>> = [
                request.clone(),
                Request { level: Level::Os, ..request.clone() },
                Request { level: Level::Os, optsize_only: true, ..request.clone() },
            ]
            .into_iter()
            .map(|one| refined(ir, one))
            .collect();
            let sizes: Vec<Result<u32, String>> =
                candidates.iter().map(|one| one.clone().and_then(|one| Ok(module_priced(ir, &one)?.0))).collect();
            if llrm_support::env_set("LLRM_DEBUG_BESTOF") {
                eprintln!("best-of oz, os, os without minsize: {sizes:?}");
            }
            let mut best = 0;
            for (at, size) in sizes.iter().enumerate() {
                if let (Ok(size), Ok(held)) = (size, &sizes[best])
                    && size < held
                {
                    best = at;
                }
            }
            let chosen = candidates[best].clone()?;
            keep_lines_of(ir, std::slice::from_ref(&chosen));
            CHOSEN.with(|held| *held.borrow_mut() = Some((ir.to_owned(), key, chosen.clone())));
            chosen
        }
    };
    Ok(chosen)
}

/// The request `ir` is compiled with: [`best_of_level`]'s at -Oz, else
/// [`refined`].
pub fn effective(
    ir: &str,
    request: &Request,
) -> Result<Request, String> {
    if request.level == Level::Oz && request.oz_best_of {
        return best_of_level(ir, request);
    }
    refined(ir, request.clone())
}

/// `base` with the variants of the full unroll (`unroll_choice`) and of LSR's
/// order (`lsr_choice`) that come out cheaper after allocation.
fn refined(
    ir: &str,
    base: Request,
) -> Result<Request, String> {
    if base.level == Level::O0 {
        return Ok(base);
    }
    let key = selection_key(&base);
    let held = COPY_CHOICE.with(|held| {
        held.borrow().as_ref().filter(|(text, was, _)| text == ir && *was == key).map(|(.., chosen)| chosen.clone())
    });
    if let Some(chosen) = held {
        return Ok(chosen);
    }
    let (_, _, (decisions, _)) = cached_with_decisions(ir, &base)?;
    let leaders = if decisions.any() && matches!(base.level, Level::O2 | Level::O3) {
        unroll_choice(ir, base)?
    } else {
        vec![base]
    };
    let chosen = lsr_choice(ir, leaders)?;
    COPY_CHOICE.with(|held| *held.borrow_mut() = Some((ir.to_owned(), key, chosen.clone())));
    Ok(chosen)
}

/// The cheapest of `leaders` and their twins that rate LSR's solutions by the
/// target's alternate order (`Request::lsr_alternate`), priced after
/// allocation, bytes first: the pin's order took histo -O1 from 348
/// B to 291 B and cost sum4 its `djnz`, and the cost vectors of the two loops
/// are the same. The second compile is made only where a loop's solution
/// differs under the other order (`UnrollDecisions::lsr_orders`). DEVIATE
/// LSR-KEY-TRIAL (owner z80, exit 2027-01-14).
fn lsr_choice(
    ir: &str,
    leaders: Vec<Request>,
) -> Result<Request, String> {
    let mut candidates = leaders.clone();
    for one in leaders.iter().filter(|one| !one.lsr_alternate) {
        let (_, _, (decisions, _)) = cached_with_decisions(ir, one)?;
        if decisions.lsr_orders > 0 {
            candidates.push(Request { lsr_alternate: true, ..one.clone() });
        }
    }
    if candidates.len() == leaders.len() {
        return Ok(candidates.swap_remove(0));
    }
    let mut priced = Vec::new();
    for one in candidates {
        let price = module_priced(ir, &one);
        if llrm_support::env_set("LLRM_DEBUG_LSR_KEY") {
            eprintln!("lsr key: {:?} alternate {}: {price:?}", one.unroll_variant, one.lsr_alternate);
        }
        priced.extend(price.map(|price| (price, one)));
    }
    let chosen = cheapest_first(priced).into_iter().next().unwrap_or_else(|| leaders[0].clone());
    keep_lines_of(ir, std::slice::from_ref(&chosen));
    Ok(chosen)
}

/// The requests by the price of their modules, bytes first; a tie keeps the
/// earlier ahead.
fn cheapest_first(mut priced: Vec<((u32, u64), Request)>) -> Vec<Request> {
    priced.sort_by_key(|&(price, _)| price);
    priced.into_iter().map(|(_, one)| one).collect()
}

/// Forgets the lines allocated for any module but those of `chosen`.
fn keep_lines_of(
    ir: &str,
    chosen: &[Request],
) {
    let kept: Vec<Held> =
        chosen.iter().filter_map(|one| cached_both(ir, one).ok()).map(|(selected, _)| Held(selected)).collect();
    KEPT_LINES.with(|lines| lines.borrow_mut().retain(|(at, ..), _| kept.contains(at)));
}

/// How much larger, as a fraction of the best module's bytes, the second leader
/// of [`unroll_choice`] may be: a hundredth. With no bound its LSR trial cost a
/// quarter more compile instructions at -O3 and saved no byte more.
const LEADERS_WITHIN: u32 = 100;

/// How much larger, as a fraction of the smallest estimate, the estimate of a
/// variant [`unroll_choice`] prices may be: a tenth. Over the 128 cells of the
/// size corpus with variants (-O2, -O3) the module chosen was at most 0.8% over
/// the smallest estimate.
const ESTIMATES_WITHIN: u32 = 10;

/// The smallest of `bytes` and a `fraction`th of it more.
fn within(
    bytes: impl Iterator<Item = u32>,
    fraction: u32,
) -> u32 {
    bytes.min().map_or(0, |bytes| bytes + bytes / fraction)
}

/// The best of `request` and its twins under an `unroll_variant`, the module
/// smaller in bytes, then in clocks, and the second where it is close: it can
/// be the smaller one once LSR's order is chosen (idioms -O3: 1922 B against
/// 1938 B, then 1849 B against 1817 B). DEVIATE Z80-UNROLL-SPEED-TRIAL
/// (`Request::unroll_variant`; owner z80, exit 2027-03-25): neither the pin's
/// threshold nor the unroll's price sees what a full unroll frees or copies on:
/// loop_fusion -O2 (831 B smaller with the loops unrolled), memmove_overlap -O3
/// (`fill` unrolled and then inlined, 740 B larger). Variants: no unroll that
/// adds bytes, at -O2 the -O3 threshold, no inline that adds bytes, and both
/// (switch_table_in_code -O2: `step` inlined into a loop of 9 trips, 138 B
/// larger), and no non-trivial unswitch (queens -O3: `place` copied for one
/// branch a trip, 93 B and 108745 T over -O2). A tie keeps the request. Each is
/// estimated first, and the search of its functions' forms, the bulk of a
/// compile, made only for those that can win (jpeg_fixed -O2: 1 of 5).
fn unroll_choice(
    ir: &str,
    request: Request,
) -> Result<Vec<Request>, String> {
    let mut made = Vec::new();
    let mut estimated = estimated_variants(ir, &request, &mut made)?;
    if request.level == Level::O3 {
        // smaller code first at every level: what the thresholds of -O2 make
        // is weighed too
        estimated
            .extend(estimated_variants(ir, &Request { level: Level::O2, ..request }, &mut made).unwrap_or_default());
    }
    let worth = within(estimated.iter().map(|(bytes, _)| *bytes), ESTIMATES_WITHIN);
    let mut priced = Vec::new();
    for (_, one) in estimated.into_iter().filter(|(bytes, _)| *bytes <= worth) {
        let price = module_priced(ir, &one)?;
        if llrm_support::env_set("LLRM_DEBUG_UNROLL") {
            eprintln!("unroll {:?} {:?}: {price:?}", one.level, one.unroll_variant);
        }
        priced.push((price, one));
    }
    let close = within(priced.iter().map(|((bytes, _), _)| *bytes), LEADERS_WITHIN);
    priced.retain(|((bytes, _), _)| *bytes <= close);
    let mut leaders = cheapest_first(priced);
    leaders.truncate(2);
    keep_lines_of(ir, &leaders);
    Ok(leaders)
}

/// The estimates ([`module_estimate`]) of `request` and of its twins under the
/// variants that could change a decision of its mid-end, but for the modules
/// `made` before, which those add to.
fn estimated_variants(
    ir: &str,
    request: &Request,
    made: &mut Vec<crate::driver::Fingerprint>,
) -> Result<Vec<(u32, Request)>, String> {
    use llrm_transforms::trial::SpeedUnroll;
    let (decisions, fingerprint) = match crate::driver::with_unrolled(made, || cached_with_decisions(ir, request)) {
        Ok((.., done)) => done,
        // the level changes nothing here, and its variants refuse more
        Err(why) if why == crate::driver::UNCHANGED => return Ok(Vec::new()),
        Err(why) => return Err(why),
    };
    made.extend(fingerprint);
    let mut estimated = vec![(module_estimate(ir, request)?, request.clone())];
    let mut variants: Vec<SpeedUnroll> = Vec::new();
    if decisions.made > 0 {
        variants.push(SpeedUnroll::NoGrow);
    }
    if decisions.refused > 0 && request.level == Level::O2 {
        variants.push(SpeedUnroll::Wide(llrm_transforms::trial::WIDE_THRESHOLD));
    }
    if decisions.inlined > 0 {
        variants.extend([SpeedUnroll::NoInlineGrowth, SpeedUnroll::NoGrowBoth]);
    }
    if decisions.unswitched > 0 {
        variants.push(SpeedUnroll::NoUnswitch);
    }
    if (UnrollDecisions { refused: 0, ..decisions }).any() {
        variants.push(SpeedUnroll::NoGrowAll);
    }
    let mut next = 0;
    while let Some(&variant) = variants.get(next) {
        next += 1;
        // the two refusals together are tried only where one of them made the
        // module smaller: a compile of its own that, in the corpus, no
        // module wanted without one of the two (switch_table_in_code -O2 is the
        // one that does)
        if variant == SpeedUnroll::NoGrowBoth
            && estimated.iter().min_by_key(|(bytes, _)| *bytes).is_some_and(|(_, one)| one.unroll_variant.is_none())
        {
            continue;
        }
        let other = Request { unroll_variant: Some(variant), ..request.clone() };
        // a compile whose mid-end makes a module made already gives the same
        // object: not selected again
        let bytes = crate::driver::with_unrolled(made, || module_estimate(ir, &other));
        made.extend(crate::driver::mid_end_fingerprint());
        if llrm_support::env_set("LLRM_DEBUG_UNROLL") {
            eprintln!("unroll {:?} {variant:?}: estimate {bytes:?}, first {}", request.level, estimated[0].0);
        }
        estimated.extend(bytes.ok().map(|bytes| (bytes, other)));
        // the policy's refusal alone leaks where the SZ2 trial inlined growth
        // in its place: the variant that binds the trial too is worth a compile
        // only then, which bounds its cost to the modules that need it
        if variant == SpeedUnroll::NoInlineGrowth && crate::driver::speed_unrolls_made().trial_inlined > 0 {
            variants.push(SpeedUnroll::NoInlineGrowthAll);
        }
    }
    Ok(estimated)
}

/// The module's bytes and clocks at `request.level`: its functions as emitted,
/// each run as often as the calls to it say (a function nothing in the module
/// calls runs once; a call runs its callee as many times as the block it
/// is in runs), and the runtime routines they reach, each once.
pub fn module_priced(
    ir: &str,
    request: &Request,
) -> Result<(u32, u64), String> {
    let (selected, alternatives) = cached_both(ir, request)?;
    let (mut functions, mut forms) = (Vec::with_capacity(selected.len()), Vec::with_capacity(selected.len()));
    for (number, (name, ..)) in selected.iter().enumerate() {
        let lines = lines_in(&selected, &alternatives, name, number, request)?;
        // priced now: the clocks weigh by the frequencies the lines just made
        // left in force
        let ((_, clocks), called) = expand::price_emitted_calls(&lines);
        forms.push((name.as_str(), clocks, called));
        functions.push(lines);
    }
    let clocks = run_clocks(&forms.iter().map(|(name, own, calls)| (*name, *own, &calls[..])).collect::<Vec<_>>());
    let bytes = bytes_of(ir, request, &functions)?;
    let at = Held(selected.clone());
    KEPT_LINES.with(|kept| {
        let names = selected.iter().enumerate().map(|(number, (name, ..))| (at.clone(), name.clone(), number));
        kept.borrow_mut().extend(names.zip(functions));
    });
    Ok((bytes, clocks))
}

/// A module's bytes from its functions' lines: theirs, the runtime routines
/// they reach, each once, and the initialised data.
fn bytes_of(
    ir: &str,
    request: &Request,
    functions: &[Vec<Line>],
) -> Result<u32, String> {
    let code: u32 = functions.iter().map(|lines| expand::price_emitted(lines).0).sum();
    let reached = functions.iter().flat_map(|lines| crate::runtime_size::referenced(lines)).collect();
    let image = crate::data::image_bytes(&crate::data::text_at(ir, request)?);
    Ok(code + crate::runtime_size::reached(&reached) + image)
}

/// The module's bytes with each function in its first form, allocated once:
/// where [`module_priced`] starts its search.
fn module_estimate(
    ir: &str,
    request: &Request,
) -> Result<u32, String> {
    let (selected, _) = cached_both(ir, request)?;
    let functions = selected
        .iter()
        .map(|(name, ..)| {
            let first = first_allocated(&selected, name, request, true).and_then(|(function, first)| match first {
                Some(first) => Ok(first),
                None => allocate_first(function, name, request.level),
            });
            HOT_LOOP_FOLD.with(|one| one.set(true));
            let ((function, assignment, slots, reads, ..), ..) = first?;
            finish(&function, &assignment, 0, &slots, reads)
        })
        .collect::<Result<Vec<_>, String>>()?;
    bytes_of(ir, request, &functions)
}

/// The module's clocks from each function's own: by name, its clocks for one
/// entry and the functions it calls with how often. Each is run as often as the
/// calls to it say, from the roots down, a back edge of a recursion ignored.
fn run_clocks(functions: &[(&str, u64, &[(String, f64)])]) -> u64 {
    let calls: Vec<Vec<(usize, f64)>> = functions
        .iter()
        .map(|(.., called)| {
            called
                .iter()
                .filter_map(|(callee, times)| {
                    functions
                        .iter()
                        .position(|(one, ..)| format!("_{one}") == *callee || one == callee)
                        .map(|to| (to, *times))
                })
                .collect()
        })
        .collect();
    let mut called = vec![false; functions.len()];
    for list in &calls {
        list.iter().for_each(|(to, _)| called[*to] = true);
    }
    let mut runs = vec![0.0f64; functions.len()];
    let mut state = vec![0u8; functions.len()];
    let mut order = Vec::new();
    for root in (0..functions.len()).filter(|&one| !called[one]) {
        runs[root] = 1.0;
        let mut stack = vec![(root, 0usize)];
        state[root] = 1;
        while let Some((function, next)) = stack.last_mut() {
            match calls[*function].get(*next).copied() {
                Some((to, _)) => {
                    *next += 1;
                    if state[to] == 0 {
                        state[to] = 1;
                        stack.push((to, 0));
                    }
                }
                None => {
                    state[*function] = 2;
                    order.push(*function);
                    stack.pop();
                }
            }
        }
    }
    let mut position = vec![usize::MAX; functions.len()];
    order.iter().rev().enumerate().for_each(|(at, function)| position[*function] = at);
    for &function in order.iter().rev() {
        for &(to, times) in &calls[function] {
            if position[to] > position[function] {
                runs[to] += runs[function] * times;
            }
        }
    }
    functions.iter().zip(&runs).map(|((_, own, _), runs)| *own as f64 * runs.max(1.0)).sum::<f64>().round() as u64
}

/// Each function's emitted bytes at `request.level`, runtime routines left out:
/// what `driver::size_audit` sets the trial's estimate against.
pub fn function_sizes(
    ir: &str,
    request: &Request,
) -> Result<Vec<(String, u32)>, String> {
    let (selected, alternatives) = cached_both(ir, request)?;
    selected
        .iter()
        .enumerate()
        .map(|(number, (name, ..))| {
            let lines = lines_in(&selected, &alternatives, name, number, request)?;
            Ok((name.clone(), expand::price_emitted(&lines).0))
        })
        .collect()
}

/// [`selections`] of `ir`, kept for the next function of the same module:
/// every function was run through the whole mid-end and the selection of every
/// function once for each time it was built (twice, with the return block
/// copied or kept), so a module of N functions cost N squared.
fn cached_selections(
    ir: &str,
    request: &Request,
) -> Result<Selections, String> {
    cached_both(ir, request).map(|(selected, _)| selected)
}

thread_local! {
    /// The selections and alternatives as the driver made them, and as
    /// [`settled`] left them.
    static SETTLED: std::cell::RefCell<Option<(Selections, Selections, Selections, Selections)>> =
        const { std::cell::RefCell::new(None) };
}

/// The main selections and the alternatives with the divide's speed routines
/// settled first: a sized function with a multiply alternative and a long
/// divide has the speed routines as an alternative of its own
/// (`driver::DIVIDE`) and beside the multiply's (`driver::BOTH`). The module
/// chooser ([`decomposed_functions`]) takes the divide's over the functions'
/// plain forms; the functions it takes become the main form (`DIVIDE`), their
/// multiply alternative the one with both (`BOTH`), and the chooser of the
/// multiplies then runs as it always did. Priced one axis at a time, a function
/// has the choice on each (bench/switch -Os kept `__s_modsi3` because the
/// multiply's alternative held its one slot).
fn settled(
    main: Selections,
    alternatives: Selections,
    request: &Request,
) -> (Selections, Selections) {
    use crate::driver::{BOTH, DIVIDE, EXTRA};
    if !alternatives.iter().any(|(name, ..)| name.contains(EXTRA)) {
        return (main, alternatives);
    }
    let held = SETTLED.with(|held| {
        held.borrow()
            .as_ref()
            .filter(|(one, other, ..)| std::rc::Rc::ptr_eq(one, &main) && std::rc::Rc::ptr_eq(other, &alternatives))
            .map(|(.., one, other)| (one.clone(), other.clone()))
    });
    if let Some(done) = held {
        return done;
    }
    let extra = |name: &str, kind: &str| {
        name.split_once(EXTRA).filter(|(_, rest)| *rest == kind).map(|(base, _)| base.to_owned())
    };
    let renamed = |kind: &str| -> Vec<_> {
        alternatives
            .iter()
            .filter_map(|(name, source, scheduled)| {
                extra(name, kind).map(|base| (base, source.clone(), scheduled.clone()))
            })
            .collect()
    };
    let divides = Selections::new(renamed(DIVIDE));
    let both = renamed(BOTH);
    let taken = decomposed_functions(&main, &divides, request);
    let main_after: Vec<_> = main
        .iter()
        .map(|entry| match divides.iter().find(|(name, ..)| *name == entry.0).filter(|_| taken.contains(&entry.0)) {
            Some(speed) => speed.clone(),
            None => entry.clone(),
        })
        .collect();
    let alternatives_after: Vec<_> = alternatives
        .iter()
        .filter(|(name, ..)| !name.contains(EXTRA))
        .map(|entry| match both.iter().find(|(name, ..)| *name == entry.0).filter(|_| taken.contains(&entry.0)) {
            Some(combined) => combined.clone(),
            None => entry.clone(),
        })
        .collect();
    let (one, other) = (Selections::new(main_after), Selections::new(alternatives_after));
    SETTLED.with(|held| *held.borrow_mut() = Some((main.clone(), alternatives.clone(), one.clone(), other.clone())));
    (one, other)
}

/// [`cached_selections`] and the alternatives of the functions that call
/// `__mulsi3`.
fn cached_both(
    ir: &str,
    request: &Request,
) -> Result<(Selections, Selections), String> {
    cached_with_decisions(ir, request).map(|(one, other, _)| (one, other))
}

/// [`cached_both`] and the full-unroll decisions and fingerprint its mid-end
/// made.
fn cached_with_decisions(
    ir: &str,
    request: &Request,
) -> Result<(Selections, Selections, (UnrollDecisions, Option<crate::driver::Fingerprint>)), String> {
    // everything the result reads: the text, the request, and the LLRM_ and
    // Z80_ switches of the environment. Compared whole: hashing the text of a
    // large module for each of its functions was a tenth of the compile.
    TEXT_COMPARES.with(|one| one.set(one.get() + 1));
    let key = selection_key(request);
    let held = SELECTED.with(|held| {
        held.borrow()
            .iter()
            .find(|(text, was, ..)| text == ir && *was == key)
            .map(|(_, _, one, other, made, _)| (one.clone(), other.clone(), *made))
    });
    if let Some((one, other, made)) = held {
        let (one, other) = settled(one, other, request);
        return Ok((one, other, made));
    }
    SELECTION_RUNS.with(|runs| runs.set(runs.get() + 1));
    // the twin of a compile held (`Request::lsr_alternate`) keeps what that
    // compile selected for the functions the mid-end left alone
    let before = request
        .lsr_alternate
        .then(
            || {
                let base = selection_key(&Request { lsr_alternate: false, ..request.clone() });
                SELECTED.with(|held| {
                    held.borrow()
                        .iter()
                        .find(|(text, was, ..)| text == ir && *was == base)
                        .map(|(_, _, one, other, _, digests)| (one.clone(), other.clone(), digests.clone()))
                })
            },
        );
    let reuse = before.flatten();
    let (main, alternatives, digests) = crate::driver::selections_reusing(
        ir,
        request,
        reuse
            .as_ref()
            .map(
                |(one, other, digests)| crate::driver::Reuse {
                    main: one.as_slice(),
                    alternatives: other.as_slice(),
                    digests,
                },
            ),
    )?;
    if let Some(data) = crate::driver::data_of_last_selection() {
        keep_data_text(ir, request, data);
    }
    let made = (crate::driver::speed_unrolls_made(), crate::driver::mid_end_fingerprint());
    let (one, other) = (Selections::new(main), Selections::new(alternatives));
    SELECTED.with(|held| {
        let mut held = held.borrow_mut();
        held.insert(0, (ir.to_owned(), key, one.clone(), other.clone(), made, digests));
        held.truncate(16);
    });
    let (one, other) = settled(one, other, request);
    Ok((one, other, made))
}

/// [`machine_function`], with or without the return blocks copied into their
/// predecessors.
fn machine_function_with(
    selected: &Selections,
    name: &str,
    duplicate: bool,
) -> Result<MFunction, String> {
    let (_, source, scheduled) =
        selected.iter().find(|(one, ..)| one == name).ok_or_else(|| format!("no function @{name}"))?;
    let selection = if ILP.with(std::cell::Cell::get) { scheduled } else { source };
    let selection = selection.as_ref().map_err(Clone::clone)?;
    let selection = match &selection.generic {
        Some(generic) if GENERIC_FORM.with(std::cell::Cell::get) => generic,
        _ => selection,
    };
    let mut function = emit(name, selection)?;
    function.returns_twice = selection.returns_twice;
    expand_cmov(&mut function)?;
    if COPY_LOOPS_AS_LDIR.with(std::cell::Cell::get) {
        crate::ldir::copy_loops_to_ldir(&mut function);
    }
    crate::ldir::known_counts_to_bare_ldir(&mut function);
    if duplicate {
        tail_duplicate_returns(&mut function);
    }
    eliminate_tests(&mut function);
    eliminate_dead(&mut function);
    Ok(function)
}

/// Drops the instructions whose results nothing reads (`ZEXT8` of a byte whose
/// widening an `EXTRACT_SUBREG` bypassed, the sign fill of a word added in
/// 16 bits). Only an instruction that touches no memory and has no other
/// effect goes, and every register it writes is a virtual one nothing reads,
/// or `a` or the flags with no reader before the next write.
///
/// Translation: `DeadMachineInstrElim` (DeadMachineInstructionElim.cpp,
/// `isDead`: a physical register def is dead where it is not live after).
/// DEVIATE: only `a` and the flags are judged, the two registers an
/// accumulator op clobbers without naming a result; every other physical
/// def keeps its instruction. Exit: the pass on the shared flow.
fn eliminate_dead(function: &mut MFunction) {
    // the flags as a register of their own, apart from `a`'s id
    const FLAGS: RegId = reg::FLAGS;
    let judged = |r: RegId| r == reg::A || r == FLAGS;
    loop {
        let mut read = llrm_support::hash::HashSet::default();
        for inst in function.blocks.iter().flat_map(|block| &block.insts) {
            for operand in &inst.operands {
                if let Operand::Use(Reg::Virt(v)) = operand {
                    read.insert(*v);
                }
            }
        }
        for block in &function.blocks {
            for phi in &block.phis {
                for (_, reg) in &phi.incoming {
                    if let Reg::Virt(v) = reg {
                        read.insert(*v);
                    }
                }
            }
        }
        // what `a` and the flags hold for a reader at the start of each block
        let successors = llrm_spike_mf::regalloc::successors(function);
        let mut live_in: Vec<[bool; 2]> = vec![[false; 2]; function.blocks.len()];
        let slot = |r: RegId| usize::from(r == FLAGS);
        let reads_of = |inst: &Inst, r: RegId| {
            inst.operands.iter().any(|o| matches!(o, Operand::Use(Reg::Phys(p)) if *p == r))
                || (r == FLAGS && inst.reads_flags())
        };
        let writes_of = |inst: &Inst, r: RegId| {
            inst.operands.iter().any(|o| matches!(o, Operand::Def(Reg::Phys(p)) if *p == r))
                || (r == FLAGS && inst.sets_flags())
        };
        // a block nothing follows may leave `a` and the flags to its caller
        let exits: Vec<bool> = (0..function.blocks.len())
            .map(|block| {
                function.blocks[block].insts.last().is_none_or(|i| i.terminator) && successors[block].is_empty()
            })
            .collect();
        let live_after = |block: usize, live_in: &[[bool; 2]]| {
            let mut live = [exits[block]; 2];
            for &next in &successors[block] {
                for k in 0..2 {
                    live[k] |= live_in[next][k];
                }
            }
            live
        };
        let mut moved = true;
        while moved {
            moved = false;
            for block in (0..function.blocks.len()).rev() {
                let mut live = live_after(block, &live_in);
                for inst in function.blocks[block].insts.iter().rev() {
                    for r in [reg::A, FLAGS] {
                        if writes_of(inst, r) && !inst.call {
                            live[slot(r)] = false;
                        }
                        if inst.call {
                            live[slot(r)] = true;
                        }
                    }
                    for r in [reg::A, FLAGS] {
                        if reads_of(inst, r) {
                            live[slot(r)] = true;
                        }
                    }
                }
                if live != live_in[block] {
                    live_in[block] = live;
                    moved = true;
                }
            }
        }
        let mut removed = false;
        for block in 0..function.blocks.len() {
            let mut live = live_after(block, &live_in);
            let mut dead = vec![false; function.blocks[block].insts.len()];
            for (k, inst) in function.blocks[block].insts.iter().enumerate().rev() {
                let defs = inst.operands.iter().filter(|o| matches!(o, Operand::Def(_))).count();
                let removable = defs > 0
                    && inst.operands.iter().all(|o| match o {
                        Operand::Def(Reg::Virt(v)) => !read.contains(v),
                        Operand::Def(Reg::Phys(p)) => judged(*p) && !live[slot(*p)],
                        _ => true,
                    })
                    && !(inst.sets_flags() && live[slot(FLAGS)])
                    && !(inst.call
                        || inst.terminator
                        || inst.barrier
                        || inst.side_effects
                        || inst.may_store
                        || inst.may_load);
                dead[k] = removable;
                if removable {
                    continue;
                }
                for r in [reg::A, FLAGS] {
                    if writes_of(inst, r) && !inst.call {
                        live[slot(r)] = false;
                    }
                    if inst.call {
                        live[slot(r)] = true;
                    }
                }
                for r in [reg::A, FLAGS] {
                    if reads_of(inst, r) {
                        live[slot(r)] = true;
                    }
                }
            }
            let mut k = 0;
            function
                .blocks[block]
                .insts
                .retain(
                    |_| {
                        k += 1;
                        !dead[k - 1]
                    },
                );
            removed |= dead.iter().any(|d| *d);
        }
        if !removed {
            return;
        }
    }
}

/// The function after phi elimination, two-address rewriting and allocation,
/// with the register each virtual register got and the slots spilled to, each
/// with its size in bytes.
pub fn allocated(
    ir: &str,
    name: &str,
    request: &Request,
) -> Result<(MFunction, Assignment, Vec<(i32, usize)>), String> {
    allocated_with(&cached_selections(ir, request)?, name, request, true)
        .map(|(function, assignment, slots, ..)| (function, assignment, slots))
}

/// What an allocation leaves: the function, the registers, the slots, the slots
/// read again, the block frequencies where tail merging moved them
/// (`BranchFolder`'s `MBBFreqInfo`), and the function in the other block order
/// where the two differ.
type Allocated = (
    MFunction,
    Assignment,
    Vec<(i32, usize)>,
    llrm_support::hash::HashMap<u32, usize>,
    Option<llrm_support::hash::HashMap<u32, f64>>,
    Option<std::rc::Rc<Merged>>,
);

/// An allocated function after the tail merge, its spill slots not yet a frame
/// or a stack.
#[derive(Clone)]
struct Merged {
    function: MFunction,
    assignment: Assignment,
    slots: Vec<(i32, usize)>,
    reads: llrm_support::hash::HashMap<u32, usize>,
    frequencies: Option<llrm_support::hash::HashMap<u32, f64>>,
}

fn allocated_with(
    selected: &Selections,
    name: &str,
    request: &Request,
    duplicate: bool,
) -> Result<Allocated, String> {
    let done = allocated_choosing(selected, name, request, duplicate)
        .map(|kept| in_the_cheaper_order(kept, name, request.level));
    HOT_LOOP_FOLD.with(|one| one.set(true));
    // what the later prices of this function weigh by: the blocks as the kept
    // allocation has them
    if let Ok((.., Some(own), _)) = &done {
        expand::replace_frequencies(own.clone());
    }
    done
}

/// `kept`, or the same allocation in the other of the two block orders.
///
/// DEVIATE Z80-PLACE-OS (owner z80, exit 2027-03-25): the pin keeps the placed
/// order of every function (`MachineBlockPlacement`). A rotated loop can push a
/// `jr` out of range and it becomes a `jp`, which the pass does not see, so the
/// cheaper of the placed order and the one selection left is taken (row
/// Z80-PLACE-OS, z80-deviation-rows.md).
fn in_the_cheaper_order(
    mut kept: Allocated,
    name: &str,
    level: Level,
) -> Allocated {
    let Some(other) = kept.5.take() else { return kept };
    let other = with_its_slots(Merged::clone(&other), name, level);
    match (priced_in_loops(&other), priced_in_loops(&kept)) {
        (Some(one), Some(now)) if cheaper(level, one, now) => other,
        _ => kept,
    }
}

/// The function as the allocator takes it, with the first allocation of it
/// where the fold decision made one ([`repeating_loop_fold_wins`]).
fn first_allocated(
    selected: &Selections,
    name: &str,
    request: &Request,
    duplicate: bool,
) -> Result<(MFunction, Option<First>), String> {
    SLOT_BY_CONFLICTS.with(|one| one.set(request.slot_by_conflicts));
    expand::BYTES_FIRST.with(|one| one.set(!matches!(request.level, Level::O2 | Level::O3 | Level::Omax)));
    expand::set_frequencies(&frequencies_of(selected, name));
    let mut function = machine_function_with(selected, name, duplicate)?;
    if std::env::var("LLRM_NO_Z80_SHL32").is_err() {
        crate::long_shift::double_and_sink(&mut function);
    }
    if std::env::var("LLRM_Z80_DUMP_SSA").is_ok_and(|one| one == name) {
        dump(&function);
    }
    eliminate_phis_with(&mut function, false);
    merge_lone_constant_stores(&mut function);
    let (joins, first) = repeating_loop_fold_wins(&function, name, request.level);
    HOT_LOOP_FOLD.with(|one| one.set(joins));
    Ok((function, first))
}

fn allocated_choosing(
    selected: &Selections,
    name: &str,
    request: &Request,
    duplicate: bool,
) -> Result<Allocated, String> {
    let (function, plain_first) = first_allocated(selected, name, request, duplicate)?;
    let mut hoisted = function.clone();
    // the third choice: also the constant stores in loops from a register
    // (`split_loop_constant_stores`)
    let mut split = function.clone();
    let splits = split_loop_constant_stores(&mut split) && hoist_constants(&mut split);
    let base = if hoist_constants(&mut hoisted) {
        // the allocator does not see that a byte of a pair is read in place, so
        // a constant kept across a loop can cost more than making it
        // there, or less: the hoisted loop stays unless the plain one
        // is cheaper by the loop's weighted cost. The other choices are
        // explored on both: lz4c -O2 wants the plain one's (exploring
        // only the better first allocation made it 442 B against 427).
        match (
            allocate_from(function.clone(), name, request.level, plain_first),
            allocate(hoisted, name, request.level),
        ) {
            (Ok(plain), Ok(with)) => match (priced_in_loops(&plain), priced_in_loops(&with)) {
                (Some(one), Some(other)) if cheaper(request.level, one, other) => Ok(plain),
                _ => Ok(with),
            },
            (_, Ok(with)) => Ok(with),
            (plain, Err(_)) => plain,
        }
    } else {
        allocate_from(function, name, request.level, plain_first)
    };
    if !splits {
        return base;
    }
    // stays only where it is cheaper than the best of the two
    match (base, allocate(split, name, request.level)) {
        (Ok(base), Ok(split)) => match (priced_in_loops(&base), priced_in_loops(&split)) {
            (Some(one), Some(other)) if cheaper(request.level, other, one) => Ok(split),
            _ => Ok(base),
        },
        (_, Ok(split)) => Ok(split),
        (base, Err(_)) => base,
    }
}

/// Bytes and the clocks weighted by loop depth of an allocated function. The
/// same allocation is priced again wherever a candidate comes out as another (a
/// stack of the same slots, a variant that allocates alike): what was priced
/// once is known by its content.
fn priced_in_loops(one: &Allocated) -> Option<(u32, u64)> {
    let key = price_key(one);
    PRICINGS.with(|counts| counts.set((counts.get().0 + 1, counts.get().1)));
    if let Some(known) = PRICES.with(|prices| prices.borrow().get(&key).copied()) {
        // Z80_VERIFY_PRICES: every hit is priced again and must agree (a key
        // that misses an input fails here)
        if std::env::var_os("Z80_VERIFY_PRICES").is_some() {
            assert_eq!(known, price_now(one), "a priced allocation's key misses an input");
        }
        return known;
    }
    PRICINGS.with(|counts| counts.set((counts.get().0, counts.get().1 + 1)));
    let price = price_now(one);
    PRICES.with(|prices| {
        let mut prices = prices.borrow_mut();
        if prices.len() >= PRICES_KEPT {
            prices.clear();
        }
        prices.insert(key, price);
    });
    price
}

fn price_now(one: &Allocated) -> Option<(u32, u64)> {
    let (function, assignment, slots, reads, frequencies, _) = one;
    let lines = finish(function, assignment, 0, slots, reads.clone());
    let kept = frequencies.as_ref().map(|own| expand::replace_frequencies(own.clone()));
    let price = lines.ok().map(expand::price_finished);
    if let Some(kept) = kept {
        expand::replace_frequencies(kept);
    }
    price
}

/// Prices kept by [`price_key`] before the table is emptied.
const PRICES_KEPT: usize = 4096;

thread_local! {
    static PRICES: std::cell::RefCell<llrm_support::hash::HashMap<(u64, u64), Option<(u32, u64)>>> =
        std::cell::RefCell::new(Default::default());
    /// Pricings asked for, and run, since the last [`take_pricings`].
    static PRICINGS: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
}

/// The pricings asked for on this thread since the last call, and those that
/// were run: the rest were known.
pub fn take_pricings() -> (usize, usize) {
    PRICINGS.with(|one| one.replace((0, 0)))
}

/// Everything `priced_in_loops` reads of an allocation, as two hashes.
fn price_key(one: &Allocated) -> (u64, u64) {
    use std::hash::Hash;
    let (function, assignment, slots, reads, frequencies, _) = one;
    let mut both = Both::new();
    write_ambient_state(&mut both);
    hash_function(function, &mut both);
    assignment.0.hash(&mut both);
    slots.hash(&mut both);
    let mut reads: Vec<(&u32, &usize)> = reads.iter().collect();
    reads.sort_unstable();
    reads.hash(&mut both);
    frequencies.is_some().hash(&mut both);
    if let Some(own) = frequencies {
        let mut own: Vec<(u32, u64)> = own.iter().map(|(id, one)| (*id, one.to_bits())).collect();
        own.sort_unstable();
        own.hash(&mut both);
    }
    both.finish_pair()
}

/// Whether the price `one` (bytes, clocks) beats `other`: bytes first, clocks
/// only break a tie, at every level (the 2026-11-14 ruling for the z80: always
/// the smallest code, clocks the second goal; a clock gain never buys
/// bytes). It was weighted clocks plus 3 T a byte at -O2 and -O3 and bytes
/// first at -O1, -Os and -Oz.
fn cheaper(
    _level: Level,
    one: (u32, u64),
    other: (u32, u64),
) -> bool {
    one < other
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lines kept for a module were found by its address, which the next
    /// module had once the first was dropped.
    #[test]
    fn a_dropped_modules_lines_are_not_the_next_ones() {
        for number in 0..64 {
            let dropped = Held(Selections::new(Vec::new()));
            KEPT_LINES.with(|kept| kept.borrow_mut().insert((dropped, "f".to_owned(), number), Vec::new()));
            let next = Held(Selections::new(Vec::new()));
            assert!(KEPT_LINES.with(|kept| !kept.borrow().contains_key(&(next, "f".to_owned(), number))));
        }
    }

    /// A price is known by its content: the same allocation priced under
    /// another ambient state (the bytes-first switch, the pricing mode, a
    /// switch of the environment, the block frequencies) is another price, and
    /// must not be handed the first one.
    #[test]
    fn an_allocation_priced_under_another_ambient_state_has_another_price_key() {
        let request = Request::new(Level::O2);
        let selected = cached_selections(include_str!("../tests/kernels/ir/lz4.ll"), &request).expect("selects");
        let function = machine_function_with(&selected, "lz4", true).expect("builds");
        let assignment = Assignment(vec![RegId::default(); function.classes.len()]);
        let one: Allocated = (function, assignment, Vec::new(), Default::default(), None, None);
        let key = || price_key(&one);
        let base = key();
        assert_eq!(base, key(), "the same state has the same key");
        for (what, flip) in [
            ("BYTES_FIRST", Box::new(|| expand::BYTES_FIRST.with(|one| one.set(!one.get()))) as Box<dyn Fn()>),
            ("PRICING", Box::new(|| expand::PRICING.with(|one| one.set(!one.get())))),
            ("SLOT_BY_CONFLICTS", Box::new(|| SLOT_BY_CONFLICTS.with(|one| one.set(!one.get())))),
        ] {
            flip();
            let changed = key();
            flip();
            assert_ne!(changed, base, "the key does not see {what}");
        }
        let kept = expand::frequencies();
        expand::set_frequencies(&[(7, 3.5)]);
        let changed = key();
        expand::set_frequencies(&kept.into_iter().collect::<Vec<_>>());
        assert_ne!(changed, base, "the key does not see the block frequencies");
        assert_eq!(key(), base, "the state is restored");
    }

    /// Comparing the two forms of a function as `Debug` text of both was 3% of
    /// switch_jump_table -O2; two functions that differ in a field must still
    /// differ, or the copied and kept forms are taken for one.
    #[test]
    fn two_functions_differing_in_one_operand_are_not_the_same_function() {
        let request = Request::new(Level::O2);
        let selected = cached_selections(include_str!("../tests/kernels/ir/lz4.ll"), &request).expect("selects");
        let base = machine_function_with(&selected, "lz4", true).expect("builds");
        assert!(same_function(&base, &base.clone()), "a copy is the same function");
        let mut other = base.clone();
        let imm = other
            .blocks
            .iter_mut()
            .flat_map(|block| block.insts.iter_mut())
            .flat_map(|inst| inst.operands.iter_mut())
            .find_map(|operand| if let Operand::Imm(value) = operand { Some(value) } else { None })
            .expect("an immediate");
        *imm += 1;
        assert!(!same_function(&base, &other), "one immediate differs");
    }

    /// The key bytes are hashed by `wyhash`, no longer SipHash and Fx per
    /// write: a flipped bit anywhere, a longer key that only adds zero
    /// bytes, and the two seeds must all change what the memo sees.
    #[test]
    fn the_key_hash_changes_with_every_bit_and_with_the_length() {
        let base: Vec<u8> = (0..70u8).map(|at| at.wrapping_mul(37)).collect();
        let (first, second) = (wyhash(&base, 1), wyhash(&base, 2));
        assert_ne!(first, second, "the seeds");
        let mut seen = llrm_support::hash::HashSet::from_iter([first]);
        for at in 0..base.len() {
            for bit in 0..8 {
                let mut flipped = base.clone();
                flipped[at] ^= 1 << bit;
                assert!(seen.insert(wyhash(&flipped, 1)), "bit {bit} of byte {at}");
            }
        }
        for length in 0..40 {
            assert!(seen.insert(wyhash(&vec![0u8; length], 1)), "{length} zero bytes");
        }
    }

    /// A hasher call per small field cost more than the bytes it hashed (a
    /// tenth of switch_jump_table -O2): the key is hashed in one run.
    #[test]
    fn a_key_is_hashed_in_one_run_not_one_per_field() {
        let request = Request::new(Level::O2);
        let selected = cached_selections(include_str!("../tests/kernels/ir/lz4.ll"), &request).expect("selects");
        let function = machine_function_with(&selected, "lz4", true).expect("builds");
        let before = RUNS.with(|count| count.get());
        let one = allocation_key(&function, "lz4", false, Level::O2, false);
        assert_eq!(RUNS.with(|count| count.get()) - before, 1, "one hash run for the whole key");
        assert_eq!(one, allocation_key(&function, "lz4", false, Level::O2, false));
    }

    /// The allocation key is a hash of the function's fields, not of its
    /// `Debug` text (a fifth of int64_divmod_edges -O2): two functions that
    /// differ in any field must not share a key, or the memo hands one
    /// the other's allocation. Each flag, operand and list of an instruction
    /// changes the key.
    #[test]
    fn a_change_to_any_field_of_an_instruction_changes_the_allocation_key() {
        let request = Request::new(Level::O2);
        let ir = include_str!("../tests/kernels/ir/lz4.ll");
        let selected = cached_selections(ir, &request).expect("selects");
        let base = machine_function_with(&selected, "lz4", true).expect("builds");
        let key = |function: &MFunction| allocation_key(function, "lz4", false, Level::O2, false);
        let same = key(&base);
        assert_eq!(same, key(&base.clone()), "a copy has its key");
        let at = base
            .blocks
            .iter()
            .position(|block| {
                block.insts.iter().any(|inst| inst.operands.iter().any(|op| matches!(op, Operand::Imm(_))))
            })
            .expect("an immediate somewhere");
        let inst = base.blocks[at]
            .insts
            .iter()
            .position(|inst| inst.operands.iter().any(|op| matches!(op, Operand::Imm(_))))
            .expect("an immediate");
        let edits: Vec<(&str, Box<dyn Fn(&mut MFunction)>)> = vec![
            ("name", Box::new(|f| f.name.push('x'))),
            ("optimize_for_size", Box::new(|f| f.optimize_for_size ^= true)),
            ("locals", Box::new(|f| f.locals.push((99, 2, 1)))),
            ("block id", Box::new(move |f| f.blocks[at].id += 1)),
            (
                "operand",
                Box::new(move |f| {
                    for op in &mut f.blocks[at].insts[inst].operands {
                        if let Operand::Imm(value) = op {
                            *value += 1;
                        }
                    }
                }),
            ),
            ("call", Box::new(move |f| f.blocks[at].insts[inst].call ^= true)),
            ("terminator", Box::new(move |f| f.blocks[at].insts[inst].terminator ^= true)),
            ("barrier", Box::new(move |f| f.blocks[at].insts[inst].barrier ^= true)),
            // the field itself, not the accessor, is what the key hashes: a
            // destructured toggle is no read of it (`flag_accessors.rs` scans
            // for `.sets_flags` as a read)
            (
                "sets_flags",
                Box::new(move |f| {
                    let Inst { sets_flags, .. } = &mut f.blocks[at].insts[inst];
                    *sets_flags ^= true;
                }),
            ),
            ("remade_sets_flags", Box::new(move |f| f.blocks[at].insts[inst].remade_sets_flags ^= true)),
            (
                "reads_flags",
                Box::new(move |f| {
                    let Inst { reads_flags, .. } = &mut f.blocks[at].insts[inst];
                    *reads_flags ^= true;
                }),
            ),
            ("may_load", Box::new(move |f| f.blocks[at].insts[inst].may_load ^= true)),
            ("may_store", Box::new(move |f| f.blocks[at].insts[inst].may_store ^= true)),
            ("side_effects", Box::new(move |f| f.blocks[at].insts[inst].side_effects ^= true)),
            ("cheap_as_move", Box::new(move |f| f.blocks[at].insts[inst].cheap_as_move ^= true)),
            ("invariant_load", Box::new(move |f| f.blocks[at].insts[inst].invariant_load ^= true)),
            ("rematerializable", Box::new(move |f| f.blocks[at].insts[inst].rematerializable ^= true)),
            ("early_clobber", Box::new(move |f| f.blocks[at].insts[inst].early_clobber ^= true)),
            ("commutable", Box::new(move |f| f.blocks[at].insts[inst].commutable ^= true)),
            ("origin", Box::new(move |f| f.blocks[at].insts[inst].origin += 1)),
            ("ties", Box::new(move |f| f.blocks[at].insts[inst].ties.push((0, 1)))),
            ("form_operands", Box::new(move |f| f.blocks[at].insts[inst].form_operands.push(Operand::Imm(7)))),
        ];
        for (field, edit) in edits {
            let mut changed = base.clone();
            edit(&mut changed);
            assert_ne!(key(&changed), same, "the key does not see `{field}`");
        }
    }

    /// call_keeps -O1: `churn` with the routines 920 B / 8709 T, inline 1136 B
    /// / 6922 T. The smaller relative regret picked the inline form on a 2%
    /// margin (1.235 against 1.258) and crossed SDCC's bytes bar (1610 B, bar
    /// 1535); O1 is strict on both axes and takes no growth in bytes for
    /// clocks; so do -O2 and -O3 (1 B = 3 T took the inline form there:
    /// 1787 T under the routines for 216 B over the bytes bar).
    #[test]
    fn at_o1_a_form_that_grows_bytes_for_clocks_does_not_win() {
        let (calls, inline) = ((920, 8709), (1136, 6922));
        for level in [Level::O1, Level::O2, Level::O3, Level::Os, Level::Oz] {
            assert!(prefers(level, calls, inline) && !prefers(level, inline, calls), "{level:?}");
            // equal bytes: the clocks decide
            assert!(prefers(level, (1000, 11000), (1000, 14300)), "{level:?}");
        }
    }

    /// div_constants_long -O1 took `call __ashlsi3` for a xorshift step (-14 B,
    /// +10% clocks measured): O1 takes the bytes, per function, as the
    /// module price cannot see the call's clocks and the bytes either way.
    #[test]
    fn at_o1_a_call_is_priced_against_its_own_function_not_the_module() {
        let routines = llrm_support::hash::HashSet::from_iter(["__ashlsi3".to_owned()]);
        let priced = |name: &str, bytes, clocks, reached| Priced {
            name: name.to_owned(),
            bytes,
            clocks,
            reached,
            calls: Vec::new(),
        };
        let hot_loop = priced("main", 4000, 40_000_000, Default::default());
        let step =
            ("step".to_owned(), priced("step", 30, 700, routines), Some(priced("step", 44, 120, Default::default())));
        let variants: Variants = (vec![hot_loop], vec![step]);
        let (calls, inline) = (llrm_support::hash::HashSet::default(), llrm_support::hash::HashSet::from_iter([0]));
        let module = |form| module_price(&variants, form);
        assert!(prefers(Level::O1, module(&calls), module(&inline)));
        assert!(prefers(Level::O1, own_price(&variants, &calls, 0), own_price(&variants, &inline, 0)));
    }

    /// Bytes first at every level: a form that is 30% slower for 5% fewer bytes
    /// wins at -O2 and -O3 as at the size levels (the 2026-11-14 ruling; 1
    /// B = 3 T took the faster one).
    #[test]
    fn every_level_takes_the_bytes_first() {
        let (small, fast) = ((1900, 14300), (2000, 11000));
        for level in [Level::O1, Level::O2, Level::O3, Level::Os, Level::Oz] {
            assert!(prefers(level, small, fast) && !prefers(level, fast, small), "{level:?}");
        }
    }

    /// The push and pop form is smaller and dearer in clocks: kept at every
    /// level (bytes first), and a tie stays framed.
    #[test]
    fn push_and_pop_stay_only_where_they_price_lower() {
        let (framed, stacked) = (Some((1000, 50_000)), Some((960, 51_000)));
        assert!(keeps_stacked(Level::Os, framed, stacked) && keeps_stacked(Level::Oz, framed, stacked));
        assert!(keeps_stacked(Level::O2, framed, stacked) && keeps_stacked(Level::O3, framed, stacked));
        let cheaper_stack = Some((960, 49_000));
        assert!(keeps_stacked(Level::O2, framed, cheaper_stack));
        assert!(!keeps_stacked(Level::Os, framed, framed) && !keeps_stacked(Level::O2, framed, framed));
        assert!(keeps_stacked(Level::O2, None, stacked));
        // loop_fusion `same`: 13 B (10%) smaller for 4% more weighted clocks
        let (framed, stacked) = (Some((124, 6472)), Some((111, 6746)));
        assert!(keeps_stacked(Level::O1, framed, stacked) && keeps_stacked(Level::O2, framed, stacked));
        assert!(!keeps_stacked(Level::O1, stacked, framed));
    }

    /// A variant 61 B bigger for 107 clocks fewer won on the clocks alone
    /// (tail_calls -O1, 4444 B to 4505 B).
    #[test]
    fn a_bigger_variant_does_not_win_on_fewer_clocks_alone() {
        assert!(!cheaper(Level::O2, (4505, 85_000), (4444, 85_107)));
        assert!(cheaper(Level::O2, (4440, 85_000), (4444, 85_107)));
    }

    /// A select side made by an instruction that sets the flags, named in its
    /// operands or not (`XOR16i`), was sunk into the arm ahead of a second
    /// select that still read the compare: i64 `ssub.sat` in a loop gave 0 for
    /// the saturated -1. Neither form may sink.
    #[test]
    fn a_flag_setting_select_side_is_not_sunk_ahead_of_another_select() {
        let flags = Reg::Phys(crate::reg::FLAGS);
        let cmov = |result: u32, on_true: u32| {
            let mut inst = Inst::new(
                Kind::Op("CMOV16"),
                vec![
                    Operand::Def(Reg::Virt(result)),
                    Operand::Use(Reg::Virt(9)),
                    Operand::Use(Reg::Virt(on_true)),
                    Operand::Imm(0),
                    Operand::Use(flags),
                ],
            );
            inst.reads_flags = true;
            inst
        };
        for named in [false, true] {
            let mut compare = Inst::new(Kind::Op("BIT7_16"), vec![Operand::Def(flags), Operand::Use(Reg::Virt(8))]);
            compare.sets_flags = true;
            let mut operands = vec![Operand::Def(Reg::Virt(1)), Operand::Use(Reg::Virt(8))];
            if named {
                operands.push(Operand::Def(flags));
            }
            let mut side = Inst::new(Kind::Op("XOR16i"), operands);
            side.sets_flags = true;
            let mut function = MFunction::new("f");
            function.blocks.push(Block { id: 0, insts: vec![compare, side, cmov(2, 1), cmov(3, 8)], phis: Vec::new() });
            assert!(sunk_operand(&function, 0, 2, Reg::Virt(1)).is_none(), "flag operand named: {named}");
        }
    }

    /// `or a; ...; add hl, de; ...; cp a, 0; jr nz` lost its `or`: the test was
    /// dropped across the `add hl`, whose Z the CPU keeps, but the flag
    /// liveness that followed read the `add` as a full flag def and deleted the
    /// `or` chain; the `jr nz` then read the `add`'s flags and `(long)(3.0
    /// / 1.0)` was 4 (f64 divide of a mantissa at least 1 with fraction
    /// bits). The test stays whenever a flag setter lies between.
    #[test]
    fn a_zero_test_is_kept_where_another_flag_setter_lies_between() {
        let (a, flags) = (Reg::Phys(crate::reg::A), Reg::Phys(crate::reg::FLAGS));
        let mut or = Inst::new(Kind::Op("OR8r"), vec![Operand::Def(a), Operand::Use(a), Operand::Use(Reg::Virt(2))]);
        or.sets_flags = true;
        let mut add = Inst::new(Kind::Op("ADD16"), vec![Operand::Def(Reg::Virt(5)), Operand::Use(Reg::Virt(6))]);
        add.sets_flags = true;
        let mut test = Inst::new(Kind::Op("CP8i"), vec![Operand::Def(flags), Operand::Use(a), Operand::Imm(0)]);
        test.sets_flags = true;
        let mut jump = Inst::new(Kind::Op("JPNZ"), vec![Operand::Block(1), Operand::Use(flags)]);
        jump.reads_flags = true;
        jump.terminator = true;
        let insts = vec![
            Inst::new(Kind::Copy, vec![Operand::Def(a), Operand::Use(Reg::Virt(1))]),
            or,
            Inst::new(Kind::Copy, vec![Operand::Def(Reg::Virt(3)), Operand::Use(a)]),
            add,
            Inst::new(Kind::Copy, vec![Operand::Def(a), Operand::Use(Reg::Virt(3))]),
            test,
            jump,
        ];
        let mut function = MFunction::new("f");
        function.blocks.push(Block { id: 0, insts, phis: Vec::new() });
        eliminate_tests(&mut function);
        eliminate_dead(&mut function);
        let insts = &function.blocks[0].insts;
        let reader = insts.iter().position(|inst| inst.reads_flags()).expect("the jump stays");
        let setter =
            insts[..reader].iter().rposition(|inst| inst.sets_flags()).expect("something sets the flags it reads");
        assert_ne!(insts[setter].kind, Kind::Op("ADD16"), "the jump reads the add's flags: {insts:?}");
    }
}

/// Allocates `function`; where the first allocation fails, once more with the
/// copies from the argument registers left unjoined. A joined copy pins the
/// argument's pair for the whole of the value's range: a `long long` held in
/// four argument registers has no room left to split (`greedy could not
/// allocate`). The pin does not join them either (`canJoinPhys`).
///
/// Where the choice can allocate better, the other choices are allocated too
/// and the cheaper by the loop's weighted clocks stays, bytes first at the
/// size levels and clocks plus 3 a byte otherwise: the argument copies left or
/// joined, joined in either copy order (a constant kept in a register of its
/// own, or not), and a byte wanted both in `a` and in a register of its own
/// loaded through `a` or through `hl`.
///
/// DEVIATE Z80-ALLOC-EXPLORE (owner z80, exit 2027-01-14): the pin
/// allocates a function once
/// (<https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/RegAllocGreedy.cpp#L2942>,
/// `RAGreedy::run`). Here a function is allocated up to 16 times: the Source
/// and ILP schedules (Z80S1) x the plain and the constant-hoisted function
/// (`allocated_with`) x this first allocation and its three `improved`
/// choices; the cheapest stays. tests/run/c/fixed_point -O2: 12 allocations
/// were 88% of a 2.0 s compile. The second copy order of a loop's joined
/// argument copies is +39% instructions on the 49 cells it was measured for,
/// and neither order is smaller everywhere (one order alone: +17 to +66 B a
/// level on 189 programs; both: -71 to -100 B, no program larger). Exit: a
/// size-priced budget (Tti), today's behaviour below its size.
/// Renewed 2026-12-15 on one order alone +17 to +66 B a level on 189 programs,
/// both -71 to -100 B (first recorded in #11454, 2026-12-09); re-measure by
/// 2027-01-07, owner z80.
fn allocate(
    function: MFunction,
    name: &str,
    level: Level,
) -> Result<Allocated, String> {
    allocate_from(function, name, level, None)
}

/// [`allocate`], from the first allocation of `function` where one is at hand.
fn allocate_from(
    function: MFunction,
    name: &str,
    level: Level,
    first: Option<First>,
) -> Result<Allocated, String> {
    let first = match first {
        Some(first) => first,
        None => allocate_first(function.clone(), name, level)?,
    };
    let (best, folds) = improved(first, function.clone(), name, level);
    // DEVIATE Z80-FOLD-PRICE (owner z80, exit 2027-01-14): the pin's spill
    // slots are all frame cells, so it folds every spilled read. Here a slot
    // can also be a `push` and a `pop` (1 B against 3 B and no frame), chosen
    // after allocation: a spilled read is taken from its cell where the
    // function is cheaper for it, every other choice explored on both. Exit:
    // the stack slots chosen before the fold.
    // Without a fold in the allocations that made `best`, the same allocations
    // under `NO_FOLD` are the same.
    // Renewed 2026-12-15 on row Z80-FOLD-PRICE
    // (docs/working/z80-deviation-rows.md); re-measure by 2027-01-07, owner
    // z80.
    if folds == 0 || !best.0.blocks.iter().flat_map(|block| &block.insts).any(reads_its_cell) {
        return Ok(best);
    }
    crate::regalloc::NO_FOLD.with(|one| one.set(true));
    NO_FOLD_TRIALS.with(|one| one.set(one.get() + 1));
    let other = allocate_first(function.clone(), name, level).map(|first| improved(first, function, name, level).0);
    crate::regalloc::NO_FOLD.with(|one| one.set(false));
    Ok(match other {
        Ok(other) => match (priced_in_loops(&best), priced_in_loops(&other)) {
            (Some(now), Some(then)) if cheaper(level, then, now) => other,
            _ => best,
        },
        Err(_) => best,
    })
}

/// Whether joining the guard and latch of the repeating loops stays for this
/// function: decided once, on the first allocation of each, so the variants
/// below all run in the one mode. Joined, the allocator can spill and place
/// slots worse; the function as it was wins where it prices cheaper (DEVIATE
/// Z80T1).
fn repeating_loop_fold_wins(
    function: &MFunction,
    name: &str,
    level: Level,
) -> (bool, Option<First>) {
    if matches!(level, Level::Os | Level::Oz) {
        return (true, None);
    }
    LOOPS_FOLDED.with(|one| one.set(false));
    let Ok((joined, apart)) = allocate_first_apart(function.clone(), name, level, true) else { return (true, None) };
    // one allocation, finished with and without the merge; the one kept is the
    // first of the function in the chosen mode
    let Some(apart) = apart.filter(|_| LOOPS_FOLDED.with(|one| one.get())) else { return (true, Some(joined)) };
    if matches!(
        (priced_in_loops(&joined.0), priced_in_loops(&apart)),
        (Some(now), Some(then)) if cheaper(level, then, now)
    ) {
        (false, Some((apart, joined.1, joined.2, joined.3)))
    } else {
        (true, Some(joined))
    }
}

/// What a first allocation leaves: the allocation, whether `strict` held a
/// byte back from `a`, whether the other choices are worth exploring (not
/// after the fallback), and how many spilled reads it folded.
type First = (Allocated, bool, bool, usize);

/// The first allocation of `function`; where it fails, once more with the
/// copies from the argument registers left unjoined.
fn allocate_first(
    function: MFunction,
    name: &str,
    level: Level,
) -> Result<First, String> {
    allocate_first_apart(function, name, level, false).map(|(first, _)| first)
}

/// [`allocate_first`], and with `want_apart` the same allocation finished
/// without the hot loops' tail merge (`allocate_once_with`).
fn allocate_first_apart(
    function: MFunction,
    name: &str,
    level: Level,
    want_apart: bool,
) -> Result<(First, Option<Allocated>), String> {
    let folds = folds_made();
    match allocate_with_apart(None, true, function.clone(), name, level, want_apart) {
        Ok((best, held, apart)) => Ok(((best, held, true, folds_made() - folds), apart)),
        Err(first) => allocate_with(Some(PinnedCopies::Left), true, function, name, level)
            .map(|(done, _)| ((done, false, false, folds_made() - folds), None))
            .map_err(|_| first),
    }
}

fn allocate_with(
    pinned: Option<PinnedCopies>,
    strict: bool,
    function: MFunction,
    name: &str,
    level: Level,
) -> Result<(Allocated, bool), String> {
    allocate_with_apart(pinned, strict, function, name, level, false).map(|(best, held, _)| (best, held))
}

fn allocate_with_apart(
    pinned: Option<PinnedCopies>,
    strict: bool,
    function: MFunction,
    name: &str,
    level: Level,
    want_apart: bool,
) -> Result<(Allocated, bool, Option<Allocated>), String> {
    crate::regalloc::PINNED.with(|one| one.set(pinned));
    let done = allocate_once_with(function, name, strict, level, want_apart);
    crate::regalloc::PINNED.with(|one| one.set(None));
    done
}

/// The other choices, allocated too, each stays if it is cheaper than the
/// best so far: the argument copies left or joined, joined in either copy
/// order, and a byte wanted both in `a` and in a register of its own loaded
/// through `a` or through `hl`.
fn improved(
    (mut best, held, explore, first_folds): First,
    function: MFunction,
    name: &str,
    level: Level,
) -> (Allocated, usize) {
    let folds = folds_made();
    if !explore {
        return (best, first_folds);
    }
    let has_loop = !Cfg::new(&function).loops().is_empty();
    let mut others = Vec::new();
    if has_loop {
        // The other of joined and left, then joined in the other copy order.
        let other = match crate::regalloc::stated_pinned_copies() {
            PinnedCopies::Left => PinnedCopies::Joined,
            PinnedCopies::Joined | PinnedCopies::JoinedAsValues => PinnedCopies::Left,
        };
        others.push((Some(other), true));
        others.push((Some(PinnedCopies::JoinedAsValues), true));
    }
    if held {
        others.push((None, false));
    }
    for (pinned, strict) in others {
        let Ok((other, _)) = allocate_with(pinned, strict, function.clone(), name, level) else { continue };
        if let (Some(now), Some(then)) = (priced_in_loops(&best), priced_in_loops(&other)) {
            if cheaper(level, then, now) {
                best = other;
            }
        }
    }
    (best, first_folds + folds_made() - folds)
}

/// An ALU op or compare whose second source is a frame cell
/// (`Target::fold_spill`).
fn reads_its_cell(inst: &Inst) -> bool {
    matches!(
        inst.kind,
        Kind::Op("ADD8r" | "SUB8r" | "AND8r" | "OR8r" | "XOR8r" | "CP8r" | "AND16" | "OR16" | "XOR16")
    )
        && matches!(inst.operands.get(2), Some(Operand::Frame(_)))
        || matches!(inst.kind, Kind::Op("RELOAD8L"))
}

thread_local! {
    /// Whether `allocate_once_with` joins the guard and latch of the loops that
    /// repeat ([`repeating_loops`]).
    static HOT_LOOP_FOLD: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    /// Whether the last allocations folded a repeating loop's guard and latch.
    static LOOPS_FOLDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// Spilled reads the allocator has folded into their instruction on this
    /// thread (an op reading its frame cell, or a byte of a pair read from it).
    static FOLDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The folded spilled reads the allocations on this thread have left so far.
fn folds_made() -> usize {
    FOLDS.with(std::cell::Cell::get)
}

/// `count` folds more: a memoized allocation made them where it was first run.
fn add_folds(count: usize) {
    FOLDS.with(|one| one.set(one.get() + count));
}

thread_local! {
    /// Allocations repeated with every spilled read left unfolded (`NO_FOLD`)
    /// since the last [`take_no_fold_trials`].
    static NO_FOLD_TRIALS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Full allocations run since the last [`take_allocations`].
    static ALLOCATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Reports `stack_slot_report_by` made, and whole-function read-again
    /// analyses it ran, since the last [`take_slot_analyses`].
    static SLOT_ANALYSES: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
    /// Forms of a function (scheduler, return block copied or kept, carry form)
    /// built since the last [`take_forms_built`].
    static FORMS_BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The request's `slot_by_conflicts`, for the allocation on this thread.
    static SLOT_BY_CONFLICTS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    static STACK_REFUSALS: std::cell::RefCell<Vec<(i32, StackRefusal)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The slots `stack_slots` refused since the last call, with the first reason
/// each.
pub fn take_stack_refusals() -> Vec<(i32, StackRefusal)> {
    STACK_REFUSALS.with(|one| std::mem::take(&mut *one.borrow_mut()))
}

/// The trials with every spilled read left unfolded run on this thread since
/// the last call.
pub fn take_no_fold_trials() -> usize {
    NO_FOLD_TRIALS.with(|one| one.replace(0))
}

/// The allocations run on this thread since the last call.
pub fn take_allocations() -> usize {
    ALLOCATIONS.with(|one| one.replace(0))
}

/// The stack-slot reports made on this thread since the last call, and the
/// whole-function read-again analyses they ran: one a report, however many
/// slots it refuses.
pub fn take_slot_analyses() -> (usize, usize) {
    SLOT_ANALYSES.with(|one| one.replace((0, 0)))
}

/// The forms of a function built on this thread since the last call: each is
/// allocated a bounded number of times.
pub fn take_forms_built() -> usize {
    FORMS_BUILT.with(|one| one.replace(0))
}

/// One allocation, and whether `strict` held a byte back from `a`; with
/// `want_apart` also the function finished without
/// the hot loops' tail merge where that merge changed it: one allocation
/// serves both finishes, as the fold decision needs them
/// (`repeating_loop_fold_wins`).
fn allocate_once_with(
    function: MFunction,
    name: &str,
    strict: bool,
    level: Level,
    want_apart: bool,
) -> Result<(Allocated, bool, Option<Allocated>), String> {
    if llrm_support::env_set("LLRM_NO_Z80_MEMO") {
        return allocate_once_computed(function, name, strict, level, want_apart);
    }
    let key = allocation_key(&function, name, strict, level, want_apart);
    if let Some(done) = ALLOCATED.with(|memo| memo.borrow().get(&key).cloned()) {
        if let Some(folded) = done.loops_folded {
            LOOPS_FOLDED.with(|one| one.set(folded));
        }
        HOT_LOOP_FOLD.with(|one| one.set(done.hot_loop_fold));
        STACK_REFUSALS.with(|one| one.borrow_mut().extend(done.refusals.iter().copied()));
        add_folds(done.folds);
        return done.result;
    }
    let refusals = STACK_REFUSALS.with(|one| one.borrow().len());
    let folds = folds_made();
    let (folded_before, hot_before) = (LOOPS_FOLDED.with(|one| one.get()), HOT_LOOP_FOLD.with(|one| one.get()));
    let result = allocate_once_computed(function, name, strict, level, want_apart);
    let (folded, hot_loop_fold) = (LOOPS_FOLDED.with(|one| one.get()), HOT_LOOP_FOLD.with(|one| one.get()));
    let done = AllocatedBefore {
        result: result.clone(),
        loops_folded: (folded != folded_before).then_some(folded),
        hot_loop_fold: if hot_loop_fold != hot_before { hot_loop_fold } else { hot_before },
        refusals: STACK_REFUSALS.with(|one| one.borrow()[refusals..].to_vec()),
        folds: folds_made() - folds,
    };
    ALLOCATED.with(|memo| {
        let mut memo = memo.borrow_mut();
        if memo.len() >= ALLOCATED_KEPT {
            memo.clear();
        }
        memo.insert(key, done);
    });
    result
}

/// How many allocations [`ALLOCATED`] keeps before it starts again.
const ALLOCATED_KEPT: usize = 512;

/// What one [`allocate_once_computed`] left besides its result, for a call with
/// the same inputs to leave again.
#[derive(Clone)]
struct AllocatedBefore {
    result: Result<(Allocated, bool, Option<Allocated>), String>,
    /// `LOOPS_FOLDED` after the call, where the call changed it.
    loops_folded: Option<bool>,
    hot_loop_fold: bool,
    refusals: Vec<(i32, StackRefusal)>,
    /// Spilled reads the call folded ([`folds_made`]).
    folds: usize,
}

thread_local! {
    /// The allocations of the compile on this thread, by everything one reads
    /// ([`allocation_key`]). The variants a function is built in (the module's
    /// unroll and inline variants, the source and ILP schedules, the copied and
    /// kept return blocks, the joined and unjoined copies) mostly feed the
    /// allocator the same function again: loop_fusion
    /// -O2 ran it 84 times on 64 distinct inputs, idioms -O2 992 times on 312.
    static ALLOCATED: std::cell::RefCell<llrm_support::hash::HashMap<(u64, u64), AllocatedBefore>> =
        std::cell::RefCell::new(llrm_support::hash::HashMap::default());
}

/// Everything [`allocate_once_computed`] reads: the function as it is, the
/// choices of the caller, the state of the thread the allocator and the pricing
/// read, and the LLRM_ and Z80_ switches of the environment. Two 64-bit hashes
/// of its text, taken as it is written: the text of a function is not kept.
fn allocation_key(
    function: &MFunction,
    name: &str,
    strict: bool,
    level: Level,
    want_apart: bool,
) -> (u64, u64) {
    use std::fmt::Write;

    // The scalars as text, the function as its fields: `Debug` of a function is
    // the cost of the key (`int64_divmod_edges`: a fifth of the compile),
    // and most of it is the selector's `form` of each instruction.
    let mut both = Both::new();
    let _ = write!(both, "{name}|{strict}|{level:?}|{want_apart}|");
    write_ambient_state(&mut both);
    hash_function(function, &mut both);
    both.finish_pair()
}

/// What the allocator and the pricing read besides their arguments: the
/// switches of the environment, the block frequencies and the state of the
/// thread.
fn write_ambient_state(both: &mut Both) {
    use std::fmt::Write;
    let _ = write!(both, "{:?}|", crate::regalloc::PINNED.with(|one| one.get()));
    write_ambient_state_but_pinned(both);
}

/// The switches of the environment, as text. They are those the process
/// started with (`llrm_support::env_set`), so they are read once: a key is made
/// for every price.
fn environment() -> &'static str {
    static SWITCHES: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        let mut switches: Vec<(String, String)> =
            std::env::vars().filter(|(name, _)| name.starts_with("LLRM_") || name.starts_with("Z80_")).collect();
        switches.sort();
        format!("{switches:?}")
    });
    &SWITCHES
}

/// [`write_ambient_state`] without the pinned copy mode.
fn write_ambient_state_but_pinned(both: &mut Both) {
    use std::fmt::Write;
    let environment = environment();
    let mut frequencies: Vec<(u32, u64)> =
        expand::frequencies().into_iter().map(|(id, one)| (id, one.to_bits())).collect();
    frequencies.sort_unstable();
    let _ = write!(
        both,
        "{}|{}|{}|{}|{}|{}|{}|{}|{environment}|{frequencies:?}|",
        crate::regalloc::NO_FOLD.with(|one| one.get()),
        LOOPS_FOLDED.with(|one| one.get()),
        HOT_LOOP_FOLD.with(|one| one.get()),
        SLOT_BY_CONFLICTS.with(|one| one.get()),
        expand::BYTES_FIRST.with(|one| one.get()),
        expand::PRICING.with(|one| one.get()),
        ILP.with(|one| one.get()),
        GENERIC_FORM.with(|one| one.get()),
    );
}

#[cfg(test)]
thread_local! {
    /// Key hash runs made, for the test that keeps them to one per key.
    static RUNS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The bytes of a key, hashed twice (two seeds) in one run when the key is
/// complete: a hasher call per small field cost more than the bytes it hashes
/// (SipHash, then Fx per write, were 4% of int64_divmod_edges -O2).
struct Both {
    bytes: Vec<u8>,
}

impl Both {
    fn new() -> Self {
        Both { bytes: Vec::with_capacity(4096) }
    }

    fn finish_pair(&self) -> (u64, u64) {
        #[cfg(test)]
        RUNS.with(|count| count.set(count.get() + 1));
        (wyhash(&self.bytes, 0x243f_6a88_85a3_08d3), wyhash(&self.bytes, 0x1319_8a2e_0370_7344))
    }
}

/// wyhash (final version 4, one lane): 64 bits of `bytes`, folding two words
/// at a time through a 64 x 64 -> 128 multiply.
fn wyhash(
    bytes: &[u8],
    seed: u64,
) -> u64 {
    const P0: u64 = 0x2d35_8dcc_aa6c_78a5;
    const P1: u64 = 0x8bb8_4b93_962e_acc9;
    fn mix(
        a: u64,
        b: u64,
    ) -> u64 {
        let product = u128::from(a) * u128::from(b);
        (product as u64) ^ ((product >> 64) as u64)
    }
    let word = |at: &[u8]| u64::from_le_bytes(at[..8].try_into().expect("eight bytes"));
    let mut seed = seed ^ mix(seed ^ P0, P1);
    let mut rest = bytes;
    while rest.len() > 16 {
        seed = mix(word(rest) ^ P1, word(&rest[8..]) ^ seed);
        rest = &rest[16..];
    }
    // the last one to 16 bytes, read up to the end of the key (zero padded
    // by the length that is mixed in below)
    let mut tail = [0u8; 16];
    tail[..rest.len()].copy_from_slice(rest);
    let (a, b) = (word(&tail), word(&tail[8..]));
    mix(P1 ^ bytes.len() as u64, mix(a ^ P1, b ^ seed))
}

impl std::fmt::Write for Both {
    fn write_str(
        &mut self,
        text: &str,
    ) -> std::fmt::Result {
        self.bytes.extend_from_slice(text.as_bytes());
        Ok(())
    }
}

impl std::hash::Hasher for Both {
    fn write(
        &mut self,
        bytes: &[u8],
    ) {
        self.bytes.extend_from_slice(bytes);
    }

    fn write_u8(
        &mut self,
        value: u8,
    ) {
        self.bytes.push(value);
    }

    fn write_u32(
        &mut self,
        value: u32,
    ) {
        self.bytes.extend_from_slice(&value.to_ne_bytes());
    }

    fn write_u64(
        &mut self,
        value: u64,
    ) {
        self.bytes.extend_from_slice(&value.to_ne_bytes());
    }

    fn write_usize(
        &mut self,
        value: usize,
    ) {
        self.bytes.extend_from_slice(&value.to_ne_bytes());
    }

    fn finish(&self) -> u64 {
        self.finish_pair().0
    }
}

thread_local! {
    /// The hash of the `Debug` text of each selector form seen, by the address
    /// of its `Arc`; the `Arc` is held, so the address names the form for as
    /// long as the entry stays.
    static FORM_HASHES: std::cell::RefCell<llrm_support::hash::HashMap<usize, (std::sync::Arc<llrm_lir::Semantics>, u64)>> =
        std::cell::RefCell::new(Default::default());
}

fn hash_form(
    form: &std::sync::Arc<llrm_lir::Semantics>,
    into: &mut Both,
) {
    use std::hash::Hash;
    let at = std::sync::Arc::as_ptr(form) as usize;
    let hash = FORM_HASHES.with(|held| {
        let mut held = held.borrow_mut();
        if held.len() > 50_000 {
            held.clear();
        }
        held.entry(at)
            .or_insert_with(|| {
                let mut text = Both::new();
                let _ = std::fmt::Write::write_fmt(&mut text, format_args!("{form:?}"));
                (form.clone(), wyhash(&text.bytes, 0))
            })
            .1
    });
    hash.hash(into);
}

/// Whether two functions agree in every field: the same 128-bit hash of all
/// of them as the allocation key (no `Debug` text of two whole functions).
fn same_function(
    one: &MFunction,
    other: &MFunction,
) -> bool {
    let hashed = |function: &MFunction| {
        let mut both = Both::new();
        hash_function(function, &mut both);
        both.finish_pair()
    };
    hashed(one) == hashed(other)
}

/// Every field of the function, in the order they are declared: a field added
/// to a type fails to compile here until it is hashed. What has no `Hash` is
/// hashed as its `Debug` text.
fn hash_function(
    function: &MFunction,
    into: &mut Both,
) {
    use std::hash::Hash;
    let MFunction {
        name,
        blocks,
        classes,
        fixed,
        locals,
        optimize_for_size,
        optnone,
        returns_twice,
        places,
        variables,
        odds,
        address_symbols: _,
    } = function;
    (name, classes.len(), fixed, locals, optimize_for_size, optnone, returns_twice, places).hash(into);
    for class in classes {
        std::mem::discriminant(class).hash(into);
    }
    let _ = std::fmt::Write::write_fmt(into, format_args!("{variables:?}|{odds:?}|"));
    blocks.len().hash(into);
    for Block { id, insts, phis } in blocks {
        (id, insts.len(), phis.len()).hash(into);
        for Phi { result, incoming } in phis {
            (result, incoming).hash(into);
        }
        for inst in insts {
            hash_inst(inst, into);
        }
    }
}

fn hash_operand(
    operand: &Operand,
    into: &mut Both,
) {
    use std::hash::Hash;
    match operand {
        Operand::Def(reg) => (0u8, reg).hash(into),
        Operand::Use(reg) => (1u8, reg).hash(into),
        Operand::Imm(value) => (2u8, value).hash(into),
        Operand::Symbol(name, offset) => (3u8, name, offset).hash(into),
        Operand::Frame(slot) => (4u8, slot).hash(into),
        Operand::Block(id) => (5u8, id).hash(into),
    }
}

fn hash_inst(
    inst: &Inst,
    into: &mut Both,
) {
    use std::hash::Hash;
    let Inst {
        kind,
        operands,
        call,
        call_clobbers,
        ties,
        terminator,
        barrier,
        sets_flags,
        remade_sets_flags,
        reads_flags,
        flags_kept,
        flags_read,
        may_load,
        may_store,
        side_effects,
        cheap_as_move,
        invariant_load,
        memory,
        rematerializable,
        early_clobber,
        commutable,
        origin,
        form,
        form_operands,
    } = inst;
    match kind {
        Kind::Op(name) => (0u8, name).hash(into),
        Kind::Copy => 1u8.hash(into),
    }
    operands.len().hash(into);
    operands.iter().for_each(|operand| hash_operand(operand, into));
    (call, ties, terminator, barrier, sets_flags, remade_sets_flags, reads_flags).hash(into);
    (flags_kept, flags_read).hash(into);
    (may_load, may_store, side_effects, cheap_as_move, invariant_load, rematerializable).hash(into);
    (early_clobber, commutable, origin).hash(into);
    match call_clobbers {
        Some(set) => (1u8, set.len(), set.iter().collect::<Vec<_>>()).hash(into),
        None => 0u8.hash(into),
    }
    if let Some(memory) = memory {
        let _ = std::fmt::Write::write_fmt(into, format_args!("{memory:?}|"));
    }
    match form {
        Some(form) => hash_form(form, into),
        None => 0u8.hash(into),
    }
    form_operands.len().hash(into);
    form_operands.iter().for_each(|operand| hash_operand(operand, into));
}

fn allocate_once_computed(
    mut function: MFunction,
    name: &str,
    strict: bool,
    level: Level,
    want_apart: bool,
) -> Result<(Allocated, bool, Option<Allocated>), String> {
    if std::env::var("LLRM_NO_Z80_NARROW").is_err() {
        crate::narrow::narrow_low_only_pairs(&mut function);
    }
    two_address(&mut function);
    let held = read_bytes_through_their_pairs(&mut function, strict);
    use_the_shift_carry(&mut function);
    if std::env::var("LLRM_NO_Z80_ADC").is_err() {
        crate::carry::use_the_carry(&mut function);
    }
    if std::env::var("LLRM_NO_Z80_STEP").is_err() {
        crate::step::step_by_small_constants(&mut function);
    }
    if std::env::var("LLRM_NO_Z80_BUMP").is_err() {
        crate::bump::step_by_flags(&mut function);
    }
    if std::env::var("LLRM_NO_Z80_SINK").is_err() {
        crate::sink_group::sink_closed_groups(&mut function);
    }
    sink_copies_before_allocation(&mut function);
    if std::env::var("LLRM_NO_Z80_FORWARD").is_err() {
        crate::forward::read_pairs_from_their_registers(&mut function);
        if std::env::var("LLRM_NO_Z80_CARRY").is_err() {
            crate::forward::carry_pairs_across_edges(&mut function);
        }
    }
    if std::env::var("LLRM_NO_Z80_COMMUTE").is_err() {
        crate::commute::commute_to_the_dying_source(&mut function);
    }
    if std::env::var("LLRM_Z80_DUMP").is_ok_and(|one| one == name) {
        dump(&function);
    }
    ALLOCATIONS.with(|one| one.set(one.get() + 1));
    // the thread state the allocator's hooks read, without the pinned copy
    // mode: two modes that coalesce alike allocate alike
    let (one, two) = {
        let mut both = Both::new();
        write_ambient_state_but_pinned(&mut both);
        both.finish_pair()
    };
    let (assignment, slots) = llrm_spike_mf::tolir::with_decide_context(one ^ two.rotate_left(1), || {
        allocate_greedy::<Z80Registers>(&mut function, Regs(&REGISTER_INFO), false)
    })?;
    add_folds(function.blocks.iter().flat_map(|block| &block.insts).filter(|inst| reads_its_cell(inst)).count());
    let reads = expand::reads(&function);
    if std::env::var("LLRM_Z80_DUMP_RA").is_ok_and(|one| one == name) {
        dump(&function);
    }
    let colored = want_apart.then(|| function.clone());
    let best = settle(function, &assignment, slots.clone(), &reads, name, level);
    let apart = match colored {
        Some(colored) if LOOPS_FOLDED.with(|one| one.get()) => {
            HOT_LOOP_FOLD.with(|one| one.set(false));
            let apart = settle(colored, &assignment, slots, &reads, name, level);
            HOT_LOOP_FOLD.with(|one| one.set(true));
            Some(apart)
        }
        _ => None,
    };
    Ok((best, held, apart))
}

/// What follows a coloring: the copies it leaves, the tail merge, and
/// [`with_its_slots`].
fn settle(
    mut function: MFunction,
    assignment: &Assignment,
    slots: Vec<(i32, <Z80Registers as Target>::Class)>,
    reads: &llrm_support::hash::HashMap<u32, usize>,
    name: &str,
    level: Level,
) -> Allocated {
    let assignment = assignment.clone();
    let reads = reads.clone();
    let mut frequencies: Option<llrm_support::hash::HashMap<u32, f64>> = None;
    remove_identity_copies(&mut function, &assignment);
    tidy_copies(&mut function, &assignment);
    use_lanes_in_place(&mut function, &assignment);
    // DEVIATE Z80T1: tail merging crosses loops at Os/Oz, and elsewhere only
    // the loops `repeating_loops` names, kept where the function without it
    // is not cheaper (`improved`). The pin merges
    // across loops before block placement (BranchFolding.cpp L1173-1203 limit
    // it to after placement), and rotateLoop does not move the merged test
    // back (FallThrough2Top ties ExitFreq). The merged guard and latch of a
    // loop cost one entry jump: -3 B for +12 T per call (xs8 -O2 28/507/105
    // -> 25/524/106), a trade the z80 has no rate for. Exit: a rate for the
    // z80, or a form of the merge that costs no clocks. Pass:
    // `BranchFolder::OptimizeFunction` with `TailMergeBlocks`, its
    // `MBBFreqInfo` kept as blocks split and merge.
    let bytes_first = matches!(level, Level::Os | Level::Oz);
    let mut moved = expand::frequencies();
    let changed = if bytes_first {
        llrm_spike_mf::branch_fold_hoisting_across_loops::<Z80Registers>(&mut function, &assignment, &mut moved)
    } else {
        let hot = if HOT_LOOP_FOLD.with(|one| one.get()) { repeating_loops(&function) } else { Default::default() };
        let changed = llrm_spike_mf::branch_fold_hoisting_across_hot_loops::<Z80Registers>(
            &mut function,
            &assignment,
            &hot,
            &mut moved,
        );
        if changed && !hot.is_empty() {
            LOOPS_FOLDED.with(|one| one.set(true));
        }
        changed
    };
    if changed {
        frequencies = Some(moved);
    }
    let size = |class| if Z80Registers::bytes_of(class) == 1 { 1 } else { 2 };
    let slots: Vec<(i32, usize)> = slots.into_iter().map(|(slot, class)| (slot, size(class))).collect();
    let merged = Merged { function, assignment, slots, reads, frequencies };
    // `MachineBlockPlacement` after the last branch fold, as the pin orders
    // them. The allocations of a function compete in one order, the winner is
    // tried in the other: placed at the speed levels (in selection order
    // object_extent_loop took an allocation 4 B larger), as selected at the
    // size levels (placed, div_constants_short took one 18 B larger).
    let mut placed = merged.clone();
    let odds = llrm_spike_mf::placement::loop_odds(&placed.function);
    llrm_spike_mf::placement::place_blocks_priced::<_, Z80Registers>(&mut placed.function, &odds, false, false, true);
    let differ = !same_function(&placed.function, &merged.function);
    let (first, other) = if bytes_first { (merged, placed) } else { (placed, merged) };
    let mut settled = with_its_slots(first, name, level);
    settled.5 = differ.then(|| std::rc::Rc::new(other));
    settled
}

/// `merged` with its slots as a frame or a stack, the cheapest, and what
/// follows: the copies' places, the post-index updates, the conditional return.
fn with_its_slots(
    merged: Merged,
    name: &str,
    level: Level,
) -> Allocated {
    let Merged { mut function, assignment, slots, reads, frequencies } = merged;
    place_copies_where_needed(&mut function, &assignment);
    read_copies_at_their_source(&mut function, &assignment);
    if std::env::var("LLRM_NO_Z80_UPDATE").is_err() {
        crate::post_update::fold(&mut function, &assignment);
    }
    // the function with every slot in the frame, to keep if the push and pop
    // form is not cheaper
    let mut framed = function.clone();
    spills_first(&mut framed, &assignment);
    narrow_reload_for_byte_shift(&mut framed, &assignment);
    drop_repeated_slot_accesses(&mut framed, &assignment, &slots);
    let framed = (framed, assignment.clone(), slots.clone(), reads.clone(), frequencies.clone(), None);
    // Pushes and pops are 1 B and 10-11 T where a slot through IX is 3 B and
    // 19 T a byte, but they change what the printer and the later choices
    // keep in a pair (fill_nest -Os: the constant 4660 left bc, +65% T): the
    // function is priced framed, with the slots that are plain stacks, and
    // with the slots read again peeked too, by the rule that picks the other
    // variants. More slots on the stack is not always cheaper
    // (logical_value -Os: +12 B).
    let mut best_price = priced_in_loops(&framed);
    let mut best = framed;
    // the base's whole-function pass (a frame of spills only is a stack, and
    // no frame) is the start to beat
    if is_a_frameless_stack(&function, &assignment) {
        let mut frameless = function.clone();
        spills_to_pushes(&mut frameless);
        best = (frameless, assignment.clone(), Vec::new(), reads.clone(), frequencies.clone(), None);
        best_price = priced_in_loops(&best);
    }
    // Z80-SLOT-CONFLICT is one more candidate, kept only where it prices
    // lower than the others
    let mut choices = vec![(false, false), (true, false)];
    if SLOT_BY_CONFLICTS.with(std::cell::Cell::get) {
        choices.push((true, true));
    }
    // the nested reload order is one more variant, priced like the others: a
    // slot read again later is a `pop` and a `push` where it is on top, and
    // the reorder can take that away (frameless -O1 +4 B)
    let mut nested = Cow::Borrowed(&function);
    let nests = nest_reloads(&mut nested, &assignment) | sink_spills(&mut nested, &assignment);
    let variants: Vec<(bool, bool, bool)> = choices
        .iter()
        .flat_map(|&(peek, by_conflicts)| {
            [(peek, by_conflicts, false)].into_iter().chain(nests.then_some((peek, by_conflicts, true)))
        })
        .collect();
    let uses = SlotUse::of(&function, &assignment);
    let nested_uses = nests.then(|| SlotUse::of(&nested, &assignment));
    for (peek, by_conflicts, nest) in variants {
        let (source, uses) = match &nested_uses {
            Some(nested_uses) if nest => (&*nested, nested_uses),
            _ => (&function, &uses),
        };
        let plan = uses.plan(peek, by_conflicts);
        let report = &plan.report;
        if peek && !by_conflicts && !nest {
            if llrm_support::env_set("LLRM_Z80_STACK_WHY") {
                for (slot, (stores, loads)) in &report.accesses {
                    let verdict = match report.refused.iter().find(|(one, _)| one == slot) {
                        Some((_, why)) => format!("refused {why:?}"),
                        None => "pushed".to_owned(),
                    };
                    eprintln!("stack-slot {name} slot {slot} stores {stores} loads {loads} {verdict}");
                }
            }
            STACK_REFUSALS.with(|one| one.borrow_mut().extend(report.refused.iter().copied()));
        }
        let pushed = &report.pushed;
        if pushed.is_empty() {
            continue;
        }
        let mut candidate = source.clone();
        plan.apply(&mut candidate, &assignment);
        let mut slots = slots.clone();
        slots.retain(|(slot, _)| !pushed.contains(slot));
        if !slots.is_empty() {
            spills_first(&mut candidate, &assignment);
            narrow_reload_for_byte_shift(&mut candidate, &assignment);
            drop_repeated_slot_accesses(&mut candidate, &assignment, &slots);
        }
        let stacked = (candidate, assignment.clone(), slots, reads.clone(), frequencies.clone(), None);
        let now = priced_in_loops(&stacked);
        if llrm_support::env_set("LLRM_Z80_STACK_PRICE") {
            eprintln!(
                "stack-price {name} {level:?} peek {peek} conflicts {by_conflicts} nest {nest} best {best_price:?} stacked {now:?}"
            );
        }
        if keeps_stacked(level, best_price, now) {
            best = stacked;
            best_price = now;
        }
    }
    // A conditional return skips the epilogue, so a function with a frame keeps
    // its jump.
    if !expand::needs_frame(&best.0, &best.2) {
        return_conditionally(&mut best.0);
    }
    best
}

/// The headers of the loops that run more than once a time they are entered, by
/// the block frequencies of the selection (the header's against the busiest
/// block that enters it from outside). Tail merging joins their guard and
/// latch: the entry jump it leaves costs a loop's entry 12 T once and saves
/// each trip a `jp` (DEVIATE Z80T1: the pin merges across loops and leaves the
/// test's place to `rotateLoop`, which ties and does not rotate one entry and
/// one exit).
fn repeating_loops(function: &MFunction) -> llrm_support::hash::HashSet<u32> {
    let cfg = Cfg::new(function);
    cfg.loops()
        .iter()
        .filter_map(|(header, body)| {
            let id = function.blocks[*header].id;
            let entering = cfg.preds[*header]
                .iter()
                .filter(|&&pred| !body[pred])
                .filter_map(|&pred| expand::frequency_of(function.blocks[pred].id))
                .fold(0.0, f64::max);
            let inside = expand::frequency_of(id)?;
            (entering > 0.0 && inside / entering >= 2.0).then_some(id)
        })
        .collect()
}

/// The slots left in the frame lose the stores and reloads that repeat what a
/// register holds (`remove_redundant_slot_accesses`). Not the slots made a
/// stack: a `pop` and `push` that peeks is one byte each, and dropping the
/// `push` leaves the slot no stack.
fn drop_repeated_slot_accesses(
    function: &mut MFunction,
    assignment: &Assignment,
    slots: &[(i32, usize)],
) {
    if std::env::var("LLRM_NO_Z80_SLOTS").is_ok() {
        return;
    }
    let ids: Vec<i32> = slots.iter().map(|&(slot, _)| slot).collect();
    llrm_spike_mf::spill::remove_redundant_slot_accesses::<Z80Registers>(function, assignment, &REGISTER_INFO, &ids);
}

/// Whether the push and pop form of a function stays: where it prices lower
/// by the rule that picks the other variants (`prefers`), or where either price
/// is missing.
fn keeps_stacked(
    level: Level,
    framed: Option<(u32, u64)>,
    stacked: Option<(u32, u64)>,
) -> bool {
    match (framed, stacked) {
        (Some(was), Some(now)) => prefers(level, now, was),
        _ => true,
    }
}

/// The sign of a word tested next to its shift left by one (`c & 0x8000 ? .. :
/// ..` beside `c << 1`) is the carry the shift left behind: `jr c` after `sla
/// e; rl d` (or `add hl, hl`). The test copied the high byte before the shift
/// and read its bit after (`ld h, d` ... `bit 7, h`), 5 B and 12 T on each of
/// crc16's 8 trips.
///
/// Only a test whose value is the one the shift read (the copy the shift is
/// tied to, unchanged since), read by branches in the block, with no flags set
/// between the shift and the test.
pub fn use_the_shift_carry(function: &mut MFunction) {
    for block in &mut function.blocks {
        let mut at = 0;
        while at < block.insts.len() {
            let found = (|| {
                let shift = &block.insts[at];
                let (
                    Kind::Op("SHL16"),
                    [Operand::Def(Reg::Virt(shifted)), Operand::Use(Reg::Virt(tied)), Operand::Imm(1)],
                ) = (shift.kind, &shift.operands[..])
                else {
                    return None;
                };
                if shifted != tied {
                    return None;
                }
                // the copy the shift's operand was made by, and the value it
                // copies
                let copy = block
                    .insts[..at]
                    .iter()
                    .rposition(
                        |inst| matches!(
                            &inst.operands[..],
                            [Operand::Def(Reg::Virt(d)), ..] if d == shifted
                        ),
                    )?;
                let [Operand::Def(_), Operand::Use(Reg::Virt(old))] = block.insts[copy].operands[..] else {
                    return None;
                };
                if block.insts[copy].kind != Kind::Copy {
                    return None;
                }
                let writes = |inst: &Inst, v: u32| {
                    inst.operands.iter().any(|o| matches!(o, Operand::Def(Reg::Virt(w)) if *w == v))
                };
                if block.insts[copy + 1..at].iter().any(|inst| writes(inst, old) || inst.call) {
                    return None;
                }
                // the test of the old value, after the shift with no flag set
                // between
                let mut test = None;
                for (k, inst) in block.insts.iter().enumerate().skip(at + 1) {
                    if inst.kind == Kind::Op("BIT7_16")
                        && matches!(
                            &inst.operands[..],
                            [_, Operand::Use(Reg::Virt(v))] if *v == old
                        )
                    {
                        test = Some(k);
                        break;
                    }
                    if inst.sets_flags() || inst.call || writes(inst, old) {
                        return None;
                    }
                }
                let test = test?;
                // every reader is a branch of this block
                let readers: Vec<usize> =
                    (test + 1..block.insts.len()).filter(|&k| block.insts[k].reads_flags()).collect();
                let flags_set_later = block.insts[test + 1..].iter().any(|inst| inst.sets_flags());
                let ends_here = block.insts.last().is_some_and(|inst| inst.terminator);
                let branches = readers.iter().all(|&k| matches!(block.insts[k].kind, Kind::Op("JPZ" | "JPNZ")));
                (!readers.is_empty() && branches && !flags_set_later && ends_here).then_some((test, readers))
            })();
            if let Some((test, readers)) = found {
                for k in readers {
                    block.insts[k].kind = match block.insts[k].kind {
                        Kind::Op("JPNZ") => Kind::Op("JPC"),
                        _ => Kind::Op("JPNC"),
                    };
                }
                block.insts.remove(test);
            }
            at += 1;
        }
    }
}

/// A byte loaded through `hl` that is wanted in `a` is loaded through
/// the pointer's own pair (`ld a, (bc)`), so the copy into `hl` is gone and
/// `hl` stays free for a pointer that has no other form (`cp (hl)`): scmp
/// copied both its pointers into `hl` on every trip. The use in `a` is
/// followed through copies, around loops.
fn read_bytes_through_their_pairs(
    function: &mut MFunction,
    strict: bool,
) -> bool {
    let copy_of = |inst: &Inst| match (inst.kind, &inst.operands[..]) {
        (Kind::Copy, [Operand::Def(to), Operand::Use(from)]) => Some((*to, *from)),
        _ => None,
    };
    // the values wanted in `a`: some use is a copy into `a` or into such a
    // value
    let mut in_a = llrm_support::hash::HashSet::<u32>::default();
    loop {
        let before = in_a.len();
        for inst in function.blocks.iter().flat_map(|block| &block.insts) {
            if let Some((to, Reg::Virt(from))) = copy_of(inst) {
                if to == Reg::Phys(reg::A) || matches!(to, Reg::Virt(w) if in_a.contains(&w)) {
                    in_a.insert(from);
                }
            }
        }
        if in_a.len() == before {
            break;
        }
    }
    // a byte some instruction other than a copy reads from its own register
    // is wanted there too: loaded in `a` it would be copied out again. Which of
    // the two is cheaper depends on the pressure on `hl`, so `strict` holds
    // such a byte back and the caller tries both
    let mut held = false;
    let read_elsewhere: llrm_support::hash::HashSet<u32> = function
        .blocks
        .iter()
        .flat_map(|block| &block.insts)
        .filter(|inst| inst.kind != Kind::Copy)
        .flat_map(|inst| &inst.operands)
        .filter_map(|operand| match operand {
            Operand::Use(Reg::Virt(v)) => Some(*v),
            _ => None,
        })
        .collect();
    for block in &mut function.blocks {
        for at in 0..block.insts.len().saturating_sub(1) {
            let (copy, load) = (&block.insts[at], &block.insts[at + 1]);
            let (
                Some((Reg::Phys(hl), _)),
                Kind::Op("LD8rm"),
                [Operand::Def(Reg::Virt(byte)), Operand::Use(Reg::Phys(pointer))],
            ) = (copy_of(copy), load.kind, &load.operands[..])
            else {
                continue;
            };
            if hl != reg::HL || *pointer != reg::HL || !in_a.contains(byte) {
                continue;
            }
            if strict && read_elsewhere.contains(byte) {
                held = true;
                continue;
            }
            let (Operand::Use(from), Operand::Def(to)) = (copy.operands[1].clone(), load.operands[0].clone()) else {
                continue;
            };
            let mut read = load.clone();
            read.kind = Kind::Op("LD8Arp");
            read.operands = vec![Operand::Def(Reg::Phys(reg::A)), Operand::Use(from)];
            let mut out = copy.clone();
            out.operands = vec![Operand::Def(to), Operand::Use(Reg::Phys(reg::A))];
            block.insts[at] = read;
            block.insts[at + 1] = out;
        }
    }
    held
}

/// The pair `register` is, or is half of, if `push` and `pop` can move it: not
/// `a`, whose pair holds the flags.
fn stack_pair(register: llrm_lir::registers::RegId) -> Option<llrm_lir::registers::RegId> {
    [reg::BC, reg::DE, reg::HL].into_iter().find(|pair| REGISTER_INFO.root(register) == *pair)
}

/// Which part of its pair `register` is: 0 the whole pair, 1 the low half, 2
/// the high half. A `pop` puts each half back where it was pushed from, so a
/// slot's spills and reloads must name the same part.
fn pair_lane(register: llrm_lir::registers::RegId) -> u8 {
    match (stack_pair(register), register) {
        (Some(pair), one) if pair == one => 0,
        (Some(pair), one) if expand::lanes(pair).is_ok_and(|(lo, _)| lo == one) => 1,
        _ => 2,
    }
}

/// For each instruction of each block, whether it lies inside the stack
/// arguments of a call: after an `ADJCALLSTACKDOWN` of bytes and before the
/// matching `ADJCALLSTACKUP`.
fn call_areas(function: &MFunction) -> Vec<Vec<bool>> {
    let entry = expand::call_bytes_at_entry(function);
    function
        .blocks
        .iter()
        .enumerate()
        .map(|(b, block)| {
            let mut area = entry[b].0 != 0;
            block
                .insts
                .iter()
                .map(|inst| {
                    match (inst.kind, inst.operands.first()) {
                        (Kind::Op("ADJCALLSTACKDOWN"), Some(Operand::Imm(size))) if *size != 0 => area = true,
                        (Kind::Op("ADJCALLSTACKUP"), Some(Operand::Imm(size))) if *size != 0 => area = false,
                        _ => {}
                    }
                    area
                })
                .collect()
        })
        .collect()
}

/// The pass the push-and-pop conversion was before `stack_slots`, the start
/// the other forms must beat. Spill slots that nothing else needs a frame for
/// become `push` and `pop`, and the frame goes: `digits` kept a counter across
/// a call with `ld -1(ix), b` / `ld b, -1(ix)` and the 13 bytes of frame setup
/// and teardown SDCC does without.
///
/// Every path must treat the slots as a stack: a store with the slot empty, a
/// load of the slot on top, an empty stack at each return, one stack where
/// paths meet. A byte slot saves its pair, so the other half must not be live
/// after the `pop` (`PhysLiveness`). `a` is not saved this way: its pair is the
/// flags.
pub fn frameless_slots_are_a_stack(
    function: &mut MFunction,
    assignment: &Assignment,
) -> bool {
    let stack = is_a_frameless_stack(function, assignment);
    if stack {
        spills_to_pushes(function);
    }
    stack
}

/// Every spill of `function` as a `push` and every reload as a `pop`.
fn spills_to_pushes(function: &mut MFunction) {
    for inst in function.blocks.iter_mut().flat_map(|block| &mut block.insts) {
        match inst.kind {
            Kind::Op("SPILL8" | "SPILL16") => {
                inst.kind = Kind::Op("PUSHP");
                inst.operands.remove(0);
                inst.may_store = false;
            }
            Kind::Op("RELOAD8" | "RELOAD16") => {
                inst.kind = Kind::Op("POPP");
                inst.operands.remove(1);
                inst.may_load = false;
            }
            _ => {}
        }
    }
}

/// Whether every slot of `function` is a stack by the rules of
/// [`frameless_slots_are_a_stack`].
fn is_a_frameless_stack(
    function: &MFunction,
    assignment: &Assignment,
) -> bool {
    use llrm_spike_mf::livephys::PhysLiveness;
    if !function.locals.is_empty() || !function.fixed.is_empty() || moves_stack_pointer(function) {
        return false;
    }
    let spill = |inst: &Inst| slot_access(inst, assignment);
    let mut any = false;
    let mut lane_of: std::collections::BTreeMap<i32, u8> = std::collections::BTreeMap::new();
    for inst in function.blocks.iter().flat_map(|block| &block.insts) {
        if inst.operands.iter().any(|one| matches!(one, Operand::Frame(_))) {
            match spill(inst) {
                Some((_, slot, register)) if stack_pair(register).is_some() => {
                    // a byte saved from `e` and reloaded into `d` came back as
                    // it was in `d`
                    if *lane_of.entry(slot).or_insert(pair_lane(register)) != pair_lane(register) {
                        return false;
                    }
                    any = true;
                }
                _ => return false,
            }
        }
    }
    if !any {
        return false;
    }
    // a `push` or `pop` between the pushes of a call's stack arguments moves
    // them; such a spill stays a slot (x87_arguments -O2: "a pushed spill
    // inside the stack arguments of a call")
    let areas = call_areas(function);
    let succs = llrm_spike_mf::regalloc::successors(function);
    let mut entry: Vec<Option<Vec<i32>>> = vec![None; function.blocks.len()];
    entry[0] = Some(Vec::new());
    let mut work = vec![0usize];
    while let Some(b) = work.pop() {
        let mut stack = entry[b].clone().expect("a block on the list has a stack");
        for (at, inst) in function.blocks[b].insts.iter().enumerate() {
            if areas[b][at] && spill(inst).is_some() {
                return false;
            }
            match spill(inst) {
                Some((true, slot, _)) if !stack.contains(&slot) => stack.push(slot),
                Some((false, slot, _)) if stack.last() == Some(&slot) => {
                    stack.pop();
                }
                Some(_) => return false,
                None => {}
            }
        }
        if succs[b].is_empty() && !stack.is_empty() {
            return false;
        }
        for &next in &succs[b] {
            match &entry[next] {
                Some(seen) if *seen != stack => return false,
                Some(_) => {}
                None => {
                    entry[next] = Some(stack.clone());
                    work.push(next);
                }
            }
        }
    }
    // the other half of a pair a byte slot saves is dead once the pair is
    // restored
    let live = PhysLiveness::of::<Z80Registers>(function, assignment, &REGISTER_INFO);
    for (b, block) in function.blocks.iter().enumerate() {
        for (at, inst) in block.insts.iter().enumerate() {
            let Some((false, _, register)) = spill(inst) else { continue };
            let pair = stack_pair(register).expect("checked above");
            if register != pair {
                let after = live.live_before::<Z80Registers>(function, assignment, &REGISTER_INFO, b, at + 1);
                let (lo, hi) = expand::lanes(pair).expect("a pair has two halves");
                let mate = if register == lo { hi } else { lo };
                if after.is_live(&REGISTER_INFO, mate) {
                    return false;
                }
            }
        }
    }
    true
}

/// Whether any spill slot of `function` became a `push` and `pop`: see
/// [`stack_slots`].
pub fn slots_are_a_stack(
    function: &mut MFunction,
    assignment: &Assignment,
) -> bool {
    !stack_slots(function, assignment).is_empty()
}

/// Spill slots that are used as a stack become `push` and `pop`: `digits` kept
/// a counter across a call with `ld -1(ix), b` / `ld b, -1(ix)` and the 13
/// bytes of frame setup and teardown SDCC does without, and a slot through IX
/// costs 3 B each way a byte where a pair is 1 B each way.
///
/// A slot is one when every access is the same lane (a word, or the same half
/// of a pair: `pop` puts the low byte back in a low half) and every path
/// treats it as such: a store with the slot not
/// on the stack, a load of the slot on top, an empty stack at each return, one
/// stack where paths meet. A byte slot saves its pair, so the other half must
/// not be live after the `pop` (`PhysLiveness`). `a` is not saved this way: its
/// pair is the flags. No spill sits between the reservation of a call's stack
/// arguments and the call: the arguments must lie lowest. A slot that fails
/// stays in the frame; the others are pushed below it, past the locals.
///
/// Returns the slots made pushes and pops.
pub fn stack_slots(
    function: &mut MFunction,
    assignment: &Assignment,
) -> Vec<i32> {
    stack_slot_report(function, assignment, true).pushed
}

/// Why a spill slot stays in the frame instead of becoming a `push` and `pop`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StackRefusal {
    /// A register that is not a pair half (`a`): its pair holds the flags.
    NoPair,
    /// A spill between the reservation of a call's stack arguments and the
    /// call.
    CallArea,
    /// A byte stored from both halves of a pair (a pop puts it back in one), or
    /// a slot read as a word and as a byte. A byte loaded into the other half
    /// than it was stored from is a pop and a copy (huffman_decode -O1); a word
    /// may be loaded into any pair.
    DifferentLane,
    /// A store with the slot already on the stack.
    StoreOnStack,
    /// A load of the slot with another slot on top.
    LoadNotOnTop,
    /// A return with the slot still on the stack.
    StackAtReturn,
    /// Two paths meet with different stacks.
    PathsDisagree,
    /// A byte slot whose pair's other half is live after the `pop`.
    ByteMateLive,
    /// A slot an instruction reads in place (`and a, d(ix)`): a pop cannot.
    ReadInPlace,
    /// The slot is on the stack where the body reads or moves the stack
    /// pointer: a pop would not find the push.
    StackPointerMoves,
}

/// What [`stack_slots`] decided, slot by slot.
pub struct StackReport {
    /// The slots made pushes and pops.
    pub pushed: Vec<i32>,
    /// The slots kept in the frame and the first reason each was dropped.
    pub refused: Vec<(i32, StackRefusal)>,
    /// The stores and loads of every slot in play, before any was dropped.
    pub accesses: std::collections::BTreeMap<i32, (usize, usize)>,
}

/// [`stack_slots`] with the reason for every slot it refuses.
pub fn stack_slot_report(
    function: &mut MFunction,
    assignment: &Assignment,
    peek: bool,
) -> StackReport {
    stack_slot_report_by(function, assignment, peek, false)
}

/// [`stack_slot_report`] with the choice of the slot sent back to the frame:
/// `by_conflicts` false drops the slot a load found under others (the first
/// violation); true drops the slot in the most such conflicts.
pub fn stack_slot_report_by(
    function: &mut MFunction,
    assignment: &Assignment,
    peek: bool,
    by_conflicts: bool,
) -> StackReport {
    let plan = SlotUse::of(function, assignment).plan(peek, by_conflicts);
    plan.apply(function, assignment);
    plan.report
}

/// The slots of a function that can be a stack, and what making them one needs:
/// asking changes nothing, so a caller that only counts them copies no
/// function.
struct StackPlan {
    report: StackReport,
    /// The reloads, by block and instruction, that leave their slot on top.
    peeks: std::collections::BTreeSet<(usize, usize)>,
    /// The half of its pair each byte slot was stored from (`pair_lane`).
    lane_of: std::collections::BTreeMap<i32, u8>,
}

impl StackPlan {
    /// The slots of the plan as pushes and pops in `function`, the one it was
    /// made for.
    fn apply(
        &self,
        function: &mut MFunction,
        assignment: &Assignment,
    ) {
        let pushed = |slot: i32| self.report.pushed.binary_search(&slot).is_ok();
        for (b, block) in function.blocks.iter_mut().enumerate() {
            let mut rewritten = Vec::with_capacity(block.insts.len());
            for (at, mut inst) in std::mem::take(&mut block.insts).into_iter().enumerate() {
                let mut after = None;
                match slot_access(&inst, assignment) {
                    Some((true, slot, _)) if pushed(slot) => {
                        inst.kind = Kind::Op("PUSHP");
                        inst.operands.remove(0);
                        inst.may_store = false;
                    }
                    Some((false, slot, loaded)) if pushed(slot) => {
                        inst.kind = Kind::Op(if self.peeks.contains(&(b, at)) { "PEEKP" } else { "POPP" });
                        inst.operands.remove(1);
                        inst.may_load = false;
                        // the pop put the byte back in the half it was stored
                        // from
                        if let (Some(&stored), Some(pair)) = (self.lane_of.get(&slot), stack_pair(loaded)) {
                            if stored != pair_lane(loaded) {
                                let (lo, hi) = expand::lanes(pair).expect("a pair has two halves");
                                let from = if stored == 1 { lo } else { hi };
                                after = Some(Inst::copy(Reg::Phys(loaded), Reg::Phys(from)));
                            }
                        }
                    }
                    _ => {}
                }
                rewritten.push(inst);
                rewritten.extend(after);
            }
            block.insts = rewritten;
        }
    }
}

/// The access of a spill slot `inst` is: whether it stores, the slot, and the
/// register it saves or restores.
fn slot_access(
    inst: &Inst,
    assignment: &Assignment,
) -> Option<(bool, i32, RegId)> {
    let register = |reg: Reg| match reg {
        Reg::Virt(v) => assignment.0[v as usize],
        Reg::Phys(id) => id,
    };
    match (inst.kind, &inst.operands[..]) {
        (Kind::Op("SPILL8" | "SPILL16"), [Operand::Frame(slot), Operand::Use(reg)]) => {
            Some((true, *slot, register(*reg)))
        }
        (Kind::Op("RELOAD8" | "RELOAD16"), [Operand::Def(reg), Operand::Frame(slot)]) => {
            Some((false, *slot, register(*reg)))
        }
        _ => None,
    }
}

/// An access of a spill slot: instruction `at` of its block stores the register
/// to the slot, or loads it.
struct SlotSite {
    at: usize,
    store: bool,
    slot: i32,
    register: RegId,
}

/// What the spill slots of a function are used for, whichever of them become a
/// stack: every [`StackPlan`] of the function is made of it.
struct SlotUse {
    /// The accesses of each block, in order.
    sites: Vec<Vec<SlotSite>>,
    /// The instructions of each block that read or move the stack pointer, in
    /// order.
    stack_pointer: Vec<Vec<usize>>,
    succs: Vec<Vec<usize>>,
    /// The slots a stack may hold. Those of `crossing` need a copy: they are
    /// tried after the others, one by one, and kept only where they take no
    /// other slot from the stack.
    chosen: std::collections::BTreeSet<i32>,
    crossing: Vec<i32>,
    refused: Vec<(i32, StackRefusal)>,
    accesses: std::collections::BTreeMap<i32, (usize, usize)>,
    /// The half of its pair each byte slot was stored from (`pair_lane`).
    lane_of: std::collections::BTreeMap<i32, u8>,
    /// Per site: a load whose slot is read again after it.
    again: Vec<Vec<bool>>,
    /// Per block, in program order, the slots whose load restores a byte of a
    /// pair whose other half is live.
    mate_live: Vec<Vec<i32>>,
}

impl SlotUse {
    fn of(
        function: &MFunction,
        assignment: &Assignment,
    ) -> Self {
        // the slots in play, less those no stack can hold
        let mut chosen: std::collections::BTreeSet<i32> = std::collections::BTreeSet::new();
        let mut barred: std::collections::BTreeMap<i32, StackRefusal> = std::collections::BTreeMap::new();
        let mut accesses: std::collections::BTreeMap<i32, (usize, usize)> = std::collections::BTreeMap::new();
        let mut lane_of: std::collections::BTreeMap<i32, u8> = std::collections::BTreeMap::new();
        let mut load_lanes: std::collections::BTreeMap<i32, std::collections::BTreeSet<u8>> =
            std::collections::BTreeMap::new();
        let areas = std::cell::LazyCell::new(|| call_areas(function));
        let mut stack_pointer = Vec::with_capacity(function.blocks.len());
        let mut sites: Vec<Vec<SlotSite>> = Vec::with_capacity(function.blocks.len());
        for (b, block) in function.blocks.iter().enumerate() {
            let mut here = Vec::new();
            for (at, inst) in block.insts.iter().enumerate() {
                let access = slot_access(inst, assignment);
                if access.is_none() {
                    for operand in &inst.operands {
                        if let Operand::Frame(slot) = operand
                            && inst.may_load
                        {
                            chosen.insert(*slot);
                            barred.entry(*slot).or_insert(StackRefusal::ReadInPlace);
                        }
                    }
                }
                if let Some((store, slot, register)) = access {
                    here.push(SlotSite { at, store, slot, register });
                    chosen.insert(slot);
                    let counts = accesses.entry(slot).or_default();
                    if store {
                        counts.0 += 1;
                    } else {
                        counts.1 += 1;
                    }
                    // only the stores say which half the pop puts the byte back
                    // in: a load into the other half is a
                    // copy after the pop
                    let lane = pair_lane(register);
                    if store {
                        if *lane_of.entry(slot).or_insert(lane) != lane {
                            barred.entry(slot).or_insert(StackRefusal::DifferentLane);
                        }
                    } else {
                        load_lanes.entry(slot).or_default().insert(lane);
                    }
                    if stack_pair(register).is_none() {
                        barred.entry(slot).or_insert(StackRefusal::NoPair);
                    } else if areas[b][at] {
                        barred.entry(slot).or_insert(StackRefusal::CallArea);
                    }
                }
            }
            sites.push(here);
            stack_pointer.push(stack_pointer_uses(block));
        }
        // a byte comes back in the other half through a copy; a word and a byte
        // do not meet
        let mut crossing: std::collections::BTreeSet<i32> = std::collections::BTreeSet::new();
        for (slot, lanes) in &load_lanes {
            let Some(stored) = lane_of.get(slot) else { continue };
            if lanes.iter().any(|lane| lane != stored && (*lane == 0 || *stored == 0)) {
                barred.entry(*slot).or_insert(StackRefusal::DifferentLane);
            } else if lanes.iter().any(|lane| lane != stored) {
                crossing.insert(*slot);
            }
        }
        chosen.retain(|slot| !barred.contains_key(slot));
        // the slots that need a copy are tried after the others, one by one,
        // and kept only where they take no other slot from the stack
        let chosen_crossing: Vec<i32> = chosen.iter().copied().filter(|slot| crossing.contains(slot)).collect();
        chosen.retain(|slot| !crossing.contains(slot));
        let refused: Vec<(i32, StackRefusal)> = barred.into_iter().collect();
        let mut made = SlotUse {
            sites,
            stack_pointer,
            succs: Vec::new(),
            chosen,
            crossing: chosen_crossing,
            refused,
            accesses,
            lane_of,
            again: Vec::new(),
            mate_live: Vec::new(),
        };
        if !made.is_empty() {
            SLOT_ANALYSES.with(|one| one.set((one.get().0 + 1, one.get().1)));
            made.succs = llrm_spike_mf::regalloc::successors(function);
            // What a slot's loads need does not depend on which other slots are
            // chosen (the slots are independent in `read_again`, and the mate
            // of a pair is live or not whatever is chosen), so both are
            // computed once for every slot in play.
            let in_play: std::collections::BTreeSet<i32> = made.chosen.iter().chain(&made.crossing).copied().collect();
            made.again = made.read_again(&in_play);
            made.mate_live = made.with_live_mates(function, assignment, &in_play);
        }
        made
    }

    /// Whether no slot can be on a stack.
    fn is_empty(&self) -> bool {
        self.chosen.is_empty() && self.crossing.is_empty()
    }

    fn read_again(
        &self,
        in_play: &std::collections::BTreeSet<i32>,
    ) -> Vec<Vec<bool>> {
        use std::collections::BTreeSet;
        SLOT_ANALYSES.with(|one| one.set((one.get().0, one.get().1 + 1)));
        let live_out = |live_in: &[BTreeSet<i32>], b: usize| -> BTreeSet<i32> {
            self.succs[b].iter().flat_map(|&next| live_in[next].iter().copied()).collect()
        };
        let step = |site: &SlotSite, now: &mut BTreeSet<i32>| {
            if site.store {
                now.remove(&site.slot);
            } else if in_play.contains(&site.slot) {
                now.insert(site.slot);
            }
        };
        let mut live_in = vec![BTreeSet::<i32>::new(); self.sites.len()];
        let mut changed = true;
        while changed {
            changed = false;
            for (b, sites) in self.sites.iter().enumerate().rev() {
                let mut now = live_out(&live_in, b);
                sites.iter().rev().for_each(|site| step(site, &mut now));
                if now != live_in[b] {
                    live_in[b] = now;
                    changed = true;
                }
            }
        }
        let flags = |(b, sites): (usize, &Vec<SlotSite>)| {
            let mut now = live_out(&live_in, b);
            let mut flags: Vec<bool> = sites
                .iter()
                .rev()
                .map(|site| {
                    let again = !site.store && now.contains(&site.slot);
                    step(site, &mut now);
                    again
                })
                .collect();
            flags.reverse();
            flags
        };
        self.sites.iter().enumerate().map(flags).collect()
    }

    /// `mate_live`: only a byte load asks for it, so only a block with one is
    /// walked.
    fn with_live_mates(
        &self,
        function: &MFunction,
        assignment: &Assignment,
        in_play: &std::collections::BTreeSet<i32>,
    ) -> Vec<Vec<i32>> {
        use llrm_spike_mf::livephys::PhysLiveness;
        let mate = |site: &SlotSite| {
            let pair = stack_pair(site.register).filter(|_| !site.store && in_play.contains(&site.slot))?;
            let (lo, hi) = expand::lanes(pair).ok().filter(|_| site.register != pair)?;
            Some(if site.register == lo { hi } else { lo })
        };
        let live = std::cell::LazyCell::new(|| PhysLiveness::of::<Z80Registers>(function, assignment, &REGISTER_INFO));
        let of_block = |(b, sites): (usize, &Vec<SlotSite>)| {
            let insts = &function.blocks[b].insts;
            let mut slots = Vec::new();
            // the instructions from `below` on are stepped over
            let mut walk = None;
            for site in sites.iter().rev() {
                let Some(mate) = mate(site) else { continue };
                let (after, below) = walk.get_or_insert_with(|| {
                    let end = insts.len();
                    (live.live_before::<Z80Registers>(function, assignment, &REGISTER_INFO, b, end), end)
                });
                for inst in insts[site.at + 1..*below].iter().rev() {
                    after.step_backward::<Z80Registers>(&REGISTER_INFO, assignment, inst);
                }
                *below = site.at + 1;
                if after.is_live(&REGISTER_INFO, mate) {
                    slots.push(site.slot);
                }
            }
            slots.reverse();
            slots
        };
        self.sites.iter().enumerate().map(of_block).collect()
    }

    /// The first slot that keeps `chosen` from being a stack, or none; then
    /// `peeks` has the loads that leave their slot on top.
    // DEVIATE Z80-SLOT-CONFLICT: on a load with other slots on top the pin has
    // no counterpart (StackSlotColoring.cpp only shares frame slots, by weight,
    // first fit); here the slot in the most such conflicts goes back to the
    // frame, not the slot loaded. Owner z80, exit 2027-01-14.
    fn violation(
        &self,
        chosen: &std::collections::BTreeSet<i32>,
        peek: bool,
        by_conflicts: bool,
        peeks: &mut std::collections::BTreeSet<(usize, usize)>,
    ) -> Option<(i32, StackRefusal)> {
        peeks.clear();
        let mut conflicts: std::collections::BTreeMap<i32, usize> = std::collections::BTreeMap::new();
        let mut entry: Vec<Option<Vec<i32>>> = vec![None; self.sites.len()];
        entry[0] = Some(Vec::new());
        let mut work = vec![0usize];
        while let Some(b) = work.pop() {
            let mut stack = entry[b].clone().expect("a block on the list has a stack");
            let mut stack_pointer = self.stack_pointer[b].iter().peekable();
            let mut used_before =
                |end: usize| std::iter::from_fn(|| stack_pointer.next_if(|at| **at < end)).count() > 0;
            for (&SlotSite { at, store, slot, .. }, again) in self.sites[b].iter().zip(&self.again[b]) {
                if !chosen.contains(&slot) {
                    continue;
                }
                if used_before(at)
                    && let Some(&held) = stack.last()
                {
                    return Some((held, StackRefusal::StackPointerMoves));
                }
                if store {
                    if stack.contains(&slot) {
                        return Some((slot, StackRefusal::StoreOnStack));
                    }
                    stack.push(slot);
                    continue;
                }
                if stack.last() != Some(&slot) {
                    if !by_conflicts {
                        return Some((slot, StackRefusal::LoadNotOnTop));
                    }
                    // count the slots in the way, and go on as if the
                    // load had found its slot on top
                    *conflicts.entry(slot).or_default() += 1;
                    match stack.iter().rposition(|held| *held == slot) {
                        Some(below) => {
                            for blocker in stack.drain(below + 1..) {
                                *conflicts.entry(blocker).or_default() += 1;
                            }
                        }
                        None => continue,
                    }
                }
                // read again later: `pop` then `push` leaves it on top
                if peek && *again {
                    peeks.insert((b, at));
                } else {
                    stack.pop();
                }
            }
            if used_before(usize::MAX)
                && let Some(&held) = stack.last()
            {
                return Some((held, StackRefusal::StackPointerMoves));
            }
            if self.succs[b].is_empty() && !stack.is_empty() {
                return stack.last().map(|&slot| (slot, StackRefusal::StackAtReturn));
            }
            for &next in &self.succs[b] {
                match &entry[next] {
                    Some(seen) if *seen != stack => {
                        let at =
                            seen.iter().zip(&stack).position(|(a, b)| a != b).unwrap_or(seen.len().min(stack.len()));
                        return stack.get(at).or_else(|| seen.get(at)).map(|&slot| (slot, StackRefusal::PathsDisagree));
                    }
                    Some(_) => {}
                    None => {
                        entry[next] = Some(stack.clone());
                        work.push(next);
                    }
                }
            }
        }
        if let Some((&slot, _)) = conflicts.iter().max_by_key(|(slot, count)| (**count, std::cmp::Reverse(**slot))) {
            return Some((slot, StackRefusal::LoadNotOnTop));
        }
        // the other half of a pair a byte slot saves is dead once the pair is
        // restored; the first load in program order is the one reported
        self.mate_live
            .iter()
            .find_map(
                |slots| slots.iter().find(|slot| chosen.contains(slot)).map(|&slot| (slot, StackRefusal::ByteMateLive)),
            )
    }

    /// The slots that are a stack, and what making them one needs. `peek`: a
    /// load whose slot is read again leaves it on top; `by_conflicts`: see
    /// [`stack_slot_report_by`].
    fn plan(
        &self,
        peek: bool,
        by_conflicts: bool,
    ) -> StackPlan {
        let (mut chosen, mut refused) = (self.chosen.clone(), self.refused.clone());
        let mut peeks = std::collections::BTreeSet::new();
        if !self.is_empty() {
            while let Some((slot, why)) = self.violation(&chosen, peek, by_conflicts, &mut peeks) {
                chosen.remove(&slot);
                refused.push((slot, why));
            }
        }
        if !self.crossing.is_empty() {
            for &slot in &self.crossing {
                chosen.insert(slot);
                if let Some((_, why)) = self.violation(&chosen, peek, by_conflicts, &mut peeks) {
                    chosen.remove(&slot);
                    refused.push((slot, why));
                }
            }
            // the reads to peek are those of the stack as kept
            let settled = self.violation(&chosen, peek, by_conflicts, &mut peeks);
            debug_assert!(settled.is_none(), "{settled:?}");
        }
        refused.sort_by_key(|(slot, _)| *slot);
        let report = StackReport { pushed: chosen.into_iter().collect(), refused, accesses: self.accesses.clone() };
        StackPlan { report, peeks, lane_of: self.lane_of.clone() }
    }
}

/// Reloads that sit side by side and read different slots come back in the
/// reverse of the order the slots were stored, so each slot is on top when it
/// is loaded and every one can be a `pop` (`switch_peeled_table` -O1: `bc`
/// stored before `de` and reloaded first kept `bc` in the IX frame, 25 B with
/// its frame). The reloads write different registers and read no register, so
/// the order is free. The reorder is kept only where it makes more
/// slots pushes: a slot read again later can lose its `pop` and `push` peek to
/// a reorder (frameless -O1 +4 B, rep_count -O2 +2 T a trip). Beyond the pin,
/// which has only frame slots (DEVIATE Z80-SLOT-NEST, owner z80,
/// exit 2027-03-25: spill placement that knows the stack). All the runs move at
/// once and stay where that makes more slots pushes: one report each way, so
/// the cost is linear in the function. Whether they moved.
/// Renewed 2026-12-25 on row Z80-SLOT-NEST-OFF (z80-deviation-rows.md).
pub fn nest_reloads(
    function: &mut Cow<MFunction>,
    assignment: &Assignment,
) -> bool {
    let register = |reg: Reg| match reg {
        Reg::Virt(v) => assignment.0[v as usize],
        Reg::Phys(id) => id,
    };
    let reload = |inst: &Inst| match (inst.kind, &inst.operands[..]) {
        (Kind::Op("RELOAD8" | "RELOAD16"), [Operand::Def(reg), Operand::Frame(slot)]) => Some((register(*reg), *slot)),
        _ => None,
    };
    let pushed = |function: &MFunction| SlotUse::of(function, assignment).plan(true, false).report.pushed.len();
    let mut before = None;
    let mut stored_at = std::collections::BTreeMap::new();
    let mut now = 0usize;
    for b in 0..function.blocks.len() {
        let mut at = 0;
        while at < function.blocks[b].insts.len() {
            now += 1;
            let inst = &function.blocks[b].insts[at];
            if let (Kind::Op("SPILL8" | "SPILL16"), [Operand::Frame(slot), _]) = (inst.kind, &inst.operands[..]) {
                stored_at.insert(*slot, now);
            }
            if reload(inst).is_none() {
                at += 1;
                continue;
            }
            let insts = &function.blocks[b].insts;
            let end = (at..insts.len()).find(|&one| reload(&insts[one]).is_none()).unwrap_or(insts.len());
            let run: Vec<(RegId, i32)> = insts[at..end].iter().filter_map(reload).collect();
            let independent = run
                .iter()
                .enumerate()
                .all(
                    |(i, (reg, slot))| run[i + 1..]
                        .iter()
                        .all(|(other, other_slot)| !Z80Registers::overlaps(*reg, *other) && slot != other_slot),
                );
            if independent && end - at > 1 {
                let mut sorted = insts[at..end].to_vec();
                sorted.sort_by_key(|inst| {
                    std::cmp::Reverse(reload(inst).map_or(0, |(_, slot)| stored_at.get(&slot).copied().unwrap_or(0)))
                });
                if sorted != insts[at..end] {
                    before.get_or_insert_with(|| function.clone());
                    function.to_mut().blocks[b].insts.splice(at..end, sorted);
                }
            }
            now += end - at;
            at = end;
        }
    }
    // one report for the function, not one per run: a slot read from many
    // places comes back to the stack only where every one of them is nested
    let Some(before) = before else { return false };
    if pushed(function) > pushed(&before) {
        return true;
    }
    *function = before;
    false
}

/// A spill moves down past the reloads that follow it, while nothing between
/// writes its register or touches its slot and no call, branch or call-area
/// marker is crossed: `fib` spilled the first call's result right after the
/// call and reloaded the argument it had pushed under it after, so the two
/// slots did not nest and the result went to the frame (`ld iy, #2; add iy, sp;
/// ld 0(iy), e; ld 1(iy), d`, 10 B against a `push de`). Kept only where it
/// makes every slot a push (DEVIATE Z80-SLOT-NEST). Whether anything moved.
pub fn sink_spills(
    function: &mut Cow<MFunction>,
    assignment: &Assignment,
) -> bool {
    let register = |reg: Reg| match reg {
        Reg::Virt(v) => assignment.0[v as usize],
        Reg::Phys(id) => id,
    };
    let report = |function: &MFunction| SlotUse::of(function, assignment).plan(true, false).report;
    let mut before = None;
    for b in 0..function.blocks.len() {
        let mut at = 0;
        while at < function.blocks[b].insts.len() {
            let block = &function.blocks[b];
            let (Kind::Op("SPILL8" | "SPILL16"), [Operand::Frame(slot), Operand::Use(source)]) =
                (block.insts[at].kind, &block.insts[at].operands[..])
            else {
                at += 1;
                continue;
            };
            let (slot, source) = (*slot, register(*source));
            let mut last = None;
            for next in at + 1..block.insts.len() {
                let inst = &block.insts[next];
                let blocked = inst.call
                    || inst.barrier
                    || inst.terminator
                    || matches!(inst.kind, Kind::Op("ADJCALLSTACKDOWN" | "ADJCALLSTACKUP"))
                    || inst.operands.iter().any(|operand| match operand {
                        Operand::Def(r) => Z80Registers::overlaps(register(*r), source),
                        Operand::Frame(other) => *other == slot,
                        _ => false,
                    });
                if blocked {
                    // the spill's own slot read next: it would sit against its
                    // reload (`push bc; pop bc`, tile -O1 +55% T)
                    if inst.operands.iter().any(|operand| matches!(operand, Operand::Frame(other) if *other == slot)) {
                        last = None;
                    }
                    break;
                }
                if matches!(inst.kind, Kind::Op("RELOAD8" | "RELOAD16")) {
                    last = Some(next);
                }
            }
            match last {
                Some(last) => {
                    before.get_or_insert_with(|| function.clone());
                    function.to_mut().blocks[b].insts[at..=last].rotate_left(1);
                }
                None => at += 1,
            }
        }
    }
    // only where every slot is then a push and a pop: with a frame that stays,
    // the price's loop weights took the sunk variant for the cheaper one where
    // the hot slots had gone to the frame (tile -O1: +55% T for 2 B)
    let Some(before) = before else { return false };
    let now = report(function);
    if now.refused.is_empty() && now.pushed.len() > report(&before).pushed.len() {
        return true;
    }
    *function = before;
    false
}

/// Moves the entry block's spills of argument registers up to its start while
/// nothing before them writes the register or touches the slot, so the
/// prologue can `push` them: crc16 stored `n` and `p` with `ld -1(ix), a` /
/// `ld -3(ix), l` / `ld -2(ix), h` after a pair of `push af`, 9 B more than
/// `push af` / `push hl`.
pub fn spills_first(
    function: &mut MFunction,
    assignment: &Assignment,
) {
    let register = |reg: Reg| match reg {
        Reg::Virt(v) => assignment.0[v as usize],
        Reg::Phys(id) => id,
    };
    if llrm_spike_mf::regalloc::successors(function).iter().any(|next| next.contains(&0)) {
        return;
    }
    let insts = &mut function.blocks[0].insts;
    let mut first = 0;
    for at in 0..insts.len() {
        let (Kind::Op("SPILL8" | "SPILL16"), [Operand::Frame(slot), Operand::Use(source)]) =
            (insts[at].kind, &insts[at].operands[..])
        else {
            continue;
        };
        let (slot, source) = (*slot, register(*source));
        let blocked = insts[first..at]
            .iter()
            .any(
                |before| before.call
                    || before.barrier
                    || before.terminator
                    || before.operands.iter().any(|operand| match operand {
                        Operand::Def(r) => Z80Registers::overlaps(register(*r), source),
                        Operand::Frame(other) => *other == slot,
                        _ => false,
                    }),
            );
        if !blocked {
            let moved = insts.remove(at);
            insts.insert(first, moved);
            first += 1;
        }
    }
}

/// A constant word stored from an immediate in a loop (`LD16mi`, `LD16fi`) is
/// the constant and a store from a register again, so [`hoist_constants`] can
/// hold it across the loop: 6 T a trip cheaper, a byte or two more
/// (3 B once and 2 B a store against 4 B). The variant stays only where
/// `priced_in_loops` says it is cheaper. The selector chose the immediate form
/// without a loop depth to see, as the pin's x86 does (`imm_su` counts
/// users only); this is the frequency-aware half, beyond the pin (row
/// Z80-IMM-LOOP). Linear in the instructions. Whether anything was split.
fn split_loop_constant_stores(function: &mut MFunction) -> bool {
    let mut changed = false;
    let cfg = Cfg::new(function);
    let in_loop: Vec<bool> = (0..function.blocks.len()).map(|b| cfg.loops().iter().any(|(_, body)| body[b])).collect();
    for (b, _) in in_loop.iter().enumerate().filter(|(_, in_loop)| **in_loop) {
        let mut at = 0;
        while at < function.blocks[b].insts.len() {
            let inst = &mut function.blocks[b].insts[at];
            let (store, Some(Operand::Imm(value))) = (
                match inst.kind {
                    Kind::Op("LD16mi") => "LD16mr",
                    Kind::Op("LD16fi") => "LD16fr",
                    _ => {
                        at += 1;
                        continue;
                    }
                },
                inst.operands.first().cloned(),
            ) else {
                at += 1;
                continue;
            };
            let constant = function.classes.len() as u32;
            function.classes.push(crate::mfunc::Class::Gr16);
            inst.kind = Kind::Op(store);
            inst.operands[0] = Operand::Use(Reg::Virt(constant));
            let mut made = Inst::new(Kind::Op("LD16ri"), vec![Operand::Def(Reg::Virt(constant)), Operand::Imm(value)]);
            made.rematerializable = true;
            made.cheap_as_move = true;
            function.blocks[b].insts.insert(at, made);
            changed = true;
            at += 2;
        }
    }
    changed
}

/// A constant word made in a block and stored there from a pair, with no other
/// reader, is stored as immediates (4 B and 38 T against 9 B and 48 T in the
/// frame): the one case the choice needs no pricing. The selector took the pair
/// because the DAG's constant had a second user that became something else (an
/// `adc` of zero, a counter), so the pair serves one store. Nearest pin step
/// `InlineSpiller::reMaterializeFor`; DEVIATE Z80-IMM-USES (owner
/// z80, exit 2027-03-13). Whether anything changed. Linear in the
/// instructions.
/// Renewed 2026-12-25 on row Z80-IMM-USES-OFF (z80-deviation-rows.md).
pub fn merge_lone_constant_stores(function: &mut MFunction) -> bool {
    let mut users: llrm_support::hash::HashMap<u32, usize> = llrm_support::hash::HashMap::default();
    let mut defs: llrm_support::hash::HashMap<u32, usize> = llrm_support::hash::HashMap::default();
    for inst in function.blocks.iter().flat_map(|block| &block.insts) {
        for operand in &inst.operands {
            match operand {
                Operand::Use(Reg::Virt(v)) => *users.entry(*v).or_default() += 1,
                Operand::Def(Reg::Virt(v)) => *defs.entry(*v).or_default() += 1,
                _ => {}
            }
        }
    }
    let mut changed = false;
    for block in &mut function.blocks {
        let mut made: llrm_support::hash::HashMap<u32, i64> = llrm_support::hash::HashMap::default();
        let mut gone: Vec<u32> = Vec::new();
        for inst in &mut block.insts {
            if let (Kind::Op("LD16ri"), [Operand::Def(Reg::Virt(v)), Operand::Imm(value)]) =
                (inst.kind, &inst.operands[..])
            {
                if users.get(v) == Some(&1) && defs.get(v) == Some(&1) {
                    made.insert(*v, *value as i64);
                }
                continue;
            }
            let immediate = match inst.kind {
                Kind::Op("LD16mr") => "LD16mi",
                Kind::Op("LD16fr") => "LD16fi",
                _ => continue,
            };
            let Some(Operand::Use(Reg::Virt(v))) = inst.operands.first().cloned() else { continue };
            let Some(value) = made.remove(&v) else { continue };
            inst.kind = Kind::Op(immediate);
            inst.operands[0] = Operand::Imm(value as _);
            gone.push(v);
            changed = true;
        }
        block
            .insts
            .retain(
                |inst| !matches!(
                    (inst.kind, &inst.operands[..]),
                    (Kind::Op("LD16ri"), [Operand::Def(Reg::Virt(v)), Operand::Imm(_)]) if gone.contains(v)
                ),
            );
    }
    changed
}

/// A constant made in a loop is made once before it (`MachineLICM`'s hoisting
/// of a trivially rematerializable instruction): `find` made `ld hl, #buf` on
/// every trip. Where the registers run out the allocator makes the constant
/// again at its uses, as it does for any rematerializable value. Whether
/// anything moved.
fn hoist_constants(function: &mut MFunction) -> bool {
    let mut moved = false;
    let cfg = Cfg::new(function);
    let mut defs = llrm_support::hash::HashMap::<u32, usize>::default();
    for inst in function.blocks.iter().flat_map(|block| &block.insts) {
        for operand in &inst.operands {
            if let Operand::Def(Reg::Virt(v)) = operand {
                *defs.entry(*v).or_default() += 1;
            }
        }
    }
    let constant = |inst: &Inst| {
        inst.rematerializable
            && matches!(
                &inst.operands[..],
                [Operand::Def(Reg::Virt(v)), Operand::Imm(_) | Operand::Symbol(..)] if defs[v] == 1
            )
    };
    // the innermost loop first, so a constant moves out as many loops as it can
    for (header, body) in cfg.loops().iter().rev() {
        let outside: Vec<usize> = cfg.preds[*header].iter().copied().filter(|p| !body[*p]).collect();
        let [pre] = outside[..] else { continue };
        if cfg.succs[pre] != [*header] {
            continue;
        }
        let mut hoisted = Vec::new();
        for (_, block) in function.blocks.iter_mut().enumerate().filter(|(b, _)| body[*b]) {
            let (out, keep): (Vec<Inst>, Vec<Inst>) = std::mem::take(&mut block.insts).into_iter().partition(&constant);
            block.insts = keep;
            hoisted.extend(out);
        }
        let made: Vec<u32> = hoisted
            .iter()
            .filter_map(|inst| match inst.operands[0] {
                Operand::Def(Reg::Virt(v)) => Some(v),
                _ => None,
            })
            .collect();
        // a commutable instruction that adds the constant to a fixed register
        // takes the other operand there
        for (_, block) in function.blocks.iter_mut().enumerate().filter(|(b, _)| body[*b]) {
            for at in 0..block.insts.len() {
                let inst = &block.insts[at];
                let uses: Vec<usize> = (0..inst.operands.len())
                    .filter(|&n| matches!(inst.operands[n], Operand::Use(Reg::Virt(_))))
                    .collect();
                let (true, [other]) = (inst.commutable, &uses[..]) else { continue };
                let Operand::Use(Reg::Virt(c)) = inst.operands[*other] else { continue };
                let Some(copy) = (0..at).rev().find(|&n| {
                    matches!(
                        &block.insts[n].operands[..],
                        [Operand::Def(Reg::Phys(_)), Operand::Use(Reg::Virt(_))]
                    )
                }) else {
                    continue;
                };
                let Operand::Use(Reg::Virt(x)) = block.insts[copy].operands[1] else { continue };
                if block.insts[copy].kind == Kind::Copy
                    && made.contains(&x)
                    && !made.contains(&c)
                    && function.classes[x as usize] == function.classes[c as usize]
                {
                    block.insts[copy].operands[1] = Operand::Use(Reg::Virt(c));
                    block.insts[at].operands[*other] = Operand::Use(Reg::Virt(x));
                }
            }
        }
        let insts = &mut function.blocks[pre].insts;
        let at = insts.iter().position(|inst| inst.terminator).unwrap_or(insts.len());
        moved |= !hoisted.is_empty();
        insts.splice(at..at, hoisted);
    }
    moved
}

/// Drops the copies the allocation gave one register.
///
/// DEVIATE from `llrm_spike_mf::remove_identity_copies`, which compares the
/// registers' roots: `b` and `c` are both `bc`, and `ld b, c` was dropped as an
/// identity (a select returned the wrong byte). Reason: that helper was written
/// for targets whose views of a root are one register. Exit: the shared helper
/// compares lanes.
pub fn remove_identity_copies(
    function: &mut MFunction,
    assignment: &Assignment,
) {
    let register = |reg: Reg| match reg {
        Reg::Virt(v) => assignment.0[v as usize],
        Reg::Phys(id) => id,
    };
    for block in &mut function.blocks {
        block
            .insts
            .retain(
                |inst| match (inst.kind, &inst.operands[..]) {
                    (Kind::Copy, [Operand::Def(dst), Operand::Use(src)]) => register(*dst) != register(*src),
                    _ => true,
                },
            );
    }
}

/// The copies the allocation left, cleaned: the copies back first, since one
/// that reads a register stops the copy before it from moving down.
pub fn tidy_copies(
    function: &mut MFunction,
    assignment: &Assignment,
) {
    remove_copies_back(function, assignment);
    sink_copies_to_the_branch(function, assignment);
}

/// Moves a copy down to the block's branches when nothing after it reads or
/// writes either register, so the compare before it stays last among the
/// instructions a branch hoist must move over: sum_arr's `ld b, a` sat ahead
/// of `or a, a`, and the `ld a, #0` both successors begin with could not be
/// hoisted past a compare that reads `a`.
pub fn sink_copies_to_the_branch(
    function: &mut MFunction,
    assignment: &Assignment,
) {
    let register = |reg: Reg| match reg {
        Reg::Virt(v) => assignment.0[v as usize],
        Reg::Phys(id) => id,
    };
    sink_copies(function, |a, b| Z80Registers::overlaps(register(a), register(b)), |_, _| true);
}

/// The same before allocation, on the copies between virtual registers: a
/// value merged by a branch was copied in ahead of the compare that decides
/// the branch, so it lived beside the value it replaces and the two could not
/// share a register (minmax's `lo`: a register more, spilled).
pub fn sink_copies_before_allocation(function: &mut MFunction) {
    let mut defs = llrm_support::hash::HashMap::<u32, u32>::default();
    for inst in function.blocks.iter().flat_map(|block| &block.insts) {
        for operand in &inst.operands {
            if let Operand::Def(Reg::Virt(v)) = operand {
                *defs.entry(*v).or_default() += 1;
            }
        }
    }
    // only a copy into a value several blocks define: what a branch merges
    sink_copies(
        function,
        |a, b| a == b,
        |dst, src| {
            matches!(
                (dst, src),
                (Reg::Virt(d), Reg::Virt(_)) if defs.get(&d).is_some_and(|n| *n > 1)
            )
        },
    );
}

/// Moves each copy `movable` accepts down to the block's branches when nothing
/// after it reads or writes either register (`conflicts` says when two
/// registers are one).
fn sink_copies(
    function: &mut MFunction,
    conflicts: impl Fn(Reg, Reg) -> bool,
    movable: impl Fn(Reg, Reg) -> bool,
) {
    for block in &mut function.blocks {
        let end = block.insts.iter().rposition(|inst| !inst.terminator).map_or(0, |last| last + 1);
        let mut at = 0;
        while at + 1 < end {
            let inst = &block.insts[at];
            let (Kind::Copy, [Operand::Def(dst), Operand::Use(src)]) = (inst.kind, &inst.operands[..]) else {
                at += 1;
                continue;
            };
            let (dst, src) = (*dst, *src);
            let blocked = |later: &Inst| {
                later.call
                    || later.barrier
                    || later.may_store
                    || later.side_effects
                    || later.operands.iter().any(|operand| match operand {
                        Operand::Def(r) | Operand::Use(r) => {
                            conflicts(*r, dst) || (matches!(operand, Operand::Def(_)) && conflicts(*r, src))
                        }
                        _ => false,
                    })
            };
            // only past an instruction that is not a copy (two copies that
            // touch neither register each other's would trade places for ever),
            // and only all the way: a copy stopped short sits between a reload
            // and the compare it folds into
            if !movable(dst, src)
                || (at + 1..end).all(|later| block.insts[later].kind == Kind::Copy)
                || (at + 1..end).any(|later| blocked(&block.insts[later]))
            {
                at += 1;
                continue;
            }
            let moved = block.insts.remove(at);
            block.insts.insert(end - 1, moved);
        }
    }
}

/// Drops a copy of what the register already holds: a copy back into the
/// register another copy read from (`ld b, a` ... `ld a, b`), or the same copy
/// again, while neither register is written in between. A block only one
/// earlier block enters starts from the copies that block ended with.
///
/// DEVIATE from `llrm_spike_mf::remove_redundant_copies`, which compares
/// roots (`ld a, c` after `ld b, a` is no copy back), stays in one block and
/// misses the repeat. Reason: `b` and `c` are lanes of one root. Exit: the
/// shared helper compares lanes.
pub fn remove_copies_back(
    function: &mut MFunction,
    assignment: &Assignment,
) {
    copies_in_force(function, assignment, true);
}

/// The copies in force at the end of each block, as `(destination, source)`
/// registers; `drop` also removes the ones a copy repeats.
fn copies_in_force(
    function: &mut MFunction,
    assignment: &Assignment,
    drop: bool,
) -> Vec<Vec<(RegId, RegId)>> {
    let register = |reg: Reg| match reg {
        Reg::Virt(v) => assignment.0[v as usize],
        Reg::Phys(id) => id,
    };
    let successors = llrm_spike_mf::regalloc::successors(function);
    let mut entered = vec![0usize; function.blocks.len()];
    for to in successors.iter().flatten() {
        entered[*to] += 1;
    }
    // `(destination, source)` of the copies in force at the end of each block
    let mut ended: Vec<Vec<(RegId, RegId)>> = vec![Vec::new(); function.blocks.len()];
    for at in 0..function.blocks.len() {
        // the block's one entrance, if it came earlier in the layout
        let mut held = match successors.iter().position(|next| next.contains(&at)) {
            Some(from) if entered[at] == 1 && from < at => ended[from].clone(),
            _ => Vec::new(),
        };
        let mut keep = Vec::with_capacity(function.blocks[at].insts.len());
        for inst in std::mem::take(&mut function.blocks[at].insts) {
            let copy = match (inst.kind, &inst.operands[..]) {
                (Kind::Copy, [Operand::Def(dst), Operand::Use(src)]) => Some((register(*dst), register(*src))),
                _ => None,
            };
            let repeats = copy.is_some_and(|(dst, src)| held.contains(&(src, dst)) || held.contains(&(dst, src)));
            if drop && repeats {
                continue;
            }
            if inst.call {
                held.clear();
            }
            let written: Vec<RegId> = inst
                .operands
                .iter()
                .filter_map(|o| if let Operand::Def(r) = o { Some(register(*r)) } else { None })
                .collect();
            held.retain(|&(to, from)| {
                !written.iter().any(|&w| Z80Registers::overlaps(w, to) || Z80Registers::overlaps(w, from))
            });
            held.extend(copy);
            keep.push(inst);
        }
        function.blocks[at].insts = keep;
        ended[at] = held;
    }
    ended
}

/// Moves the copy a loop head starts with into the back edge, when every other
/// entrance has made it already: `ld a, b` at a loop head, where the entry
/// has just made it, runs every trip and once more at the exit; on the back
/// edge alone it runs once a trip. Elsewhere (a diamond's join) the move made
/// popcount and bsearch8 larger: the copy in a block of its own kept a jump.
/// The flow into the join is the sum of its entrances, so the count of copies
/// run never grows, and the code does not grow either: the copy moves, it is
/// not copied.
///
/// The pin has no such step: its allocator joins the copy out of existence
/// (`canJoinPhys`) or leaves it where selection put it. Here the join of an
/// argument's entry copy into its register is refused (`joins_pinned_copies`),
/// so the copy stays where selection put it.
pub fn place_copies_where_needed(
    function: &mut MFunction,
    assignment: &Assignment,
) {
    let register = |reg: Reg| match reg {
        Reg::Virt(v) => assignment.0[v as usize],
        Reg::Phys(id) => id,
    };
    let successors = llrm_spike_mf::regalloc::successors(function);
    let mut changed = true;
    while changed {
        changed = false;
        let ended = copies_in_force(function, assignment, false);
        for head in 1..function.blocks.len() {
            let entrances: Vec<usize> =
                (0..function.blocks.len()).filter(|&from| successors[from].contains(&head)).collect();
            // the head's first copy, behind nothing that touches either
            // register (digits' call-stack marker came first)
            let Some((at, dst, src)) = function.blocks[head].insts.iter().enumerate().find_map(|(at, inst)| {
                let (Kind::Copy, [Operand::Def(dst), Operand::Use(src)]) = (inst.kind, &inst.operands[..]) else {
                    return None;
                };
                let (dst, src) = (register(*dst), register(*src));
                let clear = function.blocks[head].insts[..at].iter().all(|before| {
                    !(before.call
                        || before.barrier
                        || before.side_effects
                        || before.may_store
                        || before.may_load
                        || before.operands.iter().any(|operand| match operand {
                            Operand::Def(r) | Operand::Use(r) => {
                                Z80Registers::overlaps(register(*r), dst) || Z80Registers::overlaps(register(*r), src)
                            }
                            _ => false,
                        }))
                });
                clear.then_some((at, dst, src))
            }) else {
                continue;
            };
            if entrances.len() < 2 || dst == src {
                continue;
            }
            let made = |from: usize| ended[from].contains(&(dst, src)) || ended[from].contains(&(src, dst));
            let lacking: Vec<usize> = entrances.iter().copied().filter(|&from| !made(from)).collect();
            // one entrance lacks it, by a block that only leads here
            let [from] = lacking[..] else { continue };
            if successors[from] != [head] {
                continue;
            }
            let block = &function.blocks[from];
            let end = block.insts.iter().rposition(|inst| !inst.terminator).map_or(0, |last| last + 1);
            let touched = block
                .insts[end..]
                .iter()
                .any(
                    |inst| inst.operands.iter().any(|operand| match operand {
                        Operand::Def(r) | Operand::Use(r) => {
                            Z80Registers::overlaps(register(*r), dst) || Z80Registers::overlaps(register(*r), src)
                        }
                        _ => false,
                    }),
                );
            // a block of nothing but its jump is an edge a branch folds away;
            // the copy would keep it, and the jump with it
            if touched || end == 0 {
                continue;
            }
            let copy = function.blocks[head].insts.remove(at);
            function.blocks[from].insts.insert(end, copy);
            changed = true;
            break;
        }
    }
}

/// A word compared, or a register stored to the frame, right after a copy of
/// it reads the copy's source: digits' entry made `ld e, l` / `ld d, h` for the
/// compare of the dividend, and the loop head wanted it back in `hl`; crc16
/// copied `a` to `b` to store it (`ld b, a` / `ld -1(ix), b`). Only a `CP16i`
/// or a spill, which take any register of their size, is rewritten, when the
/// copy's destination is dead after the last of them and the source is not
/// written before it. The copy is then dropped.
pub fn read_copies_at_their_source(
    function: &mut MFunction,
    assignment: &Assignment,
) {
    use llrm_spike_mf::livephys::PhysLiveness;
    let register = |reg: Reg| match reg {
        Reg::Virt(v) => assignment.0[v as usize],
        Reg::Phys(id) => id,
    };
    let pair = |r: RegId| [reg::BC, reg::DE, reg::HL].contains(&r);
    let byte = |r: RegId| [reg::A, reg::B, reg::C, reg::D, reg::E, reg::H, reg::L].contains(&r);
    // solved at the first candidate that gets as far as asking: most functions
    // have none. A copy dropped changes what is live inside its block only: its
    // source is read there as before, and its destination is dead past the
    // last compare
    let live = std::cell::OnceCell::new();
    'again: loop {
        for b in 0..function.blocks.len() {
            for at in 0..function.blocks[b].insts.len() {
                let inst = &function.blocks[b].insts[at];
                let (Kind::Copy, [Operand::Def(dst), Operand::Use(src)]) = (inst.kind, &inst.operands[..]) else {
                    continue;
                };
                let (dst, src) = (register(*dst), register(*src));
                if dst == src || !(pair(dst) && pair(src) || byte(dst) && byte(src)) {
                    continue;
                }
                let mut compares = Vec::new();
                for (later, inst) in function.blocks[b].insts.iter().enumerate().skip(at + 1) {
                    let reads = inst
                        .operands
                        .iter()
                        .any(
                            |o| matches!(
                                o,
                                Operand::Use(r) if Z80Registers::overlaps(register(*r), dst)
                            ),
                        );
                    if reads {
                        // a compare of a pair, or a store of a register to the
                        // frame, takes any register of its size
                        let any = match inst.kind {
                            Kind::Op("CP16i" | "SPILL16") => pair(dst),
                            Kind::Op("SPILL8") => byte(dst),
                            _ => false,
                        };
                        let exact = any
                            && inst.operands.iter().all(|o| match o {
                                Operand::Use(r) if Z80Registers::overlaps(register(*r), dst) => register(*r) == dst,
                                _ => true,
                            });
                        if !exact {
                            compares.clear();
                            break;
                        }
                        compares.push(later);
                    }
                    let writes = |to: RegId| {
                        inst.operands
                            .iter()
                            .any(|o| matches!(o, Operand::Def(r) if Z80Registers::overlaps(register(*r), to)))
                    };
                    if inst.call || inst.barrier || writes(src) || writes(dst) {
                        break;
                    }
                }
                let Some(&last) = compares.last() else { continue };
                // the source stays as it is to the last compare (a write in the
                // compare's own instruction comes after its read)
                let after = live
                    .get_or_init(|| PhysLiveness::of::<Z80Registers>(function, assignment, &REGISTER_INFO))
                    .live_before::<Z80Registers>(function, assignment, &REGISTER_INFO, b, last + 1);
                if after.is_live(&REGISTER_INFO, dst) {
                    continue;
                }
                let touched = function
                    .blocks[b]
                    .insts[at + 1..=last]
                    .iter()
                    .any(
                        |inst| inst.call
                            || inst
                                .operands
                                .iter()
                                .any(|o| matches!(
                                    o,
                                    Operand::Def(r) if Z80Registers::overlaps(register(*r), src) || Z80Registers::overlaps(register(*r), dst)
                                ) ),
                    );
                if touched {
                    continue;
                }
                for &later in &compares {
                    for operand in &mut function.blocks[b].insts[later].operands {
                        if matches!(operand, Operand::Use(r) if register(*r) == dst) {
                            *operand = Operand::Use(Reg::Phys(src));
                        }
                    }
                }
                function.blocks[b].insts.remove(at);
                continue 'again;
            }
        }
        break;
    }
}

/// A pair reloaded and shifted by a whole byte (`w >> 8`, `w << 8`) needs one
/// byte of the slot: the lane the shift overwrites is not loaded
/// (`ld e, -8(ix)` / `ld d, -7(ix)` / `ld e, d` / `ld d, #0` is `ld e,
/// -7(ix)` / `ld d, #0`). The pin folds a reload into its use where the
/// target has the form (`InlineSpiller::foldMemoryOperand`); this is that
/// form for the shift by 8 or more (the shift left over runs on the byte).
pub fn narrow_reload_for_byte_shift(
    function: &mut MFunction,
    assignment: &Assignment,
) {
    let register = |reg: Reg| match reg {
        Reg::Virt(v) => assignment.0[v as usize],
        Reg::Phys(id) => id,
    };
    for block in &mut function.blocks {
        let mut at = 0;
        while at + 1 < block.insts.len() {
            let (first, second) = (&block.insts[at], &block.insts[at + 1]);
            let (
                Kind::Op("RELOAD16"),
                [Operand::Def(loaded), Operand::Frame(slot)],
                Kind::Op(shift @ ("SHL16" | "SRL16")),
                [Operand::Def(written), Operand::Use(read), Operand::Imm(count @ 8..=15)],
            ) = (first.kind, &first.operands[..], second.kind, &second.operands[..])
            else {
                at += 1;
                continue;
            };
            let rest = count - 8;
            let pair = register(*loaded);
            let Ok((lo, hi)) = expand::lanes(pair) else {
                at += 1;
                continue;
            };
            if register(*written) != pair || register(*read) != pair {
                at += 1;
                continue;
            }
            // `kept` takes the byte that moves across, read from its half of
            // the slot; `cleared` is zeroed
            let (kept, from, cleared) = if shift == "SRL16" { (lo, 1, hi) } else { (hi, 0, lo) };
            let load = Inst {
                may_load: true,
                ..Inst::new(
                    Kind::Op("RELOAD8L"),
                    vec![Operand::Def(Reg::Phys(kept)), Operand::Frame(*slot), Operand::Imm(from)],
                )
            };
            let clear = Inst::new(Kind::Op("LD8ri"), vec![Operand::Def(Reg::Phys(cleared)), Operand::Imm(0)]);
            let (a, b) = if shift == "SRL16" { (load, clear) } else { (clear, load) };
            let left_over = (rest > 0).then(|| {
                let mut one = second.clone();
                one.kind = Kind::Op(if shift == "SRL16" { "SRL8" } else { "SHL8" });
                one.operands = vec![Operand::Def(Reg::Phys(kept)), Operand::Use(Reg::Phys(kept)), Operand::Imm(rest)];
                one
            });
            block.insts[at] = a;
            block.insts[at + 1] = b;
            at += 2;
            if let Some(one) = left_over {
                block.insts.insert(at, one);
                at += 1;
            }
        }
    }
}

/// Reads the byte a `LO`/`HI` extracts straight from its half of the pair when
/// the pair keeps its value to the last use, instead of copying it to a byte
/// register first (`ld d, c` / `cp a, d` becomes `cp a, c`).
///
/// Only a byte defined once and used later in its own block, with no write to
/// that half and no call in between, is rewritten.
pub fn use_lanes_in_place(
    function: &mut MFunction,
    assignment: &Assignment,
) {
    // a byte read in place frees the half it was copied into, so another byte
    // kept from that half may now be read in place too
    while use_lanes_once(function, assignment) {}
}

fn use_lanes_once(
    function: &mut MFunction,
    assignment: &Assignment,
) -> bool {
    let mut removed = false;
    let register = |reg: Reg| match reg {
        Reg::Virt(v) => assignment.0[v as usize],
        Reg::Phys(id) => id,
    };
    let mut defs = vec![0usize; function.classes.len()];
    let mut uses = vec![Vec::new(); function.classes.len()];
    for (b, block) in function.blocks.iter().enumerate() {
        for inst in &block.insts {
            for operand in &inst.operands {
                match operand {
                    Operand::Def(Reg::Virt(v)) => defs[*v as usize] += 1,
                    Operand::Use(Reg::Virt(v)) => uses[*v as usize].push(b),
                    _ => {}
                }
            }
        }
    }
    for b in 0..function.blocks.len() {
        let mut at = 0;
        while at < function.blocks[b].insts.len() {
            let inst = &function.blocks[b].insts[at];
            let (Kind::Op(op @ ("LO" | "HI")), [Operand::Def(Reg::Virt(byte)), Operand::Use(source)]) =
                (inst.kind, &inst.operands[..])
            else {
                at += 1;
                continue;
            };
            let Ok((lo, hi)) = expand::lanes(register(*source)) else {
                at += 1;
                continue;
            };
            let (byte, half) = (*byte, if op == "LO" { lo } else { hi });
            // a byte nothing virtual reads is read through its register by an
            // instruction that names it (a copy into `a` that allocation made
            // the identity is gone): it is still made
            if defs[byte as usize] != 1
                || uses[byte as usize].is_empty()
                || uses[byte as usize].iter().any(|one| *one != b)
            {
                at += 1;
                continue;
            }
            let insts = &function.blocks[b].insts;
            let mut last = at;
            for (k, later) in insts.iter().enumerate().skip(at + 1) {
                if later.operands.iter().any(|o| matches!(o, Operand::Use(Reg::Virt(v)) if *v == byte)) {
                    last = k;
                }
            }
            // a PACK that reads the byte writes the pair after reading both
            // halves (`pack`), so its own write to the half does
            // not clobber it: the low half of a pair kept while the
            // high half is replaced stays where it is
            let checked = if insts[last].kind == Kind::Op("PACK") { last } else { last + 1 };
            let clobbered = insts[at + 1..checked]
                .iter()
                .any(
                    |later| later.call
                        || later.operands.iter().any(|o| {
                            matches!(
                                o,
                                Operand::Def(r) if <Z80Registers as llrm_spike_mf::Target>::overlaps(register(*r), half)
                            )
                        }),
                );
            if clobbered {
                at += 1;
                continue;
            }
            // the byte's own register may be read by an instruction that names
            // it: a call's argument whose copy allocation made the identity,
            // or another value allocated to the same register (`x >> 31` of a
            // spilled long: the byte and the sign share `a`, the copy between
            // them is gone, and removing the load left `add a, a` on stale `a`)
            let own = register(Reg::Virt(byte));
            let overlaps = <Z80Registers as llrm_spike_mf::Target>::overlaps;
            let mut named = false;
            for later in &insts[at + 1..] {
                named |= later
                    .operands
                    .iter()
                    .any(
                        |o| matches!(
                            o,
                            Operand::Use(r) if *r != Reg::Virt(byte) && overlaps(register(*r), own)
                        ),
                    );
                if named || later.operands.iter().any(|o| matches!(o, Operand::Def(r) if overlaps(register(*r), own))) {
                    break;
                }
            }
            if named {
                at += 1;
                continue;
            }
            for later in &mut function.blocks[b].insts[at + 1..=last] {
                for operand in &mut later.operands {
                    if matches!(operand, Operand::Use(Reg::Virt(v)) if *v == byte) {
                        *operand = Operand::Use(Reg::Phys(half));
                    }
                }
            }
            function.blocks[b].insts.remove(at);
            removed = true;
        }
    }
    removed
}

/// `function`, one instruction per line, on stderr (`LLRM_Z80_DUMP=name`).
fn dump(function: &MFunction) {
    for block in &function.blocks {
        eprintln!("bb{}:", block.id);
        for phi in &block.phis {
            eprintln!("  phi {:?} {:?}", phi.result, phi.incoming);
        }
        for inst in &block.insts {
            eprintln!(
                "  {:?} {:?}{}{}",
                inst.kind,
                inst.operands,
                if inst.sets_flags() { " SF" } else { "" },
                if inst.reads_flags() { " RF" } else { "" }
            );
        }
    }
}

/// The function `name` of `ir` as assembly lines, its jumps not relaxed yet.
pub fn lines(
    ir: &str,
    name: &str,
    number: usize,
    request: &Request,
) -> Result<Vec<Line>, String> {
    let (selected, alternatives) = cached_both(ir, request)?;
    lines_in(&selected, &alternatives, name, number, request)
}

/// The block frequencies of function `name`, relative to its entry.
fn frequencies_of(
    selected: &Selections,
    name: &str,
) -> Vec<(u32, f64)> {
    selected
        .iter()
        .find(|(one, ..)| one == name)
        .and_then(|(_, source, _)| source.as_ref().ok())
        .map(|selection| selection.frequencies.clone())
        .unwrap_or_default()
}

/// The lines of function `name` as [`lines`] gives them, each with the weight
/// its price counts its clocks by: the frequency of its block.
pub fn weighted_lines(
    ir: &str,
    name: &str,
    request: &Request,
) -> Result<Vec<(Line, f64)>, String> {
    let (selected, alternatives) = cached_both(ir, request)?;
    let lines = lines_in(&selected, &alternatives, name, 0, request)?;
    let frequencies = frequencies_of(&selected, name).into_iter().collect();
    Ok(expand::weighted(&lines, &frequencies))
}

/// The lines of function `name`. A function that calls `__mulsi3` for its long
/// multiplies is also built with them left as shifts and adds, and the form
/// the module's plan names stays ([`decomposes`]).
fn lines_in(
    selected: &Selections,
    alternatives: &Selections,
    name: &str,
    number: usize,
    request: &Request,
) -> Result<Vec<Line>, String> {
    if alternatives.iter().any(|(one, ..)| one == name) && decomposes(selected, alternatives, name, request) {
        return lines_of(alternatives, name, number, request);
    }
    lines_of(selected, name, number, request)
}

thread_local! {
    /// The functions of the module whose alternatives are `__mulsi3`'s
    /// that keep the shifts and adds.
    static DECOMPOSED: std::cell::RefCell<Option<(Held, std::rc::Rc<llrm_support::hash::HashSet<String>>)>> =
        const { std::cell::RefCell::new(None) };
}

/// Whether `name` keeps its long multiplies as shifts and adds. Whether the
/// call beats the copies depends on what the function keeps live across it,
/// which the selection cannot see (div_constants_long -Os: 28 calls, +177 B
/// over the copies; mul_constants the other way, -227 B), so each function is
/// built both ways and priced. The module is what is priced: its functions'
/// bytes and the runtime routines they reach, each linked once (`__mulsi3`
/// 57 B for the calls, the shift routines the copies call), so the functions
/// the call makes smaller keep it only where together they save what the
/// routines cost (switch_table_holes -Os: 40 B saved, 57 B routine).
/// DEVIATE z80-callinline-price z80 2027-03-25 (replaces
/// z80-mul-function-price; see `prefers`): the pin's `decomposeMulByConstant`
/// has no such choice. Every runtime routine a variant reaches is already
/// priced (`runtime_size`), so no libcall is left out of the total.
fn decomposes(
    selected: &Selections,
    alternatives: &Selections,
    name: &str,
    request: &Request,
) -> bool {
    let key = Held(alternatives.clone());
    let held =
        DECOMPOSED.with(|held| held.borrow().as_ref().filter(|(was, _)| *was == key).map(|(_, set)| set.clone()));
    let set = held.unwrap_or_else(|| {
        let set = std::rc::Rc::new(decomposed_functions(selected, alternatives, request));
        DECOMPOSED.with(|held| *held.borrow_mut() = Some((key, set.clone())));
        set
    });
    set.contains(name)
}

/// The priced forms of the module's functions: those with one form, and
/// those that call `__mulsi3` with the form built with shifts and adds too
/// (bytes, runtime routines reached).
struct Priced {
    name: String,
    bytes: u32,
    /// For one entry of the function.
    clocks: u64,
    reached: llrm_support::hash::HashSet<String>,
    calls: Vec<(String, f64)>,
}
type Variants = (Vec<Priced>, Vec<(String, Priced, Option<Priced>)>);

fn variants(
    selected: &Selections,
    alternatives: &Selections,
    request: &Request,
) -> Variants {
    // the printed form of every function, and for those with an alternative
    // the form with the shifts
    let priced = |name: &str, lines: Vec<Line>| {
        let ((bytes, clocks), calls) = expand::price_emitted_calls(&lines);
        Priced { name: name.to_owned(), bytes, clocks, reached: crate::runtime_size::referenced(&lines), calls }
    };
    let mut fixed: Vec<Priced> = Vec::new();
    let mut either: Vec<(String, Priced, Option<Priced>)> = Vec::new();
    for (one, ..) in selected.iter() {
        let call = lines_of(selected, one, 0, request).ok().map(|lines| priced(one, lines));
        let Some(call) = call else { continue };
        if !alternatives.iter().any(|(other, ..)| other == one) {
            fixed.push(call);
            continue;
        }
        let differs = {
            let (a, b) = (machine_function_with(selected, one, true), machine_function_with(alternatives, one, true));
            !matches!((a, b), (Ok(a), Ok(b)) if format!("{a:?}") == format!("{b:?}"))
        };
        let decomposed =
            if differs { lines_of(alternatives, one, 0, request).ok().map(|lines| priced(one, lines)) } else { None };
        either.push((one.clone(), call, decomposed));
    }
    (fixed, either)
}

/// The module's bytes with the functions of `decomposes` built with shifts
/// and adds, theirs and the runtime routines reached, each linked once; and its
/// clocks, each function as often as it is called ([`run_clocks`]).
fn module_price(
    (fixed, either): &Variants,
    decomposes: &llrm_support::hash::HashSet<usize>,
) -> (u32, u64) {
    use llrm_support::hash::HashSet;
    let chosen = either
        .iter()
        .enumerate()
        .map(
            |(at, (_, call, decomposed))| match decomposed {
                Some(decomposed) if decomposes.contains(&at) => decomposed,
                _ => call,
            },
        );
    let forms: Vec<&Priced> = fixed.iter().chain(chosen).collect();
    let reached: HashSet<String> = forms.iter().flat_map(|one| one.reached.iter().cloned()).collect();
    let bytes: u32 = forms.iter().map(|one| one.bytes).sum();
    let clocks =
        run_clocks(&forms.iter().map(|one| (one.name.as_str(), one.clocks, &one.calls[..])).collect::<Vec<_>>());
    (bytes + crate::runtime_size::reached(&reached), clocks)
}

/// The module's bytes with every function calling `__mulsi3` and with every
/// one that has the other form built with shifts and adds.
pub fn module_prices(
    ir: &str,
    request: &Request,
) -> Result<(u32, u32), String> {
    let (selected, alternatives) = cached_both(ir, request)?;
    let variants = variants(&selected, &alternatives, request);
    let every = (0..variants.1.len()).filter(|at| variants.1[*at].2.is_some()).collect();
    Ok((module_price(&variants, &llrm_support::hash::HashSet::default()).0, module_price(&variants, &every).0))
}

/// The price of function `at` alone in the form `decomposes` gives it: its
/// bytes and clocks, and the bytes of the runtime routines it reaches that no
/// other function of the module reaches. The clocks of a function are
/// weighted by the loops inside it only, so against the whole module's clocks
/// (dominated by a hot loop elsewhere) a call that costs a hundredfold in a
/// function the loop calls would not register.
fn own_price(
    (fixed, either): &Variants,
    decomposes: &llrm_support::hash::HashSet<usize>,
    at: usize,
) -> (u32, u64) {
    use llrm_support::hash::HashSet;
    let others: HashSet<String> = fixed
        .iter()
        .flat_map(|one| one.reached.iter())
        .chain(either.iter().enumerate().filter(|(one, _)| *one != at).flat_map(|(one, (_, call, decomposed))| {
            match decomposed {
                Some(decomposed) if decomposes.contains(&one) => decomposed.reached.iter(),
                _ => call.reached.iter(),
            }
        }))
        .cloned()
        .collect();
    let (_, call, decomposed) = &either[at];
    let one = match decomposed {
        Some(decomposed) if decomposes.contains(&at) => decomposed,
        _ => call,
    };
    let mut with = others.clone();
    with.extend(one.reached.iter().cloned());
    (one.bytes + crate::runtime_size::reached(&with) - crate::runtime_size::reached(&others), one.clocks)
}

/// The functions of the module that call `__mulsi3`, built with the shifts
/// and adds where the module is smaller for it (bytes first at the size
/// levels).
fn decomposed_functions(
    selected: &Selections,
    alternatives: &Selections,
    request: &Request,
) -> llrm_support::hash::HashSet<String> {
    use llrm_support::hash::HashSet;
    let variants = variants(selected, alternatives, request);
    let either = &variants.1;
    let level = request.level;
    let total = |decomposes: &HashSet<usize>| module_price(&variants, decomposes);
    // descend from all alternatives and from none (two functions may together
    // pay for a routine neither pays for alone); a flip needs a strictly better
    // module price at the level, and the second start wins only if strictly
    // better than the first
    let every: HashSet<usize> = (0..either.len()).filter(|at| either[*at].2.is_some()).collect();
    // a function tuned for size (`optsize`/`minsize`) is priced bytes first at
    // any level, as the pin's `ForCodeSize` reads it; the others by the
    // level
    let size_first: Vec<bool> = either
        .iter()
        .map(|(name, ..)| {
            matches!(level, Level::Os | Level::Oz)
                || selected.iter().any(|(one, selection, _)| one == name && selection.as_ref().is_ok_and(|s| s.sized))
        })
        .collect();
    // a function whose alternative is the call for its module's one long
    // multiply: priced by the module at the speed levels, since the routine is
    // its alone (loop_versioning: 323 B / 1.04M T against 447 B / 1.75M T)
    let lone: Vec<bool> = either
        .iter()
        .zip(&size_first)
        .map(|((name, ..), size_first)| {
            !size_first
                && alternatives.iter().any(|(one, source, scheduled)| {
                    one == name
                        && [source, scheduled].into_iter().any(|form| form.as_ref().is_ok_and(|s| s.lone_alternative))
                })
        })
        .collect();
    let with_alternative = || (0..either.len()).filter(|at| either[*at].2.is_some());
    let all_sized = with_alternative().all(|at| size_first[at]);
    let descend = |start: HashSet<usize>| {
        let mut chosen = start;
        let mut best = total(&chosen);
        for _ in 0..3 {
            let mut moved = false;
            for at in 0..either.len() {
                if either[at].2.is_none() {
                    continue;
                }
                let mut other = chosen.clone();
                if !other.remove(&at) {
                    other.insert(at);
                }
                let price = total(&other);
                let better = if lone[at] {
                    prefers(level, price, best)
                } else if size_first[at] {
                    prefers(Level::Os, price, best)
                } else if level != Level::O0 {
                    prefers(level, own_price(&variants, &other, at), own_price(&variants, &chosen, at))
                } else {
                    prefers(level, price, best)
                };
                if better {
                    (chosen, best, moved) = (other, price, true);
                }
            }
            if !moved {
                break;
            }
        }
        (best, chosen)
    };
    // a tie keeps the faster form: the alternative at the size levels is the
    // inline form, at the others the all-calls form
    let module_level = if all_sized { Level::Os } else { level };
    let (first, second) = if all_sized {
        (descend(every), descend(HashSet::default()))
    } else {
        (descend(HashSet::default()), descend(every))
    };
    let chosen = if prefers(module_level, second.0, first.0) { second.1 } else { first.1 };
    either
        .iter()
        .enumerate()
        .filter(|(at, (_, _, decomposed))| decomposed.is_some() && chosen.contains(at))
        .map(|(_, (one, ..))| one.clone())
        .collect()
}

/// Whether the module price `new` (bytes, clocks) is strictly better than
/// `old`: bytes first at every level (call_keeps: `churn` 920 B / 8709 T with
/// the routines against 1136 B / 6922 T inline crossed the bytes bar).
/// DEVIATE z80-callinline-price z80 2027-03-25: the pin keys a call against
/// inline on `optsize` alone (`ForCodeSize`) and prices neither the routine's
/// clocks nor the bytes against each other. It prices the multiply calls and
/// the long shift calls (`size_shift_call`) by the same model
/// (`runtime_size::routine_clocks`).
fn prefers(
    level: Level,
    new: (u32, u64),
    old: (u32, u64),
) -> bool {
    cheaper(level, new, old)
}

/// The function `name` allocated, in the cheapest of its forms
/// ([`cheaper_form`]): with the carry ops or without them where it has both
/// (`Selection::generic`, DEVIATE Z80-CARRY-PRICE), and with its byte-copy
/// loops as loops or as `ldir` (DEVIATE Z80-LDIR-LOOP).
fn lines_of(
    selected: &Selections,
    name: &str,
    number: usize,
    request: &Request,
) -> Result<Vec<Line>, String> {
    // DEVIATE LSR-KEY-TRIAL (owner z80, exit 2027-01-14): a function the
    // mid-end made as an earlier compile of the module did has its lines
    // already: a call clobbers every register, so they depend on its own
    // selection and on nothing of its callees. The mid-end alone reads the
    // two variants, so what it made says all they changed.
    let digest = selected
        .iter()
        .find(|(one, ..)| one == name)
        .and_then(|(_, source, _)| source.as_ref().ok())
        .map(|one| one.digest)
        .filter(|&digest| digest != 0);
    let key = digest.map(|digest| {
        let mut both = Both::new();
        let _ = std::fmt::Write::write_fmt(
            &mut both,
            format_args!(
                "{name}|{digest}|{number}|{}|{:?}",
                request.sp_frame,
                selection_key(&Request { lsr_alternate: false, unroll_variant: None, ..request.clone() })
            ),
        );
        both.finish_pair()
    });
    if let Some((held, frequencies)) = key.and_then(|key| LINES_MEMO.with(|memo| memo.borrow().get(&key).cloned())) {
        // what the prices after these lines weigh by (`allocated_with`)
        expand::replace_frequencies(frequencies);
        return held;
    }
    LINES_MADE.with(|made| made.borrow_mut().push(name.to_owned()));
    let made = lines_made(selected, name, number, request);
    if let Some(key) = key {
        LINES_MEMO.with(|memo| {
            let mut memo = memo.borrow_mut();
            if memo.len() >= 4096 {
                memo.clear();
            }
            memo.insert(key, (made.clone(), expand::frequencies()));
        });
    }
    made
}

thread_local! {
    /// The finished lines of functions, by what the mid-end made of them and
    /// the request (`lines_of`), with the block frequencies their prices weigh
    /// by.
    static LINES_MEMO: std::cell::RefCell<llrm_support::hash::HashMap<(u64, u64), (Result<Vec<Line>, String>, llrm_support::hash::HashMap<u32, f64>)>> =
        std::cell::RefCell::new(llrm_support::hash::HashMap::default());
    /// The functions whose lines were made, not found.
    static LINES_MADE: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The functions whose lines were made (not taken from an earlier compile of
/// the module) since the last call.
pub fn take_lines_made() -> Vec<String> {
    LINES_MADE.with(|made| std::mem::take(&mut *made.borrow_mut()))
}

fn lines_made(
    selected: &Selections,
    name: &str,
    number: usize,
    request: &Request,
) -> Result<Vec<Line>, String> {
    let level = request.level;
    let one = || lines_of_form(selected, name, number, request);
    let has_generic = selected.iter().any(|(one, source, scheduled)| {
        one == name && [source, scheduled].into_iter().any(|form| form.as_ref().is_ok_and(|s| s.generic.is_some()))
    });
    let carries = || if has_generic { cheaper_form(&GENERIC_FORM, level, one) } else { one() };
    let form =
        if has_copy_loop(selected, name) { cheaper_form(&COPY_LOOPS_AS_LDIR, level, carries) } else { carries() };
    form.map(Form::lines_in_force)
}

thread_local! {
    /// Set while the form of a function whose byte-copy loops are `ldir` is
    /// made (`ldir::copy_loops_to_ldir`).
    static COPY_LOOPS_AS_LDIR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the function `name` has a loop `ldir` can stand for: only then is
/// that form of it made.
fn has_copy_loop(
    selected: &Selections,
    name: &str,
) -> bool {
    machine_function_with(selected, name, false).is_ok_and(|function| crate::ldir::has_copy_loop(&function))
}

/// The cheaper of the two forms `make` makes of a function, with `switch` off
/// and on: the smaller, then the faster, the first where they tie. Where one
/// fails the other stays.
fn cheaper_form(
    switch: &'static std::thread::LocalKey<std::cell::Cell<bool>>,
    level: Level,
    make: impl Fn() -> Result<Form, String>,
) -> Result<Form, String> {
    let off = make();
    switch.with(|one| one.set(true));
    let on = make();
    switch.with(|one| one.set(false));
    match (off, on) {
        (Ok(off), Ok(on)) => Ok(if cheaper(level, on.price(), off.price()) { on } else { off }),
        (Ok(one), Err(_)) | (Err(_), Ok(one)) => Ok(one),
        (Err(why), Err(_)) => Err(why),
    }
}

/// A function's lines with the block frequencies of the allocation that made
/// them. Tail merging numbers the blocks it splits per allocation, so a map
/// weighs only its own lines.
#[derive(Clone)]
struct Form {
    lines: Vec<Line>,
    frequencies: llrm_support::hash::HashMap<u32, f64>,
}

impl Form {
    /// The lines of the allocation just made, whose frequencies are in force.
    fn made(lines: Vec<Line>) -> Self {
        Form { lines, frequencies: expand::frequencies() }
    }

    fn price(&self) -> (u32, u64) {
        let held = expand::replace_frequencies(self.frequencies.clone());
        let price = expand::price_emitted(&self.lines);
        expand::replace_frequencies(held);
        price
    }

    /// The lines, kept: their frequencies are what the later prices weigh by.
    fn lines_in_force(self) -> Vec<Line> {
        expand::replace_frequencies(self.frequencies);
        self.lines
    }
}

fn lines_of_form(
    selected: &Selections,
    name: &str,
    number: usize,
    request: &Request,
) -> Result<Form, String> {
    let compile = |duplicate: bool| -> Result<Form, String> {
        FORMS_BUILT.with(|one| one.set(one.get() + 1));
        let (function, assignment, slots, reads, ..) = allocated_with(selected, name, request, duplicate)?;
        finish(&function, &assignment, number, &slots, reads).map(Form::made)
    };
    // Copying a return block into its predecessors saves a `jp` and often a
    // move, or costs a copy of the block: the smaller result, then the faster,
    // is kept.
    let scheduled = || {
        let copied = compile(true);
        // Where copying changes nothing (no small return block with an
        // unconditional predecessor) the two are one function: allocated once.
        let alike = || {
            let (one, other) =
                (machine_function_with(selected, name, true), machine_function_with(selected, name, false));
            matches!(
                (one, other),
                (Ok(one), Ok(other)) if same_function(&one, &other)
            )
        };
        let kept = if copied.is_ok() && alike() { copied.clone() } else { compile(false) };
        match (copied, kept) {
            (Ok(one), Ok(two)) => Ok(if one.price() <= two.price() { one } else { two }),
            (Ok(one), Err(_)) | (Err(_), Ok(one)) => Ok(one),
            (Err(why), Err(_)) => Err(why),
        }
    };
    // The function is scheduled by `Source` and by `ILP` (DEVIATE Z80S1, in
    // `dagisel/pipeline.rs`); `ILP` replaces `Source` only where it is cheaper.
    cheaper_form(&ILP, request.level, scheduled).map(|form| {
        let lines = if request.sp_frame { crate::sp_frame::without_ix(form.lines) } else { form.lines };
        Form { lines, ..form }
    })
}

/// The function as text: its label, then one line per instruction.
pub fn text(
    ir: &str,
    name: &str,
    number: usize,
    request: &Request,
) -> Result<String, String> {
    let request = &effective(ir, request)?;
    let source = request.debug.then(|| crate::driver::source_of(ir, name)).flatten();
    let (selected, alternatives) = cached_both(ir, request)?;
    Emitted::made(source, &selected, &alternatives, name, number, request).map(Emitted::text)
}

/// [`text`] of a function of a [`Prepared`] module.
pub fn text_in(
    prepared: &Prepared,
    name: &str,
    number: usize,
    request: &Request,
) -> Result<String, String> {
    emitted_in(prepared, name, number, request).map(Emitted::text)
}

/// The functions of a [`Prepared`] module as text, a runtime routine used once
/// placed at its call (`inline_rt`), and the name of each function refused with
/// why.
pub fn module_text(
    prepared: &Prepared,
    request: &Request,
) -> (String, Vec<(String, String)>) {
    let (mut functions, mut refused) = (Vec::new(), Vec::new());
    for (number, name) in prepared.names().enumerate() {
        match emitted_in(prepared, name, number, request) {
            Ok(function) => functions.push(function),
            Err(why) => refused.push((name.to_owned(), why)),
        }
    }
    let defined: Vec<String> = prepared.names().map(crate::data::symbol).collect();
    let mut lines: Vec<&mut Vec<Line>> = functions.iter_mut().map(|function| &mut function.lines).collect();
    crate::inline_rt::place_sole_uses(&mut lines, &defined, crate::RUNTIME);
    (functions.into_iter().map(Emitted::text).collect(), refused)
}

fn emitted_in(
    prepared: &Prepared,
    name: &str,
    number: usize,
    request: &Request,
) -> Result<Emitted, String> {
    let source = prepared.sources.get(name).cloned();
    let request = &Request { level: prepared.level, ..request.clone() };
    Emitted::made(source, &prepared.selections, &prepared.alternatives, name, number, request)
}

/// A function chosen and not printed yet: every jump is long.
struct Emitted {
    /// With `-g`: the source file, and the line the function starts at.
    source: Option<(String, Option<u32>)>,
    name: String,
    number: usize,
    /// An `internal` function is the module's own: `name:` is local to it, so
    /// two modules may each define a helper of that name (`static inline`
    /// `sf_clz64` in the f64 mul and div clashed at link).
    local: bool,
    lines: Vec<Line>,
}

impl Emitted {
    fn made(
        source: Option<(String, Option<u32>)>,
        selected: &Selections,
        alternatives: &Selections,
        name: &str,
        number: usize,
        request: &Request,
    ) -> Result<Self, String> {
        let local = selected
            .iter()
            .find(|(one, ..)| one == name)
            .is_some_and(|(_, source, _)| source.as_ref().is_ok_and(|s| s.local));
        let at = Held(selected.clone());
        let kept = KEPT_LINES.with(|kept| kept.borrow_mut().remove(&(at, name.to_owned(), number)));
        let lines = match kept {
            Some(lines) => lines,
            None => lines_in(selected, alternatives, name, number, request)?,
        };
        Ok(Emitted { source, name: name.to_owned(), number, local, lines })
    }

    /// The function's label and its lines, the jumps relaxed.
    fn text(self) -> String {
        let Emitted { source, name, number, local, lines } = self;
        let mut out = String::new();
        let mut rows = 0;
        let symbol = |out: &mut String, text: String| out.push_str(&format!("\t{text}\t= .\n\t.globl\t{text}\n"));
        // The function, and the line it starts at, stand ahead of its label.
        if let Some((file, line)) = &source {
            symbol(&mut out, format!("G${name}$0$0"));
            if let Some(line) = line {
                symbol(&mut out, format!("C${file}${line}$0_0${number}_0"));
            }
        }
        out.push_str(&format!("{}{}\n", crate::data::symbol(&name), if local { ":" } else { "::" }));
        for line in expand::relax(lines) {
            match line {
                Line::Label(label) => out.push_str(&format!("{label}:\n")),
                Line::Inst(text) => out.push_str(&format!("\t{text}\n")),
                // SDCC's names for a line (`C$file$line$block_level$n`): a
                // symbol at the address, which sdld puts in the `.cdb`.
                Line::Loc(line) => {
                    if let Some((file, _)) = &source {
                        rows += 1;
                        symbol(&mut out, format!("C${file}${line}$0_0${number}_{rows}"));
                    }
                }
            }
        }
        out
    }
}

/// The conditional jump for a `Z80::CondCode` (`NZ` 0, `Z` 1, `NC` 2, `C` 3).
fn branch_for(cond: i64) -> Option<&'static str> {
    Some(match cond {
        0 => "JPNZ",
        1 => "JPZ",
        2 => "JPNC",
        3 => "JPC",
        _ => return None,
    })
}

fn is_cmov(inst: &Inst) -> bool {
    matches!(inst.kind, Kind::Op("CMOV8" | "CMOV16"))
}

/// A `CMOV`'s result, false value, true value and condition.
fn cmov_parts(inst: &Inst) -> Result<(Reg, Reg, Reg, i64), String> {
    let [Operand::Def(result), Operand::Use(on_false), Operand::Use(on_true), Operand::Imm(cond), Operand::Use(_)] =
        inst.operands[..]
    else {
        return Err("a CMOV with unexpected operands".to_owned());
    };
    Ok((result, on_false, on_true, cond))
}

/// `CodeGenPrepare::sinkSelectOperand`: the instructions that only make one
/// side of the `CMOV` at `p` move out of the block into the arm that side
/// takes, so the other path does not run them. They come back in order, taken
/// out of `insts`; none when nothing but copies would move or a hazard shows.
///
/// DEVIATE: the pin sinks one-use IR operands that cost at least
/// `TCC_Expensive` before selection; this works on the selected instructions,
/// on any side that holds a non-copy. Reason: the select is expanded here, not
/// in CodeGenPrepare. Exit: the expansion at selection.
fn sunk_operand(
    function: &MFunction,
    block: usize,
    p: usize,
    value: Reg,
) -> Option<Vec<usize>> {
    let insts = &function.blocks[block].insts[..p];
    let mut uses: llrm_support::hash::HashMap<Reg, usize> = llrm_support::hash::HashMap::default();
    let mut defs: llrm_support::hash::HashMap<Reg, usize> = llrm_support::hash::HashMap::default();
    for one in &function.blocks {
        for inst in &one.insts {
            for operand in &inst.operands {
                match operand {
                    Operand::Use(reg @ Reg::Virt(_)) => *uses.entry(*reg).or_default() += 1,
                    Operand::Def(reg @ Reg::Virt(_)) => *defs.entry(*reg).or_default() += 1,
                    _ => {}
                }
            }
        }
    }
    let movable = |inst: &Inst| {
        !(inst.call
            || inst.terminator
            || inst.barrier
            || inst.reads_flags()
            || inst.side_effects
            || inst.may_load
            || inst.may_store)
    };
    let touches = |inst: &Inst, reg: Reg| {
        inst.operands.iter().any(|o| matches!(o, Operand::Def(r) | Operand::Use(r) if *r == reg))
    };
    let cmov = &function.blocks[block].insts[p];
    let reads =
        |inst: &Inst, reg: Reg| inst.operands.iter().filter(|o| matches!(o, Operand::Use(r) if *r == reg)).count();
    // From the last instruction back, so every reader of a result is in the
    // slice before its maker is looked at. A value made here that anything
    // else reads is an input, not part of the slice; a machine register a
    // member reads must come from a member.
    let mut slice = std::collections::BTreeSet::new();
    let mut pending = vec![(value, insts.len(), false)];
    loop {
        let resolved: Vec<(usize, Reg, bool)> = pending
            .iter()
            .filter_map(|&(reg, before, must)| {
                insts[..before]
                    .iter()
                    .rposition(|inst| inst.operands.iter().any(|o| matches!(o, Operand::Def(r) if *r == reg)))
                    .map(|at| (at, reg, must))
                    .or(None)
            })
            .collect();
        if let Some(&(_, Reg::Phys(_), true)) = pending
            .iter()
            .map(|&(r, b, m)| (b, r, m))
            .find(|&(b, r, m)| {
                m && !insts[..b]
                    .iter()
                    .any(|inst| inst.operands.iter().any(|o| matches!(o, Operand::Def(x) if *x == r)))
            })
            .as_ref()
        {
            return None;
        }
        let Some(&(at, ..)) = resolved.iter().max_by_key(|one| one.0) else { break };
        let must = resolved.iter().any(|&(one, _, must)| one == at && must);
        pending.retain(|&(reg, before, _)| {
            !insts[..before]
                .iter()
                .rposition(|inst| inst.operands.iter().any(|o| matches!(o, Operand::Def(r) if *r == reg)))
                .is_some_and(|one| one == at)
        });
        if slice.contains(&at) {
            continue;
        }
        let inst = &insts[at];
        let alone = inst
            .operands
            .iter()
            .all(
                |operand| {
                    let Operand::Def(reg @ Reg::Virt(_)) = operand else { return true };
                    let inside: usize = slice.iter().map(|&one| reads(&insts[one], *reg)).sum();
                    let by_cmov = if *reg == value { reads(cmov, *reg) } else { 0 };
                    defs.get(reg) == Some(&1) && uses.get(reg).copied().unwrap_or(0) == inside + by_cmov
                },
            );
        if !movable(inst) || !alone {
            if must {
                return None;
            }
            continue;
        }
        slice.insert(at);
        for operand in &inst.operands {
            match operand {
                Operand::Use(reg @ Reg::Virt(_)) => pending.push((*reg, at, false)),
                Operand::Use(reg) if *reg != Reg::Phys(crate::reg::FLAGS) => pending.push((*reg, at, true)),
                _ => {}
            }
        }
    }
    if !slice.iter().any(|&at| matches!(insts[at].kind, Kind::Op(_))) {
        return None;
    }
    // a register of the machine the slice touches is touched by nothing left
    // between its first instruction and the `CMOV`
    let first = *slice.iter().next()?;
    for &at in &slice {
        for operand in &insts[at].operands {
            let (Operand::Def(reg @ Reg::Phys(_)) | Operand::Use(reg @ Reg::Phys(_))) = operand else { continue };
            if (first..insts.len()).any(|other| !slice.contains(&other) && touches(&insts[other], *reg)) {
                return None;
            }
        }
    }
    // the flags the branch reads are not made by the slice, and a flags reader
    // after the diamond sees what the slice leaves only if the slice leaves
    // none
    let flags = Reg::Phys(crate::reg::FLAGS);
    // an instruction that sets the flags may not name them (`XOR16i`)
    let sets = |inst: &Inst| inst.sets_flags() || touches(inst, flags);
    let makes_flags = slice.iter().any(|&at| sets(&insts[at]));
    if makes_flags {
        if insts.iter().rposition(sets).is_some_and(|last| slice.contains(&last)) {
            return None;
        }
        let tail = &function.blocks[block].insts[p + 1..];
        let wanted = tail.iter().find(|inst| inst.reads_flags() || sets(inst));
        if wanted.is_some_and(|inst| inst.reads_flags()) {
            return None;
        }
    }
    Some(slice.into_iter().collect())
}

/// `EmitLoweredSelect`: a run of `CMOV` pseudos on one condition (or its
/// opposite) becomes a diamond. The block jumps to the join on the condition;
/// the empty block it falls through to is the other path; the join holds a phi
/// per `CMOV` and what followed the run. A later `CMOV` that reads an earlier
/// one's result is renamed to the value that result has on each path.
///
/// The arms are empty, and `ld` leaves the flags alone, so a copy the phis
/// become does not disturb a later reader of the compare. A lone `CMOV` whose
/// side is made by instructions nothing else reads has them moved into the
/// arm that side takes (`sunk_operand`).
///
/// DEVIATE: only `CMOV`s that follow one another are one diamond, and the
/// cascaded case is not translated. Reason: nothing selected it yet. Exit: when
/// a kernel needs it.
fn expand_cmov(function: &mut MFunction) -> Result<(), String> {
    let mut next_id = function.fresh_block_id();
    let mut at = 0;
    while at < function.blocks.len() {
        let Some(p) = function.blocks[at].insts.iter().position(is_cmov) else {
            at += 1;
            continue;
        };
        let alone = !function.blocks[at].insts.get(p + 1).is_some_and(is_cmov);
        let (_, on_false, on_true, first) = cmov_parts(&function.blocks[at].insts[p])?;
        // the side made in the block alone moves; the true side takes the
        // inverted jump to reach its arm
        let sunk = if alone {
            sunk_operand(function, at, p, on_false)
                .map(|slice| (false, slice))
                .or_else(|| sunk_operand(function, at, p, on_true).map(|slice| (true, slice)))
        } else {
            None
        };
        let (flip, moved) = match sunk {
            Some((flip, slice)) => {
                let mut taken = Vec::new();
                for &index in slice.iter().rev() {
                    taken.push(function.blocks[at].insts.remove(index));
                }
                taken.reverse();
                (flip, taken)
            }
            None => (false, Vec::new()),
        };
        let p = function.blocks[at].insts.iter().position(is_cmov).ok_or("the CMOV vanished")?;
        let mut tail = function.blocks[at].insts.split_off(p);
        let first = if flip { first ^ 1 } else { first };
        let same =
            |inst: &Inst| is_cmov(inst) && cmov_parts(inst).is_ok_and(|(.., cond)| cond == first || cond == first ^ 1);
        let taken = tail.iter().take_while(|inst| same(inst)).count();
        let cmovs: Vec<Inst> = tail.drain(..taken).collect();
        let branch = branch_for(first).ok_or_else(|| format!("a CMOV on condition {first}"))?;
        let mut head_value = llrm_support::hash::HashMap::default();
        let mut other_value = llrm_support::hash::HashMap::default();
        let mut phis = Vec::new();
        for cmov in &cmovs {
            let (result, on_false, on_true, cond) = cmov_parts(cmov)?;
            let (when_true, when_false) = if cond == first { (on_true, on_false) } else { (on_false, on_true) };
            let on_head = head_value.get(&when_true).copied().unwrap_or(when_true);
            let on_other = other_value.get(&when_false).copied().unwrap_or(when_false);
            head_value.insert(result, on_head);
            other_value.insert(result, on_other);
            phis.push(Phi { result, incoming: vec![(at, on_head), (at + 1, on_other)] });
        }
        let (otherwise, join) = (next_id, next_id + 1);
        next_id += 2;
        let mut jump =
            Inst::new(Kind::Op(branch), vec![Operand::Block(join), Operand::Use(Reg::Phys(crate::reg::FLAGS))]);
        jump.terminator = true;
        jump.reads_flags = true;
        function.blocks[at].insts.push(jump);
        function.blocks.insert(at + 1, Block { id: otherwise, insts: moved, phis: Vec::new() });
        function.blocks.insert(at + 2, Block { id: join, insts: tail, phis });
        // the join is where control leaves the original block, and every block
        // after it moved down by two
        for (index, block) in function.blocks.iter_mut().enumerate() {
            if index == at + 2 {
                continue;
            }
            for phi in &mut block.phis {
                for (pred, _) in &mut phi.incoming {
                    if *pred == at {
                        *pred = at + 2;
                    } else if *pred > at {
                        *pred += 2;
                    }
                }
            }
        }
        at += 1;
    }
    Ok(())
}

/// The most instructions, `ret` included and copies not counted (the
/// allocator joins most of them away), of a block that is copied into its
/// predecessors.
const TAIL_DUPLICATION_SIZE: usize = 4;

/// `TailDuplicator`: a small block that ends in `ret` is copied into each
/// predecessor that reaches it without a conditional branch, so `jp` (three
/// bytes) and the phi copy ahead of it become a `ret`. A predecessor that
/// branches to it conditionally keeps the original, with that edge's phi
/// inputs.
pub fn tail_duplicate_returns(function: &mut MFunction) {
    let mut j = 1;
    while j < function.blocks.len() {
        let block = &function.blocks[j];
        let small = block.insts.iter().filter(|inst| inst.kind != Kind::Copy).count() <= TAIL_DUPLICATION_SIZE
            && matches!(
                block.insts.last().map(|inst| inst.kind),
                Some(Kind::Op("RET"))
            )
            && block.insts.iter().filter(|inst| inst.terminator).count() == 1;
        if !small {
            j += 1;
            continue;
        }
        let id = block.id;
        let preds: Vec<usize> = (0..function.blocks.len())
            .filter(|&p| llrm_spike_mf::regalloc::successors(function)[p].contains(&j))
            .collect();
        let reaches_unconditionally = |function: &MFunction, p: usize| {
            let last = function.blocks[p].insts.last();
            match last {
                // a conditional branch ahead of it to the same block keeps the
                // original alive
                Some(inst) if inst.barrier => {
                    let insts = &function.blocks[p].insts;
                    matches!(inst.kind, Kind::Op("JP"))
                        && inst.operands == [Operand::Block(id)]
                        && !insts[..insts.len() - 1].iter().any(|one| one.operands.contains(&Operand::Block(id)))
                }
                // falls through: no branch at all, or a conditional one that
                // goes elsewhere
                last => {
                    p + 1 == j
                        && last.is_none_or(|inst| !inst.terminator || !inst.operands.contains(&Operand::Block(id)))
                }
            }
        };
        let copy_into: Vec<usize> = preds.iter().copied().filter(|&p| reaches_unconditionally(function, p)).collect();
        if copy_into.is_empty() {
            j += 1;
            continue;
        }
        let tail = function.blocks[j].insts.clone();
        // highest first: a split below a predecessor moves only the blocks
        // after it
        for &p in copy_into.iter().rev() {
            // Each copy names its own virtual registers
            // (`duplicateInstruction`'s `LocalVRMap`): one register
            // defined in every predecessor is a single live range,
            // placed in one register for all paths.
            let mut fresh: llrm_support::hash::HashMap<u32, Reg> = llrm_support::hash::HashMap::default();
            let mut moves = Vec::new();
            for phi in &mut function.blocks[j].phis {
                if let Some(at) = phi.incoming.iter().position(|(pred, _)| *pred == p) {
                    let (_, input) = phi.incoming.remove(at);
                    let result = renamed_def(&mut function.classes, &mut fresh, phi.result);
                    moves.push(Inst::copy(result, input));
                }
            }
            let tail: Vec<Inst> = tail
                .iter()
                .map(|inst| {
                    let mut inst = inst.clone();
                    for operand in &mut inst.operands {
                        match operand {
                            Operand::Def(reg) => *reg = renamed_def(&mut function.classes, &mut fresh, *reg),
                            Operand::Use(reg) => {
                                if let Reg::Virt(old) = *reg {
                                    if let Some(new) = fresh.get(&old) {
                                        *reg = *new;
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    inst
                })
                .collect();
            let insts = &mut function.blocks[p].insts;
            if insts.last().is_some_and(|inst| inst.barrier) {
                insts.pop();
            }
            // a conditional branch elsewhere ahead of the copy ends the block
            // (the pin's `analyzeBranch` reads only the terminators
            // at its end): the copy is the block it falls into
            let split = insts.iter().any(|inst| inst.terminator);
            if split {
                let id = function.blocks.iter().map(|block| block.id).max().map_or(0, |id| id + 1);
                function.blocks.insert(p + 1, Block { id, insts: Vec::new(), phis: Vec::new() });
                for block in &mut function.blocks {
                    for phi in &mut block.phis {
                        for (pred, _) in &mut phi.incoming {
                            if *pred > p {
                                *pred += 1;
                            }
                        }
                    }
                }
                if j > p {
                    j += 1;
                }
            }
            let insts = &mut function.blocks[if split { p + 1 } else { p }].insts;
            insts.extend(moves);
            insts.extend(tail.iter().cloned());
        }
        // the original goes when nothing branches to it now
        let others = preds.len() - copy_into.len();
        if others == 0 {
            function.blocks.remove(j);
            for block in &mut function.blocks {
                for phi in &mut block.phis {
                    for (pred, _) in &mut phi.incoming {
                        if *pred > j {
                            *pred -= 1;
                        }
                    }
                }
            }
        } else {
            j += 1;
        }
    }
}

/// A fresh virtual register of the class of `reg` for its definition in a copy
/// of the tail; a physical register is its own.
fn renamed_def(
    classes: &mut Vec<crate::mfunc::Class>,
    fresh: &mut llrm_support::hash::HashMap<u32, Reg>,
    reg: Reg,
) -> Reg {
    let Reg::Virt(old) = reg else { return reg };
    *fresh
        .entry(old)
        .or_insert_with(
            || {
                classes.push(classes[old as usize]);
                Reg::Virt(classes.len() as u32 - 1)
            },
        )
}

/// `jp cc, T` over a bare `ret` that falls into `T` is `ret !cc`: the branch
/// returns on the opposite condition and the code after it is `T`.
fn return_conditionally(function: &mut MFunction) {
    use llrm_spike_mf::Jump;
    let mut i = 0;
    while i + 2 < function.blocks.len() {
        let (here, bare, after) = (&function.blocks[i], &function.blocks[i + 1], &function.blocks[i + 2]);
        let branch = here.insts.last().filter(|inst| inst.terminator && !inst.barrier);
        let to_after = branch.is_some_and(|inst| inst.operands.first() == Some(&Operand::Block(after.id)));
        let bare_ret = matches!(&bare.insts[..], [one] if one.kind == Kind::Op("RET")) && bare.phis.is_empty();
        let referenced = function
            .blocks
            .iter()
            .flat_map(|block| block.insts.iter())
            .any(|inst| inst.terminator && inst.operands.contains(&Operand::Block(bare.id)));
        if to_after && bare_ret && !referenced {
            let reversed = Z80Registers::reverse(branch.expect("a branch"));
            if let Some(Inst { kind: Kind::Op(name), .. }) = reversed {
                let returning = match name {
                    "JPNZ" => "RETNZ",
                    "JPZ" => "RETZ",
                    "JPNC" => "RETNC",
                    _ => "RETC",
                };
                let last = function.blocks[i].insts.len() - 1;
                let mut inst = Inst::new(Kind::Op(returning), vec![]);
                inst.reads_flags = true;
                function.blocks[i].insts[last] = inst;
                function.blocks.remove(i + 1);
                for block in &mut function.blocks {
                    for phi in &mut block.phis {
                        for (pred, _) in &mut phi.incoming {
                            if *pred > i + 1 {
                                *pred -= 1;
                            }
                        }
                    }
                }
                continue;
            }
        }
        i += 1;
    }
}

/// Whether `inst` leaves the Z flag set by its 8-bit result.
fn sets_zero_by_result(inst: &Inst) -> bool {
    matches!(
        inst.kind,
        Kind::Op(
            "INC8"
                | "DEC8"
                | "SHL8"
                | "SRL8"
                | "SRA8"
                | "ADD8r"
                | "ADD8i"
                | "SUB8r"
                | "SUB8i"
                | "AND8r"
                | "AND8i"
                | "OR8r"
                | "OR8i"
                | "XOR8r"
                | "XOR8i"
        )
    )
}

/// `optimizeCompareInstr`: the test of a byte against zero (`cp 0`) after the
/// instruction that made the byte and set the flags by it is dropped when only
/// the zero flag is read: `dec c; ld a, c; or a; jp nz` is `dec c; jp nz`.
/// Every `ld` between leaves the flags alone.
fn eliminate_tests(function: &mut MFunction) {
    for block in &mut function.blocks {
        let mut at = 1;
        while at < block.insts.len() {
            let compare = &block.insts[at];
            let is_test = compare.kind == Kind::Op("CP8i")
                && matches!(
                    compare.operands[..],
                    [_, Operand::Use(Reg::Phys(a)), Operand::Imm(0)] if a == crate::reg::A
                );
            let copy = &block.insts[at - 1];
            let tested = match (&copy.kind, &copy.operands[..]) {
                (Kind::Copy, [Operand::Def(Reg::Phys(a)), Operand::Use(v)]) if *a == crate::reg::A => Some(*v),
                _ => None,
            };
            let (true, Some(value)) = (is_test, tested) else {
                at += 1;
                continue;
            };
            // the instruction that made `value`: it defines it, or copies it
            // out of `a`
            let defines = |inst: &Inst, reg: Reg| inst.operands.contains(&Operand::Def(reg));
            let Some(made) = block.insts[..at - 1].iter().rposition(|inst| defines(inst, value)) else {
                at += 1;
                continue;
            };
            let setter = if block.insts[made].kind == Kind::Copy {
                // `v = COPY a` after an instruction that defines `a` as its
                // result
                made.checked_sub(1).filter(|&before| defines(&block.insts[before], Reg::Phys(crate::reg::A)))
            } else {
                Some(made)
            };
            let Some(setter) = setter.filter(|&one| sets_zero_by_result(&block.insts[one])) else {
                at += 1;
                continue;
            };
            // `optimizeCompareInstr` stops at an instruction between that sets
            // the flags. `add hl, rr` keeps Z, but every flag scan
            // after this (`eliminate_dead`, the expander's
            // `flags_dead`) reads it as a full def, so a zero kept
            // across it was deleted with its setter.
            let flags_kept = block.insts[setter + 1..at - 1].iter().all(|inst| !inst.call && !inst.sets_flags());
            let readers = block.insts[at + 1..].iter().take_while(|inst| !inst.sets_flags());
            let only_zero = readers
                .filter(|inst| inst.reads_flags())
                .all(|inst| matches!(inst.kind, Kind::Op("JPZ" | "JPNZ" | "RETZ" | "RETNZ")));
            if flags_kept && only_zero {
                block.insts.drain(at - 1..=at);
                at -= 1;
            } else {
                at += 1;
            }
        }
    }
}
