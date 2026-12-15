//! Moves a computation into the one successor block that uses it, breaking a
//! critical edge where that is what lets it go. Translated from
//! [MachineSink.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineSink.cpp)
//! (`MachineSinking`, before PHI elimination, on SSA).
//!
//! # How it works
//! Each block with several successors is walked bottom-up. An instruction that
//! is safe to move ([`safe_to_move`]: no store, call or volatile access, a
//! load only above every store of its block, no register but virtual ones)
//! goes to the successor that dominates every use of the values it defines
//! (`FindSuccToSinkTo`): a use in a phi counts at the end of the phi's
//! predecessor. Successors are tried by block frequency, then by loop depth,
//! least first. A sink that leaves the block it started in on every path is
//! kept only where `isProfitableToSinkTo` says it shortens the execution of
//! some path.
//!
//! Where the successor has other predecessors the instruction would run on
//! paths that never used it, so the edge is marked to be split
//! (`PostponeSplitCriticalEdge`). After the walk the marked edges get a block
//! of their own and the walk runs again: the instruction now sinks into the new
//! block, which is its successor's only predecessor.
//!
//! ```text
//!  before                          after
//!  b1: v = mov 0                   b1: cmp; je e
//!      cmp; je b4                  b2: ...        e: v = mov 0; jmp b4
//!  b2: ...; jmp b4                 b4: r = phi [b2: x] [e: v]
//!  b4: r = phi [b1: v] [b2: x]
//! ```
//!
//! `hasStoreBetween` asks `Insn::may_alias` of each store (`StoreInstrCache`);
//! an instruction with no `Insn::memory` may alias anything, so a body whose
//! target states none (x86) counts every store, as `mayAlias` without operands
//! does. (Was DEVIATE M7, row 44, retired 2026-11-09 by the memory operand.)
//!
//! Row M2 (was DEVIATE M2 #2903, retired 2026-10-25): inside a cycle an
//! instruction goes to a post-dominating block when no in-cycle operand it
//! reads would be held there past the block's pressure (the limit is the number
//! of allocatable registers, one for every set). x_bubble -O2 m32: the inner
//! loop's `inc` goes to the latch as the pin has it.
//!
//! Row M4 (was DEVIATE M4, retired 2026-10-25 on the greedy allocator): a build
//! for size moves what the pin moves; the rule that kept an instruction in
//! place when its operand lives on, is read below the arm or dies in the block
//! is gone. Measured (matched pair, own dists, rows, qcport.py, objsweep):
//! x_collatz -Os clocks -7.2%, instructions -11.7%, code -4.4% (the pin's
//! shape: `lea` into the odd arm, `shr` into the even one), sieve -10.3%
//! clocks, matmul -2.9% clocks and -5.3% code; objects -Os: x_mergesort m16
//! -219 B, x_collatz m16 -105, matmul m32 -113, sieve m16 +82; QCport -Os
//! 263235 -> 263448 (+213 B, +0.081%, 40 modules changed; -O1 to -O3
//! identical). The rule had bought -85 B of QCport -Os on the old allocator.
//!
//! Row M5 (was DEVIATE M5 #2903, retired 2026-10-28): a build for size breaks
//! a critical edge as the pin does (`isWorthBreakingCriticalEdge` has no size
//! check). Measured (llrm-cc, bench and tests/run C programs, -Os, own
//! binaries a pair): m16 179 programs +42 B (8 smaller, 12 larger by at most
//! 7, one by 24), every changed program within +9 B of main's figure; m32 182
//! programs +82 B (18 larger by 4 to 12, one by 24, none smaller): each
//! split edge costs a jump. QB `parity/branch` -Os bq32 kept the `shl`, `sub`
//! and `add` of one arm above the test (47 instructions against 30).
//!
//! Row M6: an edge of a loop is broken in a build for size too (x_collatz -Os
//! m32 313 -> 309 B, m16 340 -> 334, no object grows): the
//! pin's `mov ecx, 32` of an exit phi runs once, in a block of its own, not
//! every trip in the latch. Measured (own dist pair, sizes.py, clocksweep, m16
//! -Os, 312 programs): 185933 -> 185910 B, 10 programs changed (6 smaller, 4
//! larger by 1 to 2 B), no program slower; mandel.nib 185 -> 178 B and
//! -3.96% clocks, mandel.c -2.2%, mandel.bas -1.5%.
//!
//! DEVIATE M6 (no number): an instruction that reads or writes any physical
//! register stays, where `FindSuccToSinkTo` lets a physical def marked dead
//! through (and a use of a constant register). The frame register of a frame
//! cell, local or argument, is not one: the pin's frame index carries none
//! (os_execute m64 -Os kept eight `mov r8,[rsp+k]` the pin sinks and folds,
//! +35 B). The earlier count (0 sinks missed over d_faces and the 820-object
//! corpus at -O2) saw physical writes only, not reads.
//! The flags are the pin's rule in full: a def moves only if dead (read by no
//! later instruction of its block and no successor), and not into a block that
//! reads them (`SinkInstruction`'s zombie check).
//! Exit: honor a dead implicit def when LIR marks one.
//!
//! DEVIATE F1-SINK-FCMP (owner x86-m32, exit 2026-12-31): the x87 compare is
//! one pseudo here and writes the flags itself (the pin has `FNSTSW16r` and
//! `SAHF` apart, and `SAHF` defines the flags from `AH`), so a flags def above
//! it sinks. tests/run/c fcmp_all -Os m32: ours 4,584 B against the pin's
//! 4,899 B (row F1-SINK-FCMP-1); holding the flags defs instead of sinking
//! them leaves that object byte-identical at -Os and -O2, so the deviation's
//! measured cost there is 0 B; over QB m32 it saves 8-28 B (2-3 modules).
//! Exit: the pin's rule shown no worse by bytes and instr:u on those modules
//! (then it drops to the pin), else it stays with its numbers.
//!
//! DEVIATE M7 (no number): an instruction whose pinned operands are all
//! sources (the count of `shld`/`shl r, cl`) stays, as the pin's `$cl = COPY`
//! makes it read a physical register; ours names the pin only in the register
//! class, so `touches_machine_state` asks the classes. One with a pinned result
//! (a divide: `ax`, `dx`) still sinks: the pin's does not, but holding a divide
//! in its block grew switch.c 16 B at m16 -Os. Exit: none.
//!
//! Not ported, and not a deviation on x86 (#2903): `PerformSinkAndFold` runs
//! in the pin only where the target sets `EnableSinkAndFold` (AArch64, RISC-V,
//! LoongArch; `TargetPassConfig.h:136`, false by default), `SinkInstsIntoCycle`
//! is off by default, and an instruction here has no debug values. A target
//! here that enables sink-and-fold gets it as a per-target hook, default off.
//!
//! # Example
//! `b1: v = mov 0; cmp x, 0; je b4` and `b4: r = phi [b1: v] [b2: w]` leave
//! `v = mov 0` in a block on the edge b1 to b4: the path through b2 no longer
//! runs it.
//!
//! # Runs
//! A machine phase before `phielim` (`flow::machine_with`), in every machine
//! at -O1 and above.

use std::sync::Arc;

use llrm_mir::blockfrequency::BranchProbability;

use crate::backend::edges::{SplitBytes, SplitGain, may_split_for_size};
use crate::backend::liveness;
use crate::liveness::blockfrequency::{Graph, MachineBlockFrequencyInfo, MachineBranchProbabilityInfo};
use crate::liveness::cfg::{Cfg, DomTree};
use crate::model::ir::{Imm, Loc, Operation, Semantics};
use crate::model::lir::{Block, Insn, LirBody};
use crate::model::passes::LIRTransform;
use crate::support::hash::{HashMap, HashSet, IndexMap};

/// `SplitEdgeProbabilityThreshold`
/// ([MachineSink.cpp#L74](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineSink.cpp#L74)):
/// an edge taken this much of the time or less is worth breaking for a cheap
/// instruction.
/// `SplitEdgeProbabilityThreshold`, 40 percent
/// ([MachineSink.cpp#L82](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineSink.cpp#L82)).
// 0.4 * 2^31, rounded
const SPLIT_EDGE_PROBABILITY_THRESHOLD: BranchProbability = BranchProbability::get_raw(858_993_459);
/// `SinkLoadInstsPerBlockThreshold` and `SinkLoadBlocksThreshold`
/// ([MachineSink.cpp#L91](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineSink.cpp#L91)).
const SINK_LOAD_INSTS_PER_BLOCK_THRESHOLD: usize = 2000;
const SINK_LOAD_BLOCKS_THRESHOLD: usize = 20;

pub struct MachineSink {
    /// Which operands the encoding pins to a register (`$cl = COPY` in the
    /// pin).
    pub classes: std::rc::Rc<crate::backend::classes::RegisterClasses>,
    /// A build for size: successors are tried by loop depth alone
    /// (`shouldOptimizeForSize` in `GetAllSortedSuccessors`).
    pub size: bool,
    /// The registers a block may hold at once (`getRegPressureSetLimit`; the
    /// number of allocatable registers, not the pin's per-set limits).
    pub limit: usize,
    /// DEVIATE SINK-EXT: see `Tuning::sink_spares_ranges`.
    pub spare_ranges: bool,
    /// What a block of its own on an edge costs (DEVIATE EDGE-SPLIT-OS).
    pub split_bytes: crate::backend::edges::SplitBytes,
}

impl LIRTransform for MachineSink {
    fn class_name(&self) -> &'static str {
        "MachineSink"
    }

    fn name(&self) -> &str {
        "machinesink"
    }

    fn transform(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, String> {
        Ok(sunk_within_ranges(&body, self.size, self.limit, Some(&self.classes), self.spare_ranges, self.split_bytes))
    }
}

/// How an instruction that is not a store, a call or a barrier may move:
/// `MachineInstr::isSafeToMove`. A store seen sets `saw_store`; a load is
/// movable only while none has been seen.
fn safe_to_move(
    one: &Insn,
    invariant: bool,
    saw_store: &mut bool,
) -> bool {
    let Some(what) = &one.what else { return false };
    // `lea` counted as a load stayed above every branch (x_collatz: `lea
    // edi,[ecx+ecx*2]` run on each trip, the pin's sunk into the odd arm).
    let reads_memory = one.may_load();
    let effects = one.may_store()
        || one.volatile()
        || one.call.is_some()
        || matches!(
            what.op,
            Operation::Call
                | Operation::Branch
                | Operation::Jump
                | Operation::Return
                | Operation::Barrier
                | Operation::Escape
                | Operation::Fill
                | Operation::Copy
                | Operation::Nothing
        );
    if effects {
        // A terminator is not a store (`isSafeToMove` sets `SawStore` for a
        // store or a call).
        *saw_store |= may_store(one);
        return false;
    }
    // `isSafeToMove`: a load that is not invariant waits for no store to pass.
    !(reads_memory && *saw_store && !invariant && !one.invariant())
        && one.group.is_none()
        && one.clobbers.is_empty()
        && one.clobbers_high.is_empty()
        && one.requires.is_empty()
        && one.delivers.is_empty()
        && one.spread.is_empty()
        && !one.defines.is_empty()
}

/// Whether `lane` is a bit of EFLAGS: the other lanes of `RegId::None` are
/// x87 state, which `fld` writes without touching the flags.
fn is_flag(lane: crate::backend::lanes::Lane) -> bool {
    lane.0 == llrm_lir::registers::RegId::None && lane.1 < 6
}

/// `MBPI->getEdgeProbability(From, To)` of every edge of `body`, by block
/// index: the sum over the successor positions that lead to `To`.
fn edge_probabilities(
    body: &LirBody,
    found: &MachineBranchProbabilityInfo<'_>,
) -> HashMap<(usize, usize), BranchProbability> {
    let position: HashMap<i64, usize> =
        body.blocks.iter().enumerate().map(|(number, block)| (block.at, number)).collect();
    let mut all = HashMap::default();
    for (from, block) in body.blocks.iter().enumerate() {
        let mut seen: Vec<usize> = Vec::new();
        for to in block.succ.iter().filter_map(|at| position.get(at).copied()) {
            if !seen.contains(&to) {
                let odds = found.get_edge_probability(from, seen.len());
                seen.push(to);
                all.insert((from, to), odds);
            }
        }
    }
    all
}

/// `mayStore() || isCall() || hasOrderedMemoryRef()`: what `isSafeToMove`'s
/// `SawStore` counts.
pub(crate) fn may_store(one: &Insn) -> bool {
    let Some(what) = &one.what else { return true };
    one.volatile()
        || one.call.is_some()
        || one.may_store()
        || matches!(
            what.op,
            Operation::Call | Operation::Barrier | Operation::Escape | Operation::Fill | Operation::Copy
        )
}

/// `isCall() || hasOrderedMemoryRef()`: an access `hasStoreBetween` treats as
/// aliasing whatever it moves.
pub(crate) fn ordered_access(one: &Insn) -> bool {
    let Some(what) = &one.what else { return true };
    one.volatile() || one.call.is_some() || matches!(
        what.op,
        Operation::Call | Operation::Barrier | Operation::Escape
    )
}

/// `TII->isAsCheapAsAMove`: a copy or a move of a constant, the constant as
/// the target judges it (`Target::cheap_move_immediate`; x86's refuses the
/// `movabs`, AArch64's a constant of more than two instructions), and the rows
/// a target flags besides its moves (`Target::cheap_move_rows`: M68k's `SWAP`).
pub(crate) fn as_cheap_as_a_move_named(
    one: &Insn,
    cheap_immediate: fn(u8, i64) -> bool,
    cheap_row: fn(&str) -> bool,
) -> bool {
    one.what
        .as_ref()
        .is_some_and(
            |what| zero_idiom(what)
                || what.name.as_deref().is_some_and(cheap_row)
                || what.op == Operation::Move
                    && match (what.dests.as_slice(), what.sources.as_slice()) {
                        ([Loc::Held(_)], [Loc::Held(_)]) => true,
                        ([Loc::Held(dest)], [Loc::Imm(Imm { value, address: None, .. })]) => {
                            cheap_immediate(dest.width as u8, *value)
                        }
                        _ => false,
                    },
        )
}

/// `V_SET0`, `FsFLD0SS`, `FsFLD0SD` (`isAsCheapAsAMove`, `isReMaterializable`):
/// `xorps v, v` of the register being defined, which reads nothing, so it is a
/// constant like `mov v, imm`.
pub(crate) fn zero_idiom(what: &crate::model::ir::Semantics) -> bool {
    matches!(
        &what.dests[..],
        [Loc::Held(into)] if !what.sources.is_empty() && what.sources.iter().all(|source| matches!(source, Loc::Held(from) if from.value == into.value))
    )
}

thread_local! {
    /// The steps taken to keep what reads a value naming the instruction that
    /// moved: one for each move. Counted, for the test that fixes it linear.
    static IDENTITY_STEPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Where a value is read.
#[derive(Clone, Copy)]
enum Use {
    /// By the instruction with this identity.
    Insn(u64),
    /// By a phi of `block`, from the predecessor `from`.
    Phi { block: usize, from: i64 },
}

/// An edge a size build may split: the instruction that would sink along it.
struct Pending {
    edges: Vec<(usize, usize)>,
    /// The successor, and the instruction without the values it defines: the
    /// blocks of equal keys on one successor are equal blocks, which tail
    /// merging makes one.
    key: (usize, String),
    gain: SplitGain,
}

/// Where each value is read, in the body's order: one array cut by value,
/// found by counting (`MachineRegisterInfo`'s use lists, without a list for
/// each value).
struct UseTable {
    /// `starts[v]..starts[v + 1]` of `items` are the reads of value `v`.
    starts: Vec<u32>,
    items: Vec<Use>,
}

impl UseTable {
    fn of(body: &LirBody) -> Self {
        let mut starts: Vec<u32> = Vec::new();
        let mut count = |value: u32| {
            if value as usize + 2 > starts.len() {
                starts.resize(value as usize + 2, 0);
            }
            starts[value as usize + 1] += 1;
        };
        for block in body.blocks.iter() {
            for one in block.insns.iter() {
                one.uses.iter().for_each(|&value| count(value));
            }
            for phi in block.phis.iter() {
                phi.incoming.iter().for_each(|&(_, value)| count(value));
            }
        }
        for at in 1..starts.len() {
            starts[at] += starts[at - 1];
        }
        let mut next = starts.clone();
        let mut items = vec![Use::Insn(0); starts.last().copied().unwrap_or(0) as usize];
        let mut put = |value: u32, used: Use| {
            items[next[value as usize] as usize] = used;
            next[value as usize] += 1;
        };
        for (number, block) in body.blocks.iter().enumerate() {
            for one in block.insns.iter() {
                one.uses.iter().for_each(|&value| put(value, Use::Insn(one.id())));
            }
            for phi in block.phis.iter() {
                phi.incoming.iter().for_each(|&(from, value)| put(value, Use::Phi { block: number, from }));
            }
        }
        Self { starts, items }
    }

    /// The reads of `value`, none when it has none.
    fn get(
        &self,
        value: &u32,
    ) -> Option<&[Use]> {
        let at = *value as usize;
        let (from, to) = (*self.starts.get(at)? as usize, *self.starts.get(at + 1)? as usize);
        (from < to).then(|| &self.items[from..to])
    }
}

/// One walk over the body: the blocks as lists of instructions, and what
/// `MachineRegisterInfo`, the dominator trees and the cycle info answer.
struct Sinker {
    /// What a block of its own on an edge costs (DEVIATE EDGE-SPLIT-OS).
    bytes: SplitBytes,
    size: bool,
    /// The values loads of an incoming stack argument define: the pin's
    /// immutable fixed objects, which `isDereferenceableInvariantLoad` takes
    /// and which are a frame index, not a register read.
    arguments: std::collections::BTreeSet<u32>,
    insns: Vec<Vec<Arc<Insn>>>,
    at: Vec<i64>,
    position: IndexMap<i64, usize>,
    cfg: Cfg,
    dom: DomTree,
    post: DomTree,
    /// The block of each instruction, by the identity it had when the walk
    /// began (`canonical`): a moved instruction is a copy with a new identity,
    /// and what reads its values still names the old one.
    owner: HashMap<u64, usize>,
    /// The first identity of an instruction that was moved, by its present one.
    canon: HashMap<u64, u64>,
    uses: UseTable,
    depth: Vec<u32>,
    /// The innermost loop of each block, as its header.
    cycle: Vec<Option<usize>>,
    irreducible: Vec<bool>,
    /// `MBFI->getBlockFreq(B).getFrequency()` of each block.
    frequency: Vec<u64>,
    /// `MBPI->getEdgeProbability(From, To)` of each edge.
    probability: HashMap<(usize, usize), BranchProbability>,
    /// `CEBCandidates` and `CEMergeCandidates`.
    considered: HashSet<(usize, usize)>,
    /// `GetAllSortedSuccessors` of each block, made once: it asks nothing of
    /// the instruction.
    sorted: Vec<Vec<usize>>,
    /// The order the selector recorded each edge's odds in, which is the order
    /// it added them (`addSuccessor`) and which the pin's equal-depth
    /// successors keep. A stated edge sorts before one with no odds (edges a
    /// later pass made, e.g. a split); those keep terminator order after them.
    stated: HashMap<(usize, usize), usize>,
    merged: HashMap<(u32, usize), usize>,
    /// `HasStoreCache`.
    has_store_cache: HashMap<(usize, usize), bool>,
    /// `StoreInstrCache`: the stores between a pair of blocks.
    store_instr_cache: HashMap<(usize, usize), Vec<Arc<Insn>>>,
    /// `ToSplit`.
    to_split: Vec<(usize, usize)>,
    /// The edges a size build may split once the round has seen every
    /// candidate: what they spare is priced for the blocks that merge.
    pending: Vec<Pending>,
    changed: bool,
    regs: llrm_lir::registers::Regs,
    bits: u32,
    /// Whether the flags are read before they are written from each block's
    /// entry on (live in, as `isLiveIn` says of EFLAGS).
    flags_live_in: Vec<bool>,
    /// `RegClassInfo->getRegPressureSetLimit`.
    limit: usize,
    /// DEVIATE SINK-EXT.
    spare_ranges: bool,
    /// `Target::cheap_move_immediate`.
    cheap_immediate: fn(u8, i64) -> bool,
    /// `Target::cheap_move_row`.
    cheap_row: fn(&str) -> bool,
    /// Instructions with an operand the encoding pins to a register (DEVIATE
    /// M7).
    pinned: HashSet<usize>,
    /// The values of the float operations, which the general registers do not
    /// hold; made when the pressure tail first asks.
    stack: Option<HashSet<u32>>,
    /// The block of each value a phi defines.
    phi_blocks: HashMap<u32, usize>,
    /// The block of each other value; made with `stack`, kept up as
    /// instructions move.
    defined: Option<HashMap<u32, usize>>,
    /// `CachedRegisterPressure`.
    pressure: HashMap<usize, usize>,
}

/// The post-dominator tree: the dominator tree of the reversed graph with a
/// virtual exit (the block after the last) that every block without a
/// successor leads to.
fn post_dominators(cfg: &Cfg) -> DomTree {
    let n = cfg.len();
    let mut succs = vec![Vec::new(); n + 1];
    let mut preds = vec![Vec::new(); n + 1];
    for block in 0..n {
        // The reversed edge: a predecessor becomes a successor.
        succs[block] = cfg.preds[block].clone();
        preds[block] = cfg.succs[block].clone();
        if cfg.succs[block].is_empty() {
            succs[n].push(block);
            preds[block].push(n);
        }
    }
    DomTree::of(&Cfg { preds, succs, entry: n })
}

impl Sinker {
    /// The walk of `body`. Where `before` is the previous round's, and it broke
    /// no edge, the graph is the same and its analyses are taken from it (the
    /// pin computes them once and updates them after a split).
    fn new(
        body: &LirBody,
        size: bool,
        before: Option<Sinker>,
    ) -> Self {
        let mut owner = HashMap::with_capacity_and_hasher(
            body.blocks.iter().map(|block| block.insns.len()).sum(),
            Default::default(),
        );
        for (number, block) in body.blocks.iter().enumerate() {
            for one in block.insns.iter() {
                owner.insert(one.id(), number);
            }
        }
        let uses = UseTable::of(body);
        let insns = body.blocks.iter().map(|block| block.insns.to_vec()).collect();
        let phi_blocks: HashMap<u32, usize> = body
            .blocks
            .iter()
            .enumerate()
            .flat_map(|(number, block)| block.phis.iter().map(move |phi| (phi.result, number)))
            .collect();
        if let Some(before) = before {
            return Self {
                insns,
                owner,
                defined: None,
                stack: None,
                phi_blocks,
                pressure: HashMap::default(),
                canon: HashMap::default(),
                uses,
                considered: HashSet::default(),
                merged: HashMap::default(),
                to_split: Vec::new(),
                pending: Vec::new(),
                has_store_cache: HashMap::default(),
                store_instr_cache: HashMap::default(),
                changed: false,
                ..before
            };
        }
        let cfg = Cfg::of(body);
        let dom = DomTree::of(&cfg);
        let post = post_dominators(&cfg);
        let position: IndexMap<i64, usize> =
            body.blocks.iter().enumerate().map(|(number, block)| (block.at, number)).collect();
        // One graph and one cycle info of the body (`MachineCycleInfo`, as the
        // pin's sink asks it: `getCycle`, `isReducible`, `getHeader`)
        // feed the cycles here, the block frequencies and the
        // edge probabilities.
        let graph = std::rc::Rc::new(Graph::of(body));
        let cycles = graph.cycle_info();
        let mut cycle: Vec<Option<usize>> = vec![None; body.blocks.len()];
        let mut hard = vec![false; body.blocks.len()];
        for number in 0..body.blocks.len() {
            let found = cycles.get_cycle(llrm_mir::module::BlockId(number as u32));
            if found.is_valid() {
                let header = cycles.get_header(found).0 as usize;
                cycle[number] = Some(header);
                hard[header] = !cycles.is_reducible(found);
            }
        }
        let depths = crate::analysis::intervals::depths_shared(body);
        let stated = body
            .odds
            .taken
            .keys()
            .enumerate()
            .filter_map(|(rank, (from, to))| Some(((*position.get(from)?, *position.get(to)?), rank)))
            .collect();
        let mut sinker = Self {
            size,
            arguments: crate::greedy::remat::argument_loads(body),
            insns,
            at: body.blocks.iter().map(|block| block.at).collect(),
            irreducible: hard,
            depth: body.blocks.iter().map(|block| depths.get(&block.at).copied().unwrap_or(0)).collect(),
            frequency: {
                let found = MachineBlockFrequencyInfo::of_with(&graph, &cycles);
                (0..body.blocks.len()).map(|block| found.get_block_freq(block).get_frequency()).collect()
            },
            probability: edge_probabilities(body, &MachineBranchProbabilityInfo::of_with(std::rc::Rc::clone(&graph))),
            position,
            cfg,
            dom,
            post,
            owner,
            canon: HashMap::default(),
            uses,
            cycle,
            considered: HashSet::default(),
            sorted: Vec::new(),
            stated,
            merged: HashMap::default(),
            to_split: Vec::new(),
            pending: Vec::new(),
            has_store_cache: HashMap::default(),
            store_instr_cache: HashMap::default(),
            changed: false,
            regs: body.regs(),
            bits: body.bits,
            flags_live_in: Vec::new(),
            limit: usize::MAX,
            spare_ranges: false,
            bytes: SplitBytes::FREE,
            cheap_immediate: llrm_target::x86_cheap_move_immediate,
            cheap_row: |_| false,
            pinned: HashSet::default(),
            stack: None,
            phi_blocks,
            defined: None,
            pressure: HashMap::default(),
        };
        sinker.flags_live_in = sinker.solve_flags();
        sinker.sort_successors();
        sinker
    }

    /// The block a use reads its value in: a phi reads it at the end of the
    /// predecessor it names.
    /// The identity the walk began with of the instruction now called `id`.
    fn canonical(
        &self,
        id: u64,
    ) -> u64 {
        self.canon.get(&id).copied().unwrap_or(id)
    }

    fn use_block(
        &self,
        used: Use,
    ) -> usize {
        match used {
            Use::Insn(id) => self.owner[&id],
            Use::Phi { from, .. } => self.position[&from],
        }
    }

    /// `AllUsesDominatedByBlock`. `break_phi_edge` is set when every use is a
    /// phi of `block` reading from `def_block`; `local_use` when a use is in
    /// `def_block` itself.
    fn all_uses_dominated_by(
        &self,
        value: u32,
        block: usize,
        def_block: usize,
        break_phi_edge: &mut bool,
        local_use: &mut bool,
    ) -> bool {
        let Some(uses) = self.uses.get(&value) else { return true };
        if uses.iter().all(|used| {
            matches!(
                *used,
                Use::Phi { block: user, from } if user == block && self.position[&from] == def_block
            )
        }) {
            *break_phi_edge = true;
            return true;
        }
        for &used in uses {
            let in_block = self.use_block(used);
            if matches!(used, Use::Insn(_)) && in_block == def_block {
                *local_use = true;
                return false;
            }
            if !self.dom.dominates(block, in_block) {
                return false;
            }
        }
        true
    }

    /// The physical-register cases of `FindSuccToSinkTo` for the instruction at
    /// `index` of `block`: it stays if it reads a physical register (the flags
    /// included), or defines one that is not dead. A flag it sets is dead when
    /// no later instruction of its block reads it before another sets it and
    /// no successor reads it (`flags_live_in`); any other physical def counts
    /// as live (DEVIATE M6). An unknown effect reads and writes them all.
    fn touches_machine_state(
        &self,
        block: usize,
        index: usize,
    ) -> bool {
        let flags = |lanes: &crate::backend::lanes::Lanes| lanes.iter().any(|&lane| is_flag(lane));
        let physical = |lanes: &crate::backend::lanes::Lanes| {
            lanes.iter().any(|&(register, _)| register != llrm_lir::registers::RegId::None)
        };
        let one = &self.insns[block][index];
        if self.pinned.contains(&crate::backend::peephole::id(one)) {
            return true;
        }
        let Some(effect) = liveness::effect(self.regs, self.bits, one) else { return true };
        // An incoming argument's cell is a fixed stack object in the pin, a
        // frame index with no register: the frame register the address is
        // spelled through is not a read of one.
        // A local object's cell is a frame index in the pin too: `%stack.N`
        // carries no register until frame lowering, so its load sinks.
        let frame_cell = one.what.as_ref().is_some_and(|what| {
            let mut cells = what
                .sources
                .iter()
                .chain(&what.dests)
                .filter_map(
                    |place| match place {
                        Loc::Mem(mem) => Some(mem),
                        _ => None,
                    },
                );
            cells.clone().next().is_some()
                && cells.all(|mem| {
                    mem.base.is_none() && mem.addr.is_some_and(|addr| addr.space == crate::model::ir::Space::Frame)
                })
        });
        let fixed_stack = frame_cell || one.defines.first().is_some_and(|value| self.arguments.contains(value));
        let reads = effect.all_reads();
        // DEVIATE (segment-reads): an access through the default data segment
        // names no register in the pin (`MOV32rm` carries `$noreg`), so its
        // load sinks; here it reads DS. Not while a later instruction of the
        // block sets DS. A load of a global stayed above the branch that used
        // it only on one arm (`mov edx,[g]` for `cmp [g],0`).
        let default_segment = one.what.as_ref().is_some_and(|what| {
            let mut places = what
                .sources
                .iter()
                .chain(&what.dests)
                .filter_map(
                    |place| match place {
                        Loc::Mem(mem) => Some(mem),
                        _ => None,
                    },
                );
            places.clone().next().is_some()
                && places.all(|mem| {
                    mem.addr.as_ref().is_none_or(|addr| addr.segment == llrm_lir::registers::RegId::None.iced())
                })
        }) && !self.insns[block][index + 1..].iter().any(|later| {
            liveness::effect(self.regs, self.bits, later)
                .is_none_or(|found| found.writes.iter().any(|&(register, _)| self.regs.is_data_segment(register)))
        });
        let physical_reads = reads
            .iter()
            .any(
                |&(register, _)| register != llrm_lir::registers::RegId::None
                    && !(fixed_stack && (self.regs.is_frame(register) || self.regs.is_stack_segment(register)))
                    && !(frame_cell && self.regs.is_stack(register))
                    && !(default_segment && self.regs.is_data_segment(register)),
            );
        // `FindSuccToSinkTo`: a read of a physical register that is not
        // constant stays. The lanes of an effect leave the stack
        // pointer out, so `v = mov sp` (a `stacksave`) reads nothing there.
        let reads_stack_pointer = one
            .what
            .as_ref()
            .is_some_and(
                |what| what.sources
                    .iter()
                    .any(
                        |place| matches!(
                            place,
                            Loc::Reg(register) if self.regs.is_stack(register.register)
                        ),
                    ),
            );
        if physical_reads || reads_stack_pointer || physical(&effect.writes) || flags(&reads) {
            return true;
        }
        if !flags(&effect.writes) {
            return false;
        }
        for later in &self.insns[block][index + 1..] {
            let Some(effect) = liveness::effect(self.regs, self.bits, later) else { return true };
            if flags(&effect.all_reads()) {
                return true;
            }
            if flags(&effect.writes) {
                return false;
            }
        }
        // Not touched again here: dead unless a successor reads them.
        self.cfg.succs[block].iter().any(|&succ| self.flags_live_in[succ])
    }

    /// Whether `one` writes the flags.
    fn writes_flags(
        &self,
        one: &Insn,
    ) -> bool {
        liveness::effect(self.regs, self.bits, one).is_none_or(|effect| effect.writes.iter().any(|&lane| is_flag(lane)))
    }

    /// The flags live at each block's entry: read before written there, or
    /// untouched there and live at a successor's.
    fn solve_flags(&self) -> Vec<bool> {
        let n = self.cfg.len();
        let flags = |lanes: &crate::backend::lanes::Lanes| lanes.iter().any(|&lane| is_flag(lane));
        // What each block does first: reads the flags (live in), writes them
        // (not), or neither (as its successors). An unknown effect reads them.
        let first: Vec<Option<bool>> = (0..n)
            .map(|block| {
                self.insns[block]
                    .iter()
                    .find_map(
                        |one| match liveness::effect(self.regs, self.bits, one) {
                            None => Some(true),
                            Some(effect) => {
                                let reads = flags(&effect.all_reads());
                                (reads || flags(&effect.writes)).then_some(reads)
                            }
                        },
                    )
            })
            .collect();
        let mut live: Vec<bool> = first.iter().map(|first| *first == Some(true)).collect();
        let mut work: Vec<usize> = (0..n).filter(|&block| live[block]).collect();
        while let Some(block) = work.pop() {
            for &pred in &self.cfg.preds[block] {
                if !live[pred] && first[pred].is_none() {
                    live[pred] = true;
                    work.push(pred);
                }
            }
        }
        live
    }

    /// `GetAllSortedSuccessors`: the successors of `block`, and the blocks it
    /// immediately dominates that are not successors, the least often run
    /// first.
    fn sorted_successors(
        &self,
        block: usize,
    ) -> &[usize] {
        &self.sorted[block]
    }

    /// `sorted_successors` of every block: the dominator tree's children are
    /// gathered in one pass, not asked of each block among all of them.
    fn sort_successors(&mut self) {
        let n = self.cfg.len();
        let mut children: Vec<Vec<usize>> = vec![Vec::new(); n];
        for child in 0..n {
            if let Some(parent) = self.dom.idom(child) {
                if parent != child {
                    children[parent].push(child);
                }
            }
        }
        let busy = |one: usize| self.frequency[one];
        let sorted = (0..n)
            .map(|block| {
                let mut all = self.cfg.succs[block].clone();
                all.sort_by_key(|&succ| self.stated.get(&(block, succ)).copied().unwrap_or(usize::MAX));
                for &child in &children[block] {
                    if !all.contains(&child) {
                        all.push(child);
                    }
                }
                let unknown = all.iter().all(|&one| busy(one) == 0);
                all.sort_by(|&left, &right| {
                    if self.size || unknown {
                        self.depth[left].cmp(&self.depth[right])
                    } else {
                        busy(left).cmp(&busy(right))
                    }
                });
                all
            })
            .collect();
        self.sorted = sorted;
    }

    /// `FindSuccToSinkTo`.
    fn find_succ_to_sink_to(
        &mut self,
        one: &Insn,
        block: usize,
        break_phi_edge: &mut bool,
    ) -> Option<usize> {
        let mut sink_to: Option<usize> = None;
        for &value in &one.defines {
            if let Some(chosen) = sink_to {
                // A previous value picked a block: this one must go there too.
                let mut local = false;
                if !self.all_uses_dominated_by(value, chosen, block, break_phi_edge, &mut local) {
                    return None;
                }
                continue;
            }
            for &succ in self.sorted_successors(block) {
                let mut local = false;
                if self.all_uses_dominated_by(value, succ, block, break_phi_edge, &mut local) {
                    sink_to = Some(succ);
                    break;
                }
                if local {
                    // Used in its own block: never safe to move.
                    return None;
                }
            }
            let chosen = sink_to?;
            if !self.profitable_to_sink_to(value, one, block, chosen) {
                return None;
            }
        }
        sink_to.filter(|&chosen| chosen != block)
    }

    /// `isProfitableToSinkTo`.
    fn profitable_to_sink_to(
        &mut self,
        value: u32,
        one: &Insn,
        block: usize,
        sink_to: usize,
    ) -> bool {
        if block == sink_to {
            return false;
        }
        // Profitable if the successor does not post-dominate the block.
        if !self.post.dominates(sink_to, block) {
            return true;
        }
        // From a deeper cycle to a shallower one, even if it post-dominates.
        if self.depth[block] > self.depth[sink_to] {
            return true;
        }
        // Only a phi reads it in the post-dominating block.
        let non_phi_use = self
            .uses
            .get(&value)
            .into_iter()
            .flatten()
            .any(|&used| matches!(used, Use::Insn(_)) && self.use_block(used) == sink_to);
        if !non_phi_use {
            return true;
        }
        // It may be profitable if it can sink further next round.
        let mut break_phi_edge = false;
        if let Some(further) = self.find_succ_to_sink_to(one, sink_to, &mut break_phi_edge) {
            return self.profitable_to_sink_to(value, one, sink_to, further);
        }
        // Outside a cycle, sinking to a post-dominator shortens nothing.
        let Some(cycle) = self.cycle[block] else { return false };
        // Inside one it can, if no operand it brings in lives beyond the
        // block's pressure limit.
        for &defined in &one.defines {
            let (mut phi_edge, mut local) = (false, false);
            if !self.all_uses_dominated_by(defined, sink_to, block, &mut phi_edge, &mut local) {
                return false;
            }
        }
        self.ready_pressure();
        for &used in &one.uses {
            let by_phi = self.phi_blocks.contains_key(&used);
            let Some(home) = self
                .phi_blocks
                .get(&used)
                .or_else(|| self.defined.as_ref().and_then(|found| found.get(&used)))
                .copied()
            else {
                continue;
            };
            // Defined outside the cycle, or by a phi of its header: no live
            // range of the cycle is longer for it.
            if self.cycle[home] != Some(cycle) || (by_phi && home == cycle && !self.irreducible[cycle]) {
                continue;
            }
            if !self.stack_has(used) && 1 + self.block_pressure(sink_to) >= self.limit {
                return false;
            }
        }
        true
    }

    /// The float values and the home of each value, once.
    fn ready_pressure(&mut self) {
        if self.stack.is_some() {
            return;
        }
        self.stack = Some(crate::backend::machinesched::x87_values(self.insns.iter().flatten()).into_iter().collect());
        self.defined = Some(
            self.insns
                .iter()
                .enumerate()
                .flat_map(|(number, block)| {
                    block.iter().flat_map(move |one| one.defines.iter().map(move |&value| (value, number)))
                })
                .collect(),
        );
    }

    fn stack_has(
        &self,
        value: u32,
    ) -> bool {
        self.stack.as_ref().is_some_and(|stack| stack.contains(&value))
    }

    /// `getBBRegisterPressure`: the most values read in `block` that are live
    /// at once there, counted bottom-up from nothing live at its end, as the
    /// pin's tracker is started without live-outs.
    fn block_pressure(
        &mut self,
        block: usize,
    ) -> usize {
        if let Some(&known) = self.pressure.get(&block) {
            return known;
        }
        let mut live: HashSet<u32> = HashSet::default();
        let mut most = 0;
        for one in self.insns[block].iter().rev() {
            // A value defined and never read still takes a register there.
            let dead = one.defines.iter().filter(|value| !self.stack_has(**value) && !live.contains(value)).count();
            most = most.max(live.len() + dead);
            for value in &one.defines {
                live.remove(value);
            }
            live.extend(one.uses.iter().copied().filter(|value| !self.stack_has(*value)));
            most = most.max(live.len());
        }
        self.pressure.insert(block, most);
        most
    }

    /// `isLegalToBreakCriticalEdge`.
    fn legal_to_break_critical_edge(
        &self,
        from: usize,
        to: usize,
        break_phi_edge: bool,
    ) -> bool {
        // Not a back edge, nor an edge into a cycle's header.
        if from == to || !self.cfg.succs[from].contains(&to) {
            return false;
        }
        let (from_cycle, to_cycle) = (self.cycle[from], self.cycle[to]);
        if from_cycle == to_cycle && from_cycle.is_some_and(|header| self.irreducible[header] || header == to) {
            return false;
        }
        // The new block must dominate the uses: every other predecessor of
        // `to` must be dominated by `to`. Not needed where phis alone read it.
        break_phi_edge || self.cfg.preds[to].iter().all(|&pred| pred == from || self.dom.dominates(to, pred))
    }

    /// `isWorthBreakingCriticalEdge`: the second candidate edge for the same
    /// value is returned in `deferred`.
    fn worth_breaking_critical_edge(
        &mut self,
        one: &Insn,
        from: usize,
        to: usize,
        deferred: &mut Option<usize>,
    ) -> bool {
        // An edge already considered this walk: sink several cheap
        // instructions into one block.
        if !self.considered.insert((from, to)) {
            return true;
        }
        if !as_cheap_as_a_move_named(one, self.cheap_immediate, self.cheap_row) {
            return true;
        }
        for &value in &one.defines {
            // The value two edges to one block both want is worth the block.
            if let Some(&earlier) = self.merged.get(&(value, to)) {
                *deferred = Some(earlier);
                return true;
            }
            self.merged.insert((value, to), from);
        }
        if self.cfg.succs[from].contains(&to)
            && self.probability.get(&(from, to)).is_some_and(|&odds| odds <= SPLIT_EDGE_PROBABILITY_THRESHOLD)
        {
            return true;
        }
        // Cheap, but breaking the edge may let its operands' definitions go
        // too: when this is their only user and they are in this block.
        one.uses
            .iter()
            .any(
                |operand| {
                    let users = self.uses.get(operand).map_or(0, <[Use]>::len);
                    users == 1 && self.defined_in(*operand) == Some(self.owner[&self.canonical(one.id())])
                },
            )
    }

    /// The block that defines `value`.
    fn defined_in(
        &self,
        value: u32,
    ) -> Option<usize> {
        self.insns.iter().position(|block| block.iter().any(|one| one.defines.contains(&value)))
    }

    /// DEVIATE EDGE-SPLIT-OS: the pending edges whose block pays for itself.
    /// The blocks of edges that sink the same instruction into one successor
    /// are equal, and tail merging leaves one of them: they share the jump,
    /// and each spares its copy, unless one leaves the entry into a return (see
    /// `postpone_split_critical_edge`).
    fn price_pending(&mut self) {
        let mut sharing: HashMap<(usize, String), i64> = HashMap::default();
        for one in &self.pending {
            *sharing.entry(one.key.clone()).or_insert(0) += 1;
        }
        for one in std::mem::take(&mut self.pending) {
            let blocks = sharing[&one.key];
            let gain = SplitGain { copies: one.gain.copies * blocks, duplicated: one.gain.duplicated };
            if may_split_for_size(self.size, Some(&self.bytes), gain) {
                self.to_split.extend(one.edges);
            }
        }
    }

    /// `PostponeSplitCriticalEdge`.
    fn postpone_split_critical_edge(
        &mut self,
        one: &Insn,
        from: usize,
        to: usize,
        break_phi_edge: bool,
    ) -> bool {
        let mut deferred = None;
        if !self.worth_breaking_critical_edge(one, from, to, &mut deferred) {
            return false;
        }
        let other_ok = deferred.is_none_or(|other| {
            self.to_split.contains(&(other, to))
                || self.pending.iter().any(|one| one.edges.contains(&(other, to)))
                || self.legal_to_break_critical_edge(other, to, break_phi_edge)
        });
        // DEVIATE EDGE-SPLIT-OS: at size the block must pay for itself. An
        // instruction only phis read becomes their copy on the edge; one a
        // second edge also takes is made again there.
        let gain = SplitGain {
            copies: if break_phi_edge { one.defines.len() as i64 } else { 0 },
            duplicated: i64::from(deferred.is_some()),
        };
        if other_ok && self.legal_to_break_critical_edge(from, to, break_phi_edge) {
            let mut edges = vec![(from, to)];
            edges.extend(deferred.map(|other| (other, to)));
            if !self.size {
                self.to_split.extend(edges);
            } else {
                // DEVIATE EDGE-SPLIT-OS: decided at the round's end, over the
                // edges that sink the same instruction.
                let what = one.what.as_ref().map(|what| Semantics { dests: Vec::new(), ..what.clone() });
                // The block of an edge out of the entry is not shared with the
                // others into a return: shrink-wrapping leaves it without the
                // frame the others pay the epilogue of, and they stay two.
                let alone = if self.cfg.succs[to].is_empty() && edges.iter().any(|&(from, _)| from == self.cfg.entry) {
                    self.pending.len().to_string()
                } else {
                    String::new()
                };
                self.pending.push(Pending { edges, key: (to, format!("{what:?}{alone}")), gain });
            }
            return true;
        }
        false
    }

    /// `hasStoreBetween`
    /// ([#L1660](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineSink.cpp#L1660)):
    /// whether a call, an ordered access or a store that may alias `moved` may
    /// run between `from` and `to`, which must be in a straight line. Past the
    /// thresholds it says yes. The stores of a pair are kept
    /// (`StoreInstrCache`), so the next load asks each one.
    fn has_store_between(
        &mut self,
        from: usize,
        to: usize,
        moved: &Insn,
    ) -> bool {
        if !self.dom.dominates(from, to) || !self.post.dominates(to, from) {
            return true;
        }
        if let Some(&known) = self.has_store_cache.get(&(from, to)) {
            return known;
        }
        if let Some(stores) = self.store_instr_cache.get(&(from, to)) {
            return stores.iter().any(|store| store.may_alias(moved));
        }
        let mut handled = HashSet::default();
        let mut dominated: Vec<usize> = Vec::new();
        let mut stores: Vec<Arc<Insn>> = Vec::new();
        let mut aliased = false;
        let mut stack = vec![from];
        while let Some(block) = stack.pop() {
            if !handled.insert(block) {
                continue;
            }
            stack.extend(self.cfg.succs[block].iter().rev().copied());
            if block == to || block == from || !self.post.dominates(to, block) {
                continue;
            }
            dominated.push(block);
            let too_big = self.insns[block].len() > SINK_LOAD_INSTS_PER_BLOCK_THRESHOLD
                || dominated.len() > SINK_LOAD_BLOCKS_THRESHOLD;
            if too_big || self.insns[block].iter().any(|one| ordered_access(one)) {
                // What sits above or below the block in the straight line
                // shares the answer.
                for &other in &dominated {
                    if other != block && self.dom.dominates(other, block) {
                        self.has_store_cache.insert((other, to), true);
                    } else if other != block && self.dom.dominates(block, other) {
                        self.has_store_cache.insert((from, other), true);
                    }
                }
                self.has_store_cache.insert((from, to), true);
                return true;
            }
            for one in self.insns[block].iter().filter(|one| may_store(one)) {
                aliased |= one.may_alias(moved);
                stores.push(Arc::clone(one));
            }
        }
        if stores.is_empty() {
            self.has_store_cache.insert((from, to), false);
        } else {
            self.store_instr_cache.insert((from, to), stores);
        }
        aliased
    }

    /// `SinkInstruction`: the instruction at `index` of `block`, moved into a
    /// successor or its edge marked for splitting. Whether it moved.
    fn sink_instruction(
        &mut self,
        block: usize,
        index: usize,
        saw_store: &mut bool,
    ) -> bool {
        let one = Arc::clone(&self.insns[block][index]);
        let argument = one.defines.first().is_some_and(|value| self.arguments.contains(value));
        if !safe_to_move(&one, argument, saw_store) {
            return false;
        }
        if self.touches_machine_state(block, index) {
            return false;
        }
        if self.stretches_over_clobber(block, index, &one) {
            return false;
        }
        let mut break_phi_edge = false;
        let Some(sink_to) = self.find_succ_to_sink_to(&one, block, &mut break_phi_edge) else { return false };
        // A dead flags def that is live into the block it moves to would turn
        // into a zombie def there (`SinkInstruction`).
        if self.flags_live_in[sink_to] && self.writes_flags(&one) {
            return false;
        }
        // A successor with other predecessors: sink along the edge, or break
        // it.
        if self.cfg.preds[sink_to].len() > 1 {
            let loads = one.may_load() || one.names_a_cell();
            let enters_cycle = self.cycle[sink_to].is_some_and(|header| self.irreducible[header] || header == sink_to);
            // A load goes along a critical edge only past no store.
            let store_between = loads && self.has_store_between(block, sink_to, &one);
            if store_between || !self.dom.dominates(block, sink_to) || enters_cycle {
                self.postpone_split_critical_edge(&one, block, sink_to, break_phi_edge);
                return false;
            }
        }
        if break_phi_edge {
            self.postpone_split_critical_edge(&one, block, sink_to, break_phi_edge);
            return false;
        }
        // After the phis, which are not instructions here: the top.
        // Instructions of one block stay in order by their `at`.
        let mut moved = (*self.insns[block].remove(index)).clone();
        if let Some(first) = self.insns[sink_to].first() {
            moved.at = first.at;
        }
        let moved = Arc::new(moved);
        // Identity follows the instruction: its values' uses name the first
        // identity, and `moved` is `one` in its new block.
        let first = self.canonical(one.id());
        self.canon.insert(moved.id(), first);
        IDENTITY_STEPS.with(|steps| steps.set(steps.get() + 1));
        self.owner.insert(first, sink_to);
        if let Some(defined) = &mut self.defined {
            defined.extend(one.defines.iter().map(|&value| (value, sink_to)));
        }
        self.insns[sink_to].insert(0, moved);
        self.changed = true;
        true
    }

    /// DEVIATE SINK-EXT (owner x86-m32, exit 2027-03-13; measured #8008
    /// 2026-11-07: x_idioms -Os -61 B; other programs identical; re-measure by
    /// 2027-01-14): moving the instruction at `index` out of `block` trades
    /// its result for the operands that die at it, and an instruction that
    /// clobbers registers follows it in `block`: the extra values would
    /// stay live across that clobber and be spilled. The pin sinks it
    /// (`isProfitableToSinkTo` counts no such cost outside a cycle).
    fn stretches_over_clobber(
        &self,
        block: usize,
        index: usize,
        one: &Insn,
    ) -> bool {
        if !self.spare_ranges {
            return false;
        }
        let me = self.canonical(one.id());
        let dying = one
            .uses
            .iter()
            .filter(|&&value| !self.stack_has(value))
            .filter(|&&value| {
                self.uses.get(&value).into_iter().flatten().all(|&used| matches!(used, Use::Insn(id) if id == me))
            })
            .count();
        dying > one.defines.len()
            && self.insns[block][index + 1..]
                .iter()
                .any(|next| !next.clobbers.is_empty() || !next.clobbers_high.is_empty())
    }

    /// `ProcessBlock`: the block bottom-up.
    fn process_block(
        &mut self,
        block: usize,
    ) {
        if self.cfg.succs[block].len() <= 1 || self.insns[block].is_empty() || !self.dom.is_reachable(block) {
            return;
        }
        let mut saw_store = false;
        for index in (0..self.insns[block].len()).rev() {
            self.sink_instruction(block, index, &mut saw_store);
        }
    }
}

/// `body` with what `MachineSinking::run` moves moved, the registers held at
/// once unbounded.
pub fn sunk(
    body: &LirBody,
    size: bool,
) -> LirBody {
    sunk_within(body, size, usize::MAX, None)
}

/// [`sunk`] with what a block on an edge costs, for a build for size.
pub fn sunk_priced(
    body: &LirBody,
    size: bool,
    bytes: SplitBytes,
) -> LirBody {
    sunk_within_ranges(body, size, usize::MAX, None, false, bytes)
}

/// `body` with what `MachineSinking::run` moves moved, no block to hold more
/// than `limit` values.
pub fn sunk_within(
    body: &LirBody,
    size: bool,
    limit: usize,
    classes: Option<&crate::backend::classes::RegisterClasses>,
) -> LirBody {
    sunk_within_ranges(body, size, limit, classes, false, SplitBytes::FREE)
}

/// [`sunk_within`], and with `spare_ranges` DEVIATE SINK-EXT.
pub fn sunk_within_ranges(
    body: &LirBody,
    size: bool,
    limit: usize,
    classes: Option<&crate::backend::classes::RegisterClasses>,
    spare_ranges: bool,
    split_bytes: SplitBytes,
) -> LirBody {
    // `ProcessBlock` (MachineSink.cpp#L959-L961) leaves a block with one
    // successor or fewer, or none of its own, at once: a body with no other
    // block has nothing to sink and no edge to split, and needs none of the
    // analyses the round builds.
    if !body.blocks.iter().any(|block| block.succ.len() > 1 && !block.insns.is_empty()) {
        return body.clone();
    }
    let mut body = body.clone();
    // Each round walks the blocks, then breaks the edges it marked; it ends
    // when nothing moved and nothing was marked.
    let mut before: Option<Sinker> = None;
    loop {
        let mut sinker = Sinker::new(&body, size, before.take());
        sinker.limit = limit;
        sinker.spare_ranges = spare_ranges;
        sinker.bytes = split_bytes;
        if let Some(classes) = classes {
            sinker.cheap_immediate = classes.cheap_move_immediate;
            sinker.cheap_row = classes.cheap_move_row;
            sinker.pinned = body
                .blocks
                .iter()
                .flat_map(|block| block.insns.iter())
                .filter(|one| {
                    one.what
                        .as_ref()
                        .is_some_and(
                            |what| {
                                let pins = classes.requirements(what);
                                !pins.is_empty() && pins.keys().all(|place| place.side != "dest")
                            },
                        )
                })
                .map(crate::backend::peephole::id)
                .collect();
        }
        for block in 0..sinker.cfg.len() {
            sinker.process_block(block);
        }
        sinker.price_pending();
        let marked = std::mem::take(&mut sinker.to_split);
        if !sinker.changed && marked.is_empty() {
            return body;
        }
        let blocks: Vec<Block> = body
            .blocks
            .iter()
            .enumerate()
            .map(|(number, block)| block.with_insns(sinker.insns[number].clone()))
            .collect();
        body = body.with_blocks(blocks);
        let mut broke = false;
        let mut seen = HashSet::default();
        for (from, to) in marked {
            if !seen.insert((from, to)) {
                continue;
            }
            if let Some((split, _)) = crate::backend::edges::split(&body, sinker.at[from], sinker.at[to]) {
                body = split;
                broke = true;
            }
        }
        if !broke && !sinker.changed {
            return body;
        }
        if !broke {
            before = Some(sinker);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    /// A store a target declares (arm64 names a `STR`'s cell as a source) is
    /// not safe to move and is a store seen: a post-indexed `strb`, which also
    /// defines its new base, read as a load and sank below a loop's exit
    /// branch (QB `run_file`: the last byte of a file name never stored; all
    /// 14 bench programs "File not found").
    #[test]
    fn test_a_declared_store_is_not_safe_to_move() {
        use crate::model::ir::{Held, Mem, Semantics};
        let what = Semantics {
            name: Some("STRB.post".into()),
            dests: vec![Loc::Held(Held { value: 4, width: 8, offset: 0 })],
            sources: vec![Loc::Held(Held { value: 1, width: 4, offset: 0 }), Loc::Mem(Mem::new(None, 8))],
            ..Semantics::new(Operation::Move)
        };
        let mut store = Insn::new(0, Some((0, 0)), Some(what), vec![4], vec![1]);
        let memory = crate::backend::lanes::Lanes::flags(crate::backend::lanes::Lanes::MEMORY);
        store.declared = Some((memory, memory));
        let mut saw_store = false;
        assert!(!safe_to_move(&store, false, &mut saw_store));
        assert!(saw_store, "a store seen");
    }

    use super::*;
    use crate::model::ir::{Held, Semantics};
    use crate::model::lir::{Insn, LirBlock};
    use crate::support::hash::IndexMap;

    fn held(value: u32) -> Loc {
        Loc::Held(Held { value, width: 4, offset: 0 })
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
        Arc::new(Insn::new(at, Some((at, at)), Some(what), defines, uses))
    }

    /// A store the target declares but no operand names (m68k's `move.l d0,
    /// (a0)+` defines only `a0`) was no store to `isSafeToMove`: it moved, and
    /// a load after it moved above it. Declared, it stays and keeps loads.
    #[test]
    fn test_a_declared_store_stays_and_keeps_loads_behind_it() {
        let store = |declared| {
            let one =
                insn(0, Operation::Binary, "store+", vec![held(20)], vec![held(2), held(1)], vec![20], vec![2, 1]);
            Insn { declared_store: declared, ..(*one).clone() }
        };
        let load = |declared| {
            let one = insn(1, Operation::Binary, "load", vec![held(10)], vec![held(3)], vec![10], vec![3]);
            Insn { declared_load: declared, ..(*one).clone() }
        };
        let walk = |declared| {
            let mut saw_store = false;
            let moves = (safe_to_move(&store(declared), false, &mut saw_store), saw_store);
            (moves, safe_to_move(&load(declared), false, &mut saw_store))
        };
        assert_eq!(walk(false), ((true, false), true), "the premise: undeclared, both move");
        assert_eq!(walk(true), ((false, true), false));
    }

    /// `if (n == 0)` on a long in a register pair tests `or v9, v2` and
    /// branches on its flags; the value v9 is read by nothing, so the `or` was
    /// sunk into a successor and the `je` read the flags of whatever ran last
    /// (tests/run/c/register_upper_half.c -mabi=watcom printed 1382385 for 9).
    #[test]
    fn test_an_instruction_whose_flags_the_branch_reads_stays_before_it() {
        let entry = LirBlock {
            succ: vec![1, 2].into(),
            ..LirBlock::new(
                0,
                vec![
                    insn(0, Operation::Move, "mov", vec![held(8)], vec![held(1)], vec![8], vec![1]),
                    insn(1, Operation::Binary, "or", vec![held(9)], vec![held(8), held(2)], vec![9], vec![8, 2]),
                    insn(2, Operation::Branch, "je", vec![], vec![], vec![], vec![]),
                ],
            )
        };
        let rest = |at: i64| {
            LirBlock::new(
                at,
                vec![
                    insn(
                        at,
                        Operation::Move,
                        "mov",
                        vec![held(20 + at as u32)],
                        vec![held(1)],
                        vec![20 + at as u32],
                        vec![1],
                    ),
                    insn(at, Operation::Return, "ret", vec![], vec![], vec![], vec![]),
                ],
            )
        };
        let mut body = LirBody::new(
            "flags",
            0,
            vec![entry.into(), rest(1).into(), rest(2).into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [1, 2].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let names: Vec<_> = sunk(&body, false).blocks[0]
            .insns
            .iter()
            .filter_map(|one| one.what.as_ref()?.name.as_deref().map(str::to_owned))
            .collect();
        assert_eq!(names, ["mov", "or", "je"], "the flag-setting or stays in its block");
    }

    /// `x = a * 7; if (y != y) x = NaN` compares with `fcom` and branches on
    /// `jp`: the compare's `sahf` sets the flags before the branch, so the
    /// `sub` above it is dead in flags and sinks into the arm that uses it.
    /// The pseudo declared no flags write, the `sub` stayed above the select
    /// and the loop paid three movs and a jmp per trip (sfm16_float_div m32
    /// -O2 with the select left to the DAG: 5607 -> 6801 instructions).
    #[test]
    fn test_flags_set_by_a_float_compare_make_the_flags_above_it_dead() {
        let imm = |value: i64| Loc::Imm(crate::model::ir::Imm { value, width: 4, address: None });
        let fcom = insn(1, Operation::Compare, "fcom", vec![], vec![held(3), held(4)], vec![], vec![3, 4]);
        let entry = LirBlock {
            succ: vec![1, 2].into(),
            ..LirBlock::new(
                0,
                vec![
                    insn(0, Operation::Binary, "sub", vec![held(9)], vec![held(1), held(2)], vec![9], vec![1, 2]),
                    fcom,
                    insn(2, Operation::Branch, "jp", vec![], vec![], vec![], vec![]),
                ],
            )
        };
        let arm = LirBlock::new(
            1,
            vec![
                insn(3, Operation::Move, "mov", vec![held(20)], vec![held(9)], vec![20], vec![9]),
                insn(6, Operation::Compare, "cmp", vec![], vec![held(20), imm(0)], vec![], vec![20]),
                insn(4, Operation::Return, "ret", vec![], vec![], vec![], vec![]),
            ],
        );
        // Neither successor reads the flags it is entered with: each sets its
        // own.
        let leaf = LirBlock::new(
            2,
            vec![
                insn(7, Operation::Compare, "cmp", vec![], vec![held(1), imm(0)], vec![], vec![1]),
                insn(5, Operation::Return, "ret", vec![], vec![], vec![], vec![]),
            ],
        );
        let mut body = LirBody::new(
            "fcom_flags",
            0,
            vec![entry.into(), arm.into(), leaf.into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [1, 2, 3, 4].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let after = sunk(&body, false);
        let names = |at: usize| -> Vec<String> {
            after.blocks[at]
                .insns
                .iter()
                .filter_map(|one| one.what.as_ref()?.name.as_deref().map(str::to_owned))
                .collect()
        };
        assert_eq!(names(0), ["fcom", "jp"], "the sub left the block that compares");
        assert_eq!(names(1), ["sub", "mov", "cmp", "ret"], "and runs in the arm that uses it");
    }

    /// An instruction sunk into a block that itself sinks it on is one
    /// instruction: what defines the values it reads sees it in its last block
    /// and follows it there. Sinking renamed every use of every value in the
    /// body on each move; the identity the uses name is now kept instead.
    #[test]
    fn test_what_a_sunk_instruction_reads_follows_it_to_its_last_block() {
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let jump = |at: i64| insn(at, Operation::Branch, "jcxz", vec![], vec![], vec![], vec![]);
        let ret = |at: i64| insn(at, Operation::Return, "ret", vec![], vec![], vec![], vec![]);
        let mov = |at: i64, to: u32, from: u32| {
            insn(at, Operation::Move, "mov", vec![held(to)], vec![held(from)], vec![to], vec![from])
        };
        let mut body = LirBody::new(
            "twice",
            0,
            vec![
                block(0, vec![1, 2], vec![mov(0, 1, 5), mov(1, 8, 1), jump(2)]).into(),
                block(1, vec![3, 4], vec![jump(3)]).into(),
                block(2, vec![], vec![ret(4)]).into(),
                block(3, vec![], vec![mov(5, 20, 8), ret(6)]).into(),
                block(4, vec![], vec![ret(7)]).into(),
            ],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [5].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let after = sunk(&body, false);
        let defines =
            |at: usize| -> Vec<u32> { after.blocks[at].insns.iter().flat_map(|one| one.defines.clone()).collect() };
        assert!(defines(0).is_empty() && defines(1).is_empty(), "both movs left blocks 0 and 1");
        assert!(defines(3).contains(&8) && defines(3).contains(&1), "and both are in block 3, where v8 is read");
    }

    /// Sinking renamed every use of every value in the body on each move, so n
    /// sinks over n instructions took n times n steps (d_faces -O2: 122,898
    /// map steps in 9 bodies). Counted, not timed: the steps are one a move.
    #[test]
    fn test_sinking_n_instructions_takes_a_number_of_steps_linear_in_n() {
        let steps_for = |n: u32| -> (usize, usize) {
            let block = |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock {
                succ: succ.into(),
                ..LirBlock::new(at, insns)
            };
            let jump = |at: i64| insn(at, Operation::Branch, "jcxz", vec![], vec![], vec![], vec![]);
            let ret = |at: i64| insn(at, Operation::Return, "ret", vec![], vec![], vec![], vec![]);
            let mov = |at: i64, to: u32, from: u32| {
                insn(at, Operation::Move, "mov", vec![held(to)], vec![held(from)], vec![to], vec![from])
            };
            let movs: Vec<_> = (0..n).map(|i| mov(i64::from(i), 100 + i, 5)).collect();
            let reads: Vec<_> = (0..n).map(|i| mov(1000 + i64::from(i), 200 + i, 100 + i)).collect();
            let mut first = movs;
            first.push(jump(500));
            let mut last = reads;
            last.push(ret(2000));
            let mut body = LirBody::new(
                "many",
                0,
                vec![
                    block(0, vec![1, 2], first).into(),
                    block(1, vec![3, 4], vec![jump(501)]).into(),
                    block(2, vec![], vec![ret(502)]).into(),
                    block(3, vec![], last).into(),
                    block(4, vec![], vec![ret(503)]).into(),
                ],
                IndexMap::default(),
                IndexMap::default(),
            );
            body.inputs = [5].into_iter().collect();
            body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
            IDENTITY_STEPS.with(|steps| steps.set(0));
            let after = sunk(&body, false);
            let moved = after.blocks[3].insns.len() - 1 - n as usize;
            (IDENTITY_STEPS.with(std::cell::Cell::get), moved)
        };
        let (small, _) = steps_for(10);
        let (large, _) = steps_for(40);
        assert!(small > 0, "the instructions sink");
        assert!(large <= 4 * small + 8, "4 times the instructions took {large} steps, 10 took {small}");
    }

    /// The flags a `cmp` sets may be read by a branch in the next block (one
    /// `cmp`, two branches): the def is live out and does not sink either.
    #[test]
    fn test_an_instruction_whose_flags_a_successor_reads_stays() {
        let entry = LirBlock {
            succ: vec![1, 2].into(),
            ..LirBlock::new(
                0,
                vec![
                    insn(0, Operation::Binary, "or", vec![held(9)], vec![held(1), held(2)], vec![9], vec![1, 2]),
                    insn(1, Operation::Branch, "jcxz", vec![], vec![], vec![], vec![]),
                ],
            )
        };
        let reader = LirBlock {
            succ: vec![2].into(),
            ..LirBlock::new(1, vec![insn(2, Operation::Branch, "je", vec![], vec![], vec![], vec![])])
        };
        let leaf = LirBlock::new(2, vec![insn(3, Operation::Return, "ret", vec![], vec![], vec![], vec![])]);
        let mut body = LirBody::new(
            "flags_out",
            0,
            vec![entry.into(), reader.into(), leaf.into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [1, 2].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let names: Vec<_> = sunk(&body, false).blocks[0]
            .insns
            .iter()
            .filter_map(|one| one.what.as_ref()?.name.as_deref().map(str::to_owned))
            .collect();
        assert_eq!(names, ["or", "jcxz"], "the or stays: its flags are read in the next block");
    }

    /// bench/mandel.nib -Os m16: the exit phi `[7, 32]` of the inner loop made
    /// its `mov ecx, 32` in the latch, run every trip (+3.9% clocks over the
    /// unrotated loop, +7 B). A build for size broke no edge; the edge that
    /// leaves a loop is broken now, and the constant is made once on it.
    #[test]
    fn test_in_a_size_build_a_constant_of_the_loop_exit_phi_leaves_the_latch() {
        let imm = |value: i64| Loc::Imm(crate::model::ir::Imm { value, width: 4, address: None });
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let branch = |at: i64, name: &str| insn(at, Operation::Branch, name, vec![], vec![], vec![], vec![]);
        let cmp = |at: i64| insn(at, Operation::Compare, "cmp", vec![], vec![held(1), imm(32)], vec![], vec![1]);
        let exit = LirBlock {
            phis: vec![crate::model::lir::Phi { result: 6, incoming: vec![(1, 2), (2, 5)] }].into(),
            ..LirBlock::new(3, vec![insn(30, Operation::Return, "ret", vec![], vec![], vec![], vec![])])
        };
        let mut body = LirBody::new(
            "latch",
            0,
            vec![
                block(0, vec![1], vec![insn(0, Operation::Move, "mov", vec![held(2)], vec![imm(0)], vec![2], vec![])])
                    .into(),
                block(1, vec![2, 3], vec![cmp(10), branch(11, "jbe")]).into(),
                block(
                    2,
                    vec![1, 3],
                    vec![
                        insn(20, Operation::Move, "mov", vec![held(5)], vec![imm(32)], vec![5], vec![]),
                        cmp(21),
                        branch(22, "jne"),
                    ],
                )
                .into(),
                exit.into(),
            ],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [1].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        body.odds.taken.insert((2, 3), (0.03 * crate::model::lir::BlockOdds::CERTAIN) as u32);
        body.odds.taken.insert((2, 1), (0.97 * crate::model::lir::BlockOdds::CERTAIN) as u32);
        let names = |body: &LirBody, at: i64| -> Vec<String> {
            body.blocks
                .iter()
                .find(|one| one.at == at)
                .expect("the block")
                .insns
                .iter()
                .filter_map(|one| one.what.as_ref()?.name.as_deref().map(str::to_owned))
                .collect()
        };
        let moved = sunk(&body, true);
        assert!(!names(&moved, 2).contains(&"mov".to_owned()), "the constant left the latch: {:?}", names(&moved, 2));
        assert!(moved.blocks.len() == 5, "and went into a block of its own on the exit edge");
    }

    /// QB image.c `imag_read` -Os: six checks each `return false` on failure, a
    /// constant the exit's phi takes. The pin sinks each into a block on its
    /// edge and branch folding makes the equal blocks one exit; each alone was
    /// priced against its own jump, so none was made and six `mov`s stayed
    /// above the branches (+28 B).
    #[test]
    fn test_in_a_size_build_equal_constants_of_one_phi_share_the_block_that_pays() {
        let imm = |value: i64| Loc::Imm(crate::model::ir::Imm { value, width: 4, address: None });
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let branch = |at: i64| insn(at, Operation::Branch, "jne", vec![], vec![], vec![], vec![]);
        let cmp = |at: i64| insn(at, Operation::Compare, "cmp", vec![], vec![held(1), imm(32)], vec![], vec![1]);
        let zero = |at: i64, value: u32| {
            insn(at, Operation::Move, "mov", vec![held(value)], vec![imm(0)], vec![value], vec![])
        };
        let exit = LirBlock {
            phis: vec![crate::model::lir::Phi { result: 20, incoming: vec![(0, 10), (1, 11), (2, 12), (4, 13)] }]
                .into(),
            ..LirBlock::new(3, vec![insn(30, Operation::Return, "ret", vec![], vec![], vec![], vec![])])
        };
        let mut body = LirBody::new(
            "checks",
            5,
            vec![
                block(5, vec![0], vec![]).into(),
                block(0, vec![3, 1], vec![zero(0, 10), cmp(1), branch(2)]).into(),
                block(1, vec![3, 2], vec![zero(10, 11), cmp(11), branch(12)]).into(),
                block(2, vec![3, 4], vec![zero(20, 12), cmp(21), branch(22)]).into(),
                exit.into(),
                block(
                    4,
                    vec![3],
                    vec![insn(40, Operation::Move, "mov", vec![held(13)], vec![imm(1)], vec![13], vec![])],
                )
                .into(),
            ],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [1].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        // A failure is the rarer way out of each check.
        for at in 0..3 {
            body.odds.taken.insert((at, 3), (0.2 * crate::model::lir::BlockOdds::CERTAIN) as u32);
        }
        // A jump as dear as one copy: no block pays alone; three equal ones
        // leave one block between them, and each spares its copy.
        let bytes = SplitBytes { jump: 2, copy: 2, op: 2, copies_per_value: 1 };
        let moved = sunk_priced(&body, true, bytes);
        assert_eq!(moved.blocks.len(), 9, "a block on each of the three edges");
        let dear = SplitBytes { jump: 6, ..bytes };
        assert_eq!(sunk_priced(&body, true, dear).blocks.len(), 6, "three copies spare no more than a jump of six");
    }

    /// arm64 sieve -Os: two equal `return 0` blocks, one out of the entry that
    /// shrink-wrapping leaves without the frame, were priced as one; they
    /// stayed two and the function grew by two instructions (52, not 50).
    /// The entry's own exit is priced alone.
    #[test]
    fn test_in_a_size_build_the_entry_exit_to_a_return_is_not_priced_as_one_with_the_others() {
        let imm = |value: i64| Loc::Imm(crate::model::ir::Imm { value, width: 4, address: None });
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let branch = |at: i64| insn(at, Operation::Branch, "jne", vec![], vec![], vec![], vec![]);
        let cmp = |at: i64| insn(at, Operation::Compare, "cmp", vec![], vec![held(1), imm(32)], vec![], vec![1]);
        let zero = |at: i64, value: u32| {
            insn(at, Operation::Move, "mov", vec![held(value)], vec![imm(0)], vec![value], vec![])
        };
        let exit = LirBlock {
            phis: vec![crate::model::lir::Phi { result: 20, incoming: vec![(0, 10), (1, 11), (2, 12), (4, 13)] }]
                .into(),
            ..LirBlock::new(3, vec![insn(30, Operation::Return, "ret", vec![], vec![], vec![], vec![])])
        };
        let mut body = LirBody::new(
            "checks",
            0,
            vec![
                block(0, vec![3, 1], vec![zero(0, 10), cmp(1), branch(2)]).into(),
                block(1, vec![3, 2], vec![zero(10, 11), cmp(11), branch(12)]).into(),
                block(2, vec![3, 4], vec![zero(20, 12), cmp(21), branch(22)]).into(),
                exit.into(),
                block(
                    4,
                    vec![3],
                    vec![insn(40, Operation::Move, "mov", vec![held(13)], vec![imm(1)], vec![13], vec![])],
                )
                .into(),
            ],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [1].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        // A failure is the rarer way out of each check.
        for at in 0..3 {
            body.odds.taken.insert((at, 3), (0.2 * crate::model::lir::BlockOdds::CERTAIN) as u32);
        }
        // A jump as dear as one copy: no block pays alone; three equal ones
        // leave one block between them, and each spares its copy.
        let bytes = SplitBytes { jump: 2, copy: 2, op: 2, copies_per_value: 1 };
        let moved = sunk_priced(&body, true, bytes);
        assert_eq!(moved.blocks.len(), 7, "a block on the two edges that leave after the entry, none on the entry's");
    }

    /// x_collatz -Os m32: `x & 1 ? 3x + 1 : x >> 1` in a loop computed the
    /// `shr` above the test and copied it, where the pin sinks it into a block
    /// on the edge it alone takes (inner loop 10 instructions against 4). A
    /// size build broke no edge inside a loop.
    #[test]
    fn test_in_a_size_build_an_instruction_of_a_loop_sinks_onto_its_critical_edge() {
        let imm = |value: i64| Loc::Imm(crate::model::ir::Imm { value, width: 4, address: None });
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let phi = |result: u32, incoming: Vec<(i64, u32)>| crate::model::lir::Phi { result, incoming };
        let header = LirBlock {
            phis: vec![phi(2, vec![(0, 1), (3, 5)])].into(),
            ..block(
                1,
                vec![2, 3],
                vec![
                    insn(10, Operation::Binary, "shr", vec![held(3)], vec![held(2), imm(1)], vec![3], vec![2]),
                    insn(11, Operation::Compare, "test", vec![], vec![held(2), imm(1)], vec![], vec![2]),
                    insn(12, Operation::Branch, "je", vec![], vec![], vec![], vec![]),
                ],
            )
        };
        let join = LirBlock {
            phis: vec![phi(5, vec![(2, 4), (1, 3)])].into(),
            ..block(
                3,
                vec![1, 4],
                vec![
                    insn(30, Operation::Compare, "cmp", vec![], vec![held(5), imm(1)], vec![], vec![5]),
                    insn(31, Operation::Branch, "jne", vec![], vec![], vec![], vec![]),
                ],
            )
        };
        let mut body = LirBody::new(
            "collatz",
            0,
            vec![
                block(0, vec![1], vec![insn(0, Operation::Move, "mov", vec![held(1)], vec![imm(7)], vec![1], vec![])])
                    .into(),
                header.into(),
                block(
                    2,
                    vec![3],
                    vec![insn(20, Operation::Binary, "lea", vec![held(4)], vec![held(2), imm(1)], vec![4], vec![2])],
                )
                .into(),
                join.into(),
                block(4, vec![], vec![insn(40, Operation::Return, "ret", vec![], vec![], vec![], vec![])]).into(),
            ],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let moved = sunk(&body, true);
        let header: Vec<_> = moved.blocks[1]
            .insns
            .iter()
            .filter_map(|one| one.what.as_ref()?.name.as_deref().map(str::to_owned))
            .collect();
        assert!(!header.iter().any(|name| &**name == "shr"), "the shr left the header: {header:?}");
        assert_eq!(moved.blocks.len(), 6, "and went into a block of its own on the edge to the join");
    }

    /// QB `parity/branch` -Os bq32: `v < 0 ? v * 7 + 3 : v * 5 - 9` computed
    /// the `shl`, `sub` and `add` of the first arm above the test, because
    /// a size build broke no edge outside a loop; the pin splits the
    /// critical edge and sinks them (47 instructions against 30 in the old
    /// selector's listing).
    #[test]
    fn test_in_a_size_build_an_instruction_outside_a_loop_sinks_onto_its_critical_edge() {
        let imm = |value: i64| Loc::Imm(crate::model::ir::Imm { value, width: 4, address: None });
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let phi = |result: u32, incoming: Vec<(i64, u32)>| crate::model::lir::Phi { result, incoming };
        let entry = block(
            1,
            vec![2, 3],
            vec![
                insn(10, Operation::Binary, "shl", vec![held(3)], vec![held(2), imm(3)], vec![3], vec![2]),
                insn(13, Operation::Binary, "add", vec![held(6)], vec![held(3), imm(3)], vec![6], vec![3]),
                insn(11, Operation::Compare, "test", vec![], vec![held(2), imm(1)], vec![], vec![2]),
                insn(12, Operation::Branch, "je", vec![], vec![], vec![], vec![]),
            ],
        );
        let join = LirBlock {
            phis: vec![phi(5, vec![(2, 4), (1, 6)])].into(),
            ..block(
                3,
                vec![4],
                vec![
                    insn(30, Operation::Compare, "cmp", vec![], vec![held(5), imm(1)], vec![], vec![5]),
                    insn(31, Operation::Branch, "jne", vec![], vec![], vec![], vec![]),
                ],
            )
        };
        let mut body = LirBody::new(
            "branch",
            1,
            vec![
                entry.into(),
                block(
                    2,
                    vec![3],
                    vec![insn(20, Operation::Binary, "lea", vec![held(4)], vec![held(2), imm(1)], vec![4], vec![2])],
                )
                .into(),
                join.into(),
                block(4, vec![], vec![insn(41, Operation::Return, "ret", vec![], vec![], vec![], vec![])]).into(),
            ],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [2].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let moved = sunk(&body, true);
        let above: Vec<_> = moved.blocks[0]
            .insns
            .iter()
            .filter_map(|one| one.what.as_ref()?.name.as_deref().map(str::to_owned))
            .collect();
        assert!(!above.iter().any(|name| &**name == "shl"), "the shl left the block of the test: {above:?}");
        assert_eq!(moved.blocks.len(), 5, "and went into a block of its own on the edge to the join");
        // DEVIATE EDGE-SPLIT-OS: the block must pay for its jump in the copies
        // it spares (one here); QB gline.c -Os +32 B with every split.
        let priced =
            |jump: i64| sunk_priced(&body, true, SplitBytes { jump, copy: 2, op: 2, copies_per_value: 1 }).blocks.len();
        assert_eq!(priced(2), 4, "a jump as dear as the copy it spares saves nothing: no block");
        assert_eq!(priced(1), 5, "a jump the copy more than pays for: the block");
    }

    /// `x > 65520 ? x - 65521 : x` in a build for size: the `add` was computed
    /// above the branch and copied in the arm (`lea; cmp; jbe; mov`, x_adler
    /// -Os 13 to 17 instructions a trip), because only an instruction that
    /// read nothing moved. Its operand is read by the phi on the other
    /// edge, so moving it into the arm extends nothing.
    #[test]
    fn test_in_a_size_build_an_instruction_whose_operand_lives_on_moves() {
        let imm = |value: i64| Loc::Imm(crate::model::ir::Imm { value, width: 4, address: None });
        let entry = LirBlock {
            succ: vec![1, 2].into(),
            ..LirBlock::new(
                0,
                vec![
                    insn(0, Operation::Binary, "add", vec![held(3)], vec![held(1), imm(-65521)], vec![3], vec![1]),
                    insn(1, Operation::Compare, "cmp", vec![], vec![held(1), imm(65520)], vec![], vec![1]),
                    insn(2, Operation::Branch, "jbe", vec![], vec![], vec![], vec![]),
                ],
            )
        };
        let arm = LirBlock {
            succ: vec![2].into(),
            ..LirBlock::new(1, vec![insn(3, Operation::Move, "mov", vec![held(5)], vec![held(2)], vec![5], vec![2])])
        };
        let join = LirBlock {
            phis: vec![crate::model::lir::Phi { result: 4, incoming: vec![(1, 3), (0, 1)] }].into(),
            ..LirBlock::new(2, vec![insn(4, Operation::Move, "mov", vec![held(6)], vec![held(4)], vec![6], vec![4])])
        };
        let mut body = LirBody::new(
            "adler",
            0,
            vec![entry.into(), arm.into(), join.into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [1, 2].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let names = |body: &LirBody, block: usize| -> Vec<String> {
            body.blocks[block]
                .insns
                .iter()
                .filter_map(|one| one.what.as_ref()?.name.as_deref().map(str::to_owned))
                .collect()
        };
        // The premise: no block reads the flags the add sets.
        assert_eq!(Sinker::new(&body, true, None).flags_live_in, [false, false, false]);
        let moved = sunk(&body, true);
        assert_eq!(names(&moved, 0), ["cmp", "jbe"], "the add left the block");
        assert_eq!(names(&moved, 1), ["add", "mov"], "and went into the arm");
    }

    /// qcport pl_trace -Os +125 bytes: an `fsub` moved into an arm took its two
    /// operands, loaded in the entry, across the edge, and the stackifier
    /// held them in memory (`fld; fstp` pairs for what were `fsub m` folds).
    /// It moves now (numbered row M4, below).
    #[test]
    fn test_in_a_size_build_an_instruction_whose_operand_dies_in_the_block_moves() {
        let imm = |value: i64| Loc::Imm(crate::model::ir::Imm { value, width: 4, address: None });
        let wide = |value: u32| Loc::Held(Held { value, width: 10, offset: 0 });
        let entry = LirBlock {
            succ: vec![1, 2].into(),
            ..LirBlock::new(
                0,
                vec![
                    insn(0, Operation::FloatArith, "fsub", vec![wide(3)], vec![wide(7), wide(8)], vec![3], vec![7, 8]),
                    insn(1, Operation::Compare, "cmp", vec![], vec![held(1), imm(65520)], vec![], vec![1]),
                    insn(2, Operation::Branch, "jbe", vec![], vec![], vec![], vec![]),
                ],
            )
        };
        let arm = LirBlock {
            succ: vec![2].into(),
            ..LirBlock::new(1, vec![insn(3, Operation::Move, "mov", vec![wide(5)], vec![wide(3)], vec![5], vec![3])])
        };
        let join = LirBlock {
            phis: vec![crate::model::lir::Phi { result: 4, incoming: vec![(1, 3), (0, 7)] }].into(),
            ..LirBlock::new(2, vec![insn(4, Operation::Move, "mov", vec![wide(6)], vec![wide(4)], vec![6], vec![4])])
        };
        let mut body = LirBody::new(
            "trace",
            0,
            vec![entry.into(), arm.into(), join.into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [1, 7, 8].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let names = |body: &LirBody, block: usize| -> Vec<String> {
            body.blocks[block]
                .insns
                .iter()
                .filter_map(|one| one.what.as_ref()?.name.as_deref().map(str::to_owned))
                .collect()
        };
        assert_eq!(Sinker::new(&body, true, None).flags_live_in, [false, false, false]);
        let moved = sunk(&body, true);
        assert_eq!(names(&moved, 0), ["cmp", "jbe"], "the fsub moved, as the pin has it");
    }

    /// A sum of two dying values sank past the branch beside a call: both
    /// operands stayed live across the call and were spilled (x_idioms -Os,
    /// 13 results spilled, +61 B). With the size rule on it stays before the
    /// call; with it off the pin's sink moves it.
    #[test]
    fn test_in_a_size_build_a_sum_of_dying_values_stays_before_a_call() {
        let call = {
            let mut one = (*insn(1, Operation::Move, "mov", vec![held(6)], vec![held(9)], vec![6], vec![9])).clone();
            one.clobbers.insert(llrm_lir::registers::RegId::from_raw(0));
            Arc::new(one)
        };
        let entry = LirBlock {
            succ: vec![1, 2].into(),
            ..LirBlock::new(
                0,
                vec![
                    insn(
                        0,
                        Operation::FloatArith,
                        "fadd",
                        vec![held(10)],
                        vec![held(1), held(2)],
                        vec![10],
                        vec![1, 2],
                    ),
                    call,
                    insn(5, Operation::Compare, "cmp", vec![], vec![held(3), held(4)], vec![], vec![3, 4]),
                    insn(2, Operation::Branch, "jbe", vec![], vec![], vec![], vec![]),
                ],
            )
        };
        let arm = LirBlock {
            succ: vec![2].into(),
            ..LirBlock::new(1, vec![insn(3, Operation::Move, "mov", vec![held(5)], vec![held(10)], vec![5], vec![10])])
        };
        let join = LirBlock::new(2, vec![insn(4, Operation::Return, "ret", vec![], vec![], vec![], vec![])]);
        let mut body = LirBody::new(
            "chain",
            0,
            vec![entry.into(), arm.into(), join.into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [1, 2, 3, 4, 9].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let first = |body: &LirBody| body.blocks[0].insns.first().and_then(|one| one.what.as_ref()?.name.clone());
        assert_ne!(first(&sunk_within(&body, true, usize::MAX, None)).as_deref(), Some("fadd"), "the pin sinks it");
        let spared = sunk_within_ranges(&body, true, usize::MAX, None, true, SplitBytes::FREE);
        assert_eq!(first(&spared).as_deref(), Some("fadd"), "the size rule keeps it");
    }

    /// x_collatz ran `lea edi,[ecx+ecx*2]` on every trip of its inner loop,
    /// above the branch whose odd arm alone read it: the sinker took the
    /// `lea`'s address operand for a memory read and refused to move it
    /// past the branch. The pin's sunk it.
    #[test]
    fn test_a_lea_is_not_a_load_and_sinks_past_a_branch() {
        use crate::model::ir::Mem;
        let cell = Mem { base: Some(Held { value: 1, width: 4, offset: 0 }), ..Mem::new(None, 4) };
        let imm = |value: i64| Loc::Imm(crate::model::ir::Imm { value, width: 4, address: None });
        let entry = LirBlock {
            succ: vec![1, 2].into(),
            ..LirBlock::new(
                0,
                vec![
                    insn(0, Operation::Address, "lea", vec![held(3)], vec![Loc::Mem(cell)], vec![3], vec![1]),
                    insn(1, Operation::Compare, "cmp", vec![], vec![held(2), imm(5)], vec![], vec![2]),
                    insn(2, Operation::Branch, "jbe", vec![], vec![], vec![], vec![]),
                ],
            )
        };
        let arm = LirBlock {
            succ: vec![2].into(),
            ..LirBlock::new(1, vec![insn(3, Operation::Move, "mov", vec![held(5)], vec![held(3)], vec![5], vec![3])])
        };
        let join = LirBlock::new(2, vec![insn(4, Operation::Return, "ret", vec![], vec![], vec![], vec![])]);
        let mut body = LirBody::new(
            "collatz",
            0,
            vec![entry.into(), arm.into(), join.into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [1, 2].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let names = |body: &LirBody, block: usize| -> Vec<String> {
            body.blocks[block]
                .insns
                .iter()
                .filter_map(|one| one.what.as_ref()?.name.as_deref().map(str::to_owned))
                .collect()
        };
        let moved = sunk(&body, false);
        assert_eq!(names(&moved, 0), ["cmp", "jbe"], "the lea left the block");
        assert_eq!(names(&moved, 1), ["lea", "mov"], "and went into the arm");
    }

    /// `v = mov sp` (an `llvm.stacksave`) sank past the alloca's write of `sp`
    /// into the arm that restores it, so the restore freed nothing and each
    /// trip's array sat lower (tests/run/c/vla_loop_stack_restored.c x86_64
    /// -O2 printed `0 0 0 1 1 1 93`).
    #[test]
    fn test_a_read_of_the_stack_pointer_stays_above_its_write() {
        use llrm_lir::registers::RegId;

        use crate::model::ir::Reg;
        let sp = || Loc::Reg(Reg { register: RegId::SP, width: 2 });
        let imm = |value: i64| Loc::Imm(crate::model::ir::Imm { value, width: 2, address: None });
        let entry = LirBlock {
            succ: vec![1, 2].into(),
            ..LirBlock::new(
                0,
                vec![
                    insn(0, Operation::Move, "mov", vec![held(3)], vec![sp()], vec![3], vec![]),
                    insn(1, Operation::Binary, "sub", vec![sp()], vec![sp(), imm(16)], vec![], vec![]),
                    insn(2, Operation::Compare, "cmp", vec![], vec![held(2), imm(5)], vec![], vec![2]),
                    insn(3, Operation::Branch, "jbe", vec![], vec![], vec![], vec![]),
                ],
            )
        };
        let arm = LirBlock {
            succ: vec![2].into(),
            ..LirBlock::new(1, vec![insn(4, Operation::Move, "mov", vec![sp()], vec![held(3)], vec![], vec![3])])
        };
        let join = LirBlock::new(2, vec![insn(5, Operation::Return, "ret", vec![], vec![], vec![], vec![])]);
        let mut body = LirBody::new(
            "vla",
            0,
            vec![entry.into(), arm.into(), join.into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [2].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let moved = sunk(&body, false);
        let first = |block: usize| moved.blocks[block].insns.first().and_then(|one| one.what.as_ref()?.name.clone());
        assert_eq!(first(0).as_deref(), Some("mov"), "the save stays above the `sub sp`");
        assert_eq!(moved.blocks[1].insns.len(), 1, "and the arm holds only the restore");
    }

    /// The same, with the operand read again in the arm: the `add` then needs
    /// a copy there (`mov; add` for the `lea` it was: bench/control -Os +2
    /// bytes). The pin sinks it, and so does a build for size (the rule that
    /// kept it was DEVIATE M4: x_collatz -Os +17% clocks).
    #[test]
    fn test_in_a_size_build_an_instruction_whose_operand_is_read_below_moves() {
        let imm = |value: i64| Loc::Imm(crate::model::ir::Imm { value, width: 4, address: None });
        let entry = LirBlock {
            succ: vec![1, 2].into(),
            ..LirBlock::new(
                0,
                vec![
                    insn(0, Operation::Binary, "add", vec![held(3)], vec![held(1), imm(7)], vec![3], vec![1]),
                    insn(1, Operation::Compare, "cmp", vec![], vec![held(2), imm(0)], vec![], vec![2]),
                    insn(2, Operation::Branch, "je", vec![], vec![], vec![], vec![]),
                ],
            )
        };
        let arm = LirBlock {
            succ: vec![2].into(),
            ..LirBlock::new(1, vec![insn(3, Operation::Move, "mov", vec![held(5)], vec![held(1)], vec![5], vec![1])])
        };
        let join = LirBlock {
            phis: vec![crate::model::lir::Phi { result: 4, incoming: vec![(1, 3), (0, 2)] }].into(),
            ..LirBlock::new(2, vec![insn(4, Operation::Move, "mov", vec![held(6)], vec![held(4)], vec![6], vec![4])])
        };
        let mut body = LirBody::new(
            "stays",
            0,
            vec![entry.into(), arm.into(), join.into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [1, 2].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let names = |body: &LirBody, block: usize| -> Vec<String> {
            body.blocks[block]
                .insns
                .iter()
                .filter_map(|one| one.what.as_ref()?.name.as_deref().map(str::to_owned))
                .collect()
        };
        assert_eq!(Sinker::new(&body, true, None).flags_live_in, [false, false, false]);
        let moved = sunk(&body, true);
        assert_eq!(names(&moved, 0), ["cmp", "je"], "the add moved, as the pin has it");
        // Outside a build for size it moves, so the premise is the rule's.
        assert_eq!(names(&sunk(&body, false), 0), ["cmp", "je"], "the premise: it can move");
    }

    /// The operand is read below the arm, in the join (a loop's next trip reads
    /// it as well): the `add` needs a copy in the arm (bench/parity/control
    /// -Os, `lea esi, [ebx+7]` made `mov; add`); it moves all the same, as the
    /// pin has it.
    #[test]
    fn test_in_a_size_build_an_instruction_whose_operand_is_live_out_of_the_arm_moves() {
        let imm = |value: i64| Loc::Imm(crate::model::ir::Imm { value, width: 4, address: None });
        let entry = LirBlock {
            succ: vec![1, 2].into(),
            ..LirBlock::new(
                0,
                vec![
                    insn(0, Operation::Binary, "add", vec![held(3)], vec![held(1), imm(7)], vec![3], vec![1]),
                    insn(1, Operation::Compare, "cmp", vec![], vec![held(2), imm(0)], vec![], vec![2]),
                    insn(2, Operation::Branch, "je", vec![], vec![], vec![], vec![]),
                ],
            )
        };
        let arm = LirBlock {
            succ: vec![2].into(),
            ..LirBlock::new(1, vec![insn(3, Operation::Move, "mov", vec![held(5)], vec![held(2)], vec![5], vec![2])])
        };
        let join = LirBlock {
            phis: vec![crate::model::lir::Phi { result: 4, incoming: vec![(1, 3), (0, 2)] }].into(),
            ..LirBlock::new(2, vec![insn(4, Operation::Move, "mov", vec![held(6)], vec![held(1)], vec![6], vec![1])])
        };
        let mut body = LirBody::new(
            "live_out",
            0,
            vec![entry.into(), arm.into(), join.into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [1, 2].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let names = |body: &LirBody, block: usize| -> Vec<String> {
            body.blocks[block]
                .insns
                .iter()
                .filter_map(|one| one.what.as_ref()?.name.as_deref().map(str::to_owned))
                .collect()
        };
        assert_eq!(names(&sunk(&body, true), 0), ["cmp", "je"], "the add moved, as the pin has it");
        assert_eq!(names(&sunk(&body, false), 0), ["cmp", "je"], "the premise: it can move");
    }

    /// A load in a loop, read only in the exit that the loop's two paths both
    /// reach, was left in the loop whatever lay between (was DEVIATE M1,
    /// retired: the pin sinks it when `hasStoreBetween` finds none,
    /// MachineSink.cpp:1902). With a store on the way it stays, unless both say
    /// what they reach and it is another object (`mayAlias`; every store
    /// counted before).
    #[test]
    fn test_a_load_goes_along_a_critical_edge_past_no_store() {
        use crate::model::ir::Mem;
        let cell = Mem { base: Some(Held { value: 1, width: 4, offset: 0 }), ..Mem::new(None, 4) };
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let jump = |at: i64| insn(at, Operation::Branch, "jcxz", vec![], vec![], vec![], vec![]);
        let reaches = |one: Arc<Insn>, slot: i64, store: bool| -> Arc<Insn> {
            let mut one = (*one).clone();
            one.memory = Some(crate::model::memref::MemRef {
                object: Some(llrm_analysis::placealias::Object::Frame { id: slot, fixed: false }),
                offset: Some(0),
                bytes: Some(4),
                store,
            });
            Arc::new(one)
        };
        let build = |between: Arc<Insn>, load_slot: Option<i64>| {
            // entry -> head; head -> latch | exit; latch -> head | side; side
            // -> exit.
            let mut body = LirBody::new(
                "critical",
                0,
                vec![
                    block(0, vec![1], vec![]).into(),
                    block(
                        1,
                        vec![2, 4],
                        vec![
                            {
                                let load = insn(
                                    10,
                                    Operation::Move,
                                    "mov",
                                    vec![held(3)],
                                    vec![Loc::Mem(cell.clone())],
                                    vec![3],
                                    vec![1],
                                );
                                load_slot.map_or(load.clone(), |slot| reaches(load, slot, false))
                            },
                            jump(11),
                        ],
                    )
                    .into(),
                    block(2, vec![1, 3], vec![jump(12)]).into(),
                    block(3, vec![4], vec![between]).into(),
                    block(
                        4,
                        vec![],
                        vec![
                            insn(13, Operation::Move, "mov", vec![held(5)], vec![held(3)], vec![5], vec![3]),
                            insn(14, Operation::Return, "ret", vec![], vec![], vec![], vec![]),
                        ],
                    )
                    .into(),
                ],
                IndexMap::default(),
                IndexMap::default(),
            );
            body.inputs = [1].into_iter().collect();
            body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
            sunk(&body, false)
        };
        let nop = insn(15, Operation::Move, "mov", vec![held(6)], vec![held(1)], vec![6], vec![1]);
        let store = insn(15, Operation::Move, "mov", vec![Loc::Mem(cell.clone())], vec![held(1)], vec![], vec![1]);
        let loads = |body: &LirBody, at: usize| body.blocks[at].insns.iter().any(|one| one.defines.contains(&3));
        let clear = build(nop, None);
        assert!(loads(&clear, 4) && !loads(&clear, 1), "no store between: the load left the loop");
        let blocked = build(store.clone(), None);
        assert!(loads(&blocked, 1) && !loads(&blocked, 4), "a store between: the load stays");
        let elsewhere = build(reaches(store.clone(), 2, true), Some(1));
        assert!(loads(&elsewhere, 4) && !loads(&elsewhere, 1), "a store to another object: the load left the loop");
        let there = build(reaches(store, 1, true), Some(1));
        assert!(loads(&there, 1) && !loads(&there, 4), "a store to its object: the load stays");
    }

    /// The edge a loop is left by is split-worthy (at most the pin's 40
    /// percent), the edge back into it is not: they come from the body's
    /// odds through `MachineBranchProbabilityInfo`, as the pin asks it, not
    /// from a walk of the sinker's own.
    #[test]
    fn test_a_loop_exit_is_under_the_split_threshold_and_its_back_edge_is_over() {
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let jump = |at: i64| insn(at, Operation::Branch, "jcxz", vec![], vec![], vec![], vec![]);
        let ret = |at: i64| insn(at, Operation::Return, "ret", vec![], vec![], vec![], vec![]);
        let mut body = LirBody::new(
            "loop",
            0,
            vec![
                block(0, vec![1], vec![]).into(),
                block(1, vec![1, 2], vec![jump(1)]).into(),
                block(2, vec![], vec![ret(2)]).into(),
            ],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        body.odds.taken.insert((1, 2), (0.1 * crate::model::lir::BlockOdds::CERTAIN) as u32);
        body.odds.taken.insert((1, 1), (0.9 * crate::model::lir::BlockOdds::CERTAIN) as u32);
        let odds = edge_probabilities(&body, &MachineBranchProbabilityInfo::of(&body));
        assert!(odds[&(1, 2)] <= SPLIT_EDGE_PROBABILITY_THRESHOLD, "the exit");
        assert!(odds[&(1, 1)] > SPLIT_EDGE_PROBABILITY_THRESHOLD, "the back edge");
    }

    /// The `if (a > 0) r = g(b)` shape: the entry makes the constant 7 that
    /// only the join's phi reads on the edge past the arm. `edge` is the
    /// odds of that edge. At most the pin's 40 percent (it is 37.5 for
    /// `icmp sgt a, 0`: `llc -O2 -stop-after=machine-sink`, the constant in
    /// a block of its own) the cheap constant is made on the edge; at 50 it
    /// stays in the entry.
    fn constant_past_an_arm(edge: f64) -> LirBody {
        let imm = |value: i64| Loc::Imm(crate::model::ir::Imm { value, width: 4, address: None });
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let entry = block(
            0,
            vec![1, 2],
            vec![
                insn(0, Operation::Move, "mov", vec![held(3)], vec![imm(7)], vec![3], vec![]),
                insn(1, Operation::Compare, "cmp", vec![], vec![held(1), imm(0)], vec![], vec![1]),
                insn(2, Operation::Branch, "jle", vec![], vec![], vec![], vec![]),
            ],
        );
        let arm =
            block(1, vec![2], vec![insn(3, Operation::Move, "mov", vec![held(4)], vec![held(1)], vec![4], vec![1])]);
        let join = LirBlock {
            phis: vec![crate::model::lir::Phi { result: 5, incoming: vec![(0, 3), (1, 4)] }].into(),
            ..block(2, vec![], vec![insn(4, Operation::Return, "ret", vec![], vec![held(5)], vec![], vec![5])])
        };
        let mut body = LirBody::new(
            "past",
            0,
            vec![entry.into(), arm.into(), join.into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.inputs = [1].into_iter().collect();
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let certain = crate::model::lir::BlockOdds::CERTAIN;
        body.odds.taken.insert((0, 2), (edge * certain) as u32);
        body.odds.taken.insert((0, 1), ((1.0 - edge) * certain) as u32);
        body
    }

    fn made_in_entry(body: &LirBody) -> bool {
        body.blocks[0].insns.iter().any(|one| one.what.as_ref().is_some_and(|what| what.name.as_deref() == Some("mov")))
    }

    #[test]
    fn test_a_constant_made_in_the_entry_goes_onto_a_split_edge_of_at_most_40_percent() {
        let moved = sunk(&constant_past_an_arm(0.375), false);
        assert!(!made_in_entry(&moved), "the constant is made before the branch that skips its use");
        assert_eq!(moved.blocks.len(), 4, "a block on the edge to the join");
        let edge = moved.blocks.iter().find(|block| ![0, 1, 2].contains(&block.at)).expect("the edge block");
        assert!(edge.insns.iter().any(|one| one.what.as_ref().is_some_and(|what| what.name.as_deref() == Some("mov"))));
    }

    /// The control: at 50 percent the edge is not worth a block for a constant.
    #[test]
    fn test_a_constant_made_in_the_entry_stays_when_its_edge_is_over_40_percent() {
        let moved = sunk(&constant_past_an_arm(0.5), false);
        assert!(made_in_entry(&moved));
        assert_eq!(moved.blocks.len(), 3);
    }

    /// `isAsCheapAsAMove` asked x86's rule of every target: `movabs` was
    /// never cheap, so AArch64's `movz x0, #1, lsl #32` (one instruction)
    /// was split out at any probability. The target's rule decides now.
    #[test]
    fn test_the_target_decides_whether_a_constant_is_cheap() {
        let wide = |value: i64| {
            insn(
                0,
                Operation::Move,
                "mov",
                vec![Loc::Held(Held { value: 1, width: 8, offset: 0 })],
                vec![Loc::Imm(crate::model::ir::Imm { value, width: 8, address: None })],
                vec![1],
                vec![],
            )
        };
        let one_move = wide(0x1_0000_0000);
        assert!(
            !as_cheap_as_a_move_named(&one_move, llrm_target::x86_cheap_move_immediate, |_| false),
            "x86: a movabs"
        );
        assert!(
            as_cheap_as_a_move_named(&one_move, |_, _| true, |_| false),
            "a target whose constant is one instruction"
        );
        assert!(as_cheap_as_a_move_named(&wide(7), llrm_target::x86_cheap_move_immediate, |_| false));
    }

    /// The sink asked a graph of the body for its frequencies, another for its
    /// edge probabilities, and found its loops a third and fourth time
    /// (`loops`, `irreducible`): d_faces, 9 rounds, 4 M instructions. One
    /// graph and one cycle info feed all of them. Counted, not timed.
    #[test]
    fn test_a_round_of_the_sink_builds_one_graph_of_the_body() {
        let jump = |at: i64| insn(at, Operation::Branch, "jcxz", vec![], vec![], vec![], vec![]);
        let ret = |at: i64| insn(at, Operation::Return, "ret", vec![], vec![], vec![], vec![]);
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let mut body = LirBody::new(
            "loop",
            0,
            vec![
                block(0, vec![1], vec![]).into(),
                block(1, vec![1, 2], vec![jump(1)]).into(),
                block(2, vec![], vec![ret(2)]).into(),
            ],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let before = crate::liveness::blockfrequency::GRAPH_BUILDS.with(std::cell::Cell::get);
        let _ = Sinker::new(&body, false, None);
        let built = crate::liveness::blockfrequency::GRAPH_BUILDS.with(std::cell::Cell::get) - before;
        assert_eq!(built, 1, "graphs built for one round");
    }

    /// A body without a block of two successors has nothing the sink can move
    /// (`ProcessBlock` returns at once for each of its blocks), yet every
    /// round built a graph, dominators, frequencies and liveness for it:
    /// memory_expansion's `MachineSink` was 34.0 M against the pin's 3.9 M.
    /// Counted, not timed.
    #[test]
    fn test_a_body_without_a_branch_builds_no_analyses() {
        let ret = |at: i64| insn(at, Operation::Return, "ret", vec![], vec![], vec![], vec![]);
        let jump = |at: i64| insn(at, Operation::Branch, "jcxz", vec![], vec![], vec![], vec![]);
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let body = |blocks: Vec<LirBlock>| {
            let mut body = LirBody::new("f", 0, blocks.into_iter().collect(), IndexMap::default(), IndexMap::default());
            body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
            body
        };
        let graphs = |body: &LirBody| {
            let before = crate::liveness::blockfrequency::GRAPH_BUILDS.with(std::cell::Cell::get);
            let _ = sunk(body, false);
            crate::liveness::blockfrequency::GRAPH_BUILDS.with(std::cell::Cell::get) - before
        };
        let straight = body(vec![block(0, vec![1], vec![]), block(1, vec![], vec![ret(1)])]);
        let branching =
            body(vec![block(0, vec![1, 2], vec![jump(0)]), block(1, vec![2], vec![]), block(2, vec![], vec![ret(2)])]);
        assert_eq!(graphs(&straight), 0, "graphs built for a body that cannot sink");
        assert!(graphs(&branching) > 0, "a body with a branch is still analysed");
    }

    /// x_bubble's inner loop: `j + 1` is computed in the header, read by the
    /// phi and by the compare in the latch, and the latch post-dominates the
    /// header. It stayed in the header (row M2: an instruction inside a
    /// loop never went to a post-dominating block), so the loop carried both
    /// `j` and `j + 1` (`mov ebp, eax` in the latch, a spill in the outer
    /// loop). The pin sinks it unless the target block is full.
    #[test]
    fn test_a_loop_increment_read_in_the_latch_sinks_into_it() {
        use crate::model::ir::{Addr, Mem, Space};
        let imm = |value: i64| Loc::Imm(crate::model::ir::Imm { value, width: 4, address: None });
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let jump = |at: i64, name: &str| insn(at, Operation::Branch, name, vec![], vec![], vec![], vec![]);
        // The add reads the loop's phi (v10) or the value its header loads
        // (v12).
        let bubble = |reads: u32| {
            let cell = Mem {
                index: Some(Held { value: 10, width: 4, offset: 0 }),
                scale: 4,
                ..Mem::new(Some(Addr::new(Space::Segment, 4)), 4)
            };
            let header = LirBlock {
                phis: vec![crate::model::lir::Phi { result: 10, incoming: vec![(0, 1), (3, 11)] }].into(),
                ..block(
                    1,
                    vec![2, 3],
                    vec![
                        insn(10, Operation::Move, "mov", vec![held(12)], vec![Loc::Mem(cell)], vec![12], vec![10]),
                        insn(
                            11,
                            Operation::Binary,
                            "add",
                            vec![held(11)],
                            vec![held(reads), imm(1)],
                            vec![11],
                            vec![reads],
                        ),
                        insn(12, Operation::Compare, "cmp", vec![], vec![held(12), held(2)], vec![], vec![12, 2]),
                        jump(13, "jle"),
                    ],
                )
            };
            let arm = block(
                2,
                vec![3],
                vec![insn(20, Operation::Move, "mov", vec![held(13)], vec![held(12)], vec![13], vec![12])],
            );
            let latch = block(
                3,
                vec![1, 4],
                vec![
                    insn(30, Operation::Compare, "cmp", vec![], vec![held(11), held(3)], vec![], vec![11, 3]),
                    jump(31, "jne"),
                ],
            );
            let exit = block(4, vec![], vec![insn(40, Operation::Return, "ret", vec![], vec![], vec![], vec![])]);
            let mut body = LirBody::new(
                "bubble",
                0,
                vec![block(0, vec![1], vec![]).into(), header.into(), arm.into(), latch.into(), exit.into()],
                IndexMap::default(),
                IndexMap::default(),
            );
            body.inputs = [1, 2, 3].into_iter().collect();
            body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m32::REGISTER_INFO));
            body.bits = 32;
            body
        };
        let names = |body: &LirBody, block: usize| -> Vec<String> {
            body.blocks[block]
                .insns
                .iter()
                .filter_map(|one| one.what.as_ref()?.name.as_deref().map(str::to_owned))
                .collect()
        };
        let moved = sunk_within(&bubble(10), false, 7, None);
        assert_eq!(names(&moved, 1), ["mov", "cmp", "jle"], "the add left the header");
        assert_eq!(names(&moved, 3), ["add", "cmp", "jne"], "and went into the latch");
        // A value of the loop that the add would keep live to the latch counts
        // against the latch's pressure: room for it, and none.
        assert_eq!(names(&sunk_within(&bubble(12), false, 7, None), 3), ["add", "cmp", "jne"], "room");
        assert_eq!(names(&sunk_within(&bubble(12), false, 3, None), 1), ["mov", "add", "cmp", "jle"], "full");
    }

    /// A loop block that branches back to its header or on to the next block
    /// of a condition chain: the selector adds the chain edge first, and the
    /// pin's sort keeps that order among blocks of one depth, so a load used
    /// down the chain sinks one block along (os_execute m32 -Os: eight byte
    /// loads stayed in the block above, `mov r8, [esp+k]` held across the
    /// branches, +22 B over the unrotated loop's `cmp [slot], imm`). Sorted
    /// by the block's `succ` order the header came first, and took the load.
    #[test]
    fn test_successors_of_one_depth_keep_the_order_the_selector_added_them_in() {
        use crate::model::ir::{Addr, Mem, Space};
        let cell = Mem { through: llrm_lir::registers::RegId::BP, ..Mem::new(Some(Addr::new(Space::Frame, -8)), 4) };
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let jump = |at: i64| insn(at, Operation::Branch, "jcxz", vec![], vec![], vec![], vec![]);
        let ret = |at: i64| insn(at, Operation::Return, "ret", vec![], vec![], vec![], vec![]);
        let mut body = LirBody::new(
            "chain",
            0,
            vec![
                block(0, vec![1], vec![jump(10)]).into(),
                block(1, vec![2], vec![jump(11)]).into(),
                block(
                    2,
                    vec![1, 3],
                    vec![
                        insn(12, Operation::Move, "mov", vec![held(3)], vec![Loc::Mem(cell)], vec![3], vec![]),
                        jump(13),
                    ],
                )
                .into(),
                block(
                    3,
                    vec![1, 4],
                    vec![insn(14, Operation::Move, "mov", vec![held(5)], vec![held(3)], vec![5], vec![3]), jump(15)],
                )
                .into(),
                block(4, vec![], vec![ret(16)]).into(),
            ],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        body.odds.taken.insert((2, 3), crate::model::lir::BlockOdds::CERTAIN as u32 - 1000);
        body.odds.taken.insert((2, 1), 1000);
        body.odds.taken.insert((3, 4), 1000);
        body.odds.taken.insert((3, 1), crate::model::lir::BlockOdds::CERTAIN as u32 - 1000);
        let sinker = Sinker::new(&body, true, None);
        assert_eq!(sinker.sorted_successors(2).first(), Some(&3), "{:?}", sinker.sorted_successors(2));
        assert_eq!(sinker.sorted_successors(3).first(), Some(&4), "{:?}", sinker.sorted_successors(3));
    }

    /// A byte load of a local buffer, compared in only one arm, stayed in the
    /// block above the branch: its cell is addressed through the frame
    /// register, and a physical read kept it (DEVIATE M6; os_execute m64 -Os
    /// +35 B over the pin, eight `mov r8,[rsp+k]` the pin sinks and folds into
    /// `cmp [slot], imm`). The pin's local is a frame index with no register.
    #[test]
    fn test_a_load_of_a_local_cell_sinks_into_the_arm_that_reads_it() {
        use crate::model::ir::{Addr, Mem, Space};
        let cell = Mem { through: llrm_lir::registers::RegId::BP, ..Mem::new(Some(Addr::new(Space::Frame, -8)), 4) };
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let jump = |at: i64| insn(at, Operation::Branch, "jcxz", vec![], vec![], vec![], vec![]);
        let mut body = LirBody::new(
            "local",
            0,
            vec![
                block(
                    0,
                    vec![1, 2],
                    vec![
                        insn(10, Operation::Move, "mov", vec![held(3)], vec![Loc::Mem(cell)], vec![3], vec![]),
                        jump(11),
                    ],
                )
                .into(),
                block(
                    1,
                    vec![],
                    vec![
                        insn(12, Operation::Move, "mov", vec![held(5)], vec![held(3)], vec![5], vec![3]),
                        insn(13, Operation::Return, "ret", vec![], vec![], vec![], vec![]),
                    ],
                )
                .into(),
                block(2, vec![], vec![insn(14, Operation::Return, "ret", vec![], vec![], vec![], vec![])]).into(),
            ],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let sunk = sunk(&body, false);
        let loads = |at: usize| sunk.blocks[at].insns.iter().any(|one| one.defines.contains(&3));
        assert!(loads(1) && !loads(0), "the load moved into the arm that reads it");
    }

    /// QCport host/bench.c, every level +6 B: a load of a local array element
    /// through a virtual index (`[bp+di-94]`) stayed above the branch whose
    /// one arm pushed it, and was spilled (`mov ax,[bp+di-94]; mov
    /// [bp-118],ax`). The pin's local is a frame index and its index
    /// register is virtual: nothing physical is read, so it sinks.
    #[test]
    fn test_a_load_of_an_indexed_local_cell_sinks_into_the_arm_that_reads_it() {
        use crate::model::ir::{Addr, Mem, Space};
        let cell = Mem {
            through: llrm_lir::registers::RegId::BP,
            index: Some(Held { value: 4, width: 2, offset: 0 }),
            ..Mem::new(Some(Addr::new(Space::Frame, -94)), 2)
        };
        let block =
            |at: i64, succ: Vec<i64>, insns: Vec<Arc<Insn>>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let jump = |at: i64| insn(at, Operation::Branch, "jcxz", vec![], vec![], vec![], vec![]);
        let mut body = LirBody::new(
            "indexed_local",
            0,
            vec![
                block(
                    0,
                    vec![1, 2],
                    vec![
                        insn(
                            9,
                            Operation::Move,
                            "mov",
                            vec![held(4)],
                            vec![Loc::Imm(crate::model::ir::Imm { value: 2, width: 2, address: None })],
                            vec![4],
                            vec![],
                        ),
                        insn(10, Operation::Move, "mov", vec![held(3)], vec![Loc::Mem(cell)], vec![3], vec![4]),
                        jump(11),
                    ],
                )
                .into(),
                block(
                    1,
                    vec![],
                    vec![
                        insn(12, Operation::Move, "mov", vec![held(5)], vec![held(3)], vec![5], vec![3]),
                        insn(13, Operation::Return, "ret", vec![], vec![], vec![], vec![]),
                    ],
                )
                .into(),
                block(2, vec![], vec![insn(14, Operation::Return, "ret", vec![], vec![], vec![], vec![])]).into(),
            ],
            IndexMap::default(),
            IndexMap::default(),
        );
        body.registers = Some(llrm_lir::registers::Regs(&llrm_x86_m16::REGISTER_INFO));
        let sunk = sunk(&body, false);
        let loads = |at: usize| sunk.blocks[at].insns.iter().any(|one| one.defines.contains(&3));
        assert!(loads(1) && !loads(0), "the indexed load moved into the arm that reads it");
    }
}
