//! The stand-alone tail duplication after register allocation, before block
//! placement: `tailDuplicateBlocks` with `PreRegAlloc` clear and `LayoutMode`
//! clear, of
//! [TailDuplicator.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/TailDuplicator.cpp#L274).
//!
//! # How it works
//! A block is a tail when it cannot fall through, is no single-block loop and
//! holds at most two instructions counting its jump (one at `-Os`)
//! ([`shouldTailDuplicate`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/TailDuplicator.cpp#L562)).
//! After allocation nothing else is asked of it: there are no phis to
//! update, no value to rename (the registers are the machine's), and
//! `canCompletelyDuplicateBB` is not consulted. Each predecessor that goes to
//! it by a jump with no condition takes its instructions in place of the jump;
//! the tail goes when nothing reaches it. A block of one jump is bypassed
//! (`duplicateSimpleBB`).
//!
//! ```text
//!   b1: ... jmp b3        b1: ... <b3's instructions> jmp b4
//!   b2: ... jmp b3   ==>  b2: ... <b3's instructions> jmp b4
//!   b3: x; jmp b4         (b3 goes when nothing else reaches it)
//! ```
//!
//! A computed goto (an indirect jump whose every successor has its address
//! taken) is copied up to ten instructions whatever the size
//! (`terminatorIsComputedGotoWithSuccessors`): it undoes the factoring of the
//! `goto *` of an interpreter's dispatch into one block. A target may keep
//! it factored at `-Os` (DEVIATE TL4, in its timing table).
//!
//! DEVIATE TL1 (owner x87, exit 2026-12-22, measured 2026-12-01 by
//! ablation (the pin's value for this id, stamp d41ccca1c3), the pin's minus
//! ours: structural, no ablation: a copy keeps no callee; goes when the pin's
//! is no worse): a tail with a call, a call's record, a group, a symbol, bytes
//! spread over others, an indirect jump that is no computed goto or a sibling
//! call is not copied. The pin copies a call or a return after allocation; here
//! a copy keeps no callee (the callee is named by the instruction's id) and
//! claims no source bytes of its own (placement's `copied` refuses the same).
//!
//! DEVIATE TL3 (owner greedy-subreg, exit 2026-12-31): the pin's return block
//! already holds the frame's teardown, so a framed function's is longer than
//! the bound and is never copied; here the teardown is emitted after this pass,
//! so a tail that returns counts the callee-saved registers the body writes,
//! and the frame's own `pop` or `leave` where the function has a frame
//! register (kept, or addressed by the body).
//! Without it queens m64 -O2 was +24 B (copies the tail merge joined again).
//!
//! DEVIATE TL2 (no number): `Preds` is rebuilt after each tail copied, so a
//! function with many copied tails costs one pass over its blocks each; the pin
//! updates the CFG in place.
//!
//! # Example
//! The unit tests: a join of two arms holding one `mov` is copied into both
//! and removed; the same join holding a call is kept.
//!
//! # Used by
//! `flow::machine_with`, directly before block placement, when the target
//! asks for it.

use std::sync::Arc;

use llrm_lir::registers::RegId;

use super::earlytaildup::{
    Preds, can_fall_through, can_tail_duplicate, duplicate_simple, forgotten, is_simple_in, operation, real,
};
use crate::model::ir::Operation;
use crate::model::lir::{self, Block, Insn, LirBlock, LirBody};

/// `TailDuplicateSize`.
const SIZE: usize = 2;
/// What a computed goto may hold after allocation.
const COMPUTED_GOTO_SIZE: usize = 10;

/// `terminatorIsComputedGotoWithSuccessors`: the block ends in an indirect jump
/// and every successor is a block whose address is taken (a `goto *`, not a
/// jump table).
fn computed_goto(
    body: &LirBody,
    tail: &Block,
) -> bool {
    super::earlytaildup::indirect_end(tail)
        && !tail.succ.is_empty()
        && tail.succ.iter().all(|to| body.address_symbols.contains_key(to))
}

/// The tail's instructions as they would be copied, or none where it may not
/// be: [`shouldTailDuplicate`] after allocation, with this crate's refusals
/// (TL1).
fn copied(
    body: &LirBody,
    tail: &Block,
    size: bool,
    computed_at_size: bool,
    epilogue: usize,
) -> Option<Vec<Arc<Insn>>> {
    if can_fall_through(tail) || tail.succ.contains(&tail.at) || !tail.phis.is_empty() {
        return None;
    }
    if tail.insns.iter().any(|one| {
        one.call.is_some()
            || one.group.is_some()
            || one.not_duplicable
            || one.symbol == Some(true)
            || !one.spread.is_empty()
    }) {
        return None;
    }
    let computed = computed_goto(body, tail);
    let most = if size { 1 } else { SIZE };
    let most = if computed && (computed_at_size || !size) { most.max(COMPUTED_GOTO_SIZE) } else { most };
    let work = super::jumps::_real(tail);
    let plain = work
        .iter()
        .all(
            |one| one.what
                .as_ref()
                .is_some_and(
                    |what| !matches!(
                        what.op,
                        Operation::Barrier | Operation::Data | Operation::Call
                    )
                        && !what.is_sibling_call()
                        && (computed || !(matches!(what.op, Operation::Jump | Operation::Branch) && what.indirect)),
                ),
        );
    // TL3: the pin's return block holds the frame's teardown (PEI ran before
    // this pass); here the pops are emitted later, so a tail that returns
    // counts the registers the function saves.
    let returns = work.last().is_some_and(|one| operation(one) == Some(Operation::Return));
    let length = work.len() + if returns { epilogue } else { 0 };
    (plain && length <= most).then_some(work)
}

/// `tailDuplicate` of `body.blocks[at]`: its instructions in place of the jump
/// to it in each predecessor that can take them. None where nothing changes.
fn tail_duplicate(
    graph: &Preds,
    body: &LirBody,
    at: usize,
    size: bool,
    computed_at_size: bool,
    epilogue: usize,
) -> Option<LirBody> {
    let tail = &body.blocks[at];
    let work = copied(body, tail, size, computed_at_size, epilogue)?;
    if is_simple_in(graph, tail) {
        return duplicate_simple(body, at);
    }
    let preds: Vec<usize> = graph.places(tail.at).to_vec();
    // The block just before the tail that jumps to it is the one the pin sees
    // fall through; it takes the copy only when it is the last one left.
    let falls = |pred: usize| {
        pred + 1 == at
            && (real(&body.blocks[pred]).next_back().is_none_or(|last| {
                operation(last) == Some(Operation::Jump)
                    && last.what.as_ref().is_some_and(|what| what.target == Some(tail.at))
            }) || super::masm::_falls_to(&body.blocks[pred], &body.name).ok().flatten() == Some(tail.at))
    };
    let mut chosen: Vec<usize> = preds
        .iter()
        .copied()
        .filter(|&pred| pred != at && can_tail_duplicate(&body.blocks[pred]) && !falls(pred))
        .collect();
    let left: Vec<usize> = preds.iter().copied().filter(|pred| !chosen.contains(pred)).collect();
    if let [only] = left[..]
        && falls(only)
        && can_tail_duplicate(&body.blocks[only])
    {
        chosen.push(only);
    }
    if chosen.is_empty() {
        return None;
    }
    let remains = preds.iter().any(|pred| !chosen.contains(pred)) || tail.at == body.entry;
    let mut blocks: Vec<Block> = Vec::new();
    for (place, old) in body.blocks.iter().enumerate() {
        if place == at && !remains {
            continue;
        }
        if chosen.contains(&place) {
            // A predecessor with no instruction at all (it only falls into the
            // tail) is given a stand-in at its own place to anchor
            // the copy's addresses.
            let jump = old
                .insns
                .iter()
                .rev()
                .find(|one| {
                    operation(one) == Some(Operation::Jump)
                        && one.what.as_ref().is_some_and(|what| what.target == Some(tail.at))
                })
                .cloned()
                .or_else(|| old.insns.last().cloned())
                .unwrap_or_else(|| Arc::new(Insn::new(old.at, Some((old.at, old.at)), None, Vec::new(), Vec::new())));
            // A predecessor that falls into the tail has no jump to drop: its
            // last instruction stays (it was lost, `add eax, 32` of
            // __clzdi2).
            let jumps = operation(&jump) == Some(Operation::Jump)
                && jump.what.as_ref().is_some_and(|what| what.target == Some(tail.at));
            let mut insns: Vec<Arc<Insn>> = old
                .insns
                .iter()
                .map(|one| if jumps && Arc::ptr_eq(one, &jump) { lir::bytes_only(one) } else { Arc::clone(one) })
                .collect();
            insns.extend(work.iter().map(|one| super::jumps::_unowned(one, &jump)));
            let mut new = LirBlock::clone(old);
            new.insns = insns.into();
            new.succ = tail.succ.clone();
            blocks.push(new.into());
        } else {
            blocks.push(old.clone());
        }
    }
    let mut made = body.with_blocks(blocks);
    for &pred in &chosen {
        let from = body.blocks[pred].at;
        for to in tail.succ.iter() {
            if let Some(odds) = body.odds.taken.get(&(tail.at, *to)).copied() {
                made.odds.taken.insert((from, *to), odds);
            }
        }
        made.odds.taken.shift_remove(&(from, tail.at));
    }
    if !remains {
        made.odds.taken.retain(|(from, _), _| *from != tail.at);
    } else {
        made.frequencies = forgotten(&made, tail.at);
    }
    Some(made)
}

/// `tailDuplicateBlocks`: every block but the entry, once, in order.
pub fn duplicated(
    body: LirBody,
    size: bool,
    saved: &[RegId],
    free: bool,
    pointer: RegId,
) -> LirBody {
    duplicated_with(body, size, true, saved, free, pointer, false)
}

/// [`duplicated`], where `computed_at_size` says a computed goto is copied at
/// `-Os` too (the pin) or only where bytes do not come first (TL4).
pub fn duplicated_with(
    mut body: LirBody,
    size: bool,
    computed_at_size: bool,
    saved: &[RegId],
    free: bool,
    pointer: RegId,
    frame_kept: bool,
) -> LirBody {
    let epilogue = saved_count(&body, saved, free, pointer) + usize::from(framed(&body, frame_kept, free, pointer));
    let mut graph = Preds::of(&body);
    // `TailDuplicatePass::runOnMachineFunction`: `while
    // (tailDuplicateBlocks())`, the sweep repeated until it changes
    // nothing, so a block that a copy made a computed goto, passed already
    // in the order, is visited again. Each round removes a block or copies
    // into one: bounded by the blocks.
    for _ in 0..=body.blocks.len() {
        let mut changed = false;
        let mut place = 1;
        while place < body.blocks.len() {
            let at = body.blocks[place].at;
            // Most blocks fail the cheap tests: no scan of the body for them.
            if copied(&body, &body.blocks[place], size, computed_at_size, epilogue).is_some()
                && let Some(made) = tail_duplicate(&graph, &body, place, size, computed_at_size, epilogue)
            {
                body = made;
                graph = Preds::of(&body);
                changed = true;
                // The tail may be gone: what stands at `place` is the next
                // block.
                if body.blocks.get(place).is_none_or(|block| block.at != at) {
                    continue;
                }
            }
            place += 1;
        }
        if !changed {
            break;
        }
    }
    body
}

/// Whether the function will have a frame register to restore: `masm`'s
/// `framed_by` less the reserve, which is not known until after this pass (a
/// local or a spill is addressed through the frame register, so it shows in
/// the roots).
fn framed(
    body: &LirBody,
    kept: bool,
    free: bool,
    pointer: RegId,
) -> bool {
    let found = body.facts.0.get::<super::masm::BodyRoots>(body);
    kept || found.moves_stack || (!free && found.plain.contains(&body.regs().root(pointer)))
}

/// How many callee-saved registers the body writes: the pops its returns will
/// take (`masm::saved_of`, without the interrupt and runtime-entry cases). A
pub(crate) fn saved_count(
    body: &LirBody,
    saved: &[RegId],
    free: bool,
    pointer: RegId,
) -> usize {
    if let Some(kept) = &body.frame_saved {
        return kept.len();
    }
    let found = body.facts.0.get::<super::masm::BodyRoots>(body);
    let mut roots = if free { found.of_values(body.regs(), pointer) } else { found.plain.clone() };
    roots.extend(found.disturbed.iter());
    saved.iter().filter(|whole| roots.contains(whole)).count()
}

/// The phase: tail duplication after allocation.
pub struct TailDuplicate {
    pub size: bool,
    /// A computed goto is copied at `-Os` too (the pin); off where bytes come
    /// first (DEVIATE TL4, `CpuTable::skip_computed_goto_copies_at_size`).
    pub computed_at_size: bool,
    /// The callee-saved registers (whole), whether the frame register is free,
    /// and the frame pointer: what `masm::saved_of` reads.
    pub saved: Vec<RegId>,
    pub free: bool,
    pub pointer: RegId,
    /// The function keeps its frame register whatever it holds (`kept`); a
    /// body that addresses it has one too (TL3 counts the frame's `pop`).
    pub frame_kept: bool,
}

impl crate::model::passes::LIRTransform for TailDuplicate {
    fn class_name(&self) -> &'static str {
        "TailDuplicate"
    }

    fn name(&self) -> &str {
        "taildup"
    }

    fn transform(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, String> {
        Ok(duplicated_with(
            body,
            self.size,
            self.computed_at_size,
            &self.saved,
            self.free,
            self.pointer,
            self.frame_kept,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ir::{Imm, Loc, Semantics};
    use crate::support::hash::IndexMap;

    fn work(value: u32) -> Arc<Insn> {
        let what = Semantics {
            name: Some("mov".into()),
            dests: vec![Loc::Held(crate::model::ir::Held { value, width: 4, offset: 0 })],
            sources: vec![Loc::Imm(Imm { value: 1, width: 4, address: None })],
            ..Semantics::new(Operation::Move)
        };
        Arc::new(Insn::new(0, Some((0, 0)), Some(what), vec![value], vec![]))
    }

    fn of(
        name: &str,
        op: Operation,
        target: Option<i64>,
    ) -> Arc<Insn> {
        let what = Semantics { name: Some(name.into()), target, ..Semantics::new(op) };
        Arc::new(Insn::new(0, Some((0, 0)), Some(what), vec![], vec![]))
    }

    fn jump(to: i64) -> Arc<Insn> {
        of("jmp", Operation::Jump, Some(to))
    }

    fn block(
        at: i64,
        insns: Vec<Arc<Insn>>,
        succ: &[i64],
    ) -> LirBlock {
        LirBlock { succ: succ.to_vec().into(), ..LirBlock::new(at, insns) }
    }

    fn body(blocks: Vec<LirBlock>) -> LirBody {
        LirBody::new("t", 0, blocks.into_iter().map(Block::from).collect(), IndexMap::default(), IndexMap::default())
    }

    /// Two arms jump to a join of `insns` that jumps on to 9.
    fn join(insns: Vec<Arc<Insn>>) -> LirBody {
        let mut tail = insns;
        tail.push(jump(9));
        body(vec![
            block(0, vec![of("jne", Operation::Branch, Some(2)), jump(1)], &[1, 2]),
            block(1, vec![work(1), jump(3)], &[3]),
            block(2, vec![work(2), jump(3)], &[3]),
            block(9, vec![work(8), work(9), of("ret", Operation::Return, None)], &[]),
            block(3, tail, &[9]),
        ])
    }

    /// `duplicated` for a function that saves nothing.
    fn dup(
        body: LirBody,
        size: bool,
    ) -> LirBody {
        duplicated(body, size, &[], false, RegId::default())
    }

    fn names(block: &Block) -> Vec<String> {
        block
            .insns
            .iter()
            .filter_map(|one| one.what.as_ref()?.name.as_deref().filter(|name| !name.is_empty()).map(str::to_owned))
            .collect()
    }

    fn at(
        body: &LirBody,
        block: i64,
    ) -> &Block {
        body.blocks.iter().find(|one| one.at == block).unwrap()
    }

    /// sfm16_float_cmp -Os (5 B per object on the pin): the join of two arms,
    /// one move and a jump, stayed a block both arms jumped to. After
    /// allocation it is copied verbatim into each arm (the registers are the
    /// machine's: no value is renamed) and the join is gone.
    #[test]
    fn test_a_join_is_copied_verbatim_into_each_arm_and_removed() {
        let done = dup(join(vec![work(3)]), false);
        assert!(done.blocks.iter().all(|block| block.at != 3), "the join is gone");
        for arm in [1, 2] {
            assert_eq!(names(at(&done, arm)), ["mov", "mov", "jmp"], "arm {arm}");
            assert_eq!(at(&done, arm).succ.iter().copied().collect::<Vec<_>>(), [9]);
        }
        let copies: Vec<Vec<u32>> = [1, 2]
            .iter()
            .map(|arm| at(&done, *arm).insns.iter().flat_map(|one| one.defines.clone()).collect())
            .collect();
        assert_eq!(copies, [vec![1, 3], vec![2, 3]], "the copy defines what the tail defined");
    }

    /// A tail of two instructions is too long; at `-Os` one is (the jump alone
    /// is the most).
    #[test]
    fn test_the_size_bound_is_two_instructions_and_one_at_os() {
        assert!(!dup(join(vec![work(3), work(4)]), false).blocks.iter().all(|b| b.at != 3));
        assert!(dup(join(vec![]), true).blocks.iter().all(|b| b.at != 3));
        assert!(!dup(join(vec![work(3)]), true).blocks.iter().all(|b| b.at != 3));
    }

    /// queens `place` (m64 -O2, +24 B): a return block of a function that saves
    /// registers has the pops in it in the pin, so it is too long to copy;
    /// copied here, tail merging joined the copies again. A frameless
    /// function's `ret` is copied.
    #[test]
    fn test_a_tail_that_returns_counts_the_pops_it_will_take() {
        let shape = || {
            body(vec![
                block(0, vec![of("jne", Operation::Branch, Some(2)), jump(1)], &[1, 2]),
                block(1, vec![work(1), jump(3)], &[3]),
                block(2, vec![work(2), jump(3)], &[3]),
                block(9, vec![work(8), work(9), of("ret", Operation::Return, None)], &[]),
                block(3, vec![work(3), of("ret", Operation::Return, None)], &[]),
            ])
        };
        assert!(dup(shape(), false).blocks.iter().all(|block| block.at != 3), "frameless: copied");
        let mut framed = shape();
        framed.frame_saved = Some(vec![RegId::default(), RegId::default()]);
        assert!(duplicated(framed, false, &[], false, RegId::default()).blocks.iter().any(|block| block.at == 3));
    }

    /// `double_across_a_call_result` m16 -Os (+2 B): the pin's return block
    /// holds the frame's `pop bp` as well as the `ret`, two instructions, so
    /// one at `-Os` is too long to copy; the `ret` alone was copied here.
    #[test]
    fn test_a_tail_that_returns_counts_the_frame_pop_where_the_frame_is_kept() {
        let shape = || {
            body(vec![
                block(0, vec![of("jne", Operation::Branch, Some(2)), jump(1)], &[1, 2]),
                block(1, vec![work(1), jump(3)], &[3]),
                block(2, vec![work(2), jump(3)], &[3]),
                block(3, vec![of("ret", Operation::Return, None)], &[]),
            ])
        };
        let copied = |frame_kept| {
            duplicated_with(shape(), true, true, &[], false, RegId::default(), frame_kept).blocks.len() == 3
        };
        assert!(copied(false), "no frame: the lone ret is copied at -Os");
        assert!(!copied(true), "a kept frame's pop is in the return block: two instructions, kept at -Os");
    }

    /// A call is not copied (TL1): a copy keeps no callee.
    #[test]
    fn test_a_tail_with_a_call_is_kept() {
        let kept = dup(join(vec![of("call", Operation::Call, Some(7))]), false);
        assert!(kept.blocks.iter().any(|block| block.at == 3));
    }

    /// A predecessor that ends in a condition cannot take a copy; the others
    /// do, and the tail stays for it (after allocation there is no
    /// `canCompletelyDuplicateBB`).
    #[test]
    fn test_a_predecessor_with_a_condition_leaves_the_tail_for_it() {
        let shape = body(vec![
            block(0, vec![of("jne", Operation::Branch, Some(3)), jump(1)], &[1, 3]),
            block(1, vec![work(1), jump(3)], &[3]),
            block(9, vec![work(8), work(9), of("ret", Operation::Return, None)], &[]),
            block(3, vec![work(3), jump(9)], &[9]),
        ]);
        let done = dup(shape, false);
        assert_eq!(names(at(&done, 1)), ["mov", "mov", "jmp"]);
        assert!(done.blocks.iter().any(|block| block.at == 3), "block 0 still reaches the tail");
    }
    /// sfm16_float_i2f `-m64 -O1` (any of six softfloat helpers together): a
    /// predecessor with no instruction that only falls into the tail was
    /// chosen to take the copy and the compile panicked with "a block with
    /// an instruction". It takes the copy like the other arm.
    #[test]
    fn test_an_empty_predecessor_that_falls_into_the_tail_takes_the_copy() {
        let shape = body(vec![
            block(0, vec![of("jne", Operation::Branch, Some(2)), jump(1)], &[1, 2]),
            block(1, Vec::new(), &[3]),
            block(3, vec![work(3), jump(9)], &[9]),
            block(2, vec![work(2), jump(3)], &[3]),
            block(9, vec![work(8), work(9), of("ret", Operation::Return, None)], &[]),
        ]);
        let done = dup(shape, false);
        assert_eq!(names(at(&done, 1)), ["mov", "jmp"]);
        assert_eq!(names(at(&done, 2)), ["mov", "mov", "jmp"]);
    }

    fn indirect_jump() -> Arc<Insn> {
        let what = Semantics { name: Some("jmp".into()), indirect: true, ..Semantics::new(Operation::Jump) };
        Arc::new(Insn::new(0, Some((0, 0)), Some(what), vec![], vec![]))
    }

    /// An interpreter's dispatch: `handlers` blocks (1..) each jump to block
    /// 9, which holds `work` moves and an indirect jump back to them.
    /// `taken`: the handlers' addresses are taken (`goto *`), not a jump table.
    fn dispatch(
        handlers: i64,
        work_in_dispatch: usize,
        taken: bool,
    ) -> LirBody {
        let ids: Vec<i64> = (1..=handlers).collect();
        let mut blocks = vec![block(0, vec![jump(99)], &[99])];
        for id in &ids {
            blocks.push(block(*id, vec![work(*id as u32), jump(99)], &[99]));
        }
        let mut dispatch = (0..work_in_dispatch).map(|one| work(100 + one as u32)).collect::<Vec<_>>();
        dispatch.push(indirect_jump());
        blocks.push(block(99, dispatch, &ids));
        let mut body = body(blocks);
        if taken {
            body.address_symbols = Arc::new(ids.iter().map(|id| (*id, format!("$BA{id}"))).collect());
        }
        body
    }

    /// QB `exec_loop` m32 -O2: the block before the dispatch ran into it with
    /// no jump at all. `falls` read only a jump to the tail, or no
    /// instruction, as falling, so that block took a copy of the dispatch
    /// too: the dispatch no longer dominated its handlers and `alignBlocks`
    /// found no loop (119 loops, none over 20 blocks; the pin keeps one of
    /// 469). The pin skips a predecessor that is the layout successor and
    /// `canFallThrough`.
    #[test]
    fn test_a_predecessor_that_runs_into_the_dispatch_keeps_falling() {
        let mut source = dispatch(4, 1, true);
        let at_end = source.blocks.len() - 1;
        let mut blocks: Vec<Block> = source.blocks.clone();
        blocks.insert(at_end, block(50, vec![work(50)], &[99]).into());
        // A predecessor that ends in a condition keeps the dispatch from being
        // merged into the last one.
        blocks.insert(1, block(60, vec![of("jne", Operation::Branch, Some(99)), jump(1)], &[99, 1]).into());
        source = source.with_blocks(blocks);
        let done = dup(source, false);
        assert_eq!(names(at(&done, 50)), ["mov"], "the layout predecessor falls into the dispatch");
        assert!(done.blocks.iter().any(|block| block.at == 99), "the dispatch stays for it");
        assert_eq!(names(at(&done, 1)).last().map(String::as_str), Some("jmp"), "a handler takes the copy");
        assert!(at(&done, 1).succ.len() > 1, "...and leaves by the table");
    }

    /// dbl_fn m64 -O2 (+15% over gcc, 182M against 158M instructions): the
    /// dispatch of the QB interpreter's `exec_loop` stayed one block that its
    /// 100 handlers jumped to, 5 instructions a dispatch; the pin copies a
    /// computed goto into each handler after allocation (gcc and clang: 3).
    #[test]
    fn test_a_computed_goto_dispatch_is_copied_into_every_handler() {
        let done = dup(dispatch(20, 4, true), false);
        assert!(done.blocks.iter().all(|block| block.at != 99), "the dispatch is gone");
        for handler in 1..=20 {
            assert_eq!(names(at(&done, handler)), ["mov", "mov", "mov", "mov", "mov", "jmp"], "handler {handler}");
        }
    }

    /// The copy is for a `goto *`: the jump of a jump table (its successors'
    /// addresses are not taken) and a dispatch past ten instructions stay one
    /// block.
    #[test]
    fn test_a_jump_table_or_a_long_dispatch_is_kept() {
        assert!(dup(dispatch(20, 4, false), false).blocks.iter().any(|block| block.at == 99));
        assert!(dup(dispatch(20, 10, true), false).blocks.iter().any(|block| block.at == 99));
        assert!(dup(dispatch(20, 9, true), false).blocks.iter().all(|block| block.at != 99));
    }

    /// At `-Os` a computed goto is still copied (the pin raises the bound to
    /// ten after the size cap).
    #[test]
    fn test_a_computed_goto_is_copied_at_os() {
        assert!(dup(dispatch(20, 4, true), true).blocks.iter().all(|block| block.at != 99));
    }

    /// TL4: a target that keeps bytes first leaves the dispatch one block at
    /// `-Os` only.
    #[test]
    fn test_a_target_can_keep_a_computed_goto_factored_at_os() {
        let kept = |size| {
            duplicated_with(dispatch(20, 4, true), size, false, &[], false, RegId::default(), false)
                .blocks
                .iter()
                .any(|block| block.at == 99)
        };
        assert!(kept(true), "at -Os the dispatch stays one block");
        assert!(!kept(false), "at -O2 it is copied");
    }

    /// QB `exec_loop` m64 -Os and the 20-handler repro: the tail merge left a
    /// one-instruction tail (block 50) that falls into the dispatch and sits
    /// BEFORE it. The dispatch is copied into it, which makes it a computed
    /// goto, but the sweep has passed it: ten of the twenty dispatches stayed
    /// shared (11 indirect jumps, the pin's 20). `TailDuplicatePass` repeats
    /// the sweep until nothing changes (`while (tailDuplicateBlocks())`).
    #[test]
    fn test_a_tail_before_the_dispatch_that_becomes_a_computed_goto_is_copied_in_turn() {
        let ids: Vec<i64> = (1..=20).collect();
        let mut blocks = vec![block(0, vec![jump(99)], &[99]), block(50, vec![work(50)], &[99])];
        blocks.push(block(99, vec![work(100), indirect_jump()], &ids));
        for id in &ids {
            let to = if *id > 10 { 50 } else { 99 };
            blocks.push(block(*id, vec![work(*id as u32), jump(to)], &[to]));
        }
        let mut start = body(blocks);
        start.address_symbols = Arc::new(ids.iter().map(|id| (*id, format!("$BA{id}"))).collect());

        let done = dup(start, true);

        assert!(done.blocks.iter().all(|block| block.at != 50 && block.at != 99), "a shared tail is left");
        for handler in &ids {
            assert_eq!(names(at(&done, *handler)).last().map(String::as_str), Some("jmp"), "handler {handler}");
        }
    }

    /// Termination: each sweep copies a tail into a predecessor, which makes
    /// that predecessor the next candidate, one nesting level at a time when
    /// the levels sit before the dispatch in the order. A chain of six
    /// single-move tails needs seven sweeps, within the bound of one more
    /// than the blocks (the pin loops `while (tailDuplicateBlocks())` with
    /// none: every copy removes the tail or leaves it one predecessor
    /// fewer).
    #[test]
    fn test_a_nest_of_tails_before_the_dispatch_is_copied_through_to_the_handlers() {
        let ids: Vec<i64> = (1..=8).collect();
        let tails: Vec<i64> = (50..56).collect();
        let mut blocks = vec![block(0, vec![jump(99)], &[99])];
        // Laid out outermost first: each sweep reaches a tail before the copy
        // into it has made the tail a computed goto.
        for (place, tail) in tails.iter().enumerate().rev() {
            let onward = if place == 0 { 99 } else { tails[place - 1] };
            blocks.push(block(*tail, vec![work(*tail as u32), jump(onward)], &[onward]));
        }
        blocks.push(block(99, vec![work(100), indirect_jump()], &ids));
        for id in &ids {
            blocks.push(block(*id, vec![work(*id as u32), jump(*tails.last().unwrap())], &[*tails.last().unwrap()]));
        }
        let mut start = body(blocks);
        start.address_symbols = Arc::new(ids.iter().map(|id| (*id, format!("$BA{id}"))).collect());

        let done = dup(start, true);

        assert!(done.blocks.iter().all(|block| block.at == 0 || ids.contains(&block.at)), "a shared tail is left");
        for handler in &ids {
            assert_eq!(names(at(&done, *handler)).last().map(String::as_str), Some("jmp"), "handler {handler}");
        }
    }
}
