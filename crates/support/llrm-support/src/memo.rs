//! The lowerings one compile keeps for the builds its trials make, by the
//! inputs that made them: one memo type for every target's trial layer.
//!
//! `LLRM_MEMO_VERIFY=1`: every result a build would take is made again and
//! must come out equal; a difference panics. `LLRM_NO_REUSE=1`: nothing is
//! taken, what a build with reuse must give the same bytes as.
//!
//! # Used by
//! `llrm_codegen::backend::reuse` (re-exported there), and through it x86,
//! arm64, 6502 and m68k.

use std::cell::RefCell;
use std::rc::Rc;

use crate::hash::HashMap;

/// What a function's lowering reads of itself, its module and the build.
#[derive(Clone, PartialEq, Eq)]
pub struct Key {
    pub text: String,
    pub surroundings: Rc<str>,
    pub settings: String,
}

/// The inputs a memo keeps a result by.
pub trait Inputs: Sized + 'static {
    /// Each input's name and whether two keys agree in it, the cheapest first;
    /// keys that agree in all are one.
    const PARTS: &'static [(&'static str, fn(&Self, &Self) -> bool)];
}

impl Inputs for Key {
    const PARTS: &'static [(&'static str, fn(&Self, &Self) -> bool)] = &[
        ("text", |a, b| a.text == b.text),
        ("surroundings", |a, b| a.surroundings == b.surroundings),
        ("settings", |a, b| a.settings == b.settings),
    ];
}

struct Entry<T, R, K> {
    key: K,
    reads: Vec<R>,
    made: T,
}

/// Each function's lowerings by name, one per distinct input; `T` the
/// target's lowered function, `R` one read of another function's facts, `K`
/// what it is made from.
pub struct Memo<T, R, K = Key> {
    entries: RefCell<HashMap<String, Vec<Entry<T, R, K>>>>,
}

impl<T, R, K> Default for Memo<T, R, K> {
    fn default() -> Self {
        Self { entries: RefCell::new(HashMap::default()) }
    }
}

thread_local! {
    static OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether nothing is taken: `LLRM_NO_REUSE`, or inside `without`.
pub fn off() -> bool {
    crate::env_flag!("LLRM_NO_REUSE") || OFF.with(std::cell::Cell::get)
}

/// `run` with nothing taken from an earlier build, on this thread.
pub fn without<T>(run: impl FnOnce() -> T) -> T {
    let was = OFF.with(|one| one.replace(true));
    let made = run();
    OFF.with(|one| one.set(was));
    made
}

/// A lowering, the reads it stands on, and whether it was taken from an earlier
/// build.
pub struct Lowered<T, R> {
    pub made: T,
    pub reads: Vec<R>,
    pub taken: bool,
}

impl<T, R, K: Inputs> Memo<T, R, K> {
    /// The first part of `key` no earlier lowering of `name` has, for
    /// `LLRM_DEBUG=reuse`.
    fn differs(
        &self,
        name: &str,
        key: &K,
        stands: &impl Fn(&R) -> bool,
    ) -> &'static str {
        let entries = self.entries.borrow();
        let Some(mut left) = entries.get(name).map(|all| all.iter().collect::<Vec<_>>()) else { return "all" };
        for (part, same) in K::PARTS {
            left.retain(|one| same(&one.key, key));
            if left.is_empty() {
                return part;
            }
        }
        if left.iter().any(|one| one.reads.iter().all(stands)) { "nothing" } else { "reads" }
    }
}

impl<T: Clone, R: Clone, K: Inputs> Memo<T, R, K> {
    /// `name` under `key`: an earlier lowering whose reads `stands` still
    /// holds for, or `make`'s (the lowering and the reads it made). Under
    /// `LLRM_MEMO_VERIFY`, a take is made again and checked by `same`.
    pub fn lowered(
        &self,
        name: &str,
        key: K,
        stands: impl Fn(&R) -> bool,
        same: impl Fn(&T, &T) -> bool,
        make: impl FnOnce() -> Result<(T, Vec<R>), String>,
    ) -> Result<Lowered<T, R>, String> {
        if off() {
            let (made, reads) = make()?;
            return Ok(Lowered { made, reads, taken: false });
        }
        let found = self
            .entries
            .borrow()
            .get(name)
            .and_then(
                |all| all.iter()
                    .find(|entry| {
                        K::PARTS.iter().all(|(_, same)| same(&entry.key, &key)) && entry.reads.iter().all(&stands)
                    })
                    .map(|entry| (entry.made.clone(), entry.reads.clone())),
            );
        if let Some((made, reads)) = found {
            if !crate::env_flag!("LLRM_MEMO_VERIFY") {
                return Ok(Lowered { made, reads, taken: true });
            }
            let (again, reads) = make()?;
            assert!(
                same(&made, &again),
                "LLRM_MEMO_VERIFY: @{name} taken from an earlier build differs from its lowering"
            );
            return Ok(Lowered { made: again, reads, taken: false });
        }
        crate::debug!("reuse", "{name} differs in {}", self.differs(name, &key, &stands));
        let (made, reads) = make()?;
        self.entries
            .borrow_mut()
            .entry(name.to_owned())
            .or_default()
            .push(
                Entry {
                    key,
                    reads: reads.clone(),
                    made: made.clone(),
                },
            );
        Ok(Lowered { made, reads, taken: false })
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
