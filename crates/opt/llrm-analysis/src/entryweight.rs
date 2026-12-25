//! How often a function runs: the frequency of a block over its function's
//! entry (`BlockFrequencyInfo` over `BranchProbabilityInfo`, as the inliner's
//! `GetBFI` has it) and, from the direct calls to a function, how many times it
//! runs per run of the program.
//!
//! # Example
//! A local function called from a block four times as frequent as its caller's
//! entry, the caller running once, runs about four times.
//!
//! ```text
//! define internal void @f()      ; only caller: @main, runs once
//! @main: loop body (freq 4 x entry) -> call @f
//! entry_weight(@f) = 4 * 1 = 4.0   ; an outside caller gives at least 1
//! ```

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use llrm_mir::callgraph::{Callers, CallersOf};
use llrm_mir::context::GlobalId;
use llrm_mir::datalayout::DataLayout;
use llrm_mir::facts::Fact;
use llrm_mir::module::{BlockId, Function, GlobalKind, Linkage, Mark, Module};
use llrm_mir::opcode::Opcode;
use llrm_support::hash::HashMap;

use crate::blockfreq::BlockFrequencies;
use crate::effects;

fn local(linkage: Linkage) -> bool {
    matches!(linkage, Linkage::Internal | Linkage::Private)
}

/// `BlockFrequencyInfo` of `caller` as the inliner's `GetBFI` gives it: over
/// `BranchProbabilityInfo` (D1).
pub fn caller_frequencies(
    module: &Module,
    layout: &DataLayout,
    caller: &Function,
) -> BlockFrequencies {
    let bpi = crate::bpi::BranchProbabilityInfo::of(
        crate::bpi::Module {
            context: &module.context,
            declarations: &module.globals,
            metadata: &module.metadata,
            layout,
        },
        caller,
    );
    BlockFrequencies::of_bpi(caller, &bpi)
}

/// What [`entry_weight`] reads of a module's bodies: the [`caller_frequencies`]
/// of its functions, each kept while its body and what they read of the module
/// stay as they were (the pin's `GetBFI` reads an analysis its manager keeps),
/// and who calls whom. For one stretch of passes in which no global is
/// renumbered. `LLRM_MEMO_VERIFY=1`: what is taken is made again and must be
/// equal.
#[derive(Default)]
pub struct Frequencies {
    tables: RefCell<HashMap<GlobalId, (Mark, u64, Rc<BlockFrequencies>)>>,
    callers: RefCell<Callers>,
}

impl Frequencies {
    pub fn of(
        &self,
        module: &Module,
        layout: &DataLayout,
        id: GlobalId,
        function: &Function,
    ) -> Rc<BlockFrequencies> {
        let (mark, outside) = (function.mark(), read_outside(module, function));
        let held =
            self.tables.borrow().get(&id).filter(|one| one.0 == mark && one.1 == outside).map(|one| one.2.clone());
        if let Some(held) = held {
            if llrm_support::env_flag!("LLRM_MEMO_VERIFY") {
                assert!(
                    *held == caller_frequencies(module, layout, function),
                    "LLRM_MEMO_VERIFY: the frequencies kept of @{} are not its own",
                    module.global(id).name.as_deref().unwrap_or("?")
                );
            }
            return held;
        }
        let made = Rc::new(caller_frequencies(module, layout, function));
        self.tables.borrow_mut().insert(id, (mark, outside, made.clone()));
        made
    }
}

/// A number for what `BranchProbabilityInfo` reads outside the body of
/// `function`: the facts its calls' callees state and its branches' `prof`
/// nodes.
fn read_outside(
    module: &Module,
    function: &Function,
) -> u64 {
    let mut hasher = llrm_mir::hash::Fx::default();
    for (_, inst) in function.walk() {
        let one = function.instruction(inst);
        if matches!(one.opcode, Opcode::Call(_) | Opcode::Invoke(_)) {
            [Fact::ThreeWayCompare, Fact::NoReturn, Fact::Cold]
                .map(|fact| effects::states(&module.context, &module.globals, function, inst, fact))
                .hash(&mut hasher);
        }
        for (_, node) in one.metadata.iter().filter(|(kind, _)| kind == "prof") {
            module.metadata.get(node.0 as usize).map(|node| &node.operands).hash(&mut hasher);
        }
    }
    hasher.finish()
}

/// `block`'s frequency over the entry's; none where the entry's is 0.
pub fn relative_to_entry(
    frequencies: &BlockFrequencies,
    block: BlockId,
) -> Option<f64> {
    (frequencies.get_entry_freq().get_frequency() > 0).then(|| frequencies.relative_to_entry(block))
}

/// How many times `function` runs per run of the program, estimated from the
/// calls to it: the sum over its direct call sites of the site's frequency
/// over its function's entry, times that function's own count, up to
/// `ENTRY_DEPTH` calls. A function with an outside caller (not local, or its
/// address taken) or none runs at least once. Capped at `ENTRY_CAP`.
pub fn entry_weight(
    module: &Module,
    layout: &DataLayout,
    function: GlobalId,
    addressed: &BTreeSet<GlobalId>,
    frequencies: &Frequencies,
) -> f64 {
    const ENTRY_DEPTH: usize = 8;
    const ENTRY_CAP: f64 = 256.0;
    fn weight(
        module: &Module,
        layout: &DataLayout,
        callers: &CallersOf,
        function: GlobalId,
        addressed: &BTreeSet<GlobalId>,
        depth: usize,
        visiting: &mut Vec<GlobalId>,
        frequencies: &Frequencies,
    ) -> f64 {
        let outside = !local(module.global(function).linkage) || addressed.contains(&function);
        if depth == 0 {
            return 1.0;
        }
        visiting.push(function);
        let mut total = 0.0;
        for (&caller_id, sites) in callers.get(&function).into_iter().flatten() {
            if visiting.contains(&caller_id) {
                continue;
            }
            let GlobalKind::Function(caller) = &module.global(caller_id).kind else { continue };
            let inner = weight(module, layout, callers, caller_id, addressed, depth - 1, visiting, frequencies);
            let table = frequencies.of(module, layout, caller_id, caller);
            for &call in sites {
                let local = caller.parent(call).and_then(|block| relative_to_entry(&table, block)).unwrap_or(1.0);
                total += local * inner;
            }
        }
        visiting.pop();
        if outside || total == 0.0 { total.max(1.0) } else { total }
    }
    let mut callers = frequencies.callers.borrow_mut();
    let callers = callers.of(module);
    if llrm_support::env_flag!("LLRM_MEMO_VERIFY") {
        assert!(callers == Callers::default().of(module), "LLRM_MEMO_VERIFY: the callers kept are not the module's");
    }
    weight(module, layout, callers, function, addressed, ENTRY_DEPTH, &mut Vec::new(), frequencies).min(ENTRY_CAP)
}

#[cfg(test)]
mod tests {
    use llrm_mir::callgraph;

    use super::*;

    /// Every caller reached read each body of the module again for the calls
    /// of that one: 8 levels of helpers, each called by the two of the next,
    /// read 2,287 bodies for one weight (3.9% of a module's -Os compile). Each
    /// body is read once; the weight is what it was.
    #[test]
    fn a_weight_reads_each_body_once() {
        let mut text = String::new();
        for level in 0..8 {
            for side in ["a", "b"] {
                text += &format!("define internal void @{side}{level}() {{\n");
                if level > 0 {
                    text += &format!("  call void @a{0}()\n  call void @b{0}()\n", level - 1);
                }
                text += "  ret void\n}\n";
            }
        }
        let module = llrm_mir::parse::module(&text).expect("the text parses");
        let layout = DataLayout::default();
        let id = |name: &str| {
            GlobalId(module.globals.iter().position(|one| one.name.as_deref() == Some(name)).expect("defined") as u32)
        };
        let before = callgraph::body_reads();
        // Both of the level above call it, and so on up: 2^7 paths of one
        // call each.
        assert_eq!(entry_weight(&module, &layout, id("a0"), &BTreeSet::new(), &Frequencies::default()), 128.0);
        let read = callgraph::body_reads() - before;
        assert_eq!(read, module.globals.len(), "bodies read");
    }

    /// The inliner weighs the caller of each site it prices, and each weight
    /// read every body of the module for its calls: 98 of the 4,232 Minstr of
    /// 128 functions and their calls. A second weight over the same bodies
    /// reads none.
    #[test]
    fn the_calls_of_a_body_are_read_once_for_every_weight() {
        let text = "define internal void @leaf() {
  ret void
}
define internal void @mid() {
  call void @leaf()
  ret void
}
define void @top() {
  call void @mid()
  call void @mid()
  ret void
}
";
        let module = llrm_mir::parse::module(text).expect("the text parses");
        let (layout, held) = (DataLayout::default(), Frequencies::default());
        let weight = |id| entry_weight(&module, &layout, GlobalId(id), &BTreeSet::new(), &held);
        let before = callgraph::body_reads();
        assert_eq!([weight(0), weight(1), weight(2)], [2.0, 2.0, 1.0]);
        assert_eq!(callgraph::body_reads() - before, module.globals.len(), "bodies read for three weights");
    }

    /// The inliner made the frequencies of every other caller of a callee for
    /// each site it priced, over bodies that had not changed: 1.3% of an x86-32
    /// -Os compile of 126 C modules. Made once; again where the body or a
    /// callee's facts change.
    #[test]
    fn the_frequencies_of_a_body_are_made_once_until_what_they_read_changes() {
        let text = "declare void @log()
define void @f(i16 %x) {
b0:
  %c = icmp slt i16 %x, 7
  br i1 %c, label %b1, label %b2

b1:
  call void @log()
  br label %b2

b2:
  ret void
}
";
        let mut module = llrm_mir::parse::module(text).expect("the text parses");
        let (layout, held) = (DataLayout::default(), Frequencies::default());
        let asked = |module: &Module| {
            let made = llrm_mir::counts::get(llrm_mir::counts::Event::BranchProbabilities);
            let function = module.global(GlobalId(1)).function().expect("@f");
            let found = held.of(module, &layout, GlobalId(1), function);
            let made = llrm_mir::counts::get(llrm_mir::counts::Event::BranchProbabilities) - made;
            assert_eq!(*found, caller_frequencies(module, &layout, function), "not the body's own");
            (made, found)
        };
        let (made, before) = asked(&module);
        assert_eq!(made, 1);
        assert_eq!(asked(&module).0, 0, "made again of a body that had not changed");

        let GlobalKind::Function(log) = &mut module.globals[0].kind else { panic!("@log") };
        log.attrs.push(llrm_mir::opcode::Attribute::Flag("cold".into()));
        let (made, after) = asked(&module);
        assert_eq!(made, 1, "a callee turned cold");
        assert!(before != after, "premise: the call's block runs less where its callee is cold");
    }
}
