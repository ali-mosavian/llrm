//! Which defined function calls which, as LLVM's CallGraph: the order the
//! inliner and function-attrs visit functions in, callees first. An indirect
//! call reaches what its `!callees` lists; with none, any function, which
//! `calls_unknown` says of the caller.
//! A module's names its functions by id; a program's by module and id, a
//! declaration standing for the definition it resolves to.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::bodymemo::BodyState;
use crate::context::{ConstantExpr, ConstantKind, Context, GlobalId};
use crate::memory;
use crate::module::{Function, GlobalKind, InstId, Linkage, Mark, MetadataOperand, Module, Operand};
use crate::opcode::Opcode;
use crate::passes::{ModuleAnalyses, ModuleAnalysis};
use crate::program::{Program, ProgramAnalyses, ProgramAnalysis};

#[derive(Debug, PartialEq)]
pub struct CallGraph<N = GlobalId> {
    callees: BTreeMap<N, BTreeSet<N>>,
    /// The functions with a call whose callee is neither named nor listed.
    unknown: BTreeSet<N>,
    /// Each function's strongly connected component, found once.
    components: std::cell::OnceCell<BTreeMap<N, (usize, bool)>>,
}

/// A function of a program: its module's index and its id there.
pub type Defined = (usize, GlobalId);

/// What a call of `inst` may reach: the global it names, or the functions
/// `!callees` lists of an indirect call; `None` where it may reach any.
pub fn reached(
    module: &Module,
    function: &Function,
    inst: InstId,
) -> Option<Vec<GlobalId>> {
    if let Some(callee) = memory::callee(&module.context, function, inst) {
        return Some(vec![callee]);
    }
    let node = function.instruction(inst).metadata.iter().find(|(kind, _)| kind == "callees").map(|(_, node)| node)?;
    module
        .metadata
        .get(node.0 as usize)?
        .operands
        .iter()
        .map(|one| match one {
            MetadataOperand::Constant(at) => match module.context.get(*at).kind {
                ConstantKind::Global(global) => Some(global),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// Whether `inst` is a call.
fn calls(
    function: &Function,
    inst: InstId,
) -> bool {
    matches!(
        function.instruction(inst).opcode,
        Opcode::Call(_) | Opcode::Invoke(_)
    )
}

/// The functions the calls of `function` name or list, and whether one may
/// reach any.
fn reached_by(
    module: &Module,
    function: &Function,
) -> (BTreeSet<GlobalId>, bool) {
    let (mut called, mut any) = (BTreeSet::new(), false);
    for (_, inst) in function.walk().filter(|&(_, inst)| calls(function, inst)) {
        match reached(module, function, inst) {
            Some(found) => called.extend(found),
            None => any = true,
        }
    }
    (called, any)
}

impl CallGraph {
    pub fn new(module: &Module) -> Self {
        crate::counts::bump(crate::counts::Event::CallGraphs);
        let mut callees = BTreeMap::new();
        let mut unknown = BTreeSet::new();
        for (id, _, function) in module.functions().filter(|(_, _, function)| !function.is_declaration()) {
            let (called, any) = reached_by(module, function);
            if any {
                unknown.insert(id);
            }
            callees.insert(id, called);
        }
        Self { callees, unknown, components: Default::default() }
    }
}

impl CallGraph<Defined> {
    /// `program`'s, each call to a declaration an edge to its definition.
    pub fn of(program: &Program) -> Self {
        let mut callees = BTreeMap::new();
        let mut unknown = BTreeSet::new();
        for (at, module) in program.modules.iter().enumerate() {
            for (id, _, function) in module.functions().filter(|(_, _, function)| !function.is_declaration()) {
                let mut called = BTreeSet::new();
                for (_, inst) in function.walk().filter(|&(_, inst)| calls(function, inst)) {
                    match reached(module, function, inst) {
                        Some(found) => called.extend(
                            found.into_iter().map(|callee| program.definition(at, callee).unwrap_or((at, callee))),
                        ),
                        None => {
                            unknown.insert((at, id));
                        }
                    }
                }
                callees.insert((at, id), called);
            }
        }
        Self { callees, unknown, components: Default::default() }
    }
}

impl<N: Copy + Ord> CallGraph<N> {
    /// What `function` calls directly.
    pub fn callees_of(
        &self,
        function: N,
    ) -> Vec<N> {
        self.callees.get(&function).into_iter().flatten().copied().collect()
    }

    /// Every function `from` reaches, through its calls and theirs.
    pub fn reachable(
        &self,
        from: N,
    ) -> BTreeSet<N> {
        let mut seen = BTreeSet::new();
        let mut work: Vec<N> = self.callees.get(&from).into_iter().flatten().copied().collect();
        while let Some(at) = work.pop() {
            if seen.insert(at) {
                work.extend(self.callees.get(&at).into_iter().flatten().copied());
            }
        }
        seen
    }

    /// Whether `function` makes a call that may reach any function: through
    /// a pointer no `!callees` bounds.
    pub fn calls_unknown(
        &self,
        function: N,
    ) -> bool {
        self.unknown.contains(&function)
    }

    /// Every defined function, callees before their callers.
    pub fn bottom_up(&self) -> Vec<N> {
        let mut order = Vec::new();
        let mut seen = BTreeSet::new();
        let mut roots: Vec<N> = self.callees.keys().copied().collect();
        roots.sort();
        for root in roots {
            let mut stack = vec![(root, false)];
            while let Some((at, done)) = stack.pop() {
                if done {
                    order.push(at);
                    continue;
                }
                if !seen.insert(at) {
                    continue;
                }
                stack.push((at, true));
                for &next in self.callees.get(&at).into_iter().flatten().rev() {
                    if self.callees.contains_key(&next) && !seen.contains(&next) {
                        stack.push((next, false));
                    }
                }
            }
        }
        order
    }

    /// A graph of these calls alone, as `new` makes of a module's.
    pub fn from_edges(callees: BTreeMap<N, BTreeSet<N>>) -> Self {
        Self { callees, unknown: BTreeSet::new(), components: Default::default() }
    }

    /// Each node's component and whether it is a cycle: more than one node,
    /// or a call to itself. Tarjan's, iteratively: the one answer to "does
    /// this call itself, and through whom".
    fn components(&self) -> &BTreeMap<N, (usize, bool)> {
        self.components.get_or_init(|| {
            // Over dense indices of the nodes, in order: no map is asked in
            // the walk.
            let nodes: BTreeSet<N> =
                self.callees.iter().flat_map(|(from, to)| std::iter::once(*from).chain(to.iter().copied())).collect();
            let nodes: Vec<N> = nodes.into_iter().collect();
            let at = |node: &N| nodes.binary_search(node).expect("a node of the graph");
            let mut out: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
            for (from, to) in &self.callees {
                out[at(from)] = to.iter().map(at).collect();
            }
            let (component, cyclic) = strong_components(&out);
            nodes.iter().enumerate().map(|(one, node)| (*node, (component[one], cyclic[component[one]]))).collect()
        })
    }

    /// The strongly connected components, callees before their callers, each
    /// with whether it is a cycle: what a bottom-up solver visits,
    /// iterating only within a cycle.
    pub fn bottom_up_components(&self) -> Vec<(Vec<N>, bool)> {
        let mut out: BTreeMap<usize, (Vec<N>, bool)> = BTreeMap::new();
        for (&node, &(component, cyclic)) in self.components() {
            if self.callees.contains_key(&node) {
                out.entry(component).or_insert_with(|| (Vec::new(), cyclic)).0.push(node);
            }
        }
        out.into_values().collect()
    }

    /// Whether `function` can call itself: it is in a cycle of calls.
    pub fn recursive(
        &self,
        function: N,
    ) -> bool {
        self.components().get(&function).is_some_and(|one| one.1)
    }

    /// Whether `one` and `other` are in one cycle of calls.
    pub fn together(
        &self,
        one: N,
        other: N,
    ) -> bool {
        let components = self.components();
        matches!(
            (components.get(&one), components.get(&other)),
            (Some(a), Some(b)) if a.1 && a.0 == b.0
        )
    }

    /// Whether `from` calls `to`, directly or not.
    pub fn reaches(
        &self,
        from: N,
        to: N,
    ) -> bool {
        let mut seen = BTreeSet::new();
        let mut work: Vec<N> = self.callees.get(&from).into_iter().flatten().copied().collect();
        while let Some(at) = work.pop() {
            if at == to {
                return true;
            }
            if seen.insert(at) {
                work.extend(self.callees.get(&at).into_iter().flatten().copied());
            }
        }
        false
    }
}

/// LLVM's `CallGraphAnalysis`.
pub struct CallGraphAnalysis;

impl ModuleAnalysis for CallGraphAnalysis {
    type Result = CallGraph;
    const NAME: &'static str = "call-graph";
    fn run(
        module: &Module,
        _: &mut ModuleAnalyses,
    ) -> CallGraph {
        CallGraph::new(module)
    }
}

/// The program's call graph, as a program analysis.
pub struct ProgramCallGraph;

impl ProgramAnalysis for ProgramCallGraph {
    type Result = CallGraph<Defined>;
    const NAME: &'static str = "program-call-graph";
    fn run(
        program: &Program,
        _: &mut ProgramAnalyses,
    ) -> CallGraph<Defined> {
        CallGraph::of(program)
    }
}

/// Tarjan's, iteratively, over the nodes `0..callees.len()` and their callees
/// in order: each node's component, numbered callees first, and whether that
/// component is a cycle (more than one node, or a call to itself).
pub fn strong_components(callees: &[Vec<usize>]) -> (Vec<usize>, Vec<bool>) {
    const NONE: usize = usize::MAX;
    let count = callees.len();
    let (mut index, mut low) = (vec![NONE; count], vec![0; count]);
    let (mut on, mut stack, mut next) = (vec![false; count], Vec::<usize>::new(), 0);
    let (mut component, mut cyclic) = (vec![NONE; count], Vec::<bool>::new());
    for root in 0..count {
        if index[root] != NONE {
            continue;
        }
        let mut work = vec![(root, 0_usize)];
        while let Some((node, done)) = work.pop() {
            if done == 0 {
                index[node] = next;
                low[node] = next;
                next += 1;
                stack.push(node);
                on[node] = true;
            }
            if let Some(&to) = callees[node].get(done) {
                work.push((node, done + 1));
                if index[to] == NONE {
                    work.push((to, 0));
                } else if on[to] {
                    low[node] = low[node].min(index[to]);
                }
                continue;
            }
            if let Some(&(parent, _)) = work.last() {
                low[parent] = low[parent].min(low[node]);
            }
            if low[node] == index[node] {
                let first = stack.iter().rposition(|one| *one == node).expect("on the stack");
                let members = stack.split_off(first);
                let this = cyclic.len();
                cyclic.push(members.len() > 1 || callees[node].contains(&node));
                for one in members {
                    on[one] = false;
                    component[one] = this;
                }
            }
        }
    }
    (component, cyclic)
}

#[cfg(test)]
#[path = "callgraph_tests.rs"]
mod tests;

/// The `!callees` lists that only direct calls carry: a copy or a fold made
/// the call they described direct, and they list nothing an indirect call may
/// reach. LLVM's metadata is no use of the function it names, so such a list
/// neither takes an address nor keeps a function alive.
pub fn stale_callee_lists(module: &Module) -> BTreeSet<u32> {
    let mut direct = BTreeSet::new();
    let mut indirect = BTreeSet::new();
    for (_, _, function) in module.functions() {
        for (_, inst) in function.walk() {
            let Some((_, node)) = function.instruction(inst).metadata.iter().find(|(kind, _)| kind == "callees") else {
                continue;
            };
            if memory::callee(&module.context, function, inst).is_some() {
                direct.insert(node.0);
            } else {
                indirect.insert(node.0);
            }
        }
    }
    direct.retain(|node| !indirect.contains(node));
    direct
}

/// Functions whose address is taken: named anywhere but as a callee, in a
/// global's initializer, a personality, or a metadata list (a call's `callees`,
/// which an indirect call may reach). What conventions and placement ask: a
/// function a stale list names may still be entered through a pointer the
/// analyses lost.
pub fn addressed(module: &Module) -> BTreeSet<GlobalId> {
    addressed_skipping(module, &BTreeSet::new())
}

/// [`addressed`] as LLVM's use lists have it, for the inliner's count of a
/// callee's other uses (`isSoleCallToLocalFunction`): a metadata list is no
/// use, so a [`stale_callee_lists`] one names nothing.
pub fn addressed_by_uses(module: &Module) -> BTreeSet<GlobalId> {
    addressed_skipping(module, &stale_callee_lists(module))
}

fn addressed_skipping(
    module: &Module,
    stale: &BTreeSet<u32>,
) -> BTreeSet<GlobalId> {
    let mut out = module_named(module, stale);
    for (_, _, function) in module.functions() {
        out.extend(named_by(&module.context, function).iter());
    }
    out
}

/// The functions the module's own tables name: a global's initializer, a
/// metadata node outside `stale`.
pub fn module_named(
    module: &Module,
    stale: &BTreeSet<u32>,
) -> BTreeSet<GlobalId> {
    let mut work = Vec::new();
    work.extend(module.globals.iter().filter_map(|global| {
        if let GlobalKind::Variable(variable) = &global.kind { variable.initializer } else { None }
    }));
    for (at, node) in module.metadata.iter().enumerate() {
        if stale.contains(&(at as u32)) {
            continue;
        }
        work.extend(
            node.operands
                .iter()
                .filter_map(|operand| if let MetadataOperand::Constant(id) = operand { Some(*id) } else { None }),
        );
    }
    named_through(&module.context, work)
}

/// The globals the constants in `work` name, through aggregates, address
/// arithmetic and casts.
fn named_through(
    context: &crate::context::Context,
    mut work: Vec<crate::context::ConstantId>,
) -> BTreeSet<GlobalId> {
    let mut out = BTreeSet::new();
    while let Some(id) = work.pop() {
        match &context.get(id).kind {
            ConstantKind::Global(global) => {
                out.insert(*global);
            }
            ConstantKind::Aggregate(members) => work.extend(members),
            ConstantKind::Expr(ConstantExpr::GetElementPtr { operands, .. }) => work.extend(operands),
            ConstantKind::Expr(ConstantExpr::Cast { value, .. }) => work.push(*value),
            _ => {}
        }
    }
    out
}

/// A call that names its callee.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DirectCall {
    pub callee: GlobalId,
    pub inst: InstId,
    /// Whether it passes what the callee's own type takes and is no `invoke`
    /// (see [`DirectCalls`]).
    pub plain: bool,
}

/// What one body says of the module's calls and names, the part of
/// [`direct_calls`] and [`addressed`] that reads the body alone: a pass that
/// keeps them across edits rereads the bodies it is told changed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BodyCalls {
    /// Its direct calls, in the body's order.
    pub calls: Vec<DirectCall>,
    /// The functions it names but as a callee, and its personality.
    pub named: Arc<BTreeSet<GlobalId>>,
}

thread_local! {
    static BODY_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static NAME_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many bodies this thread has read with [`calls_in`], for a test that
/// a pass keeping the reads across edits does not read every body again.
pub fn body_reads() -> usize {
    BODY_READS.with(std::cell::Cell::get)
}

/// How many bodies this thread has read for the globals they name
/// ([`named_by`]).
pub fn name_reads() -> usize {
    NAME_READS.with(std::cell::Cell::get)
}

/// What `function` says of the module's calls and names.
pub fn body_calls(
    module: &Module,
    function: &Function,
) -> BodyCalls {
    BodyCalls { calls: calls_in(module, function), named: named_by(&module.context, function) }
}

/// The direct calls of `function`, in the body's order.
pub fn calls_in(
    module: &Module,
    function: &Function,
) -> Vec<DirectCall> {
    BODY_READS.with(|reads| reads.set(reads.get() + 1));
    let mut calls = Vec::new();
    for (_, inst) in function.walk() {
        let instruction = function.instruction(inst);
        let Some(callee) = memory::callee(&module.context, function, inst) else { continue };
        // DeadArgumentElimination.cpp `surveyFunction`: a call whose function
        // type is not the callee's own is a use that keeps the signature.
        let plain = match &instruction.opcode {
            Opcode::Call(info) => module.global(callee).function().is_some_and(|one| {
                one.ty == info.function_type && instruction.operands.len() == one.parameters().len() + 1
            }),
            _ => false,
        };
        calls.push(DirectCall { callee, inst, plain });
    }
    calls
}

/// The globals `function` names but as a callee, its personality among them:
/// read once per state of the body, however many passes ask of the module.
pub fn named_by(
    context: &Context,
    function: &Function,
) -> Arc<BTreeSet<GlobalId>> {
    let read = || {
        let mut work: Vec<_> = function.personality.into_iter().collect();
        for (_, inst) in function.walk() {
            let operands = &function.instruction(inst).operands;
            let skip = usize::from(memory::callee(context, function, inst).is_some());
            work.extend(
                operands[..operands.len() - skip]
                    .iter()
                    .filter_map(|&operand| if let Operand::Constant(id) = operand { Some(id) } else { None }),
            );
        }
        named_through(context, work)
    };
    let named = function
        .named
        .get(
            BodyState::of(context, function),
            || {
                NAME_READS.with(|reads| reads.set(reads.get() + 1));
                Arc::new(read())
            },
        );
    debug_assert_eq!(*named, read(), "the names kept are not the body's: an edit was not logged");
    named
}

/// A function attribute a frontend states: nothing outside the module's code
/// enters this function by a far call, so where every call of it is direct, it
/// may be entered near.
pub const NEAR_CODE: &str = "nearcode";

/// Defined functions only their own module's calls reach: internal or private,
/// not interrupt handlers, and never named but as a callee. What a call to one
/// may assume of its callers (where they are, what they pass) holds for every
/// call there is.
pub fn direct_only(module: &Module) -> BTreeSet<GlobalId> {
    direct_only_naming(module, &addressed(module))
}

/// [`direct_only`] where `named` is what [`addressed`] gives.
pub fn direct_only_naming(
    module: &Module,
    named: &BTreeSet<GlobalId>,
) -> BTreeSet<GlobalId> {
    module
        .functions()
        .filter(|(id, global, function)| {
            !function.is_declaration()
                && matches!(global.linkage, Linkage::Internal | Linkage::Private)
                && function.calling_convention != crate::opcode::X86_INTR
                && !crate::facts::opaque(function)
                && !named.contains(id)
        })
        .map(|(id, _, _)| id)
        .collect()
}

/// Every plain direct call of each function, and the functions some call of
/// which is not one: an `invoke`, or a call with more or fewer arguments than
/// parameters.
#[derive(Default)]
pub struct DirectCalls {
    pub sites: BTreeMap<GlobalId, Vec<(GlobalId, InstId)>>,
    pub refused: BTreeSet<GlobalId>,
}

impl DirectCalls {
    /// Takes in the calls `caller` makes.
    pub fn add(
        &mut self,
        caller: GlobalId,
        calls: &[DirectCall],
    ) {
        for call in calls {
            if call.plain {
                self.sites.entry(call.callee).or_default().push((caller, call.inst));
            } else {
                self.refused.insert(call.callee);
            }
        }
    }
}

/// Each defined function and the calls its body makes, in the module's order.
fn bodies(module: &Module) -> impl Iterator<Item = (GlobalId, Vec<DirectCall>)> {
    module
        .functions()
        .filter(|(_, _, function)| !function.is_declaration())
        .map(|(id, _, function)| (id, calls_in(module, function)))
}

pub fn direct_calls(module: &Module) -> DirectCalls {
    let mut found = DirectCalls::default();
    for (caller, body) in bodies(module) {
        found.add(caller, &body);
    }
    found
}

/// The functions that call themselves, directly or not, kept across edits: a
/// body is read again only where it changed, and the graph searched again only
/// where its calls did. For a stretch in which no global is renumbered.
#[derive(Debug, Default)]
pub struct Recursive {
    read: BTreeMap<GlobalId, Mark>,
    callees: BTreeMap<GlobalId, BTreeSet<GlobalId>>,
    found: BTreeSet<GlobalId>,
}

impl Recursive {
    /// Those of `module` as it is now.
    pub fn of(
        &mut self,
        module: &Module,
    ) -> &BTreeSet<GlobalId> {
        let defined = || module.functions().filter(|(_, _, function)| !function.is_declaration());
        let here = |id: GlobalId| module.globals.get(id.0 as usize)?.function().filter(|one| !one.is_declaration());
        let gone: Vec<GlobalId> = self.read.keys().copied().filter(|&id| here(id).is_none()).collect();
        let mut moved = !gone.is_empty();
        for id in gone {
            self.read.remove(&id);
            self.callees.remove(&id);
        }
        for (id, _, function) in defined() {
            let mark = function.mark();
            if self.read.insert(id, mark) == Some(mark) {
                continue;
            }
            let called = reached_by(module, function).0;
            if self.callees.get(&id) != Some(&called) {
                self.callees.insert(id, called);
                moved = true;
            }
        }
        if moved {
            let graph = CallGraph::from_edges(std::mem::take(&mut self.callees));
            self.found = graph.callees.keys().copied().filter(|&id| graph.recursive(id)).collect();
            self.callees = graph.callees;
        }
        &self.found
    }
}

/// The calls of each function, by the caller that holds them, in its body's
/// order.
pub type CallersOf = BTreeMap<GlobalId, BTreeMap<GlobalId, Vec<InstId>>>;

/// Every direct call of each function, plain or not, with its caller, kept
/// across edits: a body is read again only where it changed. For a stretch in
/// which no global is renumbered.
#[derive(Debug, Default)]
pub struct Callers {
    /// Each defined function as it was read, and the functions it calls.
    read: BTreeMap<GlobalId, (Mark, BTreeSet<GlobalId>)>,
    found: CallersOf,
}

impl Callers {
    /// The callers in `module` as it is now.
    pub fn of(
        &mut self,
        module: &Module,
    ) -> &CallersOf {
        let defined =
            |id: GlobalId| module.globals.get(id.0 as usize)?.function().filter(|function| !function.is_declaration());
        let gone: Vec<GlobalId> = self.read.keys().copied().filter(|&id| defined(id).is_none()).collect();
        for id in gone {
            self.forget(id);
        }
        for (id, _, function) in module.functions().filter(|(_, _, function)| !function.is_declaration()) {
            let mark = function.mark();
            if self.read.get(&id).is_some_and(|one| one.0 == mark) {
                continue;
            }
            self.forget(id);
            let calls = calls_in(module, function);
            self.read.insert(id, (mark, calls.iter().map(|call| call.callee).collect()));
            for call in calls {
                self.found.entry(call.callee).or_default().entry(id).or_default().push(call.inst);
            }
        }
        &self.found
    }

    /// Drops what the body of `caller` said.
    fn forget(
        &mut self,
        caller: GlobalId,
    ) {
        for callee in self.read.remove(&caller).map(|one| one.1).unwrap_or_default() {
            if let Some(callers) = self.found.get_mut(&callee) {
                callers.remove(&caller);
                if callers.is_empty() {
                    self.found.remove(&callee);
                }
            }
        }
    }
}
