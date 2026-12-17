//! `LoopTermFold`: the loop's last induction variable use, its exit compare, is
//! given to another induction variable (`LoopTermFold.cpp` at `d1106deb71cc`).
//!
//! # How it works
//! For an innermost loop in simplify form with a known trip count whose latch
//! branches on `icmp (%i.next = op %i, step), invariant`, where the counter
//! `%i` is read only by its increment and that compare: another header phi
//! that is an affine add recurrence (no self wrap, non-zero step) gets the
//! test. Its value after the last trip is expanded once in the preheader, and
//! the latch tests `%j.next == that`, leaving `%i` and its increment dead.
//! The expansion must cost at most `min(2 * 4, the small constant maximum trip
//! count, the estimated trip count)` operations.
//!
//! ```text
//!  loop:  %i = phi [0, pre], [%i.next, loop]        loop:  %p = phi [%a, pre], [%p.next, loop]
//!         %p = phi [%a, pre], [%p.next, loop]  ==>         %p.next = getelementptr i8, ptr %p, 4
//!         %p.next = getelementptr i8, ptr %p, 4            %done = icmp eq ptr %p.next, %end
//!         %i.next = add nuw i32 %i, 1                      br i1 %done, label %exit, label %loop
//!         %c = icmp ne i32 %i.next, %n
//!         br i1 %c, label %loop, label %exit      pre:   %end = (value of %p after the last trip)
//! ```
//!
//! # Runs
//! In the strength slot right after `lsr`, for a target whose TTI enables it
//! ([`llrm_mir::tti::Tti::enables_loop_term_fold`]); the pin enables it for
//! RISCV, AVR and Mips.
//!
//! DEVIATE LTF1: `getLoopEstimatedTripCount` reads the latch branch's weights
//! only; the pin's `llvm.loop.estimated_trip_count` attribute is not read, no
//! pass here writes it. Owner m68k. Exit: when a pass writes the attribute.
//!
//! # See also
//! `canFoldTermCondOfLoop`, `RunTermFold`, `isAlmostDeadIV`.
//!
//! # Example
//! The exit compare of a loop moves from a counter to another induction
//! variable, and the counter dies.
//!
//! ```text
//!  loop:  %i = phi [0, pre], [%i.next, loop]        loop:  %p = phi [%a, pre], [%p.next, loop]
//!         %p = phi [%a, pre], [%p.next, loop]  ==>         %p.next = getelementptr i8, ptr %p, 4
//!         %p.next = getelementptr i8, ptr %p, 4            %done = icmp eq ptr %p.next, %end
//!         %i.next = add nuw i32 %i, 1                      br i1 %done, label %exit, label %loop
//!         %c = icmp ne i32 %i.next, %n
//!         br i1 %c, label %loop, label %exit      pre:   %end = (value of %p after the last trip)
//! ```

use llrm_analysis::occurrence::arms;
use llrm_analysis::scev::ScalarEvolution;
use llrm_analysis::scev::analysis::{ScevSession, Scevs};
use llrm_analysis::scev::backedge::ExitCountKind;
use llrm_analysis::scev::expand_cost::{ExpansionTti, MachineCosts};
use llrm_analysis::scev::expander::{Env, Expander};
use llrm_analysis::scev::expr::{Kind, Scev, Ty, Use};
use llrm_mir::context::Context;
use llrm_mir::datalayout::DataLayout;
use llrm_mir::edit::Position;
use llrm_mir::loopinfo::Loop;
use llrm_mir::module::{BlockId, Function, InstId, Operand};
use llrm_mir::opcode::{Attribute, Flags, IntPredicate, Opcode};
use llrm_mir::passes::{Analyses, Declared, FunctionPass, Outer, PreservedAnalyses, Unit};
use llrm_mir::tti::Tti;
use llrm_mir::valuetracking::guarantee::{Operator, has_poison_generating_flags, must_execute_ub_if_poison_on_path_to};
use llrm_mir::valuetracking::pattern::match_simple_recurrence_of;

use crate::lftr::{branch_of, def_of, is_almost_dead_iv};

/// The pin's `SCEVCheapExpansionBudget` (`cl::opt`, default 4).
const SCEV_CHEAP_EXPANSION_BUDGET: u32 = 4;

/// The code a counter costs, in `TCC_Basic` units: its increment and the copy
/// that starts it (gcc's `determine_iv_cost`, step and base).
const COUNTER_SIZE_COST: u32 = 2;

/// `LLRM_NO_LOOP_TERM_FOLD`, read once; set, the pass is skipped (an A/B of one
/// build).
pub fn enabled() -> bool {
    !llrm_support::env_flag!("LLRM_NO_LOOP_TERM_FOLD")
}

/// Whether `function` is compiled for size, `size` the compile's choice.
fn optsize(
    function: &Function,
    size: bool,
) -> bool {
    size || function.attrs.iter().any(|attr| {
        matches!(
            attr,
            Attribute::Flag(flag) if flag == "minsize" || flag == "optsize"
        )
    })
}

/// Whether the pass runs on `function` for `tti`, `size` the compile's choice.
pub(crate) fn runs(
    tti: &dyn Tti,
    function: &Function,
    size: bool,
) -> bool {
    enabled() && tti.enables_loop_term_fold(optsize(function, size))
}

/// `LoopTermFoldPass`, for the targets whose TTI enables it.
pub struct LoopTermFold {
    /// The compile is for size (`-Os`).
    pub size: bool,
}

impl FunctionPass for LoopTermFold {
    fn name(&self) -> &'static str {
        "looptermfold"
    }

    fn run(
        &mut self,
        unit: &mut Unit,
        analyses: &mut Analyses,
    ) -> PreservedAnalyses {
        let outer = std::rc::Rc::clone(analyses.outer());
        let Some(tti) = outer.target().tti() else { return PreservedAnalyses::all() };
        if !runs(&*tti, unit.function, self.size) {
            return PreservedAnalyses::all();
        }
        let optsize = optsize(unit.function, self.size);
        let held = analyses.get::<Scevs>(unit.context, unit.layout, unit.function);
        let (changed, scev) =
            folded_held(unit.context, unit.layout, unit.function, unit.declared, &outer, optsize, Some(held.take()));
        held.put(scev);
        if changed { PreservedAnalyses::none().preserve::<Scevs>() } else { PreservedAnalyses::all() }
    }
}

/// What `canFoldTermCondOfLoop` finds: the phi to test, the value it holds
/// after the last trip, and whether its increment must lose its poison flags.
struct Fold {
    help: InstId,
    term_value: Scev,
    ty: Ty,
    must_drop_poison: bool,
}

/// [`LoopTermFold`] over every loop of `function`, innermost first, reading
/// `held` (valid for `function`), `optsize` the compile being for size;
/// whether anything changed, and the expressions, current again.
pub fn folded_held(
    context: &mut Context,
    layout: &DataLayout,
    function: &mut Function,
    declared: &mut Declared,
    outer: &Outer,
    optsize: bool,
    held: Option<ScalarEvolution>,
) -> (bool, ScalarEvolution) {
    let mut session = ScevSession::within(context, &outer.globals, &outer.metadata, function);
    if let Some(scev) = held {
        session.adopt(scev);
    }
    let mut mark = function.mark();
    let headers: Vec<BlockId> = {
        let (_, env) = session.split(layout, &outer.globals, &outer.metadata);
        let mut headers: Vec<BlockId> = env.loops.get_loops_in_preorder().iter().map(|one| one.get_header()).collect();
        headers.reverse();
        headers
    };
    let minimum_size = function.attrs.iter().any(|attr| matches!(attr, Attribute::Flag(flag) if flag == "minsize"));
    let machine = MachineCosts { tti: outer.target().tti(), minimum_size };
    let size_costs = optsize.then(|| MachineCosts { tti: outer.target().tti(), minimum_size: true });
    let costs = Costs { tti: &machine, size: size_costs.as_ref().map(|one| one as &dyn ExpansionTti) };
    let mut changed = false;
    for header in headers {
        session.forget_since_keeping(context, layout, &outer.globals, &outer.metadata, function, mark, true);
        mark = function.mark();
        let (se, env) = session.split(layout, &outer.globals, &outer.metadata);
        let mut rewriter = Expander::new("lsr_fold_term_cond");
        let Some(fold) =
            can_fold_term_cond_of_loop(context, function, declared, outer, &costs, se, &env, &rewriter, header)
        else {
            continue;
        };
        run_term_fold(context, function, declared, outer, se, &env, &mut rewriter, header, &fold);
        changed = true;
    }
    session.forget_since_keeping(context, layout, &outer.globals, &outer.metadata, function, mark, true);
    (changed, session.into_scev())
}

/// The costs the fold is priced in: the pin's, and, compiling for size, code
/// size (DEVIATE LTF3).
pub(crate) struct Costs<'a> {
    pub tti: &'a dyn ExpansionTti,
    pub size: Option<&'a dyn ExpansionTti>,
}

/// A loop's exit as the fold takes it: the latch's compare of a counter's
/// increment with an invariant.
pub(crate) struct Exit {
    pub latch: BlockId,
    pub cond: Operand,
    /// The counter's header phi.
    pub counter: InstId,
    pub rhs: Operand,
    pub be_count: Scev,
    /// The most the end value may cost to make, in `TCC_Basic` units.
    pub budget: u32,
    pub insert_pt: InstId,
    pub latch_term: InstId,
}

// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/LoopTermFold.cpp#L51
/// The loop half of `canFoldTermCondOfLoop`: the exit of the loop at
/// `header`, if the loop is of the required form. Whether the counter dies is
/// the caller's.
pub(crate) fn exit_of(
    context: &Context,
    function: &Function,
    declared: &Declared,
    outer: &Outer,
    se: &mut ScalarEvolution,
    cx: &llrm_analysis::scev::Cx,
    header: BlockId,
) -> Option<Exit> {
    let l = cx.loops.get_loop_for(header)?;
    if !l.is_innermost() {
        return None;
    }
    // Only inspect on simple loop structure.
    if !l.is_loop_simplify_form(function) {
        return None;
    }
    if !se.has_loop_invariant_backedge_taken_count(cx, header) {
        return None;
    }
    let latch = l.get_loop_latch(function)?;
    let (_, cond) = branch_of(function, latch)?;
    let term_cond =
        def_of(function, cond).filter(|&one| matches!(function.instruction(one).opcode, Opcode::ICmp(_)))?;
    let cond_value = function.instruction(term_cond).result?;
    if function.users(cond_value).iter().count() != 1 {
        return None;
    }
    let (lhs, rhs) = (function.instruction(term_cond).operands[0], function.instruction(term_cond).operands[1]);
    let lhs = def_of(function, lhs).filter(|&one| matches!(function.instruction(one).opcode, Opcode::Binary(_)))?;
    // We could pattern match the inverse form of the icmp, but that is
    // non-canonical, and this pass is running *very* late in the pipeline.
    if !l.is_loop_invariant(function, rhs) {
        return None;
    }
    // Find the IV used by the current exit condition.
    let (counter, _, _) = match_simple_recurrence_of(&cx.query(None), lhs)?;
    // Ensure the simple recurrence is a part of the current loop.
    if function.parent(counter) != Some(header) {
        return None;
    }
    // Inserting instructions in the preheader has a runtime cost, scale the
    // allowed cost with the loops trip count as best we can.
    let budget = {
        let budget = 2 * SCEV_CHEAP_EXPANSION_BUDGET;
        match se.get_small_constant_max_trip_count(cx, header) {
            0 => match estimated_trip_count(context, outer, declared, function, &l, latch) {
                Some(count) => budget.min(count),
                // Unknown trip count, assume long running by default.
                None => budget,
            },
            small => budget.min(small),
        }
    };
    let be_count = se.get_backedge_taken_count(cx, header, ExitCountKind::Exact);
    let preheader = l.get_loop_preheader(function)?;
    let insert_pt = function.terminator(preheader)?;
    let latch_term = function.terminator(latch)?;
    Some(Exit { latch, cond, counter, rhs, be_count, budget, insert_pt, latch_term })
}

/// The candidate half of `canFoldTermCondOfLoop`: the value the recurrence
/// `ar` holds after the last trip of `exit`'s loop, where the exit test can be
/// moved to it. `dereferenced` says whether `ar` is accessed on every trip
/// (DEVIATE LTF2); `phi`, the recurrence's phi where it has one.
#[allow(clippy::too_many_arguments)]
pub(crate) fn end_value(
    cx: &llrm_analysis::scev::Cx,
    se: &mut ScalarEvolution,
    rewriter: &Expander,
    costs: &Costs,
    exit: &Exit,
    header: BlockId,
    ar: Scev,
    dereferenced: impl FnOnce(&mut ScalarEvolution) -> bool,
    phi: Option<InstId>,
) -> Option<Scev> {
    // Only speculate on affine AddRec.
    if !matches!(se.node(ar).kind, Kind::AddRec(..)) || !se.is_affine(ar) {
        return None;
    }
    // Check that we can compute the value of AddRec on the exiting
    // iteration without soundness problems. evaluateAtIteration
    // internally needs to multiply the stride of the iteration number -
    // which may wrap around. The issue here is subtle because computing
    // the result accounting for wrap is insufficient. In order to use the
    // result in an exit test, we must also know that AddRec doesn't take
    // the same value on any previous iteration. The simplest case to
    // consider is a candidate IV which is narrower than the trip count
    // (and thus original IV), but this can also happen due to non-unit
    // strides on the candidate IVs.
    // DEVIATE LTF2 x86-m16 2027-06-30: a pointer accessed on every trip lies in
    // the one allocated object it is based on, and an object does not wrap
    // its space's index range, so the pointer takes no value twice: gcc's
    // ivopts reads the same from pointer arithmetic not overflowing
    // (`nowrap_type_p`, `iv_period`).
    let step = se.get_step_recurrence(cx, ar);
    if !(se.has_no_self_wrap(ar) || se.type_of(ar).is_pointer() && dereferenced(se)) || !se.is_known_non_zero(cx, step)
    {
        return None;
    }
    let post_inc = se.get_post_inc_expr(cx, ar);
    let term_local = se.evaluate_at_iteration(cx, post_inc, exit.be_count);
    if !rewriter.is_safe_to_expand(cx, se, term_local) {
        return None;
    }
    if rewriter.is_high_cost_expansion(cx, se, &[term_local], header, exit.budget, costs.tti, exit.insert_pt) {
        return None;
    }
    // DEVIATE LTF3 x86-m16 2027-06-30: the fold is taken only where it costs no
    // more than the counter it kills (gcc's
    // `determine_group_iv_cost_cond`): its bound may be no dearer to test
    // against (gcc prefers the candidate compared with zero). For size, the
    // end value is made once in the bytes of the loop and is not repaid by
    // the trips (`adjust_setup_cost` does not divide at size).
    let bound = se.get_scev(cx, exit.rhs);
    let (candidate_moves, counter_moves) =
        (phi.is_some_and(|phi| ends_at_zero(cx, se, exit, phi)), ends_at_zero(cx, se, exit, exit.counter));
    if bound_rank(se, term_local, candidate_moves) > bound_rank(se, bound, counter_moves) {
        return None;
    }
    if let Some(size) = costs.size
        && rewriter.is_high_cost_expansion(cx, se, &[term_local], header, COUNTER_SIZE_COST, size, exit.insert_pt)
    {
        return None;
    }
    Some(term_local)
}

/// How dear an exit test against `bound` is, cheapest first: zero, which the
/// step's flags test, or a constant where the recurrence `ends_at_zero`;
/// another constant, an immediate; anything else, a register.
fn bound_rank(
    se: &ScalarEvolution,
    bound: Scev,
    ends_at_zero: bool,
) -> u8 {
    match se.as_constant(bound) {
        Some(value) if value.is_zero() || ends_at_zero => 0,
        Some(_) => 1,
        None => 2,
    }
}

/// Whether `ivzero` moves the constant end of the recurrence `phi` to zero:
/// `phi` starts at a constant and is read only as addresses of a global or
/// a frame slot, whose displacement takes the shift.
fn ends_at_zero(
    cx: &llrm_analysis::scev::Cx,
    se: &mut ScalarEvolution,
    exit: &Exit,
    phi: InstId,
) -> bool {
    let function = cx.function;
    let Some(value) = function.instruction(phi).result else { return false };
    let ar = se.get_scev(cx, Operand::Value(value));
    if !matches!(se.node(ar).kind, Kind::AddRec(..)) || se.as_constant(se.addrec_start(ar)).is_none() {
        return false;
    }
    let (cond, inc) =
        (def_of(function, exit.cond), arms(function, phi).into_iter().find(|(_, from)| *from == exit.latch));
    let inc = inc.and_then(|(inc, _)| def_of(function, inc));
    read_only_as_addresses(function, phi, exit.latch, exit.cond)
        && function.users(value).iter().filter(|one| Some(one.user) != cond && Some(one.user) != inc).all(|one| {
            let Some(address) = function.instruction(one.user).result else { return false };
            let address = se.get_scev(cx, Operand::Value(address));
            crate::lsr_collect::extract_symbol(se, cx, address, true).0.is_some()
        })
}

/// `canFoldTermCondOfLoop`: the phi that can take the loop's exit test, if
/// the loop is of the required form.
#[allow(clippy::too_many_arguments)]
fn can_fold_term_cond_of_loop(
    context: &Context,
    function: &Function,
    declared: &Declared,
    outer: &Outer,
    costs: &Costs,
    se: &mut ScalarEvolution,
    env: &Env,
    rewriter: &Expander,
    header: BlockId,
) -> Option<Fold> {
    let cx = env.cx(context, function);
    let exit = exit_of(context, function, declared, outer, se, &cx, header)?;
    // If that IV isn't dead after we rewrite the exit condition in terms of
    // another IV, there's no point in doing the transform.
    if !is_almost_dead_iv(function, exit.counter, exit.latch, exit.cond) {
        return None;
    }
    let l = cx.loops.get_loop_for(header)?;
    let query = cx.query(None);
    let phis: Vec<InstId> =
        function.iter_block(header).take_while(|&inst| function.instruction(inst).opcode == Opcode::Phi).collect();
    let mut found: Option<Fold> = None;
    for pn in phis {
        if pn == exit.counter {
            continue;
        }
        let value = Operand::Value(function.instruction(pn).result?);
        if !se.is_value_scevable(&cx, value) {
            continue;
        }
        let ar = se.get_scev(&cx, value);
        let dereferenced = |se: &mut ScalarEvolution| dereferenced_every_trip(&cx, se, &l, exit.latch, ar);
        let Some(term_local) = end_value(&cx, se, rewriter, costs, &exit, header, ar, dereferenced, Some(pn)) else {
            continue;
        };
        // The candidate IV may have been otherwise dead and poison from the
        // very first iteration. If we can't disprove that, we can't use the IV.
        if !must_execute_ub_if_poison_on_path_to(&query, pn, exit.latch_term, cx.tree) {
            continue;
        }
        // The candidate IV may become poison on the last iteration. If this
        // value is not branched on, this is a well defined program. We're
        // about to add a new use to this IV, and we have to ensure we don't
        // insert UB which didn't previously exist.
        let mut must_drop_poison = false;
        let Some(post_inc_v) = arms(function, pn)
            .into_iter()
            .find(|(_, from)| *from == exit.latch)
            .and_then(|(incoming, _)| def_of(function, incoming))
        else {
            continue;
        };
        if !must_execute_ub_if_poison_on_path_to(&query, post_inc_v, exit.latch_term, cx.tree) {
            // If this is a complex recurrence with multiple instructions
            // computing the backedge value, we might need to strip poison
            // flags from all of them.
            if function.instruction(post_inc_v).operands.first() != Some(&value) {
                continue;
            }
            // In order to perform the transform, we need to drop the poison
            // generating flags on this instruction (if any).
            must_drop_poison = has_poison_generating_flags(&query, Operator::Instruction(post_inc_v));
        }
        // We pick the last legal alternate IV. We could explore choosing an
        // optimal alternate IV if we had a decent heuristic to do so.
        found = Some(Fold { help: pn, term_value: term_local, ty: se.type_of(ar), must_drop_poison });
    }
    found
}

/// Whether `ar`, a pointer recurrence, is the address, give or take a
/// constant, of a load or store made on every trip (its block dominates the
/// latch).
pub(crate) fn dereferenced_every_trip(
    cx: &llrm_analysis::scev::Cx,
    se: &mut ScalarEvolution,
    l: &Loop,
    latch: BlockId,
    ar: Scev,
) -> bool {
    let function = cx.function;
    l.get_blocks()
        .iter()
        .filter(|&&block| cx.tree.dominates(block, latch))
        .any(
            |&block| function
                .iter_block(block)
                .any(
                    |inst| {
                        let instruction = function.instruction(inst);
                        let address = match instruction.opcode {
                            Opcode::Load { .. } => instruction.operands[0],
                            Opcode::Store { .. } => instruction.operands[1],
                            _ => return false,
                        };
                        if !se.is_value_scevable(cx, address) {
                            return false;
                        }
                        let at = se.get_scev(cx, address);
                        let offset = se.get_minus_scev(cx, Use::of(at), Use::of(ar), 0, 0);
                        matches!(se.node(offset).kind, Kind::Constant(_))
                    },
                ),
        )
}

/// Whether the recurrence phi `counter` is read only as addresses: besides its
/// increment and the exit test `cond`, by `getelementptr`s that are only the
/// addresses of loads and stores. A counter read so dies once the loop's
/// addresses are made from other recurrences.
pub(crate) fn read_only_as_addresses(
    function: &Function,
    counter: InstId,
    latch: BlockId,
    cond: Operand,
) -> bool {
    let Some((inc, _)) = arms(function, counter).into_iter().find(|(_, from)| *from == latch) else { return false };
    let (Some(phi), Operand::Value(inc_value)) = (function.instruction(counter).result, inc) else { return false };
    let (cond, inc_inst) = (def_of(function, cond), def_of(function, inc));
    let address_only = |gep: InstId| {
        matches!(function.instruction(gep).opcode, Opcode::GetElementPtr { .. })
            && function.instruction(gep).result.is_some_and(|value| {
                function
                    .users(value)
                    .iter()
                    .all(
                        |one| {
                            let user = function.instruction(one.user);
                            match user.opcode {
                                Opcode::Load { .. } => one.index == 0,
                                Opcode::Store { .. } => one.index == 1,
                                _ => false,
                            }
                        },
                    )
            })
    };
    function.users(phi).iter().all(|one| Some(one.user) == cond || Some(one.user) == inc_inst || address_only(one.user))
        && function.users(inc_value).iter().all(|one| Some(one.user) == cond || one.user == counter)
}

// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/LoopUtils.cpp#L862
/// `getLoopEstimatedTripCount` (DEVIATE LTF1): from the latch branch's
/// weights, `divideNearest(loop, exit) + 1`.
fn estimated_trip_count(
    context: &Context,
    outer: &Outer,
    declared: &Declared,
    function: &Function,
    l: &Loop,
    latch: BlockId,
) -> Option<u32> {
    let (branch, _) = branch_of(function, latch)?;
    let (Operand::Block(first), Operand::Block(second)) =
        (function.instruction(branch).operands[1], function.instruction(branch).operands[2])
    else {
        return None;
    };
    // The loop must have an exit through this branch.
    if l.contains(first) == l.contains(second) {
        return None;
    }
    let (mut loop_weight, mut exit_weight) =
        crate::profswap::weights_of(context, &outer.metadata, declared, function, branch)?;
    if l.contains(second) {
        std::mem::swap(&mut loop_weight, &mut exit_weight);
    }
    if exit_weight == 0 {
        return None;
    }
    // Estimated exit count is a ratio of the loop weight by the weight of the
    // edge exiting the loop, rounded to nearest.
    let exit_count = loop_weight.saturating_add(exit_weight / 2) / exit_weight;
    // When ExitCount + 1 would wrap in unsigned, saturate at UINT_MAX.
    Some(u32::try_from(exit_count).ok().and_then(|count| count.checked_add(1)).unwrap_or(u32::MAX))
}

// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/LoopTermFold.cpp#L229
/// `RunTermFold`: the latch tests the found phi's increment against its final
/// value, expanded in the preheader.
#[allow(clippy::too_many_arguments)]
fn run_term_fold(
    context: &mut Context,
    function: &mut Function,
    declared: &mut Declared,
    outer: &Outer,
    se: &mut ScalarEvolution,
    env: &Env,
    rewriter: &mut Expander,
    header: BlockId,
    fold: &Fold,
) {
    let (preheader, latch) = {
        let cx = env.cx(&*context, &*function);
        let l = cx.loops.get_loop_for(header).expect("a loop");
        (l.get_loop_preheader(function).expect("a preheader"), l.get_loop_latch(function).expect("a latch"))
    };
    let loop_value = arms(function, fold.help).into_iter().find(|(_, from)| *from == latch).expect("a latch case").0;
    // See comment in canFoldTermCondOfLoop on why this is sufficient.
    if fold.must_drop_poison
        && let Some(inc) = def_of(function, loop_value)
    {
        crate::local::drop_poison_generating_flags(context, function, inc);
    }
    // Create new terminating value at loop preheader.
    rewriter.set_insert_point(function.terminator(preheader).expect("a terminator"));
    let term_value = rewriter.expand_code_for(env, context, declared, function, se, fold.term_value, Some(fold.ty));
    // Create new terminating condition at loop latch.
    let (branch, old_cond) = branch_of(function, latch).expect("a conditional branch");
    let old_cond = def_of(function, old_cond).expect("an icmp");
    let i1 = context.types.int(1);
    let new_cond = function.create_instruction(
        Opcode::ICmp(IntPredicate::Eq),
        i1,
        vec![loop_value, term_value],
        Flags::default(),
        Some("lsr_fold_term_cond.replaced_term_cond"),
    );
    function.insert(new_cond, Position::Before(branch)).expect("a placed branch");
    let new_value = Operand::Value(function.instruction(new_cond).result.expect("a compare value"));
    // Swap successors to exit loop body if IV equals to new TermValue.
    if function.instruction(branch).operands[1] == Operand::Block(header) {
        crate::profswap::swap_arms(context, &outer.metadata, declared, function, branch);
    }
    function.set_operand(branch, 0, new_value);
    function.erase(old_cond).expect("the old compare");
    // `DeleteDeadPHIs`: the phis nothing reads any more, those of a cycle
    // included.
    let phis: Vec<_> = function
        .iter_block(header)
        .take_while(|&inst| function.instruction(inst).opcode == Opcode::Phi)
        .filter_map(|inst| function.instruction(inst).result)
        .collect();
    crate::dead::dead_from(context, outer.callees(), function, phis);
}

#[cfg(test)]
#[path = "looptermfold_tests.rs"]
mod tests;
