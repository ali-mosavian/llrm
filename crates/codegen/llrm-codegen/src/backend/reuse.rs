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

thread_local! {
    static OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether nothing is taken: `LLRM_NO_REUSE`, or inside `without`.
fn off() -> bool {
    llrm_support::env_flag!("LLRM_NO_REUSE") || OFF.with(std::cell::Cell::get)
}

/// `run` with nothing taken from an earlier build, on this thread.
pub fn without<T>(run: impl FnOnce() -> T) -> T {
    let was = OFF.with(|one| one.replace(true));
    let made = run();
    OFF.with(|one| one.set(was));
    made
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
        if off() {
            return Ok(Lowered { made: make()?.0, taken: false });
        }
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

/// A target's own stage results by the inputs that made them: a result made
/// once in a compile is taken by every later build with the same key, under
/// the same switches as [`Memo`] (`LLRM_NO_REUSE`, [`without`]). The hook for
/// a target whose builds share stages a whole-function memo never hits (m68k's
/// prefixes: a trial changes one option, the stages before it are the same).
pub struct Keyed<K, V>(RefCell<HashMap<K, V>>);

impl<K, V> Default for Keyed<K, V> {
    fn default() -> Self {
        Keyed(RefCell::new(HashMap::default()))
    }
}

impl<K: Eq + std::hash::Hash, V: Clone> Keyed<K, V> {
    /// The result kept under `key`, or `make`'s, which is kept.
    pub fn get_or(
        &self,
        key: K,
        make: impl FnOnce() -> Result<V, String>,
    ) -> Result<V, String> {
        if off() {
            return make();
        }
        if let Some(found) = self.0.borrow().get(&key) {
            return Ok(found.clone());
        }
        let made = make()?;
        self.0.borrow_mut().insert(key, made.clone());
        Ok(made)
    }
}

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
