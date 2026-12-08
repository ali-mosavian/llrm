//! Block layout after register assignment: the blocks that only branch are
//! threaded through, unreachable blocks dropped, the blocks placed so a branch
//! falls through where it can, and the branches that then jump to the next
//! block removed (LLVM's `BranchFolder` and `MachineBlockPlacement`,
//! simplified: no frequencies, so a chain follows the first successor that is
//! not placed).

use llrm_spike_mf::cfg::Cfg;
use llrm_spike_mf::placement::{Graph, Layout, Odds};
use llrm_support::hash::{HashMap, HashSet};

use crate::frame::Lowered;
use crate::jumptable::Table;
use crate::mc::inst::{Inst, Target};
use crate::tailmerge::{self, Function, Stage};

pub(crate) fn label_of(inst: &Inst) -> Option<&str> {
    match inst {
        Inst::Branch { link: false, target: Target::Label(label) }
        | Inst::BranchCond { target: Target::Label(label), .. }
        | Inst::CompareBranch { target: Target::Label(label), .. }
        | Inst::TestBranch { target: Target::Label(label), .. } => Some(label),
        _ => None,
    }
}

fn retarget(
    inst: &mut Inst,
    forward: &HashMap<String, String>,
) {
    let target = match inst {
        Inst::Branch { link: false, target }
        | Inst::BranchCond { target, .. }
        | Inst::CompareBranch { target, .. }
        | Inst::TestBranch { target, .. } => target,
        _ => return,
    };
    if let Target::Label(label) = target
        && let Some(found) = forward.get(label.as_str())
    {
        *label = found.clone();
    }
}

/// [`retarget`], the edge keeping its odds at its new end; two ways to one
/// block add.
fn retarget_carrying(
    from: &str,
    inst: &mut Inst,
    forward: &HashMap<String, String>,
    likelihood: &mut Likelihood,
) {
    if let Some(old) = label_of(inst)
        && let Some(new) = forward.get(old)
        && let Some(&odds) = likelihood.get(&(from.to_owned(), old.to_owned()))
    {
        let carried = likelihood.entry((from.to_owned(), new.clone())).or_insert(0);
        *carried = carried.saturating_add(odds).min(1 << 31);
    }
    retarget(inst, forward);
}

/// The odds of each branch's edge by the labels it joins, stated before a merge
/// renames its ends. A block made to split an edge has no number, so its edge
/// takes the odds of the edge it splits.
fn stated_odds(
    blocks: &[Lowered],
    odds: &Odds,
) -> Likelihood {
    let by_label: HashMap<&str, &Lowered> = blocks.iter().map(|block| (block.label.as_str(), block)).collect();
    let mut out = Likelihood::default();
    for block in blocks {
        let Some(from) = label_number(&block.label) else { continue };
        for to in block.insts.iter().filter_map(label_of) {
            let through =
                by_label.get(to).and_then(|made| made.insts.iter().rev().find_map(label_of)).and_then(label_number);
            if let Some(number) = label_number(to).or(through)
                && let Some((probability, _)) = odds.get(&(from, number))
            {
                out.insert((block.label.clone(), to.to_owned()), probability.get_numerator());
            }
        }
    }
    out
}

/// Where a block that holds one unconditional branch leads, following chains.
/// A `Mark` is a place for debug info, not an instruction.
fn forwards(blocks: &[Lowered]) -> HashMap<String, String> {
    let direct: HashMap<&str, &str> = blocks
        .iter()
        .filter_map(|block| {
            let mut insts = block.insts.iter().filter(|inst| !matches!(inst, Inst::Mark(_)));
            match (insts.next(), insts.next()) {
                (Some(Inst::Branch { link: false, target: Target::Label(label) }), None) => {
                    Some((block.label.as_str(), label.as_str()))
                }
                _ => None,
            }
        })
        .collect();
    let mut out = HashMap::default();
    for (&from, &to) in &direct {
        // A chain, with a bound against a loop of empty blocks.
        let mut end = to;
        for _ in 0..direct.len() {
            match direct.get(end) {
                Some(next) if *next != from => end = next,
                _ => break,
            }
        }
        out.insert(from.to_owned(), end.to_owned());
    }
    out
}

/// The conditional branch `branch` that jumps over the jump to `go` into the
/// block `next`, as the inverse branch to `go` (`reverseBranchCondition`).
fn inverse_over(
    branch: &Inst,
    go: &str,
    next: Option<&str>,
) -> Option<Inst> {
    let to = Target::Label(go.to_owned());
    let over = |target: &Target| {
        matches!(
            (target, next),
            (Target::Label(label), Some(next)) if label == next
        )
    };
    match branch {
        Inst::BranchCond { cond, target } if over(target) => {
            Some(Inst::BranchCond { cond: cond.inverted(), target: to })
        }
        Inst::CompareBranch { nonzero, width, rt, target } if over(target) => {
            Some(Inst::CompareBranch { nonzero: !nonzero, width: *width, rt: *rt, target: to })
        }
        Inst::TestBranch { nonzero, rt, bit, target } if over(target) => {
            Some(Inst::TestBranch { nonzero: !nonzero, rt: *rt, bit: *bit, target: to })
        }
        _ => None,
    }
}

/// The branch probabilities by `(from, to)` label number
/// (`MachineBranchProbabilityInfo`): the IR's, then what the selector kept
/// for the edges its merged conditions made.
pub fn edge_odds(
    module: &llrm_mir::module::Module,
    function: &llrm_mir::module::Function,
    layout: &llrm_mir::datalayout::DataLayout,
    machine: &crate::mfunc::MFunc,
) -> Odds {
    use llrm_mir::blockfrequency::BranchProbability;
    let bpi = llrm_analysis::bpi::BranchProbabilityInfo::of(
        llrm_analysis::bpi::Module {
            context: &module.context,
            declarations: &module.globals,
            metadata: &module.metadata,
            layout,
        },
        function,
    );
    // A block's place is found by its id: the selector's, kept beside each
    // block through the passes that insert blocks, or the IR's layout order
    // among the blocks that are not an edge block.
    let position: HashMap<u32, u32> = if machine.block_ids.is_empty() {
        let edges: HashSet<&str> = machine.split_edges.iter().map(|(_, _, edge)| edge.as_str()).collect();
        let places = (0..machine.blocks.len()).filter(|&at| !edges.contains(machine.blocks[at].label.as_str()));
        function.layout().iter().map(|block| block.0).zip(places.map(|at| at as u32)).collect()
    } else {
        machine
            .blocks
            .iter()
            .enumerate()
            .filter_map(|(at, block)| machine.block_ids.get(&block.label).map(|&id| (id, at as u32)))
            .collect()
    };
    // The blocks early if-conversion joined: the tail's edges are the head's
    // (the later join first, so a head that was a tail resolves), and the
    // edge between the two is gone.
    let mut gone: HashSet<(u32, u32)> = HashSet::default();
    let mut position = position;
    if machine.block_ids.len() > 0 {
        for (head, tail) in machine.joined.iter().rev() {
            let (Some(&h), Some(&t)) = (machine.block_ids.get(head), machine.block_ids.get(tail)) else { continue };
            gone.insert((h, t));
            if let Some(&at) = position.get(&h) {
                position.insert(t, at);
            }
        }
    }
    let mut odds = Odds::default();
    for &block in function.layout() {
        let Some(&from) = position.get(&block.0) else { continue };
        for (index, to) in llrm_mir::loopinfo::children(function, block).enumerate() {
            if gone.contains(&(block.0, to.0)) {
                continue;
            }
            let Some(&to) = position.get(&to.0) else { continue };
            let probability = bpi.get_edge_probability(function, block, index);
            let entry = odds.entry((from, to)).or_insert((BranchProbability::get_zero(), index));
            entry.0 = entry.0 + probability;
        }
    }
    let mut rank: HashMap<u32, usize> = HashMap::default();
    let mut kept: HashSet<(u32, u32)> = HashSet::default();
    for &(from, to, numerator) in &machine.edge_probs {
        if gone.contains(&(from, to)) {
            continue;
        }
        let (Some(&from), Some(&to)) = (position.get(&from), position.get(&to)) else { continue };
        let index = rank.entry(from).or_insert(0);
        let probability = BranchProbability::new(numerator, 1 << 31);
        // The first time an edge is named it replaces the IR's; a second
        // naming (both arms to one block) adds.
        if kept.insert((from, to)) {
            odds.insert((from, to), (probability, *index));
        } else if let Some(entry) = odds.get_mut(&(from, to)) {
            entry.0 = entry.0 + probability;
        }
        *index += 1;
    }
    // A head early if-conversion left with a jump to the tail has that edge
    // only.
    let place_label = |label: &str| machine.blocks.iter().position(|block| block.label == label).map(|at| at as u32);
    for (head, tail) in &machine.branched {
        let (Some(from), Some(to)) = (place_label(head), place_label(tail)) else { continue };
        odds.retain(|&(f, _), _| f != from);
        odds.insert((from, to), (BranchProbability::get_one(), 0));
    }
    // The odds of a split edge are the new block's: the
    // source's edge to it has the probability of the edge it replaced, and its
    // own edge is certain (`ReplaceUsesOfBlockWith`,
    // MachineBasicBlock.cpp#L1263; `NMBB->addSuccessor`, #L1276).
    let place = |label: &str| machine.blocks.iter().position(|block| block.label == label).map(|at| at as u32);
    for (from, to, edge) in &machine.split_edges {
        let (Some(from), Some(to), Some(edge)) = (place(from), place(to), place(edge)) else { continue };
        if let Some(replaced) = odds.remove(&(from, to)) {
            odds.insert((from, edge), replaced);
        }
        odds.insert((edge, to), (BranchProbability::get_one(), 0));
    }
    odds
}

/// The number a block's label ends in (`.Lf.3`): where the selector put the
/// block, which `fold` calls its id. A block a pass made (`.e1`, `.t1`) has
/// none.
pub(crate) fn label_number(label: &str) -> Option<u32> {
    label.rsplit('.').next().and_then(|n| n.parse().ok())
}

/// [`edge_odds`] keyed as `fold` reads it, by label number: the table keyed
/// by position goes wrong once a block is inserted before another, as
/// `SplitCriticalEdge` does beside each source. A block made on an edge has no
/// number, so the edge it replaced is stated again between the blocks that have
/// one.
pub fn odds_by_label_number(
    odds: &Odds,
    machine: &crate::mfunc::MFunc,
) -> Odds {
    let number = |at: u32| label_number(&machine.blocks[at as usize].label);
    let mut out = Odds::default();
    for (&(from, to), &entry) in odds {
        if let (Some(from), Some(to)) = (number(from), number(to)) {
            out.insert((from, to), entry);
        }
    }
    for (from, to, edge) in &machine.split_edges {
        let place = |label: &str| machine.blocks.iter().position(|block| block.label == label).map(|at| at as u32);
        let (Some(from_at), Some(to_at), Some(edge_at)) = (place(from), place(to), place(edge)) else { continue };
        if let (Some(from), Some(to), Some(&entry)) = (number(from_at), number(to_at), odds.get(&(from_at, edge_at))) {
            out.insert((from, to), entry);
        }
    }
    out
}

/// `tail-merge-size`: the shortest common tail the early pass takes, its
/// branch included (BranchFolding.cpp#L103).
const TAIL_MERGE_SIZE: usize = 3;

/// A fall-through becomes a branch, so that blocks can move.
fn explicit_branches(
    blocks: &mut [Lowered],
    dead_ends: &[String],
) {
    for at in 0..blocks.len().saturating_sub(1) {
        let ends = matches!(
            blocks[at].insts.last(),
            Some(
                Inst::Branch { link: false, .. }
                    | Inst::BranchReg { link: false, .. }
                    | Inst::Ret { .. }
                    | Inst::Brk { .. }
            )
        );
        // A block that ends in a call that never returns falls into nothing.
        if !ends && !dead_ends.contains(&blocks[at].label) {
            let next = blocks[at + 1].label.clone();
            blocks[at].insts.push(Inst::Branch { link: false, target: Target::Label(next) });
            blocks[at].locs.push(None);
        }
    }
}

/// `OptimizeBranches`, as far as a merge needs it: a block that became only a
/// jump is passed over by those that branch to it, and goes.
fn forward_jumps(
    blocks: &mut Vec<Lowered>,
    tables: &mut [Table],
    kept: &[String],
    likelihood: &mut Likelihood,
) {
    let mut forward = forwards(blocks);
    // The entry is never forwarded away.
    forward.remove(&blocks[0].label);
    for block in blocks.iter_mut() {
        for inst in &mut block.insts {
            retarget_carrying(&block.label, inst, &forward, likelihood);
        }
    }
    for entry in tables.iter_mut().flat_map(|table| table.entries.iter_mut()) {
        if let Some(found) = forward.get(entry.as_str()) {
            *entry = found.clone();
        }
    }
    crate::taildup::drop_unreferenced(blocks, tables, kept);
}

/// `BranchFolderPass`'s tail merging, before placement, to a fixed point.
fn merge_before_placement(
    blocks: &mut Vec<Lowered>,
    tables: &mut [Table],
    optsize: bool,
    dead_ends: &mut Vec<String>,
    kept: &[String],
    indirect: &mut Vec<(String, Vec<String>)>,
    stated: &mut Likelihood,
) {
    // DEVIATE TM-PAIRS-OS (owner arm64, review 2027-01-31): at optsize two
    // instructions are enough for any pair, not only where a block is all
    // tail, as gcc's cross-jumping does (`min-crossjump-insns` 2): arm64 QB
    // -Os, 156 modules, -1,624 B, 48 modules smaller, none larger.
    let min_size = if optsize { 2 } else { TAIL_MERGE_SIZE };
    for _round in 0..blocks.len() {
        let function = Function { blocks, tables, dead_ends, indirect, likelihood: Some(&mut *stated) };
        if !tailmerge::merge(function, Stage::Early, optsize, min_size) {
            break;
        }
        forward_jumps(blocks, tables, kept, stated);
    }
    // The pass leaves the pred of a join falling into it.
    explicit_branches(blocks, dead_ends);
}

/// `MachineBlockPlacement`'s `BranchFolder`, to a fixed point: no hoisting, and
/// the branches tidied after a merge.
fn merge_after_placement(
    blocks: &mut Vec<Lowered>,
    tables: &mut [Table],
    optsize: bool,
    dead_ends: &mut Vec<String>,
    kept: &[String],
    indirect: &[(String, Vec<String>)],
    likelihood: &mut Likelihood,
) -> bool {
    let mut indirect = indirect.to_vec();
    let min_size = crate::lir_place::tail_dup_size(optsize) + 1;
    let mut changed = false;
    for _round in 0..blocks.len() {
        let function =
            Function { blocks, tables, dead_ends, indirect: &mut indirect, likelihood: Some(&mut *likelihood) };
        if !tailmerge::merge(function, Stage::Placed, optsize, min_size) {
            break;
        }
        changed = true;
        // A jump-only block that is fallen into goes too, so its
        // predecessor's way out is stated first.
        explicit_branches(blocks, dead_ends);
        forward_jumps(blocks, tables, kept, likelihood);
        fall_through(blocks);
    }
    changed
}

/// A branch to the next block falls through; a conditional branch over an
/// unconditional one is the inverse conditional (`cbz`/`tbz` too).
fn fall_through(blocks: &mut [Lowered]) {
    for at in 0..blocks.len() {
        let next = blocks.get(at + 1).map(|block| block.label.clone());
        let Lowered { insts, locs, .. } = &mut blocks[at];
        if let (Some(Inst::Branch { link: false, target: Target::Label(label) }), Some(next)) = (insts.last(), &next)
            && label == next
        {
            insts.pop();
            locs.pop();
        }
        if insts.len() >= 2
            && let Some(Inst::Branch { link: false, target: Target::Label(go) }) = insts.last()
            && let Some(inverse) = inverse_over(&insts[insts.len() - 2], go, next.as_deref())
        {
            insts.truncate(insts.len() - 2);
            let place = locs.get(locs.len() - 2).copied().flatten();
            locs.truncate(locs.len() - 2);
            insts.push(inverse);
            locs.push(place);
        }
    }
}

/// What an instruction reads or writes that the hoisting tracks: a register,
/// or the condition flags.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Item {
    Register(crate::mc::visit::Reg),
    Flags,
}

/// Whether an instruction is one `isSafeToMove` allows above a branch (a
/// register-to-register operation with no other effect), and whether it sets
/// the flags. `None`: not one.
fn movable(inst: &Inst) -> Option<bool> {
    use crate::mc::inst::Logic;
    match inst {
        Inst::AddSubImm { op, .. } | Inst::AddSubShifted { op, .. } | Inst::AddSubExtended { op, .. } => {
            Some(op.set_flags)
        }
        Inst::LogicImm { op, .. } | Inst::LogicShifted { op, .. } => Some(*op == Logic::Ands),
        Inst::MoveWide { .. }
        | Inst::BitfieldMove { .. }
        | Inst::Extract { .. }
        | Inst::Divide { .. }
        | Inst::OneSource { .. }
        | Inst::ThreeSource { .. }
        | Inst::AddPageOffset { .. } => Some(false),
        _ => None,
    }
}

/// The items `inst` writes and reads, for an instruction `movable` knows. The
/// zero register a flag-setting compare writes is no register; an operation
/// that writes the stack pointer is not hoisted.
fn effects(inst: &Inst) -> Option<(Vec<Item>, Vec<Item>)> {
    let sets_flags = movable(inst)?;
    let (defs, uses) = inst.defs_and_uses();
    let zero = crate::mc::visit::Reg::Gpr(crate::mc::inst::Gpr::R31);
    if !sets_flags && defs.contains(&zero) {
        return None;
    }
    let mut written: Vec<Item> =
        defs.into_iter().filter(|one| !(sets_flags && *one == zero)).map(Item::Register).collect();
    if sets_flags {
        written.push(Item::Flags);
    }
    // Register 31 in the source of these forms is the zero register, not the
    // stack pointer a pre-indexed store writes: `mov x11, xzr` reads nothing.
    let zero_sources = matches!(
        inst,
        Inst::LogicShifted { .. }
            | Inst::LogicImm { .. }
            | Inst::AddSubShifted { .. }
            | Inst::Divide { .. }
            | Inst::OneSource { .. }
            | Inst::ThreeSource { .. }
            | Inst::Extract { .. }
            | Inst::BitfieldMove { .. }
    );
    let read = uses.into_iter().filter(|one| !(zero_sources && *one == zero)).map(Item::Register).collect();
    Some((written, read))
}

/// DEVIATE (2026-11-08, owner w15, exit 2026-11-30): the pin hoists only the
/// leading run both ways of a branch share; this also lifts an instruction both
/// begin with later (x86's HC1), so that the run reaches it. recchop -Os kept
/// 62 instructions for want of it. Off: the pin's rule alone.
const LIFT_NON_LEADING: bool = true;

/// The order in which the two ways' instructions put the ones both have, equal
/// and free of anything ahead of them, first (after the leading run): a
/// register-only instruction that reads and writes nothing an earlier one of
/// its block touches, with no call before it. The tail both end with stays.
fn lifted_order(
    first: &[Inst],
    second: &[Inst],
) -> (Vec<usize>, Vec<usize>) {
    let tail = first.iter().rev().zip(second.iter().rev()).take_while(|(a, b)| a == b).count();
    let free = |insts: &[Inst]| -> Vec<usize> {
        let open = insts.len().saturating_sub(tail);
        let (mut read, mut written): (HashSet<Item>, HashSet<Item>) = (HashSet::default(), HashSet::default());
        let mut found = Vec::new();
        for (at, inst) in insts.iter().enumerate().take(open) {
            if matches!(
                inst,
                Inst::Branch { link: true, .. } | Inst::BranchReg { link: true, .. }
            ) {
                break;
            }
            let (defs, uses) = inst.defs_and_uses();
            let (defs, uses): (Vec<Item>, Vec<Item>) =
                (defs.into_iter().map(Item::Register).collect(), uses.into_iter().map(Item::Register).collect());
            if movable(inst) == Some(false) {
                if let Some((w, r)) = effects(inst) {
                    if w.iter().all(|one| !read.contains(one) && !written.contains(one))
                        && r.iter().all(|one| !written.contains(one))
                    {
                        found.push(at);
                    }
                }
            }
            read.extend(uses);
            written.extend(defs);
            if matches!(
                inst,
                Inst::BranchCond { .. } | Inst::CompareBranch { .. } | Inst::TestBranch { .. }
            ) {
                break;
            }
        }
        found
    };
    let (ours, theirs) = (free(first), free(second));
    let mut taken = vec![false; theirs.len()];
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for &at in &ours {
        let hit = (0..theirs.len()).find(|&slot| !taken[slot] && first[at] == second[theirs[slot]]);
        if let Some(slot) = hit {
            taken[slot] = true;
            pairs.push((at, theirs[slot]));
        }
    }
    let front = |len: usize, picks: Vec<usize>| -> Vec<usize> {
        let mut order = picks.clone();
        order.extend((0..len).filter(|at| !picks.contains(at)));
        order
    };
    (front(first.len(), pairs.iter().map(|p| p.0).collect()), front(second.len(), pairs.iter().map(|p| p.1).collect()))
}

/// The pin's `HoistCommonCodeInSuccs`
/// (<https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/BranchFolding.cpp#L2043>):
/// the instructions two successors of a conditional branch both begin with go
/// above the branch, when the block is the only way into either. They go before
/// the compare that sets up the branch (`findHoistingInsertPosAndDeps`, L1946).
/// Every instruction is hoisted only if it reads nothing the branch or the
/// compare writes and writes nothing they read or write.
fn hoist_common_code(
    blocks: &mut [Lowered],
    tables: &[Table],
) -> bool {
    let mut entering: HashMap<String, usize> = HashMap::default();
    for block in blocks.iter() {
        for inst in &block.insts {
            if let Some(label) = label_of(inst) {
                *entering.entry(label.to_owned()).or_default() += 1;
            }
        }
    }
    for entry in tables.iter().flat_map(|table| table.entries.iter()) {
        *entering.entry(entry.clone()).or_default() += 1;
    }
    if let Some(first) = blocks.first() {
        *entering.entry(first.label.clone()).or_default() += 1;
    }
    let index: HashMap<String, usize> =
        blocks.iter().enumerate().map(|(at, block)| (block.label.clone(), at)).collect();
    let mut changed = false;
    for at in 0..blocks.len() {
        changed |= hoist_in_successors(blocks, at, &entering, &index);
    }
    changed
}

fn hoist_in_successors(
    blocks: &mut [Lowered],
    at: usize,
    entering: &HashMap<String, usize>,
    index: &HashMap<String, usize>,
) -> bool {
    let insts = &blocks[at].insts;
    let [.., branch, Inst::Branch { link: false, target: Target::Label(other) }] = insts.as_slice() else {
        return false;
    };
    let Some(taken) = label_of(branch) else { return false };
    let mut uses: HashSet<Item> = HashSet::default();
    match branch {
        Inst::BranchCond { .. } => {
            uses.insert(Item::Flags);
        }
        Inst::CompareBranch { rt, .. } | Inst::TestBranch { rt, .. } => {
            uses.insert(Item::Register(crate::mc::visit::Reg::Gpr(*rt)));
        }
        _ => return false,
    }
    let (taken, other) = (taken.to_owned(), other.clone());
    if taken == other || taken == blocks[at].label || other == blocks[at].label {
        return false;
    }
    // Only this block enters either way.
    if entering.get(&taken) != Some(&1) || entering.get(&other) != Some(&1) {
        return false;
    }
    let (Some(&one), Some(&two)) = (index.get(&taken), index.get(&other)) else { return false };
    if one == at || two == at {
        return false;
    }
    // Where the instructions go: before the branch, or before the compare that
    // sets it up.
    let mut place = insts.len() - 2;
    let mut defs: HashSet<Item> = HashSet::default();
    if place > 0 {
        let before = &insts[place - 1];
        let (written, read) = match movable(before) {
            Some(_) => effects(before).unwrap_or_default(),
            None => {
                let (written, read) = before.defs_and_uses();
                (
                    written.into_iter().map(Item::Register).collect(),
                    read.into_iter().map(Item::Register).collect::<Vec<_>>(),
                )
            }
        };
        let sets_up = written.iter().any(|one| uses.contains(one));
        // A compare that is not a plain operation could set the flags in ways
        // not tracked: leave the block alone.
        let unknown_flags = movable(before).is_none() && uses.contains(&Item::Flags);
        if unknown_flags || (sets_up && movable(before).is_none()) {
            return false;
        }
        if sets_up {
            for one in &written {
                uses.remove(one);
                defs.insert(*one);
            }
            uses.extend(read);
            place -= 1;
        }
    }
    let leading = |first: &[Inst], second: &[Inst]| -> usize {
        let mut active: HashSet<Item> = HashSet::default();
        let mut run = 0;
        while let (Some(a), Some(b)) = (first.get(run), second.get(run)) {
            if a != b || movable(a) != Some(false) {
                break;
            }
            let Some((written, read)) = effects(a) else { break };
            if written.iter().any(|one| uses.contains(one) || defs.contains(one))
                || read.iter().any(|one| !active.contains(one) && defs.contains(one))
            {
                break;
            }
            active.extend(written);
            run += 1;
        }
        run
    };
    let mut run = leading(&blocks[one].insts, &blocks[two].insts);
    if LIFT_NON_LEADING {
        let (order_one, order_two) = lifted_order(&blocks[one].insts, &blocks[two].insts);
        let reorder =
            |insts: &[Inst], order: &[usize]| -> Vec<Inst> { order.iter().map(|&at| insts[at].clone()).collect() };
        let lifted = leading(&reorder(&blocks[one].insts, &order_one), &reorder(&blocks[two].insts, &order_two));
        if lifted > run {
            for (block, order) in [(one, order_one), (two, order_two)] {
                let locs: Vec<_> = order.iter().map(|&at| blocks[block].locs[at]).collect();
                blocks[block].insts = reorder(&blocks[block].insts, &order);
                blocks[block].locs = locs;
            }
            run = lifted;
        }
    }
    if run == 0 {
        return false;
    }
    let moved: Vec<(Inst, Option<(u32, u32)>)> =
        blocks[one].insts.drain(..run).zip(blocks[one].locs.drain(..run)).collect();
    blocks[two].insts.drain(..run);
    blocks[two].locs.drain(..run);
    for (offset, (inst, loc)) in moved.into_iter().enumerate() {
        blocks[at].insts.insert(place + offset, inst);
        blocks[at].locs.insert(place + offset, loc);
    }
    true
}

pub fn fold(
    blocks: Vec<Lowered>,
    tables: &mut [Table],
    odds: &Odds,
    optsize: bool,
    exits: &[crate::mc::visit::Reg],
) -> Vec<Lowered> {
    fold_with_odds(blocks, tables, odds, optsize, exits, &[], &[], &[]).0
}

/// The odds of the edges between blocks by label, as placement read them.
pub type Likelihood = HashMap<(String, String), u32>;

/// What one run of block placement made.
struct Placement {
    ordered: Vec<Lowered>,
    /// The probability numerators of the edges it placed by.
    likelihood: Likelihood,
    /// The edges of the tails it copied, by the block that took one.
    copied_tails: Vec<((String, String), u32)>,
    /// The targets of the computed gotos it copied, by the block that took one.
    copied_gotos: Vec<(String, Vec<String>)>,
}

/// `buildCFGChains`: the reachable blocks of `blocks` in
/// `MachineBlockPlacement`'s order, by the odds the IR's block numbers name in
/// `odds` and the labels name in `stated`. Every way out is a branch
/// (`explicit_branches`).
fn place(
    blocks: Vec<Lowered>,
    tables: &[Table],
    indirect: &[(String, Vec<String>)],
    odds: &Odds,
    stated: &Likelihood,
    optsize: bool,
) -> Placement {
    let table_of: HashMap<&str, &Table> = tables.iter().map(|table| (table.base.as_str(), table)).collect();
    // Reachable blocks, in `MachineBlockPlacement`'s order.
    let index: HashMap<&str, usize> = blocks.iter().enumerate().map(|(at, block)| (block.label.as_str(), at)).collect();
    // The blocks an `indirectbr` may reach, by the block it ends.
    let indirect_by_block: HashMap<&str, &Vec<String>> =
        indirect.iter().map(|(from, to)| (from.as_str(), to)).collect();
    let successors = |at: usize| -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        if let Some(targets) = indirect_by_block.get(blocks[at].label.as_str()) {
            out.extend(targets.iter().filter_map(|label| index.get(label.as_str()).copied()));
        }
        for inst in &blocks[at].insts {
            match inst {
                // The jump through a table goes to every entry.
                Inst::Label(base) => {
                    if let Some(table) = table_of.get(base.as_str()) {
                        out.extend(table.entries.iter().filter_map(|label| index.get(label.as_str()).copied()));
                    }
                }
                _ => out.extend(label_of(inst).and_then(|label| index.get(label).copied())),
            }
        }
        out
    };
    let mut reachable: Vec<usize> = Vec::new();
    let mut seen: HashSet<usize> = HashSet::default();
    let mut pending: Vec<usize> = vec![0];
    seen.insert(0);
    while let Some(at) = pending.pop() {
        reachable.push(at);
        for next in successors(at) {
            if seen.insert(next) {
                pending.push(next);
            }
        }
    }
    reachable.sort_unstable();
    let dense: HashMap<usize, usize> = reachable.iter().enumerate().map(|(new, &old)| (old, new)).collect();
    let edges: Vec<Vec<usize>> =
        reachable.iter().map(|&old| successors(old).into_iter().map(|next| dense[&next]).collect()).collect();
    // The IR's block number is the label's last field; a block a pass made
    // has none the odds know.
    let numbered = |old: usize| label_number(&blocks[old].label).is_some();
    let ids: Vec<u32> = reachable
        .iter()
        .enumerate()
        .map(|(new, &old)| label_number(&blocks[old].label).unwrap_or(u32::MAX - new as u32))
        .collect();
    // A block made to split a critical edge takes the odds of the edge it
    // splits (the pin carries them through the split).
    let mut odds = odds.clone();
    for (new, &old) in reachable.iter().enumerate() {
        let (&[to], false) = (edges[new].as_slice(), numbered(old)) else { continue };
        let from: Vec<usize> = (0..edges.len()).filter(|&one| edges[one].contains(&new)).collect();
        if let [from] = from[..]
            && let Some(&split) = odds.get(&(ids[from], ids[to]))
        {
            odds.insert((ids[from], ids[new]), split);
        }
    }
    // The edges the merge renamed keep the odds stated before it.
    for (new, &old) in reachable.iter().enumerate() {
        for (rank, &to) in edges[new].iter().enumerate() {
            if let Some(&numerator) = stated.get(&(blocks[old].label.clone(), blocks[reachable[to]].label.clone())) {
                let index = odds.get(&(ids[new], ids[to])).map_or(rank, |&(_, index)| index);
                odds.insert(
                    (ids[new], ids[to]),
                    (llrm_mir::blockfrequency::BranchProbability::new(numerator, 1 << 31), index),
                );
            }
        }
    }
    // DEVIATE: an entry that a branch returns to (the pin's IR never has one;
    // block forwarding can make one) keeps the layout order, as frequencies
    // need an entry that is no loop header. Exit: 11-12.
    let mut likelihood = Likelihood::default();
    let mut copies: Option<Vec<(usize, Vec<usize>)>> = None;
    let placed: Vec<usize> = if edges.iter().any(|next| next.contains(&0)) {
        reachable.clone()
    } else {
        let cfg = Cfg::from_successors(edges.clone());
        let graph = Graph::from_cfg(&cfg, &ids, vec![false; ids.len()], &odds, optsize);
        let mut shares: HashMap<(usize, usize), u32> = HashMap::default();
        for (from, next) in edges.iter().enumerate() {
            for &to in next {
                shares.insert((from, to), graph.probability(from, to).get_numerator());
                likelihood.insert(
                    (blocks[reachable[from]].label.clone(), blocks[reachable[to]].label.clone()),
                    graph.probability(from, to).get_numerator(),
                );
            }
        }
        // `MachineBlockPlacement` with `TailDupPlacement`: the one translation
        // x86 uses (`llrm_codegen`), on this function's blocks as LIR
        // (`lir_place`). A copied tail comes back in `copies`.
        let dense_of: HashMap<&str, usize> =
            reachable.iter().enumerate().map(|(new, &old)| (blocks[old].label.as_str(), new)).collect();
        let kept: Vec<&Lowered> = reachable.iter().map(|&old| &blocks[old]).collect();
        let placed = crate::lir_place::order(&kept, &edges, &shares, &dense_of, optsize);
        let lens: Vec<usize> = kept.iter().map(|block| block.insts.len()).collect();
        let starts: Vec<usize> = lens
            .iter()
            .scan(0, |at, &len| {
                let start = *at;
                *at += len;
                Some(start)
            })
            .collect();
        if placed.copied(&starts, &lens) {
            copies = Some(placed.blocks.clone());
        }
        let pinned = placed.order();
        // DEVIATE: the old first-successor chain is kept where placement
        // executes more jumps by the same frequencies; the pin's
        // placement ignores that cost (quicksort's swap path gains a
        // `b`). On a tie the pin's order stands. Exit: none while the pin's
        // does.
        let jumps = |order: &[usize]| -> u128 {
            order
                .iter()
                .enumerate()
                .map(|(at, &new)| {
                    let insts = &blocks[reachable[new]].insts;
                    let jump = match insts.last() {
                        Some(Inst::Branch { link: false, target: Target::Label(label) }) => index.get(label.as_str()),
                        _ => None,
                    };
                    let cond = insts
                        .len()
                        .checked_sub(2)
                        .and_then(|before| label_of(&insts[before]))
                        .filter(|_| jump.is_some())
                        .and_then(|label| index.get(label));
                    let next = order.get(at + 1).map(|&one| reachable[one]);
                    let falls = |target: Option<&usize>| target.is_some_and(|t| Some(*t) == next);
                    let costs = match (cond, jump) {
                        (_, None) => false,
                        (None, Some(_)) => !falls(jump),
                        (Some(_), Some(_)) => !falls(jump) && !falls(cond),
                    };
                    u128::from(costs) * u128::from(graph.frequency(new).get_frequency())
                })
                .sum()
        };
        // The chain the selector's order gives: follow the last unplaced
        // successor, push the rest.
        let identity: Vec<usize> = {
            let mut placed: Vec<usize> = Vec::new();
            let mut seen = vec![false; edges.len()];
            let mut pending: Vec<usize> = vec![0];
            while let Some(start) = pending.pop() {
                let mut current = start;
                while !std::mem::replace(&mut seen[current], true) {
                    placed.push(current);
                    let mut chain = None;
                    for &candidate in edges[current].iter().rev() {
                        if seen[candidate] {
                            continue;
                        }
                        if chain.is_none() {
                            chain = Some(candidate);
                        } else {
                            pending.push(candidate);
                        }
                    }
                    match chain {
                        Some(next) => current = next,
                        None => break,
                    }
                }
            }
            placed
        };
        // The comparison reads the blocks as they were: not meaningful once
        // placement copied one.
        let order = if copies.is_some() || jumps(&pinned) <= jumps(&identity) {
            pinned
        } else {
            copies = None;
            identity
        };
        order.into_iter().map(|new| reachable[new]).collect()
    };
    let mut copied_tails: Vec<((String, String), u32)> = Vec::new();
    let mut copied_gotos: Vec<(String, Vec<String>)> = Vec::new();
    let ordered: Vec<Lowered> = if let Some(list) = copies {
        // The blocks the shared placer made: each instruction by the number
        // `lir_place` gave it, over the reachable blocks in order.
        let flat: Vec<(&Inst, Option<(u32, u32)>)> =
            reachable.iter().flat_map(|&old| blocks[old].insts.iter().zip(blocks[old].locs.iter().copied())).collect();
        // A block that took a copied tail goes where the tail went, by the
        // tail's odds.
        let owner: Vec<usize> =
            reachable.iter().flat_map(|&old| std::iter::repeat_n(old, blocks[old].insts.len())).collect();
        for (at, numbers) in &list {
            let (Some(&last), this) = (numbers.last(), &blocks[reachable[*at]].label) else { continue };
            let tail = &blocks[owner[last]].label;
            if tail != this
                && let Some((_, targets)) = indirect.iter().find(|(from, _)| from == tail)
            {
                copied_gotos.push((this.clone(), targets.clone()));
            }
            for ((from, to), &odds) in &likelihood {
                if from == tail && tail != this {
                    copied_tails.push(((this.clone(), to.clone()), odds));
                }
            }
        }
        list.into_iter()
            .map(|(at, numbers)| Lowered {
                label: blocks[reachable[at]].label.clone(),
                insts: numbers.iter().map(|&k| flat[k].0.clone()).collect(),
                locs: numbers.iter().map(|&k| flat[k].1).collect(),
            })
            .collect()
    } else {
        let mut taken: Vec<Option<Lowered>> = blocks.into_iter().map(Some).collect();
        placed.into_iter().map(|at| taken[at].take().expect("placed once")).collect()
    };
    Placement { ordered, likelihood, copied_tails, copied_gotos }
}

/// [`fold`], and the probability numerators (over 2^31) of the edges it placed
/// by; empty where the entry has a predecessor and the order is kept.
pub fn fold_with_odds(
    mut blocks: Vec<Lowered>,
    tables: &mut [Table],
    odds: &Odds,
    optsize: bool,
    exits: &[crate::mc::visit::Reg],
    dead_ends: &[String],
    kept: &[String],
    indirect: &[(String, Vec<String>)],
) -> (Vec<Lowered>, Likelihood, Vec<String>) {
    let mut dead_ends = dead_ends.to_vec();
    if blocks.is_empty() {
        return (blocks, Likelihood::default(), dead_ends);
    }
    let mut indirect = indirect.to_vec();
    explicit_branches(&mut blocks, &dead_ends);
    let mut stated = stated_odds(&blocks, odds);
    merge_before_placement(&mut blocks, tables, optsize, &mut dead_ends, kept, &mut indirect, &mut stated);
    let indirect = indirect.as_slice();
    hoist_common_code(&mut blocks, tables);
    // The entry is never forwarded away.
    let entry = blocks[0].label.clone();
    let mut forward = forwards(&blocks);
    // Blocks that only return the same way are one block a conditional branch
    // can reach (`BranchFolder`).
    let mut first_return: Vec<(&Inst, &str)> = Vec::new();
    for block in &blocks {
        if let [ret @ Inst::Ret { .. }] = block.insts.as_slice() {
            match first_return.iter().find(|(known, _)| *known == ret) {
                Some((_, kept)) => {
                    forward.insert(block.label.clone(), (*kept).to_owned());
                }
                None => first_return.push((ret, block.label.as_str())),
            }
        }
    }
    forward.remove(&entry);
    for block in &mut blocks {
        for inst in &mut block.insts {
            retarget_carrying(&block.label, inst, &forward, &mut stated);
        }
    }
    for entry in tables.iter_mut().flat_map(|table| table.entries.iter_mut()) {
        if let Some(found) = forward.get(entry.as_str()) {
            *entry = found.clone();
        }
    }
    let Placement { mut ordered, mut likelihood, mut copied_tails, copied_gotos } =
        place(blocks, tables, indirect, odds, &stated, optsize);
    // The pin copies in layout order (`TailDuplicator`, then
    // `MachineCopyPropagation`): a jump to the block next to it stays a
    // fall-through.
    // Each `indirectbr`'s targets, its copies' too: the copy jumps where the
    // original did.
    let mut gotos: HashMap<String, Vec<String>> = indirect.iter().cloned().collect();
    for (jumper, original) in
        crate::taildup::tail_duplicate(&mut ordered, optsize, &crate::taildup::computed_gotos(indirect, kept), indirect)
    {
        if let Some(targets) = gotos.get(&original).cloned() {
            gotos.entry(jumper.clone()).or_insert(targets);
        }
        // The copy keeps the original's edge odds (`addSuccessor` with the
        // original's probabilities), which `optimizeBranches` reads below.
        let edges: Vec<(String, u32)> = likelihood
            .iter()
            .filter(|((from, _), _)| *from == original)
            .map(|((_, to), odds)| (to.clone(), *odds))
            .collect();
        for (to, odds) in edges {
            likelihood.entry((jumper.clone(), to)).or_insert(odds);
        }
    }
    crate::taildup::drop_unreferenced(&mut ordered, tables, kept);
    crate::copyprop::run_lowered(&mut ordered, exits, &gotos);
    // `MachineBlockPlacement`'s tail merging, over the placed blocks as they
    // fall through; it asks for more than three blocks. A merge that changed
    // anything has the blocks placed again (MachineBlockPlacement.cpp
    // L3633-L3650).
    fall_through(&mut ordered);
    if ordered.len() > 3 {
        // The copies placement and tail duplication made jump where their
        // originals did.
        for (jumper, targets) in copied_gotos {
            gotos.entry(jumper).or_insert(targets);
        }
        let gotos: Vec<(String, Vec<String>)> = gotos.into_iter().collect();
        if merge_after_placement(&mut ordered, tables, optsize, &mut dead_ends, kept, &gotos, &mut likelihood) {
            explicit_branches(&mut ordered, &dead_ends);
            let again = place(ordered, tables, &gotos, &Odds::default(), &likelihood, optsize);
            ordered = again.ordered;
            likelihood = again.likelihood;
            copied_tails.extend(again.copied_tails);
        }
    }
    fall_through(&mut ordered);
    for at in 0..ordered.len() {
        let Lowered { insts, label: ordered_label, .. } = &mut ordered[at];
        // `optimizeBranches`: a block that ends in a conditional branch and a
        // jump takes the likelier successor by the conditional branch.
        if insts.len() >= 2
            && let Some(Inst::Branch { link: false, target: Target::Label(unlikely) }) = insts.last()
            && let Some(taken) = label_of(&insts[insts.len() - 2])
            && !matches!(insts[insts.len() - 2], Inst::Branch { .. })
            && let (Some(&via_jump), Some(&via_branch)) = (
                likelihood.get(&(ordered_label.clone(), unlikely.clone())),
                likelihood.get(&(ordered_label.clone(), taken.to_owned())),
            )
            && via_jump > via_branch
            && let Some(flipped) = inverse_over(&insts[insts.len() - 2], unlikely, Some(taken))
        {
            let jump = Inst::Branch { link: false, target: Target::Label(taken.to_owned()) };
            let len = insts.len();
            insts[len - 2] = flipped;
            insts[len - 1] = jump;
        }
    }
    // Placement's odds, and the copied tails' besides: for the trial's pricing
    // only, `optimizeBranches` above read none of them.
    let mut priced = likelihood;
    for (edge, odds) in copied_tails {
        priced.entry(edge).or_insert(odds);
    }
    (ordered, priced, dead_ends)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mc::inst::{Gpr, Width};

    fn block(
        label: &str,
        insts: Vec<Inst>,
    ) -> Lowered {
        let locs = vec![None; insts.len()];
        Lowered { label: label.into(), insts, locs }
    }

    fn cbz(
        reg: u32,
        label: &str,
    ) -> Inst {
        Inst::CompareBranch { nonzero: false, width: Width::W, rt: Gpr(reg), target: Target::Label(label.into()) }
    }

    /// Two early exits each went to a `ret` block of their own, three `ret`s
    /// where the pin has one (`rectwo`: +8 B). The test named the label each
    /// branch reached, so #9346's layout tie (the pin's order) turned it red
    /// with the same bytes.
    #[test]
    fn conditional_branches_to_identical_return_blocks_reach_one() {
        let ret = || Inst::Ret { rn: Gpr(30) };
        let blocks = vec![
            block("entry", vec![cbz(0, "a")]),
            block("mid", vec![cbz(1, "b")]),
            block("body", vec![Inst::Branch { link: false, target: Target::Label("c".into()) }]),
            block("a", vec![ret()]),
            block("b", vec![ret()]),
            block("c", vec![ret()]),
        ];
        let out = fold(blocks, &mut [], &Odds::default(), false, &[]);
        let insts = || out.iter().flat_map(|block| &block.insts);
        let rets = insts().filter(|inst| matches!(inst, Inst::Ret { .. })).count();
        let ret_blocks: Vec<&str> = out
            .iter()
            .filter(|block| matches!(block.insts.as_slice(), [Inst::Ret { .. }]))
            .map(|block| block.label.as_str())
            .collect();
        let targets: Vec<&str> = insts()
            .filter(|inst| matches!(inst, Inst::CompareBranch { .. }))
            .filter_map(|inst| label_of(inst))
            .collect();
        assert_eq!(targets.len(), 2, "{out:?}");
        // Which of the two returns each branch reaches follows the layout
        // order; what matters is that none goes through a jump.
        assert!(targets.iter().all(|label| ret_blocks.contains(label)), "{out:?}");
        assert_eq!(insts().filter(|inst| matches!(inst, Inst::Branch { .. })).count(), 0, "{out:?}");
        assert!(rets <= 2, "{rets} returns: {out:?}");
    }

    /// `ProfitableToMerge`: at optsize two instructions in common merge where
    /// one block is all tail (`mov x0, xzr; b join` after a call, and alone:
    /// `hlf_open` -Os wrote the pair four times); at speed they stay.
    #[test]
    fn a_two_instruction_tail_merges_at_optsize_only() {
        use crate::mc::inst::{Logic, Shift};
        let jump = |to: &str| Inst::Branch { link: false, target: Target::Label(to.into()) };
        let zero = || Inst::LogicShifted {
            op: Logic::Orr,
            invert: false,
            width: Width::X,
            rd: Gpr(0),
            rn: Gpr(31),
            rm: Gpr(31),
            shift: Shift::Lsl,
            amount: 0,
        };
        let blocks = || {
            vec![
                block(".Lf.0", vec![cbz(1, ".Lf.2"), jump(".Lf.1")]),
                block(".Lf.1", vec![Inst::Nop, zero(), jump(".Lf.4")]),
                block(".Lf.2", vec![cbz(2, ".Lf.5"), jump(".Lf.3")]),
                // .Lf.5 must not fall into the join: its predecessor would then
                // take any tail.
                block(".Lf.5", vec![zero(), jump(".Lf.4")]),
                block(".Lf.3", vec![Inst::Nop, jump(".Lf.5")]),
                block(".Lf.4", vec![Inst::Ret { rn: Gpr(30) }]),
            ]
        };
        let zeroings = |optsize: bool| {
            let out = fold(blocks(), &mut [], &Odds::default(), optsize, &[]);
            out.iter().flat_map(|block| &block.insts).filter(|inst| **inst == zero()).count()
        };
        assert_eq!(zeroings(true), 1);
        assert_eq!(zeroings(false), 2);
    }

    /// At optsize two common instructions merge though neither block is all
    /// tail (gcc's `min-crossjump-insns` 2): QB arm64 -Os wrote `mov x0, x19;
    /// mov w1, #n` before a shared `b` on every path, 1,624 B over 156 modules.
    /// At speed they stay.
    #[test]
    fn a_two_instruction_tail_merges_at_optsize_though_neither_block_is_all_tail() {
        use crate::mc::inst::{Logic, Shift};
        let jump = |to: &str| Inst::Branch { link: false, target: Target::Label(to.into()) };
        let zero = |rd| Inst::LogicShifted {
            op: Logic::Orr,
            invert: false,
            width: Width::X,
            rd: Gpr(rd),
            rn: Gpr(31),
            rm: Gpr(31),
            shift: Shift::Lsl,
            amount: 0,
        };
        let blocks = || {
            vec![
                block(".Lf.0", vec![cbz(1, ".Lf.2"), jump(".Lf.1")]),
                block(".Lf.1", vec![Inst::Nop, zero(0), zero(1), jump(".Lf.4")]),
                block(".Lf.2", vec![Inst::Nop, Inst::Nop, zero(2), zero(1), jump(".Lf.4")]),
                block(".Lf.4", vec![Inst::Ret { rn: Gpr(30) }]),
            ]
        };
        let writes = |optsize: bool| {
            let out = fold(blocks(), &mut [], &Odds::default(), optsize, &[]);
            out.iter().flat_map(|block| &block.insts).filter(|inst| **inst == zero(1)).count()
        };
        assert_eq!(writes(true), 1);
        assert_eq!(writes(false), 2);
    }

    /// `-tail-merge-threshold` bounds the blocks compared at once, not the
    /// blocks merged: 160 handlers ending in the same store and jump were left
    /// as 160 copies (QB `exec.o`: 203 handlers, 43 of them `str; mov; b`).
    #[test]
    fn more_blocks_than_the_threshold_with_one_tail_still_merge() {
        use crate::mc::inst::{Logic, Shift};
        let jump = |to: &str| Inst::Branch { link: false, target: Target::Label(to.into()) };
        let zero = || Inst::LogicShifted {
            op: Logic::Orr,
            invert: false,
            width: Width::X,
            rd: Gpr(0),
            rn: Gpr(31),
            rm: Gpr(31),
            shift: Shift::Lsl,
            amount: 0,
        };
        let many = 160;
        let mut blocks = vec![block(".Lf.0", (0..many).map(|n| cbz(1, &format!(".Lf.{}", n + 1))).collect())];
        for n in 0..many {
            blocks.push(block(&format!(".Lf.{}", n + 1), vec![Inst::Nop, zero(), zero(), jump(".Lf.x")]));
        }
        blocks.push(block(".Lf.x", vec![Inst::Ret { rn: Gpr(30) }]));
        let out = fold(blocks, &mut [], &Odds::default(), false, &[]);
        let zeroings = out.iter().flat_map(|block| &block.insts).filter(|inst| **inst == zero()).count();
        assert_eq!(zeroings, 2, "the tail is written once: two zeroing instructions");
    }

    /// The loop's header test was copied into its latch, and the copy lost the
    /// odds of its edges: the latch read `cbz exit; b top`, a jump every
    /// iteration (recpow -O1: +7.7% instructions over the pin).
    #[test]
    fn a_copied_header_test_branches_back_to_the_likelier_loop_block() {
        use llrm_mir::blockfrequency::BranchProbability;
        let jump = |to: &str| Inst::Branch { link: false, target: Target::Label(to.into()) };
        let ret = || Inst::Ret { rn: Gpr(30) };
        let blocks = vec![
            block(".Lf.0", vec![jump(".Lf.1")]),
            block(".Lf.1", vec![cbz(1, ".Lf.4"), jump(".Lf.2")]),
            block(".Lf.2", vec![cbz(2, ".Lf.5"), jump(".Lf.3")]),
            block(".Lf.3", vec![Inst::Nop, jump(".Lf.1")]),
            block(".Lf.4", vec![ret()]),
            block(".Lf.5", vec![Inst::Nop, ret()]),
        ];
        let mut odds = Odds::default();
        let mut edge = |from: u32, to: u32, numerator: u32, index: usize| {
            odds.insert((from, to), (BranchProbability::new(numerator, 32), index));
        };
        edge(1, 4, 1, 0);
        edge(1, 2, 31, 1);
        edge(2, 5, 16, 0);
        edge(2, 3, 16, 1);
        let out = fold(blocks, &mut [], &odds, false, &[]);
        let latch = out.iter().find(|block| block.insts.contains(&Inst::Nop) && block.label == ".Lf.3").expect("latch");
        let ends = format!("{:?}", &latch.insts[latch.insts.len() - 2..]);
        assert!(ends.contains("nonzero: true"), "{ends}");
    }

    /// Two guards each had a cold block `mov w1, #14; b out`, and the placed
    /// tail merge made them one. The retargeted guard lost the odds of its
    /// edges and read `cbz cold; b hot`: a jump on the hot path (QB int_math
    /// -O2 +1.41% instructions, int_index -O1 +1.55%; the pin falls into hot).
    #[test]
    fn a_guard_whose_cold_block_was_merged_still_branches_to_the_likelier_block() {
        use llrm_mir::blockfrequency::BranchProbability;
        let cold = |label: &str| block(label, vec![movz(1, 14), Inst::Ret { rn: Gpr(30) }]);
        let guard = |label: &str, reg: u32, cold: &str| block(label, vec![cbz(reg, cold), go(".Lf.10")]);
        let mut blocks = vec![
            block(".Lf.0", vec![cbz(5, ".Lf.2"), go(".Lf.1")]),
            block(".Lf.1", vec![cbz(6, ".Lf.4"), go(".Lf.3")]),
        ];
        let mut odds = Odds::default();
        let mut edge = |from: u32, to: u32, numerator: u32, index: usize| {
            odds.insert((from, to), (BranchProbability::new(numerator, 32), index));
        };
        edge(0, 2, 16, 0);
        edge(0, 1, 16, 1);
        edge(1, 4, 16, 0);
        edge(1, 3, 16, 1);
        for (guard_at, cold_at, reg) in [(2, 5, 1), (3, 6, 2), (4, 7, 3)] {
            blocks.push(guard(&format!(".Lf.{guard_at}"), reg, &format!(".Lf.{cold_at}")));
            blocks.push(cold(&format!(".Lf.{cold_at}")));
            edge(guard_at, cold_at, 1, 0);
            edge(guard_at, 10, 31, 1);
        }
        blocks.push(block(".Lf.10", vec![movz(9, 1), movz(10, 2), Inst::Ret { rn: Gpr(30) }]));
        let out = fold(blocks, &mut [], &odds, false, &[]);
        let jumps_hot = |block: &Lowered| {
            matches!(
                block.insts.as_slice(),
                [.., way, last] if label_of(way).is_some() && *last == go(".Lf.10")
            )
        };
        assert!(!out.iter().any(jumps_hot), "a conditional to the cold block, then a jump to the hot one: {out:?}");
    }

    /// Each guard's two ways led to blocks identical to another guard's, and
    /// the merge before placement made each pair one: the odds were stated
    /// by label number, so the renamed edges had none and the guard read
    /// `b.vs cold; b hot` (QB int_index -O1 +1.55% instructions; the pin
    /// falls into cold).
    #[test]
    fn a_guard_whose_ways_were_merged_before_placement_still_branches_to_the_likelier_block() {
        use llrm_mir::blockfrequency::BranchProbability;
        let mut blocks = vec![
            block(".Lf.0", vec![cbz(5, ".Lf.2"), go(".Lf.1")]),
            block(".Lf.1", vec![cbz(6, ".Lf.4"), go(".Lf.3")]),
        ];
        let mut odds = Odds::default();
        let mut edge = |from: u32, to: u32, numerator: u32, index: usize| {
            odds.insert((from, to), (BranchProbability::new(numerator, 32), index));
        };
        edge(0, 2, 16, 0);
        edge(0, 1, 16, 1);
        edge(1, 4, 16, 0);
        edge(1, 3, 16, 1);
        for (guard, reg) in [(2, 1), (3, 2), (4, 3)] {
            let (cold, hot) = (format!(".Lf.{}", 10 + guard), format!(".Lf.{}", 20 + guard));
            blocks.push(block(&format!(".Lf.{guard}"), vec![cbz(reg, &cold), go(&hot)]));
            blocks.push(block(&cold, vec![movz(1, 14), compare(1, 2), go(".Lf.40")]));
            blocks.push(block(&hot, vec![movz(1, 15), compare(1, 3), go(".Lf.40")]));
            edge(guard, 10 + guard, 1, 0);
            edge(guard, 20 + guard, 31, 1);
        }
        blocks.push(block(".Lf.40", vec![movz(9, 3), movz(10, 4), Inst::Ret { rn: Gpr(30) }]));
        let out = fold(blocks, &mut [], &odds, false, &[]);
        let hot: Vec<&str> = out
            .iter()
            .filter(|block| block.insts.first() == Some(&movz(1, 15)))
            .map(|block| block.label.as_str())
            .collect();
        let jumps_hot = |block: &Lowered| {
            matches!(
                block.insts.as_slice(),
                [.., way, Inst::Branch { link: false, target: Target::Label(to) }] if label_of(way).is_some() && hot.contains(&to.as_str())
            )
        };
        assert!(
            !hot.is_empty() && !out.iter().any(jumps_hot),
            "a conditional to the cold block, then a jump to the hot one: {out:?}"
        );
    }

    fn movz(
        reg: u32,
        value: u16,
    ) -> Inst {
        Inst::MoveWide { op: crate::mc::inst::Wide::Zero, width: Width::X, rd: Gpr(reg), imm16: value, lsl: 0 }
    }

    fn compare(
        left: u32,
        right: u32,
    ) -> Inst {
        use crate::mc::inst::{AddSub, Shift};
        Inst::AddSubShifted {
            op: AddSub { subtract: true, set_flags: true },
            width: Width::W,
            rd: Gpr::R31,
            rn: Gpr(left),
            rm: Gpr(right),
            shift: Shift::Lsl,
            amount: 0,
        }
    }

    /// Three early exits each reached a block of their own that only set the
    /// same constant and jumped to the join: the pin's `BranchFolder` merges
    /// blocks identical from top to bottom after placement (lru -O1: three
    /// `mov w13, #15; b join` blocks, +16 B over the pin).
    #[test]
    fn blocks_identical_from_top_to_bottom_are_one() {
        let blocks = vec![
            block("entry", vec![cbz(0, "a")]),
            block("mid", vec![cbz(1, "b")]),
            block("body", vec![cbz(2, "c"), go("d")]),
            block("a", vec![movz(9, 15), go("join")]),
            block("b", vec![movz(9, 15), go("join")]),
            block("c", vec![movz(9, 15), go("join")]),
            block("d", vec![movz(9, 14), go("join")]),
            block("join", vec![Inst::Ret { rn: Gpr(30) }]),
        ];
        let out = fold(blocks, &mut [], &Odds::default(), false, &[]);
        let fifteens = out
            .iter()
            .flat_map(|block| &block.insts)
            .filter(|inst| matches!(inst, Inst::MoveWide { imm16: 15, .. }))
            .count();
        assert_eq!(fifteens, 1, "{out:?}");
    }

    fn go(to: &str) -> Inst {
        Inst::Branch { link: false, target: Target::Label(to.into()) }
    }

    fn if_hs(to: &str) -> Inst {
        Inst::BranchCond { cond: crate::mc::inst::Cond::Hs, target: Target::Label(to.into()) }
    }

    /// Both ways of a guard began with `mov x9, #7`, and the pin hoists a
    /// leading identical run above the branch and the compare that sets it up
    /// (`HoistCommonCodeInSuccs`); only what differs stays.
    #[test]
    fn a_leading_run_both_ways_begin_with_goes_above_the_compare() {
        let mut blocks = vec![
            block("g", vec![compare(0, 1), if_hs("t"), go("f")]),
            block("t", vec![movz(9, 7), go("j")]),
            block("f", vec![movz(9, 7), Inst::Nop, go("j")]),
            block("j", vec![Inst::Ret { rn: Gpr(30) }]),
        ];
        assert!(hoist_common_code(&mut blocks, &[]));
        assert_eq!(blocks[0].insts[0], movz(9, 7), "{blocks:?}");
        assert_eq!(blocks[1].insts, vec![go("j")], "{blocks:?}");
        assert_eq!(blocks[2].insts, vec![Inst::Nop, go("j")], "{blocks:?}");
        assert_eq!(blocks[0].locs.len(), blocks[0].insts.len());
    }

    /// recpow -Os: `mov x11, xzr` begins the loop's preheader behind the
    /// prologue's pre-indexed `stp` (which writes register 31, the stack
    /// pointer) and is the whole guard-bypass block. `xzr` was taken for that
    /// register: the move was held below the branch, an exit block of 8 B (gcc
    /// 4).
    #[test]
    fn a_move_from_the_zero_register_is_not_held_by_a_write_of_the_stack_pointer() {
        use crate::mc::inst::{Addr, Memory};
        let int = |reg| Memory::Int { width: Width::X, bytes: 8, sign: false, reg: Gpr(reg) };
        let prologue = Inst::StorePair { first: int(29), second: int(30), addr: Addr::Pre { base: Gpr(31), imm: -16 } };
        let zero_x11 = Inst::LogicShifted {
            op: crate::mc::inst::Logic::Orr,
            invert: false,
            width: Width::X,
            rd: Gpr(11),
            rn: Gpr(31),
            rm: Gpr(31),
            shift: crate::mc::inst::Shift::Lsl,
            amount: 0,
        };
        let mut blocks = vec![
            block("g", vec![compare(0, 1), if_hs("t"), go("f")]),
            block("t", vec![prologue, zero_x11.clone(), go("l")]),
            block("f", vec![zero_x11.clone(), go("j")]),
            block("l", vec![go("j")]),
            block("j", vec![Inst::Ret { rn: Gpr(30) }]),
        ];
        assert!(hoist_common_code(&mut blocks, &[]));
        assert_eq!(blocks[0].insts[0], zero_x11, "{blocks:?}");
    }

    /// Both ways held `mov x9, #7` but not first (recchop -Os kept 62
    /// instructions): it is independent of what comes before it, so it is
    /// lifted to the front and hoisted above the branch (HC1, DEVIATE).
    #[test]
    fn an_identical_instruction_not_leading_in_both_ways_is_hoisted() {
        let mut blocks = vec![
            block("g", vec![compare(0, 1), if_hs("t"), go("f")]),
            block("t", vec![movz(10, 1), movz(9, 7), movz(12, 3), go("j")]),
            block("f", vec![movz(11, 2), movz(9, 7), movz(13, 4), go("j")]),
            block("j", vec![Inst::Ret { rn: Gpr(30) }]),
        ];
        assert!(hoist_common_code(&mut blocks, &[]));
        assert_eq!(blocks[0].insts[0], movz(9, 7), "{blocks:?}");
        assert_eq!(blocks[1].insts, vec![movz(10, 1), movz(12, 3), go("j")], "{blocks:?}");
        assert_eq!(blocks[2].insts, vec![movz(11, 2), movz(13, 4), go("j")], "{blocks:?}");
    }

    /// An instruction that reads what an earlier one of its way writes is not
    /// lifted past it.
    #[test]
    fn an_instruction_that_depends_on_one_before_it_is_not_lifted() {
        let mut blocks = vec![
            block("g", vec![compare(0, 1), if_hs("t"), go("f")]),
            block("t", vec![movz(9, 1), movz(9, 7), movz(12, 3), go("j")]),
            block("f", vec![movz(11, 2), movz(9, 7), movz(13, 4), go("j")]),
            block("j", vec![Inst::Ret { rn: Gpr(30) }]),
        ];
        assert!(!hoist_common_code(&mut blocks, &[]));
    }

    /// The hoisted `mov x0, #7` would change what the compare reads: it stays
    /// in both ways.
    #[test]
    fn an_instruction_that_writes_what_the_compare_reads_stays_below_the_branch() {
        let mut blocks = vec![
            block("g", vec![compare(0, 1), if_hs("t"), go("f")]),
            block("t", vec![movz(0, 7), go("j")]),
            block("f", vec![movz(0, 7), Inst::Nop, go("j")]),
            block("j", vec![Inst::Ret { rn: Gpr(30) }]),
        ];
        assert!(!hoist_common_code(&mut blocks, &[]));
        assert_eq!(blocks[1].insts.len(), 2);
    }

    /// A way another block also enters is not the guard's alone: nothing goes
    /// above the branch (`TBB->pred_size() > 1`).
    #[test]
    fn a_way_with_another_entrance_keeps_its_instructions() {
        let mut blocks = vec![
            block("g", vec![compare(0, 1), if_hs("t"), go("f")]),
            block("t", vec![movz(9, 7), go("j")]),
            block("f", vec![movz(9, 7), go("j")]),
            block("other", vec![go("t")]),
            block("j", vec![Inst::Ret { rn: Gpr(30) }]),
        ];
        assert!(!hoist_common_code(&mut blocks, &[]));
    }

    /// The folding pass runs it: the guard of the loop below begins with the
    /// instruction both ways began with (recchop's `mov x24, #0` shape, when
    /// the ways begin with it).
    #[test]
    fn folding_hoists_what_both_ways_of_a_guard_begin_with() {
        let blocks = vec![
            block(".Lf.0", vec![compare(0, 1), if_hs(".Lf.2"), go(".Lf.1")]),
            block(".Lf.1", vec![movz(9, 7), Inst::Nop, go(".Lf.3")]),
            block(".Lf.2", vec![movz(9, 7), go(".Lf.3")]),
            block(".Lf.3", vec![Inst::Ret { rn: Gpr(30) }]),
        ];
        let out = fold(blocks, &mut [], &Odds::default(), false, &[]);
        let count = out.iter().flat_map(|block| &block.insts).filter(|inst| **inst == movz(9, 7)).count();
        assert_eq!(count, 1, "{out:?}");
        assert_eq!(out[0].insts[0], movz(9, 7), "{out:?}");
    }

    /// DEVIATE ARM64-TD-GOTO-OS: under optsize a computed goto is not copied
    /// into the handlers that share its tail (QB `exec.o` -Os: the pin copies,
    /// 155 `br` and 16,364 B; not copying, 13,824 B).
    #[test]
    fn at_optsize_handlers_sharing_a_dispatch_tail_keep_their_jump() {
        use crate::mc::inst::{Logic, Shift};
        let jump = |to: &str| Inst::Branch { link: false, target: Target::Label(to.into()) };
        let mov = |rd| Inst::LogicShifted {
            op: Logic::Orr,
            invert: false,
            width: Width::X,
            rd: Gpr(rd),
            rn: Gpr(31),
            rm: Gpr(31),
            shift: Shift::Lsl,
            amount: 0,
        };
        let blocks = vec![
            block(".Lf.0", vec![jump(".Lf.9")]),
            block(".Lf.9", vec![mov(10), Inst::BranchReg { link: false, rn: Gpr(10) }]),
            block(".Lf.1", vec![mov(1), jump(".Lf.9")]),
            block(".Lf.3", vec![mov(4), jump(".Lf.9")]),
        ];
        let handlers = vec![".Lf.1".to_owned(), ".Lf.3".to_owned()];
        let indirect = vec![(".Lf.9".to_owned(), handlers.clone())];
        let out = fold_with_odds(blocks, &mut [], &Odds::default(), true, &[], &[], &handlers, &indirect).0;
        let one = out.iter().find(|block| block.label == ".Lf.1").expect("a handler");
        assert!(one.insts.iter().all(|inst| !matches!(inst, Inst::BranchReg { .. })), "{out:?}");
    }

    /// `countsAsInstruction`: a directive in one block's tail and not the
    /// other's ends no common tail. Compared like an instruction, it left two
    /// copies of the code before it.
    #[test]
    fn a_directive_in_one_tail_does_not_end_the_common_tail() {
        let cfi = Inst::Cfi(llrm_object::assembler::Cfi::DefCfaOffset { offset: 32 });
        let mut blocks = vec![
            block(".Lf.0", vec![movz(1, 1), movz(9, 7), movz(10, 8), go(".Lf.9")]),
            block(".Lf.1", vec![movz(2, 2), movz(9, 7), cfi, movz(10, 8), go(".Lf.9")]),
            block(".Lf.2", vec![movz(3, 3), go(".Lf.9")]),
            block(".Lf.9", vec![Inst::Ret { rn: Gpr(30) }]),
        ];
        let kept: Vec<String> = blocks.iter().map(|block| block.label.clone()).collect();
        merge_before_placement(
            &mut blocks,
            &mut [],
            false,
            &mut Vec::new(),
            &kept,
            &mut Vec::new(),
            &mut Likelihood::default(),
        );
        for part in [movz(9, 7), movz(10, 8)] {
            let copies = blocks.iter().flat_map(|block| &block.insts).filter(|inst| **inst == part).count();
            assert_eq!(copies, 1, "{blocks:?}");
        }
    }

    /// ARM64-TAILMERGE-SURVIVOR: at -O1 to -O3, of three identical blocks the
    /// last stays whole. The pin keeps the first, which cost QB `int_index`
    /// -O1 +1.50% instructions.
    #[test]
    fn of_identical_blocks_the_last_stays_whole() {
        assert_eq!(whole_after_merging_three(false), [".Lf.5"]);
    }

    /// At -Os the first stays, as in the pin: `llc -O1 -run-pass=branch-folder
    /// -enable-tail-merge` on a MIR function of three `MOVZ w9,7; MOVZ w10,8;
    /// B bb.9` blocks between other blocks, `optsize` or not, leaves one, where
    /// the first was. Keeping the last cost QB arm64 -Os 8 B.
    #[test]
    fn at_optsize_of_identical_blocks_the_first_stays_whole() {
        assert_eq!(whole_after_merging_three(true), [".Lf.1"]);
    }

    fn whole_after_merging_three(optsize: bool) -> Vec<String> {
        let cold = |label: &str| block(label, vec![movz(9, 7), movz(10, 8), go(".Lf.9")]);
        let mut blocks = vec![
            block(".Lf.0", vec![movz(1, 1), go(".Lf.9")]),
            cold(".Lf.1"),
            block(".Lf.2", vec![movz(2, 2), go(".Lf.9")]),
            cold(".Lf.3"),
            block(".Lf.4", vec![movz(3, 3), go(".Lf.9")]),
            cold(".Lf.5"),
            block(".Lf.6", vec![movz(4, 4), go(".Lf.9")]),
            block(".Lf.9", vec![Inst::Ret { rn: Gpr(30) }]),
        ];
        let kept: Vec<String> = blocks.iter().map(|block| block.label.clone()).collect();
        merge_before_placement(
            &mut blocks,
            &mut [],
            optsize,
            &mut Vec::new(),
            &kept,
            &mut Vec::new(),
            &mut Likelihood::default(),
        );
        blocks.iter().filter(|block| block.insts.contains(&movz(10, 8))).map(|block| block.label.clone()).collect()
    }
}
