//! Branch folding over [`MFunction`]: a block that only jumps is skipped, a
//! branch to the next block is dropped, a conditional branch over a jump is
//! reversed, and a block that cannot fall through moves next to the branch to
//! it. Translated from `BranchFolder::OptimizeBlock` and `OptimizeBranches` in
//! [BranchFolding.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/BranchFolding.cpp).
//!
//! ```text
//!  before                      after
//!  b0: cmp; bgt b2             b0: cmp; ble b3
//!      bra b3                  b2: sub
//!  b2: sub; bra b4             b3: ...
//!  b4: bra b1
//! ```
//!
//! Runs after allocation and phi elimination: blocks have no phis and the
//! copies the allocation made no-ops are gone ([`remove_identity_copies`]).
//!
//! With the allocation ([`branch_fold_hoisting`]) it also runs
//! `HoistCommonCodeInSuccs`: the instructions both ways of a conditional
//! branch begin with run ahead of it.
//!
//! DEVIATE: tail calls, EH pads, jump tables and debug instructions are not
//! translated; `TailMergeBlocks` is [`crate::tailmerge`]. Exit: the neutral-LIR
//! task, where `llrm-codegen`'s port takes over.
//! DEVIATE: `HoistCommonCodeInSuccs` knows no `dead` marks, so an instruction
//! that defines a register the compare or branch also defines is not hoisted
//! (the pin hoists it where the def is dead), and flags are dead at a block's
//! end ([`crate::sink`] assumes the same). Exit: the neutral-LIR task.
//! DEVIATE: an empty block that is dead is removed when its last referencing
//! branch is rewritten, and block numbers for the reordering test are the
//! layout indices when the sweep began, as `RenumberBlocks` leaves them.

use llrm_lir::registers::RegId;
use llrm_support::hash::{HashMap, HashSet};

use crate::graph::{Graph, Layout};
use crate::mfunc::{Inst, Kind, MFunction, Operand, Reg};
use crate::regalloc::{Assignment, Target};
use crate::sink::{Jump, flags_live_after, safe_to_move};

/// `analyzeBranch`: where a block's terminators go.
#[derive(Clone, Debug)]
pub(crate) struct Branches {
    pub(crate) taken: Option<u32>,
    pub(crate) other: Option<u32>,
    pub(crate) cond: Option<Inst>,
}

fn target(inst: &Inst) -> Option<u32> {
    inst.operands
        .iter()
        .find_map(
            |operand| match operand {
                Operand::Block(id) => Some(*id),
                _ => None,
            },
        )
}

/// A jump through a table names every block of it: `analyzeBranch` knows no
/// such terminator.
pub(crate) fn names_many(inst: &Inst) -> bool {
    inst.operands.iter().filter(|operand| matches!(operand, Operand::Block(_))).count() > 1
}

/// Whether a terminator names block `id` anywhere in its operands.
fn names(
    inst: &Inst,
    id: u32,
) -> bool {
    inst.terminator && inst.operands.iter().any(|operand| *operand == Operand::Block(id))
}

thread_local! {
    /// Instructions the predecessor scans looked at since the last
    /// [`take_scanned`].
    static SCANNED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The instructions the predecessor scans of branch folding looked at on this
/// thread since the last call.
pub fn take_scanned() -> usize {
    SCANNED.with(|one| one.replace(0))
}

/// `MachineBasicBlock::terminators`: the run of terminators at a block's end,
/// found from the back (the pin's verifier allows nothing but terminators after
/// the first one).
fn terminators(insts: &[Inst]) -> &[Inst] {
    let first = insts.iter().rposition(|inst| !inst.terminator).map_or(0, |last| last + 1);
    SCANNED.with(|one| one.set(one.get() + insts.len() - first + 1));
    &insts[first..]
}

fn is_jump(inst: &Inst) -> bool {
    inst.terminator && inst.barrier && target(inst).is_some() && !names_many(inst)
}

fn is_conditional(inst: &Inst) -> bool {
    inst.terminator && !inst.barrier && target(inst).is_some() && !names_many(inst)
}

fn same_branch(
    one: &Inst,
    other: &Inst,
) -> bool {
    one.kind == other.kind && one.operands == other.operands
}

/// `TargetInstrInfo::analyzeBranch`; `None` for a terminator it does not know
/// (a return).
pub(crate) fn analyze<C>(
    function: &MFunction<C>,
    at: usize,
) -> Option<Branches> {
    let insts = &function.blocks[at].insts;
    let first = insts.iter().rposition(|inst| !inst.terminator).map_or(0, |last| last + 1);
    // The pin's MachineVerifier: "Non-terminator instruction after the first
    // terminator". `analyzeBranch` reads only the run at the end, so
    // a branch followed by an instruction is invisible and the block after it
    // would be merged while the branch still names it.
    assert!(
        !insts[..first].iter().any(|inst| inst.terminator),
        "block {} of {}: non-terminator after a terminator (an instruction placed after the block's branch): {:?}",
        function.blocks[at].id,
        function.name,
        insts.iter().map(|inst| (&inst.kind, inst.terminator)).collect::<Vec<_>>(),
    );
    match &insts[first..] {
        [] => Some(Branches { taken: None, other: None, cond: None }),
        [one] if is_jump(one) => Some(Branches { taken: target(one), other: None, cond: None }),
        [one] if is_conditional(one) => Some(Branches { taken: target(one), other: None, cond: Some(one.clone()) }),
        [cond, jump] if is_conditional(cond) && is_jump(jump) => {
            Some(Branches { taken: target(cond), other: target(jump), cond: Some(cond.clone()) })
        }
        _ => None,
    }
}

/// `removeBranch`.
pub(crate) fn remove_branch<C>(
    function: &mut MFunction<C>,
    at: usize,
) {
    let insts = &mut function.blocks[at].insts;
    while insts.last().is_some_and(|inst| inst.terminator && target(inst).is_some() && !names_many(inst)) {
        insts.pop();
    }
}

fn retarget(
    inst: &Inst,
    block: u32,
) -> Inst {
    let mut inst = inst.clone();
    for operand in &mut inst.operands {
        if matches!(operand, Operand::Block(_)) {
            *operand = Operand::Block(block);
        }
    }
    inst
}

/// `insertBranch`: `cond` to `taken` and a jump to `other`, or a jump to
/// `taken`.
pub(crate) fn insert_branch<C, J: Jump>(
    function: &mut MFunction<C>,
    at: usize,
    taken: u32,
    other: Option<u32>,
    cond: Option<&Inst>,
) {
    let insts = &mut function.blocks[at].insts;
    match cond {
        None => insts.push(jump_to::<J>(taken)),
        Some(cond) => {
            insts.push(retarget(cond, taken));
            if let Some(other) = other {
                insts.push(jump_to::<J>(other));
            }
        }
    }
}

fn jump_to<J: Jump>(block: u32) -> Inst {
    let mut inst = J::jump(block);
    inst.terminator = true;
    inst.barrier = true;
    inst
}

fn position<C>(
    function: &MFunction<C>,
    id: u32,
) -> usize {
    function.blocks.iter().position(|block| block.id == id).expect("a block that exists")
}

/// `MachineBasicBlock::hasAddressTaken`: a table or a `goto *` reaches the
/// block by its symbol, so the fold keeps it where it is and as it is.
fn address_taken<C>(
    function: &MFunction<C>,
    id: u32,
) -> bool {
    function.address_symbols.iter().any(|(block, _)| *block == id)
}

/// `MachineBasicBlock::canFallThrough`: control can run off the end into the
/// next block, or a branch names the next block ("it can obviously reach, even
/// though the branch should get folded to fall through implicitly").
fn can_fall_through<C>(
    function: &MFunction<C>,
    at: usize,
) -> bool {
    let Some(next) = function.blocks.get(at + 1) else { return false };
    !function.blocks[at].insts.last().is_some_and(|last| last.barrier)
        || analyze(function, at)
            .is_some_and(|branches| branches.taken == Some(next.id) || branches.other == Some(next.id))
}

/// The blocks that name `id` in a terminator, and the block before it when
/// that falls into it (`predecessors`): the scan the kept lists are checked
/// against in a debug build.
#[cfg(debug_assertions)]
fn scanned_predecessors<C>(
    function: &MFunction<C>,
    id: u32,
) -> Vec<usize> {
    let at = position(function, id);
    (0..function.blocks.len())
        .filter(|&other| {
            let insts = &function.blocks[other].insts;
            // not `terminators`: this check is not the work the count measures
            let first = insts.iter().rposition(|inst| !inst.terminator).map_or(0, |last| last + 1);
            insts[first..].iter().any(|inst| names(inst, id)) || (other + 1 == at && can_fall_through(function, other))
        })
        .collect()
}

/// `isSuccessor`.
fn is_successor<C>(
    function: &MFunction<C>,
    from: usize,
    id: u32,
) -> bool {
    terminators(&function.blocks[from].insts).iter().any(|inst| names(inst, id))
        || (can_fall_through(function, from) && function.blocks[from + 1].id == id)
}

/// `ReplaceUsesOfBlockWith`.
fn replace_uses<C>(
    function: &mut MFunction<C>,
    at: usize,
    old: u32,
    new: u32,
) {
    for inst in function.blocks[at].insts.iter_mut().rev().take_while(|inst| inst.terminator) {
        for operand in &mut inst.operands {
            if matches!(operand, Operand::Block(id) if *id == old) {
                *operand = Operand::Block(new);
            }
        }
    }
}

fn move_to<C>(
    function: &mut MFunction<C>,
    id: u32,
    index: impl FnOnce(&MFunction<C>) -> usize,
) {
    let from = position(function, id);
    let block = function.blocks.remove(from);
    let to = index(function).min(function.blocks.len());
    function.blocks.insert(to, block);
}

/// `IsBetterFallthrough`.
fn better_fallthrough<C>(
    function: &MFunction<C>,
    one: u32,
    other: u32,
) -> bool {
    let (a, b) = (position(function, one), position(function, other));
    let (Some(last_a), Some(last_b)) = (function.blocks[a].insts.last(), function.blocks[b].insts.last()) else {
        return false;
    };
    if is_successor(function, a, other) {
        return true;
    }
    if is_successor(function, b, one) {
        return false;
    }
    last_b.call && !last_a.call
}

enum Step {
    /// `goto ReoptimizeBlock`.
    Again,
    Done(bool),
}

/// The function being folded, and the edges of its blocks, kept as the folds
/// edit it through the methods here (`MachineBasicBlock::predecessors` is kept
/// current by the pin; each query here scanned every block). Any other change
/// through the mutable borrow drops them.
struct Tracked<'a, C> {
    function: &'a mut MFunction<C>,
    graph: std::cell::RefCell<Option<Graph>>,
    layout: std::cell::RefCell<Layout>,
}

/// The edges out of the block at `at`, sorted, without repeats: the blocks its
/// terminators name and the one after it when it can fall into it.
fn edges_of<C>(
    function: &MFunction<C>,
    at: usize,
    out: &mut Vec<u32>,
) {
    out.clear();
    for inst in terminators(&function.blocks[at].insts) {
        if inst.terminator {
            out.extend(inst.operands.iter().filter_map(|operand| match operand {
                Operand::Block(id) => Some(*id),
                _ => None,
            }));
        }
    }
    if can_fall_through(function, at) {
        out.push(function.blocks[at + 1].id);
    }
    out.sort_unstable();
    out.dedup();
}

impl<'a, C> Tracked<'a, C> {
    fn new(function: &'a mut MFunction<C>) -> Self {
        Tracked { function, graph: std::cell::RefCell::new(None), layout: std::cell::RefCell::new(Layout::default()) }
    }

    fn at(
        &self,
        id: u32,
    ) -> usize {
        self.layout.borrow_mut().at(&self.function.blocks, id, || {})
    }

    /// The blocks that name `id` in a terminator, and the block before it when
    /// that falls into it, in layout order (`predecessors`).
    fn predecessors(
        &self,
        id: u32,
    ) -> Vec<usize> {
        let mut cached = self.graph.borrow_mut();
        let graph = cached.get_or_insert_with(|| {
            let function: &MFunction<C> = &*self.function;
            Graph::build(&function.blocks, |at, out| edges_of(function, at, out))
        });
        let mut kept: Vec<usize> = graph.predecessors(id).iter().map(|&from| self.at(from)).collect();
        kept.sort_unstable();
        #[cfg(debug_assertions)]
        assert_eq!(kept, scanned_predecessors(&*self.function, id), "stale predecessors of block {id}");
        kept
    }

    /// The jumps of these blocks changed, or their neighbours in the layout.
    fn relink(
        &mut self,
        ids: &[u32],
    ) {
        let Some(mut graph) = self.graph.get_mut().take() else { return };
        let function: &MFunction<C> = &*self.function;
        let layout = self.layout.get_mut();
        graph.relink(ids, |id| layout.at(&function.blocks, id, || {}), |at, out| edges_of(function, at, out));
        *self.graph.get_mut() = Some(graph);
    }

    fn remove_branch(
        &mut self,
        at: usize,
    ) {
        let id = self.function.blocks[at].id;
        remove_branch(self.function, at);
        self.relink(&[id]);
    }

    fn insert_branch<J: Jump>(
        &mut self,
        at: usize,
        taken: u32,
        other: Option<u32>,
        cond: Option<&Inst>,
    ) {
        let id = self.function.blocks[at].id;
        insert_branch::<C, J>(self.function, at, taken, other, cond);
        self.relink(&[id]);
    }

    fn replace_uses(
        &mut self,
        at: usize,
        old: u32,
        new: u32,
    ) {
        let id = self.function.blocks[at].id;
        replace_uses(self.function, at, old, new);
        self.relink(&[id]);
    }

    /// The block, and the ones whose next block changes: the one before it and
    /// the one before its new place.
    fn move_to(
        &mut self,
        id: u32,
        index: impl FnOnce(&MFunction<C>) -> usize,
    ) {
        let before = position(self.function, id).checked_sub(1).map(|at| self.function.blocks[at].id);
        move_to(self.function, id, index);
        self.layout.get_mut().invalidate();
        let after = position(self.function, id).checked_sub(1).map(|at| self.function.blocks[at].id);
        let ids: Vec<u32> = [before, Some(id), after].into_iter().flatten().collect();
        self.relink(&ids);
    }

    /// The block at `at` is dropped: it reaches no one, and the block before it
    /// falls into the one after it.
    fn remove_block(
        &mut self,
        at: usize,
    ) {
        let before = at.checked_sub(1).map(|at| self.function.blocks[at].id);
        let gone = self.function.blocks.remove(at);
        self.forget(gone.id, before);
    }

    /// The block at `at` ends the block before it (`splice`).
    fn merge_into_previous(
        &mut self,
        at: usize,
    ) {
        let before = self.function.blocks[at - 1].id;
        let gone = self.function.blocks.remove(at);
        let gone_id = gone.id;
        self.function.blocks[at - 1].insts.extend(gone.insts);
        self.forget(gone_id, Some(before));
    }

    fn forget(
        &mut self,
        gone: u32,
        before: Option<u32>,
    ) {
        self.layout.get_mut().invalidate();
        if let Some(graph) = self.graph.get_mut() {
            graph.forget(gone);
        }
        if let Some(before) = before {
            self.relink(&[before]);
        }
    }
}

impl<C> std::ops::Deref for Tracked<'_, C> {
    type Target = MFunction<C>;

    fn deref(&self) -> &MFunction<C> {
        self.function
    }
}

impl<C> std::ops::DerefMut for Tracked<'_, C> {
    fn deref_mut(&mut self) -> &mut MFunction<C> {
        *self.graph.get_mut() = None;
        self.layout.get_mut().invalidate();
        self.function
    }
}

struct Folder<'a, C, J> {
    function: Tracked<'a, C>,
    /// Where the registers are, for `HoistCommonCodeInSuccs`.
    assignment: Option<&'a Assignment>,
    /// `getNumber` of each block, by id, as the sweep began.
    number: HashMap<u32, usize>,
    /// The loops tail merging may join with others.
    crossing: crate::tailmerge::Crossing<'a>,
    /// Block frequencies by id that tail merging keeps current.
    frequencies: Option<&'a mut HashMap<u32, f64>>,
    /// Whether a call area stays in the block that opens it
    /// ([`Jump::call_area`]).
    keep_areas: bool,
    jump: std::marker::PhantomData<J>,
}

impl<C, J: Jump> Folder<'_, C, J> {
    /// `OptimizeBlock`.
    fn optimize_block(
        &mut self,
        id: u32,
    ) -> Step {
        let at = position(&self.function, id);
        let fall_through = (at + 1 < self.function.blocks.len()).then(|| self.function.blocks[at + 1].id);
        let current = analyze(&self.function, at);

        if self.function.blocks[at].insts.is_empty() && !address_taken(&self.function, id) {
            let preds = self.function.predecessors(id);
            if preds.is_empty() {
                return Step::Done(false);
            }
            let Some(next) = fall_through else { return Step::Done(false) };
            for pred in preds {
                self.function.replace_uses(pred, id, next);
            }
            // nothing names it now, and what fell into it falls into `next`
            self.function.remove_block(at);
            return Step::Done(true);
        }

        let prev = at - 1;
        let prior = analyze(&self.function, prev);
        if let Some(prior) = &prior {
            if let (Some(taken), Some(other)) = (prior.taken, prior.other) {
                if taken == other {
                    self.function.remove_branch(prev);
                    if taken != id {
                        self.function.insert_branch::<J>(prev, taken, None, None);
                    }
                    return Step::Again;
                }
            }
            if prior.cond.is_none()
                && prior.taken.is_none()
                && self.function.predecessors(id).len() == 1
                && prior_successors(&self.function, prev) == 1
                && is_successor(&self.function, prev, id)
                && !address_taken(&self.function, id)
            {
                self.function.merge_into_previous(at);
                return Step::Done(true);
            }
            if prior.taken == Some(id) && prior.other.is_none() {
                self.function.remove_branch(prev);
                return Step::Again;
            }
            if prior.other == Some(id) {
                self.function.remove_branch(prev);
                self.function.insert_branch::<J>(prev, prior.taken.unwrap(), None, prior.cond.as_ref());
                return Step::Again;
            }
            if prior.taken == Some(id) {
                if let Some(reversed) = prior.cond.as_ref().and_then(|cond| J::reverse(cond)) {
                    self.function.remove_branch(prev);
                    self.function.insert_branch::<J>(prev, prior.other.unwrap(), None, Some(&reversed));
                    return Step::Again;
                }
            }
            if self.function.blocks[at].insts.len() == 1
                && can_fall_through(&self.function, prev)
                && current.as_ref().is_some_and(|cur| {
                    cur.taken.is_some()
                        && cur.taken == prior.taken
                        && cur.cond.as_ref().zip(prior.cond.as_ref()).is_some_and(|(a, b)| same_branch(a, b))
                })
            {
                self.function.remove_branch(prev);
                return Step::Again;
            }
            if self.function.blocks[at].insts.last().is_some_and(|last| last.barrier)
                && !is_branching(&self.function, at)
                && prior.cond.is_some()
                && prior.other.is_none()
                && prior.taken == fall_through
            {
                let mut transform = true;
                if at + 2 == self.function.blocks.len() && !better_fallthrough(&self.function, prior.taken.unwrap(), id)
                {
                    transform = false;
                }
                if transform {
                    if let Some(reversed) = prior.cond.as_ref().and_then(|cond| J::reverse(cond)) {
                        self.function.remove_branch(prev);
                        self.function.insert_branch::<J>(prev, id, None, Some(&reversed));
                        self.function.move_to(id, |function| function.blocks.len());
                        return Step::Done(true);
                    }
                }
            }
        }

        if let Some(cur) = &current {
            if let (Some(taken), Some(other)) = (cur.taken, cur.other) {
                if other == id && taken != id {
                    if let Some(reversed) = cur.cond.as_ref().and_then(|cond| J::reverse(cond)) {
                        self.function.remove_branch(at);
                        self.function.insert_branch::<J>(at, other, Some(taken), Some(&reversed));
                        return Step::Again;
                    }
                }
            }
            if let (Some(taken), None, None) = (cur.taken, cur.other, cur.cond.as_ref()) {
                if self.function.blocks[at]
                    .insts
                    .first()
                    .is_some_and(|first| first.terminator && target(first).is_some() && !names_many(first))
                    && taken != id
                    && !address_taken(&self.function, id)
                {
                    self.function.remove_branch(at);
                    let prev_falls = can_fall_through(&self.function, prev);
                    if !prev_falls || prior.is_some() || !is_successor(&self.function, prev, id) {
                        if prev_falls
                            && is_successor(&self.function, prev, id)
                            && let Some(prior) = &prior
                            && prior.taken != Some(id)
                            && prior.other != Some(id)
                        {
                            let (new_taken, new_other) = match prior.taken {
                                None => (id, None),
                                Some(taken) => (taken, Some(id)),
                            };
                            self.function.remove_branch(prev);
                            self.function.insert_branch::<J>(prev, new_taken, new_other, prior.cond.as_ref());
                        }
                        let mut changed = false;
                        let mut to_self = false;
                        for pred in self.function.predecessors(id) {
                            if self.function.blocks[pred].id == id {
                                to_self = true;
                                continue;
                            }
                            changed = true;
                            self.function.replace_uses(pred, id, taken);
                            if let Some(after) = analyze(&self.function, pred) {
                                if after.taken.is_some() && after.taken == after.other {
                                    self.function.remove_branch(pred);
                                    self.function.insert_branch::<J>(pred, after.taken.unwrap(), None, None);
                                }
                            }
                        }
                        if changed && !to_self {
                            return Step::Done(true);
                        }
                    }
                    self.function.insert_branch::<J>(at, taken, None, None);
                }
            }
        }

        if !can_fall_through(&self.function, prev) {
            let current_falls = can_fall_through(&self.function, at);
            let here = *self.number.get(&id).unwrap_or(&at);
            for pred in self.function.predecessors(id) {
                let Some(branches) = analyze(&self.function, pred) else { continue };
                let pred_id = self.function.blocks[pred].id;
                let pred_number = *self.number.get(&pred_id).unwrap_or(&pred);
                if pred_id != id
                    && !can_fall_through(&self.function, pred)
                    && (branches.taken == Some(id) || branches.other == Some(id))
                    && (!current_falls || current.as_ref().is_none_or(|cur| cur.taken.is_none() || cur.other.is_none()))
                    && (!current_falls || here >= pred_number)
                {
                    if current_falls {
                        let next = self.function.blocks[at + 1].id;
                        self.function.insert_branch::<J>(at, next, None, None);
                    }
                    self.function.move_to(id, |function| position(function, pred_id) + 1);
                    return Step::Again;
                }
            }
            if !current_falls {
                if let Some(cur) = &current {
                    // `SuccBB = CurFBB ? CurFBB : CurTBB`: the block it jumps
                    // to, else the one it branches to;
                    // trying both moved it back and forth forever
                    if let Some(succ) = cur.other.or(cur.taken) {
                        let succ_at = position(&self.function, succ);
                        if succ != id
                            && succ_at > 0
                            && self.function.blocks[succ_at - 1].id != id
                            && !can_fall_through(&self.function, succ_at - 1)
                        {
                            self.function.move_to(id, |function| position(function, succ));
                            return Step::Again;
                        }
                    }
                }
                if let Some(next) = fall_through
                    && analyze(&self.function, prev).is_some()
                    && is_successor(&self.function, prev, next)
                {
                    self.function.move_to(id, |function| function.blocks.len());
                    return Step::Done(true);
                }
            }
        }
        Step::Done(false)
    }

    /// `OptimizeBranches`.
    fn optimize_branches(&mut self) -> bool {
        self.number = self.function.blocks.iter().enumerate().map(|(at, block)| (block.id, at)).collect();
        let mut changed = false;
        let mut at = 1;
        while at < self.function.blocks.len() {
            let id = self.function.blocks[at].id;
            let next = self.function.blocks.get(at + 1).map(|block| block.id);
            loop {
                match self.optimize_block(id) {
                    Step::Again => changed = true,
                    Step::Done(done) => {
                        changed |= done;
                        break;
                    }
                }
            }
            // dead: nothing branches to it and nothing falls into it
            if let Some(now) = self.function.blocks.iter().position(|block| block.id == id) {
                if now > 0 && self.function.predecessors(id).is_empty() && !address_taken(&self.function, id) {
                    self.function.remove_block(now);
                    changed = true;
                }
            }
            at = match next.and_then(|next| self.function.blocks.iter().position(|block| block.id == next)) {
                Some(next) => next,
                None => break,
            };
        }
        changed
    }
}

/// The successors of a block that ends in no branch: only the next one.
fn prior_successors<C>(
    function: &MFunction<C>,
    at: usize,
) -> usize {
    let mut seen: Vec<u32> =
        function.blocks[at].insts.iter().filter(|inst| inst.terminator).filter_map(target).collect();
    if can_fall_through(function, at) {
        seen.push(function.blocks[at + 1].id);
    }
    seen.sort_unstable();
    seen.dedup();
    seen.len()
}

/// Whether the block ends in a jump or a conditional branch.
fn is_branching<C>(
    function: &MFunction<C>,
    at: usize,
) -> bool {
    function.blocks[at].insts.last().is_some_and(|last| last.terminator && target(last).is_some() && !names_many(last))
}

/// A register or the status flags, as an instruction reads or writes them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Place {
    Root(RegId),
    Flags,
}

/// What an instruction reads and writes.
#[derive(Default)]
struct Effects {
    uses: Vec<Place>,
    defs: Vec<Place>,
}

impl Effects {
    fn of<T: Target>(
        inst: &Inst,
        assignment: &Assignment,
    ) -> Effects {
        let mut effects = Effects::default();
        for operand in &inst.operands {
            match operand {
                Operand::Def(reg) => effects.defs.push(Place::Root(T::root(resolve(*reg, assignment)))),
                Operand::Use(reg) => effects.uses.push(Place::Root(T::root(resolve(*reg, assignment)))),
                _ => {}
            }
        }
        let copy_sets_flags = match inst.operands[..] {
            [Operand::Def(to), Operand::Use(from)] if inst.kind == Kind::Copy => {
                T::copy_sets_flags(T::root(resolve(to, assignment)), T::root(resolve(from, assignment)))
            }
            _ => false,
        };
        if inst.sets_flags() || copy_sets_flags {
            effects.defs.push(Place::Flags);
        }
        if inst.reads_flags() {
            effects.uses.push(Place::Flags);
        }
        effects
    }
}

pub(crate) fn resolve(
    reg: Reg,
    assignment: &Assignment,
) -> RegId {
    match reg {
        Reg::Virt(v) => assignment.0[v as usize],
        Reg::Phys(id) => id,
    }
}

/// `set` holds `place` or a register sharing storage with it.
fn touches<T: Target>(
    set: &[Place],
    place: Place,
) -> bool {
    set.iter().any(|one| match (one, place) {
        (Place::Root(a), Place::Root(b)) => *a == b || T::overlaps(*a, b),
        (Place::Flags, Place::Flags) => true,
        _ => false,
    })
}

/// `isIdenticalTo`: the same instruction on the same registers, as allocated.
pub(crate) fn identical(
    one: &Inst,
    other: &Inst,
    assignment: &Assignment,
) -> bool {
    one.kind == other.kind
        && one.sets_flags() == other.sets_flags()
        && one.reads_flags() == other.reads_flags()
        && one.operands.len() == other.operands.len()
        && one.operands.iter().zip(&other.operands).all(|pair| match pair {
            (Operand::Def(a), Operand::Def(b)) | (Operand::Use(a), Operand::Use(b)) => {
                resolve(*a, assignment) == resolve(*b, assignment)
            }
            (a, b) => a == b,
        })
}

impl<C, T: Target<Class = C> + Jump> Folder<'_, C, T> {
    /// `findHoistingInsertPosAndDeps`: where the common instructions go, and
    /// what the instructions from there to the end of the block read and
    /// write. The first terminator, or the instruction before it where that
    /// sets what the terminator reads (the compare of a branch). `None` where
    /// the pin returns `MBB->end()`.
    fn hoisting_position(
        &self,
        at: usize,
        assignment: &Assignment,
    ) -> Option<(usize, Effects)> {
        let insts = &self.function.blocks[at].insts;
        let loc = insts.iter().rposition(|inst| !inst.terminator).map_or(0, |last| last + 1);
        let mut effects = Effects::of::<T>(&insts[loc], assignment);
        if !effects.defs.is_empty() {
            // a terminator that writes a register: the pin looks for `dead`
            return None;
        }
        if effects.uses.is_empty() || loc == 0 {
            return Some((loc, effects));
        }
        let previous = &insts[loc - 1];
        if previous.call {
            return Some((loc, effects));
        }
        let before = Effects::of::<T>(previous, assignment);
        if !before.defs.iter().any(|place| touches::<T>(&effects.uses, *place)) {
            return Some((loc, effects));
        }
        if !safe_to_move(&self.function.fixed, previous, &mut true) {
            return None;
        }
        effects.uses.retain(|used| !before.defs.iter().any(|place| touches::<T>(&[*place], *used)));
        effects.uses.extend(before.uses);
        effects.defs.extend(before.defs);
        Some((loc - 1, effects))
    }

    /// HC1: moves the instruction of `two` (else of `one`) identical to the
    /// other block's instruction at `run` up to `run`, past instructions that
    /// neither read what it writes, write what it reads or writes, nor touch
    /// the flags (the moved instruction touches no memory), within
    /// [`Target::hoist_window`]. Whether it moved.
    fn bring_twin_up(
        &mut self,
        one: usize,
        two: usize,
        run: usize,
        assignment: &Assignment,
    ) -> bool {
        for (keep, move_in) in [(one, two), (two, one)] {
            let Some(head) = self.function.blocks[keep].insts.get(run) else { continue };
            if head.terminator
                || head.call
                || !safe_to_move(&self.function.fixed, head, &mut true)
                || head.may_load
                || head.may_store
            {
                continue;
            }
            let own = Effects::of::<T>(head, assignment);
            let insts = &self.function.blocks[move_in].insts;
            let end = insts.len().min(run + 1 + T::hoist_window());
            let mut twin = None;
            // an instruction that sets the flags is passed only where nothing
            // reads what the twin set
            let mut crossed_flags = false;
            for at in run..end {
                let inst = &insts[at];
                if identical(head, inst, assignment) {
                    twin = Some(at).filter(|&at| !(crossed_flags && flags_live_after(insts, at)));
                    break;
                }
                let theirs = Effects::of::<T>(inst, assignment);
                // a copy that becomes a `move` sets them too
                let sets_flags = theirs.defs.contains(&Place::Flags);
                let apart = !inst.terminator
                    && !inst.call
                    && !inst.barrier
                    && !inst.side_effects
                    && !inst.reads_flags()
                    && !(sets_flags && head.reads_flags())
                    && theirs.defs.iter().all(|place| {
                        *place == Place::Flags || !touches::<T>(&own.uses, *place) && !touches::<T>(&own.defs, *place)
                    })
                    && theirs.uses.iter().all(|place| !touches::<T>(&own.defs, *place));
                if !apart {
                    break;
                }
                crossed_flags |= sets_flags;
            }
            if let Some(at) = twin.filter(|&at| at > run) {
                let inst = self.function.blocks[move_in].insts.remove(at);
                self.function.blocks[move_in].insts.insert(run, inst);
                return true;
            }
        }
        false
    }

    /// `HoistCommonCodeInSuccs`.
    fn hoist_common(
        &mut self,
        at: usize,
        assignment: &Assignment,
    ) -> bool {
        let Some((loc, run, one, two)) = self.hoist_plan(at, assignment, false) else { return false };
        let hoisted: Vec<Inst> = self.function.blocks[one].insts.drain(..run).collect();
        self.function.blocks[two].insts.drain(..run);
        self.function.blocks[at].insts.splice(loc..loc, hoisted);
        true
    }

    /// What `HoistCommonCodeInSuccs` would move out of the two ways of block
    /// `at`'s conditional branch: where it goes, how many instructions, and the
    /// two blocks' positions.
    ///
    /// Lining a twin up (`bring_twin_up`) reorders the arms; with `dry` the
    /// arms are put back, so only the plan is left.
    fn hoist_plan(
        &mut self,
        at: usize,
        assignment: &Assignment,
        dry: bool,
    ) -> Option<(usize, usize, usize, usize)> {
        let branches = analyze(&self.function, at)?;
        let (Some(taken), Some(_)) = (branches.taken, &branches.cond) else { return None };
        let other =
            branches.other.or_else(|| can_fall_through(&self.function, at).then(|| self.function.blocks[at + 1].id))?;
        if taken == other || taken == self.function.blocks[at].id || other == self.function.blocks[at].id {
            return None;
        }
        // only this block enters either: an obvious win
        if self.function.predecessors(taken).len() > 1 || self.function.predecessors(other).len() > 1 {
            return None;
        }
        let (loc, effects) = self.hoisting_position(at, assignment)?;
        let (one, two) = (position(&self.function, taken), position(&self.function, other));
        let saved = dry.then(|| (self.function.blocks[one].insts.clone(), self.function.blocks[two].insts.clone()));
        let mut lined_up = false;
        let mut run = 0;
        loop {
            let same = {
                let (first, second) = (&self.function.blocks[one].insts, &self.function.blocks[two].insts);
                let (Some(head), Some(tail)) = (first.get(run), second.get(run)) else { break };
                identical(head, tail, assignment)
                    && safe_to_move(&self.function.fixed, head, &mut true)
                    && !(self.keep_areas && T::call_area(head).is_some())
            };
            if !same {
                // HC1: the twin of one head may sit a few independent
                // instructions down the other block
                if T::hoist_window() > 0 && self.bring_twin_up(one, two, run, assignment) {
                    lined_up = true;
                    continue;
                }
                break;
            }
            let (first, second) = (&self.function.blocks[one].insts, &self.function.blocks[two].insts);
            let head = &first[run];
            let own = Effects::of::<T>(head, assignment);
            let defs_flags = own.defs.contains(&Place::Flags);
            // the flags it sets are nobody's: the compare sets them again
            let flags_dead = !defs_flags || (!flags_live_after(first, run) && !flags_live_after(second, run));
            let safe = own.defs.iter().all(|place| {
                !touches::<T>(&effects.uses, *place)
                    && (*place == Place::Flags || !touches::<T>(&effects.defs, *place))
                    && !matches!(place, Place::Root(root) if T::reserved(*root))
            }) && own.uses.iter().all(|place| !touches::<T>(&effects.defs, *place))
                && flags_dead;
            if !safe {
                break;
            }
            run += 1;
        }
        if let (true, Some((first, second))) = (lined_up, saved) {
            self.function.blocks[one].insts = first;
            self.function.blocks[two].insts = second;
        }
        (run > 0).then_some((loc, run, one, two))
    }

    /// `HoistCommonCode`.
    fn hoist_common_code(&mut self) -> bool {
        let Some(assignment) = self.assignment else { return false };
        let mut changed = false;
        for at in 0..self.function.blocks.len() {
            changed |= self.hoist_common(at, assignment);
        }
        changed
    }
}

/// `BranchFolder::OptimizeFunction` without tail merging or hoisting: true
/// when anything changed.
pub fn branch_fold<T: Target + Jump>(function: &mut MFunction<T::Class>) -> bool {
    fold::<T>(function, None, crate::tailmerge::Crossing::Never, None, false)
}

/// [`branch_fold`] with `HoistCommonCodeInSuccs`, which needs to know which
/// register each virtual register is.
pub fn branch_fold_hoisting<T: Target + Jump>(
    function: &mut MFunction<T::Class>,
    assignment: &Assignment,
) -> bool {
    fold::<T>(function, Some(assignment), crate::tailmerge::Crossing::Never, None, false)
}

/// For each block of `at`: whether `HoistCommonCodeInSuccs` would move the
/// instructions both ways of its branch begin with, as [`branch_fold_hoisting`]
/// runs it. A pass that shapes those instructions before the fold asks it. The
/// function is left as it was; one folder serves every question.
pub fn hoists_common<T: Target + Jump>(
    function: &mut MFunction<T::Class>,
    assignment: &Assignment,
    at: &[usize],
) -> Vec<bool> {
    let mut folder = Folder::<T::Class, T> {
        function: Tracked::new(function),
        assignment: Some(assignment),
        number: HashMap::default(),
        crossing: crate::tailmerge::Crossing::Never,
        frequencies: None,
        keep_areas: false,
        jump: std::marker::PhantomData,
    };
    at.iter().map(|&at| folder.hoist_plan(at, assignment, true).is_some()).collect()
}

/// [`branch_fold_hoisting`] whose tail merging leaves a call's arguments with
/// their call: a tail does not close a call area it did not open, so the
/// arguments can be pushed where the call is made and the closing code shared
/// after (gcc's `-fcrossjumping` runs on the pushed code).
pub fn branch_fold_hoisting_keeping_call_areas<T: Target + Jump>(
    function: &mut MFunction<T::Class>,
    assignment: &Assignment,
) -> bool {
    fold::<T>(function, Some(assignment), crate::tailmerge::Crossing::Never, None, true)
}

/// [`branch_fold_hoisting`] whose tail merging also joins blocks of different
/// loops ([`crate::tailmerge::merge_tails_across_loops`]). `frequencies`, by
/// block id, is kept current as blocks split and merge.
pub fn branch_fold_hoisting_across_loops<T: Target + Jump>(
    function: &mut MFunction<T::Class>,
    assignment: &Assignment,
    frequencies: &mut HashMap<u32, f64>,
) -> bool {
    fold::<T>(function, Some(assignment), crate::tailmerge::Crossing::Always, Some(frequencies), false)
}

/// [`branch_fold_hoisting`] whose tail merging joins the blocks of the named
/// loops with others ([`crate::tailmerge::Crossing::Loops`]).
pub fn branch_fold_hoisting_across_hot_loops<T: Target + Jump>(
    function: &mut MFunction<T::Class>,
    assignment: &Assignment,
    hot: &HashSet<u32>,
    frequencies: &mut HashMap<u32, f64>,
) -> bool {
    fold::<T>(function, Some(assignment), crate::tailmerge::Crossing::Loops(hot), Some(frequencies), false)
}

fn fold<T: Target + Jump>(
    function: &mut MFunction<T::Class>,
    assignment: Option<&Assignment>,
    crossing: crate::tailmerge::Crossing<'_>,
    frequencies: Option<&mut HashMap<u32, f64>>,
    keep_areas: bool,
) -> bool {
    let mut folder = Folder::<T::Class, T> {
        function: Tracked::new(function),
        assignment,
        number: HashMap::default(),
        crossing,
        frequencies,
        keep_areas,
        jump: std::marker::PhantomData,
    };
    let mut ever = false;
    loop {
        let mut changed = crate::tailmerge::merge_tails_crossing::<T, _>(
            &mut folder.function,
            folder.assignment,
            folder.crossing,
            folder.frequencies.as_deref_mut(),
            keep_areas,
        );
        changed |= folder.optimize_branches();
        changed |= folder.hoist_common_code();
        if !changed {
            break;
        }
        ever = true;
    }
    ever
}

/// Drops the copies the allocation gave one register, as the pin's copy
/// elimination after allocation does, so a block that only held them is empty.
pub fn remove_identity_copies<T: Target>(
    function: &mut MFunction<T::Class>,
    assignment: &Assignment,
) {
    use crate::mfunc::{Kind, Reg};
    let root = |reg: Reg| match reg {
        Reg::Virt(v) => T::root(assignment.0[v as usize]),
        Reg::Phys(id) => T::root(id),
    };
    for block in &mut function.blocks {
        block
            .insts
            .retain(
                |inst| {
                    if inst.kind != Kind::Copy {
                        return true;
                    }
                    let [Operand::Def(dst), Operand::Use(src)] = inst.operands[..] else { return true };
                    root(dst) != root(src)
                },
            );
    }
}

/// `MachineCopyPropagation`'s elimination of spurious copies: a copy back
/// into the register another copy filled from it, with neither written
/// since, changes nothing (`%d1 = COPY %d0; %d0 = COPY %d1`). `wide` says
/// whether a class copies the whole register; a narrower copy leaves the rest
/// of the destination as it was.
///
/// DEVIATE: only this case of the pass (no forwarding of uses), and a copy
/// that repeats one still in force; within a block, and into the blocks whose
/// only predecessor made it (the pin's pass is block-local). Reason: it is
/// what the allocator leaves behind (phi and two-address copies of one value),
/// and the block a target puts on a critical edge (`split_flag_edges`) repeats
/// the copy its predecessor already made for the other phi (m68k
/// x87_arguments -Os, +4 B). DEVIATE COPY-CARRY (owner greedy-subreg, exit
/// 2027-03-13, row COPY-CARRY): the carry stays. Off, QB 126 .text grows at
/// every level: 6502 +236 B Os, +215 O1, +53 O2, +38 O3; m68k 68000 +166 Os,
/// +384 O1, +508 O2, +472 O3 and 68020 +146 Os, +372 O1, +532 O2, +584 O3.
/// The pass is translated whole (`MachineCopyPropagation`) or the carry
/// stays with these numbers.
pub fn remove_redundant_copies<T: Target>(
    function: &mut MFunction<T::Class>,
    assignment: &Assignment,
    wide: impl Fn(&T::Class) -> bool,
) {
    remove_redundant_copies_between::<T>(function, assignment, wide, |_| false)
}

/// [`remove_redundant_copies`] where a copy into or out of a fixed register
/// (`whole_fixed`) counts too, as an argument register of a call does.
pub fn remove_redundant_copies_between<T: Target>(
    function: &mut MFunction<T::Class>,
    assignment: &Assignment,
    wide: impl Fn(&T::Class) -> bool,
    whole_fixed: impl Fn(llrm_lir::registers::RegId) -> bool,
) {
    use crate::mfunc::{Kind, Reg};
    let classes = function.classes.clone();
    let root = |reg: Reg| match reg {
        Reg::Virt(v) => T::root(assignment.0[v as usize]),
        Reg::Phys(id) => T::root(id),
    };
    let whole = |reg: Reg| match reg {
        Reg::Virt(v) => wide(&classes[v as usize]),
        Reg::Phys(id) => whole_fixed(id),
    };
    // The copies in force at the end of each block, for the block that only
    // it reaches.
    let successors = crate::regalloc::successors(function);
    let mut entered_by = vec![None::<usize>; function.blocks.len()];
    let mut reached = vec![0usize; function.blocks.len()];
    for (from, out) in successors.iter().enumerate() {
        let mut seen: Vec<usize> = Vec::new();
        for &to in out {
            if !seen.contains(&to) {
                seen.push(to);
                reached[to] += 1;
                entered_by[to] = Some(from);
            }
        }
    }
    let mut at_end: Vec<Option<Vec<(_, _)>>> = vec![None; function.blocks.len()];
    for at in 0..function.blocks.len() {
        let block = &mut function.blocks[at];
        // `(destination, source)` roots of the copies still in force
        let mut held: Vec<(_, _)> = match (reached[at], entered_by[at]) {
            (1, Some(from)) if from < at && at != 0 => at_end[from].clone().unwrap_or_default(),
            _ => Vec::new(),
        };
        let mut keep = Vec::with_capacity(block.insts.len());
        for inst in std::mem::take(&mut block.insts) {
            let copy = match inst.operands[..] {
                [Operand::Def(dst), Operand::Use(src)] if inst.kind == Kind::Copy && whole(dst) && whole(src) => {
                    Some((root(dst), root(src)))
                }
                _ => None,
            };
            if let Some((dst, src)) = copy {
                if held.contains(&(src, dst)) || held.contains(&(dst, src)) {
                    continue;
                }
            }
            if inst.call {
                held.clear();
            }
            let written: Vec<_> = inst
                .operands
                .iter()
                .filter_map(|o| if let Operand::Def(r) = o { Some(root(*r)) } else { None })
                .collect();
            held.retain(|(to, from)| !written.iter().any(|w| T::overlaps(*w, *to) || T::overlaps(*w, *from)));
            if let Some(pair) = copy {
                held.push(pair);
            }
            keep.push(inst);
        }
        block.insts = keep;
        at_end[at] = Some(held);
    }
}
