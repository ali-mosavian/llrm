//! A chain of one integer operation rebuilt so the operand that arrives last
//! joins last: LLVM's `MachineCombiner`
//! ([MachineCombiner.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineCombiner.cpp))
//! with the generic reassociation patterns of `TargetInstrInfo`, the only ones
//! i486 has.
//!
//! # How it works
//! Each block is walked in order. An instruction is a root when it is
//! `add`, `and`, `or`, `xor` or `imul` on two registers
//! (`X86InstrInfo::isAssociativeAndCommutative`) with no live flags, and one
//! of its operands is the result of the same operation (`prev`) that this
//! root alone reads, also with no live flags, defined in the block
//! (`getMachineCombinerPatterns`, `isReassociationCandidate`,
//! `hasReassociableSibling`, `hasReassociableOperands`). With
//! `B = A op X` and `C = B op Y` the four patterns (`REASSOC_AX_BY`,
//! `XA_BY`, `AX_YB`, `XA_YB`) say which of `prev`'s operands is `A`; the
//! alternative is `N = X op Y`, `C = A op N` (`reassociateOps`,
//! `mustSwapOperands` for the operand order), both placed where the root was.
//! It replaces the pair when the depth of the new root is smaller than the old
//! root's (`improvesCriticalPathLen`, `MustReduceDepth`). A value's depth is
//! the largest `depth + latency` over the values its definition reads
//! (`getDepth`). A copy takes 0 cycles. A CPU whose pin model states
//! latencies (x86-64: SandyBridge) takes its `[latency]` rows, `imul` 3 and
//! a load 5; the others take `defaultDefLatency`, a load 4 and anything else 1
//! (i486 has no model).
//!
//! ```text
//!   t1 = a + load        n  = a + b
//!   t2 = t1 + b    ==>   t2 = n + load     (the load, 4 cycles, joins last)
//! ```
//!
//! # Example
//! The unit tests `a_chain_whose_last_operand_arrives_late_is_rebuilt` and
//! `an_intermediate_two_instructions_read_stays`.
//!
//! # Runs
//! On SSA, after `leaopt` and before `phielim` (the pin's `addILPOpts`, after
//! `MachineSink`), at every -O level but -O0.
//!
//! # Limits
//! `preservesResourceLen` is true at once (no scheduling model), and
//! `reduceRegisterPressure` and the throughput and accumulator patterns are
//! not X86's.
//!
//! DEVIATE COMBINER-OS-TRIAL (owner x86, exit 2027-03-10, row
//! COMBINER-OS-TRIAL): at -Os a pattern is taken only where it inserts fewer
//! instructions than it deletes, for every pattern on every target: none
//! shrinks, so none is made. The pin falls back to the critical path there,
//! which grew x86_64 -Os code (div8_os +7 B) through the allocator's luck with
//! the new order. A module with a chain so left is assembled again, taking only
//! the functions that can change, with the rule lifted, and the smaller kept
//! (`driver::trial`). Measured: -26 B on the 230-EXE gate, -5 B on the QB
//! worse-sum; compile cost +0.50% over the QB modules at m64 -Os, +0.80% on
//! comp.c (bar +1.0%, `test_combiner_trial_cost`). Exit: re-measure at every
//! pin move and on 2026-12-31; closes when the pin's combiner is within 0 B on
//! the 230-EXE gate, or the aggregate cost passes +1.0%. The pin's allocator
//! order (row COMBINER-MC-OS-RA) would replace it.
//!
//! DEVIATE MC1 (owner anyisa, exit 2027-03-24, checked 2026-12-24): the trace
//! is the block alone. `MachineTraceMetrics`
//! ([updatePhysDepsDownwards](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineTraceMetrics.cpp#L745))
//! also follows predecessors and every physical register; here only the stack
//! pointer around calls does, as a chain of `CALL_FRAME_LATENCY` per call, so
//! two calls arrive in order (still O(n)). A value made outside the block has
//! depth 0 and the latency of its definition. Calls at depth 0, as the pin,
//! measured +233 B net (23 cells; x86 O2, Os). Exit: a trace analysis on LIR.
//!
//! DEVIATE MC3 (owner anyisa, exit 2027-03-24, checked 2026-12-24, card
//! docs/working/deviation-card-x87-structural-2026-12-24.md): reads of a value
//! are counted from the operands and phis of the body (`hasOneNonDBGUse`), and
//! a value's one definition is found in a table made once, not
//! `MachineRegisterInfo`'s use-def chains. No kill flags exist in LIR, so none
//! are carried over, and the new instructions copy the old ones' fields except
//! the operands.

use std::cell::Cell;
use std::sync::Arc;

use llrm_lir::registers::Regs;

use crate::backend::cpu::Profile;
use crate::backend::precse::{flags_read_after, sets_flags};
use crate::model::ir::{Held, Loc, Operation, Semantics};
use crate::model::lir::{Block, Insn, LirBody};
use crate::model::passes::LIRTransform;
use crate::support::hash::{HashMap, HashSet};

/// The phase, with the CPU whose latencies it reads.
pub struct MachineCombiner<'a> {
    pub cpu: &'a Profile,
}

impl LIRTransform for MachineCombiner<'_> {
    fn class_name(&self) -> &'static str {
        "MachineCombiner"
    }

    fn name(&self) -> &str {
        "combiner"
    }

    fn transform(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, String> {
        Ok(combined(body, self.cpu))
    }
}

/// The four `MachineCombinerPattern::REASSOC_*`: which operand of `prev` is
/// `A`, and which operand of the root `prev` is.
#[derive(Clone, Copy)]
enum Pattern {
    AxBy,
    XaBy,
    AxYb,
    XaYb,
}

impl Pattern {
    /// Whether `prev` is the root's second operand (`OperandIndices[0]`).
    fn commuted(self) -> bool {
        matches!(self, Pattern::AxYb | Pattern::XaYb)
    }

    /// Whether `A` is `prev`'s second operand (`OperandIndices[1]`).
    fn a_second(self) -> bool {
        matches!(self, Pattern::XaBy | Pattern::XaYb)
    }

    /// `mustSwapOperands`: the root's and the new `prev`'s operand orders.
    fn swaps(self) -> (bool, bool) {
        match self {
            Pattern::AxBy => (false, false),
            Pattern::XaBy => (true, false),
            Pattern::AxYb | Pattern::XaYb => (true, true),
        }
    }
}

/// `TargetInstrInfo::getMachineCombinerPatterns`'s order for one root.
fn patterns(commuted: bool) -> [Pattern; 2] {
    if commuted { [Pattern::AxYb, Pattern::XaYb] } else { [Pattern::AxBy, Pattern::XaBy] }
}

/// What the pass knows of the body before it rebuilds a block.
struct Facts {
    /// Reads of each value (`hasOneNonDBGUse`).
    reads: HashMap<u32, u32>,
    /// The latency of the instruction defining each value.
    latency: HashMap<u32, u32>,
    /// Values some instruction or phi defines.
    defined: HashSet<u32>,
    regs: Regs,
    bits: u32,
}

/// `TargetSchedModel::computeInstrLatency`: a copy is transient (0); with
/// the pin's model for the CPU, its latency row (x86-64: SandyBridge, `imul`
/// 3, a load 5); without one, `defaultDefLatency`: a load takes `LoadLatency`
/// (4), the rest 1.
fn latency_of(
    one: &Insn,
    cpu: &Profile,
) -> u32 {
    let Some(what) = &one.what else { return 1 };
    if what.op == Operation::Move && matches!(what.sources.as_slice(), [Loc::Held(_)]) {
        return 0;
    }
    if cpu.instr_sched_model {
        return u32::try_from(crate::backend::formlatency::latency_of(one, cpu)).unwrap_or(1);
    }
    if one.may_load() || one.names_a_cell() { 4 } else { 1 }
}

/// The values an instruction's operands read: its sources, and the address
/// of a destination that is memory.
fn read_by(what: &Semantics) -> impl Iterator<Item = u32> + '_ {
    let addresses = what.dests.iter().filter(|place| matches!(place, Loc::Mem(_)));
    what.sources.iter().chain(addresses).flat_map(|place| llrm_lir::values(place).into_iter().map(|held| held.value))
}

/// How often `one` reads `value`.
fn names(
    one: &Insn,
    value: u32,
) -> u32 {
    let operands = one.what.as_ref().map_or(0, |what| read_by(what).filter(|&read| read == value).count() as u32);
    let listed = one.uses.iter().filter(|&&used| used == value).count() as u32;
    let required = one.requires.iter().filter(|(held, _)| held.value == value).count() as u32;
    operands.max(listed).max(required)
}

thread_local! {
    static FACTS_MADE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times this thread has tabled a body's read counts and latencies,
/// for a test that a body with no chain to rebuild tables none.
pub fn facts_made() -> usize {
    FACTS_MADE.with(std::cell::Cell::get)
}

impl Facts {
    fn of(
        body: &LirBody,
        cpu: &Profile,
    ) -> Self {
        FACTS_MADE.with(|made| made.set(made.get() + 1));
        let mut reads: HashMap<u32, u32> = HashMap::default();
        let mut latency = HashMap::default();
        let mut defined = HashSet::default();
        for block in &body.blocks {
            for phi in block.phis.iter() {
                defined.insert(phi.result);
                latency.insert(phi.result, 0);
                for &(_, value) in &phi.incoming {
                    *reads.entry(value).or_default() += 1;
                }
            }
            for one in block.insns.iter() {
                let mut seen: Vec<u32> = one.uses.clone();
                seen.extend(one.what.iter().flat_map(read_by));
                seen.extend(one.requires.iter().map(|(held, _)| held.value));
                seen.sort_unstable();
                seen.dedup();
                for value in seen {
                    *reads.entry(value).or_default() += names(one, value);
                }
                for &value in &one.defines {
                    defined.insert(value);
                    latency.insert(value, latency_of(one, cpu));
                }
            }
        }
        Facts { reads, latency, defined, regs: body.regs(), bits: body.bits }
    }
}

/// One side of a reassociable instruction: `(width, left, right)`.
fn operands(one: &Insn) -> Option<(u32, Held, Held)> {
    let what = one.what.as_ref()?;
    let associative = match what.op {
        Operation::Binary => matches!(what.name.as_deref(), Some("add" | "and" | "or" | "xor")),
        Operation::Multiply => what.name.as_deref() == Some("imul"),
        _ => false,
    };
    let ([Loc::Held(dest)], [Loc::Held(left), Loc::Held(right)]) = (&what.dests[..], &what.sources[..]) else {
        return None;
    };
    let plain = associative
        && what.target.is_none()
        && !what.indirect
        && one.defines == [dest.value]
        && left.width == dest.width
        && right.width == dest.width
        && one.call.is_none()
        && one.group.is_none()
        && !one.volatile()
        && !one.spill_reload
        && !one.spill_store
        && one.clobbers_high.is_empty()
        && one.requires.is_empty()
        && one.delivers.is_empty()
        && one.spread.is_empty();
    plain.then_some((dest.width, *left, *right))
}

/// The block being combined: its instructions before the walk, with a gap where
/// a rebuilt one stood, and what defines each value so far.
#[derive(Default)]
struct Made {
    insns: Vec<Option<Arc<Insn>>>,
    /// `getUniqueVRegDef` in the block: a place in `insns`, none for a phi.
    defined: HashMap<u32, Option<usize>>,
}

impl Made {
    fn push(
        &mut self,
        one: Arc<Insn>,
    ) {
        self.defined.extend(one.defines.iter().map(|&value| (value, Some(self.insns.len()))));
        self.insns.push(Some(one));
    }

    fn definition(
        &self,
        value: u32,
    ) -> Option<(usize, &Arc<Insn>)> {
        #[cfg(test)]
        LOOKED.set(LOOKED.get() + 1);
        let at = (*self.defined.get(&value)?)?;
        Some((at, self.insns[at].as_ref()?))
    }
}

/// `X86InstrInfo::hasReassociableOperands`: the flags `one` sets are dead in
/// what is `after` it (their live ranges could not be moved), and both operands
/// are values with a definition, one of them in this block.
fn reassociable<'a>(
    facts: &Facts,
    made: &Made,
    one: &Insn,
    after: impl IntoIterator<Item = &'a Arc<Insn>>,
) -> Option<(u32, Held, Held)> {
    let (width, left, right) = operands(one)?;
    if !facts.defined.contains(&left.value) || !facts.defined.contains(&right.value) {
        return None;
    }
    if !made.defined.contains_key(&left.value) && !made.defined.contains_key(&right.value) {
        return None;
    }
    let dead = !sets_flags(facts.regs, facts.bits, one) || !flags_read_after(facts.regs, facts.bits, one, after);
    dead.then_some((width, left, right))
}

/// `depth + latency` of `value` as an operand: its definition's depth where it
/// is in this block, 0 elsewhere (MC1), plus its definition's latency.
fn arrives(
    facts: &Facts,
    depth: &HashMap<u32, u32>,
    value: u32,
) -> u32 {
    depth.get(&value).copied().unwrap_or(0) + facts.latency.get(&value).copied().unwrap_or(0)
}

/// `getDepth`, for one instruction reading `values`.
fn depth_of(
    facts: &Facts,
    depth: &HashMap<u32, u32>,
    values: &[u32],
) -> u32 {
    values.iter().map(|&value| arrives(facts, depth, value)).max().unwrap_or(0)
}

/// The two instructions the pattern makes from `prev` and `root`.
struct Rebuilt {
    inner: Insn,
    outer: Insn,
    /// Depth of the new root.
    depth: u32,
    /// Depth of the new inner instruction.
    inner_depth: u32,
}

/// `TargetInstrInfo::reassociateOps` with `getReassociateOperandIndices`, and
/// `improvesCriticalPathLen` for `MustReduceDepth`: the rebuilt pair where the
/// new root is shallower than the old one.
#[allow(clippy::too_many_arguments)]
fn rebuilt(
    facts: &Facts,
    depth: &HashMap<u32, u32>,
    prev: &Insn,
    root: &Insn,
    pattern: Pattern,
    new_value: u32,
    old_depth: u32,
) -> Option<Rebuilt> {
    let (width, prev_left, prev_right) = operands(prev)?;
    let (_, root_left, root_right) = operands(root)?;
    let (a, x) = if pattern.a_second() { (prev_right, prev_left) } else { (prev_left, prev_right) };
    let y = if pattern.commuted() { root_left } else { root_right };
    let (swap_root, swap_prev) = pattern.swaps();
    let (first, second) = if swap_prev { (y, x) } else { (x, y) };
    let fresh = Held { value: new_value, width, offset: 0 };
    let inner_depth = depth_of(facts, depth, &[first.value, second.value]);
    // The new inner instruction is a register operation: latency 1.
    let depth_of_root = arrives(facts, depth, a.value).max(inner_depth + 1);
    if depth_of_root >= old_depth {
        return None;
    }
    let dest = |one: &Insn| match one.what.as_ref().map(|what| &what.dests[..]) {
        Some([Loc::Held(held)]) => *held,
        _ => unreachable!("an operand-checked instruction has one register destination"),
    };
    let make = |one: &Insn, dest: Held, left: Held, right: Held| {
        let what = one.what.as_ref().expect("checked");
        let mut uses = vec![left.value, right.value];
        if one.uses.len() != 2 {
            uses.dedup();
        }
        Insn {
            what: Some(Semantics {
                dests: vec![Loc::Held(dest)],
                sources: vec![Loc::Held(left), Loc::Held(right)],
                ..what.clone()
            }),
            defines: vec![dest.value],
            uses,
            ..one.clone()
        }
    };
    let inner = make(prev, fresh, first, second);
    let (left, right) = if swap_root { (fresh, a) } else { (a, fresh) };
    let outer = make(root, dest(root), left, right);
    Some(Rebuilt { inner, outer, depth: depth_of_root, inner_depth })
}

/// `MachineCombinerImpl::combineInstructions` for one block: the block's
/// instructions with every profitable reassociation made, or None.
fn combine_block(
    facts: &mut Facts,
    block: &Block,
    next: &mut u32,
    like: &mut Vec<(u32, u32)>,
) -> Option<Vec<Arc<Insn>>> {
    // `hasReassociableSibling` looks for the operand's definition in the
    // block: one with no associative operation reading another's result has
    // nothing to rebuild, and its instructions are not copied.
    let mut produced: HashSet<u32> = HashSet::default();
    let chain = block
        .insns
        .iter()
        .any(
            |one| {
                let Some((_, left, right)) = operands(one) else { return false };
                let reads = produced.contains(&left.value) || produced.contains(&right.value);
                produced.extend(one.defines.iter().copied());
                reads
            },
        );
    if !chain {
        return None;
    }
    let mut made = Made::default();
    made.defined.extend(block.phis.iter().map(|phi| (phi.result, None)));
    // Depth of the instruction defining each value of the block made so far.
    let mut depth: HashMap<u32, u32> = HashMap::default();
    // Where the stack pointer's last call-frame definition is ready.
    let mut frame = 0u32;
    let mut changed = false;
    for (at, root) in block.insns.iter().enumerate() {
        let after = &block.insns[at + 1..];
        let found = 'found: {
            let Some((_, left, right)) = reassociable(facts, &made, root, after) else { break 'found None };
            let old_depth = depth_of(facts, &depth, &[left.value, right.value]);
            // `hasReassociableSibling`: `prev` is the first operand's
            // definition, or the second's where only that one is the root's
            // operation.
            let defined_by = |held: Held| made.definition(held.value).filter(|(_, one)| same_operation(one, root));
            let (place, prev, commuted) = match (defined_by(left), defined_by(right)) {
                (Some((place, prev)), _) => (place, prev, false),
                (None, Some((place, prev))) => (place, prev, true),
                (None, None) => break 'found None,
            };
            let prev_value = if commuted { right.value } else { left.value };
            if facts.reads.get(&prev_value) != Some(&1) {
                break 'found None;
            }
            let between = made.insns[place + 1..].iter().flatten();
            if reassociable(facts, &made, prev, between.chain(&block.insns[at..])).is_none() {
                break 'found None;
            }
            patterns(commuted)
                .into_iter()
                .find_map(|pattern| rebuilt(facts, &depth, prev, root, pattern, *next, old_depth))
                .map(|pair| (place, pair))
        };
        let Some((place, pair)) = found else {
            let mut new_depth = depth_of(facts, &depth, &root.uses);
            if root.call.is_some() {
                new_depth = new_depth.max(frame);
                frame = new_depth + CALL_FRAME_LATENCY;
            }
            depth.extend(root.defines.iter().map(|&value| (value, new_depth)));
            made.push(Arc::clone(root));
            continue;
        };
        let new_value = *next;
        *next += 1;
        let root_value = root.defines[0];
        like.push((new_value, root_value));
        facts.defined.insert(new_value);
        facts.latency.insert(new_value, 1);
        facts.reads.insert(new_value, 1);
        depth.insert(new_value, pair.inner_depth);
        depth.insert(root_value, pair.depth);
        made.insns[place] = None;
        made.push(Arc::new(pair.inner));
        made.push(Arc::new(pair.outer));
        changed = true;
    }
    changed.then(|| made.insns.into_iter().flatten().collect())
}

/// At -Os a pattern is taken only where it inserts fewer instructions than it
/// deletes (`InsInstrs.size() < DelInstrs.size()`); the pin's critical-path
/// fallback there grew -Os code. A module with a chain so left is assembled
/// again with the rule lifted and the smaller kept (`driver::trial`).
fn taken_at_size(
    inserted: usize,
    deleted: usize,
) -> bool {
    inserted < deleted
}

thread_local! {
    /// Whether `combined` left a chain alone at -Os for its size rule since
    /// `left_at_size` last said.
    static LEFT: Cell<bool> = const { Cell::new(false) };
    /// Whether the size rule is lifted: the -Os trial's other compile.
    static REBUILD: Cell<bool> = const { Cell::new(false) };
}

/// Whether a body had a chain `combined` left alone at -Os since this was last
/// asked: the function the -Os trial compiles again with the rule lifted
/// (`assemble::machined`).
pub fn left_at_size() -> bool {
    LEFT.with(|left| left.replace(false))
}

/// Whether COMBINER-OS-TRIAL is off (`LLRM_NO_COMBINER_TRIAL=1`): -Os leaves
/// every chain, and the combiner does not look at what it left.
pub fn trial_off() -> bool {
    llrm_support::env_flag!("LLRM_NO_COMBINER_TRIAL")
}

/// Note that a function was left a chain: the module's own, once its functions
/// are made.
pub fn note_left() {
    LEFT.with(|left| left.set(true));
}

/// Whether the -Os size rule is lifted, not logged.
pub fn rule_lifted() -> bool {
    REBUILD.with(Cell::get)
}

fn rule_lifted_noted() -> bool {
    let lifted = rule_lifted();
    crate::backend::reads::note(|| crate::backend::reads::Read::ChainRule(lifted));
    lifted
}

/// Run `route` with the -Os size rule lifted or not.
pub fn rebuilding<T>(
    on: bool,
    route: impl FnOnce() -> T,
) -> T {
    let before = REBUILD.with(|one| one.replace(on));
    let made = route();
    REBUILD.with(|one| one.set(before));
    made
}

/// Every pattern rebuilds `prev` and the root as two new instructions.
const REASSOC_INSERTS: usize = 2;
const REASSOC_DELETES: usize = 2;

/// Frame setup, the call and frame teardown: each reads and writes the stack
/// pointer, one cycle apiece.
const CALL_FRAME_LATENCY: u32 = 3;

#[cfg(test)]
thread_local! {
    /// Instructions looked at for an operand's definition.
    static LOOKED: Cell<usize> = const { Cell::new(0) };
}

/// `areOpcodesEqualOrInverse` and the same width: the same instruction form.
fn same_operation(
    one: &Insn,
    other: &Insn,
) -> bool {
    match (operands(one), one.what.as_ref(), operands(other), other.what.as_ref()) {
        (Some((width, ..)), Some(left), Some((other_width, ..)), Some(right)) => {
            width == other_width && left.op == right.op && left.name == right.name
        }
        _ => false,
    }
}

/// Whether an associative operation of `body` reads the result of another: the
/// shape a reassociation starts from. The pin finds a root from the use lists
/// it keeps; here the read counts and latencies are tabled only for a body that
/// has one (the table was 1.7 M of d_faces -O2's compile, 0.47 M in the pin).
fn has_chain(body: &LirBody) -> bool {
    let mut produced: HashSet<u32> = HashSet::default();
    for block in &body.blocks {
        for one in block.insns.iter() {
            let Some((_, left, right)) = operands(one) else { continue };
            if produced.contains(&left.value) || produced.contains(&right.value) {
                return true;
            }
            produced.extend(one.defines.iter().copied());
        }
    }
    false
}

/// `MachineCombiner::runOnMachineFunction`.
pub fn combined(
    body: LirBody,
    cpu: &Profile,
) -> LirBody {
    // The pin falls back to the critical path at -Os
    // (MachineCombiner.cpp#L670).
    if !has_chain(&body) {
        return body;
    }
    let left_alone = cpu.size && !taken_at_size(REASSOC_INSERTS, REASSOC_DELETES) && !rule_lifted_noted();
    if left_alone && trial_off() {
        return body;
    }
    let mut facts = Facts::of(&body, cpu);
    let mut next = body.next_value();
    let mut like: Vec<(u32, u32)> = Vec::new();
    let found: Vec<Option<Vec<Arc<Insn>>>> =
        body.blocks.iter().map(|block| combine_block(&mut facts, block, &mut next, &mut like)).collect();
    if found.iter().all(Option::is_none) {
        return body;
    }
    // A rebuild the size rule refused, found: only a body it would change is
    // one the trial has anything to make again for.
    if left_alone {
        LEFT.with(|left| left.set(true));
        return body;
    }
    let blocks: Vec<Block> = body
        .blocks
        .iter()
        .zip(found)
        .map(|(block, insns)| match insns {
            Some(insns) => block.with_insns(insns),
            None => block.clone(),
        })
        .collect();
    let mut out = body.with_blocks(blocks);
    let table = Arc::make_mut(&mut out.class_like);
    for (value, old) in like {
        table.insert(value, old);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ir::{Imm, Mem};
    use crate::model::lir::LirBlock;
    use crate::support::hash::IndexMap;

    fn held(value: u32) -> Loc {
        Loc::Held(Held { value, width: 4, offset: 0 })
    }

    /// The pass on the 486, whose pin model states no latencies.
    fn combined(body: LirBody) -> LirBody {
        super::combined(body, &Profile::new(&llrm_x86_m32::M32, "486", 1, true, 1, 0))
    }

    fn insn(
        at: i64,
        op: Operation,
        name: &str,
        dests: Vec<Loc>,
        sources: Vec<Loc>,
        defines: Vec<u32>,
        uses: Vec<u32>,
    ) -> Arc<Insn> {
        let what = Semantics { name: Some(name.into()), dests, sources, ..Semantics::new(op) };
        Arc::new(Insn::new(at, Some((at, at + 1)), Some(what), defines, uses))
    }

    /// `value := constant`.
    fn constant(value: u32) -> Arc<Insn> {
        let source = Loc::Imm(Imm { value: i64::from(value) * 7, width: 4, address: None });
        insn(i64::from(value), Operation::Move, "mov", vec![held(value)], vec![source], vec![value], vec![])
    }

    /// `value := [base]`: a load, four cycles.
    fn load(
        value: u32,
        base: u32,
    ) -> Arc<Insn> {
        let cell = Mem { base: Some(Held { value: base, width: 4, offset: 0 }), ..Mem::new(None, 4) };
        insn(i64::from(value), Operation::Move, "mov", vec![held(value)], vec![Loc::Mem(cell)], vec![value], vec![base])
    }

    /// `value := left name right`.
    fn binary(
        name: &str,
        value: u32,
        left: u32,
        right: u32,
    ) -> Arc<Insn> {
        let op = if name == "imul" { Operation::Multiply } else { Operation::Binary };
        insn(
            i64::from(value),
            op,
            name,
            vec![held(value)],
            vec![held(left), held(right)],
            vec![value],
            vec![left, right],
        )
    }

    /// `value := source`: a copy, which leaves the flags alone.
    fn copy(
        value: u32,
        source: u32,
    ) -> Arc<Insn> {
        insn(i64::from(value), Operation::Move, "mov", vec![held(value)], vec![held(source)], vec![value], vec![source])
    }

    fn body(insns: Vec<Arc<Insn>>) -> LirBody {
        LirBody::new("combiner", 0, vec![LirBlock::new(0, insns).into()], IndexMap::default(), IndexMap::default())
    }

    /// The leaves 1..=4 and a load `9` (4 cycles) of `1`, ahead of `chain`.
    fn with_leaves(chain: Vec<Arc<Insn>>) -> LirBody {
        let mut insns = vec![constant(1), constant(2), constant(3), constant(4), load(9, 1)];
        insns.extend(chain);
        insns.push(copy(50, 4));
        body(insns)
    }

    fn result(body: &LirBody) -> Vec<Arc<Insn>> {
        body.blocks[0].insns.iter().cloned().collect()
    }

    /// The instruction defining `value`, as `(name, left, right)`.
    fn defining(
        insns: &[Arc<Insn>],
        value: u32,
    ) -> (String, u32, u32) {
        let one = insns.iter().find(|one| one.defines == [value]).expect("defined");
        let what = one.what.as_ref().expect("semantics");
        let [Loc::Held(left), Loc::Held(right)] = &what.sources[..] else { panic!("registers") };
        (what.name.as_deref().map(str::to_owned).expect("named"), left.value, right.value)
    }

    /// What `value` is, the leaves taken as their numbers and the load as 1000.
    fn evaluate(
        insns: &[Arc<Insn>],
        value: u32,
    ) -> i64 {
        let one = insns.iter().find(|one| one.defines == [value]).expect("defined");
        let what = one.what.as_ref().expect("semantics");
        match (&what.sources[..], what.name.as_deref()) {
            ([Loc::Imm(imm)], _) => imm.value,
            ([Loc::Mem(_)], _) => 1000,
            ([Loc::Held(left), Loc::Held(right)], Some(name)) => {
                let (left, right) = (evaluate(insns, left.value), evaluate(insns, right.value));
                match name {
                    "add" => left.wrapping_add(right),
                    "sub" => left.wrapping_sub(right),
                    "xor" => left ^ right,
                    "imul" => left.wrapping_mul(right),
                    other => panic!("{other}"),
                }
            }
            _ => panic!("shape"),
        }
    }

    /// `((1 + load) + 2) + 3`: the load's four cycles ran down the whole
    /// chain, three adds after it.
    fn late_chain(name: &str) -> LirBody {
        with_leaves(vec![binary(name, 10, 1, 9), binary(name, 11, 10, 2), binary(name, 12, 11, 3)])
    }

    /// `((1 + load) + 2) + 3` made the load's four cycles run down the whole
    /// chain; the load joins last in `((1 + 2) + 3) + load` (5 cycles deep
    /// against 7).
    #[test]
    fn a_chain_whose_last_operand_arrives_late_is_rebuilt() {
        for name in ["add", "xor", "imul"] {
            let before = late_chain(name);
            let after = combined(before.clone());
            let (old, new) = (result(&before), result(&after));
            assert_eq!(new.len(), old.len(), "{name}: as many instructions");
            let (op, left, right) = defining(&new, 12);
            assert_eq!(op, name);
            assert!(left == 9 || right == 9, "{name}: the load is an operand of the root: {left} {right}");
            let early = if left == 9 { right } else { left };
            assert_ne!(early, 11, "{name}: the root no longer reads the old middle sum");
            assert_eq!(evaluate(&old, 12), evaluate(&new, 12), "{name}: the value is the same");
        }
    }

    /// `t = 1 * 2; (t + (3 + 4)) + (1 + 3)` on x86-64: the pin's SandyBridge
    /// `imul` takes 3 cycles, so `t` joins last and the root is a cycle
    /// shallower. The table's 1 for every operation left it (DEVIATE MC2),
    /// where the pin llc rebuilds the sum. The 486 has no model: left.
    #[test]
    fn a_product_joins_a_sum_last_on_a_cpu_whose_model_prices_imul() {
        let before = with_leaves(vec![
            binary("imul", 10, 1, 2),
            binary("add", 11, 3, 4),
            binary("add", 12, 1, 3),
            binary("add", 13, 10, 11),
            binary("add", 14, 13, 12),
        ]);
        assert!(result(&combined(before.clone())) == result(&before), "486: as deep either way, left");
        let x86_64 = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let after = super::combined(before.clone(), x86_64);
        let (old, new) = (result(&before), result(&after));
        let (_, left, right) = defining(&new, 14);
        assert!(left == 10 || right == 10, "the product is an operand of the root: {left} {right}");
        assert_eq!(evaluate(&old, 14), evaluate(&new, 14));
    }

    /// At -Os a 2-for-2 rebuild is skipped and a 3-for-2 one is taken; the
    /// pin's critical-path fallback took the 2-for-2 and grew div8_os -Os.
    #[test]
    fn at_size_only_a_rebuild_into_fewer_instructions_is_taken() {
        assert!(!taken_at_size(2, 2));
        assert!(taken_at_size(2, 3));
    }

    /// The chain above at -Os: the rebuild is two
    /// instructions for two, so it is left. The pin's critical-path fallback
    /// took it and grew div8_os -Os by 7 B.
    #[test]
    fn a_chain_is_left_at_size_where_the_rebuild_is_no_shorter() {
        let before = with_leaves(vec![
            binary("imul", 10, 1, 2),
            binary("add", 11, 3, 4),
            binary("add", 12, 1, 3),
            binary("add", 13, 10, 11),
            binary("add", 14, 13, 12),
        ]);
        let size = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], true).expect("a cpu");
        assert!(result(&super::combined(before.clone(), size)) == result(&before));
    }

    /// The same where the chain is the root's second operand: the commuted
    /// patterns (`REASSOC_AX_YB`).
    #[test]
    fn the_intermediate_as_the_roots_second_operand_is_rebuilt_too() {
        let before = with_leaves(vec![binary("add", 10, 1, 9), binary("add", 11, 2, 10), binary("add", 12, 3, 11)]);
        let after = combined(before.clone());
        let (old, new) = (result(&before), result(&after));
        let (_, left, right) = defining(&new, 12);
        assert!(left == 9 || right == 9, "the load is an operand of the root: {left} {right}");
        assert_eq!(evaluate(&old, 12), evaluate(&new, 12));
    }

    /// Nothing arrives late: `(1 + 2) + 3` is as deep as `1 + (2 + 3)`, and
    /// the pin wants a strictly shallower root.
    #[test]
    fn a_chain_that_would_not_shorten_is_left() {
        let before = with_leaves(vec![binary("add", 10, 1, 2), binary("add", 11, 10, 3)]);
        assert!(result(&combined(before.clone())) == result(&before), "left alone");
    }

    /// The first sum is read again: removing it would change what the second
    /// reader sees (`hasOneNonDBGUse`). Without the reader the pair is rebuilt.
    #[test]
    fn an_intermediate_two_instructions_read_stays() {
        let pair = || vec![binary("add", 10, 1, 9), binary("add", 11, 10, 2)];
        let alone = with_leaves(pair());
        assert!(result(&combined(alone.clone())) != result(&alone), "the control: the pair is rebuilt");
        let mut insns = pair();
        insns.push(binary("xor", 13, 10, 4));
        let shared = with_leaves(insns);
        assert!(result(&combined(shared.clone())) == result(&shared), "left alone");
    }

    /// `value := call`: reads the stack pointer like every call.
    fn call(value: u32) -> Arc<Insn> {
        let mut one = Arc::try_unwrap(copy(value, 1)).ok().expect("fresh");
        one.call = Some(Arc::new(crate::model::lir::CallMemory {
            effects: llrm_mir::memory::Effects { reads: true, writes: true },
            private: vec![],
            disturbs: Default::default(),
            block: false,
        }));
        Arc::new(one)
    }

    /// `(t + c) + d` with `c`, `d` the results of two calls in a row and `t`
    /// ready before the first: with calls ordered through the stack pointer
    /// `d` arrives last, so the root already waits on the right operand. A
    /// combiner that read both results as ready at once rebuilt it as
    /// `(d + c) + t`, which holds `t` live across the second call (qlight -Os:
    /// a second frame slot, +1 instruction, 534 clk).
    #[test]
    fn a_sum_with_the_second_call_result_last_is_left() {
        let before = body(vec![
            constant(1),
            constant(2),
            binary("add", 10, 1, 2),
            call(11),
            call(12),
            binary("add", 13, 10, 11),
            binary("add", 14, 13, 12),
            copy(50, 14),
        ]);
        assert!(result(&combined(before.clone())) == result(&before), "left alone");
    }

    /// `sub` is no associative and commutative operation.
    #[test]
    fn a_subtract_chain_is_left() {
        let before = late_chain("sub");
        assert!(result(&combined(before.clone())) == result(&before), "left alone");
    }

    /// A chain of two different operations is not one.
    #[test]
    fn a_mixed_chain_is_left() {
        let before = with_leaves(vec![binary("add", 10, 1, 9), binary("xor", 11, 10, 2), binary("add", 12, 11, 3)]);
        assert!(result(&combined(before.clone())) == result(&before), "left alone");
    }

    /// The flags the middle add sets are read by a branch: new operands would
    /// change them.
    #[test]
    fn an_add_whose_flags_are_read_is_left() {
        let jump = insn(50, Operation::Branch, "jz", vec![], vec![], vec![], vec![]);
        let before =
            with_leaves(vec![binary("add", 10, 1, 9), binary("add", 11, 10, 2), jump, binary("add", 12, 11, 3)]);
        assert!(result(&combined(before.clone())) == result(&before), "left alone");
    }

    /// `inc` leaves CF alone, so a `jb` after it reads the carry of the add
    /// before it: the add counted as dead flags and was rebuilt, and `jb` read
    /// the carry of the new instruction.
    #[test]
    fn an_add_whose_carry_a_later_inc_leaves_for_a_jb_is_left() {
        let inc = insn(51, Operation::Unary, "inc", vec![held(13)], vec![held(1)], vec![13], vec![1]);
        let jump = insn(50, Operation::Branch, "jb", vec![], vec![], vec![], vec![]);
        let before =
            with_leaves(vec![binary("add", 10, 1, 9), binary("add", 11, 10, 2), inc, jump, binary("add", 12, 11, 3)]);
        assert!(result(&combined(before.clone())) == result(&before), "left alone");
    }

    /// The read counts of every instruction were tabled for every body before
    /// a chain was looked for (1.7 M of d_faces -O2, the pin's pass 0.47 M): a
    /// body whose associative operations read none of each other's results
    /// tables nothing, and one with a chain tables once.
    #[test]
    fn a_body_with_no_chain_tables_no_read_counts() {
        let before = facts_made();
        let flat = with_leaves(vec![binary("add", 10, 1, 2), binary("add", 11, 3, 4)]);
        assert!(result(&combined(flat.clone())) == result(&flat), "left alone");
        assert_eq!(facts_made() - before, 0, "tabled for a body with no chain");
        let _ = combined(late_chain("add"));
        assert_eq!(facts_made() - before, 1, "a chain tables once");
    }

    /// Each operand's definition was searched for from the top of the block:
    /// 68 M, 255 M instructions for a block of 512, 1024 statements.
    #[test]
    fn an_operands_definition_is_looked_up_not_searched_for() {
        for length in [40, 80] {
            let mut chain = vec![binary("add", 100, 1, 9)];
            chain.extend((1..length).map(|at| binary("add", 100 + at, 99 + at, 2)));
            super::LOOKED.set(0);
            let before = with_leaves(chain);
            let after = result(&combined(before.clone()));
            assert!(after.iter().all(|one| one.defines != [101]), "premise: the chain is rebuilt");
            assert_eq!(after.len(), before.blocks[0].insns.len());
            let looked = super::LOOKED.get();
            assert!(looked <= 2 * length as usize, "{length} adds, {looked} instructions looked at");
        }
    }
}
