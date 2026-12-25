//! `RegisterCoalescer::run`: the order copies are tried in, and trying again
//! until nothing joins. Translated from RegisterCoalescer.cpp
//! (`joinAllIntervals`, `copyCoalesceInMBB`, `copyCoalesceWorkList`,
//! `coalesceLocals`, `compareMBBPriority`, `isSplitEdge`, `isLocalCopy`) at
//! d1106deb71cc.
//!
//! # How it works
//! Blocks are taken deepest loop first, then the split edges (a block that is
//! only copies and a jump, between one predecessor and one successor), then the
//! better connected, then by number. In each block the copies are collected top
//! down; a copy of a value that lives in one block goes to the local list, the
//! others to the work list, and the work list's copies are tried at once. When
//! the loop depth drops, the local list is tried (`JoinGlobalCopies`, which x86
//! enables). A copy that is `Deferred` stays for the next round; rounds repeat
//! while one makes progress, since a join can make another possible.
//!
//! The terminal rule (`applyTerminalRule`, `-terminal-rule`, on by default at
//! the pin): a copy whose destination has no other copy and whose source also
//! feeds a copy of a non-terminal value it overlaps goes to the end of the
//! block's list, so the other copy is tried first.
//!
//! DEVIATE C7 (no number): `ToBeUpdated`, `lateLiveIntervalUpdate`,
//! `InflateRegs` and the debug-info maps belong to parts this coalescer lacks
//! (DEVIATE C4, C1) or to debug info.
//!
//! # Example
//! `v2 := mov v1; v3 := mov v2; read v3`: both copies are tried in the one
//! block, both join, and one value is left.
//!
//! # Used by
//! Nothing yet.

use std::cmp::Ordering;

use super::pair::{CoalescerEnv, move_copy};
use super::register_coalescer::{JoinResult, State, join_copy};
use crate::liveness::liveintervals::LiveIntervals;
use crate::liveness::slotindex::{InstrKey, SlotIndex};
use crate::model::ir::Operation;
use crate::support::hash::HashSet;

/// `MBBPriorityInfo`.
#[derive(Clone, Debug)]
pub struct MbbPriority {
    pub block: usize,
    pub depth: u32,
    pub is_split: bool,
    /// Predecessors and successors.
    pub connectivity: usize,
    /// DEVIATE C15: the copies that read a value live at the loop header
    /// (always 0 where the target keeps the pin's order).
    pub carried: usize,
}

/// `compareMBBPriority`: deeper loops first, then split edges, then the better
/// connected, then the block number.
pub fn compare_mbb_priority(
    lhs: &MbbPriority,
    rhs: &MbbPriority,
) -> Ordering {
    rhs.depth
        .cmp(&lhs.depth)
        .then_with(|| rhs.is_split.cmp(&lhs.is_split))
        .then_with(|| rhs.connectivity.cmp(&lhs.connectivity))
        .then_with(|| rhs.carried.cmp(&lhs.carried))
        .then_with(|| lhs.block.cmp(&rhs.block))
}

/// What the pass takes for a copy: a move between any widths.
type Pick = fn(&crate::model::lir::Insn) -> Option<(crate::model::ir::Held, crate::model::ir::Held)>;

/// `isSplitEdge`: a block to vacate to eliminate branches: one predecessor, one
/// successor, nothing but copies and an unconditional jump.
fn is_split_edge(
    lis: &LiveIntervals,
    block: usize,
    pick: Pick,
) -> bool {
    if lis.cfg.preds[block].len() != 1 || lis.cfg.succs[block].len() != 1 {
        return false;
    }
    lis.block_insns(block)
        .iter()
        .all(|one| pick(one).is_some() || one.what.as_ref().is_some_and(|what| what.op == Operation::Jump))
}

/// The header of the innermost loop around `block`: the nearest block at or
/// before it, of its depth, that a block at or after it jumps back to.
fn loop_header(
    lis: &LiveIntervals,
    depth: &[u32],
    block: usize,
) -> Option<usize> {
    if depth[block] == 0 {
        return None;
    }
    (0..=block)
        .rev()
        .find(
            |header| depth[*header] == depth[block]
                && lis.cfg.preds[*header].iter().any(|pred| *pred >= block && depth[*pred] >= depth[block]),
        )
}

#[cfg(test)]
thread_local! {
    static CARRIED_LOOKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The list slots looked through for an erased copy.
    pub(super) static SLOTS_LOOKED_AT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many instructions [`is_carried`] looked at on this thread since the
/// last call, for a test that it reads the definitions of a register only.
#[cfg(test)]
pub(super) fn take_carried_looks() -> usize {
    CARRIED_LOOKS.with(|one| one.replace(0))
}

/// Whether `reg` is live at `start`, or is a copy, however many, of such a
/// value: the header's own copy of a loop-carried value (what phi lowering
/// leaves at the top of the header) is that value too.
pub(super) fn is_carried(
    lis: &mut LiveIntervals,
    reg: u32,
    start: &SlotIndex,
    pick: Pick,
) -> bool {
    let mut reg = reg;
    // a chain of copies at the top of a header is short
    for _ in 0..4 {
        if lis.interval_rc(reg).live_at(start) {
            return true;
        }
        let defs: Vec<u32> = lis
            .operands(reg)
            .iter()
            .filter(|one| one.is_def)
            .filter_map(|one| {
                #[cfg(test)]
                CARRIED_LOOKS.with(|looks| looks.set(looks.get() + 1));
                pick(lis.instr(one.instr)).filter(|(dst, _)| dst.value == reg).map(|(_, src)| src.value)
            })
            .collect();
        match defs[..] {
            [src] => reg = src,
            _ => return false,
        }
    }
    false
}

/// DEVIATE C15: how many copies of `block` read a value carried around the
/// loop that starts at its header.
fn carried_copies(
    lis: &mut LiveIntervals,
    depth: &[u32],
    block: usize,
    pick: Pick,
) -> usize {
    let Some(header) = loop_header(lis, depth, block) else { return 0 };
    let start = lis.indexes.get_mbb_start_idx(header);
    let copies: Vec<InstrKey> =
        lis.block_insns(block).iter().filter(|one| pick(one).is_some()).map(|one| one.id()).collect();
    copies
        .into_iter()
        .filter(|copy| pick(lis.instr(*copy)).is_some_and(|(_, src)| is_carried(lis, src.value, &start, pick)))
        .count()
}

/// `isLocalCopy`: the copy defines or uses a value that lives in one block,
/// and neither end is a physical register ([`CoalescerEnv::is_physical`]).
pub(super) fn is_local_copy(
    lis: &mut LiveIntervals,
    env: &dyn CoalescerEnv,
    copy: InstrKey,
) -> bool {
    let Some((dst, src)) = move_copy(lis.instr(copy)) else { return false };
    if env.is_physical(dst.value) || env.is_physical(src.value) {
        return false;
    }
    let (src, dst) = (lis.interval_rc(src.value), lis.interval_rc(dst.value));
    lis.interval_is_in_one_mbb(&src).is_some() || lis.interval_is_in_one_mbb(&dst).is_some()
}

/// `isTerminalReg`: `reg` has no copy but `copy`.
fn is_terminal_reg(
    lis: &LiveIntervals,
    reg: u32,
    copy: InstrKey,
    pick: Pick,
) -> bool {
    lis.operands(reg).iter().all(|one| one.instr == copy || pick(lis.instr(one.instr)).is_none())
}

/// `applyTerminalRule`.
pub(super) fn apply_terminal_rule(
    lis: &mut LiveIntervals,
    env: &dyn CoalescerEnv,
    copy: InstrKey,
    block: usize,
) -> bool {
    let pick: Pick = move_copy;
    let Some((dst, src)) = pick(lis.instr(copy)) else { return false };
    // A copy with a physical end is not coalesced by the rule's order.
    if env.is_physical(dst.value) || env.is_physical(src.value) || !is_terminal_reg(lis, dst.value, copy, pick) {
        return false;
    }
    // DstReg is a terminal node: does it interfere with any other copy
    // involving SrcReg in this block?
    let dst_interval = lis.interval_rc(dst.value);
    let others: Vec<InstrKey> = lis.operands(src.value).iter().map(|one| one.instr).collect();
    for other in others {
        if other == copy {
            continue;
        }
        let Some((other_dst, other_src)) = pick(lis.instr(other)) else { continue };
        let at = lis.indexes.get_instruction_index(other);
        if lis.indexes.get_mbb_from_index(&at) != block {
            continue;
        }
        let other_reg = if other_dst.value == src.value { other_src.value } else { other_dst.value };
        // Check if OtherReg is a non-terminal.
        if env.is_physical(other_reg) || is_terminal_reg(lis, other_reg, other, pick) {
            continue;
        }
        // Check that OtherReg interferes with DstReg.
        if lis.interval_rc(other_reg).overlaps(&dst_interval) {
            return true;
        }
    }
    false
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Stats {
    pub joined: usize,
    /// Copies still in the list when no round made progress.
    pub left: usize,
    /// `(absorbed, survivor)` of each join, in order.
    pub renames: Vec<(u32, u32)>,
}

struct Coalescer<'a> {
    lis: &'a mut LiveIntervals,
    env: &'a dyn CoalescerEnv,
    state: State,
    work: Vec<Option<InstrKey>>,
    local: Vec<Option<InstrKey>>,
    joined: usize,
}

#[derive(Clone, Copy)]
enum List {
    Work,
    Local,
}

impl Coalescer<'_> {
    fn list(
        &mut self,
        which: List,
    ) -> &mut Vec<Option<InstrKey>> {
        match which {
            List::Work => &mut self.work,
            List::Local => &mut self.local,
        }
    }

    /// `copyCoalesceWorkList`: the copies of `list` from `from`; whether any
    /// joined.
    fn copy_coalesce_work_list(
        &mut self,
        which: List,
        from: usize,
    ) -> bool {
        let mut progress = false;
        let mut current_erased: HashSet<InstrKey> = HashSet::default();
        for at in from..self.list(which).len() {
            let Some(copy) = self.list(which)[at] else { continue };
            let copy = self.state.current(copy);
            // Skip instructions that have already been erased, for example by
            // dead code elimination.
            if self.state.erased.contains(&copy) || current_erased.contains(&copy) {
                self.list(which)[at] = None;
                continue;
            }
            let shown = logging().then(|| move_copy(self.lis.instr(copy)).map(|(dst, src)| (dst.value, src.value)));
            let result = join_copy(self.lis, self.env, &mut self.state, &mut current_erased, copy);
            if let Some(Some((dst, src))) = shown {
                eprintln!(
                    "COAL\t{}\tv{dst} <- v{src}\t{result:?}",
                    if matches!(which, List::Work) { "work" } else { "local" }
                );
            }
            if result == JoinResult::Joined {
                progress = true;
                self.joined += 1;
            }
            if result != JoinResult::Deferred {
                self.list(which)[at] = None;
            }
        }
        // Clear instructions not recorded in `erased` but erased.
        // Only the list just tried and the work list are looked through, as in
        // the pin: each block's copies are tried on their own.
        if !current_erased.is_empty() {
            let tried = match which {
                List::Work => &mut [][..],
                List::Local => &mut self.local[..],
            };
            for slot in self.work.iter_mut().chain(tried) {
                #[cfg(test)]
                SLOTS_LOOKED_AT.with(|looked| looked.set(looked.get() + 1));
                if slot.is_some_and(|copy| current_erased.contains(&self.state.current(copy))) {
                    *slot = None;
                }
            }
        }
        progress
    }

    /// A copy the work lists take: any move.
    fn is_listed(
        &self,
        one: &crate::model::lir::Insn,
    ) -> bool {
        move_copy(one).is_some()
    }

    /// `copyCoalesceInMBB`.
    fn copy_coalesce_in_mbb(
        &mut self,
        block: usize,
    ) {
        // Collect all copies in MBB. Don't start coalescing anything yet, it
        // might invalidate the iterator. Top-down, to propagate coalescing
        // forward.
        let prev_size = self.work.len();
        let copies: Vec<InstrKey> =
            self.lis.block_insns(block).iter().filter(|one| self.is_listed(one)).map(|one| one.id()).collect();
        if self.env.joins_global_copies() {
            let (mut local_terminals, mut global_terminals) = (Vec::new(), Vec::new());
            for copy in copies {
                let terminal = apply_terminal_rule(self.lis, self.env, copy, block);
                match (is_local_copy(self.lis, self.env, copy), terminal) {
                    (true, true) => local_terminals.push(Some(copy)),
                    (true, false) => self.local.push(Some(copy)),
                    (false, true) => global_terminals.push(Some(copy)),
                    (false, false) => self.work.push(Some(copy)),
                }
            }
            // Append the copies evicted by the terminal rule at the end of the
            // list.
            self.local.append(&mut local_terminals);
            self.work.append(&mut global_terminals);
        } else {
            let mut terminals = Vec::new();
            for copy in copies {
                if apply_terminal_rule(self.lis, self.env, copy, block) {
                    terminals.push(Some(copy));
                } else {
                    self.work.push(Some(copy));
                }
            }
            // Append the copies evicted by the terminal rule at the end of the
            // list.
            self.work.append(&mut terminals);
        }
        // Try coalescing the collected copies immediately, and remove the
        // nulls. This prevents the work list from getting too large since most
        // copies are joinable on the first attempt.
        if self.copy_coalesce_work_list(List::Work, prev_size) {
            let mut at = prev_size;
            while at < self.work.len() {
                if self.work[at].is_none() {
                    self.work.remove(at);
                } else {
                    at += 1;
                }
            }
        }
    }

    /// `coalesceLocals`.
    fn late_live_interval_update(&mut self) {
        super::register_coalescer::late_live_interval_update(self.lis, &mut self.state);
    }

    fn coalesce_locals(&mut self) {
        self.copy_coalesce_work_list(List::Local, 0);
        let local = std::mem::take(&mut self.local);
        self.work.extend(local.into_iter().filter(Option::is_some));
    }
}

/// `joinAllIntervals`: tries every copy of the function, `depth[b]` being the
/// loop depth of block `b`.
/// `LLRM_COALESCE_LOG`, read once when a run starts: a join reads this atomic,
/// never the environment (its first read snapshots the whole environment, a
/// cost the allocation test of a refused join counts).
static LOGGING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(super) fn logging() -> bool {
    LOGGING.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn run(
    lis: &mut LiveIntervals,
    env: &dyn CoalescerEnv,
    depth: &[u32],
) -> Stats {
    LOGGING.store(llrm_support::env_flag!("LLRM_COALESCE_LOG"), std::sync::atomic::Ordering::Relaxed);
    let mut order: Vec<MbbPriority> = (0..lis.cfg.len())
        .map(|block| MbbPriority {
            block,
            depth: depth[block],
            is_split: is_split_edge(lis, block, move_copy),
            connectivity: lis.cfg.preds[block].len() + lis.cfg.succs[block].len(),
            carried: 0,
        })
        .collect();
    if env.joins_loop_carried_first() {
        for info in &mut order {
            info.carried = carried_copies(lis, depth, info.block, move_copy);
        }
    }
    order.sort_by(compare_mbb_priority);
    let mut coalescer = Coalescer { lis, env, state: State::new(), work: Vec::new(), local: Vec::new(), joined: 0 };
    // Coalesce intervals in MBB priority order.
    let mut curr_depth = u32::MAX;
    for info in &order {
        // Try coalescing the collected local copies for deeper loops.
        if env.joins_global_copies() && info.depth < curr_depth {
            coalescer.coalesce_locals();
            curr_depth = info.depth;
        }
        coalescer.copy_coalesce_in_mbb(info.block);
    }
    coalescer.late_live_interval_update();
    coalescer.coalesce_locals();
    // Joining intervals can allow other intervals to be joined. Iteratively
    // join until we make no progress.
    while coalescer.copy_coalesce_work_list(List::Work, 0) {}
    coalescer.late_live_interval_update();
    let left = coalescer.work.iter().flatten().count();
    Stats { joined: coalescer.joined, left, renames: coalescer.state.renames }
}
