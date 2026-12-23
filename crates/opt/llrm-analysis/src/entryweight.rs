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

use std::collections::{BTreeMap, BTreeSet};

use llrm_mir::callgraph;
use llrm_mir::context::GlobalId;
use llrm_mir::datalayout::DataLayout;
use llrm_mir::module::{BlockId, Function, GlobalKind, InstId, Linkage, Module};
use llrm_support::hash::HashMap;

use crate::blockfreq::BlockFrequencies;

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
) -> f64 {
    const ENTRY_DEPTH: usize = 8;
    const ENTRY_CAP: f64 = 256.0;
    let mut frequencies: HashMap<GlobalId, BlockFrequencies> = HashMap::default();
    fn weight(
        module: &Module,
        layout: &DataLayout,
        callers: &BTreeMap<GlobalId, Vec<(GlobalId, InstId)>>,
        function: GlobalId,
        addressed: &BTreeSet<GlobalId>,
        depth: usize,
        visiting: &mut Vec<GlobalId>,
        frequencies: &mut HashMap<GlobalId, BlockFrequencies>,
    ) -> f64 {
        let outside = !local(module.global(function).linkage) || addressed.contains(&function);
        if depth == 0 {
            return 1.0;
        }
        visiting.push(function);
        let mut total = 0.0;
        let calls = callers.get(&function).map_or(&[][..], Vec::as_slice);
        for sites in calls.chunk_by(|one, next| one.0 == next.0) {
            let caller_id = sites[0].0;
            if visiting.contains(&caller_id) {
                continue;
            }
            let GlobalKind::Function(caller) = &module.global(caller_id).kind else { continue };
            let inner = weight(module, layout, callers, caller_id, addressed, depth - 1, visiting, frequencies);
            let table = frequencies.entry(caller_id).or_insert_with(|| caller_frequencies(module, layout, caller));
            for &(_, call) in sites {
                let local = caller.parent(call).and_then(|block| relative_to_entry(table, block)).unwrap_or(1.0);
                total += local * inner;
            }
        }
        visiting.pop();
        if outside || total == 0.0 { total.max(1.0) } else { total }
    }
    weight(
        module,
        layout,
        &callgraph::callers(module),
        function,
        addressed,
        ENTRY_DEPTH,
        &mut Vec::new(),
        &mut frequencies,
    )
    .min(ENTRY_CAP)
}

#[cfg(test)]
mod tests {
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
        assert_eq!(entry_weight(&module, &layout, id("a0"), &BTreeSet::new()), 128.0);
        let read = callgraph::body_reads() - before;
        assert_eq!(read, module.globals.len(), "bodies read");
    }
}
