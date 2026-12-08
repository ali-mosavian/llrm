//! Sets up a procedure's frame and kept registers where they are first needed,
//! not at the entry, and takes them back only on the returns that path reaches.
//!
//! # How it works
//! The frame and the registers a procedure keeps are one piece of work: set up
//! at the top of one Save block, taken back before the return of one Restore
//! block. [`crate::backend::saverestore`] finds the two blocks as LLVM's
//! `ShrinkWrapImpl` does (the nearest blocks that dominate and post-dominate
//! every use, outside any loop, no hotter than the entry); this module says
//! which blocks use the frame or a kept register and lays the result out for
//! `masm`.
//!
//! A path that never reaches Save pays nothing: no push, no frame, a bare
//! `ret`. A path that falls into a return the early paths share takes its
//! registers back at its own end, where it falls in, or, if it jumps, in the
//! one split block (`tryToSplitRestore`) every such jump goes through.
//!
//! ```mermaid
//! %%{init: {'theme':'base','themeVariables':{'fontFamily':'Segoe UI, Helvetica Neue, Arial, DejaVu Sans, sans-serif','fontSize':'15px','primaryColor':'#475569','primaryTextColor':'#ffffff','primaryBorderColor':'#334155','lineColor':'#64748b','secondaryColor':'#475569','tertiaryColor':'transparent','clusterBkg':'transparent','clusterBorder':'#64748b','edgeLabelBackground':'#334155','textColor':'#64748b','titleColor':'#64748b'},'flowchart':{'curve':'basis','nodeSpacing':38,'rankSpacing':52,'padding':16,'wrappingWidth':360,'htmlLabels':true,'useMaxWidth':true}}}%%
//! flowchart TB
//!   classDef src fill:#2563eb,stroke:#1e40af,stroke-width:2px,color:#ffffff,rx:12px,ry:12px
//!   classDef mid fill:#475569,stroke:#334155,stroke-width:2px,color:#ffffff,rx:12px,ry:12px
//!   linkStyle default stroke:#64748b,stroke-width:2.2px
//!   entry["<b>entry</b>"]:::mid
//!   early["<b>early return</b><br/><small>no push, no frame</small>"]:::mid
//!   save["<b>Save</b><br/><small>push si#59; frame</small>"]:::src
//!   loop["<b>loop</b>"]:::mid
//!   ret["<b>Restore</b><br/><small>pop si#59; ret</small>"]:::mid
//!   entry --> early
//!   entry --> save
//!   save --> loop
//!   loop --> ret
//! ```
//!
//! *One Save, one Restore*
//!
//! A wrap is refused where the placement cannot be used as it is:
//!
//! - The Restore does not end in a return and does not leave by one jump (the
//!   epilogue would sit before a branch that reads the flags).
//! - The Restore is split, and a block that takes it back does not jump to it
//!   or fall into it with no branch of its own to it.
//! - Some block the Save reaches is also reached around it, for the frame and
//!   wherever the stack pointer addresses the frame cells, so a block would be
//!   entered at two stack depths.
//!
//! Where the entry uses the frame, the registers alone are saved late (the
//! frame stays at the entry, before them). No register is set up above the
//! frame, since the frame's cells sit just below the arguments and a push
//! before the reserve would cover them: the frame comes first at Save and last
//! back at Restore.
//!
//! # Example
//! The pass places pieces while masm builds the procedure, after LIR is
//! final, so its result is in the assembly, not in a LIR dump. A function that
//! returns `k` at once when `n` is 0 and otherwise loops over calls to `g`:
//!
//! ```asm
//! f_ proc near
//! L0_0:
//!     or eax, eax
//!     je L0_13          ; early return: no push, no pop
//! L0_2:
//!     push ecx          ; set-up in the home block
//!     push ebx
//!     push esi
//!     ; ... loop with `call g_`
//! L0_14:
//!     mov eax, edx
//!     pop esi           ; taken back only on this return
//!     pop ebx
//!     pop ecx
//!     ret
//! L0_13:
//!     mov eax, edx
//!     ret
//! f_ endp
//! ```
//!
//! The three pushes sit in `L0_2`, which the early return does not reach, and
//! the early return leaves with a bare `ret`.
//!
//! From `-S` of a C function (`if (n == 0) return k;` then a loop calling `g`)
//! at -O2 -m32; the comments are added.
//!
//! # Runs
//! `wrapped` runs when masm builds a procedure's items, for a procedure that
//! saves a register or has a frame, whose blocks are all reachable from the
//! entry, and that returns. The frame is not moved in an interrupt handler, a
//! runtime entry frame, a procedure with a stack check or one with inline code.
//! Registers are not wrapped in an interrupt handler or a runtime entry frame.
//! There is no level switch beyond that.
//!
//! DEVIATE 1: LLVM's `postShrinkWrapping` splits the restore block so that the
//! paths that need nothing skip it; masm makes no new block. The epilogue goes
//! at the end of each block that was to get the split block: before its jump to
//! the restore, or where it falls into it (after a branch to another block
//! too: `jcc other; jmp restore`). A block that reaches the restore any other
//! way refuses the placement (`saverestore`'s DEVIATE 2).
//!
//! DEVIATE 2: under `size` (the m16 `-Os` targets) a restore is wrapped only
//! where it adds no byte: one epilogue, on the late path's fall-through or
//! unconditional jump, that pushes no short branch past its range (127 forward,
//! 128 back; sizes from the encoder). Two epilogues, a landing pad for a taken
//! edge, or a branch that would grow keep the registers saved at the entry. The
//! pin wraps all of those and duplicates the `ret` into each early exit, which
//! costs a byte per exit (QCport m16 -Os +9 B; queens bq16 +12 B with three
//! exits). Before: every split refused (fib bq16 -Os 1017956 clocks); now fib
//! 908496 at the same bytes. Exit: the placement is made as the pin does once
//! jumps are sized after the epilogue is placed.
//!
//! # See also
//! LLVM's
//! [`ShrinkWrap`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/ShrinkWrap.cpp).

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use llrm_lir::registers::{RegId, Regs};
use llrm_mir::module::BlockId;

use crate::analysis::loops::dominance;
use crate::backend::saverestore::{self, Frame, Frequencies};
use crate::liveness::blockfrequency::{Graph, MachineBlockFrequencyInfo};
use crate::model::ir::{self, Loc};
use crate::model::lir::{Insn, LirBlock, LirBody};

/// What a procedure sets up and takes back: the frame, or a register it keeps
/// for its caller.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Piece {
    Frame,
    Saved(RegId),
}

/// Where a procedure sets its pieces up that are not set up at its entry:
/// at the top of the block of `opens`, in that order, and taken back before
/// the return of `closes`, in that order, before what the entry set up.
#[derive(Clone, Debug, PartialEq)]
pub struct Wrap {
    pub opens: BTreeMap<i64, Vec<Piece>>,
    pub closes: BTreeMap<i64, Vec<Piece>>,
    /// Taken back at the end of the block where it falls into the restore, or
    /// in the one block its jump to the restore goes through (the edge
    /// `tryToSplitRestore` puts the epilogue on), in that order.
    pub closes_after: BTreeMap<i64, Vec<Piece>>,
    /// Taken back on the taken edge of the block's conditional branch to the
    /// restore: `masm` makes the block `tryToSplitRestore` splits the edge
    /// with, after the procedure's last.
    pub closes_taken: BTreeMap<i64, Vec<Piece>>,
    pub wrapped: BTreeSet<Piece>,
}

/// The registers `one` names, and those the call it is disturbs by its
/// convention.
pub fn named(
    regs: Regs,
    one: &Insn,
) -> BTreeSet<RegId> {
    let mut found = BTreeSet::new();
    any_named(regs, one, |register| {
        found.insert(register);
        false
    });
    found
}

#[cfg(test)]
thread_local! {
    /// Walks of an instruction's operands by `any_named`.
    static NAMED_WALKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Whether `test` holds of a register `one` names (`named`'s, as it finds
/// them, none collected): what `useOrDefCSROrFI` asks of each operand.
fn any_named(
    regs: Regs,
    one: &Insn,
    mut test: impl FnMut(RegId) -> bool,
) -> bool {
    #[cfg(test)]
    NAMED_WALKS.with(|walks| walks.set(walks.get() + 1));
    if one.call.iter().flat_map(|call| call.disturbs.iter()).any(|register| test(regs.root(*register))) {
        return true;
    }
    let Some(what) = &one.what else { return false };
    what.dests
        .iter()
        .chain(&what.sources)
        .any(
            |place| match place {
                Loc::Reg(ir::Reg { register, .. }) => test(regs.root(*register)),
                Loc::Mem(ir::Mem { through, index_through, .. }) => {
                    test(regs.root(*through)) || test(regs.root(*index_through))
                }
                _ => false,
            },
        )
}

/// Whether `one` reads or writes the frame or the stack pointer: a frame cell
/// or argument, a push or pop, or an instruction the printer cannot read.
fn touches_frame(one: &Insn) -> bool {
    let Some(what) = &one.what else { return false };
    if matches!(
        what.op,
        ir::Operation::Push | ir::Operation::Pop | ir::Operation::Leave | ir::Operation::Escape
    )
        || (what.op == ir::Operation::Nothing
            && what.name.as_deref().is_some_and(|name| name.starts_with("push") || name.starts_with("pop")))
    {
        return true;
    }
    what.dests.iter().chain(&what.sources).any(Loc::in_frame)
}

/// What `wrapped` was asked of a body and what it answered: the wrap of a
/// function is asked up to five times (`saved_first`, `Sequences::of`,
/// `returnsplit::save_of`) with the same arguments, and each ask worked out
/// the dominators, cycles, frequencies and uses of the whole body again.
/// ShrinkWrap runs once in the pin. Its answer depends on the instructions
/// (identity, as `Stamp`), the edges and entry, and the arguments, so a body
/// that differs in any is asked afresh.
#[derive(Default)]
struct Asked(Vec<Answer>);

struct Answer {
    stamp: crate::analysis::facts::Stamp,
    shape: (i64, bool, u8, Vec<Vec<i64>>),
    args: (BTreeSet<RegId>, Option<(RegId, RegId)>, bool, bool, bool, bool),
    wrap: Option<Wrap>,
}

/// The asks kept per body: a body rewritten between asks leaves the old ones
/// behind.
const ASKS_KEPT: usize = 4;

fn shape_of(body: &LirBody) -> (i64, bool, u8, Vec<Vec<i64>>) {
    (body.entry, body.noreturn, body.bits as u8, body.blocks.iter().map(|block| block.succ.to_vec()).collect())
}

/// The wrap of `body` for the registers `kept`, and for the frame where `frame`
/// names the frame register and the stack pointer, if one is worth having:
/// `ShrinkWrapImpl`'s one Save and one Restore (`saverestore`), every piece set
/// up at the top of Save and taken back before the return of Restore.
/// No register is set up above the frame, whichever register addresses its
/// cells: they sit directly below the arguments, and a push before the
/// reserve would put the cells over it. With `stack_addressed` the stack
/// pointer addresses them at the depth each block is entered at, and every
/// block must be entered at one, whatever a piece sets up. With `size` a
/// restore that needs the epilogue placed on an edge is refused. Without
/// `moves` the frame stays at the entry and only the registers are wrapped.
pub fn wrapped(
    body: &LirBody,
    kept: &BTreeSet<RegId>,
    frame: Option<(RegId, RegId)>,
    moves: bool,
    stack_addressed: bool,
    size: bool,
    pushes_align: bool,
) -> Option<Wrap> {
    let shape = shape_of(body);
    let args = (kept.clone(), frame, moves, stack_addressed, size, pushes_align);
    let found = body
        .facts
        .0
        .stash::<Asked, _>(
            |asked| asked
                .0
                .iter()
                .find(|answer| {
                    answer.args == args
                        && answer.shape == shape
                        && answer.stamp.differing(body).is_some_and(|changed| changed.is_empty())
                })
                .map(|answer| answer.wrap.clone()),
        );
    if let Some(wrap) = found {
        return wrap;
    }
    let wrap = wrapped_afresh(body, kept, frame, moves, stack_addressed, size, pushes_align);
    let answer = Answer { stamp: crate::analysis::facts::Stamp::of(body), shape, args, wrap: wrap.clone() };
    body.facts
        .0
        .stash::<Asked, _>(
            |asked| {
                if asked.0.len() == ASKS_KEPT {
                    asked.0.remove(0);
                }
                asked.0.push(answer);
            },
        );
    wrap
}

/// The placement `saverestore` made for a body and the registers and frame it
/// was asked for: it does not depend on `stack_addressed` or `size`, which
/// only refuse a placement afterwards, so the two asks a procedure's frame
/// decision makes (with and without the stack addressing the cells) solve once.
#[derive(Default)]
struct Placed(Vec<PlacedAnswer>);

struct PlacedAnswer {
    stamp: crate::analysis::facts::Stamp,
    shape: (i64, bool, u8, Vec<Vec<i64>>),
    args: (BTreeSet<RegId>, Option<(RegId, RegId)>, bool),
    placement: Option<saverestore::Placement>,
}

fn placed_once(
    body: &LirBody,
    kept: &BTreeSet<RegId>,
    frame: Option<(RegId, RegId)>,
    pushes_align: bool,
    solve: impl FnOnce() -> Option<saverestore::Placement>,
) -> Option<saverestore::Placement> {
    let shape = shape_of(body);
    let args = (kept.clone(), frame, pushes_align);
    let found = body
        .facts
        .0
        .stash::<Placed, _>(
            |placed| placed
                .0
                .iter()
                .find(|answer| {
                    answer.args == args
                        && answer.shape == shape
                        && answer.stamp.differing(body).is_some_and(|changed| changed.is_empty())
                })
                .map(|answer| answer.placement.clone()),
        );
    if let Some(placement) = found {
        return placement;
    }
    let placement = solve();
    let answer =
        PlacedAnswer { stamp: crate::analysis::facts::Stamp::of(body), shape, args, placement: placement.clone() };
    body.facts
        .0
        .stash::<Placed, _>(
            |placed| {
                if placed.0.len() == ASKS_KEPT {
                    placed.0.remove(0);
                }
                placed.0.push(answer);
            },
        );
    placement
}

fn wrapped_afresh(
    body: &LirBody,
    kept: &BTreeSet<RegId>,
    frame: Option<(RegId, RegId)>,
    moves: bool,
    stack_addressed: bool,
    size: bool,
    pushes_align: bool,
) -> Option<Wrap> {
    body.facts.0.bump("shrinkwrap");
    if body.noreturn || (kept.is_empty() && (frame.is_none() || !moves)) || body.blocks.is_empty() {
        return None;
    }
    let from_entry = dominance(&body.blocks, Some(body.entry));
    // Every block must be reached from the entry: a block only the runtime
    // enters has no dominator.
    if body.blocks.iter().any(|block| !from_entry.reachable(block.at)) {
        return None;
    }
    let graph = Graph::of(body);
    let frequencies = Frequent { info: &MachineBlockFrequencyInfo::of(body) };
    // The frame and the registers at one Save; where the entry uses the frame
    // (its arguments are addressed through it), the registers alone are saved
    // late and the frame stays at the entry, set up before them.
    let framed = frame.is_some();
    let mut attempts = vec![framed && moves];
    if framed && moves {
        attempts.push(false);
    }
    for with_frame in attempts {
        let uses = Uses::of(body, kept, frame.filter(|_| with_frame), pushes_align);
        let placed = placed_once(body, kept, frame.filter(|_| with_frame), pushes_align, || {
            body.facts.0.bump("saverestore");
            saverestore::run(&graph, &uses, &frequencies)
        });
        let Some(placement) = placed else { continue };
        // DEVIATE 1: the consumer makes no block to split the restore; it puts
        // the epilogue at the end of each predecessor, before its jump to the
        // restore or where it falls into it, and refuses any other.
        let split = placement.split.as_deref().unwrap_or_default();
        // Under `size` the split is taken only where it adds no byte: one
        // epilogue, on a fall-through or an unconditional jump, that pushes no
        // short branch past its range (see DEVIATE 2). The caller states `size`
        // only for a target that says so (the pin has no such check).
        if size {
            let pops = kept.len() + usize::from(with_frame);
            let at = match (uses.is_return(placement.restore), split) {
                _ if never_leaves(body, placement.restore) => None,
                (true, []) => None,
                (true, [one]) if ends_on_edge_into(body, *one, placement.restore) => Some(*one),
                (false, []) => Some(placement.restore),
                _ => continue,
            };
            if at.is_some_and(|at| epilogue_outgrows_a_jump(body, at, pops)) {
                continue;
            }
        }
        if !split.iter().all(|&one| {
            ends_on_edge_into(body, one, placement.restore) || ends_on_taken_edge_into(body, one, placement.restore)
        }) {
            continue;
        }
        let (save, restore) = (body.blocks[placement.save.0 as usize].at, body.blocks[placement.restore.0 as usize].at);
        // The epilogue goes before a return. A restore that does not end in
        // one has it before its one jump, or at its end: nothing else may leave
        // it, for the flags and the stack as the jump finds them.
        let returns = uses.is_return(placement.restore);
        if !returns && !split.is_empty() {
            continue;
        }
        // A Restore no path leaves (it ends in a call that does not return)
        // has nothing to take back: the pin's epilogues go into return blocks
        // only, so a frame needed on a cold path alone is set up there.
        let never_leaves = never_leaves(body, placement.restore);
        let leaves = (!returns && !never_leaves).then(|| body.blocks[placement.restore.0 as usize].succ.to_vec());
        if leaves.as_ref().is_some_and(|leaves| !leaves_by_one_jump(body, placement.restore, leaves)) {
            continue;
        }
        // A block the save reaches that something else also reaches is entered
        // at two depths; the edges the epilogue is on are where it has run.
        if stack_addressed || with_frame {
            let torn_down: Vec<(i64, i64)> = match &leaves {
                Some(leaves) => leaves.iter().map(|&next| (restore, next)).collect(),
                None => split.iter().map(|one| (body.blocks[one.0 as usize].at, restore)).collect(),
            };
            let from_save = reached_from(body, save, &torn_down);
            if body.blocks.iter().any(|block| from_save.contains(&block.at) && !from_entry.dominates(save, block.at)) {
                continue;
            }
        }
        // Registers pushed after the frame move the stack pointer under the
        // `[sp+d]` operands of the blocks the Save reaches (a call's outgoing
        // arguments): the push would be the first of them. The pin saves the
        // frame and the registers together, so it has no such place.
        if let (true, false, Some((_, stack))) = (framed, with_frame, frame) {
            let stack = body.regs().root(stack);
            let torn_down: Vec<(i64, i64)> = match &leaves {
                Some(leaves) => leaves.iter().map(|&next| (restore, next)).collect(),
                None => split.iter().map(|one| (body.blocks[one.0 as usize].at, restore)).collect(),
            };
            let from_save = reached_from(body, save, &torn_down);
            let through_stack = |place: &Loc| match place {
                Loc::Mem(ir::Mem { through, index_through, .. }) => {
                    body.regs().root(*through) == stack || body.regs().root(*index_through) == stack
                }
                _ => false,
            };
            if body.blocks.iter().filter(|block| from_save.contains(&block.at)).any(|block| {
                block
                    .insns
                    .iter()
                    .filter_map(|one| one.what.as_ref())
                    .any(|what| what.dests.iter().chain(&what.sources).any(&through_stack))
            }) {
                continue;
            }
        }
        let mut pieces: Vec<Piece> = Vec::new();
        if with_frame {
            pieces.push(Piece::Frame);
        }
        pieces.extend(kept.iter().map(|&register| Piece::Saved(register)));
        let closes: Vec<Piece> = pieces.iter().rev().copied().collect();
        let mut closes_taken = BTreeMap::new();
        let (closes, closes_after) = if !split.is_empty() {
            let mut after = BTreeMap::new();
            for &one in split {
                let at = body.blocks[one.0 as usize].at;
                if ends_on_taken_edge_into(body, one, placement.restore) {
                    closes_taken.insert(at, closes.clone());
                } else {
                    after.insert(at, closes.clone());
                }
            }
            (BTreeMap::new(), after)
        } else if returns {
            (BTreeMap::from([(restore, closes)]), BTreeMap::new())
        } else if never_leaves {
            (BTreeMap::new(), BTreeMap::new())
        } else {
            (BTreeMap::new(), BTreeMap::from([(restore, closes)]))
        };
        return Some(Wrap {
            wrapped: pieces.iter().copied().collect(),
            opens: BTreeMap::from([(save, pieces)]),
            closes,
            closes_after,
            closes_taken,
        });
    }
    None
}

/// The bytes of each instruction of a body, or none where one's size is not
/// known: worked out once for the instructions a body has, not once for each
/// of the up to five times a function's wrap is asked (the pin asks its
/// analyses once).
pub struct InstructionSizes;

impl crate::analysis::facts::Fact for InstructionSizes {
    type Result = Option<Vec<Vec<usize>>>;
    type Inputs = crate::analysis::facts::Stamp;
    const NAME: &'static str = "instruction-sizes";

    fn run(body: &LirBody) -> Self::Result {
        body.blocks
            .iter()
            .map(|block| {
                block
                    .insns
                    .iter()
                    .map(|insn| match &insn.what {
                        None => Some(0),
                        Some(what) => crate::backend::select::emit_in(body.bits, what, 0, None, true, false, None)
                            .map(|made| made.code.len()),
                    })
                    .collect()
            })
            .collect()
    }

    fn inputs(body: &LirBody) -> crate::analysis::facts::Stamp {
        crate::analysis::facts::Stamp::of(body)
    }

    fn held_by(
        kept: &crate::analysis::facts::Stamp,
        body: &LirBody,
    ) -> bool {
        kept.differing(body).is_some_and(|changed| changed.is_empty())
    }
}

/// Whether `pops` one-byte pops at the end of block `at` push a short branch
/// over them out of its range (127 forward, 128 back), or an instruction's size
/// is not known: the epilogue is then not free in bytes.
fn epilogue_outgrows_a_jump(
    body: &LirBody,
    at: BlockId,
    pops: usize,
) -> bool {
    let sizes = body.facts.0.get::<InstructionSizes>(body);
    let Some(sizes) = sizes.as_ref() else { return true };
    let mut block_of: crate::support::hash::HashMap<i64, usize> = Default::default();
    for (index, other) in body.blocks.iter().enumerate() {
        block_of.entry(other.at).or_insert(index);
    }
    let mut start = Vec::with_capacity(sizes.len() + 1);
    let mut offset = 0usize;
    for block in sizes.iter() {
        start.push(offset);
        offset += block.iter().sum::<usize>();
    }
    start.push(offset);
    let last = at.0 as usize;
    let epilogue = start[last + 1];
    for (b, block) in body.blocks.iter().enumerate() {
        let mut end = start[b];
        for (i, insn) in block.insns.iter().enumerate() {
            end += sizes[b][i];
            let Some(target) = insn.what.as_ref().and_then(|what| what.target) else { continue };
            let Some(&t) = block_of.get(&target) else { continue };
            // The block's own final jump has the epilogue before it.
            if b == last && i + 1 == block.insns.len() {
                continue;
            }
            // The bytes go in at `epilogue`: what starts at or after it moves.
            let (low, high) = (end.min(start[t]), end.max(start[t]));
            let moved = |place: usize| place >= epilogue;
            let at_branch = end - sizes[b][i];
            if moved(at_branch) != moved(start[t])
                && high - low + pops > if start[t] >= end { 127 } else { 128 }
                && high - low <= if start[t] >= end { 127 } else { 128 }
            {
                return true;
            }
        }
    }
    false
}

/// Whether the end of `from` is on its one edge into `to` and no other: it
/// jumps to `to` (the epilogue goes before the jump, so a branch ahead of the
/// jump to the block's other successor leaves before it), or falls into `to`,
/// the block laid out after it, with no jump.
fn ends_on_edge_into(
    body: &LirBody,
    from: BlockId,
    to: BlockId,
) -> bool {
    let (Some(block), Some(restore)) = (body.blocks.get(from.0 as usize), body.blocks.get(to.0 as usize)) else {
        return false;
    };
    let next = from.0 + 1 == to.0;
    let only = block.succ.len() == 1 && block.succ.contains(&restore.at);
    let Some(what) =
        block.insns.iter().rev().find(|one| crate::backend::masm::prints(one)).and_then(|one| one.what.as_ref())
    else {
        return next && only;
    };
    match what.op {
        ir::Operation::Jump => what.target == Some(restore.at),
        // The edge not taken falls through.
        ir::Operation::Branch => next && block.succ.contains(&restore.at) && what.target != Some(restore.at),
        ir::Operation::Return => false,
        _ => next && only,
    }
}

/// Whether `from` ends in a conditional branch that takes it to `to` and
/// falls into another block, or in that branch and a jump to the other
/// successor: the edge `tryToSplitRestore` splits is the taken one.
fn ends_on_taken_edge_into(
    body: &LirBody,
    from: BlockId,
    to: BlockId,
) -> bool {
    let (Some(block), Some(restore)) = (body.blocks.get(from.0 as usize), body.blocks.get(to.0 as usize)) else {
        return false;
    };
    let mut printed =
        block.insns.iter().rev().filter(|one| crate::backend::masm::prints(one)).filter_map(|one| one.what.as_ref());
    let Some(what) = printed.next() else { return false };
    // A two-way block ends in the branch and a jump to the other successor.
    if what.op == ir::Operation::Jump && what.target != Some(restore.at) {
        return printed
            .next()
            .is_some_and(|branch| branch.op == ir::Operation::Branch && branch.target == Some(restore.at));
    }
    what.op == ir::Operation::Branch && what.target == Some(restore.at) && from.0 + 1 != to.0
}

/// Whether `from` leaves by one jump, or falls out by none, and so can take the
/// epilogue at its end.
/// Whether `block` is left by no edge and ends in no return: it ends in a call
/// that does not come back.
fn never_leaves(
    body: &LirBody,
    block: BlockId,
) -> bool {
    body.blocks
        .get(block.0 as usize)
        .is_some_and(
            |one| one.succ.is_empty()
                && !one
                    .insns
                    .iter()
                    .rev()
                    .find(|insn| crate::backend::masm::prints(insn))
                    .is_some_and(|insn| insn.what.as_ref().is_some_and(|what| what.op == ir::Operation::Return)),
        )
}

fn leaves_by_one_jump(
    body: &LirBody,
    from: BlockId,
    leaves: &[i64],
) -> bool {
    let Some(block) = body.blocks.get(from.0 as usize) else { return false };
    let last = block.insns.iter().rev().find(|one| crate::backend::masm::prints(one)).and_then(|one| one.what.as_ref());
    leaves.len() == 1
        && match last.map(|what| what.op) {
            None => true,
            Some(ir::Operation::Jump) => true,
            Some(ir::Operation::Branch | ir::Operation::Return) => false,
            Some(_) => true,
        }
}

/// The blocks reached from `from` without crossing the `cut` edges.
fn reached_from(
    body: &LirBody,
    from: i64,
    cut: &[(i64, i64)],
) -> BTreeSet<i64> {
    let mut block_of: crate::support::hash::HashMap<i64, &LirBlock> = Default::default();
    for one in &body.blocks {
        block_of.entry(one.at).or_insert(one);
    }
    let mut seen = BTreeSet::from([from]);
    let mut work = vec![from];
    while let Some(at) = work.pop() {
        let Some(block) = block_of.get(&at) else { continue };
        for &next in block.succ.iter() {
            if !cut.contains(&(at, next)) && seen.insert(next) {
                work.push(next);
            }
        }
    }
    seen
}

/// What `body`'s blocks do with the frame and the kept registers
/// (`useOrDefCSROrFI`).
struct Uses<'a> {
    body: &'a LirBody,
    kept: &'a BTreeSet<RegId>,
    frame_registers: BTreeSet<RegId>,
    framed: bool,
    /// A call is aligned to more than a push, so it follows every push.
    pushes_align: bool,
    /// Per block, whether it touches: asked again by every pass over the
    /// blocks, scanned once.
    touched: std::cell::RefCell<Vec<Option<bool>>>,
    /// How many blocks were scanned.
    scans: std::cell::Cell<usize>,
}

impl<'a> Uses<'a> {
    fn of(
        body: &'a LirBody,
        kept: &'a BTreeSet<RegId>,
        frame: Option<(RegId, RegId)>,
        pushes_align: bool,
    ) -> Self {
        let regs = body.regs();
        let frame_registers =
            frame.iter().flat_map(|(pointer, stack)| [regs.root(*pointer), regs.root(*stack)]).collect();
        Self {
            body,
            kept,
            frame_registers,
            framed: frame.is_some(),
            pushes_align,
            touched: std::cell::RefCell::new(vec![None; body.blocks.len()]),
            scans: std::cell::Cell::new(0),
        }
    }

    /// `useOrDefCSROrFI`: any frame index is a use, an incoming argument's
    /// included, so a function whose entry block reads a stack argument keeps
    /// its Save there, framed or not (x_collatz -O3: the saves were wrapped
    /// past the early exit and the epilogue paid a `jmp` to the shared bare
    /// `ret`).
    fn insn_needs(
        &self,
        one: &Insn,
    ) -> bool {
        let regs = self.body.regs();
        touches_frame(one)
            // `ShrinkWrap::useOrDefCSROrFI`: a frame setup or destroy pseudo
            // (`ADJCALLSTACKDOWN`/`UP`, around every call) needs the frame,
            // and the saves where the pad that aligns a call counts them. A
            // call aligned to no more than a push needs neither of the saves.
            || ((self.framed || self.pushes_align) && one.what.as_ref().is_some_and(|what| what.op == ir::Operation::Call))
            || any_named(regs, one, |register| {
                (self.framed && self.frame_registers.contains(&register)) || self.kept.contains(&register)
            })
    }

    fn block(
        &self,
        block: BlockId,
    ) -> &LirBlock {
        &self.body.blocks[block.0 as usize]
    }
}

impl Frame for Uses<'_> {
    /// `X86FrameLowering::canUseAsPrologue`: the frame's `sub esp` writes the
    /// flags, so a block entered with a flag live (a second `jcc` on one
    /// `cmp`) cannot set it up. DEVIATE: the pin keeps the block and adjusts
    /// with `lea`; here the Save moves up to a block the flags are not live
    /// into.
    fn can_use_as_prologue(
        &self,
        block: BlockId,
    ) -> bool {
        !self.framed || !crate::backend::peephole::flags_live_in(self.body, self.block(block).at)
    }

    fn touches(
        &self,
        block: BlockId,
        _: bool,
    ) -> bool {
        if let Some(known) = self.touched.borrow()[block.0 as usize] {
            return known;
        }
        self.scans.set(self.scans.get() + 1);
        let found = self.block(block).insns.iter().any(|one| self.insn_needs(one));
        self.touched.borrow_mut()[block.0 as usize] = Some(found);
        found
    }

    fn terminators_touch(
        &self,
        block: BlockId,
    ) -> bool {
        let last = self.block(block).insns.last();
        last.is_some_and(|one| {
            one.what.as_ref().is_some_and(|what| {
                matches!(
                    what.op,
                    ir::Operation::Branch | ir::Operation::Jump | ir::Operation::Return
                )
            }) && self.insn_needs(one)
        })
    }

    fn is_return(
        &self,
        block: BlockId,
    ) -> bool {
        self.block(block)
            .insns
            .last()
            .is_some_and(|one| one.what.as_ref().is_some_and(|what| what.op == ir::Operation::Return))
    }
}

/// `MachineBlockFrequencyInfo` as the placement reads it.
struct Frequent<'a> {
    info: &'a MachineBlockFrequencyInfo,
}

impl Frequencies for Frequent<'_> {
    fn entry(&self) -> u64 {
        self.info.get_entry_freq().get_frequency()
    }

    fn block(
        &self,
        block: BlockId,
    ) -> u64 {
        self.info.get_block_freq(block.0 as usize).get_frequency()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::model::ir::{Imm, Reg, Semantics};
    use crate::support::hash::IndexMap;

    fn insn(
        at: i64,
        what: Semantics,
    ) -> Arc<Insn> {
        Arc::new(Insn::new(at, Some((at, at + 2)), Some(what), vec![], vec![]))
    }

    /// Writes `register`.
    fn touch(
        at: i64,
        register: RegId,
    ) -> Arc<Insn> {
        let one = Semantics {
            name: Some("mov".into()),
            dests: vec![Loc::Reg(Reg { register, width: 4 })],
            sources: vec![Loc::Imm(Imm { value: 1, width: 2, address: None })],
            ..Semantics::new(ir::Operation::Move)
        };
        insn(at, one)
    }

    fn branch(
        at: i64,
        target: i64,
    ) -> Arc<Insn> {
        insn(at, Semantics { name: Some("je".into()), target: Some(target), ..Semantics::new(ir::Operation::Branch) })
    }

    fn ret(at: i64) -> Arc<Insn> {
        insn(at, Semantics { name: Some("ret".into()), ..Semantics::new(ir::Operation::Return) })
    }

    fn block(
        at: i64,
        insns: Vec<Arc<Insn>>,
        succ: Vec<i64>,
    ) -> LirBlock {
        LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) }
    }

    fn body(blocks: Vec<LirBlock>) -> LirBody {
        let blocks = crate::model::lir::shared(blocks);
        LirBody::new("wrap", blocks[0].at, blocks, IndexMap::default(), IndexMap::default())
    }

    /// The placement asks of each block twice (the walk, then the dirty
    /// set): the second ask rescanned its instructions, 4596 scans of d_faces
    /// where the blocks held half.
    #[test]
    fn test_a_block_asked_twice_is_scanned_once() {
        let blocks = vec![block(0, vec![touch(0, RegId::EBX), ret(2)], vec![])];
        let kept = BTreeSet::from([RegId::EBX]);
        let body = body(blocks);
        let uses = Uses::of(&body, &kept, None, false);
        assert!(uses.touches(BlockId(0), false) && uses.touches(BlockId(0), true));
        assert_eq!(uses.scans.get(), 1);
    }

    /// A framed ask walked the operands of an instruction twice, once for the
    /// frame's registers and once for the kept ones: `insn_needs` was 28M Ir
    /// of memory_expansion -O2. One walk tests both.
    #[test]
    fn test_an_instruction_is_walked_once_to_see_if_it_needs_the_frame_or_a_kept_register() {
        let one = touch(0, RegId::EBX);
        let kept = BTreeSet::from([RegId::EBX]);
        let body = body(vec![block(0, vec![one.clone(), ret(2)], vec![])]);
        let uses = Uses::of(&body, &kept, Some((RegId::EBP, RegId::ESP)), false);
        assert!(uses.framed, "the premise: a framed ask");
        let before = NAMED_WALKS.with(std::cell::Cell::get);
        assert!(uses.insn_needs(&one));
        assert_eq!(NAMED_WALKS.with(std::cell::Cell::get) - before, 1, "the operands were walked more than once");
    }

    /// A register named only as the base or the index of a memory operand is
    /// a use: `any_named` must find both, as `named`'s set did.
    #[test]
    fn test_a_register_named_as_an_address_base_or_index_is_found() {
        let place = Loc::Mem(ir::Mem { through: RegId::ESI, index_through: RegId::EBX, ..ir::Mem::new(None, 4) });
        let one =
            insn(0, Semantics { name: Some("mov".into()), dests: vec![place], ..Semantics::new(ir::Operation::Move) });
        let regs = body(vec![block(0, vec![], vec![])]).regs();
        for register in [RegId::ESI, RegId::EBX] {
            assert!(any_named(regs, &one, |named| named == regs.root(register)), "{register:?} not found");
            assert!(named(regs, &one).contains(&regs.root(register)));
        }
        assert!(!any_named(regs, &one, |named| named == regs.root(RegId::EDI)));
    }

    fn named_branch(
        at: i64,
        name: &str,
        target: i64,
    ) -> Arc<Insn> {
        insn(at, Semantics { name: Some(name.into()), target: Some(target), ..Semantics::new(ir::Operation::Branch) })
    }

    /// `fib` with its recursion copied into itself four deep: `cmp edi,4; jb
    /// early; push rbx; sub rsp,48; jne late`. The frame was set up in the
    /// block of the second jump, whose flags the `sub` wrote: `fib(4)` took the
    /// wrong arm and `fib(5)` returned 6 (bench frames printed 619185, not
    /// 616371). The Save must sit where no flag is live.
    #[test]
    fn test_a_frame_is_not_set_up_in_a_block_entered_with_the_flags_live() {
        let compare = insn(
            0,
            Semantics {
                name: Some("cmp".into()),
                sources: vec![Loc::Reg(Reg { register: RegId::EDI, width: 4 })],
                ..Semantics::new(ir::Operation::Compare)
            },
        );
        let blocks = vec![
            block(0, vec![compare, named_branch(2, "jb", 30)], vec![30, 10]),
            block(10, vec![touch(10, RegId::ESP), named_branch(12, "jne", 20)], vec![20, 14]),
            block(14, vec![touch(14, RegId::ESP)], vec![20]),
            block(20, vec![touch(20, RegId::ESP), ret(22)], vec![]),
            block(30, vec![ret(30)], vec![]),
        ];
        let wrap = wrapped(&body(blocks), &BTreeSet::new(), Some((RegId::EBP, RegId::ESP)), true, false, false, false);
        assert!(wrap.is_none_or(|wrap| !wrap.opens.contains_key(&10)), "the frame opens in the block the flags enter");
    }

    /// The early exit saved every register the late path uses, and popped them
    /// again: hanoi's `push ecx` before the `n == 0` test.
    #[test]
    fn test_a_register_used_only_below_the_early_exit_is_saved_there_and_nowhere_else() {
        let blocks = vec![
            block(0, vec![branch(2, 1)], vec![1, 2]),
            block(1, vec![ret(10)], vec![]),
            block(2, vec![touch(20, RegId::ESI), ret(22)], vec![]),
        ];
        let wrap = wrapped(&body(blocks), &BTreeSet::from([RegId::EBX, RegId::ESI]), None, true, false, false, false)
            .expect("a wrap");
        let both = vec![Piece::Saved(RegId::EBX), Piece::Saved(RegId::ESI)];
        assert_eq!(wrap.opens, BTreeMap::from([(2, both.clone())]));
        assert_eq!(wrap.closes, BTreeMap::from([(2, both.into_iter().rev().collect())]));
    }

    /// A register the entry uses holds the save at the entry.
    #[test]
    fn test_a_register_the_entry_uses_keeps_the_save_at_the_entry() {
        let blocks = vec![
            block(0, vec![touch(0, RegId::EBX), branch(2, 1)], vec![1, 2]),
            block(1, vec![ret(10)], vec![]),
            block(2, vec![touch(20, RegId::ESI), ret(22)], vec![]),
        ];
        assert!(
            wrapped(&body(blocks), &BTreeSet::from([RegId::EBX, RegId::ESI]), None, true, false, false, false)
                .is_none()
        );
    }

    /// A return the early exit shares with the late path is reached around the
    /// save: the late path takes its register back where it falls into the
    /// return, and the early exit jumps over that.
    #[test]
    fn test_a_return_the_early_exit_shares_with_the_late_path_is_split_on_the_late_edge() {
        let blocks = vec![
            block(0, vec![branch(2, 3)], vec![3, 2]),
            block(2, vec![touch(20, RegId::ESI)], vec![3]),
            block(3, vec![ret(30)], vec![]),
        ];
        let wrap =
            wrapped(&body(blocks), &BTreeSet::from([RegId::ESI]), None, true, false, false, false).expect("a wrap");
        let esi = vec![Piece::Saved(RegId::ESI)];
        assert_eq!(wrap.opens, BTreeMap::from([(2, esi.clone())]));
        assert!(wrap.closes.is_empty());
        assert_eq!(wrap.closes_after, BTreeMap::from([(2, esi)]));
    }

    /// fib bq16 -Os: the leaf (`n < 2`) pushed and popped si and di with the
    /// rest because a split restore was refused, +10.8% clocks (1017956 vs
    /// 908496). One epilogue on the late path's fall-through adds no byte, so
    /// `size` takes it.
    #[test]
    fn test_a_single_split_restore_is_taken_under_size_where_no_jump_outgrows() {
        let blocks = vec![
            block(0, vec![branch(2, 3)], vec![3, 2]),
            block(2, vec![touch(20, RegId::ESI)], vec![3]),
            block(3, vec![ret(30)], vec![]),
        ];
        let wrap =
            wrapped(&body(blocks), &BTreeSet::from([RegId::ESI]), None, true, false, true, false).expect("a wrap");
        assert_eq!(wrap.closes_after, BTreeMap::from([(2, vec![Piece::Saved(RegId::ESI)])]));
    }

    /// The wrap of a function is asked up to five times (`saved_first`,
    /// `Sequences::of`, `save_of`), and each ask under `size` encoded every
    /// instruction of the body again: 5.5 M Ir of 160 M on memory_expansion
    /// -O2 (221 functions, 1131 asks). The sizes are worked out once.
    #[test]
    fn test_the_instruction_sizes_of_a_body_are_worked_out_once() {
        let blocks = vec![
            block(0, vec![branch(2, 3)], vec![3, 2]),
            block(2, vec![touch(20, RegId::ESI)], vec![3]),
            block(3, vec![ret(30)], vec![]),
        ];
        let body = body(blocks);
        let kept = BTreeSet::from([RegId::ESI]);
        for _ in 0..5 {
            assert!(
                wrapped(&body, &kept, None, true, false, true, false).is_some(),
                "premise: the wrap is taken under size"
            );
        }
        assert_eq!(body.facts.0.runs::<InstructionSizes>(), 1);
    }

    /// The wrap of a function is asked for up to five times with the same
    /// arguments (`saved_first`, `Sequences::of`, `save_of`), each working out
    /// the dominators, cycles, frequencies and uses of the whole body again:
    /// 161 M Ir of memory_expansion -O2's assemble (1131 asks of 221
    /// functions). It is worked out once.
    #[test]
    fn test_the_wrap_of_a_body_asked_five_times_is_worked_out_once() {
        let blocks = vec![
            block(0, vec![branch(2, 3)], vec![3, 2]),
            block(2, vec![touch(20, RegId::ESI)], vec![3]),
            block(3, vec![ret(30)], vec![]),
        ];
        let body = body(blocks);
        let kept = BTreeSet::from([RegId::ESI]);
        let first = wrapped(&body, &kept, None, true, false, false, false).expect("a wrap");
        for _ in 0..4 {
            assert_eq!(wrapped(&body, &kept, None, true, false, false, false).as_ref(), Some(&first));
        }
        assert_eq!(body.facts.0.counted("shrinkwrap"), 1);
        let _ = wrapped(&body, &kept, None, true, false, true, false);
        assert_eq!(body.facts.0.counted("shrinkwrap"), 2, "another argument is another ask");
    }

    /// The frame decision asks a body's wrap with and without the stack
    /// addressing its cells; the placement does not depend on that, and was
    /// solved for each (59M Ir of `saverestore::run` in memory_expansion -O2,
    /// every procedure twice). One solve serves both.
    #[test]
    fn test_the_placement_of_a_body_is_solved_once_for_both_stack_addressings() {
        let blocks = vec![
            block(0, vec![branch(2, 3)], vec![3, 2]),
            block(2, vec![touch(20, RegId::ESI)], vec![3]),
            block(3, vec![ret(30)], vec![]),
        ];
        let body = body(blocks);
        let kept = BTreeSet::from([RegId::ESI]);
        let plain = wrapped(&body, &kept, None, true, false, false, false);
        let addressed = wrapped(&body, &kept, None, true, true, false, false);
        assert_eq!(body.facts.0.counted("shrinkwrap"), 2, "the premise: two asks");
        assert_eq!(body.facts.0.counted("saverestore"), 1, "the placement was solved again");
        assert!(plain.is_some() && addressed.is_some());
    }

    /// The answer stands for the body it was made for: the same instructions
    /// on other edges (a rewrite that moves a successor) are asked afresh.
    #[test]
    fn test_a_body_with_other_edges_is_not_given_the_wrap_of_the_first() {
        let insns = |n: i64| vec![touch(n, RegId::ESI)];
        let make = |late: Vec<i64>| {
            body(vec![
                block(0, vec![branch(2, 3)], vec![3, 2]),
                block(2, insns(20), late),
                block(3, vec![ret(30)], vec![]),
            ])
        };
        let kept = BTreeSet::from([RegId::ESI]);
        let a = make(vec![3]);
        let first = wrapped(&a, &kept, None, true, false, false, false);
        // The same instructions, shared, behind another successor list.
        let b =
            a.with_blocks(
                a.blocks
                    .iter()
                    .map(|one| {
                        if one.at == 2 {
                            LirBlock { succ: vec![].into(), ..(**one).clone() }.into()
                        } else {
                            one.clone()
                        }
                    })
                    .collect(),
            );
        let second = wrapped(&b, &kept, None, true, false, false, false);
        assert_eq!(b.facts.0.counted("shrinkwrap"), 2, "the second body was asked afresh");
        assert!(first.is_some());
        let _ = second;
    }

    /// queens bq16 -Os grew 12 B when three exits of the late path each got a
    /// copy of the pops and a jump: more than one epilogue is refused.
    #[test]
    fn test_two_split_epilogues_are_refused_under_size() {
        let blocks = vec![
            block(0, vec![branch(2, 4)], vec![4, 2]),
            block(2, vec![touch(20, RegId::ESI), branch(22, 4)], vec![4, 3]),
            block(3, vec![touch(30, RegId::ESI)], vec![4]),
            block(4, vec![ret(40)], vec![]),
        ];
        assert!(wrapped(&body(blocks), &BTreeSet::from([RegId::ESI]), None, true, false, true, false).is_none());
    }

    /// The pops put between a short branch and its target push it past 127
    /// bytes (QCport m16 -Os +9 B): the save stays at the entry.
    #[test]
    fn test_a_split_that_pushes_a_short_branch_out_of_range_is_refused_under_size() {
        let fill = |count: i64| (0..count).map(|n| touch(100 + n, RegId::EAX)).collect::<Vec<_>>();
        // At 16 bits `mov r32, imm` is 6 bytes: 19 of them and the two below
        // are 126, the branch's whole range but one byte, and two pops
        // make it 128.
        let blocks = |count: i64| {
            vec![
                block(0, vec![branch(2, 3)], vec![3, 2]),
                block(2, [vec![touch(20, RegId::ESI), touch(21, RegId::EDI)], fill(count)].concat(), vec![3]),
                block(3, vec![ret(30)], vec![]),
            ]
        };
        let both = BTreeSet::from([RegId::ESI, RegId::EDI]);
        assert!(
            wrapped(&body(blocks(10)), &both, None, true, false, true, false).is_some(),
            "premise: a short branch is left alone"
        );
        assert!(wrapped(&body(blocks(19)), &both, None, true, false, true, false).is_none());
    }

    /// The late path that does not fall into the return but is laid out away
    /// from it jumps there: its pops go before the jump.
    #[test]
    fn test_a_late_path_that_jumps_to_the_shared_return_pops_before_the_jump() {
        let jump =
            insn(25, Semantics { name: Some("jmp".into()), target: Some(4), ..Semantics::new(ir::Operation::Jump) });
        let blocks = vec![
            block(0, vec![branch(1, 5)], vec![5, 2]),
            block(2, vec![touch(20, RegId::ESI), jump], vec![4]),
            block(5, vec![touch(50, RegId::EAX)], vec![4]),
            block(4, vec![ret(40)], vec![]),
        ];
        let wrap = wrapped(&body(blocks), &BTreeSet::from([RegId::ESI]), None, true, false, false, false);
        assert!(wrap.is_some_and(|wrap| wrap.closes_after.contains_key(&2)));
    }

    /// A late path whose conditional branch takes it to the shared return
    /// pops on that edge: the early exit still skips the prologue (x_mergesort
    /// `msort` pushed four registers before its early `jl`).
    #[test]
    fn test_a_late_path_that_branches_to_the_shared_return_pops_on_the_taken_edge() {
        let jump =
            insn(42, Semantics { name: Some("jmp".into()), target: Some(3), ..Semantics::new(ir::Operation::Jump) });
        let blocks = vec![
            block(0, vec![branch(2, 3)], vec![3, 2]),
            block(2, vec![touch(20, RegId::ESI), branch(22, 3)], vec![3, 4]),
            block(4, vec![touch(40, RegId::ESI), jump], vec![3]),
            block(3, vec![ret(30)], vec![]),
        ];
        let wrap =
            wrapped(&body(blocks), &BTreeSet::from([RegId::ESI]), None, true, false, false, false).expect("a wrap");
        assert!(
            wrap.closes_after.contains_key(&4)
                && wrap.closes_taken.contains_key(&2)
                && !wrap.closes_after.contains_key(&2)
        );
    }

    /// A late path that ends in a conditional branch to the shared return and
    /// a jump to its other successor pops on the taken edge too (x_mergesort
    /// `msort` at -O3 kept its four pushes ahead of the early `jl`: the block
    /// was `jle ret; jmp next`).
    #[test]
    fn test_a_late_path_that_branches_then_jumps_pops_on_the_taken_edge() {
        let (to_next, to_ret) = (
            insn(24, Semantics { name: Some("jmp".into()), target: Some(4), ..Semantics::new(ir::Operation::Jump) }),
            insn(42, Semantics { name: Some("jmp".into()), target: Some(3), ..Semantics::new(ir::Operation::Jump) }),
        );
        let blocks = vec![
            block(0, vec![branch(2, 3)], vec![3, 2]),
            block(2, vec![touch(20, RegId::ESI), branch(22, 3), to_next], vec![3, 4]),
            block(4, vec![touch(40, RegId::ESI), to_ret], vec![3]),
            block(3, vec![ret(30)], vec![]),
        ];
        let wrap = wrapped(&body(blocks), &BTreeSet::from([RegId::ESI]), None, true, false, false, false);
        assert!(wrap.is_some_and(|wrap| wrap.closes_taken.contains_key(&2)), "the placement was refused");
    }

    /// Two late paths that each use a register were saved and popped per exit
    /// (the sieve rows' extra `pop; ret` tails): one Save, one Restore.
    #[test]
    fn test_one_restore_serves_every_path_below_the_save() {
        let blocks = vec![
            block(0, vec![branch(5, 1)], vec![1, 5]),
            block(1, vec![touch(10, RegId::ESI), branch(3, 2)], vec![2, 3]),
            block(2, vec![touch(20, RegId::EDI)], vec![4]),
            block(3, vec![touch(30, RegId::EBX)], vec![4]),
            block(4, vec![ret(40)], vec![]),
            block(5, vec![ret(50)], vec![]),
        ];
        let kept = BTreeSet::from([RegId::EBX, RegId::ESI, RegId::EDI]);
        let wrap = wrapped(&body(blocks), &kept, None, true, false, false, false).expect("a wrap");
        assert_eq!(wrap.opens.keys().copied().collect::<Vec<_>>(), [1]);
        assert_eq!(wrap.closes.keys().copied().collect::<Vec<_>>(), [4]);
    }
}
