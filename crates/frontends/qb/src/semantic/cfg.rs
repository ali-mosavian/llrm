//! The control-flow graph of a frontend [`Function`], for the dominator tree
//! of `llrm-mir`, which is written over a graph trait.
//!
//! Blocks are numbered by position. The tree's root is a block of its own,
//! before the function's entry and before every other block no branch enters: a
//! label may be entered from outside (an event, a RESUME), so what it reaches
//! is not dominated by the entry's blocks.

use std::collections::BTreeMap;

use llrm_mir::blocklist::BlockList;
use llrm_mir::cycleinfo::{CycleInfo, FlowGraph};
use llrm_mir::dense::IdSet;
use llrm_mir::domtree::{DomGraph, DomTree};
use llrm_mir::module::BlockId;

use super::Function;

pub(super) struct Cfg {
    numbers: BTreeMap<u32, BlockId>,
    /// The root, then the blocks in the function's order.
    nodes: Vec<BlockId>,
    /// By block number, the root's last.
    successors: Vec<Vec<BlockId>>,
    predecessors: Vec<Vec<BlockId>>,
}

impl Cfg {
    pub(super) fn of(function: &Function) -> Self {
        let targets = |block: &super::Block| block.terminator.as_ref().map_or_else(Vec::new, |one| one.targets.clone());
        Self::new(function.blocks.iter().map(|block| (block.id, targets(block))).collect())
    }

    /// The graph of `blocks`, each an id and the ids it branches to.
    fn new(blocks: Vec<(u32, Vec<u32>)>) -> Self {
        let root = BlockId(blocks.len() as u32);
        let numbers: BTreeMap<u32, BlockId> = blocks.iter().map(|one| one.0).zip((0..).map(BlockId)).collect();
        let mut successors: Vec<Vec<BlockId>> = blocks
            .iter()
            .map(|(_, targets)| targets.iter().filter_map(|target| numbers.get(target).copied()).collect())
            .collect();
        let entered: IdSet<BlockId> = successors.iter().flatten().copied().collect();
        successors.push((0..root.0).map(BlockId).filter(|one| one.0 == 0 || !entered.contains(one)).collect());
        let mut predecessors = vec![Vec::new(); successors.len()];
        for (from, to) in successors.iter().enumerate() {
            for one in to {
                predecessors[one.0 as usize].push(BlockId(from as u32));
            }
        }
        let nodes = std::iter::once(root).chain((0..root.0).map(BlockId)).collect();
        Self { numbers, nodes, successors, predecessors }
    }

    /// The number of the block the function names `id`.
    pub(super) fn number(
        &self,
        id: u32,
    ) -> BlockId {
        self.numbers[&id]
    }

    pub(super) fn dominators(&self) -> DomTree {
        let mut tree = DomTree::new();
        tree.recalculate(self);
        tree
    }

    /// The branches back to a block that dominates them: latch, header.
    pub(super) fn back_edges<'a>(
        &'a self,
        tree: &'a DomTree,
    ) -> impl Iterator<Item = (BlockId, BlockId)> + 'a {
        let edges =
            self.nodes.iter().flat_map(|&from| self.successors[from.0 as usize].iter().map(move |&to| (from, to)));
        edges.filter(|&(from, to)| tree.is_reachable(from) && tree.dominates(to, from))
    }

    /// The blocks that reach `latch` without passing `header`, and `header`.
    pub(super) fn natural_loop(
        &self,
        latch: BlockId,
        header: BlockId,
    ) -> IdSet<BlockId> {
        let mut seen = IdSet::from_iter([header]);
        let mut work = vec![latch];
        while let Some(block) = work.pop() {
            if seen.insert(block) {
                work.extend(&self.predecessors[block.0 as usize]);
            }
        }
        seen
    }

    /// The blocks a path leads from back to them, and those no path from the
    /// root reaches: each is on a cycle nothing enters, or after one.
    pub(super) fn repeated(&self) -> IdSet<BlockId> {
        let (cycles, tree) = (CycleInfo::compute(self), self.dominators());
        self.nodes
            .iter()
            .copied()
            .filter(|&block| cycles.get_cycle(block).is_valid() || !tree.is_reachable(block))
            .collect()
    }
}

impl FlowGraph for Cfg {}

impl DomGraph for Cfg {
    fn entry(&self) -> Option<BlockId> {
        self.nodes.first().copied()
    }

    fn max_number(&self) -> usize {
        self.nodes.len()
    }

    fn nodes(&self) -> &[BlockId] {
        &self.nodes
    }

    fn successors(
        &self,
        block: BlockId,
    ) -> BlockList {
        self.successors[block.0 as usize].as_slice().into()
    }

    fn predecessors(
        &self,
        block: BlockId,
    ) -> BlockList {
        self.predecessors[block.0 as usize].as_slice().into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The blocks a walk from `from` meets, `without` taken out of the graph.
    fn met(
        cfg: &Cfg,
        from: &[BlockId],
        without: Option<BlockId>,
    ) -> IdSet<BlockId> {
        let (mut seen, mut work) = (IdSet::new(), from.to_vec());
        while let Some(block) = work.pop() {
            if Some(block) != without && seen.insert(block) {
                work.extend(&cfg.successors[block.0 as usize]);
            }
        }
        seen
    }

    /// Dominance, loops and repeated blocks as their definitions give them, on
    /// graphs with dead blocks, cycles of two entries and blocks entered from
    /// outside, which a tree rooted at the function's entry would leave out.
    #[test]
    fn the_graph_answers_as_the_definitions_do_on_random_graphs() {
        let mut seed = 12345_u64;
        let mut next = |bound: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % bound
        };
        let mut outside = 0;
        for _ in 0..400 {
            let size = 1 + next(10);
            // Ids that are not positions.
            let blocks = (0..size)
                .map(|at| (3 * at as u32 + 1, (0..next(3)).map(|_| 3 * next(size) as u32 + 1).collect()))
                .collect();
            let cfg = Cfg::new(blocks);
            let (root, tree, repeated) = (cfg.nodes[0], cfg.dominators(), cfg.repeated());
            let live = met(&cfg, &[root], None);
            outside += usize::from(met(&cfg, &[cfg.number(1)], None).len() + 1 < live.len());
            for block in live.iter() {
                let after = met(&cfg, &cfg.successors[block.0 as usize], None);
                assert_eq!(repeated.contains(&block), after.contains(&block), "{block:?} of {:?}", cfg.successors);
                let past = met(&cfg, &[root], Some(block));
                for other in live.iter() {
                    let every = !past.contains(&other);
                    assert_eq!(tree.dominates(block, other), every, "{block:?}, {other:?} of {:?}", cfg.successors);
                }
            }
            for (latch, header) in cfg.back_edges(&tree) {
                let inside = cfg.natural_loop(latch, header);
                for block in live.iter() {
                    let reaches = block == header || met(&cfg, &[block], Some(header)).contains(&latch);
                    assert_eq!(inside.contains(&block), reaches, "{latch:?}, {header:?} of {:?}", cfg.successors);
                }
            }
        }
        assert!(outside > 50, "premise: {outside} graphs with a block entered from outside");
    }
}
