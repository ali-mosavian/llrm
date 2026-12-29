//! `BlockScheduling` for a tree of registers: the order the instructions of
//! the block stand in once a bundle is one instruction.
//!
//! # How it works
//! `BoUpSLP::BlockScheduling` (SLPVectorizer.cpp l.19930) makes each bundle's
//! scalars one `ScheduleBundle`, finds what each instruction waits for
//! (`calculateDependencies`: the values it reads, and the memory the ones
//! before it touch), and `scheduleBlock` places the ready ones, bundles whole,
//! in the order the block had where it can. A bundle whose lanes wait on each
//! other cannot be scheduled and the tree is not made. Here the instructions
//! of the block are the nodes, the values they read and the order of those that
//! touch the same memory ([`Dependences`], asked of alias analysis) are the
//! edges, and the vectors made for the tree are placed where the last scalar
//! of their bundle stood, with whatever waits on them after.
//!
//! # Runs
//! Under `slptree` (`ordered`, `emit`).
//!
//! # Used by
//! `slptree`.
//!
//! # Example
//! Once a tree is vectorized, the vector of each bundle is placed where the
//! last scalar of its bundle stood, and what waits on it follows.
//!
//! ```text
//! store float %f0 / %f1 / %f2 / %f3   (four scalar stores, in this order)
//!         =>
//! the <4 x float> chain is emitted in the place of the last scalar it
//! replaces; the one vector store stands at the last scalar store
//! ```

use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

use llrm_analysis::aa::{BatchAAResults, MemoryLocation};
use llrm_analysis::aggregate::{AggregateAA, DefaultAA};
use llrm_analysis::memory::Unit as MemUnit;
use llrm_mir::dense::{IdMap, IdSet};
use llrm_mir::edit::Position;
use llrm_mir::intrinsics::Intrinsic;
use llrm_mir::module::{BlockId, Function, InstId, Operand, ValueDef};
use llrm_mir::opcode::Opcode;
use llrm_mir::valuetracking::Query;
use llrm_mir::valuetracking::guarantee::{
    is_guaranteed_to_transfer_execution_to_successor, may_read_from_memory, may_write_to_memory,
};
use llrm_support::hash::HashMap;

use crate::licm::hoist::is_safe_to_speculatively_execute_with;

/// `MaxMemDepDistance`: an access waits for one this many accesses before it
/// whatever they touch, so a scan ends.
const MAX_MEMORY_DISTANCE: usize = 160;

/// `AliasedCheckLimit`: past this many accesses found to wait for one, the
/// rest wait for it unasked.
const ALIASED_CHECK_LIMIT: usize = 10;

/// The values `inst` reads that other instructions of `block` (not its phis)
/// make.
fn reads(
    function: &Function,
    block: BlockId,
    inst: InstId,
) -> Vec<InstId> {
    function
        .instruction(inst)
        .operands
        .iter()
        .filter_map(|operand| {
            let Operand::Value(value) = operand else { return None };
            match function.value(*value).def {
                ValueDef::Instruction(def)
                    if function.parent(def) == Some(block) && function.instruction(def).opcode != Opcode::Phi =>
                {
                    Some(def)
                }
                _ => None,
            }
        })
        .collect()
}

/// What the later instructions of a block wait for beyond the values they read
/// (`calculateDependencies`), found with alias analysis.
pub(crate) struct Dependences<'a> {
    unit: &'a MemUnit<'a>,
    /// The calls and divides that compute from their operands alone.
    pure_calls: std::rc::Rc<IdSet<InstId>>,
    aa: RefCell<AggregateAA<'a, DefaultAA<'a>>>,
    /// `AliasCache`.
    aliased: RefCell<HashMap<(InstId, InstId), bool>>,
}

impl<'a> Dependences<'a> {
    pub(crate) fn new(
        unit: &'a MemUnit<'a>,
        pure_calls: std::rc::Rc<IdSet<InstId>>,
    ) -> Self {
        Self { unit, pure_calls, aa: RefCell::new(AggregateAA::default_pipeline(unit)), aliased: RefCell::default() }
    }

    pub(crate) fn function(&self) -> &'a Function {
        self.unit.function
    }

    fn query(&self) -> Query<'a> {
        Query { globals: self.unit.globals, ..Query::bare(self.unit.context, self.unit.function, self.unit.layout) }
    }

    fn intrinsic(
        &self,
        inst: InstId,
    ) -> Option<Intrinsic> {
        let callee = llrm_mir::memory::callee(self.unit.context, self.unit.function, inst)?;
        self.unit.globals.get(callee.0 as usize)?.intrinsic()
    }

    fn touches(
        &self,
        inst: InstId,
    ) -> bool {
        !self.pure_calls.contains(&inst)
            && (may_read_from_memory(&self.query(), inst) || may_write_to_memory(&self.query(), inst))
    }

    /// The place a plain load or store touches (`getLocation`, `isSimple`).
    fn place(
        &self,
        inst: InstId,
    ) -> Option<MemoryLocation> {
        match self.unit.function.instruction(inst).opcode {
            Opcode::Load { volatile: false, .. } | Opcode::Store { volatile: false, .. } => {
                MemoryLocation::get(self.unit, inst)
            }
            _ => None,
        }
    }

    /// `isAliased`: whether `other` may read or write `place`, the memory
    /// `inst` touches.
    fn aliased(
        &self,
        (place, inst): (&MemoryLocation, InstId),
        other: InstId,
    ) -> bool {
        if let Some(known) = self.aliased.borrow().get(&(inst, other)) {
            return *known;
        }
        let mut aa = self.aa.borrow_mut();
        let found = !BatchAAResults::new(&mut *aa).get_mod_ref_info(other, Some(place)).is_no_mod_ref();
        self.aliased.borrow_mut().insert((inst, other), found);
        found
    }

    /// The accesses that wait for `inst`, of `later`, those after it: the ones
    /// that may touch its memory, one of the two writing it.
    fn memory(
        &self,
        inst: InstId,
        later: &[InstId],
    ) -> Vec<InstId> {
        let query = self.query();
        let writes = may_write_to_memory(&query, inst);
        let place = self.place(inst);
        let mut waiting = Vec::new();
        for (distance, &other) in (1..=2 * MAX_MEMORY_DISTANCE).zip(later) {
            let conflicts = || {
                (writes || may_write_to_memory(&query, other))
                    && (waiting.len() >= ALIASED_CHECK_LIMIT
                        || place.as_ref().is_none_or(|place| self.aliased((place, inst), other)))
            };
            if distance >= MAX_MEMORY_DISTANCE || conflicts() {
                waiting.push(other);
            }
        }
        waiting
    }

    /// The instructions that wait for `inst`, which may not hand execution on,
    /// of `later`, those after it: the ones that may not run before it is known
    /// to, up to the next such.
    fn control(
        &self,
        inst: InstId,
        later: &[InstId],
    ) -> Vec<InstId> {
        let query = self.query();
        let returns = |inst: InstId| {
            self.pure_calls.contains(&inst) || is_guaranteed_to_transfer_execution_to_successor(&query, inst)
        };
        if returns(inst) {
            return Vec::new();
        }
        let MemUnit { context, layout, function, outer, .. } = *self.unit;
        let speculated = |inst: InstId| {
            self.pure_calls.contains(&inst)
                || outer.is_some_and(|outer| {
                    is_safe_to_speculatively_execute_with(context, layout, function, outer, inst, true)
                })
        };
        let mut waiting = Vec::new();
        for &other in later {
            if speculated(other) {
                continue;
            }
            waiting.push(other);
            if !returns(other) {
                break;
            }
        }
        waiting
    }

    /// The instructions that wait for `inst` where the region saves or restores
    /// the stack pointer (`RegionHasStackSave`): an alloca stays after the save
    /// or restore before it, and an alloca or an access before the one after.
    fn stack(
        &self,
        inst: InstId,
        later: &[InstId],
    ) -> Vec<InstId> {
        let moves = |inst: InstId| matches!(
            self.intrinsic(inst),
            Some(Intrinsic::StackSave | Intrinsic::StackRestore)
        );
        let alloca = |inst: InstId| matches!(
            self.unit.function.instruction(inst).opcode,
            Opcode::Alloca { .. }
        );
        let mut waiting = Vec::new();
        if moves(inst) {
            waiting.extend(later.iter().copied().take_while(|other| !moves(*other)).filter(|other| alloca(*other)));
        }
        if alloca(inst) || self.touches(inst) {
            waiting.extend(later.iter().copied().find(|other| moves(*other)));
        }
        waiting
    }
}

/// A topological order of `nodes` (their edges `reads` and `chain` made into a
/// graph), the earliest `priority` first; none where they wait on each other.
fn topological(
    nodes: &[usize],
    edges: &[(usize, usize)],
    priority: &dyn Fn(usize) -> (usize, usize),
) -> Option<Vec<usize>> {
    // Node numbers are small and dense (instruction positions, then bundles):
    // vectors by number, not hash maps, which cost a SipHash per edge.
    let size = nodes.iter().chain(edges.iter().flat_map(|(from, to)| [from, to])).max().map_or(0, |most| most + 1);
    let mut waiting: Vec<Option<usize>> = vec![None; size];
    for node in nodes {
        waiting[*node] = Some(0);
    }
    let mut after: Vec<Vec<usize>> = vec![Vec::new(); size];
    for (from, to) in edges {
        if from == to {
            return None;
        }
        *waiting[*to].as_mut()? += 1;
        after[*from].push(*to);
    }
    let mut ready: BinaryHeap<Reverse<((usize, usize), usize)>> =
        nodes.iter().filter(|node| waiting[**node] == Some(0)).map(|node| Reverse((priority(*node), *node))).collect();
    let mut order = Vec::with_capacity(nodes.len());
    while let Some(Reverse((_, node))) = ready.pop() {
        order.push(node);
        for next in &after[node] {
            let count = waiting[*next].as_mut().expect("a node");
            *count -= 1;
            if *count == 0 {
                ready.push(Reverse((priority(*next), *next)));
            }
        }
    }
    (order.len() == nodes.len()).then_some(order)
}

#[cfg(test)]
thread_local! {
    /// The instructions `ordered` made nodes of, summed over its calls.
    pub(crate) static REGION_NODES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The instructions of `block`, each bundle (`bundles`: the scalars of each,
/// and the values each reads that they do not) one node, where they can be
/// ordered: the bundles' lanes do not wait on each other, nor round a cycle of
/// bundles. Given are the pairs whose second waits for the first by more than
/// a value it reads, for [`schedule`].
pub(crate) fn ordered(
    dependences: &Dependences,
    block: BlockId,
    bundles: &[(Vec<InstId>, Vec<InstId>)],
) -> Option<Vec<(InstId, InstId)>> {
    let function = dependences.unit.function;
    // `BlockScheduling` only schedules the region the bundles span
    // (`ScheduleStart`..`ScheduleEnd`): every edge runs forward in the block,
    // so a cycle of bundles lies between the first lane and the last thing a
    // bundle has or reads (a copyable lane can stand after every scalar), and
    // what is outside cannot be on one.
    let here = |inst: &InstId| function.parent(*inst) == Some(block);
    let lanes: IdSet<InstId> = bundles.iter().flat_map(|(lanes, _)| lanes.iter().copied()).filter(here).collect();
    let mut ahead = lanes.clone();
    ahead.extend(bundles.iter().flat_map(|(_, read)| read.iter().copied()).filter(here));
    let mut insts: Vec<InstId> = Vec::new();
    let mut in_region = false;
    for inst in function.iter_block(block) {
        if ahead.is_empty() {
            break;
        }
        ahead.remove(&inst);
        in_region |= lanes.contains(&inst);
        let opcode = &function.instruction(inst).opcode;
        if in_region && *opcode != Opcode::Phi && !opcode.is_terminator() {
            insts.push(inst);
        }
    }
    #[cfg(test)]
    REGION_NODES.with(|nodes| nodes.set(nodes.get() + insts.len()));
    let place_of: IdMap<InstId, usize> = insts.iter().enumerate().map(|(at, inst)| (*inst, at)).collect();
    let mut node_of = place_of.clone();
    let base = insts.len();
    for (bundle, (lanes, _)) in bundles.iter().enumerate() {
        for lane in lanes {
            if node_of.contains_key(lane) {
                node_of.insert(*lane, base + bundle);
            }
        }
    }
    let accesses: Vec<InstId> = insts.iter().copied().filter(|inst| dependences.touches(*inst)).collect();
    let has_stack = accesses
        .iter()
        .any(|inst| matches!(
            dependences.intrinsic(*inst),
            Some(Intrinsic::StackSave | Intrinsic::StackRestore)
        ));
    let mut waits: Vec<(InstId, InstId)> = Vec::new();
    let mut edges: Vec<(usize, usize)> = Vec::new();
    // Only what waits for a bundle can be on a cycle through one, or moves.
    let mut reached: IdSet<InstId> = lanes.iter().filter(|lane| node_of.contains_key(lane)).collect();
    let mut worklist: Vec<InstId> = insts.iter().copied().filter(|inst| reached.contains(inst)).collect();
    while let Some(inst) = worklist.pop() {
        let place = place_of[&inst];
        let later = &insts[place + 1..];
        let mut beyond = Vec::new();
        if let Ok(at) = accesses.binary_search_by_key(&place, |one| place_of[one]) {
            beyond.extend(dependences.memory(inst, &accesses[at + 1..]));
        }
        beyond.extend(dependences.control(inst, later));
        if has_stack {
            beyond.extend(dependences.stack(inst, later));
        }
        waits.extend(beyond.iter().map(|other| (inst, *other)));
        let users = function.instruction(inst).result.into_iter().flat_map(|result| function.users(result).iter());
        for next in users.map(|used| used.user).chain(beyond) {
            // Outside the region, or a phi: it waits for nothing here.
            let Some(&to) = node_of.get(&next) else { continue };
            // Two lanes of one bundle, one waiting for the other.
            if to == node_of[&inst] {
                return None;
            }
            edges.push((node_of[&inst], to));
            if reached.insert(next) {
                worklist.push(next);
            }
        }
    }
    // What a bundle reads that its scalars do not stands before it.
    for (bundle, (_, gathered)) in bundles.iter().enumerate() {
        for def in gathered {
            if let Some(from) = node_of.get(def) {
                edges.push((*from, base + bundle));
            }
        }
    }
    let mut nodes: Vec<usize> = (0..base).filter(|at| !lanes.contains(&insts[*at])).collect();
    nodes.extend((0..bundles.len()).map(|bundle| base + bundle));
    topological(&nodes, &edges, &|node| (node, 0))?;
    Some(waits)
}

/// The instructions of `block` after its phis, in the earliest order that
/// keeps each after what it reads and what it `waits` for ([`ordered`]'s pairs,
/// a vector for its scalars); the instructions made for the tree stand where
/// the instruction before them did.
pub(crate) fn schedule(
    function: &mut Function,
    block: BlockId,
    waits: &[(InstId, InstId)],
    original: &IdMap<InstId, usize>,
) -> bool {
    let Some(terminator) = function.terminator(block) else { return false };
    let insts: Vec<InstId> = function
        .iter_block(block)
        .filter(|inst| function.instruction(*inst).opcode != Opcode::Phi && *inst != terminator)
        .collect();
    // An instruction made for the tree takes the place of the one before it.
    let mut key: IdMap<InstId, (usize, usize)> = IdMap::new();
    let mut inherited = 0usize;
    let mut sequence = 0usize;
    for inst in &insts {
        match original.get(inst) {
            Some(place) => {
                inherited = *place;
                sequence = 0;
                key.insert(*inst, (*place, 0));
            }
            None => {
                sequence += 1;
                key.insert(*inst, (inherited, sequence));
            }
        }
    }
    let node_of: IdMap<InstId, usize> = insts.iter().enumerate().map(|(at, inst)| (*inst, at)).collect();
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for inst in &insts {
        let to = node_of[inst];
        for def in reads(function, block, *inst) {
            edges.push((node_of[&def], to));
        }
    }
    edges.extend(waits.iter().filter_map(|(first, second)| Some((*node_of.get(first)?, *node_of.get(second)?))));
    let nodes: Vec<usize> = (0..insts.len()).collect();
    let Some(order) = topological(&nodes, &edges, &|node| key[&insts[node]]) else { return false };
    for node in order {
        function.move_to(insts[node], Position::Before(terminator)).expect("a placed instruction");
    }
    true
}

#[cfg(test)]
mod topological_tests {
    use super::topological;

    fn by_number(node: usize) -> (usize, usize) {
        (node, 0)
    }

    /// Of the nodes ready, the one with the lowest priority goes first.
    #[test]
    fn the_earliest_ready_node_goes_first() {
        let order = topological(&[0, 1, 2, 3], &[(2, 0), (1, 3)], &by_number).unwrap();
        assert_eq!(order, vec![1, 2, 0, 3]);
    }

    /// Node numbers are positions in a block and bundles after them: a sparse
    /// set of them, the large ones last, is ordered as the dense one is.
    #[test]
    fn sparse_node_numbers_are_ordered_as_dense_ones() {
        let order = topological(&[5, 90_000, 7], &[(90_000, 7), (7, 5)], &by_number).unwrap();
        assert_eq!(order, vec![90_000, 7, 5]);
    }

    #[test]
    fn nodes_that_wait_on_each_other_have_no_order() {
        assert_eq!(topological(&[0, 1, 2], &[(0, 1), (1, 2), (2, 0)], &by_number), None);
        assert_eq!(topological(&[0, 1], &[(1, 1)], &by_number), None);
    }

    /// An edge to a node that is not listed is no schedule, as it was.
    #[test]
    fn an_edge_to_an_unlisted_node_has_no_order() {
        assert_eq!(topological(&[0, 1], &[(0, 9)], &by_number), None);
        assert_eq!(topological(&[0, 1], &[(9, 0)], &by_number), None);
    }
}

#[cfg(test)]
mod ordered_tests {
    use super::{Dependences, MemUnit, ordered};

    /// A bundle can read a value made after its last scalar (a copyable lane).
    /// The check stopped at that scalar, so a value the bundle itself makes
    /// room for (`%z` reads `%b`) was no cycle.
    #[test]
    fn a_value_read_after_the_last_scalar_is_in_the_region() {
        let module = crate::testing::parsed(
            "define i32 @f(i32 %x, i32 %y, i32 %k) {\n\
  %a = and i32 %x, 3\n\
  %b = and i32 %y, 5\n\
  %z = mul i32 %b, %k\n\
  %free = mul i32 %k, %k\n\
  %s = add i32 %a, %z\n\
  %t = add i32 %s, %free\n\
  ret i32 %t\n\
}\n",
        );
        let function = module.functions().next().expect("a function").2;
        let layout = crate::testing::layout();
        let unit = MemUnit::of(&module, &layout, function);
        let dependences = Dependences::new(&unit, Default::default());
        let block = function.entry().expect("a body");
        let insts: Vec<_> = function.iter_block(block).collect();
        let kept = |read| ordered(&dependences, block, &[(vec![insts[0], insts[1]], vec![read])]);
        assert!(kept(insts[3]).is_some(), "`%free` reads neither lane");
        assert!(kept(insts[2]).is_none(), "`%z` waits for `%b`");
    }
}
