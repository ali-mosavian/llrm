//! What the lowering of one function read of the rest of its build: the
//! recorded reads of `crate::backend::reuse` for the x86 backend.
//!
//! # How it works
//! Each reader logs what it was told while a function is lowered (`logged`):
//! a callee's written registers, whether it takes part, whether anything calls
//! the function, the stack and object alignment, a callee's memory effects, the
//! combiner's size rule, the leaf fold's switch, CSR-OS-TRIAL's, and the cells
//! of the constants pool it asked for. A function is taken from an earlier
//! build only where every read gives the same answer again (`Read::stands`).
//!
//! # Used by
//! `assemble::kept`, which every assembly of an -Os trial lowers through: the
//! function, its selection alone, and the machine phases from a selection.
//!
//! # Example
//! `f` calls `g`. A trial changes `g`'s body so it writes `cx`; `f`'s text and
//! `g`'s header are as they were, but `f`'s read of what `g` writes no longer
//! stands, so `f` is lowered again.

use std::cell::RefCell;

use llrm_mir::context::GlobalId;
use llrm_mir::memory::Effects;

use crate::backend::calleefacts::{CalleeFacts, Written};
use crate::backend::constpool::Pool;

/// One answer a function's lowering was given about the rest of its build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Read {
    /// What a callee writes (`CalleeFacts::written`; `calls_known` reads it
    /// too).
    Written(String, Option<Written>),
    TakesPart(String, bool),
    Uncalled(String, bool),
    /// `stack_alignment` and `object_alignment`: from what the function and
    /// its callees hold.
    Alignment(String, i64, i64),
    /// What a callee does to memory, from its body.
    Memory(GlobalId, Option<Effects>),
    /// Whether COMBINER-OS-TRIAL's size rule is lifted.
    ChainRule(bool),
    /// Whether the leaf fold is off (LEAF-FOLD-TRIAL's second compile).
    LeafFoldOff(bool),
    /// Whether a callee-saved register's first use is free (CSR-OS-TRIAL).
    CsrFree(bool),
    /// The id the pool's next cell or table gets, where the function takes one.
    NextCell(i64),
    /// A cell of the pool at entry: its id, or none.
    Pooled(Vec<u8>, Option<i64>),
}

/// What the reads are checked against.
pub struct Now<'n> {
    pub facts: &'n CalleeFacts,
    pub arch: &'n dyn llrm_target::Target,
    pub pool: &'n Pool,
}

impl Read {
    pub fn stands(
        &self,
        now: &Now<'_>,
    ) -> bool {
        match self {
            Self::Written(name, was) => now.facts.written_unlogged(name) == *was,
            Self::TakesPart(name, was) => now.facts.takes_part_unlogged(name) == *was,
            Self::Uncalled(name, was) => now.facts.uncalled_unlogged(name) == *was,
            Self::Alignment(name, stack, object) => now.facts.alignments_unlogged(now.arch, name) == (*stack, *object),
            Self::Memory(id, was) => {
                now.facts.callees().is_some_and(|callees| callees.get(id).map(|one| one.effects) == *was)
            }
            Self::ChainRule(was) => crate::backend::combiner::rule_lifted() == *was,
            Self::LeafFoldOff(was) => crate::backend::leaffold::off() == *was,
            Self::CsrFree(was) => crate::greedy::greedy::csr_free() == *was,
            Self::NextCell(was) => now.pool.next_id() == *was,
            Self::Pooled(bytes, was) => now.pool.id_of(bytes) == *was,
        }
    }
}

struct Log {
    reads: Vec<Read>,
    /// The pool's first id this function handed out: its own cells are not
    /// reads.
    own_from: i64,
}

thread_local! {
    static LOG: RefCell<Option<Log>> = const { RefCell::new(None) };
}

/// `lower` with what it reads logged; `own_from` the id the pool's next cell
/// gets.
pub fn logged<T>(
    own_from: i64,
    lower: impl FnOnce() -> T,
) -> (T, Vec<Read>) {
    let log = Log { reads: Vec::new(), own_from };
    let outer = LOG.with(|one| one.replace(Some(log)));
    let made = lower();
    let log = LOG.with(|one| one.replace(outer)).expect("the log stays");
    (made, log.reads)
}

/// Log `read`, where a function's reads are being logged.
pub fn note(read: impl FnOnce() -> Read) {
    LOG.with(|one| {
        if let Some(log) = one.borrow_mut().as_mut() {
            log.reads.push(read());
        }
    });
}

/// Log the pool's answer `id` for `bytes`, unless the cell is the function's
/// own.
pub fn note_pooled(
    bytes: &[u8],
    id: Option<i64>,
) {
    LOG.with(|one| {
        if let Some(log) = one.borrow_mut().as_mut()
            && id.is_none_or(|id| id < log.own_from)
        {
            log.reads.push(Read::Pooled(bytes.to_vec(), id));
        }
    });
}

/// Log that the function takes an id of the pool: its first is the pool's next
/// at entry, and the rest follow.
pub fn note_taken() {
    LOG.with(|one| {
        if let Some(log) = one.borrow_mut().as_mut() {
            let first = Read::NextCell(log.own_from);
            if !log.reads.contains(&first) {
                log.reads.push(first);
            }
        }
    });
}

/// Log the reads of a stage of the function being lowered, itself logged alone
/// or taken from an earlier build: the function stands on them too.
pub fn note_all(reads: &[Read]) {
    for read in reads {
        match read {
            Read::Pooled(bytes, id) => note_pooled(bytes, *id),
            Read::NextCell(_) => note_taken(),
            _ => note(|| read.clone()),
        }
    }
}

/// `llrm_mir::memory::of`, a call's callee logged.
pub fn effects(
    context: &llrm_mir::context::Context,
    callees: &llrm_mir::memory::Callees,
    function: &llrm_mir::Function,
    inst: llrm_mir::InstId,
) -> Effects {
    if let Some(callee) = llrm_mir::memory::callee(context, function, inst) {
        note(|| Read::Memory(callee, callees.get(&callee).map(|one| one.effects)));
    }
    llrm_mir::memory::of(context, callees, function, inst)
}
