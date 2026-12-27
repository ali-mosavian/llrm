//! What each pass found nothing to do on, kept from one run of the pipeline
//! over a body to the next: a body goes through its pipeline again only where
//! something a pass read of it has changed.
//!
//! # How it works
//! A pass that changed nothing is noted as it runs: the parts of the module's
//! facts it read (`llrm_mir::passes::read`, noted by the analyses it asks for
//! and by what it asks of the proxy). When a run ends, each such pass that no
//! edit has reached since (`FunctionPass::reads`, `llrm_mir::footprint`) is
//! recorded for the body's history and its name: the point in the change log,
//! and a number for each part of what it could read outside the body (`slice`).
//! Asked to run again, the pass is skipped when the record holds: the body's
//! own attributes and every part the pass read are the same, and the edits
//! logged since reach nothing it reads. A pass that does change the body drops
//! its record.
//!
//! The body's own are its attributes. The parts are, for each global the body
//! names (a callee, a variable it takes the address of, one a call's `!callees`
//! lists): its declaration; what the callee does to memory and the registers
//! its call keeps; its summary; and, of the module, what the globals analysis
//! holds of those globals and what calling back into the module does. A callee
//! is taken by what is known of it, not by its id: a call sent to a copy that
//! is known to do the same is the same fact.
//!
//! An edit that a stage vouches for (`Settled::vouch`) is left out of what the
//! edits reach: a call sent to a copy of its callee whose attributes are the
//! same, an argument dropped that nothing else read. The facts' numbers check
//! the vouching: a copy that does something else is another number.
//!
//! ```text
//!   first run     fold gvn decide ...  idle   → records at mark 40, facts F
//!   stage edits   call g → call g.constprop.1   (vouched, g and its copy: F)
//!   second run    fold gvn decide ...  F same, nothing since reaches them → skipped
//!   a callee's memory effects change
//!   third run     F differs → each pass runs
//! ```
//!
//! `LLRM_CHECK_SETTLED=1` runs every pass that would be skipped and fails if
//! it changes the body.
//!
//! # Example
//! A body that calls `@g` is run through the pipeline, and a stage then sends
//! its call to `@g.copy`, a copy with the same attributes:
//!
//! ```mir
//! define i16 @f(i16 %x) {
//! b0:
//!   %a = call i16 @g(i16 %x)
//!   ret i16 %a
//! }
//! ```
//!
//! The second run starts no pass: the facts of the callee are the same and the
//! stage vouched for the edit. Where `@g.copy` writes memory that `@g` does
//! not, the facts differ and every pass runs again.
//!
//! From unit test
//! `test_a_body_run_again_after_a_call_is_sent_to_an_equal_copy_starts_no_pass`
//! in `pipeline_tests.rs`.
//!
//! # Provides
//! `Settled` (the records, held by the module's [`Context`]) and `slice`.
//!
//! # Needs
//! [`llrm_mir::footprint`], [`llrm_analysis::globalsaa`], and the module
//! analyses of the proxy a pass reads (`Outer`).
//!
//! # See also
//! LLVM's preserved analyses and gcc's `TODO_*` flags, which say the same of
//! what a pass needs to look at again; [`crate::pipeline`]'s per-run settled
//! test, which this extends across runs.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use llrm_analysis::manager::{GlobalsAA, Summaries};
use llrm_mir::context::{ConstantId, Context, GlobalId};
use llrm_mir::footprint::{self, Footprint};
use llrm_mir::module::{Change, Function, GlobalKind, Mark, MetadataNode, MetadataOperand, Operand};
use llrm_mir::passes::{Outer, Unit, read};
use llrm_support::hash::HashMap;

/// A module's records: by the body's history and the pass.
#[derive(Default)]
pub struct Settled {
    found: RefCell<HashMap<u64, HashMap<&'static str, Record>>>,
    /// The stretches of a body's change log a stage vouched for, by history:
    /// first position and one past the last.
    sound: RefCell<HashMap<u64, Vec<(usize, usize)>>>,
    /// What the last asked stretch of a log reached, for the passes that ask of
    /// the same stretch one after the other: history, from, to, vouched
    /// stretches, reached.
    last: RefCell<Option<(u64, usize, usize, usize, Footprint)>>,
}

struct Record {
    mark: Mark,
    slice: Slice,
    /// The parts of the module's facts the pass read: the body's own are read
    /// by every pass.
    bits: u8,
}

/// What a body reads outside its instructions: of itself, and of the module.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Slice {
    own: u64,
    /// One number for each part of the module's facts
    /// (`llrm_mir::passes::read`), in the order of its bits; bit 3 is unused.
    parts: [u64; 5],
}

impl Slice {
    /// Whether the parts `bits` are the same in `other`.
    fn agrees(
        &self,
        other: &Self,
        bits: u8,
    ) -> bool {
        self.own == other.own && (0..5).all(|at| bits & (1 << at) == 0 || self.parts[at] == other.parts[at])
    }
}

impl Settled {
    /// Whether `pass` found nothing on `function` as it was, and nothing the
    /// facts or the edits since reach what it reads.
    pub fn holds(
        &self,
        pass: &'static str,
        function: &Function,
        slice: Slice,
        reads: Footprint,
    ) -> bool {
        let now = function.mark();
        let found = self.found.borrow();
        let Some(record) = found.get(&now.lineage()).and_then(|records| records.get(pass)) else {
            return false;
        };
        if !record.slice.agrees(&slice, record.bits) || !now.same_history(record.mark) {
            return false;
        }
        if now.position() == record.mark.position() {
            return true;
        }
        !self.reached(function, record.mark).meets(reads)
    }

    /// What the edits since `from` reach, the vouched ones left out.
    fn reached(
        &self,
        function: &Function,
        from: Mark,
    ) -> Footprint {
        let now = function.mark();
        let stretches = self.sound.borrow().get(&now.lineage()).map_or(0, Vec::len);
        let key = (now.lineage(), from.position(), now.position(), stretches);
        if let Some((a, b, c, d, found)) = *self.last.borrow()
            && (a, b, c, d) == key
        {
            return found;
        }
        let Some(changes) = function.changes_since(from) else { return Footprint::ALL };
        let sound = self.sound.borrow();
        let vouched = sound.get(&now.lineage());
        let reached: Vec<Change> = changes
            .iter()
            .enumerate()
            .filter(|&(at, _)| {
                let at = from.position() + at;
                !vouched.is_some_and(|ranges| ranges.iter().any(|&(from, to)| (from..to).contains(&at)))
            })
            .map(|(_, change)| change.clone())
            .collect();
        let found = footprint::of(function, &reached);
        *self.last.borrow_mut() = Some((key.0, key.1, key.2, key.3, found));
        found
    }

    /// Whether any pass has a record on `function`'s history.
    pub fn knows(
        &self,
        function: &Function,
    ) -> bool {
        self.found.borrow().contains_key(&function.mark().lineage())
    }

    /// The parts of the module's facts `pass` read when it found nothing.
    pub fn bits(
        &self,
        pass: &'static str,
        function: &Function,
    ) -> u8 {
        self.found
            .borrow()
            .get(&function.mark().lineage())
            .and_then(|records| records.get(pass))
            .map_or(0, |record| record.bits)
    }

    /// `pass` found nothing on a body as it was at `mark`, under facts `slice`.
    pub fn note(
        &self,
        pass: &'static str,
        mark: Mark,
        slice: Slice,
        bits: u8,
    ) {
        self.found.borrow_mut().entry(mark.lineage()).or_default().insert(pass, Record { mark, slice, bits });
    }

    /// `pass` changed `function`: what it found is no longer so.
    pub fn forget(
        &self,
        pass: &'static str,
        function: &Function,
    ) {
        if let Some(records) = self.found.borrow_mut().get_mut(&function.mark().lineage()) {
            records.remove(pass);
        }
    }

    /// The edits `function` had between `from` and now are vouched for.
    pub fn vouch(
        &self,
        function: &Function,
        from: Mark,
    ) {
        let now = function.mark();
        if now.same_history(from) && now.position() > from.position() {
            self.sound.borrow_mut().entry(now.lineage()).or_default().push((from.position(), now.position()));
        }
    }
}

/// The hasher of every digest here. SipHash was 1.8 M of a `d_faces` compile:
/// these are compared within a run, and nothing keyed guards them.
fn digest() -> llrm_mir::hash::Fx {
    llrm_mir::hash::Fx::default()
}

/// A number that is the same where a body reads the same outside itself: see
/// the module's text.
pub fn slice(
    unit: &Unit,
    held: &std::rc::Rc<Outer>,
) -> Slice {
    slice_naming(unit, held, &named(&*unit.context, &*unit.function, unit.metadata, held))
}

/// [`slice`] of a body taken to name the globals `named`.
pub(crate) fn slice_naming(
    unit: &Unit,
    held: &std::rc::Rc<Outer>,
    named: &BTreeSet<GlobalId>,
) -> Slice {
    let outer = &**held;
    // What is read here is not what a pass reads.
    let saved = read::swap(0);
    let function = &*unit.function;
    let context = &*unit.context;
    let mut own = digest();
    // What a body says of its parameters for its callers (`initializes`) is a
    // result of its code, not a premise of it.
    let parameters: Vec<Vec<&llrm_mir::opcode::Attribute>> = function
        .parameter_attrs
        .iter()
        .map(|attrs| attrs.iter().filter(|one| !matches!(one, llrm_mir::opcode::Attribute::Initializes(_))).collect())
        .collect();
    let numbered = |value: &dyn Fn(&mut llrm_mir::hash::Fx)| {
        let mut hasher = digest();
        value(&mut hasher);
        hasher.finish()
    };
    let own_parts = [
        numbered(&|hasher| function.attrs.hash(hasher)),
        numbered(&|hasher| parameters.hash(hasher)),
        numbered(&|hasher| (&function.return_attrs, function.calling_convention, function.ty).hash(hasher)),
    ];
    own_parts.hash(&mut own);
    let mut cache = FACTS.with(|cache| cache.take());
    if !cache.outer.as_ref().and_then(std::rc::Weak::upgrade).is_some_and(|then| std::rc::Rc::ptr_eq(&then, held)) {
        cache = Facts { outer: Some(std::rc::Rc::downgrade(held)), ..Facts::default() };
    }
    unit.id.is_some_and(|id| named.contains(&id)).hash(&mut own);
    let summaries = outer.cached_ref::<Summaries>().and_then(|one| one.as_ref().ok());
    let (mut callees, mut known, mut declared) = (Vec::new(), Vec::new(), Vec::new());
    for &id in named {
        let Some(global) = outer.globals.get(id.0 as usize) else { continue };
        if let Some(&(declaration, effects, summary)) = cache.each.get(&id) {
            declared.push(declaration);
            if let Some((effects, summary)) = effects.zip(summary) {
                callees.push(effects);
                known.push(summary);
            }
            continue;
        }
        let mut declaration = digest();
        let mut kept = (None, None);
        match &global.kind {
            GlobalKind::Function(callee) => {
                (
                    global.linkage,
                    &callee.attrs,
                    &callee.return_attrs,
                    callee.calling_convention,
                    // What a parameter says is told by its attributes, not by
                    // where it is.
                    callee.parameter_attrs.iter().filter(|attrs| !attrs.is_empty()).collect::<Vec<_>>(),
                )
                    .hash(&mut declaration);
                let mut effects = digest();
                // The pointer parameters it keeps a copy of are counted, not
                // placed: a parameter nothing reads is the one taken away.
                let pointers = |callee: &llrm_mir::module::Function| -> Vec<bool> {
                    match context.types.get(callee.ty) {
                        llrm_mir::types::Type::Function { parameters, .. } => parameters
                            .iter()
                            .map(|&one| matches!(context.types.get(one), llrm_mir::types::Type::Pointer(_)))
                            .collect(),
                        _ => Vec::new(),
                    }
                };
                let pointer = pointers(callee);
                outer
                    .callees()
                    .get(&id)
                    .map(|one| {
                        (
                            (
                                (one.effects.reads, one.effects.writes),
                                (one.accessible.reads, one.accessible.writes),
                                one.arguments_only,
                                one.returns,
                            ),
                            (one.memset, one.pattern, one.lifetime),
                            one.nocapture
                                .iter()
                                .enumerate()
                                .filter(|(at, kept)| !**kept && pointer.get(*at).copied().unwrap_or(true))
                                .count(),
                        )
                    })
                    .hash(&mut effects);
                outer.kept_across(Some(id)).hash(&mut effects);
                callees.push(effects.finish());
                let mut summary = digest();
                global.name.as_deref().and_then(|name| summaries?.get(name)).hash(&mut summary);
                known.push(summary.finish());
                kept = (Some(effects.finish()), Some(summary.finish()));
            }
            GlobalKind::Variable(variable) => {
                (
                    id,
                    global.name.as_deref(),
                    global.linkage,
                    global.visibility,
                    global.unnamed_addr,
                    global.address_space,
                    (variable.ty, variable.constant, variable.externally_initialized),
                    (variable.initializer, variable.align),
                    outer.sizes().get(&id),
                )
                    .hash(&mut declaration);
            }
        }
        declared.push(declaration.finish());
        cache.each.insert(id, (declaration.finish(), kept.0, kept.1));
    }
    let one_of = |mut numbers: Vec<u64>| {
        numbers.sort_unstable();
        numbers.dedup();
        let mut hasher = digest();
        numbers.hash(&mut hasher);
        hasher.finish()
    };
    let globals =
        outer.cached_ref::<GlobalsAA>().and_then(|one| one.as_ref().ok()).map(|globals| globals.read_by(named));
    let globals = numbered(&|hasher| globals.hash(hasher));
    let slice = Slice { own: own.finish(), parts: [one_of(callees), one_of(known), globals, 0, one_of(declared)] };
    FACTS.with(|held| held.replace(cache));
    read::swap(saved);
    slice
}

/// What the module's analyses say of each global, as of one proxy: made once
/// for the bodies that ask.
#[derive(Default)]
struct Facts {
    /// Weak: the proxy's listing of declarations is brought up to date in
    /// place only while nothing else holds it.
    outer: Option<std::rc::Weak<Outer>>,
    /// Its declaration's number, what the callee does to memory and its
    /// summary.
    each: HashMap<GlobalId, (u64, Option<u64>, Option<u64>)>,
}

thread_local! {
    static FACTS: RefCell<Facts> = RefCell::new(Facts::default());
}

/// The globals `function` names: what it calls, what it takes the address of,
/// what its personality and the module's metadata name.
pub(crate) fn named(
    context: &Context,
    function: &Function,
    metadata: &[llrm_mir::module::MetadataNode],
    outer: &Outer,
) -> BTreeSet<GlobalId> {
    let mut out = named_by_body(context, function);
    // Metadata is only added to in a run: what the proxy saw is read once, and
    // what was added since by each body.
    match metadata.get(outer.metadata.len()..) {
        Some(added) => {
            let seen = outer.memo(0, || {
                METADATA.with_borrow_mut(|held| MetadataNamed(globals_of(context, held.of(&outer.metadata))))
            });
            out.extend(seen.0.iter().copied());
            out.extend(globals_of(context, &constants_of(added)));
        }
        None => out.extend(globals_of(context, &constants_of(metadata))),
    }
    out
}

/// The globals `function`'s personality and operands name, each constant
/// visited once.
pub(crate) fn named_by_body(
    context: &Context,
    function: &Function,
) -> BTreeSet<GlobalId> {
    let mut out = BTreeSet::new();
    let mut seen = llrm_analysis::globalsaa::Visited::default();
    if let Some(one) = function.personality {
        llrm_analysis::globalsaa::embedded_once(context, one, &mut seen, &mut out);
    }
    for (_, inst) in function.walk() {
        for operand in &function.instruction(inst).operands {
            if let Operand::Constant(id) = operand {
                llrm_analysis::globalsaa::embedded_once(context, *id, &mut seen, &mut out);
            }
        }
    }
    out
}

/// The globals the metadata of one proxy names.
struct MetadataNamed(BTreeSet<GlobalId>);

fn globals_of(
    context: &Context,
    constants: &[ConstantId],
) -> BTreeSet<GlobalId> {
    let mut out = BTreeSet::new();
    constants.iter().for_each(|&one| llrm_analysis::globalsaa::embedded(context, one, &mut out));
    out
}

/// The constants the metadata last asked of names. Not the globals: one that
/// goes renumbers those after it and leaves the metadata as it was.
#[derive(Default)]
struct MetadataConstants {
    /// Held to be told from another module's.
    nodes: Rc<Vec<MetadataNode>>,
    constants: Vec<ConstantId>,
}

impl MetadataConstants {
    fn of(
        &mut self,
        nodes: &Rc<Vec<MetadataNode>>,
    ) -> &[ConstantId] {
        if !Rc::ptr_eq(&self.nodes, nodes) {
            *self = Self { nodes: Rc::clone(nodes), constants: constants_of(nodes) };
        }
        &self.constants
    }
}

thread_local! {
    static METADATA: RefCell<MetadataConstants> = RefCell::default();
    static METADATA_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many metadata nodes this thread has read for the globals they name.
pub fn metadata_read() -> usize {
    METADATA_READ.with(std::cell::Cell::get)
}

/// The constants `nodes` name, each once.
fn constants_of(nodes: &[MetadataNode]) -> Vec<ConstantId> {
    METADATA_READ.with(|read| read.set(read.get() + nodes.len()));
    let operands = nodes.iter().flat_map(|node| &node.operands);
    let constants: BTreeSet<ConstantId> = operands
        .filter_map(|operand| match operand {
            MetadataOperand::Constant(id) => Some(*id),
            _ => None,
        })
        .collect();
    constants.into_iter().collect()
}

#[cfg(test)]
mod tests {
    /// The digests were `DefaultHasher`, SipHash13 over every attribute of a
    /// body at each slice. Does not compile for any other hasher type.
    #[test]
    fn test_digests_are_fx() {
        use std::hash::{Hash, Hasher};
        let mut hasher: llrm_mir::hash::Fx = super::digest();
        7u32.hash(&mut hasher);
        let mut by_hand = llrm_mir::hash::Fx::default();
        7u32.hash(&mut by_hand);
        assert_eq!(hasher.finish(), by_hand.finish());
    }

    /// A body that names one global in each of its stores.
    fn stores(count: usize) -> llrm_mir::module::Module {
        let body: String = (0..count).map(|_| "  store i32 1, ptr @g\n").collect();
        llrm_mir::parse::module(&format!("@g = global i32 0\ndefine void @f() {{\nb0:\n{body}  ret void\n}}\n"))
            .expect("parses")
    }

    /// `slice` walked every operand of the body and visited its constant
    /// again each time: 55,362 visits in a jpeg_single compile, 0.34% of it.
    /// The visits are one per distinct constant, whatever the body's size.
    #[test]
    fn test_the_globals_a_body_names_cost_a_visit_per_constant_not_per_operand() {
        let visits = |count: usize| {
            let module = stores(count);
            let f = module.globals.iter().find_map(|one| one.function()).expect("a function");
            let before = llrm_mir::counts::get(llrm_mir::counts::Event::ConstantsEmbedded);
            let named = super::named_by_body(&module.context, f);
            assert_eq!(named.len(), 1);
            llrm_mir::counts::get(llrm_mir::counts::Event::ConstantsEmbedded) - before
        };
        let (small, large) = (visits(20), visits(400));
        assert_eq!(small, large, "visits grew with the operands: {small} for 20, {large} for 400");
    }

    const IR: &str = "@a = global i16 0\n@b = global i16 0\n\
        define i16 @f() {\nb:\n  ret i16 0\n}\n\
        !0 = !{ptr @a}\n!1 = !{ptr @b}\n!llrm.test = !{!0, !1}\n";

    /// The slice of the module's only body under `outer`, as a pass at the
    /// start of a function sees it.
    fn slice_of(
        module: &mut llrm_mir::module::Module,
        outer: &std::rc::Rc<llrm_mir::passes::Outer>,
    ) -> super::Slice {
        use llrm_mir::module::{GlobalKind, Module};
        use llrm_mir::passes::{Declared, Unit};
        let layout = llrm_mir::datalayout::DataLayout::default();
        let mut declared = Declared::of(module);
        let Module { context, globals, metadata, .. } = module;
        let function = globals
            .iter_mut()
            .find_map(|one| match &mut one.kind {
                GlobalKind::Function(function) => Some(function),
                _ => None,
            })
            .expect("a function");
        let unit = Unit { context, layout: &layout, function, id: None, metadata, declared: &mut declared };
        super::slice(&unit, outer)
    }

    /// Metadata is added to in a run (inlining a body with `!llvm.loop` or
    /// `!srcloc`, intrinsic lowering, any pass that attaches a node): a global
    /// named by a node added after the proxy was made is read by the body, so
    /// the slice must see it. A scan cached for the proxy and never dropped
    /// returned the slice from before the node (0.9G of 28G instructions saved
    /// by the cache at 1200 functions).
    #[test]
    fn a_node_added_after_the_proxy_changes_the_slice() {
        let mut module = crate::testing::parsed(IR);
        let added = module.metadata.pop().expect("two nodes");
        let outer = std::rc::Rc::new(llrm_mir::passes::Outer::of(&module, None));
        let before = slice_of(&mut module, &outer);
        module.metadata.push(added);
        assert_ne!(slice_of(&mut module, &outer).parts[4], before.parts[4], "the node naming @b was not seen");
    }

    /// Kept as constants alone, each body looked at all of them again: 1% of an
    /// -O3 compile where one proxy serves many bodies.
    #[test]
    fn the_constants_the_metadata_names_are_looked_at_once_for_a_proxy() {
        let mut module = crate::testing::parsed(IR);
        let outer = std::rc::Rc::new(llrm_mir::passes::Outer::of(&module, None));
        let looked = || llrm_mir::counts::get(llrm_mir::counts::Event::ConstantsEmbedded);
        let before = looked();
        slice_of(&mut module, &outer);
        let first = looked() - before;
        slice_of(&mut module, &outer);
        assert_eq!(looked() - before - first, first - 2, "@a and @b were looked at again");
    }

    /// Every node was read again for each proxy, and a change of any
    /// declaration makes one: 2.4 M visits in one module's -Os compile.
    #[test]
    fn the_metadata_is_read_once_while_it_stands() {
        let mut module = crate::testing::parsed(IR);
        let program = llrm_mir::program::ProgramProxy::of(&module, std::rc::Rc::new(llrm_mir::target::Neutral));
        let mut analyses = llrm_mir::passes::ModuleAnalyses::new(program);
        let first = analyses.outer(&module);
        let before = super::metadata_read();
        slice_of(&mut module, &first);
        slice_of(&mut module, &first);
        module.function_mut("f").expect("@f").1.attrs.push(llrm_mir::opcode::Attribute::Flag("cold".into()));
        analyses.invalidate(&llrm_mir::passes::PreservedAnalyses::none());
        let second = analyses.outer(&module);
        assert!(!std::rc::Rc::ptr_eq(&first, &second), "the premise: another proxy");
        slice_of(&mut module, &second);
        assert_eq!(super::metadata_read() - before, module.metadata.len());
    }

    /// Once a pass had added a node, each body read all of the module's again.
    #[test]
    fn a_node_added_is_read_without_the_ones_before_it() {
        let mut module = crate::testing::parsed(IR);
        let added = module.metadata.pop().expect("two nodes");
        let outer = std::rc::Rc::new(llrm_mir::passes::Outer::of(&module, None));
        slice_of(&mut module, &outer);
        module.metadata.push(added);
        let before = super::metadata_read();
        slice_of(&mut module, &outer);
        assert_eq!(super::metadata_read() - before, 1);
    }

    /// A global that goes renumbers those after it, and the metadata still
    /// names what it did.
    #[test]
    fn a_global_renumbered_is_followed_through_the_metadata() {
        let mut module = crate::testing::parsed(IR);
        let first = llrm_mir::passes::Outer::of(&module, None);
        let named = |module: &llrm_mir::module::Module| {
            let f = module.globals.iter().find_map(|one| one.function()).expect("a function");
            // Another proxy of the same metadata.
            super::named(&module.context, f, &module.metadata, &first.clone())
                .into_iter()
                .map(|one| one.0)
                .collect::<Vec<_>>()
        };
        assert_eq!(named(&module), [0, 1]);
        module.context.renumber_globals(&|one| one.0.checked_sub(1).map(llrm_mir::context::GlobalId));
        assert_eq!(named(&module), [0]);
    }
}
