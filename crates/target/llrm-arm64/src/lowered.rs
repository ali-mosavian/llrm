//! The functions one compile has lowered, kept for its trial builds.
//!
//! A trial changes a few functions of the module
//! (`llrm_transforms::trial::differing`) and the rest lower as they did. A
//! function is taken as lowered where its IR, the divide setting and every
//! callee record it read (`crate::ipra`) are what they were, and lowered again
//! otherwise.

use std::cell::RefCell;

use llrm_support::hash::HashMap;

use crate::emit::Function;
use crate::ipra::{Read, Written};
use crate::trial::Priced;

/// What a function's lowering reads beside the callee records: its printed
/// IR (`llrm_mir::print::functions`, header and body), the module's printed
/// globals and declarations, and the divide setting.
#[derive(PartialEq)]
struct Key {
    text: String,
    globals: std::rc::Rc<str>,
    divides_kept: bool,
}

struct Entry {
    key: Key,
    reads: Vec<Read>,
    function: Function,
    written: Written,
    priced: Option<Priced>,
}

/// Each function's lowerings by name, one per distinct input.
#[derive(Default)]
pub struct Memo {
    entries: RefCell<HashMap<String, Vec<Entry>>>,
}

/// A lowering: the function, what a call to it destroys, and its price share.
pub type Lowering = (Function, Written, Option<Priced>);

impl Memo {
    /// The function `name`, printed `text` in a module whose globals print
    /// `globals`, lowered by `lower` unless an earlier lowering had the same
    /// inputs; a reused one adds its price share again.
    pub fn lowered(
        &self,
        name: &str,
        text: String,
        globals: &std::rc::Rc<str>,
        lower: impl FnOnce() -> Result<Lowering, String>,
    ) -> Result<(Function, Written), String> {
        let key = Key { text, globals: globals.clone(), divides_kept: crate::trial::divides_kept() };
        let pricing = crate::trial::pricing();
        let entries = self.entries.borrow();
        let hit = entries
            .get(name)
            .and_then(
                |all| all.iter().find(|entry| {
                    entry.key == key && entry.priced.is_some() == pricing && crate::ipra::reads_again(&entry.reads)
                }),
            );
        if let Some(entry) = hit {
            if let Some(priced) = &entry.priced {
                crate::trial::note(priced);
            }
            return Ok((entry.function.clone(), entry.written.clone()));
        }
        drop(entries);
        let (lowering, reads) = crate::ipra::reading(lower);
        let (function, written, priced) = lowering?;
        self.entries
            .borrow_mut()
            .entry(name.to_owned())
            .or_default()
            .push(
                Entry {
                    key,
                    reads,
                    function: function.clone(),
                    written: written.clone(),
                    priced,
                },
            );
        Ok((function, written))
    }
}
