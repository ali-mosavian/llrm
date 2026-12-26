//! The function pipelines one compile has run, kept for the builds its trials
//! make.
//!
//! A trial compiles the module again with one decision reversed, and most
//! bodies go through their pipeline as they did before. A run is taken from an
//! earlier build, not made again, where all it reads is the same:
//!
//! - the body it starts from, every arena slot of it
//!   (`Function::is_the_same_as`);
//! - the list of passes and its options;
//! - the module around it as `settled::slice` numbers it (each global the body
//!   names: its declaration, what a callee does to memory, its summary, what
//!   the globals' analyses hold), those named through a constant's initializer
//!   among them, each by its id and name; the metadata nodes up to the last the
//!   body names;
//! - each trial switch the run read (`trial::Settings`): a run that never asked
//!   for a switch is the same under either setting;
//! - each loop it asked the trial about, and the answer (`trial::left_out`);
//! - each name it asked the module for, and the answer (`Declared::answers`).
//!
//! What a run left besides the body is left again: the globals and nodes it
//! declared, the notes the driver's trials are chosen by.
//!
//! The passes ahead of the inliner, over whole modules, are taken as one
//! ([`Runs::opened`]): a trial's build begins with the module the others do,
//! and few trials ask for a switch that early. What they are given is compared
//! whole; no analysis of theirs is kept.
//!
//! Ids are compared, not text, so the builds share one numbering of types and
//! constants (`Context::join`): a build gets what the earlier ones interned. A
//! pass that drops globals renumbers the constants that name them, so there is
//! a numbering for each point between two such passes; an id that names another
//! constant than it did there (`Numbering::split`) keeps the bodies that hold
//! it out.
//!
//! `LLRM_MEMO_VERIFY=1`: a run that would be taken is made and must come out
//! equal; a difference panics. `LLRM_NO_REUSE=1`: nothing is taken.
//!
//! # Used by
//! `pipeline::Fixed` and `pipeline::applied`, inside [`memoized`]: the -Os
//! trials of `llrm_codegen::driver::trial` and `llrm_arm64::driver`.
//!
//! # Example
//! A trial that keeps the calls of an `inlinehint` callee changes the callers
//! that had inlined it. Each other function's Simplify list is taken from the
//! base build.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use llrm_analysis::manager::GlobalsModRefAnalysis;
use llrm_mir::context::{ConstantId, Context, GlobalId};
use llrm_mir::dense::IdSet;
use llrm_mir::module::{Function, GlobalKind, MetadataId, MetadataNode, MetadataOperand};
use llrm_mir::passes::{Analyses, Left, Opening, Outer, PreservedAnalyses, Stage, Unit};
use llrm_mir::program::{Program, ProgramAnalyses};
use llrm_support::hash::HashMap;

use crate::ipacp::{self, Cloning};
use crate::settled::{self, Slice};
use crate::trial::{self, Notes, Read, Settings};

/// What a run reads outside the body and the switches.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Key {
    passes: Rc<str>,
    name: String,
    body: u64,
    slice: Slice,
    around: u64,
}

/// One run: what it began with, what it read as it went and what it left.
struct Kept {
    before: Function,
    settings: Settings,
    read: Read,
    /// None: the body as it was.
    after: Option<Function>,
    left: Left,
    notes: Notes,
}

/// The passes ahead of the inliner over one program: what they began with, what
/// they read and what they left.
struct Opened {
    passes: String,
    before: Program,
    settings: Settings,
    read: Read,
    after: Program,
    cloning: Cloning,
    notes: Notes,
    /// The function pipelines among them, for [`Counts`].
    pipelines: usize,
}

/// The runs over bodies as numbered between two passes that renumber. Every
/// numbering of a compile has as many ids: one interned in any is reserved in
/// the others, so that no two builds give one id to two new constants.
struct Numbering {
    /// The last build joined, and the ids that name another constant in it.
    id: u64,
    split: IdSet<ConstantId>,
    context: Context,
    runs: HashMap<Key, Vec<Rc<Kept>>>,
}

/// The runs of one compile's builds, by how often the constants had been
/// renumbered.
#[derive(Default)]
pub(crate) struct Runs {
    numberings: RefCell<BTreeMap<usize, Numbering>>,
    nodes: RefCell<Nodes>,
    opened: RefCell<Vec<Rc<Opened>>>,
}

thread_local! {
    static RUNS: RefCell<Option<Rc<Runs>>> = const { RefCell::new(None) };
    static NEXT: Cell<u64> = const { Cell::new(1) };
    static COUNTS: Cell<Counts> = const { Cell::new(Counts { made: 0, taken: 0, opened: 0 }) };
}

/// How many function pipelines were run and how many taken inside
/// [`memoized`], and how often the passes ahead of the inliner were run there,
/// on this thread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub made: usize,
    pub taken: usize,
    pub opened: usize,
}

pub fn counts() -> Counts {
    COUNTS.with(Cell::get)
}

/// `compile` with each function pipeline its builds run kept for the next.
pub fn memoized<T>(compile: impl FnOnce() -> T) -> T {
    let outer = RUNS.with(|runs| runs.replace(Some(Rc::default())));
    let made = compile();
    RUNS.with(|runs| runs.replace(outer));
    made
}

/// The runs to take from and add to, where `context`'s ids are, or can be made,
/// those of an earlier build.
pub(crate) fn joined(context: &mut Context) -> Option<Rc<Runs>> {
    if llrm_support::memo::off() {
        return None;
    }
    let runs = RUNS.with(|runs| runs.borrow().clone())?;
    let mut held = runs.numberings.borrow_mut();
    if context.numbering() == 0 || held.values().all(|one| one.id != context.numbering()) {
        // A new number at each join: what the build before still adds under
        // its own is no longer this one's.
        let id = NEXT.with(|next| next.replace(next.get() + 1));
        // The numbering of the same point, or another where each id agrees: a
        // build with nothing to drop is one renumbering behind.
        let same = held.iter().find(|(_, one)| context.agrees(&one.context)).map(|(at, _)| *at);
        let at = same.unwrap_or(context.renumbered());
        let one = held
            .entry(at)
            .or_insert_with(
                || Numbering {
                    id,
                    split: IdSet::default(),
                    context: context.clone(),
                    runs: HashMap::default(),
                },
            );
        one.split = context.join(&mut one.context, id)?;
        one.id = id;
        levelled(&held, at);
    }
    drop(held);
    Some(runs)
}

/// Reserves in every other numbering the ids the one at `at` has.
fn levelled(
    held: &BTreeMap<usize, Numbering>,
    at: usize,
) {
    let count = held[&at].context.constant_count();
    for (_, other) in held.iter().filter(|(one, _)| **one != at) {
        other.context.reserve(count);
    }
}

/// What a run over `unit` would read, but for the switches and the names it
/// asks for. None where a constant it holds is one of `split`.
fn key(
    runs: &Runs,
    passes: &Rc<str>,
    unit: &Unit,
    outer: &Rc<Outer>,
    split: &IdSet<ConstantId>,
) -> Option<Key> {
    let whole = |id: ConstantId| !split.contains(&id);
    if !unit.function.named_constants().all(whole) {
        return None;
    }
    let mut named = settled::named(&*unit.context, &*unit.function, unit.metadata, outer);
    named.extend(unit.id);
    through_initializers(unit.context, outer, &mut named);
    let mut around = llrm_mir::hash::Fx::default();
    for &id in &named {
        let global = outer.globals.get(id.0 as usize);
        (id, unit.declared.size_of(id), global.map(|one| (one.name.as_deref(), one.linkage, one.visibility)))
            .hash(&mut around);
        match global.map(|one| &one.kind) {
            Some(GlobalKind::Function(function)) => function.ty.hash(&mut around),
            Some(GlobalKind::Variable(variable)) if !variable.initializer.is_none_or(whole) => return None,
            _ => {}
        }
    }
    outer.cached_ref::<GlobalsModRefAnalysis>().map(|one| one.read_by(&named)).hash(&mut around);
    (outer.assume_declared(), outer.guard_declared()).hash(&mut around);
    unit.function.named_nodes().max().map(|last| runs.nodes_to(outer, unit.metadata, last)).hash(&mut around);
    Some(Key {
        passes: passes.clone(),
        name: llrm_mir::passes::running_function(),
        body: unit.function.digest(),
        slice: settled::slice_naming(unit, outer, &named),
        around: around.finish(),
    })
}

/// Adds to `named` what the initializers of the constants in it name: a load
/// of one folds to it.
fn through_initializers(
    context: &Context,
    outer: &Outer,
    named: &mut BTreeSet<GlobalId>,
) {
    let mut open: Vec<GlobalId> = named.iter().copied().collect();
    let mut seen = llrm_analysis::globalsaa::Visited::default();
    while let Some(id) = open.pop() {
        let Some(GlobalKind::Variable(variable)) = outer.globals.get(id.0 as usize).map(|one| &one.kind) else {
            continue;
        };
        let Some(initializer) = variable.initializer.filter(|_| variable.constant) else { continue };
        let mut more = BTreeSet::new();
        llrm_analysis::globalsaa::embedded_once(context, initializer, &mut seen, &mut more);
        open.extend(more.into_iter().filter(|one| named.insert(*one)));
    }
}

/// The metadata nodes last asked of, numbered from the first: a node made in a
/// run is numbered after those there, so a body names none past its last.
#[derive(Default)]
struct Nodes {
    /// The proxy's metadata they begin with, held to be told from another's.
    /// Nodes are only added to it, so as many as these are these.
    proxys: Rc<Vec<MetadataNode>>,
    /// The last node one up to this names, or this.
    last: Vec<usize>,
    /// A number for the nodes up to this.
    number: Vec<u64>,
}

#[cfg(test)]
thread_local! {
    /// How many nodes [`Nodes::of`] read.
    static NUMBERED: Cell<usize> = const { Cell::new(0) };
}

impl Nodes {
    fn of(
        proxys: &Rc<Vec<MetadataNode>>,
        metadata: &[MetadataNode],
    ) -> Self {
        #[cfg(test)]
        NUMBERED.with(|count| count.set(count.get() + metadata.len()));
        let mut nodes = Self { proxys: Rc::clone(proxys), last: Vec::new(), number: Vec::new() };
        let (mut hasher, mut last) = (llrm_mir::hash::Fx::default(), 0);
        for (at, one) in metadata.iter().enumerate() {
            (one.distinct, &one.operands).hash(&mut hasher);
            let named = one
                .operands
                .iter()
                .filter_map(
                    |one| match one {
                        MetadataOperand::Node(id) => Some(id.0 as usize),
                        _ => None,
                    },
                );
            last = named.chain([at, last]).max().unwrap_or(at);
            nodes.last.push(last);
            nodes.number.push(hasher.finish());
        }
        nodes
    }

    /// A number for the nodes up to `id` and all they name; none for a node
    /// that is not there.
    fn to(
        &self,
        id: MetadataId,
    ) -> Option<u64> {
        let mut at = id.0 as usize;
        while *self.last.get(at)? > at {
            at = self.last[at];
        }
        Some(self.number[at])
    }
}

impl Runs {
    /// [`Nodes::to`] of `metadata`, numbered again only where it is other
    /// than the last asked of.
    fn nodes_to(
        &self,
        outer: &Outer,
        metadata: &[MetadataNode],
        id: MetadataId,
    ) -> Option<u64> {
        let mut nodes = self.nodes.borrow_mut();
        if !Rc::ptr_eq(&nodes.proxys, &outer.metadata) || nodes.number.len() != metadata.len() {
            *nodes = Nodes::of(&outer.metadata, metadata);
        }
        nodes.to(id)
    }

    /// The numbering `context` is joined to.
    fn at(
        &self,
        context: &Context,
    ) -> usize {
        let held = self.numberings.borrow();
        *held.iter().find(|(_, one)| one.id == context.numbering()).expect("joined before a run").0
    }

    /// `run`, the passes ahead of the inliner, over `program`, which `cloning`
    /// goes with, or what they left of the same one in an earlier build; the
    /// changes made, none where taken. Each build goes on from the same: with
    /// no analysis held and no table of the context's, whose numbers the later
    /// runs are kept by.
    pub(crate) fn opened(
        &self,
        passes: &str,
        program: &mut Program,
        analyses: &mut ProgramAnalyses,
        cloning: &ipacp::Shared,
        run: Opening,
    ) -> Result<Vec<Stage>, String> {
        // Two programs are told apart by ids: those of each module are to be
        // the compile's still, and none is to name two things.
        let whole = |context: &Context| {
            let held = self.numberings.borrow();
            held.values().any(|one| one.id == context.numbering() && one.split.is_empty())
        };
        if !program.modules.iter().all(|one| whole(&one.context)) {
            return run(program, analyses);
        }
        let settings = Settings::now();
        let found = self
            .opened
            .borrow()
            .iter()
            .find(|one| {
                one.passes == passes && one.settings.agrees(&settings, &one.read) && one.before.is_the_same_as(program)
            })
            .cloned();
        let verified = found.is_some() && llrm_support::env_flag!("LLRM_MEMO_VERIFY");
        if let Some(kept) = found.as_ref().filter(|_| !verified) {
            kept.notes.note();
            program.modules.clone_from(&kept.after.modules);
            cloning.replace(kept.cloning.clone());
            tally(|now| now.taken += kept.pipelines);
            return Ok(Vec::new());
        }
        tally(|now| now.opened += 1);
        let earlier = counts();
        let before = program.clone();
        let (stages, read, notes) = trial::observed(|| run(program, analyses));
        let stages = stages?;
        *analyses = ProgramAnalyses::default();
        program.modules.iter_mut().for_each(|one| one.context.drop_extensions());
        if let Some(kept) = found {
            let text = |of: &Program| of.modules.iter().map(llrm_mir::print::module).collect::<String>();
            assert!(
                text(&kept.after) == text(program) && kept.cloning == *cloning.borrow() && kept.notes == notes,
                "LLRM_MEMO_VERIFY: the passes ahead of the inliner leave other than they did in an earlier build:\n{}\n\
                 against\n{}",
                text(&kept.after),
                text(program),
            );
            return Ok(stages);
        }
        let after = program.clone();
        let cloning = cloning.borrow().clone();
        let passes = passes.to_owned();
        let pipelines = counts().made + counts().taken - earlier.made - earlier.taken;
        let opened = Opened { passes, before, settings, read, after, cloning, notes, pipelines };
        self.opened.borrow_mut().push(Rc::new(opened));
        Ok(stages)
    }

    /// The first part of what a run reads that no run kept of the same body's
    /// name has, for `LLRM_DEBUG=reuse`.
    fn differs(
        &self,
        at: usize,
        key: &Key,
        settings: &Settings,
        function: &Function,
    ) -> &'static str {
        let held = self.numberings.borrow();
        let same = |part: &dyn Fn(&Key) -> bool| {
            held[&at].runs.keys().any(|one| one.passes == key.passes && one.name == key.name && part(one))
        };
        let parts: [(&'static str, bool); 4] = [
            ("all", same(&|_| true)),
            ("body", same(&|one| one.body == key.body)),
            ("module", same(&|one| one.body == key.body && one.around == key.around)),
            ("slice", same(&|one| one == key)),
        ];
        let kept = held[&at].runs.get(key).map_or(&[][..], Vec::as_slice);
        let switched = kept.iter().any(|one| one.settings.agrees(settings, &one.read) && one.before == *function);
        parts.into_iter().chain([("switch", switched)]).find(|(_, same)| !same).map_or("names", |(part, _)| part)
    }

    /// `run` over `unit`, or what an earlier build's run over the same left;
    /// what it preserved.
    pub(crate) fn run(
        &self,
        passes: &Rc<str>,
        unit: &mut Unit,
        analyses: &mut Analyses,
        run: impl FnOnce(&mut Unit, &mut Analyses) -> PreservedAnalyses,
    ) -> PreservedAnalyses {
        let at = self.at(unit.context);
        let alone = unit.declared.begin();
        let key =
            key(self, passes, unit, analyses.outer_unread(), &self.numberings.borrow()[&at].split).filter(|_| alone);
        let Some(key) = key else {
            count(&llrm_mir::passes::running_function(), false);
            return run(unit, analyses);
        };
        let settings = Settings::now();
        let found = {
            let held = self.numberings.borrow();
            let held = &held[&at];
            let whole = |id: ConstantId| !held.split.contains(&id);
            held.runs
                .get(&key)
                .and_then(
                    |all| all.iter()
                        .find(|one| {
                            one.settings.agrees(&settings, &one.read)
                                && one.before.is_the_same_as(unit.function)
                                && one.after.iter().flat_map(Function::named_constants).all(whole)
                                && one.left.named_constants().all(whole)
                                && unit.declared.answers(&one.left)
                        })
                        .cloned(),
                )
        };
        let verified = found.is_some() && llrm_support::env_flag!("LLRM_MEMO_VERIFY");
        if let Some(kept) = found.as_ref().filter(|_| !verified) {
            count(&key.name, true);
            kept.notes.note();
            unit.declared.leave(&kept.left);
            let Some(after) = &kept.after else { return PreservedAnalyses::all() };
            *unit.function = after.clone();
            // Those held are of the body that was here.
            *analyses = analyses.fresh();
            return PreservedAnalyses::none();
        }
        llrm_support::debug!(
            "reuse",
            "passes {} differs in {}",
            key.name,
            self.differs(at, &key, &settings, unit.function)
        );
        let before = unit.function.clone();
        let (preserved, read, notes) = trial::observed(|| run(unit, analyses));
        count(&key.name, false);
        let after = (!preserved.are_all_preserved()).then(|| unit.function.clone());
        let left = unit.declared.left();
        if let Some(kept) = found {
            let same = match (&kept.after, &after) {
                (Some(kept), Some(made)) => kept.is_the_same_as(made),
                (kept, made) => kept.is_none() == made.is_none(),
            };
            let parts = [("body", same), ("declared", kept.left.agrees(&left)), ("notes", kept.notes == notes)];
            let other: Vec<_> = parts.iter().filter(|(_, same)| !same).map(|(part, _)| *part).collect();
            assert!(
                other.is_empty(),
                "LLRM_MEMO_VERIFY: the passes of an earlier build leave @{} other than they do here in {other:?}, \
                 {:?} against {:?}:\n{}\nagainst\n{}",
                key.name,
                (&kept.left, &kept.notes),
                (&left, &notes),
                llrm_mir::print::body(unit.context, kept.after.as_ref().unwrap_or(&kept.before)),
                llrm_mir::print::body(unit.context, unit.function),
            );
            return preserved;
        }
        let mut held = self.numberings.borrow_mut();
        let named = || unit.function.named_constants().chain(left.named_constants());
        if let Some(one) = held
            .get_mut(&at)
            .filter(|one| one.id == unit.context.numbering() && !named().any(|id| one.split.contains(&id)))
        {
            one.context.append_from(unit.context);
            one.runs.entry(key).or_default().push(Rc::new(Kept { before, settings, read, after, left, notes }));
            levelled(&held, at);
        }
        preserved
    }
}

fn count(
    name: &str,
    taken: bool,
) {
    tally(|now| *(if taken { &mut now.taken } else { &mut now.made }) += 1);
    llrm_support::debug!("reuse", "passes {name} {}", if taken { "taken" } else { "made" });
}

fn tally(add: impl FnOnce(&mut Counts)) {
    COUNTS.with(|counts| {
        let mut now = counts.get();
        add(&mut now);
        counts.set(now);
    });
}

#[cfg(test)]
#[path = "reuse_tests.rs"]
mod tests;
