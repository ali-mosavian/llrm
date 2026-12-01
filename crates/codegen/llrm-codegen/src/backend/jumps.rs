//! Orders the blocks of an allocated body and removes the jumps and blocks the
//! order makes redundant; merges and copies tails.
//!
//! # How it works
//! Blocks are first written with every fall-through as an explicit jump
//! (`_explicit`), which makes any order correct. `optimized` then runs these
//! steps on the body. Before them, `tailmerge::merged_in` runs once ahead of
//! placement, as `BranchFolder` does as a pass of its own.
//!
//! 1. `_hoisted` moves an edge block's no-byte anchors up before the branch
//!    into it, so the edge block becomes a bare jump that threading can skip.
//! 2. `_placed` orders the blocks as LLVM's `MachineBlockPlacement` does
//!    (`placement`): chains joined along the likelier edges, loops innermost
//!    first with their top and exit chosen and rotated, trellises, and a short
//!    block copied into the blocks that jump to it where that saves taken
//!    branches. See `docs/architecture/jumps-placement-check.md`.
//! 3. `threaded` is `branchfold` (LLVM's `OptimizeBranches`): a jump to a block
//!    that only jumps goes to its target (a loop header with a measured trip
//!    count is kept), a jump to the next block is dropped, `jcc L; jmp M` where
//!    `L` is next becomes `j!cc M`. Unreachable blocks go.
//! 4. `tailmerge::merged` (LLVM's `BranchFolder::TailMergeBlocks`) gives the
//!    blocks that share the last instructions one copy of them, splitting a
//!    block where no one holds only the tail, and the body is threaded again; a
//!    compare the merge left nothing to select on stays, as in LLVM. Both
//!    repeat until nothing merges.
//! 5. `inverted` flips each `jcc L; jmp M` the copying left where `L` is next;
//!    where neither way is next, it makes the likelier way the conditional
//!    jump, so the trip that goes on pays one taken branch, not a branch not
//!    taken and a jump (the loop that went round by `je exit; jmp top`).
//!
//! ```text
//!   before                       after (placed, a guard copy of the test)
//!   test: cmp; jge exit          cmp; jge exit
//!   body: ...; jmp test          body: ...; cmp; jl body
//!   exit: ...                    exit: ...
//! ```
//!
//! `duplicated_returns` is separate and runs later, from `assemble`, because
//! the frame teardown is emitted around `ret` and its size is known only to
//! `masm`. A block that only returns (no calls, nothing source-owned, within
//! `COPY_BB_INSNS` unconditional jumps of bytes, gcc's
//! `max-grow-copy-bb-insns`) is copied into each parent that is its only
//! predecessor edge, where the bytes saved are more than the extra copies
//! cost.
//!
//! # Example
//! The `Scheduler` stage ends with the loop entered by an explicit jump.
//! `ControlFlow` places the blocks and drops the jump to the block that
//! follows:
//!
//! ```lir
//! === Scheduler
//!     block 0x0000
//!       ; ...
//!       0x0003  AX := mov -7  ; inserted
//!       0x0003  jmp   ; inserted
//!     block 0x0004
//!       ; ...
//!       0x0008  AX := inc AX  ; inserted
//!       0x000a  jne   ; inserted
//! === ControlFlow
//!     block 0x0000
//!       ; ...
//!       0x0003  AX := mov -7  ; inserted
//!     block 0x0004
//!       ; ...
//!       0x0008  AX := inc AX  ; inserted
//!       0x000a  jne   ; inserted
//! ```
//!
//! From `ISEL_DUMP=1` of a nib program (a struct method with a `while` loop,
//! called from `main`) at `-m16 -O2`, stages `Scheduler` and `ControlFlow`.
//!
//! # Runs
//! `ControlFlow` is the last machine phase, because this physical order
//! decides which explicit edge is the fall-through. `jumps` shows as the
//! phase name. A body in source order (`source_order`) is only made explicit;
//! at -O0 (`Profile::optimized` off) every body is, and its redundant jumps are
//! dropped, as gcc's and clang's -O0 place no blocks.
//! `LLRM_DEBUG=blocks` prints each block's frequency and size afterwards.
//! `duplicated_returns` runs once per procedure in `assemble::assembled_by`
//! (`lir duplicated returns`).
//!
//! # See also
//! LLVM `BranchFolding` and `MachineBlockPlacement`; gcc `cleanup_cfg`,
//! `bb-reorder` and `copy_bb_p`.

mod branchfold;
pub(crate) mod placement;
mod tailmerge;

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::analysis::dataflow::{self, Direction};
use crate::analysis::frequency::Frequency;
use crate::analysis::loops::{self as loopy, Loop};
use crate::backend::layout::_OPPOSITE;
use crate::backend::{cpu, masm, select};
use crate::model::ir::{Operation, Semantics};
use crate::model::lir::{self, Block, Insn, LirBlock, LirBody};
use crate::model::passes::{Exception, LIRTransform};
use crate::support::hash::HashSet;
use crate::support::hash::IndexMap;

/// Python's AttributeError on `None.op`: `_real` keeps semantics-less markers.
const NO_OP: &str = "'NoneType' object has no attribute 'op'";

/// Settle allocated tails and edges after every machine-shaping phase.
/// `size`: blocks placed for short code, every block counted once, rather
/// than by their estimated frequencies (-Os).
pub struct ControlFlow<'a> {
    pub cpu: &'a cpu::Profile,
    /// The routine each call goes to, by the call's position: two calls are
    /// the same instruction only where it is the same.
    pub calls: Option<IndexMap<i64, String>>,
    /// The callee-saved registers (whole), whether the frame register is free,
    /// and the frame pointer: what the teardown a return will carry is
    /// counted from (`latetaildup::saved_count`).
    pub saved: Vec<llrm_lir::registers::RegId>,
    pub free: bool,
    pub pointer: llrm_lir::registers::RegId,
    /// `BranchFolder` ran before the tails were copied: the tails are not
    /// merged again ahead of placement, where the pin merges only after it.
    pub folded: bool,
}

impl LIRTransform for ControlFlow<'_> {
    fn class_name(&self) -> &'static str {
        "ControlFlow"
    }

    fn name(&self) -> &str {
        "jumps"
    }

    fn transform(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, String> {
        self.placed(&body).map_err(|error| error.0)
    }

    fn transform_raising(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, Exception> {
        Ok(self.placed(&body)?)
    }
}

/// `BranchFolderPass` of `addMachineLateOptimization`: the tails merged before
/// `TailDuplicatePass` copies the dispatch into them, so identical arms that
/// jump to it are one block when it is copied.
pub struct BranchFolder<'a> {
    pub cpu: &'a cpu::Profile,
    pub calls: Option<IndexMap<i64, String>>,
}

impl LIRTransform for BranchFolder<'_> {
    fn class_name(&self) -> &'static str {
        "BranchFolder"
    }

    fn name(&self) -> &str {
        "branchfolder"
    }

    fn transform(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, String> {
        if !self.cpu.optimized {
            return Ok(body);
        }
        let hoisted = _hoisted(&body);
        let (merged, _) =
            tails_merged(hoisted, self.cpu.size, self.calls.as_ref(), false, self.cpu.tail_merge_pin_faithful)
                .map_err(|error| error.0)?;
        Ok(merged)
    }
}

impl ControlFlow<'_> {
    /// `optimized`, its executed work on the `cost` channel.
    fn placed(
        &self,
        body: &LirBody,
    ) -> Result<LirBody, masm::Unprintable> {
        // -O0 keeps the blocks in source order and drops the jumps that order
        // makes redundant: no tails merged, no block copied, no trace chosen.
        let placed = if self.cpu.optimized {
            optimized_folded(
                body,
                self.cpu,
                self.calls.as_ref(),
                crate::backend::latetaildup::saved_count(body, &self.saved, self.free, self.pointer),
                self.folded,
            )?
        } else {
            threaded(&body.with_blocks(_explicit(body)?))
        };
        if crate::support::debug::enabled("blocks") {
            let frequency = crate::analysis::frequency::Frequency::of(&placed);
            for block in &placed.blocks {
                llrm_support::debug!(
                    "blocks",
                    "{} {:#06x} freq {} insns {}",
                    placed.name,
                    block.at,
                    frequency.block(block.at),
                    block.insns.len()
                );
            }
        }
        Ok(placed)
    }
}

/// The blocks placed, their tails merged, copied and rotated, and the jumps
/// the order makes redundant dropped.
pub fn optimized(
    body: &LirBody,
    cpu: &cpu::Profile,
    calls: Option<&IndexMap<i64, String>>,
) -> Result<LirBody, masm::Unprintable> {
    optimized_with(body, cpu, calls, 0)
}

/// `optimized`, for a body whose returns will carry `epilogue` instructions of
/// frame teardown: the pin places after the teardown is in, so a return block
/// is that much longer to `TailDuplicator`.
pub fn optimized_with(
    body: &LirBody,
    cpu: &cpu::Profile,
    calls: Option<&IndexMap<i64, String>>,
    epilogue: usize,
) -> Result<LirBody, masm::Unprintable> {
    optimized_folded(body, cpu, calls, epilogue, false)
}

/// `optimized_with`; `folded`: `BranchFolder` already merged the tails.
pub fn optimized_folded(
    body: &LirBody,
    cpu: &cpu::Profile,
    calls: Option<&IndexMap<i64, String>>,
    epilogue: usize,
    folded: bool,
) -> Result<LirBody, masm::Unprintable> {
    let size = cpu.size;
    // The size order of `-apply-ext-tsp-for-size` skips `buildCFGChains`, where
    // placement copies a computed goto: only above -Os.
    let goto_copies = !size;
    // `BranchFolder` ahead of placement: in the order the blocks were made,
    // where a block falling into the common successor takes any tail.
    let hoisted = _hoisted(body);
    // `OptimizeBranches` changes the function whether or not a tail merged: the
    // placement sees a select's empty `copy0MBB` gone, not a block to fall
    // into.
    let early =
        if folded { hoisted } else { tails_merged(hoisted, size, calls, false, cpu.tail_merge_pin_faithful)?.0 };
    let start = early.with_blocks(_explicit(&early)?);
    let mut placed = threaded(&_placed_ext(
        &start,
        size,
        cpu.aggressive,
        cpu.tail_dup_threshold,
        cpu.tail_dup_hot(),
        cpu.loop_top_clocks(),
        epilogue,
        cpu.operations.ext_tsp_for_size.then_some(cpu.operations.ext_tsp_by_frequency),
        goto_copies,
    )?);
    // Tail duplication before the merge, as LLVM places with it: after, the
    // merge would give back what the copy gained.
    // `BranchFolder::OptimizeFunction` after placement: the tails merged, then
    // the branches optimised (`threaded`), until neither changes anything. A
    // merge can leave a compare nothing selects on; LLVM leaves it (T6).
    let (merged, any) = tails_merged(placed, size, calls, true, cpu.tail_merge_pin_faithful)?;
    placed = merged;
    if any {
        // `MachineBlockPlacement::runOnMachineFunction`: "Redo the layout if
        // tail merging creates/removes/moves blocks."
        let explicit = placed.with_blocks(_explicit(&placed)?);
        placed = threaded(&_placed_ext(
            &explicit,
            size,
            cpu.aggressive,
            cpu.tail_dup_threshold,
            cpu.tail_dup_hot(),
            cpu.loop_top_clocks(),
            epilogue,
            cpu.operations.ext_tsp_for_size.then_some(cpu.operations.ext_tsp_by_frequency),
            goto_copies,
        )?);
    }
    let done = aligned(&inverted(&placed, size), cpu);
    // Every block leaves by a way the printer can read.
    #[cfg(test)]
    for block in &done.blocks {
        masm::_falls_to(block, &done.name).expect("a block with no instruction choosing its way out");
    }
    Ok(done)
}

/// `TailMergeBlocks` and the branch optimisation to a fixed point; whether
/// anything merged.
fn tails_merged(
    mut placed: LirBody,
    size: bool,
    calls: Option<&IndexMap<i64, String>>,
    after_placement: bool,
    faithful: bool,
) -> Result<(LirBody, bool), masm::Unprintable> {
    let mut any = false;
    for _round in 0..std::cmp::max(1, placed.blocks.len() + placed.insns().len()) {
        let explicit = placed.with_blocks(_explicit(&placed)?);
        let Some(merged) = tailmerge::merged_in(&explicit, size, calls, after_placement, faithful)? else {
            // `OptimizeFunction`: the branches optimised after each merge
            // attempt, and the merge tried again if they changed anything. A
            // body that was not threaded yet (before placement) has edge
            // blocks that hide the common successor.
            let optimised = threaded(&placed);
            if optimised == placed {
                break;
            }
            placed = optimised;
            continue;
        };
        any = true;
        placed = threaded(&merged);
    }
    Ok((placed, any))
}

/// The tails merged once more after the frame's exit became instructions
/// (`masm::exits_inserted`): the pin's `BranchFolder` sees the pops of the
/// epilogue as instructions, so returns that share them share a tail. A body
/// nothing merged in is returned as it was.
pub fn tails_merged_after_exits(
    body: LirBody,
    size: bool,
    calls: Option<&IndexMap<i64, String>>,
    faithful: bool,
) -> Result<LirBody, masm::Unprintable> {
    // Only the blocks that return gained something to share.
    let returns = body
        .blocks
        .iter()
        .filter(|block| {
            block.insns.iter().any(|one| one.what.as_ref().is_some_and(|what| what.op == Operation::Return))
        })
        .count();
    if returns < 2 {
        return Ok(body);
    }
    let (merged, any) = tails_merged(body.clone(), size, calls, true, faithful)?;
    Ok(if any { inverted(&merged, size) } else { body })
}

/// `alignBlocks`: a block of a loop that is entered other than by falling
/// through, or only rarely so, starts at the target's preferred loop alignment,
/// unless it is cold against the function or its loop. Not for size.
fn aligned(
    body: &LirBody,
    cpu: &cpu::Profile,
) -> LirBody {
    if cpu.size
        || cpu.loop_alignment == 0
        || body.blocks.len() < 2
        || !((cpu.speed_rate && cpu.speed_level) || cpu.align_loops_at_o1)
    {
        return body.clone();
    }
    const COLD: f64 = 0.2;
    let found = loopy::loops(&body.blocks, Some(body.entry));
    if found.is_empty() {
        return body.clone();
    }
    let busy = Frequency::of(body);
    let entry = busy.block(body.entry);
    // The loop nearest round each block: the smallest first.
    let mut nearest: IndexMap<i64, &Loop> = IndexMap::default();
    for one in found.iter().rev() {
        for at in one.body.to_set() {
            nearest.insert(at, one);
        }
    }
    let mut blocks = body.blocks.clone();
    for place in 1..blocks.len() {
        let at = blocks[place].at;
        let Some(round) = nearest.get(&at) else { continue };
        let here = busy.block(at);
        if here < entry * COLD || here < busy.block(round.header) * COLD {
            continue;
        }
        let before = &blocks[place - 1];
        let enters = before.succ.contains(&at);
        if body.name == "args" {
            eprintln!("ALIGNPROBE place {place} at {at} here {here:.4} entry {entry:.4} header {:.4} enters {enters} edge {:.4} insns_before {} insns_here {}", busy.block(round.header), busy.edge(before.at, at), before.insns.len(), blocks[place].insns.len());
        }
        if !enters || busy.edge(before.at, at) <= here * COLD {
            blocks[place] = LirBlock {
                align: cpu.loop_alignment,
                max_skip: cpu.loop_max_skip,
                ..blocks[place].clone().into_inner()
            }
            .into();
        }
    }
    body.with_blocks(blocks)
}

/// A conditional branch taken to the block laid out next, followed by a jump:
/// the opposite branch to the jump's target, and no jump (LLVM's
/// `analyzeBranch` / `reverseBranchCondition` in BranchFolding). `_step` does
/// this while it places blocks; copying a tail afterwards (`duplicated`) makes
/// more of them. Where neither way is laid out next, the likelier one becomes
/// the conditional jump, so the trip that goes on pays one taken branch.
fn inverted(
    body: &LirBody,
    size: bool,
) -> LirBody {
    let mut blocks = body.blocks.clone();
    let mut changed = false;
    let mut odds: Option<std::sync::Arc<crate::analysis::frequency::Frequency>> = None;
    for index in 0..blocks.len() {
        let (last, before) = _real_tail(&blocks[index]);
        let (Some(last), Some(branch)) = (last, before) else { continue };
        let (last_what, branch_what) = (last.what.as_ref().expect(NO_OP), branch.what.as_ref().expect(NO_OP));
        let after = blocks[index + 1..]
            .iter()
            .find(|next| !next.phis.is_empty() || next.insns.iter().any(|one| !one.is_meta()))
            .map(|next| next.at);
        let opposite = branch_what.name.as_deref().and_then(|name| _OPPOSITE.get(name));
        if last_what.op != Operation::Jump
            || branch_what.op != Operation::Branch
            || branch_what.indirect
            || branch_what.target.is_none()
            || last_what.target.is_none()
            || blocks[index].succ.len() != 2
        {
            continue;
        }
        let Some(opposite) = opposite else { continue };
        if branch_what.target != after {
            // Neither way is the block laid out next: the likelier one is the
            // conditional jump, so that the trip that goes on pays one taken
            // branch, not a branch not taken and a jump (the loop that went
            // round by `je exit; jmp top`).
            // For size the branch keeps its condition (`optimizeBranches`).
            if size {
                continue;
            }
            let (taken, onward) = (branch_what.target.expect("a target"), last_what.target.expect("a target"));
            let busy = odds.get_or_insert_with(|| crate::analysis::frequency::Frequency::of(body));
            if after == last_what.target || busy.edge(blocks[index].at, onward) <= busy.edge(blocks[index].at, taken) {
                continue;
            }
            let flipped = Arc::new(Insn {
                what: Some(Semantics { name: Some((*opposite).into()), target: Some(onward), ..branch_what.clone() }),
                ..(*branch).clone()
            });
            let jump = Arc::new(Insn {
                what: Some(Semantics { target: Some(taken), ..last_what.clone() }),
                ..(*last).clone()
            });
            let insns = blocks[index]
                .insns
                .iter()
                .map(|one| {
                    if Arc::ptr_eq(one, &branch) {
                        Arc::clone(&flipped)
                    } else if Arc::ptr_eq(one, &last) {
                        Arc::clone(&jump)
                    } else {
                        Arc::clone(one)
                    }
                })
                .collect();
            blocks[index] = blocks[index].with_insns(insns);
            changed = true;
            continue;
        }
        let flipped = Arc::new(Insn {
            what: Some(Semantics { name: Some((*opposite).into()), target: last_what.target, ..branch_what.clone() }),
            ..(*branch).clone()
        });
        let insns = blocks[index]
            .insns
            .iter()
            .filter(|one| !Arc::ptr_eq(one, &last))
            .map(|one| if Arc::ptr_eq(one, &branch) { Arc::clone(&flipped) } else { Arc::clone(one) })
            .collect();
        blocks[index] = blocks[index].with_insns(insns);
        changed = true;
    }
    if changed { body.with_blocks(blocks) } else { body.clone() }
}

/// `one` copied where `beside` was, claiming no bytes.
pub(crate) fn _unowned(
    one: &Insn,
    beside: &Insn,
) -> Arc<Insn> {
    let at = beside.covers.map_or(beside.at, |covers| covers.0);
    let mut made = one.clone();
    made.at = beside.at;
    made.covers = Some((at, at));
    Arc::new(made)
}

/// `body`'s blocks with every fall-through written as a jump, which makes any
/// order correct.
fn _explicit(body: &LirBody) -> Result<Vec<Block>, masm::Unprintable> {
    let mut explicit = Vec::new();
    for block in &body.blocks {
        let mut block = block.clone();
        let fall = masm::_falls_to(&block, &body.name)?;
        if let Some(fall) = fall {
            let at = block.insns.last().map_or(block.at, |last| last.at);
            let jump = Insn::new(
                at,
                Some((at, at)),
                Some(Semantics { name: Some("jmp".into()), target: Some(fall), ..Semantics::new(Operation::Jump) }),
                Vec::new(),
                Vec::new(),
            );
            block.insns = block.insns.iter().cloned().chain([Arc::new(jump)]).collect();
        }
        explicit.push(block);
    }
    Ok(explicit)
}

/// `order` less each direct `jmp` to the block laid out next. `threaded` does
/// this too, but reads a block with a second branch in it (a copied tail's) as
/// leaving for three: such a block keeps its jump.
fn _without_jumps_to_next(order: Vec<Block>) -> Vec<Block> {
    let next: Vec<Option<i64>> = order.iter().skip(1).map(|block| Some(block.at)).chain([None]).collect();
    order
        .into_iter()
        .zip(next)
        .map(|(block, next)| {
            let real = _real(&block);
            let branches =
                real.iter().filter(|one| one.what.as_ref().is_some_and(|what| what.op == Operation::Branch)).count();
            let jump = real
                .last()
                .filter(
                    |one| one.what.as_ref().is_some_and(|what| {
                        what.op == Operation::Jump && !what.indirect && next.is_some() && what.target == next
                    }),
                );
            match jump {
                Some(jump) if branches <= 1 => {
                    let insns = block
                        .insns
                        .iter()
                        .map(|one| if Arc::ptr_eq(one, jump) { lir::bytes_only(one) } else { Arc::clone(one) })
                        .collect();
                    block.with_insns(insns)
                }
                _ => block,
            }
        })
        .collect()
}

/// Each block placed after the jump that reaches it, where no block is already.
///
/// The raise lays a C loop out as it reads, test first, so even entered at
/// its body the latch jumped back to the test every pass. Every fall-through
/// is written as a jump first, which makes any order correct; `threaded` then
/// drops the jumps the order made redundant and turns the test into one
/// branch back to the body.
pub fn placed(body: &LirBody) -> Result<LirBody, masm::Unprintable> {
    _placed(body, false, false, None, None, 0)
}

/// The blocks in the order `MachineBlockPlacement` lays them out (see
/// `placement`).
fn _placed(
    body: &LirBody,
    size: bool,
    aggressive: bool,
    tail_dup: Option<usize>,
    hot: Option<placement::HotTailDup>,
    epilogue: usize,
) -> Result<LirBody, masm::Unprintable> {
    _placed_ext(body, size, aggressive, tail_dup, hot, None, epilogue, None, true)
}

/// `_placed`, with the size order of `-apply-ext-tsp-for-size` where
/// `ext_tsp` and `size`; `Some(true)` weighs it by static frequency.
fn _placed_ext(
    body: &LirBody,
    size: bool,
    aggressive: bool,
    tail_dup: Option<usize>,
    hot: Option<placement::HotTailDup>,
    top: Option<placement::TopClocks>,
    epilogue: usize,
    ext_tsp: Option<bool>,
    goto_copies: bool,
) -> Result<LirBody, masm::Unprintable> {
    let explicit = _explicit(body)?;
    if body.source_order {
        return Ok(body.with_blocks(explicit));
    }
    Ok(placed_explicit(body, explicit, size, aggressive, tail_dup, hot, top, epilogue, ext_tsp, goto_copies))
}

/// `_placed_ext` for blocks whose fall-throughs are already jumps: a target
/// whose own pass made them explicit (arm64's `layout::fold`) calls this, and
/// `explicit` stands in for `body.blocks`.
pub fn placed_explicit(
    body: &LirBody,
    explicit: Vec<Block>,
    size: bool,
    aggressive: bool,
    tail_dup: Option<usize>,
    hot: Option<placement::HotTailDup>,
    top: Option<placement::TopClocks>,
    epilogue: usize,
    ext_tsp: Option<bool>,
    goto_copies: bool,
) -> LirBody {
    let natural = loopy::loops(&explicit, Some(body.entry));
    let busy = Frequency::of(body);
    let (blocks, odds) = placement::order(
        &explicit,
        body.entry,
        &body.odds,
        &busy,
        &natural,
        size,
        aggressive,
        tail_dup,
        hot,
        top,
        epilogue,
        ext_tsp,
        goto_copies.then(|| body.address_symbols.keys().copied().collect()),
    );
    _reachable(&LirBody { odds, ..body.clone() }, blocks)
}

/// The blocks the branch folding must keep as they are: a loop's header, and a
/// block whose address is taken, which a `blockaddress` names and an
/// `indirectbr` reaches by it (`MachineBasicBlock::hasAddressTaken`, which
/// `BranchFolding` checks before it removes or merges a block).
fn _protected(body: &LirBody) -> BTreeSet<i64> {
    body.loop_trip_counts.iter().map(|(header, _count)| *header).chain(body.address_symbols.keys().copied()).collect()
}

pub fn threaded(body: &LirBody) -> LirBody {
    let body = _hoisted(body);
    let body = _reachable(&body, body.blocks.clone());
    branchfold::folded(&body, &_protected(&body))
}

/// The value `one` is renamed to, through every rename after it.
fn _root(
    rename: &IndexMap<u32, u32>,
    mut one: u32,
) -> u32 {
    while let Some(next) = rename.get(&one) {
        one = *next;
    }
    one
}

/// An edge block's anchors moved up before the branch into it, where the other
/// way reads nothing they define.
///
/// A phi copy the allocation made an identity emits nothing, but its anchor
/// keeps a virtual definition on the edge, and `_passage` will not thread
/// around it: sum_three's loop ended `je exit; jmp top` for one. Before the
/// branch it defines the same value on both edges, harmless on the one that
/// never reads it; the edge block is then only a jump.
pub fn _hoisted(body: &LirBody) -> LirBody {
    let mut blocks = body.blocks.clone();
    let index: IndexMap<i64, usize> = blocks.iter().enumerate().map(|(position, block)| (block.at, position)).collect();
    let predecessors = _predecessors(&blocks);
    // Where each value is live on entry, from the values to their blocks: a
    // hoist moves the anchors' values alone, and the rest are not looked
    // at.
    let mut live: Option<(IndexMap<u32, BTreeSet<i64>>, Mentions)> = None;
    for position in 0..blocks.len() {
        let block = &blocks[position];
        let parents = predecessors.get(&block.at);
        // The cheap tests first: most blocks have no anchor or are not a lone
        // edge of their parent.
        if block.succ.len() != 1
            || parents.map_or(0, BTreeSet::len) != 1
            || !block.phis.is_empty()
            || !block.insns.iter().any(|one| _inert(one))
        {
            continue;
        }
        let (anchors, rest): (Vec<Arc<Insn>>, Vec<Arc<Insn>>) =
            block.insns.iter().cloned().partition(|one| _inert(one));
        if rest.iter().any(|one| one.what.as_ref().is_none_or(|what| what.op != Operation::Jump)) {
            continue;
        }
        let parent = *parents.and_then(|parents| parents.first()).expect("one predecessor");
        let before = &blocks[index[&parent]];
        if before.succ.len() != 2 || !before.succ.contains(&block.at) {
            continue;
        }
        let Some(&other) = before.succ.iter().find(|at| **at != block.at) else {
            continue;
        };
        // Only the values these anchors define are asked: each is worked out
        // when first asked, from the blocks that name it, not for every value
        // of the function (one solve, 2.3 M Ir on d_faces -O2).
        let (reads, mentions) = live.get_or_insert_with(|| (IndexMap::default(), Mentions::of(&blocks)));
        let unknown: BTreeSet<u32> =
            anchors.iter().flat_map(|one| &one.defines).copied().filter(|value| !reads.contains_key(value)).collect();
        if !unknown.is_empty() {
            for (value, entering) in mentions.live_in_of(&blocks, &unknown) {
                reads.insert(value, entering);
            }
            for value in &unknown {
                reads.entry(*value).or_default();
            }
        }
        if anchors
            .iter()
            .flat_map(|one| &one.defines)
            .any(|value| reads.get(value).is_some_and(|at| at.contains(&other)))
        {
            continue;
        }
        let mut cut = before.insns.len();
        while cut > 0
            && before.insns[cut - 1]
                .what
                .as_ref()
                .is_some_and(|what| matches!(what.op, Operation::Branch | Operation::Jump))
        {
            cut -= 1;
        }
        let insns = before.insns[..cut].iter().chain(&anchors).chain(&before.insns[cut..]).cloned().collect();
        let (at, before) = (index[&parent], before.with_insns(insns));
        blocks[at] = before;
        blocks[position] = blocks[position].with_insns(rest);
        // What is live of a value depends on that value's own definitions and
        // reads alone: only the values the moved anchors name changed
        // (a full dataflow of every value for each hoist was
        // most of this pass in a nest of copied loops).
        if let Some((held, mentions)) = live.as_mut() {
            let named: BTreeSet<u32> = anchors
                .iter()
                .flat_map(|one| {
                    one.defines
                        .iter()
                        .chain(&one.uses)
                        .copied()
                        .chain(one.delivers.iter().map(|(held, _)| held.value))
                        .chain(one.requires.iter().map(|(held, _)| held.value))
                })
                .collect();
            // The parent now mentions what the anchors name.
            for value in &named {
                mentions.add(*value, at);
            }
            for (value, entering) in mentions.live_in_of(&blocks, &named) {
                held.insert(value, entering);
            }
        }
        if llrm_support::env_flag!("LLRM_CHECK_JUMPS") {
            if let Some((held, _)) = &live {
                let fresh = _live_values(&blocks);
                assert!(
                    blocks.iter().all(|block| {
                        let live = fresh.get(&block.at);
                        held.iter()
                            .all(|(value, at)| at.contains(&block.at) == live.is_some_and(|live| live.contains(value)))
                    }),
                    "{}: the values live on entry to the blocks, patched past a hoist, are not those of a new solve",
                    body.name
                );
            }
        }
    }
    body.with_blocks(blocks)
}

/// An inserted anchor: no bytes and no machine effect, only a virtual
/// definition. What emits code or writes a register (the stackifier's `sahf`,
/// a pseudo that clobbers the flags) is an instruction.
fn _inert(one: &Insn) -> bool {
    one.what.as_ref().is_some_and(|what| what.op == Operation::Nothing)
        && one.inserted()
        && one.spread.is_empty()
        && !one.emits()
        && one.clobbers.is_empty()
        && one.clobbers_high.is_empty()
        && one.requires.is_empty()
        && one.delivers.is_empty()
}

/// The blocks that name each value, and the edges between blocks, which a hoist
/// does not change: what the liveness of a few values is found from.
struct Mentions {
    /// A superset of the positions of the blocks that name a value, as an
    /// instruction operand or a phi's.
    named: IndexMap<u32, Vec<usize>>,
    parents: IndexMap<i64, Vec<usize>>,
    /// The blocks whose end a phi reads each value at.
    carried: IndexMap<u32, BTreeSet<usize>>,
}

impl Mentions {
    fn of(blocks: &[Block]) -> Self {
        let position: IndexMap<i64, usize> = blocks.iter().enumerate().map(|(at, block)| (block.at, at)).collect();
        let mut parents: IndexMap<i64, Vec<usize>> = IndexMap::default();
        let mut named: IndexMap<u32, Vec<usize>> = IndexMap::default();
        let mut carried: IndexMap<u32, BTreeSet<usize>> = IndexMap::default();
        for (at, block) in blocks.iter().enumerate() {
            for to in &block.succ {
                parents.entry(*to).or_default().push(at);
            }
            for phi in &block.phis {
                named.entry(phi.result).or_default().push(at);
                for (from, value) in &phi.incoming {
                    if let Some(from) = position.get(from) {
                        carried.entry(*value).or_default().insert(*from);
                    }
                }
            }
            for one in &block.insns {
                let values = one
                    .defines
                    .iter()
                    .chain(&one.uses)
                    .copied()
                    .chain(one.delivers.iter().map(|(held, _)| held.value))
                    .chain(one.requires.iter().map(|(held, _)| held.value));
                for value in values {
                    let places = named.entry(value).or_default();
                    if places.last() != Some(&at) {
                        places.push(at);
                    }
                }
            }
        }
        Self { named, parents, carried }
    }

    fn add(
        &mut self,
        value: u32,
        at: usize,
    ) {
        self.named.entry(value).or_default().push(at);
    }

    /// Where each of `values` is live on entry to a block: `_live_values` for
    /// those alone. A value is live where a path from the start of the
    /// block reaches a read of it that no definition comes before; the
    /// block's own instructions decide, backwards from its end, by the earliest
    /// mention.
    fn live_in_of(
        &self,
        blocks: &[Block],
        values: &BTreeSet<u32>,
    ) -> IndexMap<u32, BTreeSet<i64>> {
        #[derive(Clone, Copy, PartialEq)]
        enum Transfer {
            Gen,
            Kill,
        }
        let mut found: IndexMap<u32, BTreeSet<i64>> = IndexMap::default();
        for &value in values {
            // Only the blocks that name the value are not passed through.
            let mut how: IndexMap<usize, Transfer> = IndexMap::default();
            for &at in self.named.get(&value).into_iter().flatten() {
                let block = &blocks[at];
                let mut mark = None;
                for one in block.insns.iter().rev() {
                    if one.defines.contains(&value) || one.delivers.iter().any(|(held, _)| held.value == value) {
                        mark = Some(Transfer::Kill);
                    }
                    if one.uses.contains(&value) || one.requires.iter().any(|(held, _)| held.value == value) {
                        mark = Some(Transfer::Gen);
                    }
                }
                if block.phis.iter().any(|phi| phi.result == value) {
                    mark = Some(Transfer::Kill);
                }
                if let Some(mark) = mark {
                    how.insert(at, mark);
                }
            }
            let ends = self.carried.get(&value);
            let mut entering: BTreeSet<usize> = BTreeSet::new();
            let mut work: Vec<usize> = Vec::new();
            for &at in how.keys().chain(ends.into_iter().flatten()) {
                let live_out = ends.is_some_and(|set| set.contains(&at));
                if (how.get(&at) == Some(&Transfer::Gen) || (!how.contains_key(&at) && live_out)) && entering.insert(at)
                {
                    work.push(at);
                }
            }
            while let Some(at) = work.pop() {
                for &parent in self.parents.get(&blocks[at].at).into_iter().flatten() {
                    if !how.contains_key(&parent) && entering.insert(parent) {
                        work.push(parent);
                    }
                }
            }
            found.insert(value, entering.into_iter().map(|at| blocks[at].at).collect());
        }
        found
    }
}

#[cfg(test)]
thread_local! {
    /// How many times every value's liveness was solved at once.
    pub(crate) static LIVE_SOLVES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Per block, the virtual values live on entry.
fn _live_values(blocks: &[Block]) -> IndexMap<i64, BTreeSet<u32>> {
    #[cfg(test)]
    LIVE_SOLVES.with(|solves| solves.set(solves.get() + 1));
    let by_at: IndexMap<i64, &Block> = blocks.iter().map(|block| (block.at, block)).collect();
    let mut carried: IndexMap<i64, BTreeSet<u32>> = IndexMap::default();
    for block in blocks {
        for phi in &block.phis {
            for (at, value) in &phi.incoming {
                carried.entry(*at).or_default().insert(*value);
            }
        }
    }
    let nodes: Vec<&Block> = blocks.iter().collect();
    dataflow::solve(
        &nodes,
        Direction::Backward,
        |_| BTreeSet::new(),
        |at, into: &IndexMap<i64, BTreeSet<u32>>| {
            let mut live = carried.get(&at).cloned().unwrap_or_default();
            for to in &by_at[&at].succ {
                if let Some(after) = into.get(to) {
                    live.extend(after.iter().copied());
                }
            }
            live
        },
        |at, after| {
            let block = by_at[&at];
            let mut live = after.clone();
            for one in block.insns.iter().rev() {
                for value in one.defines.iter().copied().chain(one.delivers.iter().map(|(held, _)| held.value)) {
                    live.remove(&value);
                }
                live.extend(one.uses.iter().copied().chain(one.requires.iter().map(|(held, _)| held.value)));
            }
            for phi in &block.phis {
                live.remove(&phi.result);
            }
            live
        },
    )
    .output
}

/// Duplicate a terminal tail when doing so costs no bytes and removes a jump.
///
/// Frame teardown is emitted around RETURN rather than represented in LIR, so
/// its exact selected size is supplied by the emitter.  Source-owned tails are
/// deliberately excluded: duplicating them would duplicate provenance,
/// fixups, or line anchors rather than merely choosing a machine layout.
pub fn duplicated_returns(
    body: LirBody,
    return_overhead: &dyn Fn() -> i64,
) -> LirBody {
    let mut body = body;
    loop {
        let blocks = body.blocks.clone();
        let by_at: IndexMap<i64, &Block> = blocks.iter().map(|block| (block.at, block)).collect();
        let predecessors = _predecessors(&blocks);
        let mut changed = false;
        for tail in &blocks {
            // Parent order reaches only sums and a map keyed by `at`.
            let parents: Vec<&Block> =
                predecessors.get(&tail.at).into_iter().flatten().filter_map(|at| by_at.get(at).copied()).collect();
            if tail.at == body.entry || parents.len() < 2 || parents.iter().any(|parent| parent.succ != [tail.at]) {
                continue;
            }
            let Some(tail_bytes) = _duplicable_return_size(body.bits, tail) else { continue };
            let prepared: Vec<Option<(&LirBlock, i64)>> =
                parents.iter().map(|parent| _return_parent(body.bits, parent, tail.at)).collect();
            if prepared.iter().any(Option::is_none) {
                continue;
            }
            let copies: Vec<(&LirBlock, i64)> = prepared.into_iter().flatten().collect();
            let saved: i64 = copies.iter().map(|(_parent, jump_size)| jump_size).sum();
            if saved == 0 {
                continue;
            }
            let tail_size = return_overhead() + tail_bytes;
            if parents.len() as i64 * tail_size > tail_size + saved {
                continue;
            }

            let replacement: IndexMap<i64, Block> =
                copies.iter().map(|(parent, _jump_size)| (parent.at, _with_return(parent, tail))).collect();
            body = LirBody {
                blocks: blocks
                    .iter()
                    .filter(|block| block.at != tail.at)
                    .map(|block| replacement.get(&block.at).unwrap_or(block).clone())
                    .collect(),
                ..body
            };
            changed = true;
            break;
        }
        if !changed {
            return body;
        }
    }
}

/// An arm's bytes but its final jump, as selected; none where an
/// instruction has no encoding here.
fn _arm_bytes(
    bits: u32,
    block: &LirBlock,
) -> Option<i64> {
    let real = _real(block);
    let body = real.split_last().map_or(&real[..], |(last, rest)| {
        if last.what.as_ref().is_some_and(|what| what.op == Operation::Jump) { rest } else { &real[..] }
    });
    body.iter()
        .map(|one| {
            select::priced_in(bits, one.what.as_ref()?, 0, None, false, false, None).map(|made| made.code.len() as i64)
        })
        .sum()
}

/// Selected bytes in a source-unowned terminal return block, without the frame
/// teardown the emitter adds.
pub fn _duplicable_return_size(
    bits: u32,
    block: &LirBlock,
) -> Option<i64> {
    let real = _real(block);
    if !block.phis.is_empty()
        || !block.succ.is_empty()
        || real.is_empty()
        || real[real.len() - 1].what.as_ref().is_none_or(|what| what.op != Operation::Return)
        // A sibling call names its callee by the instruction's id, which a copy
        // does not keep.
        || real[real.len() - 1].what.as_ref().is_some_and(|what| what.is_sibling_call())
        // A return that pops 64 KB or more is several instructions
        // (`masm::moved_return`), not one `ret`.
        || real[real.len() - 1].what.as_ref().is_some_and(|what| matches!(
            what.sources.first(),
            Some(crate::model::ir::Loc::Imm(popped)) if popped.value > llrm_x86::calling::RET_POPS_MOST
        ))
        || block.insns.iter().any(|one| {
            !one.inserted()
                || one.what.is_none()
                || one.symbol == Some(true)
                || one.group.is_some()
                || !one.spread.is_empty()
                || one.what.as_ref().is_some_and(|what| {
                    matches!(
                        what.op,
                        Operation::Barrier | Operation::Branch | Operation::Call | Operation::Data | Operation::Jump
                    )
                })
        })
    {
        return None;
    }
    let emitted: Vec<Option<select::Emitted>> = real
        .iter()
        .map(|one| select::priced_in(bits, one.what.as_ref().expect("checked above"), 0, None, false, false, None))
        .collect();
    if emitted.iter().any(Option::is_none) {
        return None;
    }
    Some(emitted.iter().flatten().map(|one| one.code.len() as i64).sum::<i64>())
}

/// A dedicated edge to target and the shortest jump bytes it can save.
pub fn _return_parent(
    bits: u32,
    block: &LirBlock,
    target: i64,
) -> Option<(&LirBlock, i64)> {
    let real = _real(block);
    let last = real.last()?;
    let what = last.what.as_ref()?;
    if what.op == Operation::Jump {
        if what.target != Some(target)
            || !last.inserted()
            || last.symbol == Some(true)
            || last.group.is_some()
            || !last.spread.is_empty()
        {
            return None;
        }
        let emitted =
            select::priced_in(bits, &Semantics { target: Some(2), ..what.clone() }, 0, None, true, false, None);
        return emitted.map(|emitted| (block, emitted.code.len() as i64));
    }
    if matches!(
        what.op,
        Operation::Branch | Operation::Call | Operation::Data | Operation::Return
    ) {
        return None;
    }
    Some((block, 0))
}

/// Replace parent's dedicated edge with a fresh copy of tail.
pub fn _with_return(
    parent: &LirBlock,
    tail: &LirBlock,
) -> Block {
    let real = _real(parent);
    let jump = real.last().filter(|last| last.what.as_ref().is_some_and(|what| what.op == Operation::Jump));
    let anchor = match jump {
        Some(jump) => jump.at,
        None => parent.insns.last().map_or(parent.at, |last| last.at),
    };
    let kept = parent.insns.iter().filter(|one| jump.is_none_or(|jump| !Arc::ptr_eq(one, jump))).cloned();
    let copies = tail
        .insns
        .iter()
        .map(
            |one| Arc::new(Insn { at: anchor, covers: Some((anchor, anchor)), spread: Vec::new(), ..(**one).clone() }),
        );
    LirBlock { succ: tail.succ.clone(), ..parent.with_insns(kept.chain(copies).collect()).into_inner() }.into()
}

/// The last two of `_real(block)`, the last first, without making the rest.
fn _real_tail(block: &LirBlock) -> (Option<Arc<Insn>>, Option<Arc<Insn>>) {
    let nop = |one: &Insn| {
        one.what.as_ref().is_some_and(|what| what.op == Operation::Nothing && what.name.as_deref() == Some("nop"))
    };
    let mut real = block.insns.iter().rev().filter(|one| !one.is_meta() && !nop(one));
    (real.next().cloned(), real.next().cloned())
}

/// The instructions that print.
/// The block's work: neither meta instructions nor source `nop`s.
pub fn _real(block: &LirBlock) -> Vec<Arc<Insn>> {
    _work(block).cloned().collect()
}

/// [`_real`], not copied: the block's work in place.
fn _work(block: &LirBlock) -> impl Iterator<Item = &Arc<Insn>> {
    let nop = |one: &Insn| {
        one.what.as_ref().is_some_and(|what| what.op == Operation::Nothing && what.name.as_deref() == Some("nop"))
    };
    block.insns.iter().filter(move |one| !one.is_meta() && !nop(one))
}

/// Where a block with no work goes.
///
/// Meta instructions are not work: threading past them strands no bytes,
/// since an unreachable block keeps what it owns. An identity copy's anchor
/// is: it defines a value on this edge, and threading around it would leave
/// the successor's operand naming a value no surviving instruction defines.
pub fn _passage(block: &LirBlock) -> Option<i64> {
    if !block.phis.is_empty() {
        return None;
    }
    // At most two are looked at: none, or exactly one that jumps.
    let mut work = _work(block);
    match (work.next(), work.next()) {
        (None, _) if block.succ.len() == 1 => Some(block.succ[0]),
        (Some(only), None) if only.what.as_ref().is_some_and(|what| what.op == Operation::Jump) => {
            only.what.as_ref().and_then(|what| what.target)
        }
        _ => None,
    }
}

/// [`_passage`] where the anchors of identity copies are no work: the values
/// they define are read by no pass left.
pub fn _passage_late(block: &LirBlock) -> Option<i64> {
    if !block.phis.is_empty() {
        return None;
    }
    let mut work = _work(block).filter(|one| !_inert(one));
    match (work.next(), work.next()) {
        (None, _) if block.succ.len() == 1 => Some(block.succ[0]),
        (Some(only), None) if only.what.as_ref().is_some_and(|what| what.op == Operation::Jump) => {
            only.what.as_ref().and_then(|what| what.target)
        }
        _ => None,
    }
}

/// `threaded` for a body about to be assembled: the edge blocks that only
/// hold an identity copy's anchor are bypassed.
///
/// DEVIATE LATE-1 (owner m32, exit 2026-11-21). The pin's `VirtRegRewriter`
/// deletes an identity copy where allocation ends, so `OptimizeBranches` finds
/// the edge block empty. Here the anchor keeps the virtual definition for
/// `machinecp` and the passes before `ControlFlow`, so the bypass waits for
/// the last reader of values. Exit: delete identity copies at the end of
/// allocation and drop the anchors' value uses in `machinecp`.
pub fn threaded_late(body: &LirBody) -> LirBody {
    branchfold::folded_late(body, &_protected(body))
}

pub fn _predecessors(blocks: &[Block]) -> IndexMap<i64, BTreeSet<i64>> {
    let mut found: IndexMap<i64, BTreeSet<i64>> = IndexMap::default();
    for block in blocks {
        for one in &block.succ {
            found.entry(*one).or_default().insert(block.at);
        }
    }
    found
}

pub fn _reachable(
    body: &LirBody,
    blocks: Vec<Block>,
) -> LirBody {
    // The table of the blocks that stay is kept, as the pin's block frequency
    // map keeps the others when BranchFolding erases a block.
    let mut made = body.with_blocks(blocks);
    _prune(&mut made);
    _forget_moved_inflow(body, &mut made);
    made
}

// The table of `after` without the blocks whose predecessors differ from
// `before`'s: a block that gained or lost an edge (copied, threaded, merged)
// runs as often as what now reaches it, and a block the table does not hold
// is worked out from its predecessors. A stale entry stays until a later
// rewrite leaves the verifier ("runs 1.000 times, its predecessors 0.383").
#[cfg(test)]
thread_local! {
    /// Predecessor maps `_forget_moved_inflow` built.
    pub(super) static PREDECESSOR_MAPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(super) fn _forget_moved_inflow(
    before: &LirBody,
    after: &mut LirBody,
) {
    let Some(kept) = after.frequencies.as_ref() else { return };
    // The same blocks with the same successors have the same predecessors.
    if before.blocks.len() == after.blocks.len()
        && before.blocks.iter().zip(&after.blocks).all(|(was, is)| was.at == is.at && was.succ == is.succ)
    {
        return;
    }
    let reached = |body: &LirBody| {
        #[cfg(test)]
        PREDECESSOR_MAPS.with(|count| count.set(count.get() + 1));
        let mut from: IndexMap<i64, BTreeSet<i64>> = IndexMap::default();
        for one in &body.blocks {
            for to in one.succ.iter() {
                from.entry(*to).or_default().insert(one.at);
            }
        }
        from
    };
    let (was, is) = (reached(before), reached(after));
    if !kept.0.keys().any(|at| was.get(at) != is.get(at)) {
        return;
    }
    let table = kept.0.iter().filter(|(at, _)| was.get(*at) == is.get(*at)).map(|(at, runs)| (*at, *runs)).collect();
    after.frequencies = Some(Arc::new(lir::BlockFrequencies(table)));
}

/// `body` with the blocks its entry does not reach stripped to their source
/// bytes, in place: a reached block is moved, not copied.
pub fn _prune(body: &mut LirBody) {
    let blocks = std::mem::take(&mut body.blocks);
    let reached: HashSet<i64> = {
        let by_at: IndexMap<i64, &Block> = blocks.iter().map(|block| (block.at, block)).collect();
        let (mut reached, mut work) = (HashSet::default(), vec![body.entry]);
        while let Some(one) = work.pop() {
            if reached.contains(&one) || !by_at.contains_key(&one) {
                continue;
            }
            reached.insert(one);
            work.extend(by_at[&one].succ.iter().copied());
        }
        reached
    };
    // An unreachable block's work goes and its source bytes stay, as
    // byte-only markers: layout must account for every byte. Dropped whole,
    // a fully unrolled BC loop left a hole in its source map, and a threaded
    // `jmp` passage lost its three bytes.
    body.blocks = blocks
        .into_iter()
        .filter_map(|block| {
            if reached.contains(&block.at) {
                return Some(block);
            }
            let kept: Vec<Arc<Insn>> =
                block.insns.iter().filter(|one| !one.owned().is_empty()).map(lir::bytes_only).collect();
            (!kept.is_empty()).then(|| {
                LirBlock { succ: Vec::new().into(), phis: Vec::new().into(), ..block.with_insns(kept).into_inner() }
                    .into()
            })
        })
        .collect();
    // A block dropped whole leaves the table with it.
    let present: HashSet<i64> = body.blocks.iter().map(|one| one.at).collect();
    if let Some(kept) = body.frequencies.as_mut().filter(|kept| kept.0.keys().any(|at| !present.contains(at))) {
        *kept = Arc::new(lir::BlockFrequencies(
            kept.0.iter().filter(|(at, _)| present.contains(at)).map(|(at, runs)| (*at, *runs)).collect(),
        ));
    }
}

#[cfg(test)]
#[path = "jumps_tests.rs"]
mod tests;
