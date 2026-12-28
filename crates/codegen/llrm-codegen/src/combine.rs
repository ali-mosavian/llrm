//! `MachineCombiner`: a pair of instructions is replaced by a cheaper one
//! when that does not lengthen the critical path of its block. Translated
//! from
//! [MachineCombiner.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineCombiner.cpp)
//! (`combineInstructions`, `improvesCriticalPathLen`, `getDepth`,
//! `getLatency`, `insertDeleteInstructions`) and the depth half of
//! [MachineTraceMetrics.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineTraceMetrics.cpp).
//!
//! # How it works
//! The pass knows no instruction set. A target gives it, for the instructions
//! of one block, a [`Node`] each: the virtual registers it defines and reads,
//! its latency and, per read, how many cycles late the read happens
//! (`ReadAdvance`). It also gives, through [`CombinerIsa`], the patterns a
//! root instruction can start (`getMachineCombinerPatterns`) and the
//! replacement each makes (`genAlternativeCodeSequence`).
//!
//! Each instruction of the block is tried as a root, in order. A pattern's
//! replacement goes in when it is cheaper than what it replaces, the first
//! pattern that qualifies wins, and the walk goes on from the replacement's
//! first instruction. Cheaper means, in turn:
//! - a throughput pattern inside a loop: always;
//! - the block is optimized for size and the replacement is shorter: always;
//! - otherwise the new root's depth plus latency is no more than the old root's
//!   depth plus latency plus its slack (`improvesCriticalPathLen`), or strictly
//!   less where the pattern's objective is `MustReduceDepth`, and the target
//!   says the block's resource use does not grow (`preservesResourceLen`).
//!
//! The depth of an instruction is the largest, over the registers it reads
//! and that an earlier instruction of the block defines, of that definition's
//! depth plus the latency from the definition to the read. The slack of an
//! instruction is the block's critical path less its depth and height.
//!
//! The block is held in two parts, the instructions walked and those ahead.
//! Depths and definitions are kept for the first, the next read of a register
//! for the second, and a replacement changes only the entries of its own
//! instructions: the pin's `updateDepths`, which it turns to in a block of more
//! than 500. The slack needs the whole block, so it is worked out where a
//! replacement does not qualify without it, and again only after a change.
//!
//! ```text
//!   t = mul a, b   (3)        r = madd a, b, c   (3, c read 2 cycles late)
//!   r = add t, c   (1)   =>
//!   ready at 4 for c (arrives at 0)                ready at 3
//! ```
//!
//! DEVIATE MC-T1 (owner anyisa, exit: a trace over single-predecessor chains,
//! `MachineTraceMetrics`' min-instruction strategy): the trace is the block
//! alone, as the pin's `TS_Local`; a register made outside the block has depth
//! 0 and no latency. The pin's default strategy also follows predecessors.
//!
//! DEVIATE MC-S (owner anyisa, same exit): the slack is computed inside the
//! block; a value read after the block has height 0.
//!
//! # Example
//! The unit tests in `combine_tests.rs`: `a_multiply_feeding_an_add_is_fused`
//! and `a_fusion_that_lengthens_the_path_is_left`.
//!
//! # Runs
//! Before register allocation, on the target's own function body, at every
//! level above -O0, where the target has patterns.
//!
//! # See also
//! `backend::combiner`, the reassociation-only version i486 uses.

use rustc_hash::FxHashMap;

/// A virtual register, numbered by the target.
pub type Reg = u32;

/// One read of a register by an instruction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Use {
    pub reg: Reg,
    /// `ReadAdvance`: the cycles the read happens after the instruction
    /// issues; the operand latency is the definition's latency less this.
    pub advance: u32,
}

/// What the pass needs to know of one instruction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Node {
    pub defs: Vec<Reg>,
    pub uses: Vec<Use>,
    /// `computeInstrLatency`.
    pub latency: u32,
    /// `isTransientMI`: a copy that will be coalesced: its definition adds no
    /// latency to a read.
    pub transient: bool,
}

impl Node {
    pub fn new(
        defs: &[Reg],
        uses: &[Use],
        latency: u32,
    ) -> Self {
        Self { defs: defs.to_vec(), uses: uses.to_vec(), latency, transient: false }
    }
}

/// What a pattern asks of the cost rule (`CombinerObjective`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Objective {
    /// The new root may be as deep as the old one's with its slack.
    Default,
    /// The new root must be strictly shallower.
    MustReduceDepth,
}

/// The replacement a pattern makes: `genAlternativeCodeSequence`.
#[derive(Clone, Debug)]
pub struct Replacement<I> {
    /// The new instructions, in order; the last is the new root. They go in
    /// where the root was.
    pub inserted: Vec<I>,
    /// The places of the instructions that go: the root and earlier ones.
    pub deleted: Vec<usize>,
}

/// The target's side of the pass.
pub trait CombinerIsa {
    type Inst;
    type Pattern: Copy;

    fn node(
        &self,
        inst: &Self::Inst,
    ) -> Node;

    /// `getMachineCombinerPatterns`: the patterns the instruction at `root`,
    /// the last one walked, starts, best first.
    fn patterns(
        &self,
        walked: &Walked<Self::Inst>,
        root: usize,
    ) -> Vec<Self::Pattern>;

    /// `genAlternativeCodeSequence`: none where the pattern turns out not to
    /// apply (an immediate that needs more than one instruction).
    fn generate(
        &mut self,
        walked: &Walked<Self::Inst>,
        root: usize,
        pattern: Self::Pattern,
    ) -> Option<Replacement<Self::Inst>>;

    /// `getCombinerObjective`.
    fn objective(
        &self,
        _pattern: Self::Pattern,
    ) -> Objective {
        Objective::Default
    }

    /// `isThroughputPattern`.
    fn is_throughput(
        &self,
        _pattern: Self::Pattern,
    ) -> bool {
        false
    }

    /// `accumulateInstrSeqToRootLatency`: the latency of the whole inserted
    /// sequence, not only its root, is compared with the deleted one.
    fn accumulates_sequence_latency(
        &self,
        _root: usize,
    ) -> bool {
        true
    }

    /// `preservesResourceLen`: whether the block's use of the machine's
    /// units does not grow with the replacement.
    fn preserves_resources(
        &self,
        _inserted: &[Node],
        _deleted: &[Node],
    ) -> bool {
        true
    }
}

/// How the block is optimized.
#[derive(Clone, Copy, Debug, Default)]
pub struct Setting {
    /// `shouldOptimizeForSize`.
    pub optimize_for_size: bool,
    /// The block is in a loop (`MLI->getLoopFor`).
    pub in_loop: bool,
}

/// The latency from `def`'s result to the read `used` makes:
/// `computeOperandLatency`.
fn operand_latency(
    def: &Node,
    used: Use,
) -> u32 {
    if def.transient { 0 } else { def.latency.saturating_sub(used.advance) }
}

/// The places of each register's definitions, or of its reads, in the order
/// they were met.
type Places = FxHashMap<Reg, Vec<usize>>;

fn met(
    places: &mut Places,
    regs: impl Iterator<Item = Reg>,
    at: usize,
) {
    for reg in regs {
        let found = places.entry(reg).or_default();
        if found.last() != Some(&at) {
            found.push(at);
        }
    }
}

fn gone(
    places: &mut Places,
    regs: impl Iterator<Item = Reg>,
    at: usize,
) {
    for reg in regs {
        if let Some(found) = places.get_mut(&reg)
            && let Ok(index) = found.binary_search(&at)
        {
            found.remove(index);
        }
    }
}

/// The instructions the walk has passed, the root last. An instruction keeps
/// its place when one before it goes: the place is left empty.
pub struct Walked<I> {
    insts: Vec<Option<(I, Node)>>,
    depth: Vec<u32>,
    defs: Places,
}

impl<I> Walked<I> {
    /// The instruction at `at`, which has not gone.
    pub fn inst(
        &self,
        at: usize,
    ) -> &I {
        &self.entry(at).0
    }

    /// The place of the last definition of `reg` before `at`.
    pub fn definition_before(
        &self,
        reg: Reg,
        at: usize,
    ) -> Option<usize> {
        let found = self.defs.get(&reg)?;
        found[..found.partition_point(|place| *place < at)].last().copied()
    }

    /// Whether `reg` is defined strictly between `from` and `to`.
    pub fn defined_between(
        &self,
        reg: Reg,
        from: usize,
        to: usize,
    ) -> bool {
        self.definition_before(reg, to).is_some_and(|place| place > from)
    }

    fn entry(
        &self,
        at: usize,
    ) -> &(I, Node) {
        self.insts[at].as_ref().expect("an instruction the walk still holds")
    }

    fn node(
        &self,
        at: usize,
    ) -> &Node {
        &self.entry(at).1
    }

    /// The cycle the value `used` reads is ready: the depth and the operand
    /// latency of its definition before `at`, 0 where the block has none.
    fn ready(
        &self,
        used: Use,
        at: usize,
    ) -> u32 {
        self.definition_before(used.reg, at).map_or(0, |def| self.depth[def] + operand_latency(self.node(def), used))
    }

    fn push(
        &mut self,
        (inst, node): (I, Node),
    ) {
        let at = self.insts.len();
        self.depth.push(node.uses.iter().map(|&used| self.ready(used, at)).max().unwrap_or(0));
        met(&mut self.defs, node.defs.iter().copied(), at);
        self.insts.push(Some((inst, node)));
    }

    fn remove(
        &mut self,
        at: usize,
    ) {
        let (_, node) = self.insts[at].take().expect("an instruction goes once");
        gone(&mut self.defs, node.defs.iter().copied(), at);
    }
}

/// The instructions the walk has not reached, the next one last: a place holds
/// until the instruction is reached.
struct Ahead<I> {
    insts: Vec<(I, Node)>,
    reads: Places,
}

impl<I> Ahead<I> {
    fn push(
        &mut self,
        inst: I,
        node: Node,
    ) {
        met(&mut self.reads, node.uses.iter().map(|used| used.reg), self.insts.len());
        self.insts.push((inst, node));
    }

    fn pop(&mut self) -> Option<(I, Node)> {
        let (inst, node) = self.insts.pop()?;
        gone(&mut self.reads, node.uses.iter().map(|used| used.reg), self.insts.len());
        Some((inst, node))
    }

    /// The next read of `reg`.
    fn next_read(
        &self,
        reg: Reg,
    ) -> Option<Use> {
        let at = *self.reads.get(&reg)?.last()?;
        self.insts[at].1.uses.iter().find(|used| used.reg == reg).copied()
    }
}

/// `getInstrSlack` of each instruction, by the place it has or will have when
/// the walk reaches it with no change on the way: how many cycles it can be
/// late without lengthening the block's critical path.
fn slacks<I>(
    walked: &Walked<I>,
    ahead: &Ahead<I>,
) -> Vec<u32> {
    let nodes: Vec<Option<&Node>> = walked
        .insts
        .iter()
        .map(|one| one.as_ref().map(|(_, node)| node))
        .chain(ahead.insts.iter().rev().map(|(_, node)| Some(node)))
        .collect();
    let mut last_def: FxHashMap<Reg, usize> = FxHashMap::default();
    let mut depth = vec![0u32; nodes.len()];
    let mut users: Vec<Vec<(usize, u32)>> = vec![Vec::new(); nodes.len()];
    for (at, node) in nodes.iter().enumerate() {
        let Some(node) = node else { continue };
        for &used in &node.uses {
            if let Some(&def) = last_def.get(&used.reg) {
                let latency = nodes[def].map_or(0, |def| operand_latency(def, used));
                depth[at] = depth[at].max(depth[def] + latency);
                users[def].push((at, latency));
            }
        }
        last_def.extend(node.defs.iter().map(|&reg| (reg, at)));
    }
    let mut height = vec![0u32; nodes.len()];
    for at in (0..nodes.len()).rev() {
        height[at] = users[at].iter().map(|&(user, latency)| height[user] + latency).max().unwrap_or(0);
    }
    let length: Vec<u32> = depth.iter().zip(&height).map(|(depth, height)| depth + height).collect();
    let critical = length.iter().copied().max().unwrap_or(0);
    length.iter().map(|one| critical - one).collect()
}

/// `getDepth`: the depth of the last inserted instruction, whose reads may be
/// of registers an earlier inserted one defines.
fn new_root_depth<I>(
    walked: &Walked<I>,
    root: usize,
    inserted: &[Node],
) -> u32 {
    let mut depths: Vec<u32> = Vec::with_capacity(inserted.len());
    for (index, node) in inserted.iter().enumerate() {
        let ready = |&used: &Use| {
            let within = inserted[..index].iter().rposition(|earlier| earlier.defs.contains(&used.reg));
            within.map_or_else(|| walked.ready(used, root), |def| depths[def] + operand_latency(&inserted[def], used))
        };
        let depth = node.uses.iter().map(ready).max().unwrap_or(0);
        depths.push(depth);
    }
    depths.last().copied().unwrap_or(0)
}

/// `getLatency`: the new root's latency, from the first read of its result in
/// the block after the root, else its own.
fn new_root_latency<I>(
    ahead: &Ahead<I>,
    new_root: &Node,
) -> u32 {
    let read = |def: &Reg| ahead.next_read(*def).map_or(new_root.latency, |used| operand_latency(new_root, used));
    new_root.defs.iter().map(read).max().unwrap_or(0)
}

/// `combineInstructions`: the block with its replacements made, and whether
/// there were any.
pub fn combined<I: CombinerIsa>(
    isa: &mut I,
    block: Vec<I::Inst>,
    setting: Setting,
) -> (Vec<I::Inst>, bool) {
    let mut ahead = Ahead { insts: Vec::with_capacity(block.len()), reads: Places::default() };
    for inst in block.into_iter().rev() {
        let node = isa.node(&inst);
        ahead.push(inst, node);
    }
    let mut walked = Walked { insts: Vec::new(), depth: Vec::new(), defs: Places::default() };
    // `slacks`, made when a pattern first needs them and again after a
    // replacement.
    let mut slack: Option<Vec<u32>> = None;
    let mut changed = false;
    while let Some(next) = ahead.pop() {
        let root = walked.insts.len();
        walked.push(next);
        for pattern in isa.patterns(&walked, root) {
            let Some(replacement) = isa.generate(&walked, root, pattern) else { continue };
            if replacement.inserted.is_empty() {
                continue;
            }
            let inserted: Vec<Node> = replacement.inserted.iter().map(|inst| isa.node(inst)).collect();
            let removed: Vec<Node> = replacement.deleted.iter().map(|&at| walked.node(at).clone()).collect();
            let shorter = setting.optimize_for_size && inserted.len() < removed.len();
            let accepted = (setting.in_loop && isa.is_throughput(pattern))
                || shorter
                || (improves_critical_path(isa, &walked, &ahead, &mut slack, root, pattern, &inserted, &removed)
                    && isa.preserves_resources(&inserted, &removed));
            if !accepted {
                continue;
            }
            for &at in &replacement.deleted {
                walked.remove(at);
            }
            // The new instructions may start a pattern themselves.
            for (inst, node) in replacement.inserted.into_iter().zip(inserted).rev() {
                ahead.push(inst, node);
            }
            slack = None;
            changed = true;
            break;
        }
    }
    (walked.insts.into_iter().flatten().map(|(inst, _)| inst).collect(), changed)
}

/// `improvesCriticalPathLen`.
#[allow(clippy::too_many_arguments)]
fn improves_critical_path<I: CombinerIsa>(
    isa: &I,
    walked: &Walked<I::Inst>,
    ahead: &Ahead<I::Inst>,
    slack: &mut Option<Vec<u32>>,
    root: usize,
    pattern: I::Pattern,
    inserted: &[Node],
    removed: &[Node],
) -> bool {
    let new_depth = new_root_depth(walked, root, inserted);
    let old_depth = walked.depth[root];
    if isa.objective(pattern) == Objective::MustReduceDepth {
        return new_depth < old_depth;
    }
    let (last, before) = inserted.split_last().expect("a replacement inserts an instruction");
    let total = |nodes: &[Node]| nodes.iter().map(|node| node.latency).sum::<u32>();
    let (new_latency, old_latency) = if isa.accumulates_sequence_latency(root) {
        (total(before) + new_root_latency(ahead, last), total(removed))
    } else {
        (last.latency, walked.node(root).latency)
    };
    let (new, old) = (new_depth + new_latency, old_depth + old_latency);
    new <= old || new <= old + slack.get_or_insert_with(|| slacks(walked, ahead))[root]
}

#[cfg(test)]
#[path = "combine_tests.rs"]
mod tests;
