//! Removes an immediate load to a register that an identical, earlier load in
//! every path to it already left there: LLVM's `MachineLateInstrsCleanup`
//! ([MachineLateInstrsCleanup.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineLateInstrsCleanup.cpp)).
//!
//! # How it works
//! Blocks are taken in reverse post-order. Each block starts with the loads
//! every predecessor ends with identically (`RegDefs` of the first predecessor
//! that all the others hold the same entry of; a predecessor not yet walked, a
//! back edge, holds none). An instruction that writes a register's lanes drops
//! the entries on those lanes, and one with an unknown effect drops them all. A
//! candidate is a pure `mov reg, imm` writing no flag: one identical to the
//! held entry of its register is replaced by an anchor, else it becomes the
//! entry.
//!
//! ```text
//!   b0: mov ax, 5            b0: mov ax, 5
//!       jcc b2                   jcc b2
//!   b1: mov ax, 5   ==>      b1: (anchor)
//!       ...                      ...
//! ```
//!
//! # Example
//! The unit tests `a_load_the_register_already_holds_goes` and
//! `a_load_after_another_path_changed_the_register_stays`.
//!
//! # Runs
//! After `prologue`, before `peephole`: where rematerialization and the
//! allocator's splitting have left the same constant loaded again.
//!
//! # Segment registers
//! DEVIATE LC2 (real mode): the pin has no segment registers to load. A load of
//! a segment constant (`mov es, DGROUP`) or a general register (`mov es, di`,
//! stale once the register is written) into `ES`, `FS` or `GS` is a candidate
//! too, and the entries of the segment registers are taken to a fixed point
//! over the whole graph, so a load a loop's back edge repeats goes as well
//! (scroll.c: a `pushw DGROUP; pop es` before every string move). Owner w12.
//! Exit: none, the pin has no far loads.
//!
//! # Limits
//! DEVIATE LC1: the pin also takes a load-address instruction using the frame
//! register (frame-index anchor points made by frame elimination); here the
//! frame is addressed by `masm`, so only immediates are candidates. There are
//! no kill flags in LIR, so `clearKillsForDef` has nothing to clear.

use std::sync::Arc;

use llrm_lir::registers::{RegId, Regs};

use crate::backend::lanes::Lanes;
use crate::backend::liveness;
use crate::backend::machinedce;
use crate::backend::peephole::id;
use crate::model::ir::{Loc, Operation, Semantics};
use crate::model::lir::{self, Insn, LirBody};
use crate::model::passes::{Exception, LIRTransform};
use crate::support::hash::{HashMap, HashSet};

/// One held load: the instruction and the lanes it writes.
#[derive(Clone)]
struct Held {
    insn: Arc<Insn>,
    lanes: Lanes,
    /// The lanes the load reads (a segment loaded from a register): a write
    /// to one of them makes the entry stale.
    reads: Lanes,
}

/// The phase.
pub struct LateCleanup;

impl LIRTransform for LateCleanup {
    fn class_name(&self) -> &'static str {
        "LateCleanup"
    }

    fn name(&self) -> &str {
        "latecleanup"
    }

    fn transform(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, String> {
        Ok(cleaned(body))
    }

    fn transform_raising(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, Exception> {
        Ok(cleaned(body))
    }
}

/// `isCandidate`: the register `one` loads an immediate into, where it is a
/// pure move of one and writes no flag.
fn candidate(
    regs: Regs,
    one: &Insn,
) -> Option<Loc> {
    let what: &Semantics = one.what.as_ref()?;
    let ([dest], [Loc::Imm(imm)]) = (&what.dests[..], &what.sources[..]) else { return None };
    if what.op != Operation::Move || imm.address.is_some() || !matches!(dest, Loc::Reg(_)) {
        return None;
    }
    machinedce::pure(regs, one).then(|| dest.clone())
}

fn index_is_entry(
    body: &LirBody,
    index: usize,
) -> bool {
    body.blocks[index].at == body.entry
}

/// A segment register a program reloads: not the code, data and stack segments
/// the target fixes.
fn is_segment(
    regs: Regs,
    register: RegId,
) -> bool {
    regs.is_segment(register)
        && !regs.is_data_segment(register)
        && !regs.is_stack_segment(register)
        && !regs.is_code_segment(register)
}

/// A load of a segment constant into a segment register (LC2).
fn segment_candidate(
    regs: Regs,
    one: &Insn,
) -> Option<Loc> {
    let what: &Semantics = one.what.as_ref()?;
    let ([dest @ Loc::Reg(reg)], [source]) = (&what.dests[..], &what.sources[..]) else { return None };
    let loads_a_value = match source {
        Loc::Imm(imm) => imm.address.is_some(),
        Loc::Reg(from) => !regs.is_segment(from.register),
        _ => false,
    };
    (what.op == Operation::Move
        && what.name.as_deref() == Some("mov")
        && loads_a_value
        && is_segment(regs, reg.register)
        && what.target.is_none()
        && !what.indirect
        && one.requires.is_empty()
        && one.delivers.is_empty()
        && one.group.is_none()
        && one.symbol != Some(true)
        && !one.barrier())
    .then(|| dest.clone())
}

fn writes_a_segment(
    regs: Regs,
    one: &Insn,
) -> bool {
    one.call.as_ref().is_some_and(|call| !call.block)
        || one.clobbers.iter().chain(&one.clobbers_high).any(|register| is_segment(regs, *register))
}

fn is_segment_loc(
    regs: Regs,
    loc: &Loc,
) -> bool {
    matches!(loc, Loc::Reg(reg) if is_segment(regs, reg.register))
}

/// `MachineInstr::isIdenticalTo`.
fn identical(
    held: &Held,
    one: &Insn,
) -> bool {
    match (&held.insn.what, &one.what) {
        (Some(left), Some(right)) => left.same_meaning(right),
        _ => false,
    }
}

thread_local! {
    static WALKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times this thread has walked a body's blocks, for a test that a
/// body with no segment entry is walked once.
pub fn walks() -> usize {
    WALKS.with(std::cell::Cell::get)
}

/// `MachineLateInstrsCleanup::run`.
pub fn cleaned(body: LirBody) -> LirBody {
    let regs = body.regs();
    let bits = body.bits;
    let at: HashMap<i64, usize> = body.blocks.iter().enumerate().map(|(index, block)| (block.at, index)).collect();
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); body.blocks.len()];
    for (index, block) in body.blocks.iter().enumerate() {
        for to in block.succ.iter() {
            if let Some(&to) = at.get(to) {
                preds[to].push(index);
            }
        }
    }
    // Reverse post-order from the entry.
    let mut order = Vec::new();
    let mut seen: HashSet<usize> = HashSet::default();
    let mut stack = vec![(at[&body.entry], 0_usize)];
    seen.insert(at[&body.entry]);
    while let Some((index, next)) = stack.pop() {
        let succ = &body.blocks[index].succ;
        match succ.get(next).and_then(|to| at.get(to)).copied() {
            _ if next >= succ.len() => order.push(index),
            Some(to) => {
                stack.push((index, next + 1));
                if seen.insert(to) {
                    stack.push((to, 0));
                }
            }
            None => stack.push((index, next + 1)),
        }
    }
    order.reverse();

    // `RegDefs`, by block, by the register an entry loads. The segment
    // entries are walked again until they stop changing (LC2): `assume` is the
    // last walk's, and a block not yet walked holds all of them (`None`).
    let walk = |assume: &[Option<HashMap<Loc, Held>>]| {
        WALKS.with(|walks| walks.set(walks.get() + 1));
        let mut defs: Vec<Option<HashMap<Loc, Held>>> = vec![None; body.blocks.len()];
        let mut redundant: HashSet<usize> = HashSet::default();
        for &index in &order {
            let mut mine: HashMap<Loc, Held> = HashMap::default();
            let same = |other: &Held, held: &Held| {
                Arc::ptr_eq(&other.insn, &held.insn)
                    || other.insn.what.as_ref().zip(held.insn.what.as_ref()).is_some_and(|(a, b)| a.same_meaning(b))
            };
            let all_walked = preds[index].iter().all(|&pred| defs[pred].is_some());
            if all_walked && let Some((&first, rest)) = preds[index].split_first() {
                for (register, held) in defs[first].iter().flatten() {
                    if is_segment_loc(regs, register) {
                        continue;
                    }
                    let everywhere = rest.iter().all(|&pred| {
                        defs[pred].as_ref().and_then(|d| d.get(register)).is_some_and(|other| same(other, held))
                    });
                    if everywhere {
                        mine.insert(register.clone(), held.clone());
                    }
                }
            }
            // a predecessor not walked yet is what the last walk found there
            let views: Vec<Option<&HashMap<Loc, Held>>> =
                preds[index].iter().map(|&pred| defs[pred].as_ref().or(assume[pred].as_ref())).collect();
            if !index_is_entry(&body, index)
                && let Some(first) = views.iter().flatten().next()
            {
                for (register, held) in first.iter().filter(|(register, _)| is_segment_loc(regs, register)) {
                    let everywhere =
                        views.iter().flatten().all(|view| view.get(register).is_some_and(|other| same(other, held)));
                    if everywhere {
                        mine.insert(register.clone(), held.clone());
                    }
                }
            }
            for one in &body.blocks[index].insns {
                let found = candidate(regs, one).or_else(|| segment_candidate(regs, one));
                if let Some(register) = &found
                    && mine.get(register).is_some_and(|held| identical(held, one))
                {
                    redundant.insert(id(one));
                    continue;
                }
                match liveness::effect(regs, bits, one) {
                    None => mine.clear(),
                    Some(effect) => {
                        mine.retain(|_, held| {
                            held.lanes.is_disjoint(&effect.writes) && held.reads.is_disjoint(&effect.writes)
                        });
                        if writes_a_segment(regs, one) {
                            mine.retain(|register, _| !is_segment_loc(regs, register));
                        }
                        if let Some(register) = found {
                            mine.insert(
                                register,
                                Held { insn: Arc::clone(one), lanes: effect.writes, reads: effect.reads },
                            );
                        }
                    }
                }
            }
            defs[index] = Some(mine);
        }
        (defs, redundant)
    };
    let mut assume: Vec<Option<HashMap<Loc, Held>>> = vec![None; body.blocks.len()];
    let mut redundant;
    loop {
        let (defs, found) = walk(&assume);
        redundant = found;
        let keys = |maps: &[Option<HashMap<Loc, Held>>]| {
            maps.iter()
                .map(|map| {
                    map.iter()
                        .flatten()
                        .filter(|(register, _)| is_segment_loc(regs, register))
                        .map(|(r, _)| r.clone())
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        };
        // Only the segment entries read the last walk's, so a walk that left
        // none is the last (the pin walks once).
        let none = keys(&defs).iter().all(Vec::is_empty);
        let stable = none || assume.iter().all(Option::is_some) && keys(&defs) == keys(&assume);
        assume = defs;
        if stable {
            break;
        }
    }
    if redundant.is_empty() {
        return body;
    }
    let blocks =
        body.blocks
            .iter()
            .map(|block| {
                if block.insns.iter().any(|one| redundant.contains(&id(one))) {
                    block.with_insns(
                        block
                            .insns
                            .iter()
                            .map(|one| {
                                if redundant.contains(&id(one)) {
                                    lir::anchor(Arc::clone(one))
                                } else {
                                    Arc::clone(one)
                                }
                            })
                            .collect(),
                    )
                } else {
                    block.clone()
                }
            })
            .collect();
    body.with_blocks(blocks)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use llrm_lir::registers::RegId;

    use super::cleaned;
    use crate::model::ir::{Imm, Loc, Operation, Reg, Semantics};
    use crate::model::lir::{Block, Insn, LirBlock, LirBody};
    use crate::support::hash::IndexMap;

    fn mov(
        at: i64,
        value: i64,
        register: RegId,
    ) -> Arc<Insn> {
        Arc::new(Insn::new(
            at,
            Some((at, at + 3)),
            Some(Semantics {
                name: Some("mov".into()),
                dests: vec![Loc::Reg(Reg { register, width: 2 })],
                sources: vec![Loc::Imm(Imm { value, width: 2, address: None })],
                ..Semantics::new(Operation::Move)
            }),
            vec![value as u32],
            vec![],
        ))
    }

    fn load_segment(
        at: i64,
        register: RegId,
    ) -> Arc<Insn> {
        Arc::new(Insn::new(
            at,
            Some((at, at + 3)),
            Some(Semantics {
                name: Some("mov".into()),
                dests: vec![Loc::Reg(Reg { register, width: 2 })],
                sources: vec![Loc::Imm(Imm {
                    value: 0,
                    width: 2,
                    address: Some(crate::model::ir::Addr::new(crate::model::ir::Space::Segment, 0)),
                })],
                ..Semantics::new(Operation::Move)
            }),
            vec![],
            vec![],
        ))
    }

    fn load_segment_from(
        at: i64,
        register: RegId,
        from: RegId,
    ) -> Arc<Insn> {
        Arc::new(Insn::new(
            at,
            Some((at, at + 2)),
            Some(Semantics {
                name: Some("mov".into()),
                dests: vec![Loc::Reg(Reg { register, width: 2 })],
                sources: vec![Loc::Reg(Reg { register: from, width: 2 })],
                ..Semantics::new(Operation::Move)
            }),
            vec![],
            vec![],
        ))
    }

    fn block(
        at: i64,
        insns: Vec<Arc<Insn>>,
        succ: Vec<i64>,
    ) -> Block {
        LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) }.into()
    }

    fn body(blocks: Vec<Block>) -> LirBody {
        LirBody::new("latecleanup", 0, blocks, IndexMap::default(), IndexMap::default())
    }

    fn gone(
        result: &LirBody,
        at: i64,
        index: usize,
    ) -> bool {
        let block = result.blocks.iter().find(|block| block.at == at).unwrap();
        block.insns[index].what.as_ref().unwrap().op == Operation::Nothing
    }

    /// The same constant loaded twice into a register nothing wrote between
    /// stays loaded twice (a second `mov ax, 5` per rematerialized use).
    #[test]
    fn a_load_the_register_already_holds_goes() {
        let result = cleaned(body(vec![block(
            0,
            vec![mov(0, 5, RegId::AX), mov(3, 1, RegId::BX), mov(6, 5, RegId::AX)],
            vec![],
        )]));
        assert!(!gone(&result, 0, 0) && !gone(&result, 0, 1) && gone(&result, 0, 2));
    }

    /// Across a diamond: both paths leave `ax` as 5, the join's load goes; the
    /// load the diamond's other arm overwrote first stays.
    #[test]
    fn a_load_every_path_already_made_goes_and_one_another_path_changed_stays() {
        let diamond = |arm: Arc<Insn>| {
            body(vec![
                block(0, vec![mov(0, 5, RegId::AX)], vec![10, 20]),
                block(10, vec![], vec![30]),
                block(20, vec![arm], vec![30]),
                block(30, vec![mov(30, 5, RegId::AX)], vec![]),
            ])
        };
        assert!(gone(&cleaned(diamond(mov(20, 1, RegId::BX))), 30, 0), "every path holds ax = 5");
        assert!(!gone(&cleaned(diamond(mov(20, 7, RegId::AX))), 30, 0), "one path made ax 7");
    }

    /// A different constant is another load.
    /// A body with no segment entry was walked twice (the second walk only to
    /// see that nothing changed): twice the pass's time for every function of
    /// a target without segment registers (the pin walks once).
    #[test]
    fn a_body_with_no_segment_entry_is_walked_once() {
        let before = super::walks();
        let _ = cleaned(body(vec![block(0, vec![mov(0, 5, RegId::AX), mov(3, 5, RegId::AX)], vec![])]));
        assert_eq!(super::walks() - before, 1);
    }

    #[test]
    fn a_load_of_another_constant_stays() {
        let result = cleaned(body(vec![block(0, vec![mov(0, 5, RegId::AX), mov(3, 6, RegId::AX)], vec![])]));
        assert!(!gone(&result, 0, 1));
    }

    /// `mov es, DGROUP` at the top of a loop and again after the loop's body
    /// left ES alone: the second load goes (scroll.c m16 -Os: a `pushw DGROUP;
    /// pop es` before each string move, 3 B each).
    #[test]
    fn a_segment_load_the_loop_already_made_goes() {
        let result = cleaned(body(vec![
            block(0, vec![mov(0, 1, RegId::AX)], vec![10]),
            block(10, vec![load_segment(10, RegId::ES)], vec![20]),
            block(20, vec![load_segment(20, RegId::ES), mov(23, 2, RegId::BX)], vec![10, 30]),
            block(30, vec![], vec![]),
        ]));
        assert!(!gone(&result, 10, 0) && gone(&result, 20, 0));
    }

    /// A call leaves ES unknown: the load after it stays. A load on one
    /// path only does not make the join's load go.
    #[test]
    fn a_segment_load_after_a_clobber_or_on_one_path_stays() {
        let mut call = Insn::new(15, Some((15, 15)), None, vec![], vec![]);
        call.clobbers = std::collections::BTreeSet::from([RegId::ES]);
        let after_call = cleaned(body(vec![block(
            0,
            vec![load_segment(0, RegId::ES), Arc::new(call), load_segment(20, RegId::ES)],
            vec![],
        )]));
        assert!(!gone(&after_call, 0, 2), "a call changed ES");
        let one_path = cleaned(body(vec![
            block(0, vec![], vec![10, 20]),
            block(10, vec![load_segment(10, RegId::ES)], vec![30]),
            block(20, vec![], vec![30]),
            block(30, vec![load_segment(30, RegId::ES)], vec![]),
        ]));
        assert!(!gone(&one_path, 30, 0), "ES is DGROUP on one path only");
    }

    /// QCport sprite.c m16 -Os: five `mov es, di` in a chain of single-
    /// predecessor blocks (a header check `if (h->a != 1) goto bad; ...`), 2 B
    /// and 3 clk each. A load of a segment from a register nothing wrote since
    /// goes; one after the register changed, or on a path where it differs,
    /// stays.
    #[test]
    fn a_segment_load_from_a_register_the_path_kept_goes() {
        let chain = |write: Arc<Insn>| {
            body(vec![
                block(0, vec![load_segment_from(0, RegId::ES, RegId::DI)], vec![10]),
                block(10, vec![write, load_segment_from(12, RegId::ES, RegId::DI)], vec![]),
            ])
        };
        assert!(gone(&cleaned(chain(mov(10, 1, RegId::BX))), 10, 1), "di was not written");
        assert!(!gone(&cleaned(chain(mov(10, 1, RegId::DI))), 10, 1), "di was written");
        let one_path = cleaned(body(vec![
            block(0, vec![], vec![10, 20]),
            block(10, vec![load_segment_from(10, RegId::ES, RegId::DI)], vec![30]),
            block(20, vec![load_segment_from(20, RegId::ES, RegId::SI)], vec![30]),
            block(30, vec![load_segment_from(30, RegId::ES, RegId::DI)], vec![]),
        ]));
        assert!(!gone(&one_path, 30, 0), "ES is di on one path, si on the other");
    }

    /// `rep movsd` as real mode has it after allocation: SI, DI and CX in and
    /// out, DS:SI to ES:DI.
    fn rep_movsd(at: i64) -> Arc<Insn> {
        let reg = |register| Loc::Reg(Reg { register, width: 2 });
        let (cx, si, di) = (reg(RegId::CX), reg(RegId::SI), reg(RegId::DI));
        Arc::new(Insn::new(
            at,
            Some((at, at + 3)),
            Some(Semantics {
                name: Some("movsd".into()),
                dests: vec![Loc::Mem(crate::model::ir::Mem::new(None, 0)), si.clone(), di.clone(), cx.clone()],
                sources: vec![cx, si, di, reg(RegId::DS), reg(RegId::ES)],
                ..Semantics::new(Operation::Copy)
            }),
            vec![],
            vec![],
        ))
    }

    /// Two copies between the same numeric addresses lost the second copy's
    /// `mov si` and `mov di`: SI and DI still counted as holding the constants
    /// after `rep movsd` advanced them.
    #[test]
    fn a_pointer_a_string_move_advances_is_loaded_again() {
        let load = |at| [mov(at, 100, RegId::SI), mov(at + 3, 200, RegId::DI)];
        let insns = [load(0).to_vec(), vec![rep_movsd(6)], load(9).to_vec(), vec![rep_movsd(15)]].concat();
        let result = cleaned(body(vec![block(0, insns, vec![])]));
        assert!(!gone(&result, 0, 3) && !gone(&result, 0, 4));
    }
}
