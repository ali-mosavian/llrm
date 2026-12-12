//! `BranchFolder` tail merging over arm64 blocks: [`TailMergeFunction`] for
//! [`Lowered`], run before block placement and again from within it, as the
//! pin does (`BranchFolderPass`, and `MachineBlockPlacement`'s
//! `BranchFolder` with `AfterPlacement`).

use llrm_spike_mf::cfg::Cfg;
use llrm_spike_mf::tailmerge::{Exits, TailMergeFunction, tail_merge_blocks};
use llrm_support::hash::HashMap;

use crate::frame::Lowered;
use crate::jumptable::Table;
use crate::layout::label_of;
use crate::mc::inst::{Inst, Target};

/// Where the pass runs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stage {
    /// Before block placement: every block ends in its branches.
    Early,
    /// After block placement: the layout is final and blocks fall through.
    Placed,
}

/// The blocks and what names them besides a branch, which a split moves.
pub(crate) struct Function<'a> {
    pub blocks: &'a mut Vec<Lowered>,
    pub tables: &'a [Table],
    /// The labels of the blocks that end in a call that never returns.
    pub dead_ends: &'a mut Vec<String>,
    /// The blocks an `indirectbr` may reach, by the label of the block it ends.
    pub indirect: &'a mut Vec<(String, Vec<String>)>,
    /// The odds of the edges placement stated, once it has.
    pub likelihood: Option<&'a mut crate::layout::Likelihood>,
}

/// `TailMergeBlocks`: `true` when anything merged. `min_size` is the
/// shortest common tail worth a branch.
pub(crate) fn merge(
    function: Function,
    stage: Stage,
    optsize: bool,
    min_size: usize,
) -> bool {
    let mut tails = Tails::new(function, stage, optsize, min_size);
    tail_merge_blocks(&mut tails)
}

struct Tails<'a> {
    f: Function<'a>,
    stage: Stage,
    optsize: bool,
    min_size: usize,
    /// Block ids in layout order, parallel to the blocks.
    ids: Vec<usize>,
    position: Vec<usize>,
    succs: Vec<Vec<usize>>,
    preds: Vec<Vec<usize>>,
    by_label: HashMap<String, usize>,
    /// A block of a loop to the loop's header.
    loops: HashMap<usize, usize>,
}

fn is_branch(inst: &Inst) -> bool {
    matches!(inst, Inst::Branch { link: false, .. }) || is_conditional(inst)
}

fn is_conditional(inst: &Inst) -> bool {
    matches!(
        inst,
        Inst::BranchCond { .. } | Inst::CompareBranch { .. } | Inst::TestBranch { .. }
    )
}

/// `isBarrier`.
fn barrier(inst: &Inst) -> bool {
    matches!(
        inst,
        Inst::Branch { link: false, .. } | Inst::BranchReg { link: false, .. } | Inst::Ret { .. }
    )
}

fn aimed(
    branch: &Inst,
    to: &str,
) -> Inst {
    let mut out = branch.clone();
    if let Inst::Branch { target, .. }
    | Inst::BranchCond { target, .. }
    | Inst::CompareBranch { target, .. }
    | Inst::TestBranch { target, .. } = &mut out
    {
        *target = Target::Label(to.to_owned());
    }
    out
}

impl<'a> Tails<'a> {
    fn new(
        f: Function<'a>,
        stage: Stage,
        optsize: bool,
        min_size: usize,
    ) -> Self {
        let count = f.blocks.len();
        let by_label = f.blocks.iter().enumerate().map(|(at, block)| (block.label.clone(), at)).collect();
        let mut tails = Tails {
            f,
            stage,
            optsize,
            min_size,
            ids: (0..count).collect(),
            position: (0..count).collect(),
            succs: vec![Vec::new(); count],
            preds: vec![Vec::new(); count],
            by_label,
            loops: HashMap::default(),
        };
        for id in 0..count {
            let out = tails.read_successors(id);
            tails.set_successors(id, out);
        }
        if stage == Stage::Placed {
            // Ids are positions until the first split.
            let cfg = Cfg::from_successors(tails.succs.clone());
            tails.loops = (0..count).filter_map(|id| cfg.cycle(id).map(|header| (id, header))).collect();
        }
        tails
    }

    fn block(
        &self,
        id: usize,
    ) -> &Lowered {
        &self.f.blocks[self.position[id]]
    }

    /// `canFallThrough`.
    fn falls(
        &self,
        id: usize,
    ) -> bool {
        let Some(&next) = self.ids.get(self.position[id] + 1) else { return false };
        // The block after is a successor, and no jump goes elsewhere.
        self.succs[id].contains(&next)
            && match self.block(id).insts.iter().rev().find(|inst| !inst.is_directive()) {
                Some(last @ Inst::Branch { link: false, .. }) => {
                    label_of(last).and_then(|label| self.by_label.get(label)) == Some(&next)
                }
                Some(last) => !barrier(last),
                None => true,
            }
    }

    /// The successors as the code states them.
    fn read_successors(
        &self,
        id: usize,
    ) -> Vec<usize> {
        let block = self.block(id);
        let mut out: Vec<usize> = Vec::new();
        let to = |label: &String| self.by_label.get(label.as_str()).copied();
        for inst in &block.insts {
            match inst {
                // The jump through a table goes to every entry.
                Inst::Label(base) => {
                    let table = self.f.tables.iter().filter(|table| table.base == *base);
                    out.extend(table.flat_map(|table| &table.entries).filter_map(to));
                }
                _ => out.extend(label_of(inst).and_then(|label| self.by_label.get(label).copied())),
            }
        }
        if let Some((_, targets)) = self.f.indirect.iter().find(|(from, _)| *from == block.label) {
            out.extend(targets.iter().filter_map(to));
        }
        let ends = block
            .insts
            .iter()
            .rev()
            .find(|inst| !inst.is_directive())
            .is_some_and(|last| barrier(last) || matches!(last, Inst::Brk { .. }));
        if !ends && !self.f.dead_ends.contains(&block.label) {
            out.extend(self.ids.get(self.position[id] + 1));
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The CFG is held apart from the branches, as LLVM holds it: taking a
    /// branch off to compare tails removes no edge.
    fn set_successors(
        &mut self,
        id: usize,
        out: Vec<usize>,
    ) {
        for old in std::mem::replace(&mut self.succs[id], out) {
            self.preds[old].retain(|&from| from != id);
        }
        for &next in &self.succs[id] {
            self.preds[next].push(id);
        }
    }

    fn label(
        &self,
        id: usize,
    ) -> String {
        self.block(id).label.clone()
    }

    fn push(
        &mut self,
        id: usize,
        inst: Inst,
    ) {
        let block = &mut self.f.blocks[self.position[id]];
        block.insts.push(inst);
        block.locs.push(None);
    }

    fn truncate(
        &mut self,
        id: usize,
        at: usize,
    ) {
        let block = &mut self.f.blocks[self.position[id]];
        block.insts.truncate(at);
        block.locs.truncate(at);
    }
}

impl TailMergeFunction for Tails<'_> {
    type Block = usize;
    type Inst = Inst;
    type Cond = Inst;

    fn blocks(&self) -> Vec<usize> {
        self.ids.clone()
    }

    fn layout_next(
        &self,
        block: usize,
    ) -> Option<usize> {
        self.ids.get(self.position[block] + 1).copied()
    }

    fn layout_prev(
        &self,
        block: usize,
    ) -> Option<usize> {
        self.position[block].checked_sub(1).map(|at| self.ids[at])
    }

    fn entry(&self) -> usize {
        self.ids[0]
    }

    fn successors(
        &self,
        block: usize,
    ) -> Vec<usize> {
        self.succs[block].clone()
    }

    fn predecessors(
        &self,
        block: usize,
    ) -> Vec<usize> {
        let mut out = self.preds[block].clone();
        out.sort_unstable_by_key(|&from| self.position[from]);
        out
    }

    fn insts(
        &self,
        block: usize,
    ) -> &[Inst] {
        &self.block(block).insts
    }

    fn same_inst(
        &self,
        one: &Inst,
        other: &Inst,
    ) -> bool {
        // A label is a place of its own.
        one == other && !matches!(one, Inst::Label(_))
    }

    fn hash_inst(
        &self,
        inst: &Inst,
    ) -> u32 {
        format!("{inst:?}").bytes().fold(2166136261u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(16777619))
    }

    fn counts(
        &self,
        inst: &Inst,
    ) -> bool {
        !matches!(inst, Inst::Cfi(_) | Inst::Mark(_))
    }

    /// DEVIATE ARM64-TAILMERGE-SURVIVOR (owner arm64, exit 2026-12-31): before
    /// placement at O1-O3 the block laid out last that is all tail keeps it;
    /// the pin's rule ran QB arm64 -O1 +0.16% instructions (geomean, worst
    /// int_index +1.50%).
    fn common_tail_block(
        &self,
        tails: &[(usize, bool)],
        pred: Option<usize>,
    ) -> Option<usize> {
        if self.optsize || self.stage == Stage::Placed {
            return llrm_spike_mf::tailmerge::pin_common_tail_block(self, tails, pred);
        }
        let entry = self.entry();
        (0..tails.len()).filter(|&i| tails[i].1 && tails[i].0 != entry).max_by_key(|&i| self.position[tails[i].0])
    }

    fn is_terminator(
        &self,
        inst: &Inst,
    ) -> bool {
        barrier(inst) || is_conditional(inst)
    }

    fn is_barrier(
        &self,
        inst: &Inst,
    ) -> bool {
        barrier(inst)
    }

    fn is_call(
        &self,
        inst: &Inst,
    ) -> bool {
        matches!(
            inst,
            Inst::Branch { link: true, .. } | Inst::BranchReg { link: true, .. }
        )
    }

    fn may_load_or_store(
        &self,
        inst: &Inst,
    ) -> bool {
        matches!(
            inst,
            Inst::Load { .. } | Inst::Store { .. } | Inst::LoadPair { .. } | Inst::StorePair { .. }
        )
    }

    fn is_return_or_indirect(
        &self,
        inst: &Inst,
    ) -> bool {
        match inst {
            Inst::Ret { .. } | Inst::BranchReg { link: false, .. } => true,
            // a tail call leaves the function
            Inst::Branch { link: false, .. } => label_of(inst).is_none_or(|label| !self.by_label.contains_key(label)),
            _ => false,
        }
    }

    fn can_fall_through(
        &self,
        block: usize,
    ) -> bool {
        self.falls(block)
    }

    fn optimize_for_size(
        &self,
        _block: usize,
    ) -> bool {
        self.optsize
    }

    fn analyze_branch(
        &self,
        block: usize,
    ) -> Option<Exits<usize, Inst>> {
        let to = |inst: &Inst| label_of(inst).and_then(|label| self.by_label.get(label).copied());
        let ends: Vec<&Inst> =
            self.block(block).insts.iter().rev().take_while(|inst| self.is_terminator(inst)).take(3).collect();
        match *ends.as_slice() {
            [] => Some(Exits { taken: None, other: None, cond: None }),
            [last] if is_conditional(last) => {
                Some(Exits { taken: Some(to(last)?), other: None, cond: Some(last.clone()) })
            }
            [last] if is_branch(last) => Some(Exits { taken: Some(to(last)?), other: None, cond: None }),
            [last, before] if matches!(last, Inst::Branch { link: false, .. }) && is_conditional(before) => {
                Some(Exits { taken: Some(to(before)?), other: Some(to(last)?), cond: Some(before.clone()) })
            }
            _ => None,
        }
    }

    fn reverse_branch_condition(
        &self,
        cond: &Inst,
    ) -> Option<Inst> {
        let mut out = cond.clone();
        match &mut out {
            Inst::BranchCond { cond, .. } => *cond = cond.inverted(),
            Inst::CompareBranch { nonzero, .. } | Inst::TestBranch { nonzero, .. } => *nonzero = !*nonzero,
            _ => return None,
        }
        Some(out)
    }

    fn remove_branch(
        &mut self,
        block: usize,
    ) {
        while self.block(block).insts.last().is_some_and(is_branch) {
            let end = self.block(block).insts.len() - 1;
            self.truncate(block, end);
        }
    }

    fn insert_branch(
        &mut self,
        block: usize,
        taken: usize,
        other: Option<usize>,
        cond: Option<&Inst>,
    ) {
        let jump = |to: String| Inst::Branch { link: false, target: Target::Label(to) };
        let label = self.label(taken);
        let branch = match cond {
            Some(cond) => aimed(cond, &label),
            None => jump(label),
        };
        self.push(block, branch);
        if let Some(other) = other {
            let label = self.label(other);
            self.push(block, jump(label));
        }
    }

    fn split_block_at(
        &mut self,
        block: usize,
        at: usize,
    ) -> Option<usize> {
        let position = self.position[block];
        let origin = self.label(block);
        let label = (0..)
            .map(|number| format!("{origin}.t{number}"))
            .find(|label| !self.by_label.contains_key(label))
            .expect("a free label");
        let whole = &mut self.f.blocks[position];
        let tail = Lowered { label: label.clone(), insts: whole.insts.split_off(at), locs: whole.locs.split_off(at) };
        // The end of the block moved, and with it what its end does: the head
        // no longer ends in the call that never returns, and falls into the
        // tail.
        if let Some(at) = self.f.dead_ends.iter().position(|one| *one == origin) {
            self.f.dead_ends[at].clone_from(&label);
        }
        if tail.insts.iter().any(|inst| matches!(inst, Inst::BranchReg { link: false, .. })) {
            for (from, _) in self.f.indirect.iter_mut().filter(|(from, _)| *from == origin) {
                from.clone_from(&label);
            }
        }
        // The tail leaves by the ways the block did, as likely.
        if let Some(likelihood) = self.f.likelihood.as_deref_mut() {
            let ways: Vec<(String, u32)> = likelihood
                .iter()
                .filter(|((from, _), _)| *from == origin)
                .map(|((_, to), &odds)| (to.clone(), odds))
                .collect();
            for (to, odds) in ways {
                likelihood.insert((label.clone(), to), odds);
            }
        }
        self.f.blocks.insert(position + 1, tail);
        let id = self.succs.len();
        self.ids.insert(position + 1, id);
        self.position.push(0);
        for (at, &one) in self.ids.iter().enumerate().skip(position + 1) {
            self.position[one] = at;
        }
        self.succs.push(Vec::new());
        self.preds.push(Vec::new());
        self.by_label.insert(label, id);
        if let Some(header) = self.loops.get(&block).copied() {
            self.loops.insert(id, header);
        }
        // The tail takes the successors; the head falls into it.
        let out = std::mem::take(&mut self.succs[block]);
        for &next in &out {
            self.preds[next].retain(|&from| from != block);
        }
        self.set_successors(id, out);
        self.set_successors(block, vec![id]);
        Some(id)
    }

    fn replace_tail_with_branch_to(
        &mut self,
        block: usize,
        at: usize,
        dest: usize,
    ) {
        self.truncate(block, at);
        if self.layout_next(block) != Some(dest) {
            let label = self.label(dest);
            self.push(block, Inst::Branch { link: false, target: Target::Label(label) });
        }
        self.set_successors(block, vec![dest]);
    }

    fn loop_header(
        &self,
        block: usize,
    ) -> Option<usize> {
        self.loops.get(&block).copied()
    }

    /// The pin asks about loops only where it skips headers and other loops'
    /// predecessors, not of a pair.
    fn may_cross(
        &self,
        _one: usize,
        _other: usize,
    ) -> bool {
        true
    }

    fn after_placement(&self) -> bool {
        self.stage == Stage::Placed
    }

    fn tail_merge_size(&self) -> usize {
        self.min_size
    }
}
