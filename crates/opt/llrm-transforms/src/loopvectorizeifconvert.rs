//! If-conversion of an innermost loop of several blocks into one block.
//!
//! Translation: LLVM `d1106deb71cc` `VPPredicator`
//! ([VPlanPredicator.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Vectorize/VPlanPredicator.cpp):
//! `createEdgeMask` L121, `createBlockInMask` L163, `convertPhisToBlends`
//! L354) and the legality that admits it (`canVectorizeWithIfConvert`
//! L1449, `blockCanBePredicated` L1398 of `LoopVectorizationLegality.cpp`).
//! DEVIATE LV-D2 x86-m64 2027-03-31 (exit: the VPlan CFG, VP1): the pin keeps
//! the blocks in its VPlan and masks them; here the loop is made one block in
//! the IR first (the planner takes only a single block), and put back where the
//! plan comes to nothing.
//!
//! A block that does not dominate the latch runs on some trips only. It may be
//! flattened when each of its instructions can run on the other trips too
//! ([`is_safe_to_speculate`]: no memory, no trap). Each block runs before the
//! blocks it reaches; a phi outside the header becomes a `select` by the mask
//! of the edge its second value comes in on (`VPBlendRecipe`: the first value
//! is the default). DEVIATE LV-D2a x86-m64 2027-03-31 (exit: masked loads and
//! stores): a block with a load, a store or a call is not flattened. DEVIATE
//! LV-D2b x86-m64 2027-03-31 (exit: block frequencies in the plan): the scalar
//! loop's price of a flattened block is not divided by its frequency ratio
//! (`getPredBlockCostDivisor`, 2 for a branch nothing predicts), so the scalar
//! loop is priced higher than the pin's (jpeg_single's clamp: 54 against 49.5)
//! and a borderline loop may be widened that the pin leaves.
//!
//! # Runs
//! Inside `loopvectorize`, before legality, on a loop that has such a block.
//!
//! # Example
//! ```text
//! head: ..; br %c, then, join          head: ..; %t = fptosi ..
//! then: %t = fptosi ..; br join   =>         %v = select %c, %t, 0
//! join: %v = phi [%t, then], [0, head]       br exit_or_head
//! ```

use llrm_analysis::scev::Cx;
use llrm_mir::context::Context;
use llrm_mir::dense::IdMap;
use llrm_mir::edit::Position;
use llrm_mir::loopinfo::Loop;
use llrm_mir::module::{BlockId, Function, InstId, Operand};
use llrm_mir::opcode::{BinaryOp, Flags, Opcode};

use crate::loopvectorizelegality::{is_safe_to_speculate, widened_intrinsic};

/// A loop's blocks as the planner sees them: the header, the one latch and
/// the blocks between, each before the blocks it reaches (the back edge left
/// out).
struct Body {
    header: BlockId,
    latch: BlockId,
    order: Vec<BlockId>,
}

#[cfg(test)]
thread_local! { static LISTED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

/// The blocks of `the_loop` in reverse post-order from the header, or `None`
/// where the loop is not a DAG of blocks that ends at one latch.
fn body_of(
    function: &Function,
    the_loop: Loop,
) -> Option<Body> {
    let header = the_loop.get_header();
    let latch = the_loop.get_loop_latch(function)?;
    let successors = |block: BlockId| {
        #[cfg(test)]
        LISTED.set(LISTED.get() + 1);
        function.successors(block).into_iter()
    };
    let mut post: Vec<BlockId> = Vec::new();
    let mut state: IdMap<BlockId, bool> = IdMap::new();
    // (block, successors left to visit); `false` = on the stack, `true` = done.
    let mut stack = vec![(header, successors(header))];
    state.insert(header, false);
    while let Some((block, left)) = stack.last_mut() {
        match left.next() {
            Some(next) => {
                if next == header || !the_loop.contains(next) {
                    continue;
                }
                match state.get(&next) {
                    // A cycle that is not the back edge.
                    Some(false) => return None,
                    Some(true) => {}
                    None => {
                        state.insert(next, false);
                        stack.push((next, successors(next)));
                    }
                }
            }
            None => {
                state.insert(*block, true);
                post.push(*block);
                stack.pop();
            }
        }
    }
    post.reverse();
    (post.len() == the_loop.get_num_blocks() && post.last() == Some(&latch)).then_some(Body {
        header,
        latch,
        order: post,
    })
}

/// The blocks that dominate `block` (itself included), over the body's DAG.
fn dominators(
    function: &Function,
    body: &Body,
) -> IdMap<BlockId, Vec<BlockId>> {
    let mut sets: IdMap<BlockId, Vec<BlockId>> = IdMap::new();
    for &block in &body.order {
        let mut common: Option<Vec<BlockId>> = None;
        if block != body.header {
            for pred in function.predecessors(block) {
                let Some(theirs) = sets.get(&pred) else { continue };
                common = Some(match common {
                    None => theirs.clone(),
                    Some(have) => have.into_iter().filter(|one| theirs.contains(one)).collect(),
                });
            }
        }
        let mut mine = common.unwrap_or_default();
        mine.push(block);
        sets.insert(block, mine);
    }
    sets
}

/// The blocks that post-dominate `block` (itself included): every path from it
/// to the latch passes through them.
fn post_dominators(
    function: &Function,
    body: &Body,
) -> IdMap<BlockId, Vec<BlockId>> {
    let mut sets: IdMap<BlockId, Vec<BlockId>> = IdMap::new();
    for &block in body.order.iter().rev() {
        let mut common: Option<Vec<BlockId>> = None;
        if block != body.latch {
            for next in function.successors(block) {
                let Some(theirs) = sets.get(&next) else { continue };
                common = Some(match common {
                    None => theirs.clone(),
                    Some(have) => have.into_iter().filter(|one| theirs.contains(one)).collect(),
                });
            }
        }
        let mut mine = common.unwrap_or_default();
        mine.push(block);
        sets.insert(block, mine);
    }
    sets
}

/// `canVectorizeWithIfConvert` (L1449) for a loop of several blocks where some
/// block does not dominate the latch: each such block can be predicated
/// (`blockCanBePredicated`, L1398), branches end every block, and the loop
/// leaves only from its latch.
pub(crate) fn is_convertible(
    cx: &Cx,
    the_loop: Loop,
) -> bool {
    let function = cx.function;
    let Some(body) = body_of(function, the_loop) else { return false };
    if the_loop.get_num_blocks() == 1 || the_loop.get_exiting_block(function) != Some(body.latch) {
        return false;
    }
    let mut predicated = false;
    for &block in &body.order {
        if !function.terminator(block).is_some_and(|term| function.instruction(term).opcode == Opcode::Br) {
            return false;
        }
        if cx.tree.dominates(block, body.latch) {
            continue;
        }
        predicated = true;
        for inst in function.iter_block(block) {
            match function.instruction(inst).opcode {
                Opcode::Phi | Opcode::Br => {}
                // A pure intrinsic the loop widens (`fmuladd`, the min and
                // max).
                Opcode::Call(_) if widened_intrinsic(cx, inst).is_some() => {}
                _ if is_safe_to_speculate(cx, inst) => {}
                _ => return false,
            }
        }
    }
    // A join: two ways in, which `convert` blends.
    predicated
        && body.order.iter().all(|&block| {
            function
                .iter_block(block)
                .all(
                    |inst| {
                        let data = function.instruction(inst);
                        data.opcode != Opcode::Phi || block == body.header || data.operands.len() == 4
                    },
                )
        })
}

/// What an edge's mask is, built lazily before `anchor`.
struct Masks<'a> {
    context: &'a mut Context,
    function: &'a mut Function,
    body: &'a Body,
    anchor: InstId,
    dominators: IdMap<BlockId, Vec<BlockId>>,
    post_dominators: IdMap<BlockId, Vec<BlockId>>,
    /// `None` = all ones.
    block: IdMap<BlockId, Option<Operand>>,
    edge: std::collections::BTreeMap<(u32, u32), Option<Operand>>,
    /// The instructions made for masks, for the ones no blend came to use.
    made: Vec<InstId>,
}

impl Masks<'_> {
    fn emit(
        &mut self,
        opcode: Opcode,
        operands: Vec<Operand>,
        name: &str,
    ) -> Operand {
        let ty = self.context.types.int(1);
        let inst = self.function.create_instruction(opcode, ty, operands, Flags::default(), Some(name));
        self.function.insert(inst, Position::Before(self.anchor)).expect("a block to place in");
        self.made.push(inst);
        Operand::Value(self.function.instruction(inst).result.expect("a result"))
    }

    /// Whether `mask` is a value the loop already had (a branch's condition),
    /// not one made for it.
    fn is_plain(
        &self,
        mask: Option<Operand>,
    ) -> bool {
        match mask {
            None => true,
            Some(Operand::Value(value)) => {
                !self.made.iter().any(|&inst| self.function.instruction(inst).result == Some(value))
            }
            Some(_) => true,
        }
    }

    /// `createEdgeMask` (L121).
    fn edge_mask(
        &mut self,
        src: BlockId,
        dst: BlockId,
    ) -> Option<Operand> {
        if let Some(&cached) = self.edge.get(&(src.0, dst.0)) {
            return cached;
        }
        let src_mask = self.block_mask(src);
        let term = self.function.terminator(src).expect("a terminated block");
        let operands = self.function.instruction(term).operands.clone();
        let mask = match operands[..] {
            // A jump, or a branch to one block twice.
            [Operand::Block(_)] => src_mask,
            [_, Operand::Block(yes), Operand::Block(no)] if yes == no => src_mask,
            [condition, Operand::Block(yes), _] => {
                let edge = if yes == dst {
                    condition
                } else {
                    let one = Operand::Constant(self.context.int(self.context.types.int(1), 1));
                    self.emit(Opcode::Binary(BinaryOp::Xor), vec![condition, one], "not.cond")
                };
                Some(match src_mask {
                    None => edge,
                    // `createLogicalAnd`: `select src, edge, false` takes no
                    // poison from an edge the block does not run.
                    Some(src_mask) => {
                        let zero = Operand::Constant(self.context.int(self.context.types.int(1), 0));
                        self.emit(Opcode::Select, vec![src_mask, edge, zero], "edge.mask")
                    }
                })
            }
            _ => unreachable!("a block ends in a branch"),
        };
        self.edge.insert((src.0, dst.0), mask);
        mask
    }

    /// `createBlockInMask` (L163): the mask of the immediate dominator where
    /// the block post-dominates it, else the `or` of the edges in.
    fn block_mask(
        &mut self,
        block: BlockId,
    ) -> Option<Operand> {
        if let Some(&cached) = self.block.get(&block) {
            return cached;
        }
        let mask = if block == self.body.header {
            None
        } else {
            let doms = self.dominators.get(&block).expect("a body block").clone();
            // The immediate dominator is the strict dominator with the most
            // dominators of its own.
            let idom = doms
                .iter()
                .copied()
                .filter(|&one| one != block)
                .max_by_key(|one| self.dominators.get(one).map_or(0, Vec::len))
                .expect("a block below the header");
            if self.post_dominators.get(&idom).is_some_and(|set| set.contains(&block)) {
                self.block_mask(idom)
            } else {
                let mut mask: Option<Operand> = None;
                let mut first = true;
                for pred in self.function.predecessors(block) {
                    let Some(edge) = self.edge_mask(pred, block) else {
                        mask = None;
                        break;
                    };
                    mask = Some(match (first, mask) {
                        (true, _) | (false, None) => edge,
                        (false, Some(have)) => self.emit(Opcode::Binary(BinaryOp::Or), vec![have, edge], "block.mask"),
                    });
                    first = false;
                }
                mask
            }
        };
        self.block.insert(block, mask);
        mask
    }
}

/// Flattens the loop of `the_loop` into its header (`VPPredicator::run`, L405):
/// the blocks' instructions run in order, a phi outside the header is the
/// `select` of its two values, and the latch's branch ends the one block.
/// [`is_convertible`] said it may.
pub(crate) fn convert(
    context: &mut Context,
    function: &mut Function,
    the_loop: Loop,
) -> bool {
    let Some(body) = body_of(function, the_loop) else { return false };
    let anchor = function.terminator(body.header).expect("a terminated header");
    let dominators = dominators(function, &body);
    let post_dominators = post_dominators(function, &body);
    let order = body.order.clone();
    let (header, latch) = (body.header, body.latch);
    let mut masks = Masks {
        context,
        function,
        body: &body,
        anchor,
        dominators,
        post_dominators,
        block: IdMap::new(),
        edge: std::collections::BTreeMap::new(),
        made: Vec::new(),
    };
    let index = |block: BlockId| order.iter().position(|&one| one == block).expect("a body block");
    for &block in order.iter().skip(1) {
        // `convertPhisToBlends` (L354): the value of the way in that comes
        // first is the default; the other is chosen by the mask of its edge.
        let phis: Vec<InstId> = masks
            .function
            .iter_block(block)
            .filter(|&inst| masks.function.instruction(inst).opcode == Opcode::Phi)
            .collect();
        for phi in phis {
            let data = masks.function.instruction(phi);
            let (result, ty) = (data.result.expect("a phi's value"), data.ty);
            let arms: Vec<(Operand, BlockId)> = data
                .operands
                .chunks(2)
                .map(|pair| match pair[1] {
                    Operand::Block(from) => (pair[0], from),
                    _ => unreachable!("a phi names its blocks"),
                })
                .collect();
            let [mut first, mut second] = [arms[0], arms[1]];
            if index(second.1) < index(first.1) {
                std::mem::swap(&mut first, &mut second);
            }
            // The pin's blend is `select mask, second, first`; the mask is the
            // one that needs no instruction of its own where only one is.
            let masks_of = [masks.edge_mask(first.1, block), masks.edge_mask(second.1, block)];
            if masks.is_plain(masks_of[0]) && !masks.is_plain(masks_of[1]) {
                std::mem::swap(&mut first, &mut second);
            }
            let blended = if first.0 == second.0 {
                first.0
            } else {
                match masks.edge_mask(second.1, block) {
                    None => second.0,
                    Some(mask) => {
                        let select = masks
                            .function
                            .create_instruction(
                                Opcode::Select,
                                ty,
                                vec![mask, second.0, first.0],
                                Flags::default(),
                                Some("predphi"),
                            );
                        masks.function.insert(select, Position::Before(anchor)).expect("a block to place in");
                        Operand::Value(masks.function.instruction(select).result.expect("a select"))
                    }
                }
            };
            masks.function.replace_all_uses_with(result, blended);
            masks.function.erase(phi).expect("a replaced phi");
        }
        // The block's code goes to the header's end with its debug records
        // (`move_run`); the anchor, which the masks of the blocks after it
        // are made before, goes to the end again.
        let term = masks.function.terminator(block).expect("a terminated block");
        let run: Vec<InstId> = masks.function.iter_block(block).filter(|&inst| inst != term).collect();
        masks.function.move_run(&run, header).expect("the header");
        masks.function.move_to(anchor, Position::End(header)).expect("the header");
    }
    // Masks no blend came to read go (`made` in reverse: users first).
    for inst in masks.made.clone().into_iter().rev() {
        let unused =
            masks.function.instruction(inst).result.is_some_and(|value| masks.function.users(value).is_empty());
        if unused {
            masks.function.erase(inst).expect("an unused mask");
        }
    }
    let function = masks.function;
    // The header's own jump, and the jumps of the blocks between, name the
    // blocks that go; the latch's branch (moved) ends the header.
    function.erase(anchor).expect("the header's old terminator");
    let latch_branch = function.terminator(latch).expect("a terminated latch");
    function.move_to(latch_branch, Position::End(header)).expect("the header");
    let gone: Vec<BlockId> = order.iter().copied().filter(|&block| block != header).collect();
    for &block in &gone {
        if let Some(term) = function.terminator(block) {
            function.erase(term).expect("a jump");
        }
    }
    function.replace_block_uses_with(latch, header);
    function.erase_blocks(&gone).expect("blocks nothing names");
    true
}

#[cfg(test)]
mod tests {
    use llrm_mir::domtree::DomTree;
    use llrm_mir::loopinfo::LoopInfo;

    use super::{LISTED, body_of};

    /// A block's successors were listed again for each of them: 5 of the
    /// vectorizer's 7 M instructions on a switch of 256 cases, 21 of 25 M on
    /// one of 512.
    #[test]
    fn a_blocks_successors_are_listed_once() {
        let cases: String = (0..40).map(|at| format!("i32 {at}, label %c{at} ")).collect();
        let arms: String = (0..40).map(|at| format!("c{at}:\n  br label %latch\n")).collect();
        let text = format!(
            "define void @f(i32 %x, i1 %go) {{\nentry:\n  br label %head\nhead:\n  \
             switch i32 %x, label %latch [{cases}]\n{arms}latch:\n  br i1 %go, label %head, label %out\n\
             out:\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let (_, _, function) = module.functions().next().expect("a function");
        let loops = LoopInfo::analyze(function, || DomTree::of(function));
        let the_loop = loops.top_level_loops().next().expect("a loop");
        LISTED.set(0);
        let body = body_of(function, the_loop).expect("a DAG of blocks");
        assert_eq!(body.order.len(), 42);
        assert_eq!(LISTED.get(), 42);
    }
}
