//! Which loops a loop pass visits: the loop pass manager's worklist, for the
//! passes that walk every loop of a function.
//!
//! # How it works
//! LLVM's `LoopPassManager` runs a list of passes on a worklist of loops. A
//! pass that makes loops (`LoopFullUnroll`) hands them back
//! (`LPMUpdater::addSiblingLoops`) and the passes after it run on those loops
//! alone. Ours are whole-function passes, so a slot that wants only some loops
//! sets a scope: [`only`] names the headers, and each pass drops the loops
//! outside them: [`headers`] lists the rest. Without a scope every loop is
//! visited.
//!
//! # Example
//! After a full unroll made the loops headed by `b7` and `b9`, the slot runs
//! `indvars` inside `loopfilter::only(&[b7, b9])`: its steps see those two
//! loops and no others.
//!
//! # Used by
//! `indvars` (its steps), `loopunrollpass` (the loops it makes), `pipeline`.

use std::cell::RefCell;

use llrm_analysis::cfg;
use llrm_analysis::graph::loops::Loop;
use llrm_mir::loopinfo::LoopInfo;
use llrm_mir::module::BlockId;

thread_local! {
    static ONLY: RefCell<Option<Vec<BlockId>>> = const { RefCell::new(None) };
}

/// The scope: the loops of the named headers until the guard drops.
pub struct Scope(Option<Vec<BlockId>>);

impl Drop for Scope {
    fn drop(&mut self) {
        ONLY.with(|only| *only.borrow_mut() = self.0.take());
    }
}

/// Restrict the loops visited to those headed by `headers`.
pub fn only(headers: &[BlockId]) -> Scope {
    Scope(ONLY.with(|only| only.borrow_mut().replace(headers.to_vec())))
}

/// The loop headed by `from` is headed by `to` now (`LoopRotate` makes the
/// header's successor the header): the scope follows it. LLVM's loop pass
/// manager holds the `Loop`, which keeps its identity when its header moves;
/// ours holds the header block.
pub fn moved(
    from: BlockId,
    to: BlockId,
) {
    ONLY.with(|only| {
        if let Some(only) = only.borrow_mut().as_mut() {
            for header in only.iter_mut().filter(|header| **header == from) {
                *header = to;
            }
        }
    });
}

/// The headers of the scope now, after any [`moved`]; empty without one.
pub fn current() -> Vec<BlockId> {
    ONLY.with(|only| only.borrow().clone().unwrap_or_default())
}

/// Whether a scope narrows the loops now: a run for one loop of a loop pass
/// manager, not for the function.
pub fn scoped() -> bool {
    ONLY.with(|only| only.borrow().is_some())
}

/// Whether the loop headed by `header` is in the scope; every loop is, without
/// one.
pub fn allows(header: BlockId) -> bool {
    ONLY.with(|only| only.borrow().as_ref().is_none_or(|only| only.contains(&header)))
}

thread_local! {
    static UNSWITCHED: RefCell<(bool, Vec<BlockId>)> = const { RefCell::new((false, Vec::new())) };
}

/// What a scoped `SimpleLoopUnswitch` hands the loop pass manager
/// (`LPMUpdater::addSiblingLoops` and `revisitCurrentLoop`): the sibling loops
/// it cloned and whether the loop is to be run again.
pub fn note_unswitched(
    revisit: bool,
    siblings: Vec<BlockId>,
) {
    UNSWITCHED.with(|noted| *noted.borrow_mut() = (revisit, siblings));
}

/// The last [`note_unswitched`], cleared.
pub fn take_unswitched() -> (bool, Vec<BlockId>) {
    UNSWITCHED.with(|noted| std::mem::take(&mut *noted.borrow_mut()))
}

/// The headers of the loops to visit, in the order the loop pass manager pops
/// them ([`LoopInfo::get_loops_in_visit_order`]): those of the scope, or all
/// without one.
pub fn headers(loops: &LoopInfo) -> Vec<BlockId> {
    in_scope(loops, LoopInfo::get_loops_in_visit_order)
}

/// [`headers`], each loop before the loops it holds.
pub fn headers_in_preorder(loops: &LoopInfo) -> Vec<BlockId> {
    in_scope(loops, LoopInfo::get_loops_in_preorder)
}

/// The loops of [`headers`].
pub fn in_visit_order(loops: &LoopInfo) -> Vec<llrm_mir::loopinfo::Loop<'_>> {
    headers(loops).into_iter().map(|header| loops.get_loop_for(header).expect("a loop's header")).collect()
}

/// The headers `every` lists that are in the scope. A scope of one loop, a run
/// of the loop pass manager, lists no other: it runs once for each loop of the
/// function.
fn in_scope(
    loops: &LoopInfo,
    every: impl for<'a> FnOnce(&'a LoopInfo) -> Vec<llrm_mir::loopinfo::Loop<'a>>,
) -> Vec<BlockId> {
    ONLY.with(|only| match only.borrow().as_deref() {
        Some(&[header]) => loops.is_loop_header(header).then_some(header).into_iter().collect(),
        only => {
            let every = every(loops);
            #[cfg(test)]
            LISTED.with(|listed| listed.set(listed.get() + every.len()));
            every
                .iter()
                .map(|one| one.get_header())
                .filter(|header| only.is_none_or(|only| only.contains(header)))
                .collect()
        }
    })
}

#[cfg(test)]
thread_local! {
    /// The loops listed to find those in a scope.
    pub(crate) static LISTED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The loops of `loops` in the scope; all of them without one.
pub fn visited(loops: &[Loop]) -> Vec<&Loop> {
    loops.iter().filter(|one| allows(cfg::block(one.header))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `count` loops in a row, the odd ones each holding another.
    fn nest(count: usize) -> LoopInfo {
        let mut text = String::from("define void @f(i1 %c) {\nentry:\n  br label %a0\n");
        for at in 0..count {
            let next = if at + 1 == count { "x".to_owned() } else { format!("a{}", at + 1) };
            text += &if at % 2 == 0 {
                format!("\na{at}:\n  br i1 %c, label %a{at}, label %{next}\n")
            } else {
                format!(
                    "\na{at}:\n  br label %b{at}\n\nb{at}:\n  br i1 %c, label %b{at}, label %c{at}\n\n\
                     c{at}:\n  br i1 %c, label %a{at}, label %{next}\n"
                )
            };
        }
        let module = llrm_mir::parse::module(&(text + "\nx:\n  ret void\n}\n")).expect("parses");
        let function = module.functions().next().expect("@f").2;
        LoopInfo::analyze(function, || llrm_mir::domtree::DomTree::of(function))
    }

    #[test]
    fn a_scope_keeps_its_loops_and_ends_with_its_guard() {
        let loops = nest(4);
        let all: Vec<BlockId> = loops.get_loops_in_visit_order().iter().map(|one| one.get_header()).collect();
        let before: Vec<BlockId> = loops.get_loops_in_preorder().iter().map(|one| one.get_header()).collect();
        assert_eq!(all.len(), 6);
        assert_ne!(all, before, "premise: the orders differ");
        assert_eq!((headers(&loops), headers_in_preorder(&loops)), (all.clone(), before.clone()), "no scope");
        for some in [&all[1..2], &[all[4], all[1]], &[]] {
            let _scope = only(some);
            let kept = |every: &[BlockId]| -> Vec<BlockId> {
                every.iter().copied().filter(|header| some.contains(header)).collect()
            };
            assert_eq!(headers(&loops), kept(&all));
            assert_eq!(headers_in_preorder(&loops), kept(&before));
        }
        let _scope = only(&[BlockId(0)]);
        assert_eq!(headers(&loops), [], "a block that heads no loop");
        drop(_scope);
        assert_eq!(headers(&loops), all, "the guard dropped");
    }

    /// Each loop pass, run for one loop at a time, listed every loop of the
    /// function to find its own: a rotation of 128 loops grew by 2.4 where the
    /// loops doubled.
    #[test]
    fn a_run_for_one_loop_lists_no_other() {
        let loops = nest(64);
        let listed = LISTED.with(std::cell::Cell::get);
        for header in headers(&loops) {
            let _scope = only(&[header]);
            assert_eq!(headers(&loops), [header]);
        }
        assert_eq!(LISTED.with(std::cell::Cell::get) - listed, 96, "listed once, for the function");
    }
}
