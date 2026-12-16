//! The target-neutral half of early `MachineLICM`: which loops have a
//! preheader, which values a loop reads from outside, which copies a loop
//! phi takes, and the walk that moves what the target's policy calls
//! hoistable to the end of the preheader. Split out of `machinelicm.rs`
//! (`HoistOutOfLoop` L827, `Hoist` L1615 of
//! [MachineLICM.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineLICM.cpp))
//! so the x86 LIR and the arm64 machine function run one pass.
//!
//! # How it works
//! The caller states its function as [`Block`]s of its own instruction type.
//! [`preheaders_to_make`] names the edges the caller splits first, so a loop
//! entered from one block has a preheader. [`hoist`] takes the loops inner
//! first. A loop with one block outside it
//! that enters the header, and that block leaving only for the header, has a
//! preheader. Each such loop is walked in layout order until nothing moves; the
//! [`Policy`] says for each instruction whether it moves, given [`Facts`] of
//! the loop. A moved instruction goes before the preheader's jump.
//!
//! # Example
//! ```text
//!   pre:  jmp loop                      pre:  v9 := adrp @g ; jmp loop
//!   loop: v9 := adrp @g            =>   loop: use v9
//!         use v9
//! ```
//!
//! # See also
//! `machinelicm` (the x86 policy), the arm64 policy in `llrm-arm64`.

use std::collections::BTreeSet;

use crate::analysis::loops::{self as loopy, Node};
use crate::support::hash::{HashMap, HashSet};

/// What the pass needs of an instruction.
pub trait Inst: Clone {
    /// The values it defines.
    fn defines(&self) -> &[u32];
    /// The values it reads.
    fn uses(&self) -> &[u32];
    /// A move of one register into another (`COPY`): its source is a value a
    /// phi may take (`HasLoopPHIUse`).
    fn is_copy(&self) -> bool;
    /// Any move, a load among them: the chains a phi's input is followed
    /// through.
    fn is_move(&self) -> bool;
    /// Not code: a marker the preheader's end skips.
    fn is_meta(&self) -> bool;
    /// An unconditional jump or a branch: where the preheader ends.
    fn is_jump(&self) -> bool;

    /// Computes what `other` computes, from the same values (`isIdenticalTo`
    /// with the result ignored): a hoisted copy of it is not made twice
    /// (`EliminateCSE`). x86 states none.
    fn identical(
        &self,
        _other: &Self,
    ) -> bool {
        false
    }

    /// A load that may read a different value later in the preheader than
    /// where the loop reads it (not invariant): `EliminateCSE` leaves it.
    fn is_plain_load(&self) -> bool {
        false
    }

    /// Every value `rename_use` may change.
    fn each_value(
        &self,
        mut each: impl FnMut(u32),
    ) {
        for &value in self.uses().iter().chain(self.defines()) {
            each(value);
        }
    }

    /// Reads `to` where it read `from`.
    fn rename_use(
        &mut self,
        _from: u32,
        _to: u32,
    ) {
    }
}

#[cfg(test)]
thread_local! {
    /// Blocks the policy read through `Facts::inside_blocks`.
    pub(crate) static READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
thread_local! {
    /// Instructions the rename sweep looked at.
    pub(crate) static SWEPT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// `one` reading `to` where it read `from`, for each pair of `renamed`.
fn rename_uses<I: Inst>(
    one: &mut I,
    renamed: &llrm_support::hash::HashMap<u32, u32>,
) {
    #[cfg(test)]
    SWEPT.with(|swept| swept.set(swept.get() + 1));
    if !one.uses().iter().any(|used| renamed.contains_key(used)) {
        return;
    }
    for used in one.uses().to_vec() {
        if let Some(&to) = renamed.get(&used) {
            one.rename_use(used, to);
        }
    }
}

/// A phi: the value it defines and the values it takes.
#[derive(Clone, Debug)]
pub struct Phi {
    pub result: u32,
    pub incoming: Vec<u32>,
}

/// A block of the caller's function. `at` is its identity (`succ` names it).
#[derive(Clone, Debug)]
pub struct Block<I> {
    pub at: i64,
    pub succ: Vec<i64>,
    pub phis: Vec<Phi>,
    pub insns: Vec<I>,
}

impl<I> Node for Block<I> {
    fn at(&self) -> i64 {
        self.at
    }

    fn succ(&self) -> &[i64] {
        &self.succ
    }
}

/// What the walk knows of the loop it is in.
pub struct Facts<'a, I> {
    /// The blocks of the loop, by `at`.
    pub inside: &'a BTreeSet<i64>,
    /// The function's blocks, to read their instructions.
    pub blocks: &'a [Block<I>],
    /// The positions in `blocks` of the loop's blocks, in order.
    pub members: &'a [usize],
    /// The values the loop reads from outside and its phis' results: the
    /// registers it holds across its trips (floating point values among them:
    /// the policy leaves out the ones it counts apart).
    pub named: &'a HashSet<u32>,
    /// `HasLoopPHIUse`: values a phi of the loop or of an exit block takes,
    /// directly or through copies in the loop.
    pub copied: &'a HashSet<u32>,
    /// How many instructions define each value in the whole function.
    pub defs: &'a HashMap<u32, usize>,
    /// The positions in `blocks` of the blocks that read each value, or did:
    /// a superset (the use list of the pin's `MachineRegisterInfo`).
    pub readers: &'a HashMap<u32, BTreeSet<usize>>,
    /// Whether the block runs on every trip of the loop
    /// (`IsGuaranteedToExecute`).
    pub every_trip: &'a dyn Fn(i64) -> bool,
}

impl<'a, I> Facts<'a, I> {
    /// The loop's blocks, in the function's order.
    pub fn inside_blocks(&self) -> impl Iterator<Item = &'a Block<I>> + use<'a, I> {
        let blocks = self.blocks;
        self.members
            .iter()
            .map(
                move |&number| {
                    #[cfg(test)]
                    READ.with(|read| read.set(read.get() + 1));
                    &blocks[number]
                },
            )
    }
}

/// The target's half.
pub trait Policy<I: Inst> {
    /// A loop is about to be walked: the policy reads what it needs of it
    /// (calls, stores, the stack of floating point values).
    fn begin(
        &mut self,
        facts: &Facts<'_, I>,
    );

    /// Whether `insns[index]` of the block `at` moves to the preheader,
    /// given that every value in `hoisted` already has. A policy also states
    /// when it moves an instruction whose operands are not all outside (it
    /// never does: the walk checks `IsLoopInvariantInst` first).
    fn movable(
        &mut self,
        facts: &Facts<'_, I>,
        at: i64,
        insns: &[I],
        index: usize,
    ) -> bool;

    /// `ExtractHoistableLoad`: `one` as the load it makes, defining a new
    /// value, and what is left of it reading that value. The pin tries it for
    /// an instruction that does not move; the load is used only if it moves.
    fn unfold(
        &mut self,
        _one: &I,
    ) -> Option<(I, I)> {
        None
    }

    /// Whether a moved instruction goes ahead of the preheader's own, not at
    /// its end: an x87 value defined first lies deepest on the stack.
    fn leads(
        &self,
        _one: &I,
    ) -> bool {
        false
    }

    /// `MRI->constrainRegAttrs` of `EliminateCSE`: whether the readers of the
    /// duplicate's `dups` may read the kept `kept` (same position) in their
    /// place, the kept values' classes held to what both allow once they do.
    fn may_stand_for(
        &mut self,
        _dups: &[u32],
        _kept: &[u32],
    ) -> bool {
        true
    }

    /// The successor count from which the walk stops below a switch
    /// (`Target::licm_large_switch` at the build's level); `None` walks every
    /// block.
    fn large_switch(&self) -> Option<usize> {
        Some(llrm_target::LICM_LARGE_SWITCH)
    }
}

/// `getOrCreatePreheader`
/// ([MachineLICM.cpp#L1709](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineLICM.cpp#L1709)),
/// which `HoistOutOfLoop` calls before it walks (L829): the edges
/// `(from, header)` to split before [`hoist`], one for each loop whose one
/// entering block (`getLoopPredecessor`) also leaves elsewhere. The caller
/// splits them with its own `SplitCriticalEdge`, where it can. A loop entered
/// from several blocks gets none, and is not hoisted.
///
/// Under the function's optsize (`size`) it names none
/// ([`crate::backend::edges::may_split_for_size`], DEVIATE EDGE-SPLIT-OS).
pub fn preheaders_to_make<I>(
    blocks: &[Block<I>],
    entry: i64,
    size: bool,
) -> Vec<(i64, i64)> {
    if !crate::backend::edges::may_split_for_size(size, None, Default::default()) {
        return Vec::new();
    }
    let found = loopy::loops(blocks, Some(entry));
    let place: HashMap<i64, usize> = blocks.iter().enumerate().map(|(number, block)| (block.at, number)).collect();
    let mut wanted = Vec::new();
    for lp in &found {
        let inside = lp.body.to_set();
        let mut entering = blocks.iter().filter(|block| !inside.contains(&block.at) && block.succ.contains(&lp.header));
        let (Some(pre), None) = (entering.next(), entering.next()) else { continue };
        if blocks[place[&pre.at]].succ.len() != 1 && !wanted.contains(&(pre.at, lp.header)) {
            wanted.push((pre.at, lp.header));
        }
    }
    wanted
}

/// Where each value is defined: the block of its one instruction, or every
/// block of a value that several define (a loop variable after phi
/// elimination: one copy before the loop, one in it). Keeping only the last of
/// them took a loop variable whose last copy lies outside the loop for a value
/// the loop does not change, and moved what reads it.
#[derive(Default)]
struct Homes {
    one: HashMap<u32, i64>,
    several: HashMap<u32, Vec<i64>>,
}

impl Homes {
    fn define(
        &mut self,
        value: u32,
        at: i64,
    ) {
        if let Some(homes) = self.several.get_mut(&value) {
            homes.push(at);
        } else if let Some(first) = self.one.insert(value, at) {
            self.one.remove(&value);
            self.several.insert(value, vec![first, at]);
        }
    }

    /// The instruction that defined `value` is now in the block `to`.
    fn moved(
        &mut self,
        value: u32,
        to: i64,
    ) {
        match self.several.get_mut(&value) {
            Some(homes) => homes.push(to),
            None => {
                self.one.insert(value, to);
            }
        }
    }

    /// Whether no instruction in `inside` defines `value`.
    fn outside(
        &self,
        value: u32,
        inside: &BTreeSet<i64>,
    ) -> bool {
        match self.several.get(&value) {
            Some(homes) => homes.iter().all(|home| !inside.contains(home)),
            None => self.one.get(&value).is_none_or(|home| !inside.contains(home)),
        }
    }
}

/// `blocks` with what `policy` moved placed at the end of each loop's
/// preheader; `None` when nothing moved. `entry` is the function's first
/// block.
pub fn hoist<I: Inst, P: Policy<I>>(
    blocks: &[Block<I>],
    entry: i64,
    policy: &mut P,
) -> Option<Vec<Block<I>>> {
    let found = loopy::loops(blocks, Some(entry));
    if found.is_empty() {
        return None;
    }
    let dominance = loopy::dominance(blocks, Some(entry));
    let mut blocks: Vec<Block<I>> = blocks.to_vec();
    let place: HashMap<i64, usize> = blocks.iter().enumerate().map(|(number, block)| (block.at, number)).collect();
    // Where each value is defined, and how many times.
    let mut defined = Homes::default();
    let mut defs: HashMap<u32, usize> = HashMap::default();
    for block in &blocks {
        for phi in &block.phis {
            defined.define(phi.result, block.at);
        }
        for one in &block.insns {
            for &value in one.defines() {
                defined.define(value, block.at);
                *defs.entry(value).or_default() += 1;
            }
        }
    }
    // The blocks that read each value, or did: a superset, since a moved
    // instruction leaves a block and a rename adds readers. The sweep after a
    // round of renames visits these blocks, not the function (the pin's
    // `replaceRegWith` follows the use list of each register).
    let mut readers: HashMap<u32, BTreeSet<usize>> = HashMap::default();
    for (number, block) in blocks.iter().enumerate() {
        for one in &block.insns {
            one.each_value(|used| {
                readers.entry(used).or_default().insert(number);
            });
        }
        for phi in &block.phis {
            for &used in &phi.incoming {
                readers.entry(used).or_default().insert(number);
            }
        }
    }
    // The blocks that branch to each block, in the function's order.
    let mut entries: HashMap<i64, Vec<i64>> = HashMap::default();
    for block in &blocks {
        for &to in &block.succ {
            let from = entries.entry(to).or_default();
            if from.last() != Some(&block.at) {
                from.push(block.at);
            }
        }
    }
    // How many loops each block is in: a header with 1 belongs to a loop no
    // other loop holds, the `CurLoop` of the pin's worklist.
    let mut nest: HashMap<i64, usize> = HashMap::default();
    for lp in &found {
        for at in &lp.body {
            *nest.entry(*at).or_default() += 1;
        }
    }
    // `HoistOutOfLoop` walks a top-level loop's dominator tree from its
    // header and stops below a block of `large_switch` or more successors
    // ("Don't hoist things out of a large switch statement"): the blocks such
    // a switch strictly dominates are not walked, nor the loops among them.
    let large = policy.large_switch();
    let switches: Vec<i64> = blocks
        .iter()
        .filter(|block| large.is_some_and(|large| block.succ.iter().collect::<HashSet<_>>().len() >= large))
        .map(|block| block.at)
        .collect();
    let tops: Vec<_> =
        found.iter().filter(|one| nest.get(&one.header) == Some(&1)).map(|one| one.body.to_set()).collect();
    let walked = |at: i64| {
        let Some(top) = tops.iter().find(|top| top.contains(&at)) else { return true };
        !switches.iter().any(|&switch| switch != at && top.contains(&switch) && dominance.dominates(switch, at))
    };
    let mut order: Vec<&loopy::Loop> = found.iter().collect();
    order.sort_by_key(|one| one.body.to_set().len());
    let mut changed = false;
    for lp in order {
        let inside = lp.body.to_set();
        let mut members: Vec<usize> = inside.iter().filter(|&&at| walked(at)).map(|at| place[at]).collect();
        members.sort_unstable();
        let outside_entries: Vec<i64> =
            entries.get(&lp.header).into_iter().flatten().copied().filter(|at| !inside.contains(at)).collect();
        let [pre] = outside_entries[..] else { continue };
        let pre_at = place[&pre];
        if blocks[pre_at].succ.len() != 1 {
            continue;
        }
        let top_level = nest.get(&lp.header) == Some(&1);
        let named = named_values(&blocks, &place, &inside, &defined);
        let copied = phi_values(&blocks, &place, &inside);
        let exiting: Vec<i64> =
            inside.iter().copied().filter(|at| blocks[place[at]].succ.iter().any(|to| !inside.contains(to))).collect();
        let every_trip = |at: i64| at == lp.header || exiting.iter().all(|&out| dominance.dominates(at, out));
        let mut hoisted_values: HashSet<u32> = HashSet::default();
        let mut moved: Vec<I> = Vec::new();
        // A hoist `EliminateCSE` folded into the preheader's copy moves
        // nothing, and still edits the loop.
        let mut folded = false;
        policy.begin(&Facts {
            inside: &inside,
            blocks: &blocks,
            members: &members,
            named: &named,
            copied: &copied,
            defs: &defs,
            readers: &readers,
            every_trip: &every_trip,
        });
        loop {
            let mut any = false;
            let mut renames: Vec<(u32, u32)> = Vec::new();
            for &number in &members {
                let at = blocks[number].at;
                let insns = blocks[number].insns.clone();
                let mut keep: Vec<I> = Vec::new();
                for (index, one) in insns.iter().enumerate() {
                    let invariant =
                        one.uses().iter().all(|used| hoisted_values.contains(used) || defined.outside(*used, &inside));
                    let facts = Facts {
                        inside: &inside,
                        blocks: &blocks,
                        members: &members,
                        named: &named,
                        copied: &copied,
                        defs: &defs,
                        readers: &readers,
                        every_trip: &every_trip,
                    };
                    if invariant && policy.movable(&facts, at, &insns, index) {
                        hoisted_values.extend(one.defines().iter().copied());
                        any = true;
                        // `EliminateCSE`: the same computation hoisted before
                        // stands for this one.
                        // `InitCSEMap(Preheader)`, on the first hoist out of a
                        // loop no other loop holds: what the preheader
                        // computes already stands for it too.
                        let same = |before: &&I| before.identical(one) && before.defines().len() == one.defines().len();
                        let there = if top_level {
                            blocks[pre_at].insns.iter().find(|before| !before.is_plain_load() && same(before))
                        } else {
                            None
                        };
                        let stands = there.or_else(|| moved.iter().find(same));
                        match stands.filter(|before| policy.may_stand_for(one.defines(), before.defines())) {
                            Some(before) => {
                                folded = true;
                                renames.extend(one.defines().iter().copied().zip(before.defines().iter().copied()));
                            }
                            None => moved.push(one.clone()),
                        }
                    } else if let Some((load, rest)) = policy.unfold(one).filter(|(load, _)| {
                        load.uses().iter().all(|used| hoisted_values.contains(used) || defined.outside(*used, &inside))
                            && policy.movable(&facts, at, std::slice::from_ref(load), 0)
                    }) {
                        hoisted_values.extend(load.defines().iter().copied());
                        any = true;
                        moved.push(load);
                        // The unfolded half reads the load's new value: a later
                        // rename of that value finds it (`readers` was built
                        // before the unfold).
                        rest.each_value(|used| {
                            readers.entry(used).or_default().insert(number);
                        });
                        keep.push(rest);
                    } else {
                        keep.push(one.clone());
                    }
                }
                blocks[number].insns = keep;
            }
            // One sweep for all the renames: a `from` is a duplicate's
            // definition and a `to` a kept one's, so no rename feeds another
            // (the pin's `replaceRegWith` follows the use list of each).
            if !renames.is_empty() {
                let renamed: llrm_support::hash::HashMap<u32, u32> = renames.into_iter().collect();
                let mut touched: BTreeSet<usize> = BTreeSet::new();
                for (from, to) in &renamed {
                    if let Some(read) = readers.get(from).cloned() {
                        touched.extend(read.iter().copied());
                        readers.entry(*to).or_default().extend(read);
                    }
                }
                for number in touched {
                    let block = &mut blocks[number];
                    for one in block.insns.iter_mut() {
                        rename_uses(one, &renamed);
                    }
                    for phi in block.phis.iter_mut() {
                        for value in phi.incoming.iter_mut() {
                            if let Some(&to) = renamed.get(value) {
                                *value = to;
                            }
                        }
                    }
                }
                for one in moved.iter_mut() {
                    rename_uses(one, &renamed);
                }
            }
            if !any {
                break;
            }
        }
        if moved.is_empty() {
            changed |= folded;
            continue;
        }
        changed = true;
        for one in &moved {
            for &value in one.defines() {
                defined.moved(value, pre);
            }
        }
        for one in &moved {
            one.each_value(|used| {
                readers.entry(used).or_default().insert(pre_at);
            });
        }
        let insns = &mut blocks[pre_at].insns;
        let (leading, moved): (Vec<I>, Vec<I>) = moved.into_iter().partition(|one| policy.leads(one));
        let start = insns.iter().position(|one| !one.is_meta()).unwrap_or(insns.len());
        for (offset, one) in leading.into_iter().enumerate() {
            insns.insert(start + offset, one);
        }
        let end = insns.iter().rposition(|one| !one.is_meta()).filter(|&last| insns[last].is_jump());
        let at = end.unwrap_or(insns.len());
        for (offset, one) in moved.into_iter().enumerate() {
            insns.insert(at + offset, one);
        }
    }
    changed.then_some(blocks)
}

/// The values the loop reads from outside it, and its phis' results.
fn named_values<I: Inst>(
    blocks: &[Block<I>],
    place: &HashMap<i64, usize>,
    inside: &BTreeSet<i64>,
    defined: &Homes,
) -> HashSet<u32> {
    inside
        .iter()
        .flat_map(|at| {
            let block = &blocks[place[at]];
            block
                .insns
                .iter()
                .flat_map(|one| one.uses().iter().copied())
                .filter(|value| defined.outside(*value, inside))
                .chain(block.phis.iter().map(|phi| phi.result))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// `HasLoopPHIUse`: the values a phi of the loop (or of an exit block) takes,
/// and what feeds a copy of those. A copy that no phi takes is not one: the
/// pin looks past copies only for a phi (MachineLICM.cpp#L1166).
fn phi_values<I: Inst>(
    blocks: &[Block<I>],
    place: &HashMap<i64, usize>,
    inside: &BTreeSet<i64>,
) -> HashSet<u32> {
    let mut taken: HashSet<u32> = HashSet::default();
    let exits = inside
        .iter()
        .flat_map(|at| blocks[place[at]].succ.iter().copied())
        .filter(|to| !inside.contains(to) && place.contains_key(to));
    for at in inside.iter().copied().chain(exits) {
        for phi in &blocks[place[&at]].phis {
            taken.extend(phi.incoming.iter().copied());
        }
    }
    let copies: Vec<(u32, Vec<u32>)> = inside
        .iter()
        .flat_map(|at| blocks[place[at]].insns.iter())
        .filter(|one| one.is_move())
        .filter_map(|one| Some((*one.defines().first()?, one.uses().to_vec())))
        .collect();
    while copies.iter().any(|(result, uses)| taken.contains(result) && uses.iter().any(|value| taken.insert(*value))) {}
    taken
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(edges: &[(i64, &[i64])]) -> Vec<Block<()>> {
        edges.iter().map(|&(at, succ)| Block { at, succ: succ.to_vec(), phis: Vec::new(), insns: Vec::new() }).collect()
    }

    /// recpow's `power`: `pre` branches to the loop or the call, so the loop
    /// had no preheader and its constants were made before `pre`, in a
    /// callee-saved register, which made the frame before the loop (the pin
    /// splits `pre -> loop` and makes it after).
    #[test]
    fn a_loop_entered_from_a_block_that_also_leaves_elsewhere_gets_a_preheader() {
        // entry -> pre | ret; pre -> loop | call; loop -> loop | call.
        let blocks = cfg(&[(0, &[1, 4]), (1, &[2, 3]), (2, &[2, 3]), (3, &[4]), (4, &[])]);
        assert_eq!(preheaders_to_make(&blocks, 0, false), vec![(1, 2)]);
    }

    /// DEVIATE EDGE-SPLIT-OS: at -Os the split's block and jump grew
    /// x86_32 jpeg_single by 55 B; no preheader is made under optsize.
    #[test]
    fn under_optsize_no_edge_is_split_for_a_preheader() {
        let blocks = cfg(&[(0, &[1, 4]), (1, &[2, 3]), (2, &[2, 3]), (3, &[4]), (4, &[])]);
        assert_eq!(preheaders_to_make(&blocks, 0, true), vec![]);
    }

    /// No split where the pin makes none: a preheader that leaves only for the
    /// header, and a loop entered from two blocks (`getLoopPredecessor` is
    /// null).
    #[test]
    fn no_preheader_is_made_where_there_is_one_or_two_blocks_enter() {
        let has_one = cfg(&[(0, &[1]), (1, &[1, 2]), (2, &[])]);
        assert_eq!(preheaders_to_make(&has_one, 0, false), vec![]);
        let two_enter = cfg(&[(0, &[1, 2]), (1, &[2]), (2, &[2, 3]), (3, &[])]);
        assert_eq!(preheaders_to_make(&two_enter, 0, false), vec![]);
    }

    #[derive(Clone, Debug, PartialEq)]
    struct Op {
        name: &'static str,
        defs: Vec<u32>,
        uses: Vec<u32>,
    }

    impl Inst for Op {
        fn defines(&self) -> &[u32] {
            &self.defs
        }

        fn uses(&self) -> &[u32] {
            &self.uses
        }

        fn is_copy(&self) -> bool {
            false
        }

        fn is_move(&self) -> bool {
            false
        }

        fn is_meta(&self) -> bool {
            false
        }

        fn is_jump(&self) -> bool {
            false
        }
    }

    fn op(
        name: &'static str,
        defs: &[u32],
        uses: &[u32],
    ) -> Op {
        Op { name, defs: defs.to_vec(), uses: uses.to_vec() }
    }

    /// Moves every `add`.
    struct Adds;

    impl Policy<Op> for Adds {
        fn begin(
            &mut self,
            _facts: &Facts<'_, Op>,
        ) {
        }

        fn movable(
            &mut self,
            _facts: &Facts<'_, Op>,
            _at: i64,
            insns: &[Op],
            index: usize,
        ) -> bool {
            insns[index].name == "add"
        }
    }

    /// After phi elimination a loop variable is defined twice: a copy before
    /// the loop and one in it. With the copy before the loop in a block laid
    /// out after the loop, only that last definition was kept, outside the
    /// loop, so `add i, 1` looked invariant and was moved: a loop that counts
    /// returned its first value (the program returned 0).
    #[test]
    fn a_loop_variable_copied_in_from_a_block_laid_out_after_the_loop_is_not_invariant() {
        let block = |at, succ: &[i64], insns| Block { at, succ: succ.to_vec(), phis: Vec::new(), insns };
        // 0 -> 2 (the copy in, laid out after the loop) -> 1 (the loop) -> 1 |
        // 3.
        let blocks = vec![
            block(0, &[2], vec![]),
            block(1, &[1, 3], vec![op("add", &[8], &[7]), op("copy", &[7], &[8])]),
            block(2, &[1], vec![op("copy", &[7], &[])]),
            block(3, &[], vec![]),
        ];
        assert!(hoist(&blocks, 0, &mut Adds).is_none(), "the add reads the loop variable and stays");
    }
}
