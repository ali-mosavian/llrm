//! The functions one compile has lowered, kept for the builds its trials make.
//!
//! A trial builds the module again with one decision reversed, and most
//! functions come out as they were. A function is taken from an earlier build
//! where every input its lowering reads is the same:
//!
//! - its printed IR, header and body (`llrm_mir::print::functions`): the
//!   attributes, `optsize`/`minsize` and `target-features` among them;
//! - the headers of the defined functions it names (`text`): a call reads its
//!   callee's signature, attributes and linkage;
//! - the module around it (`llrm_mir::print::surroundings`): the data layout,
//!   types, variables, declarations, metadata;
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

use crate::support::hash::HashMap;
pub use crate::support::memo::{Key, Keyed, Lowered, Memo, without};

/// The key text of the function `name` among the printed `texts` of a
/// module's defined functions: its own text and the headers of the defined
/// functions it names (a call reads its callee's signature, attributes and
/// linkage; another function's header changing leaves it as it was).
pub fn text(
    name: &str,
    texts: &HashMap<String, String>,
) -> Option<String> {
    let own = texts.get(name)?;
    let mut named: Vec<&str> = referenced(own).filter(|one| *one != name && texts.contains_key(*one)).collect();
    named.sort_unstable();
    named.dedup();
    let mut out = own.clone();
    for callee in named {
        let callee_text = &texts[callee];
        out.push('\n');
        out.push_str(callee_text.split_once('{').map_or(callee_text.as_str(), |(header, _)| header));
    }
    Some(out)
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
