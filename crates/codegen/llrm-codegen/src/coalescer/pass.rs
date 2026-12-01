//! Removes a copy whose two values can share a register: the phase that runs
//! LLVM's `RegisterCoalescer` ([`crate::coalescer`]).
//!
//! # How it works
//! After `phielim` and `twoaddr` the body is full of `mov v2, v1` between
//! values. If the live intervals of `v1` and `v2` can be joined (the values
//! they hold agree wherever both are live), they are one value and the move
//! is an identity that disappears:
//!
//! ```text
//!  before                          after
//!    v1 = load ...                   v1 = load ...
//!    v2 = mov v1       (no clash)    ... v1 ...     v2 renamed v1
//!    ... v2 ...                      the mov is gone
//! ```
//!
//! The phase builds the intervals ([`crate::liveness::liveintervals`]) and
//! hands them to [`crate::coalescer`] with the target's answers (which values
//! may share a register: the palettes and the pins). Joining is by interval
//! and leaves colouring to the allocator, which splits where it must; the old
//! pass here (Briggs and George over an interference graph, with a call-clobber
//! check) is gone, objects unchanged on the corpora the day it went. A body
//! with phis is not coalesced.
//!
//! # Example
//! A multiply by 5: `v3` joins `v4`, so `v3 := mov v4` goes and the add updates
//! `v4`. `v5 := mov v4` stays: `v4` and `v5` are pinned to EAX and EDX. `;
//! inserted` notes are dropped.
//!
//! Before (`TwoAddress`):
//!
//! ```lir
//! ; ...
//! 0x0001  v4 := mov v2
//! 0x0001  v4 := shl v4, 0x2
//! 0x0001  v3 := mov v4
//! 0x0001  v3 := add v3, v2
//! 0x0002  v5 := mov v3
//! 0x0002  v5 := shr v5, 0x10
//! 0x0002     ; requires v3@EAX,v5@EDX
//! ```
//!
//! After (`Coalescer`):
//!
//! ```lir
//! ; ...
//! 0x0001  v4 := mov v2
//! 0x0001  v4 := shl v4, 0x2
//! 0x0001  v4 := add v4, v2
//! 0x0002  v5 := mov v4
//! 0x0002  v5 := shr v5, 0x10
//! 0x0002     ; requires v4@EAX,v5@EDX
//! ```
//!
//! From `ISEL_DUMP=1 llrm-qb -O2 -march=i386` of `Times5& = x * 5` (function
//! `TIMES5&`).
//!
//! # Runs
//! Once per function, in the machine phases after `twoaddr` and before
//! `regalloc`, at every -O level. Both routes run it.
//!
//! # See also
//! LLVM's `RegisterCoalescer`:
//! <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/RegisterCoalescer.cpp>

use std::collections::BTreeSet;
use std::rc::Rc;

use llrm_lir::registers::RegId;

use crate::analysis::intervals as ranges;
use crate::backend::classes::RegisterClasses;
use crate::backend::regclass;
use crate::backend::target::{self, Segments};
use crate::model::ir::{Loc, Semantics};
use crate::model::lir::LirBody;
use crate::model::passes::LIRTransform;
use crate::support::hash::IndexMap;

#[cfg(test)]
thread_local! {
    /// Allocation orders `llvm_env` made.
    static ORDERS_MADE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub struct Coalescer {
    pub pinned: IndexMap<u32, RegId>,
    pub segments: Segments,
    pub classes: std::rc::Rc<RegisterClasses>,
    /// A build for size.
    pub size: bool,
    /// The target's encoded sizes of a copy and a constant load, with its
    /// default operand size: at size a constant is remade where that is
    /// shorter than the copy it replaces, or leaves no second copy of it.
    pub moves: Option<llrm_target::MoveBytes>,
    /// `CoalescerEnv::keeps_split_params`.
    pub keeps_split_params: bool,
    /// `CoalescerEnv::joins_split_edges_first`.
    pub joins_split_edges_first: bool,
}

impl Coalescer {
    pub const NAME: &'static str = "coalesce";

    pub fn new(
        pinned: Option<&IndexMap<u32, RegId>>,
        segments: &Segments,
        classes: &std::rc::Rc<RegisterClasses>,
    ) -> Self {
        Self {
            pinned: pinned.cloned().unwrap_or_default(),
            segments: segments.clone(),
            classes: std::rc::Rc::clone(classes),
            size: false,
            moves: None,
            keeps_split_params: false,
            joins_split_edges_first: true,
        }
    }
}

impl LIRTransform for Coalescer {
    fn class_name(&self) -> &'static str {
        "Coalescer"
    }

    fn name(&self) -> &str {
        Self::NAME
    }

    fn transform(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, String> {
        Ok(match self.llvm_env(&body) {
            Some((env, depth)) => crate::coalescer::env::joined(&body, &env, &depth),
            // A body with phis is not translated: phi elimination runs first.
            None => body,
        })
    }
}

/// The target's price of making a constant again at size: its encoding
/// strictly under the copy's (a tie keeps the copy: before allocation a
/// register's REX byte is unknown, and a remade zero stored to a spill slot is
/// dearer than a register stored), or any, where the source's own definition
/// goes. At speed the pin's choice stands: always.
pub(super) fn remat_priced(bytes: llrm_target::MoveBytes) -> crate::coalescer::env::RematWins {
    Box::new(move |def, _, _, size, alone| {
        if !size || alone {
            return true;
        }
        // Not a plain constant (an `lea` of a register and a constant): no
        // price stated, so the source that stays read keeps its copy (C10).
        let Some(Semantics { sources, dests, .. }) = def.what.as_ref() else { return false };
        let ([Loc::Imm(literal)], [Loc::Held(held)]) = (sources.as_slice(), dests.as_slice()) else { return false };
        let width = i64::from(held.width);
        // DEVIATE C13 (owner x87, exit 2026-12-22: the greedy rematerializes a
        // spilled zero as the pin's does): a value wider than the operand size
        // often spills, and its remade zero is a 9 B `movq $0, slot` for a 5 B
        // store of the shared one (jpeg_fixed m64 -Os +42 B).
        if width > bytes.plain {
            return false;
        }
        (bytes.literal)(literal.value, literal.address.is_some(), width, bytes.plain) < (bytes.copy)(width, bytes.plain)
    })
}

impl Coalescer {
    /// What the translated coalescer asks of the target for `body`: the
    /// registers each value may take and the ones that are fixed. None where
    /// it does not apply (a body with phis).
    fn llvm_env(
        &self,
        body: &LirBody,
    ) -> Option<(crate::coalescer::env::TargetEnv, Vec<u32>)> {
        if body.blocks.iter().any(|block| !block.phis.is_empty()) {
            return None;
        }
        let mut pins = body.pins.clone();
        pins.extend(self.pinned.iter().map(|(value, register)| (*value, *register)));
        let pins: IndexMap<u32, RegId> =
            pins.into_iter().map(|(value, register)| (value, body.regs().root(register))).collect();
        let mut where_of = regclass::classes(body, &BTreeSet::new(), &self.segments, &self.classes);
        // A value made in another's class (a phi's temporary, in its result's)
        // has that one where its own uses give it none.
        for (value, like) in body.class_like.iter() {
            if !where_of.contains_key(value)
                && let Some(class) = where_of.get(like).cloned()
            {
                where_of.insert(*value, class);
            }
        }
        let everything: BTreeSet<RegId> = self.classes.available.iter().copied().collect();
        let mut palettes: IndexMap<u32, Rc<BTreeSet<RegId>>> = IndexMap::default();
        // Values of one class share an allocation order: it is made once.
        let mut made: crate::support::hash::HashMap<Option<&BTreeSet<RegId>>, Rc<BTreeSet<RegId>>> = Default::default();
        for block in &body.blocks {
            for one in block.insns.iter() {
                for value in one.defines.iter().chain(&one.uses) {
                    palettes.entry(*value).or_insert_with(|| {
                        let class = where_of.get(value);
                        made.entry(class)
                            .or_insert_with(|| {
                                #[cfg(test)]
                                ORDERS_MADE.with(|one| one.set(one.get() + 1));
                                Rc::new(target::order(class, &self.segments, &self.classes).into_iter().collect())
                            })
                            .clone()
                    });
                }
            }
        }
        for (value, register) in &pins {
            if !everything.contains(register) && !where_of.contains_key(value) {
                palettes.insert(*value, Rc::new(BTreeSet::from([*register])));
            }
        }
        let depths = ranges::depths_shared(body);
        let depth = body.blocks.iter().map(|block| depths.get(&block.at).copied().unwrap_or(0)).collect();
        Some((
            crate::coalescer::env::TargetEnv {
                palettes: palettes.into(),
                pins,
                size: self.size,
                keep_pinned: true,
                joins_global_copies: true,
                joins_pinned_copies: false,
                keeps_split_params: self.keeps_split_params,
                joins_split_edges_first: self.joins_split_edges_first,
                joins_sub_registers: true,
                joins_lanes: false,
                joins_loop_carried_first: false,
                aliases: Default::default(),
                should_join: None,
                freq: Vec::new(),
                remat: None,
                remat_wins: self.moves.map(remat_priced),
                regs: None,
                kind_of: None,
                kinds: Default::default(),
                check_kinds: false,
                free_when_unnarrowed: false,
            },
            depth,
        ))
    }
}

#[cfg(test)]
mod tests {
    //! Port of `tests/test_coalesce.py`.

    use std::sync::Arc;

    use llrm_lir::registers::RegId;

    use crate::backend::{allocresult, select};
    use crate::model::ir::{Held, Imm, Loc, Operation, Semantics};
    use crate::model::lir::{Insn, LirBlock, LirBody};
    use crate::support::hash::IndexMap;

    fn semantics(
        op: Operation,
        name: &str,
        dests: Vec<Loc>,
        sources: Vec<Loc>,
    ) -> Semantics {
        Semantics { name: Some(name.into()), dests, sources, ..Semantics::new(op) }
    }

    fn held(
        value: u32,
        width: u32,
    ) -> Loc {
        Loc::Held(Held { value, width, offset: 0 })
    }

    fn _move(
        at: i64,
        into: u32,
        out_of: u32,
    ) -> Insn {
        let what = semantics(Operation::Move, "mov", vec![held(into, 2)], vec![held(out_of, 2)]);
        Insn::new(at, Some((at, at + 2)), Some(what), vec![into], vec![out_of])
    }

    fn _use(
        at: i64,
        reads: u32,
    ) -> Insn {
        let what = semantics(Operation::Push, "push", vec![], vec![held(reads, 2)]);
        Insn::new(at, Some((at, at + 1)), Some(what), vec![], vec![reads])
    }

    fn _define(
        at: i64,
        makes: u32,
    ) -> Insn {
        let what = semantics(
            Operation::Move,
            "mov",
            vec![held(makes, 2)],
            vec![Loc::Imm(Imm { value: i64::from(makes), width: 2, address: None })],
        );
        Insn::new(at, Some((at, at + 3)), Some(what), vec![makes], vec![])
    }

    fn _jump(
        at: i64,
        to: i64,
    ) -> Insn {
        let what = Semantics { name: Some("jmp".into()), target: Some(to), ..Semantics::new(Operation::Jump) };
        Insn::new(at, Some((at, at + 2)), Some(what), vec![], vec![])
    }

    fn body(
        name: &str,
        insns: Vec<Insn>,
        pins: &[(u32, RegId)],
    ) -> LirBody {
        LirBody::new(
            name,
            0,
            vec![LirBlock::new(0, insns.into_iter().map(Arc::new).collect()).into()],
            IndexMap::default(),
            pins.iter().copied().collect(),
        )
    }

    /// The assignment the pins give: nothing here needs an allocator.
    fn allocated(
        _body: &LirBody,
        pins: &IndexMap<u32, RegId>,
    ) -> allocresult::Assignment {
        let mut values = pins.clone();
        values.insert(3, RegId::ES);
        allocresult::Assignment {
            r#where: values,
            spilled: Default::default(),
            cost: 0.0,
            optimal: false,
            why: "pins".to_owned(),
        }
    }

    /// HARR's hoisted selector copy became unencodable mov es,es across a
    /// coverage gap.
    #[test]
    fn test_retained_resource_identity_has_a_legal_encoding() {
        let body = body("resource-copy", vec![_move(3, 1, 1)], &[(1, RegId::ES)]);
        let result = crate::backend::rewriter::rewrite(
            &body,
            &allocated(&body, &body.pins),
            &crate::backend::classes::RegisterClasses::m16(),
        )
        .expect("applies");
        let insns = result.insns();
        assert_eq!(insns.len(), 1);
        assert_eq!(insns[0].covers, body.insns()[0].covers);
        let emitted = select::emit(insns[0].what.as_ref().expect("semantics"), 3, None, false, false, None);
        assert!(emitted.is_some());
        assert!(emitted.unwrap().code.is_empty());
    }
}

#[cfg(test)]
mod palette_tests {
    use super::{Coalescer, ORDERS_MADE};
    use crate::backend::classes::RegisterClasses;
    use crate::backend::regalloc_input::{Calls, before_phase};

    /// Every value was given its own `order` (a walk of the machine's
    /// registers and a set built from it): 4 M Ir of memory_expansion's
    /// coalescer. Values of one class share one.
    #[test]
    fn test_values_of_one_class_share_one_allocation_order() {
        let (body, _) = before_phase(Calls::Everything, "sievejumps.ll", "bench_sieve", "486", "Coalescer");
        let classes = RegisterClasses::m16();
        let segments = crate::backend::target::BUILT_IN.clone();
        let coalescer = Coalescer::new(None, &segments, &classes);
        let before = ORDERS_MADE.with(std::cell::Cell::get);
        let (env, _) = coalescer.llvm_env(&body).expect("no phis");
        let made = ORDERS_MADE.with(std::cell::Cell::get) - before;
        let values = env.palettes.borrow().len();
        assert!(values > 8 * made, "{values} palettes took {made} orders");
    }

    /// Each value held a copy of its class's register set (a `BTreeSet` cloned
    /// per value, then dropped): about 10 M Ir of memory_expansion's coalescer.
    /// Values of one class hold the one set.
    #[test]
    fn test_values_of_one_class_hold_one_register_set() {
        let (body, _) = before_phase(Calls::Everything, "sievejumps.ll", "bench_sieve", "486", "Coalescer");
        let classes = RegisterClasses::m16();
        let segments = crate::backend::target::BUILT_IN.clone();
        let coalescer = Coalescer::new(None, &segments, &classes);
        let (env, _) = coalescer.llvm_env(&body).expect("no phis");
        let palettes = env.palettes.borrow();
        let held: llrm_support::hash::HashSet<*const std::collections::BTreeSet<_>> =
            palettes.values().map(|set| std::borrow::Borrow::borrow(set) as *const _).collect();
        assert!(palettes.len() > 8 * held.len(), "{} palettes held {} sets", palettes.len(), held.len());
    }
}

#[cfg(test)]
mod handoff_tests {
    use crate::backend::regalloc_input::{Calls, before_phase};
    use crate::liveness::liveintervals::{BUILT, take_handed_over};

    /// TwoAddress reads `LiveVariables` and leaves no intervals (the pin's
    /// `LiveIntervals` is one analysis built before the coalescer, which is
    /// `intervals-once.md` step 3): until then the coalescer builds its own,
    /// once per function.
    #[test]
    fn test_the_coalescer_builds_its_intervals_once_when_two_address_leaves_none() {
        let (body, mut phases) = before_phase(Calls::Everything, "sievejumps.ll", "bench_sieve", "486", "Coalescer");
        assert!(take_handed_over(&body).is_none(), "the premise: TwoAddress left no intervals");
        let before = BUILT.with(std::cell::Cell::get);
        phases[0].transform(body).expect("coalesces");
        assert_eq!(BUILT.with(std::cell::Cell::get) - before, 1);
    }
}
