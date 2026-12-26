//! The functions one compile has lowered, kept for the builds its trials make.
//!
//! A trial builds the module again with one decision reversed, and most
//! functions come out as they were. A function is taken from an earlier build
//! where every input its lowering reads is the same:
//!
//! - its printed IR, header and body: the attributes, `optsize`/`minsize` and
//!   `target-features` among them;
//! - the headers of the defined functions it names, the variables and the
//!   declarations (`Texts::text`), and no other global of the module: a trial
//!   that adds a table or drops a declaration leaves the rest as they were;
//! - the module around them (`llrm_mir::print::around`): the data layout,
//!   types, metadata;
//! - the target's settings for the build (`Key::settings`): the level and each
//!   trial switch the backend reads;
//! - each fact of another function its lowering read (a callee's written
//!   registers, a constant pool's state), checked again at the take.
//!
//! `LLRM_MEMO_VERIFY=1`: every function a build would take is lowered again
//! and must come out equal; a difference panics. `LLRM_NO_REUSE=1`: nothing
//! is taken, what a build with reuse must give the same bytes as (a read
//! missed in a function's replay shows only there).
//!
//! # Used by
//! `llrm_arm64::lowered` and `assemble::memoized` (x86), for every -Os
//! trial build; the 6502's `tail`.
//!
//! # Example
//! An -Os trial that unrolls one loop of `f` changes `f`'s text alone: its
//! build lowers `f` again and takes every other function from the base
//! build. Where the new `f` writes other registers, each caller of `f` is
//! lowered again too: its read of them no longer stands.

use std::rc::Rc;

use llrm_mir::context::GlobalId;
use llrm_mir::module::{Function, Module};

use crate::support::hash::HashMap;
pub use crate::support::memo::{Inputs, Key, Keyed, Lowered, Memo, without};

/// What the functions of one build are keyed by: each global's text by its
/// printed name, and the module around them.
pub struct Texts {
    /// A function defined here: its whole text.
    defined: HashMap<String, String>,
    /// A variable or a declaration.
    others: HashMap<String, String>,
    /// The id of each global the code may name by it: a variable, a function
    /// whose address is taken. A call names its callee. Empty elsewhere.
    ids: HashMap<String, usize>,
    pub around: Rc<str>,
}

impl Texts {
    pub fn of(module: &Module) -> Self {
        Self::made(module, false)
    }

    /// [`Texts::of`] for a target whose lowered code names data by the
    /// global's id: the ids of the globals a function names are read too.
    pub fn numbered(module: &Module) -> Self {
        Self::made(module, true)
    }

    fn made(
        module: &Module,
        numbered: bool,
    ) -> Self {
        let (mut defined, mut others, mut ids) = (HashMap::default(), HashMap::default(), HashMap::default());
        let addressed = if numbered { llrm_mir::callgraph::addressed(module) } else { Default::default() };
        for (at, (global, (name, text))) in module.globals.iter().zip(llrm_mir::print::globals(module)).enumerate() {
            let function = global.function();
            if numbered && (function.is_none() || addressed.contains(&GlobalId(at as u32))) {
                ids.insert(name.clone(), at);
            }
            let is_defined = function.is_some_and(|one| !one.is_declaration());
            (if is_defined { &mut defined } else { &mut others }).insert(name, text);
        }
        Self { defined, others, ids, around: llrm_mir::print::around(module).into() }
    }

    /// `more` after the text of each function defined.
    #[must_use]
    pub fn noting(
        mut self,
        module: &Module,
        more: impl Fn(&Function) -> String,
    ) -> Self {
        for (_, global, function) in module.functions() {
            let name = llrm_mir::print::symbol(global.name.as_deref().unwrap_or_default());
            if let Some(text) = self.defined.get_mut(&name) {
                text.push_str(&more(function));
            }
        }
        self
    }

    /// The key text of the function `name`: its own, the headers of the defined
    /// functions it names (a call reads its callee's signature, attributes and
    /// linkage), and the variables and declarations it names, by an
    /// initializer too. None where the module does not define it.
    pub fn text(
        &self,
        name: &str,
    ) -> Option<String> {
        let symbol = llrm_mir::print::symbol(name);
        let own = self.defined.get(&symbol)?;
        let mut seen = std::collections::BTreeSet::from([symbol.as_str()]);
        let mut open: Vec<&str> = vec![own];
        let mut parts: Vec<(&str, &str)> = Vec::new();
        while let Some(text) = open.pop() {
            for named in referenced(text) {
                if !seen.insert(named) {
                    continue;
                }
                if let Some(other) = self.others.get(named) {
                    open.push(other);
                    parts.push((named, other));
                } else if let Some(callee) = self.defined.get(named) {
                    let header = callee.split_once('{').map_or(callee.as_str(), |(header, _)| header);
                    parts.push((named, header));
                }
            }
        }
        parts.sort_unstable();
        let mut out = own.clone();
        for (named, text) in parts {
            out.push('\n');
            if let Some(id) = self.ids.get(named) {
                out.push_str(&format!("{id} "));
            }
            out.push_str(text);
        }
        Some(out)
    }
}

/// The global names `text` refers to: `@name` and `@"name"`.
fn referenced(text: &str) -> impl Iterator<Item = &str> {
    text.match_indices('@').filter_map(move |(at, _)| {
        let rest = &text[at + 1..];
        if let Some(quoted) = rest.strip_prefix('"') {
            return quoted.split_once('"').map(|(name, _)| name);
        }
        let end = rest
            .find(|one: char| !(one.is_ascii_alphanumeric() || matches!(one, '_' | '.' | '$' | '-')))
            .unwrap_or(rest.len());
        (end > 0).then(|| &rest[..end])
    })
}
