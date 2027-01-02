//! What a front end states of a module's globals that LLVM has no attribute
//! for: named metadata, a node for each statement, about its first operand.
//!
//! - `!llrm.entries`: a function outside code calls whatever its linkage.
//! - `!llrm.kept`: a global the object's layout holds though nothing names it.
//! - `!llrm.named`: a cell of the runtime's, which outside code names and never
//!   takes the address of.
//! - `!llrm.writes`: a routine of the runtime's, and the named cells it writes.
//!
//! `llvm.used` and `llvm.compiler.used` would say more than the first two: that
//! code the compiler cannot see may use the global in any way.
//!
//! # Example
//! `!llrm.entries = !{!0}` with `!0 = !{ptr @main}`.

use std::collections::BTreeSet;

use crate::context::{ConstantKind, GlobalId};
use crate::module::{MetadataId, MetadataNode, MetadataOperand, Module};

pub const ENTRIES: &str = "llrm.entries";
pub const KEPT: &str = "llrm.kept";
pub const NAMED: &str = "llrm.named";
pub const WRITES: &str = "llrm.writes";

/// The first operand and the rest of each node of `list`, as globals.
pub fn listed(
    module: &Module,
    list: &str,
) -> Vec<(Option<GlobalId>, BTreeSet<GlobalId>)> {
    let global = |operand: &MetadataOperand| match operand {
        MetadataOperand::Constant(id) => match module.context.get(*id).kind {
            ConstantKind::Global(global) => Some(global),
            _ => None,
        },
        _ => None,
    };
    let nodes = module.named_metadata.iter().filter(|(one, _)| one == list).flat_map(|(_, nodes)| nodes);
    nodes
        .map(|node| {
            let operands = &module.metadata[node.0 as usize].operands;
            (operands.first().and_then(global), operands.iter().skip(1).filter_map(global).collect())
        })
        .collect()
}

/// The globals `list` is about.
pub fn about(
    module: &Module,
    list: &str,
) -> BTreeSet<GlobalId> {
    listed(module, list).into_iter().filter_map(|(global, _)| global).collect()
}

/// `statements` added to `list`, each its global first.
pub fn state(
    module: &mut Module,
    list: &str,
    statements: impl IntoIterator<Item = Vec<GlobalId>>,
) {
    let mut nodes = Vec::new();
    for globals in statements {
        let operands = globals.into_iter().map(|one| MetadataOperand::Constant(module.reference(one))).collect();
        module.metadata.push(MetadataNode { distinct: false, operands });
        nodes.push(MetadataId(module.metadata.len() as u32 - 1));
    }
    if !nodes.is_empty() {
        module.named_metadata.push((list.to_owned(), nodes));
    }
}

/// `module` with what `runtime` states of the globals `module` has: a
/// statement about one it lacks is left out, and so is one's mention of
/// another it lacks.
pub fn restate(
    module: &mut Module,
    runtime: &Module,
) {
    for list in [ENTRIES, KEPT, NAMED, WRITES] {
        let here = |id: GlobalId| module.named(runtime.global(id).name.as_deref()?);
        let statements = listed(runtime, list)
            .into_iter()
            .filter_map(|(about, rest)| {
                Some(std::iter::once(here(about?)?).chain(rest.into_iter().filter_map(here)).collect())
            })
            .collect::<Vec<_>>();
        state(module, list, statements);
    }
}

#[cfg(test)]
#[path = "stated_tests.rs"]
mod tests;
