//! The functions one compile has lowered, kept for the builds its trials make.
//!
//! A trial builds the module again with one decision reversed, and most
//! functions come out as they were. A function is taken from an earlier build
//! where every input its lowering reads is the same:
//!
//! - its printed IR, header and body (`llrm_mir::print::functions`): the
//!   attributes, `optsize`/`minsize` and `target-features` among them;
//! - the module around it (`llrm_mir::print::surroundings` and every defined
//!   function's header): the data layout, types, variables, declarations, the
//!   callees' signatures and linkage, metadata;
//! - the target's settings for the build ([`Key::settings`]): the level and
//!   each trial switch the backend reads;
//! - each fact of another function its lowering read (a callee's written
//!   registers, a constant pool's state), checked again at the take.
//!
//! `LLRM_MEMO_VERIFY=1`: every function a build would take is lowered again
//! and must come out equal; a difference panics.

use std::cell::RefCell;
use std::rc::Rc;

use crate::support::hash::HashMap;

/// What a function's lowering reads of itself, its module and the build.
#[derive(Clone, PartialEq, Eq)]
pub struct Key {
    pub text: String,
    pub surroundings: Rc<str>,
    pub settings: String,
}

struct Entry<T, R> {
    key: Key,
    reads: Vec<R>,
    made: T,
}

/// Each function's lowerings by name, one per distinct input; `T` the
/// target's lowered function, `R` one read of another function's facts.
pub struct Memo<T, R> {
    entries: RefCell<HashMap<String, Vec<Entry<T, R>>>>,
}

impl<T, R> Default for Memo<T, R> {
    fn default() -> Self {
        Self { entries: RefCell::new(HashMap::default()) }
    }
}

/// A lowering, and whether it was taken from an earlier build.
pub struct Lowered<T> {
    pub made: T,
    pub taken: bool,
}

impl<T: Clone, R: Clone> Memo<T, R> {
    /// `name` under `key`: an earlier lowering whose reads `stands` still
    /// holds for, or `make`'s (the lowering and the reads it made). Under
    /// `LLRM_MEMO_VERIFY`, a take is made again and checked by `same`.
    pub fn lowered(
        &self,
        name: &str,
        key: Key,
        stands: impl Fn(&R) -> bool,
        same: impl Fn(&T, &T) -> bool,
        make: impl FnOnce() -> Result<(T, Vec<R>), String>,
    ) -> Result<Lowered<T>, String> {
        let found = self.entries.borrow().get(name).and_then(|all| {
            all.iter().find(|entry| entry.key == key && entry.reads.iter().all(&stands)).map(|entry| entry.made.clone())
        });
        if let Some(made) = found {
            if !llrm_support::env_flag!("LLRM_MEMO_VERIFY") {
                return Ok(Lowered { made, taken: true });
            }
            let (again, _) = make()?;
            assert!(
                same(&made, &again),
                "LLRM_MEMO_VERIFY: @{name} taken from an earlier build differs from its lowering"
            );
            return Ok(Lowered { made: again, taken: false });
        }
        let (made, reads) = make()?;
        self.entries.borrow_mut().entry(name.to_owned()).or_default().push(Entry { key, reads, made: made.clone() });
        Ok(Lowered { made, taken: false })
    }
}

/// The module's surroundings for [`Key`]: everything but the bodies of the
/// functions it defines, their headers included.
pub fn surroundings(
    module: &llrm_mir::module::Module,
    texts: &HashMap<String, String>,
) -> Rc<str> {
    let mut out = llrm_mir::print::surroundings(module);
    let mut names: Vec<&String> = texts.keys().collect();
    names.sort();
    for name in names {
        let text = &texts[name];
        out.push_str(text.split_once('{').map_or(text.as_str(), |(header, _)| header));
        out.push('\n');
    }
    out.into()
}
