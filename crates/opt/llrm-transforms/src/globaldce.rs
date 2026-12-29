//! Delete the module's own bodies and variables that nothing live names.
//!
//! # How it works
//! A definition is a root when it is not deletable: a declaration, a global
//! with external linkage, one the program exports (an entry point), or one the
//! object's layout holds (`!llrm.kept`). Only internal and private definitions
//! can be deleted, since no other module can name them.
//!
//! Liveness is a worklist from the roots. A live variable makes live every
//! global its initializer names; a live function makes live every global named
//! by its constant operands and its personality. Names are found through
//! constant expressions (`globalsaa::embedded`), and a name in one module also
//! makes live the definition the program resolves it to in another.
//!
//! ```mermaid
//! %%{init: {'theme':'base','themeVariables':{'fontFamily':'Segoe UI, Helvetica Neue, Arial, DejaVu Sans, sans-serif','fontSize':'15px','primaryColor':'#475569','primaryTextColor':'#ffffff','primaryBorderColor':'#334155','lineColor':'#64748b','secondaryColor':'#475569','tertiaryColor':'transparent','clusterBkg':'transparent','clusterBorder':'#64748b','edgeLabelBackground':'#334155','textColor':'#64748b','titleColor':'#64748b'},'flowchart':{'curve':'basis','nodeSpacing':38,'rankSpacing':52,'padding':16,'wrappingWidth':360,'htmlLabels':true,'useMaxWidth':true}}}%%
//! flowchart LR
//!   classDef src fill:#2563eb,stroke:#1e40af,stroke-width:2px,color:#ffffff,rx:12px,ry:12px
//!   classDef opt fill:#ea580c,stroke:#9a3412,stroke-width:2px,color:#ffffff,rx:12px,ry:12px
//!   classDef warn fill:#dc2626,stroke:#991b1b,stroke-width:2px,color:#ffffff,rx:12px,ry:12px
//!   linkStyle default stroke:#64748b,stroke-width:2.2px
//!   r["<b>roots</b><br/><small>declarations, exported, kept</small>"]:::src
//!   l["<b>live</b>"]:::opt
//!   m["<b>more live</b>"]:::opt
//!   d["<b>internal definitions</b><br/><small>not reached: deleted</small>"]:::warn
//!   r --> l
//!   l -->|"initializer, operands,<br/>personality name"| m
//! ```
//!
//! *Liveness from the roots*
//!
//! A declaration is never deleted: naming one asks the linker for it.
//!
//! `Remove` renumbers the module's globals. `Empty` does not: it leaves a dead
//! one as a declaration with no name, which a later `Remove` deletes. The
//! program analyses are invalidated by both.
//!
//! # Example
//! Before, with `@entered` in `!llrm.entries` and `@kept` in `!llrm.kept`:
//!
//! ```mir
//! @table = internal global [2 x i16] [i16 1, i16 2]
//! @unused = internal global i16 7
//! @kept = internal global i16 9
//! declare i16 @outside()
//!
//! define internal i16 @helper() {
//! b:
//!   %v = load i16, ptr @table
//!   ret i16 %v
//! }
//!
//! define internal i16 @orphan() {
//! b:
//!   %v = load i16, ptr @unused
//!   %w = call i16 @outside()
//!   ret i16 %v
//! }
//!
//! ; ... @entered, and @f which calls @helper
//! ```
//!
//! After:
//!
//! ```mir
//! @table = internal global [2 x i16] [i16 1, i16 2]
//! @kept = internal global i16 9
//!
//! declare i16 @outside()
//!
//! define internal i16 @helper() {
//! b:
//!   %v = load i16, ptr @table
//!   ret i16 %v
//! }
//!
//! ; ... @entered and @f unchanged
//! ```
//!
//! `@orphan` and the `@unused` it alone reads are deleted; the declaration
//! stays.
//!
//! From unit test `test_what_nothing_live_names_is_deleted` in
//! `globaldce_tests.rs`.
//!
//! # Runs
//! Twice, as a program pass: after the interprocedural step, so the bodies that
//! inlining made unreachable are not worked on, and before selection. The first
//! is `Empty` where the compile keeps its runs for another build of the module
//! (`crate::reuse`), else `Remove`. Not run at -O0.
//!
//! # See also
//! LLVM's GlobalDCE.

use std::collections::BTreeSet;

use llrm_analysis::globalsaa::embedded;
use llrm_analysis::manager::{GlobalsAA, GlobalsModRefAnalysis};
use llrm_mir::callgraph::Defined;
use llrm_mir::context::GlobalId;
use llrm_mir::module::{GlobalKind, GlobalName, GlobalValue, Linkage, Operand};
use llrm_mir::program::{Program, ProgramAnalyses, ProgramPass};
use llrm_mir::stated;

/// What is done with a global nothing live names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GlobalDce {
    /// It is left a declaration, and every global keeps its id, as LLVM's keep
    /// their address: the function passes after it read the ids an earlier
    /// build of the module did (`crate::reuse`). A later `Remove` takes it.
    Empty,
    /// It is gone, and those after it are renumbered.
    Remove,
}

impl ProgramPass for GlobalDce {
    fn name(&self) -> &'static str {
        "globaldce"
    }

    fn run(
        &mut self,
        program: &mut Program,
        analyses: &mut ProgramAnalyses,
    ) -> Result<(), String> {
        let live = live(program);
        let mut changed = false;
        for (at, module) in program.modules.iter_mut().enumerate() {
            let dead: Vec<bool> = (0..)
                .zip(&module.globals)
                .map(|(id, one)| {
                    let taken = if *self == Self::Empty { local(one) && defined(one) } else { local(one) };
                    taken && !live.contains(&(at, GlobalId(id)))
                })
                .collect();
            if !dead.contains(&true) {
                continue;
            }
            changed = true;
            match self {
                Self::Remove => module.retain_globals(&|id| !dead[id.0 as usize]),
                Self::Empty => {
                    module.globals.iter_mut().zip(&dead).filter(|(_, dead)| **dead).for_each(|(one, _)| empty(one));
                }
            }
        }
        if changed {
            analyses.invalidate();
            // They hold what was deleted, and by `Remove` old ids: LLVM's
            // value handles drop it, these cannot be brought along.
            analyses.abandon::<GlobalsAA>();
            analyses.abandon::<GlobalsModRefAnalysis>();
        }
        Ok(())
    }
}

/// Whether `global` has a body or an initializer.
fn defined(global: &GlobalValue) -> bool {
    match &global.kind {
        GlobalKind::Function(function) => !function.is_declaration(),
        GlobalKind::Variable(variable) => variable.initializer.is_some(),
    }
}

/// Whether [`empty`] left `global`.
fn emptied(global: &GlobalValue) -> bool {
    global.name.is_none() && !defined(global)
}

/// Whether no other module can name `global`: this pass may delete it.
fn local(global: &GlobalValue) -> bool {
    matches!(global.linkage, Linkage::Internal | Linkage::Private) || emptied(global)
}

/// `Function::deleteBody`, and as much of a variable: an external declaration,
/// here without the name, which another module may define.
fn empty(global: &mut GlobalValue) {
    global.name = GlobalName::default();
    global.linkage = Linkage::External;
    match &mut global.kind {
        GlobalKind::Function(function) => **function = function.declaration(),
        GlobalKind::Variable(variable) => variable.initializer = None,
    }
}

/// The definitions outside code may reach, those the layout holds, and
/// those a live one names, transitively.
pub fn live(program: &Program) -> BTreeSet<Defined> {
    let mut pending = Vec::new();
    let exports = program.exports();
    for (at, module) in program.modules.iter().enumerate() {
        pending.extend(stated::about(module, stated::KEPT).into_iter().map(|id| (at, id)));
        for (index, global) in module.globals.iter().enumerate() {
            if !local(global) || !emptied(global) && exports.exported(global) {
                pending.push((at, GlobalId(index as u32)));
            }
        }
    }
    let mut live = BTreeSet::new();
    while let Some((at, id)) = pending.pop() {
        if !live.insert((at, id)) {
            continue;
        }
        let module = &program.modules[at];
        let mut named = BTreeSet::new();
        match &module.global(id).kind {
            GlobalKind::Variable(variable) => {
                variable.initializer.iter().for_each(|&one| embedded(&module.context, one, &mut named))
            }
            GlobalKind::Function(function) => {
                function.personality.iter().for_each(|&one| embedded(&module.context, one, &mut named));
                for (_, inst) in function.walk() {
                    for operand in &function.instruction(inst).operands {
                        if let Operand::Constant(one) = operand {
                            embedded(&module.context, *one, &mut named);
                        }
                    }
                }
            }
        }
        for one in named {
            pending.push((at, one));
            pending.extend(program.definition(at, one));
        }
    }
    live
}
