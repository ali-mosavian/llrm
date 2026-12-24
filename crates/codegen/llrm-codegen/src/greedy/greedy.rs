//! `RAGreedy`: the greedy register allocator's queue, direct assignment,
//! interference eviction, last chance recoloring and spill, with
//! `RegAllocBase::allocatePhysRegs` as its driver. Translated from
//! llvm/lib/CodeGen/RegAllocGreedy.cpp, RegAllocGreedy.h, RegAllocBase.cpp,
//! RegAllocEvictionAdvisor.cpp and AllocationOrder.{h,cpp} at d1106deb71cc.
//!
//! # How it works
//! Every virtual register is queued with a priority (long ranges first; a
//! range inside one block in instruction order; ranges the spiller made last).
//! `allocate_phys_regs` takes the best, and `select_or_split` gives it a
//! register or makes new, smaller ranges: it first tries a free register in the
//! allocation order (hints first), then evicting the interference of a register
//! whose holders are all lighter than it (each eviction carries a cascade
//! number so an eviction cycle cannot run forever), then waits a round
//! (`RS_Split`) so smaller ranges are placed first, then splits
//! (`regionsplit`), and at last spills; a spill product (`RS_Done`) that finds
//! no register recolors the ranges in its way. Stages only move forward.
//!
//! ```text
//!   New -> Assign -> Split -> (Split2) -> Spill -> Done
//!           assign   wait     split       spill    last chance
//!           + evict  a round  (S2)                 recoloring
//! ```
//!
//! DEVIATE (until S2, named, no number): this target's register costs are all
//! zero (`RegCosts`), so the cost-per-use path of `tryAssign` is dropped.
//! Callee-saved register cost is the shrink wrapping pass's.
//!
//! DEVIATE D-G1: at -Os m16 the greedy allocator is not at the shipped
//! allocator's size (corpus, 65 modules, 2026-10-19: 78518 against 77618
//! instructions, +1.2%). The fact: LLVM's greedy on the same final IR is at
//! ours in total (`llc -O2`, code16, `-frame-pointer=all`, as `bp` is the
//! frame here: 78720; without it `ebp` is free and llc reads 76020, which is
//! not a bar for this target). Where both allocators are far above `llc`
//! (corpus module, corpus module, item) the excess is instruction selection and
//! the passes before allocation, or `llc` was fed the `26-switchconv` stage.
//! Splitting costs single functions: `_pl_trace_actors` 220 against 189 with
//! `LLRM_NO_SPLIT` and 190 shipped. Exit: every module at `llc` or at the
//! shipped allocator's bytes, before the backend phase merges to main.
//!
//! Named row of D-G1 (qb `register_live_through`, qbdemo PLASMA): the x loop
//! keeps 2 stores and 3 loads per trip in `[bp]` where the shipped allocator
//! kept none; `llc` on the same IR has 1 store and 4 loads. Six registers
//! against five induction variables and the address temporaries. The test
//! stays red: it pins what the shipped allocator achieved. Closers: fewer live
//! induction variables (the new LSR), or a translated improvement from the pin
//! that avoids the induction variable's spill.
//!
//! # Example
//! Three values live together over two registers: the third finds none free,
//! none to evict (all heavier), waits a round, then is spilled; the spill's
//! reload and store ranges are tiny and take the registers the others leave.
//!
//! # Used by
//! the shadow comparison in `backend::allocate`.

use std::collections::{BTreeMap, BinaryHeap};
use std::rc::Rc;

use llrm_lir::registers::RegId;
use llrm_mir::blockfrequency::BranchProbability;
use llrm_mir::blockfrequency::frequency::BlockFrequency;

use super::matrix::{InterferenceKind, LiveRegMatrix};
use super::regionsplit::{SplitSupport, Splitter};
use super::virtregmap::VirtRegMap;
use crate::liveness::calcspillweights::{Hint, SpillWeightEnv, VirtRegAuxInfo};
use crate::liveness::liveintervals::LiveIntervals;
use crate::liveness::liverange::LiveInterval;
use crate::liveness::slotindex::SlotIndex;
use crate::support::hash::{HashMap, HashSet};

thread_local! {
    /// `MF->getFunction().hasOptSize()` for the body being allocated.
    pub static OPT_SIZE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// DEVIATE CSR-OS-TRIAL: the trial compile whose callee-saved first use is
    /// free.
    static CSR_FREE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The callee-saved first-use decisions an -Os body made.
    static CSR_DECIDED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Whether the CSR-OS-TRIAL compile is running (the assembly memo keys on it).
pub fn csr_free() -> bool {
    CSR_FREE.with(std::cell::Cell::get)
}

/// Log that the body being allocated at -Os depends on CSR-OS-TRIAL's switch.
fn note_csr_free() {
    if OPT_SIZE.with(std::cell::Cell::get) {
        crate::backend::reads::note(|| crate::backend::reads::Read::CsrFree(csr_free()));
    }
}

/// Runs `body` with a callee-saved register's first use free at -Os.
pub fn with_free_csr<T>(body: impl FnOnce() -> T) -> T {
    let before = CSR_FREE.with(|cell| cell.replace(true));
    let value = body();
    CSR_FREE.with(|cell| cell.set(before));
    value
}

/// The -Os first-use decisions made since the last call.
pub fn take_csr_decisions() -> usize {
    CSR_DECIDED.with(|count| count.replace(0))
}

/// `-lcr-max-depth` (RegAllocGreedy.cpp#L95).
pub const LAST_CHANCE_RECOLORING_MAX_DEPTH: u32 = 5;
/// `-lcr-max-interf` (RegAllocGreedy.cpp#L99).
pub const LAST_CHANCE_RECOLORING_MAX_INTERFERENCE: usize = 8;
/// `-regalloc-eviction-max-interference-cutoff`
/// (RegAllocEvictionAdvisor.cpp#L49).
pub const EVICT_INTERFERENCE_CUTOFF: usize = 10;

/// `LiveRangeStage` (RegAllocEvictionAdvisor.h#L40).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum LiveRangeStage {
    /// Newly created live range that has never been queued.
    New,
    /// Only attempt assignment and eviction. Then requeue as `Split`.
    Assign,
    /// Attempt live range splitting if assignment is impossible.
    Split,
    /// More aggressive splitting that is guaranteed to make progress.
    Split2,
    /// Live range will be spilled. No more splitting will be attempted.
    Spill,
    /// There is nothing more we can do to this live range.
    Done,
}

/// `RAGreedy::ExtraRegInfo` (RegAllocGreedy.h#L61): the stage and the cascade
/// of each live range.
pub struct ExtraRegInfo {
    info: HashMap<u32, (LiveRangeStage, u32)>,
    next_cascade: u32,
}

impl Default for ExtraRegInfo {
    fn default() -> Self {
        Self { info: HashMap::default(), next_cascade: 1 }
    }
}

impl ExtraRegInfo {
    pub fn get_stage(
        &self,
        reg: u32,
    ) -> LiveRangeStage {
        self.info.get(&reg).map_or(LiveRangeStage::New, |i| i.0)
    }

    pub fn set_stage(
        &mut self,
        reg: u32,
        stage: LiveRangeStage,
    ) {
        self.info.entry(reg).or_insert((LiveRangeStage::New, 0)).0 = stage;
    }

    /// `getOrInitStage`.
    pub fn get_or_init_stage(
        &mut self,
        reg: u32,
    ) -> LiveRangeStage {
        self.info.entry(reg).or_insert((LiveRangeStage::New, 0)).0
    }

    pub fn get_cascade(
        &self,
        reg: u32,
    ) -> u32 {
        self.info.get(&reg).map_or(0, |i| i.1)
    }

    pub fn set_cascade(
        &mut self,
        reg: u32,
        cascade: u32,
    ) {
        self.info.entry(reg).or_insert((LiveRangeStage::New, 0)).1 = cascade;
    }

    pub fn get_or_assign_new_cascade(
        &mut self,
        reg: u32,
    ) -> u32 {
        let mut cascade = self.get_cascade(reg);
        if cascade == 0 {
            cascade = self.next_cascade;
            self.next_cascade += 1;
            self.set_cascade(reg, cascade);
        }
        cascade
    }

    pub fn get_cascade_or_current_next(
        &self,
        reg: u32,
    ) -> u32 {
        let cascade = self.get_cascade(reg);
        if cascade == 0 { self.next_cascade } else { cascade }
    }

    /// `setStage(Begin, End, NewStage)`: only ranges still `New` move.
    pub fn set_stage_all(
        &mut self,
        regs: &[u32],
        stage: LiveRangeStage,
    ) {
        for &reg in regs {
            let entry = self.info.entry(reg).or_insert((LiveRangeStage::New, 0));
            if entry.0 == LiveRangeStage::New {
                entry.0 = stage;
            }
        }
    }

    /// `LRE_DidCloneVirtReg` (RegAllocGreedy.cpp#L399).
    pub fn lre_did_clone_virt_reg(
        &mut self,
        new: u32,
        old: u32,
    ) {
        // Cloning a register we haven't even heard about yet? Just ignore it.
        let Some(&old_info) = self.info.get(&old) else { return };
        // LRE may clone a virtual register because dead code elimination causes
        // it to be split into connected components. The new components
        // are much smaller than the original, so they should get a new
        // chance at being assigned, in the same stage as the parent.
        self.info.insert(old, (LiveRangeStage::Assign, old_info.1));
        self.info.insert(new, (LiveRangeStage::Assign, old_info.1));
    }
}

/// `EvictionCost` (RegAllocEvictionAdvisor.h#L74).
#[derive(Clone, Copy, Debug, Default)]
pub struct EvictionCost {
    pub broken_hints: u32,
    pub max_weight: f32,
}

impl EvictionCost {
    pub fn is_max(&self) -> bool {
        self.broken_hints == u32::MAX
    }

    pub fn set_max(&mut self) {
        self.broken_hints = u32::MAX;
    }

    /// `operator<`: by broken hints, then by the heaviest weight.
    pub fn less(
        &self,
        other: &EvictionCost,
    ) -> bool {
        (self.broken_hints, OrdF32(self.max_weight)) < (other.broken_hints, OrdF32(other.max_weight))
    }

    /// `operator>=`.
    pub fn at_least(
        &self,
        other: &EvictionCost,
    ) -> bool {
        !self.less(other)
    }
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
struct OrdF32(f32);

/// `AllocationOrder` (AllocationOrder.h#L25): the registers to try, hints
/// first.
pub struct AllocationOrder {
    hints: Vec<RegId>,
    order: Vec<RegId>,
}

impl AllocationOrder {
    /// `AllocationOrder::create` (AllocationOrder.cpp#L28) with the default
    /// `getRegAllocationHints` (TargetRegisterInfo.cpp#L400): a physical hint
    /// stays, a virtual one is the register it holds; only registers of the
    /// order.
    pub fn create(
        virt: u32,
        vrm: &VirtRegMap,
        order: Vec<RegId>,
        hints: &BTreeMap<u32, Vec<Hint>>,
        target_hints: &[RegId],
        root: &dyn Fn(RegId) -> RegId,
    ) -> Self {
        let mut found: Vec<RegId> = Vec::new();
        let copy_hints = hints.get(&virt).into_iter().flatten().copied();
        // the target's hints come after the copies' (`getRegAllocationHints`
        // of Thumb2 appends to the default ones)
        for hint in copy_hints.chain(target_hints.iter().map(|r| Hint::Phys(*r))) {
            let phys = match hint {
                Hint::Virt(v) => vrm.get_phys(v),
                Hint::Phys(r) => Some(r),
            };
            // Don't add the same reg twice; check Phys is in the allocation
            // order.
            // A pin names a root; a byte value takes the byte register of it
            // that comes first in its order (`copyHint` reads the copy's
            // sub-register index).
            let phys = phys.map(|phys| {
                if order.contains(&phys) {
                    phys
                } else {
                    let family = root(phys);
                    order.iter().copied().find(|one| root(*one) == family).unwrap_or(phys)
                }
            });
            if let Some(phys) = phys {
                if !found.contains(&phys) && order.contains(&phys) {
                    found.push(phys);
                }
            }
        }
        Self { hints: found, order }
    }

    /// The registers in the order to try them, with whether each is a hint.
    pub fn iter(&self) -> impl Iterator<Item = (RegId, bool)> + '_ {
        self.hints
            .iter()
            .map(|r| (*r, true))
            .chain(self.order.iter().filter(|r| !self.hints.contains(r)).map(|r| (*r, false)))
    }

    /// `getOrder`: the allocation order without reordered hints.
    pub fn get_order(&self) -> &[RegId] {
        &self.order
    }

    pub fn is_hint(
        &self,
        reg: RegId,
    ) -> bool {
        self.hints.contains(&reg)
    }
}

/// What the allocator asks of the target's register classes and instructions.
pub trait GreedyEnv: SpillWeightEnv {
    /// Whether `virt` has a class of its own (`MRI->getRegClass`), else its
    /// original's is asked.
    fn has_class(
        &self,
        _virt: u32,
    ) -> bool {
        false
    }
    /// `RegClassInfo.getOrder(MRI->getRegClass(VirtReg))`.
    fn allocation_order(
        &self,
        virt: u32,
    ) -> Vec<RegId>;
    /// `RegClassInfo.isProperSubClass(MRI->getRegClass(VirtReg))`: a larger
    /// class exists, so isolating one instruction can move its piece to it.
    fn is_proper_subclass(
        &self,
        _virt: u32,
    ) -> bool {
        false
    }
    /// Whether `insn` narrows `virt` below the larger class its own has
    /// (`getNumAllocatableRegsForConstraints` against the super class's
    /// count): an instruction that does not has nothing to gain from a piece
    /// of its own.
    fn constrains(
        &self,
        _insn: &crate::model::lir::Insn,
        _virt: u32,
    ) -> bool {
        true
    }
    /// DEVIATE SPILL-FOLD: `Tuning::spill_fold`; none for the pin.
    fn spill_fold_prices(&self) -> Option<llrm_mir::target::SpillFoldClocks> {
        None
    }
    /// DEVIATE SPILL-FOLD: the clocks of one split copy of `virt` as `insn`
    /// names it; none for the pin.
    fn spill_fold_copy_clocks(
        &self,
        _insn: &crate::model::lir::Insn,
        _virt: u32,
    ) -> Option<i64> {
        None
    }
    /// DEVIATE SPILL-FOLD: whether `insn` takes a stack cell in place of
    /// `virt` (`foldMemoryOperand`).
    fn folds_to_cell(
        &self,
        _insn: &crate::model::lir::Insn,
        _virt: u32,
    ) -> bool {
        false
    }
    /// `RegClassInfo.getNumAllocatableRegs(RC)`.
    fn num_allocatable_regs(
        &self,
        virt: u32,
    ) -> usize;
    /// `RC->getCopyCost()`.
    fn copy_cost(
        &self,
        virt: u32,
    ) -> u32;
    /// Whether two virtual registers are of one register class.
    fn same_reg_class(
        &self,
        a: u32,
        b: u32,
    ) -> bool;
    /// `hasTiedDef(MRI, Reg)`.
    fn has_tied_def(
        &self,
        virt: u32,
    ) -> bool;
    /// `RegClassInfo.getLastCalleeSavedAlias(PhysReg)`: the callee-saved
    /// register `phys` is, or none.
    fn callee_saved_alias(
        &self,
        _phys: RegId,
    ) -> Option<RegId> {
        None
    }
    /// `getRegAllocationHints`' target part: the registers `insn` is cheaper
    /// with, as (value, register).
    fn preferred_registers(
        &self,
        _insn: &crate::model::lir::Insn,
    ) -> Vec<(u32, RegId)> {
        Vec::new()
    }
    /// `TII.getInstrCost(COPY, {to, from})` (llvm-mos `MOSInstrCost`): what
    /// the copy of `from` into `to` costs, in one unit for every pair; all 0
    /// is the pin's order (no copy scores a register).
    fn copy_register_cost(
        &self,
        _to: RegId,
        _from: RegId,
        _size: bool,
    ) -> u32 {
        0
    }
    /// `RegCosts[phys]` (`TargetRegisterInfo::getRegisterCosts`, the
    /// registers' `CostPerUse`): X86 sets none (D133902 dropped R8-R15's).
    fn reg_cost(
        &self,
        _phys: RegId,
    ) -> u8 {
        0
    }
    /// DEVIATE C5: the bytes `insn` takes with `virt` in `phys` against the
    /// cheapest register (a REX prefix, a longer form), where the target says;
    /// 0 for all registers is the pin's order.
    fn encoding_bytes(
        &self,
        _insn: &crate::model::lir::Insn,
        _virt: u32,
        _phys: RegId,
    ) -> i64 {
        0
    }
    /// DEVIATE C5: see `TargetInstrInfo::encoding_class`.
    fn encoding_class(
        &self,
        _phys: RegId,
    ) -> Option<u8> {
        None
    }
    /// `TRI->getCSRFirstUseCost(MF)`: what the first use of a callee-saved
    /// register costs in entry-block executions (X86: `push` and `pop`).
    fn csr_first_use_cost(&self) -> u32 {
        0
    }
    /// `TRI->getCSRCostScale(MF)`: the percentage of the first-use cost
    /// charged.
    fn csr_cost_scale(&self) -> u32 {
        DEFAULT_CSR_COST_SCALE
    }
    /// `TRI->getCSRCost()`: a callee-saved register's cost against an entry
    /// frequency of 2^14 (AArch64: 5); nonzero, it is the one `CSRCost` reads.
    fn csr_cost(&self) -> u32 {
        0
    }
    /// DEVIATE CSR3: whether a range that would take a callee-saved register
    /// for the first time is spilled instead when its spill costs less than
    /// that use, at any stage before `RS_Spill` (LLVM takes the register
    /// once no pre-split pays). Off for every target but one whose save and
    /// restore cost more than a spill. Exit: none, a target knob.
    fn csr_spill_first(&self) -> bool {
        false
    }
    /// DEVIATE CSR5: where code is sized in bytes, whether spilling `virt`
    /// (`reads` instructions read it, `writes` write it; `def_reads_registers`:
    /// a definition of it reads a register) is shorter than the
    /// first use of the callee-saved `phys`, counted in static bytes, not
    /// frequency. None: the pin's rule. Exit: none, a target knob.
    fn csr_spill_costs_less(
        &self,
        _virt: u32,
        _phys: RegId,
        _reads: u32,
        _writes: u32,
        _def_reads_registers: bool,
    ) -> Option<bool> {
        None
    }
}

/// `uint8_t(~0u)`: no limit on the cost per use of the register a range may
/// move to (`CostPerUseLimit`).
const NO_COST_LIMIT: u8 = u8::MAX;

/// `-regalloc-csr-cost-scale` / `TRI->getCSRCostScale(MF)`: the percentage of
/// the first-use cost the allocator charges (X86 takes the default).
const DEFAULT_CSR_COST_SCALE: u32 = 30;

/// `DefaultEvictionAdvisor::isUnusedCalleeSavedReg`
/// (RegAllocEvictionAdvisor.cpp): `phys` is a callee-saved register no
/// virtual register has been given yet.
pub(crate) fn is_unused_callee_saved_reg(
    env: &dyn GreedyEnv,
    matrix: &LiveRegMatrix,
    phys: RegId,
) -> bool {
    env.callee_saved_alias(phys).is_some_and(|csr| !matrix.is_phys_reg_used(csr))
}

/// The cost of using a callee-saved register for the first time: its push and
/// pop (`first_use` entry executions) scaled by `CSR_COST_SCALE` percent.
fn csr_cost_of(
    raw: u32,
    first_use: u32,
    scale: u32,
    entry: u64,
) -> BlockFrequency {
    if raw != 0 {
        // Raw cost is relative to Entry == 2^14; scale it appropriately.
        const FIXED_ENTRY: u64 = 1 << 14;
        let cost = BlockFrequency(u64::from(raw));
        return if entry == 0 {
            BlockFrequency(0)
        } else if entry < FIXED_ENTRY {
            cost * BranchProbability::new(entry as u32, FIXED_ENTRY as u32)
        } else if entry <= u64::from(u32::MAX) {
            cost / BranchProbability::new(FIXED_ENTRY as u32, entry as u32)
        } else {
            BlockFrequency(u64::from(raw) * (entry / FIXED_ENTRY))
        };
    }
    let cost = BlockFrequency(u64::from(first_use) * entry);
    if scale < 100 { cost * BranchProbability::new(scale, 100) } else { cost / BranchProbability::new(100, scale) }
}

/// What `RAGreedy` gives a spiller to work with (`LiveRangeEdit`'s world).
pub struct SpillContext<'a, 'b> {
    pub lis: &'a mut LiveIntervals,
    pub matrix: &'a mut LiveRegMatrix,
    pub vrai: &'a mut VirtRegAuxInfo<'b>,
    /// Assigned registers whose range the spill shrank
    /// (`LRE_WillShrinkVirtReg`): unassigned, to be queued again.
    pub shrunk: &'a mut Vec<u32>,
}

/// `Spiller` (Spiller.h): rewrites the uses and defs of a virtual register
/// through memory, returning the new virtual registers.
pub trait Spiller {
    /// `spill(LiveRangeEdit&)`: the ranges the spill made are pushed to
    /// `new_vregs`.
    fn spill(
        &mut self,
        ctx: SpillContext<'_, '_>,
        reg: u32,
        new_vregs: &mut Vec<u32>,
    );

    /// Reloads, stores and copy reads/writes folded into the copy, made so far.
    fn counts(&self) -> (usize, usize, usize) {
        (0, 0, 0)
    }

    /// The registers spilled, for a spiller that only records the decision.
    fn recorded(&self) -> Vec<u32> {
        Vec::new()
    }

    /// A spill the spiller could not write: the allocation cannot be used.
    fn failed(&self) -> bool {
        false
    }

    /// `postOptimization` (`HoistSpillHelper::hoistAllSpills`): the stores of
    /// one value are merged and moved to the colder places of its dominator
    /// tree. Run once the allocation is done.
    fn hoist_spills(
        &mut self,
        _lis: &mut LiveIntervals,
        _matrix: &mut LiveRegMatrix,
        _body: &crate::model::lir::LirBody,
    ) {
    }

    /// The ranges of the homes the spills went to (`LiveStacks`), left where
    /// the allocator's caller reads them, once the allocation is done.
    fn stacked(&mut self) {}
}

/// What `selectOrSplit` answers: a register, no register this round (maybe new
/// ranges), or failure (`~0u`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Select {
    Reg(RegId),
    None,
    Fail,
}

/// Counters of the decisions made.
#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub dequeued: usize,
    pub assigned: usize,
    pub evicted: usize,
    pub waited: usize,
    pub spilled_ranges: usize,
    pub new_queued: usize,
    pub last_chance: usize,
    pub failed: usize,
}

/// One line of `LLRM_GREEDY_DECISIONS`: the interval `reg` that `selectOrSplit`
/// took off the queue at `stage`, with its segment count and weight, and what
/// it decided. Two builds' lines for one function diff to the first decision
/// that changed.
fn decision_line(
    reg: u32,
    stage: LiveRangeStage,
    size: usize,
    weight: f32,
    verdict: &str,
) -> String {
    format!("dec v{reg} stage={stage:?} size={size} w={weight:.4} -> {verdict}")
}

/// One line of `LLRM_GREEDY_DECISIONS` for `tryEvict`: why `virt` may or may
/// not take `phys` by evicting what holds it (`verdict`: the interfering
/// interval and the rule that denied or allowed it). Two builds' lines diff to
/// the first eviction that changed; without them a spill the pin avoids by
/// evicting a lighter interval cannot be told from a split.
fn eviction_line(
    virt: u32,
    phys: &str,
    verdict: &str,
) -> String {
    format!("  evict? v{virt} {phys}: {verdict}")
}

type RecolorStack = Vec<(Rc<LiveInterval>, RegId)>;

/// `RAGreedy` (RegAllocGreedy.h#L55) over `RegAllocBase`.
pub struct RAGreedy<'a> {
    pub lis: LiveIntervals,
    pub matrix: LiveRegMatrix,
    env: &'a dyn GreedyEnv,
    pub original: HashMap<u32, u32>,
    pub hints: BTreeMap<u32, Vec<Hint>>,
    pub extra: ExtraRegInfo,
    /// Registers fixed to their physical register by the instructions that
    /// require one (pre-assigned): nothing recolors them (DEVIATE: LLVM
    /// models a fixed register as the reg units of a physical register).
    pub pinned: HashSet<u32>,
    /// Pinned values that are fixed ranges, not allocated (unless
    /// `LLRM_PINS_AS_VREGS`).
    pub fixed: HashSet<u32>,
    queue: BinaryHeap<(u32, u32)>,
    spiller: Box<dyn Spiller + 'a>,
    pub stats: Stats,
    /// What `trySplit` works with; none until the caller gives it the
    /// function's blocks (then a range that does not fit is spilled).
    pub split: Option<SplitSupport<'a>>,
    /// `CSRCost`: what the first use of a callee-saved register costs,
    /// relative to the entry block's frequency (`initializeCSRCost`).
    csr_cost: BlockFrequency,
    /// `SetOfBrokenHints`, in the order they were recorded.
    broken: Vec<u32>,
}

impl<'a> RAGreedy<'a> {
    pub fn new(
        lis: LiveIntervals,
        matrix: LiveRegMatrix,
        env: &'a dyn GreedyEnv,
        spiller: Box<dyn Spiller + 'a>,
    ) -> Self {
        Self {
            lis,
            matrix,
            env,
            original: HashMap::default(),
            hints: BTreeMap::new(),
            extra: ExtraRegInfo::default(),
            pinned: HashSet::default(),
            fixed: HashSet::default(),
            queue: BinaryHeap::new(),
            spiller,
            stats: Stats::default(),
            split: None,
            csr_cost: BlockFrequency(0),
            broken: Vec::new(),
        }
    }

    /// `calculateSpillWeightsAndHints` (the `VRAI` of `RAGreedy::run`).
    /// The registers a recording spiller was asked to spill.
    pub fn recorded_spills(&self) -> Vec<u32> {
        self.spiller.recorded()
    }

    /// `postOptimization`: `hoistAllSpills`.
    pub fn hoist_spills(
        &mut self,
        body: &crate::model::lir::LirBody,
    ) {
        self.spiller.hoist_spills(&mut self.lis, &mut self.matrix, body);
    }

    /// `LiveStacks` left for the caller (the spiller's homes' ranges).
    pub fn stacked_spills(&mut self) {
        self.spiller.stacked();
    }

    /// Whether the spiller failed to write a spill.
    pub fn spill_failed(&self) -> bool {
        self.spiller.failed()
    }

    /// What the spiller has made: reloads, stores, folded.
    pub fn spill_counts(&self) -> (usize, usize, usize) {
        self.spiller.counts()
    }

    pub fn calculate_spill_weights_and_hints(&mut self) {
        let mut vrai = VirtRegAuxInfo::new(self.env, &self.original);
        vrai.calculate_spill_weights_and_hints(&mut self.lis);
        self.hints = vrai.hints;
    }

    /// The `getSimpleHint`: the first hint.
    fn simple_hint(
        &self,
        virt: u32,
    ) -> Option<Hint> {
        self.hints.get(&virt).and_then(|h| h.first().copied())
    }

    /// `VirtRegMap::hasKnownPreference`.
    fn has_known_preference(
        &self,
        virt: u32,
    ) -> bool {
        match self.simple_hint(virt) {
            Some(Hint::Phys(_)) => true,
            Some(Hint::Virt(v)) => self.matrix.vrm.has_phys(v),
            None => false,
        }
    }

    // ---- RegAllocBase -------------------------------------------------------

    /// `seedLiveRegs` (RegAllocBase.cpp#L75).
    fn seed_live_regs(&mut self) {
        for reg in self.lis.virt_regs() {
            if self.fixed.contains(&reg) {
                continue;
            }
            let li = self.lis.interval_rc(reg);
            self.enqueue(&li);
        }
    }

    /// `RegAllocBase::enqueue` then `enqueueImpl`.
    fn enqueue(
        &mut self,
        li: &Rc<LiveInterval>,
    ) {
        let reg = li.reg();
        if self.matrix.vrm.has_phys(reg) {
            return;
        }
        let mut stage = self.extra.get_or_init_stage(reg);
        if stage == LiveRangeStage::New {
            stage = LiveRangeStage::Assign;
            self.extra.set_stage(reg, stage);
        }
        // A pinned value is LLVM's physical register range, in the matrix
        // before any virtual one is assigned: it is dequeued first.
        let prio = if self.pinned.contains(&reg) { u32::MAX } else { self.get_priority(li) };
        // The virtual register number is a tie breaker for same-sized ranges.
        // Give lower vreg numbers higher priority to assign them first.
        self.queue.push((prio, !reg));
    }

    /// `DefaultPriorityAdvisor::getPriority` (RegAllocGreedy.cpp#L443).
    fn get_priority(
        &self,
        li: &LiveInterval,
    ) -> u32 {
        let size = li.get_size();
        let reg = li.reg();
        let stage = self.extra.get_stage(reg);
        if stage == LiveRangeStage::Split {
            // Unsplit ranges that couldn't be allocated immediately are
            // deferred until everything else has been allocated.
            return size;
        }
        // Giant live ranges fall back to the global assignment heuristic, which
        // prevents excessive spilling in pathological cases.
        let force_global =
            (size / SlotIndex::INSTR_DIST) as usize > 2 * self.env.num_allocatable_regs(self.class_reg(reg));
        let mut global_bit = 0u32;
        let mut prio;
        if stage == LiveRangeStage::Assign
            && !force_global
            && !li.empty()
            && self.lis.interval_is_in_one_mbb(li).is_some()
        {
            // Allocate original local ranges in linear instruction order. Since
            // they are singly defined, this produces optimal
            // coloring in the absence of global interference and
            // other constraints.
            prio = li.begin_index().get_approx_instr_distance(&self.lis.indexes.get_last_index()) as u32;
        } else {
            // Allocate global and split ranges in long->short order. Long
            // ranges that don't fit should be spilled (or split)
            // ASAP so they don't create interference. Mark a bit to
            // prioritize global above local ranges.
            prio = size;
            global_bit = 1;
        }
        // Priority bit layout: 31 RS_Assign priority, 30 Preference priority,
        // 29 Global bit, 28-24 AllocPriority (0 here), 0-23 Size/Instr
        // distance.
        prio = prio.min((1 << 24) - 1);
        prio |= global_bit << 29;
        // Mark a higher bit to prioritize global and local above RS_Split.
        prio |= 1 << 31;
        // Boost ranges that have a physical register hint.
        if self.has_known_preference(reg) {
            prio |= 1 << 30;
        }
        prio
    }

    /// `dequeue` (RegAllocGreedy.cpp#L519).
    fn dequeue(&mut self) -> Option<Rc<LiveInterval>> {
        let (_, key) = self.queue.pop()?;
        Some(self.lis.interval_rc(!key))
    }

    /// `RegAllocBase::allocatePhysRegs` (RegAllocBase.cpp#L88): seeds the queue
    /// and assigns registers one at a time.
    pub fn allocate_phys_regs(&mut self) {
        self.initialize_csr_cost();
        self.seed_live_regs();
        // Continue assigning vregs one at a time to available physical
        // registers.
        while let Some(virt_reg) = self.dequeue() {
            self.stats.dequeued += 1;
            assert!(!self.matrix.vrm.has_phys(virt_reg.reg()), "Register already assigned");
            // Unused registers can appear when the spiller coalesces snippets.
            if self.lis.reg_nodbg_empty(virt_reg.reg()) {
                self.lis.remove_interval(virt_reg.reg());
                continue;
            }
            // Invalidate all interference queries, live ranges could have
            // changed.
            self.matrix.invalidate_virt_regs();
            // selectOrSplit requests the allocator to return an available
            // physical register if possible and populate a list of
            // new live intervals that result from splitting.
            let mut split_vregs: Vec<u32> = Vec::new();
            let decision = self.select_or_split(&virt_reg, &mut split_vregs);
            if llrm_support::env_flag!("LLRM_GREEDY_DECISIONS") {
                let verdict = match &decision {
                    Select::Reg(phys) => format!("assign {}", self.matrix.tri().name(*phys)),
                    Select::Fail => "FAIL".to_owned(),
                    Select::None => format!("split/spill into {split_vregs:?}"),
                };
                eprintln!(
                    "  hint {:?} prio {:#x}",
                    self.simple_hint(virt_reg.reg()).map(|hint| match hint {
                        Hint::Phys(phys) => self.matrix.tri().name(phys),
                        Hint::Virt(virt) => format!("v{virt}"),
                    }),
                    self.get_priority(&virt_reg)
                );
                eprintln!(
                    "{}",
                    decision_line(
                        virt_reg.reg(),
                        self.extra.get_stage(virt_reg.reg()),
                        virt_reg.size(),
                        virt_reg.weight(),
                        &verdict
                    )
                );
                if llrm_support::env_flag!("LLRM_GREEDY_DECISIONS_INTERVALS") {
                    eprintln!("    {}", virt_reg);
                }
            }
            match decision {
                Select::Fail => {
                    // selectOrSplit failed to find a register: no valid
                    // allocation.
                    self.stats.failed += 1;
                    if llrm_support::env_flag!("LLRM_SHADOW_DEBUG") {
                        eprintln!("  fail: {} stage {:?}", virt_reg, self.extra.get_stage(virt_reg.reg()));
                        let order = self.order_of(virt_reg.reg());
                        for (reg, _) in order.iter() {
                            let kind = self.matrix.check_interference(&virt_reg, reg);
                            let mut holders = Vec::new();
                            for unit in self.matrix.tri().regunits(reg) {
                                holders.extend(self.matrix.query_vregs(
                                    virt_reg.reg(),
                                    &virt_reg.range,
                                    unit,
                                    usize::MAX,
                                ));
                            }
                            let shown: Vec<String> =
                                holders.iter().map(|h| format!("{}", self.lis.interval_rc(*h))).collect();
                            eprintln!("    {reg:?}: {kind:?} {}", shown.join(" | "));
                        }
                    }
                }
                Select::Reg(phys) => {
                    self.matrix.assign(&virt_reg, phys);
                    self.stats.assigned += 1;
                }
                Select::None => {}
            }
            for reg in split_vregs {
                assert!(self.lis.has_interval(reg));
                let split = self.lis.interval_rc(reg);
                assert!(!self.matrix.vrm.has_phys(reg), "Register already assigned");
                if self.lis.reg_nodbg_empty(reg) {
                    // LLVM asserts `split.empty()` here, with assertions on
                    // only; a release build removes the
                    // interval. A region split can leave the
                    // complement a phi-only range around a loop, with nothing
                    // to hold.
                    self.lis.remove_interval(reg);
                    continue;
                }
                self.enqueue(&split);
                self.stats.new_queued += 1;
            }
        }
        self.try_hints_recoloring();
    }

    /// `SetOfBrokenHints.insert`.
    fn record_broken_hint(
        &mut self,
        virt: u32,
    ) {
        if !self.broken.contains(&virt) {
            self.broken.push(virt);
        }
    }

    /// `collectHintInfo` (RegAllocGreedy.cpp#L2471): for each copy that names
    /// `reg`, the frequency of its block, the register at its other end and
    /// the physical register that end holds now.
    ///
    /// DEVIATE (no number): a pinned value counts as the physical register it
    /// is fixed to, and has no sub-registers to match.
    fn collect_hint_info(
        &self,
        reg: u32,
    ) -> Vec<(f32, u32, RegId)> {
        let mut out = Vec::new();
        for operand in self.lis.operands(reg) {
            let instr = self.lis.instr(operand.instr);
            let Some((dest, source)) = self.env.copy_of(instr) else { continue };
            let other = if operand.is_def { source } else { dest };
            if other == reg {
                continue;
            }
            let phys = self.env.pinned(other).or_else(|| self.matrix.vrm.get_phys(other));
            if let Some(phys) = phys {
                let block = self.lis.indexes.get_mbb_from_index(&self.lis.indexes.get_instruction_index(operand.instr));
                out.push((self.env.block_freq_relative_to_entry(block), other, phys));
            }
        }
        out
    }

    /// `getBrokenHintFreq` (RegAllocGreedy.cpp#L2516).
    fn broken_hint_freq(
        list: &[(f32, u32, RegId)],
        phys: RegId,
    ) -> f32 {
        list.iter().filter(|(_, _, held)| *held != phys).map(|(freq, _, _)| freq).sum()
    }

    /// `tryHintRecoloring` (RegAllocGreedy.cpp#L2534): give the live ranges
    /// copy-related with `virt` the register it holds, where that costs no
    /// more broken copies, and carry on from each one moved.
    fn try_hint_recoloring(
        &mut self,
        virt: u32,
    ) {
        let phys = self.matrix.vrm.get_phys(virt).expect("an assigned register");
        let mut visited: HashSet<u32> = HashSet::default();
        visited.insert(virt);
        let mut candidates = vec![virt];
        while let Some(reg) = candidates.pop() {
            // This may be a skipped register.
            let Some(current) = self.matrix.vrm.get_phys(reg) else { continue };
            let li = self.lis.interval_rc(reg);
            // The new colour must be in the class and free for this range.
            if current != phys {
                let order = self.env.allocation_order(self.class_reg(reg));
                if !order.contains(&phys) || self.matrix.check_interference(&li, phys) != InterferenceKind::Free {
                    continue;
                }
            }
            let info = self.collect_hint_info(reg);
            // Recoloring must not raise the cost of the broken copies. Equal
            // is taken: it may expose more recoloring.
            if current != phys {
                if Self::broken_hint_freq(&info, current) < Self::broken_hint_freq(&info, phys) {
                    continue;
                }
                self.matrix.unassign(&li);
                self.matrix.assign(&li, phys);
            }
            // Carry on to the copy-related live ranges; a physical register
            // cannot be recolored.
            for (_, other, _) in info {
                if !self.pinned.contains(&other) && !self.fixed.contains(&other) && visited.insert(other) {
                    candidates.push(other);
                }
            }
        }
    }

    /// `tryHintsRecoloring` (RegAllocGreedy.cpp#L2643): broken hints may be
    /// repaired when an evicted range freed a register.
    fn try_hints_recoloring(&mut self) {
        for virt in std::mem::take(&mut self.broken) {
            // The range may be gone, or evicted since.
            if !self.lis.has_interval(virt) || !self.matrix.vrm.has_phys(virt) {
                continue;
            }
            self.matrix.invalidate_virt_regs();
            self.try_hint_recoloring(virt);
        }
    }

    // ---- direct assignment, eviction ---------------------------------------

    /// The register whose class `virt` has: itself where it has one of its own,
    /// else its original.
    fn class_reg(
        &self,
        virt: u32,
    ) -> u32 {
        if self.env.has_class(virt) { virt } else { self.matrix.vrm.get_original(virt) }
    }

    fn order_of(
        &self,
        virt: u32,
    ) -> AllocationOrder {
        AllocationOrder::create(
            virt,
            &self.matrix.vrm,
            self.env.allocation_order(self.class_reg(virt)),
            &self.hints,
            &self.target_hints(virt),
            &|reg| self.matrix.root(reg),
        )
    }

    /// The target's hints for `virt`: the register each instruction naming it
    /// is cheaper with, the one the busiest uses want first.
    fn target_hints(
        &self,
        virt: u32,
    ) -> Vec<RegId> {
        let mut wanted: Vec<(RegId, f32)> = Vec::new();
        for operand in self.lis.operands(virt) {
            let at = self.lis.indexes.get_instruction_index(operand.instr);
            let freq = self.env.block_freq_relative_to_entry(self.lis.indexes.get_mbb_from_index(&at));
            for (value, reg) in self.env.preferred_registers(self.lis.instr(operand.instr)) {
                if value != virt {
                    continue;
                }
                match wanted.iter_mut().find(|(one, _)| *one == reg) {
                    Some((_, weight)) => *weight += freq,
                    None => wanted.push((reg, freq)),
                }
            }
        }
        self.score_copy_hints(virt, &mut wanted);
        wanted.sort_by(|a, b| b.1.total_cmp(&a.1));
        wanted.into_iter().map(|(reg, _)| reg).collect()
    }

    /// `getRegAllocationHints`, the `COPY` case of llvm-mos
    /// (MOSRegisterInfo.cpp#L753, Apache-2.0 WITH LLVM-exception): for each
    /// copy that names `virt` and whose other side holds a register, every
    /// register of the order that makes the copy cheaper than its worst one
    /// scores the saving. DEVIATE: the saving is weighted by the copy's block
    /// frequency, as the other target hints are (llvm-mos sums it plain).
    fn score_copy_hints(
        &self,
        virt: u32,
        wanted: &mut Vec<(RegId, f32)>,
    ) {
        let order = self.env.allocation_order(self.class_reg(virt));
        // `MOSInstrCost::getModeFor(MF)`: the cost in bytes when the function
        // is sized
        let size = OPT_SIZE.with(std::cell::Cell::get);
        let mut seen = Vec::new();
        for operand in self.lis.operands(virt) {
            if seen.contains(&operand.instr) {
                continue;
            }
            seen.push(operand.instr);
            let one = self.lis.instr(operand.instr);
            let Some((into, out_of)) = one.copy_of() else { continue };
            let (is_def, other) = if into == virt { (true, out_of) } else { (false, into) };
            if other == virt || !self.matrix.vrm.has_phys(other) {
                continue;
            }
            let other = self.matrix.vrm.get_phys(other).expect("assigned");
            let cost = |reg: RegId| {
                if is_def {
                    self.env.copy_register_cost(reg, other, size)
                } else {
                    self.env.copy_register_cost(other, reg, size)
                }
            };
            let worst = order.iter().map(|reg| cost(*reg)).max().unwrap_or(0);
            let at = self.lis.indexes.get_instruction_index(operand.instr);
            let freq = self.env.block_freq_relative_to_entry(self.lis.indexes.get_mbb_from_index(&at));
            for reg in &order {
                let price = cost(*reg);
                if price >= worst {
                    continue;
                }
                let gain = freq * (worst - price) as f32;
                match wanted.iter_mut().find(|(one, _)| one == reg) {
                    Some((_, weight)) => *weight += gain,
                    None => wanted.push((*reg, gain)),
                }
            }
        }
    }

    /// `tryAssign` (RegAllocGreedy.cpp#L532), without the cost-per-use path.
    fn try_assign(
        &mut self,
        virt: &Rc<LiveInterval>,
        order: &AllocationOrder,
        new_vregs: &mut Vec<u32>,
        fixed: &HashSet<u32>,
    ) -> Option<RegId> {
        let mut phys: Option<RegId> = None;
        for (reg, is_hint) in order.iter() {
            if self.matrix.check_interference(virt, reg) == InterferenceKind::Free {
                if is_hint {
                    return Some(reg);
                }
                phys = Some(reg);
                break;
            }
        }
        let phys = phys?;
        // C5 is held to -Os: its -O2 bytes are not judged and its clocks were
        // never measured.
        let phys =
            if OPT_SIZE.with(std::cell::Cell::get) { self.cheapest_equal_register(virt, order, phys) } else { phys };
        // PhysReg is available, but there may be a better choice.
        // If we missed a simple hint, try to cheaply evict interference from
        // the preferred register.
        if let Some(Hint::Phys(hint)) = self.simple_hint(virt.reg()) {
            if order.is_hint(hint) {
                if self.can_evict_hint_interference(virt, hint, fixed) {
                    self.evict_interference(virt, hint, new_vregs);
                    return Some(hint);
                }
                // We can also split the virtual register in cold blocks.
                if self.try_split_around_hint_reg(hint, virt, new_vregs) {
                    return None;
                }
                // Record the missed hint, we may be able to recover at the end
                // if the surrounding allocation changed.
                self.record_broken_hint(virt.reg());
            }
        }
        // Most registers have 0 additional cost (RegCosts): nothing cheaper to
        // try.
        let cost = self.env.reg_cost(phys);
        if cost == 0 {
            return Some(phys);
        }
        // `phys` is available at a cost: evict interference from a cheaper
        // alternative, if a lighter range holds one.
        Some(self.try_evict(virt, order, new_vregs, cost, fixed).unwrap_or(phys))
    }

    /// DEVIATE C5 (owner greedy-subreg; exit 2027-01-14, measured 2026-11-30,
    /// held to -Os functions: m32 no object differs in 126 QB modules, 239 C
    /// cells; m64 QB -Os ours is -292 B vs the pin; at -O2 it was +422 B with
    /// no clock measured, so it is off there; re-measure by 2027-01-07, owner
    /// greedy-subreg):
    /// replaced by a general rule or kept with a new number). Without it
    /// the m32+m64 bench has 17 rows worse, +299 B (grep O2 +48, matmul
    /// +32, nbody_fixed +32); it costs 30.9 M Ir on memory_expansion O2
    /// (0.3%). Pin: `tryAssign` takes the first free register of the
    /// allocation order
    /// (<https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/RegAllocGreedy.cpp#L532>),
    /// whatever its encoding costs. Evidence: m64 O2 frames 243 B against
    /// main's 241 (`xor r8d,r8d` for `xor edi,edi`), scroll 319/317, histo,
    /// shellsort; on those the pin makes the same pick, so main was luckier
    /// than the pin. Of the registers after `first` that are free for `virt`
    /// and equal to it on what costs bytes (cost per use, a push and pop still
    /// to pay), the one whose instructions encode shortest; the first in the
    /// pin's order on a tie.
    fn cheapest_equal_register(
        &mut self,
        virt: &Rc<LiveInterval>,
        order: &AllocationOrder,
        first: RegId,
    ) -> RegId {
        let lis = &self.lis;
        let mut keys: Vec<_> = lis.operands(virt.reg()).iter().map(|operand| operand.instr).collect();
        keys.dedup();
        let bytes = |env: &dyn GreedyEnv, phys: RegId| -> i64 {
            keys.iter().map(|key| env.encoding_bytes(lis.instr(*key), virt.reg(), phys)).sum()
        };
        // Equal on what the pin ranks that costs bytes: the cost per use, and
        // a push and a pop that a callee-saved register not yet used brings.
        let class =
            |this: &Self, reg: RegId| (this.env.reg_cost(reg), is_unused_callee_saved_reg(this.env, &this.matrix, reg));
        let (mut best, mut best_bytes, kind) = (first, bytes(self.env, first), class(self, first));
        // Registers of one encoding class take the same bytes: price each once.
        let mut priced = ClassPrices::default();
        priced.seed(self.env.encoding_class(first), best_bytes);
        let mut after = false;
        for (reg, is_hint) in order.iter() {
            if reg == first {
                after = true;
                continue;
            }
            if !after || is_hint || class(self, reg) != kind {
                continue;
            }
            let one = priced.price(self.env.encoding_class(reg), || bytes(self.env, reg));
            if one < best_bytes && self.matrix.check_interference(virt, reg) == InterferenceKind::Free {
                (best, best_bytes) = (reg, one);
            }
        }
        best
    }

    /// `trySplitAroundHintReg` (RegAllocGreedy.cpp#L1376): `virt` has a
    /// physical `hint`; split it around the hint where the new copies fall in
    /// cold blocks. The ranges are in `new_vregs`.
    fn try_split_around_hint_reg(
        &mut self,
        hint: RegId,
        virt: &Rc<LiveInterval>,
        new_vregs: &mut Vec<u32>,
    ) -> bool {
        // Split the VirtReg may generate COPY instructions in multiple cold
        // basic blocks, and increase code size. So we avoid it when the
        // function is optimized for size.
        if OPT_SIZE.with(std::cell::Cell::get) {
            return false;
        }
        // Don't allow repeated splitting as a safe guard against looping.
        if self.extra.get_stage(virt.reg()) >= LiveRangeStage::Split2 {
            return false;
        }
        // The total frequency of broken COPY instructions to/from Hint, which
        // after the split can be deleted.
        let reg = virt.reg();
        let mut blocks: Vec<u32> = Vec::new();
        for operand in self.lis.operands(reg) {
            let instr = self.lis.instr(operand.instr);
            let Some((dest, source)) = self.env.copy_of(instr) else { continue };
            let other = if operand.is_def { source } else { dest };
            if other == reg {
                continue;
            }
            // Check if VirtReg interferes with OtherReg after this COPY
            // instruction.
            let index = self.lis.indexes.get_instruction_index(operand.instr);
            if !operand.is_def && virt.live_at(&index.get_reg_slot(false)) {
                continue;
            }
            let other_phys = self.env.pinned(other).or_else(|| self.matrix.vrm.get_phys(other));
            if other_phys == Some(hint) {
                blocks.push(self.lis.indexes.get_mbb_from_index(&index) as u32);
            }
        }
        let Some(ss) = self.split.as_mut() else { return false };
        let mut splitter = Splitter {
            lis: &mut self.lis,
            matrix: &mut self.matrix,
            extra: &mut self.extra,
            ss,
            env: self.env,
            original: &self.original,
            hints: &mut self.hints,
        };
        let split = splitter.split_around_hint_reg(hint, virt, &blocks, new_vregs);
        if split && llrm_support::env_flag!("LLRM_GREEDY_DECISIONS") {
            eprintln!("dec v{} hint-split around {hint:?} in {} blocks -> {new_vregs:?}", virt.reg(), blocks.len());
        }
        split
    }

    /// `isUrgentEviction` (RegAllocEvictionAdvisor.cpp#L146): an unspillable
    /// range may evict almost anything.
    fn is_urgent_eviction(
        &self,
        virt: &LiveInterval,
        intf: &LiveInterval,
    ) -> bool {
        !virt.is_spillable()
            && (intf.is_spillable()
                || self.env.num_allocatable_regs(self.class_reg(virt.reg()))
                    < self.env.num_allocatable_regs(self.class_reg(intf.reg())))
    }

    /// `DefaultEvictionAdvisor::shouldEvict`
    /// (RegAllocEvictionAdvisor.cpp#L172).
    fn should_evict(
        &self,
        a: &LiveInterval,
        is_hint: bool,
        b: &LiveInterval,
        breaks_hint: bool,
    ) -> bool {
        let can_split = self.extra.get_stage(b.reg()) < LiveRangeStage::Spill;
        // Be fairly aggressive about following hints as long as the evictee can
        // be split.
        if can_split && is_hint && !breaks_hint {
            return true;
        }
        a.weight() > b.weight()
    }

    /// `canEvictHintInterference` (RegAllocEvictionAdvisor.cpp#L192).
    fn can_evict_hint_interference(
        &mut self,
        virt: &Rc<LiveInterval>,
        phys: RegId,
        fixed: &HashSet<u32>,
    ) -> bool {
        let mut max_cost = EvictionCost::default();
        max_cost.broken_hints = self.env.copy_cost(virt.reg());
        self.can_evict_interference_based_on_cost(virt, phys, true, &mut max_cost, fixed)
    }

    /// `canEvictInterferenceBasedOnCost` (RegAllocEvictionAdvisor.cpp#L207):
    /// all interferences between `virt` and `phys` can be evicted for less
    /// than `max_cost` (updated when true).
    /// The `LLRM_GREEDY_DECISIONS` line of one eviction check
    /// ([`eviction_line`]).
    fn trace_eviction(
        &self,
        virt: &Rc<LiveInterval>,
        phys: RegId,
        verdict: impl FnOnce() -> String,
    ) {
        if llrm_support::env_flag!("LLRM_GREEDY_DECISIONS") {
            eprintln!("{}", eviction_line(virt.reg(), &self.matrix.tri().name(phys), &verdict()));
        }
    }

    fn can_evict_interference_based_on_cost(
        &mut self,
        virt: &Rc<LiveInterval>,
        phys: RegId,
        is_hint: bool,
        max_cost: &mut EvictionCost,
        fixed: &HashSet<u32>,
    ) -> bool {
        // It is only possible to evict virtual register interference.
        if self.matrix.check_interference(virt, phys) > InterferenceKind::VirtReg {
            self.trace_eviction(virt, phys, || "a fixed range holds it".to_owned());
            return false;
        }
        let is_local = virt.empty() || self.lis.interval_is_in_one_mbb(virt).is_some();
        // Find VirtReg's cascade number. This will be unassigned if VirtReg was
        // never involved in an eviction before. If a cascade number was
        // assigned, deny evicting anything with the same or a newer
        // cascade number. This prevents infinite eviction loops.
        let cascade = self.extra.get_cascade_or_current_next(virt.reg());
        let mut cost = EvictionCost::default();
        for unit in self.matrix.tri().regunits(phys) {
            // If there is 10 or more interferences, chances are one is heavier.
            let interferences = self.matrix.query_vregs(virt.reg(), &virt.range, unit, EVICT_INTERFERENCE_CUTOFF);
            if interferences.len() >= EVICT_INTERFERENCE_CUTOFF {
                self.trace_eviction(virt, phys, || format!("{} or more interferences", EVICT_INTERFERENCE_CUTOFF));
                return false;
            }
            // Check if any interfering live range is heavier than MaxWeight.
            for &intf_reg in interferences.iter().rev() {
                let intf = self.lis.interval_rc(intf_reg);
                // Do not allow eviction of a virtual register if we are in the
                // middle of last-chance recoloring and this
                // virtual register is one that we
                // have scavenged a physical register for.
                if fixed.contains(&intf_reg) {
                    self.trace_eviction(virt, phys, || format!("v{intf_reg} is fixed (last-chance recoloring)"));
                    return false;
                }
                // Never evict spill products. They cannot split or spill.
                if self.extra.get_stage(intf_reg) == LiveRangeStage::Done {
                    self.trace_eviction(virt, phys, || format!("v{intf_reg} is a spill product"));
                    return false;
                }
                let urgent = self.is_urgent_eviction(virt, &intf);
                // Only evict older cascades or live ranges without a cascade.
                let intf_cascade = self.extra.get_cascade(intf_reg);
                if cascade == intf_cascade {
                    self.trace_eviction(virt, phys, || format!("v{intf_reg} has the same cascade {cascade}"));
                    return false;
                }
                if cascade < intf_cascade {
                    if !urgent {
                        self.trace_eviction(virt, phys, || {
                            format!("v{intf_reg} has a newer cascade {intf_cascade} than {cascade}, not urgent")
                        });
                        return false;
                    }
                    // We permit breaking cascades for urgent evictions. It
                    // should be the last resort, though, so
                    // make it really expensive.
                    cost.broken_hints += 10 * self.env.copy_cost(intf_reg);
                }
                // Would this break a satisfied hint?
                let hint = match self.simple_hint(intf_reg) {
                    Some(Hint::Phys(r)) => Some(r),
                    Some(Hint::Virt(v)) => self.matrix.vrm.get_phys(v),
                    None => None,
                };
                let breaks_hint = self.matrix.vrm.has_preferred_phys(intf_reg, hint);
                // Update eviction cost.
                if breaks_hint {
                    cost.broken_hints += self.env.copy_cost(intf_reg);
                }
                cost.max_weight = cost.max_weight.max(intf.weight());
                // Abort if this would be too expensive.
                if cost.at_least(max_cost) {
                    self.trace_eviction(virt, phys, || {
                        format!("v{intf_reg} w={:.4} costs at least the best so far", intf.weight())
                    });
                    return false;
                }
                if urgent {
                    continue;
                }
                // Apply the eviction policy for non-urgent evictions.
                if !self.should_evict(virt, is_hint, &intf, breaks_hint) {
                    self.trace_eviction(virt, phys, || {
                        format!(
                            "v{intf_reg} w={:.4} is not lighter than v{} w={:.4}",
                            intf.weight(),
                            virt.reg(),
                            virt.weight()
                        )
                    });
                    return false;
                }
                // If !MaxCost.isMax(), then we're just looking for a cheap
                // register. Evicting another local live range
                // in this case could lead to suboptimal
                // coloring, unless it can move (`EnableLocalReassign`, on: the
                // subtarget answers true, TargetSubtargetInfo.cpp#L59).
                if !max_cost.is_max()
                    && is_local
                    && self.lis.interval_is_in_one_mbb(&intf).is_some()
                    && !self.can_reassign(&intf, phys)
                {
                    self.trace_eviction(virt, phys, || format!("local v{intf_reg} cannot move"));
                    return false;
                }
            }
        }
        self.trace_eviction(virt, phys, || format!("ok, evicts up to w={:.4}", cost.max_weight));
        *max_cost = cost;
        true
    }

    /// `canReassign` (RegAllocGreedy.cpp#L590): `virt` could take a register
    /// other than `from` that nothing assigned interferes with.
    fn can_reassign(
        &mut self,
        virt: &Rc<LiveInterval>,
        from: RegId,
    ) -> bool {
        let order = self.order_of(virt.reg());
        for (reg, _) in order.iter() {
            if reg == from {
                continue;
            }
            // If no units have interference, reassignment is possible.
            let mut clash = false;
            for unit in self.matrix.tri().regunits(reg) {
                if !self.matrix.query_vregs(virt.reg(), &virt.range, unit, 1).is_empty() {
                    clash = true;
                    break;
                }
            }
            if !clash {
                return true;
            }
        }
        false
    }

    /// `tryFindEvictionCandidate` (RegAllocEvictionAdvisor.cpp#L323).
    fn try_find_eviction_candidate(
        &mut self,
        virt: &Rc<LiveInterval>,
        order: &AllocationOrder,
        cost_per_use_limit: u8,
        fixed: &HashSet<u32>,
    ) -> Option<RegId> {
        // Keep track of the cheapest interference seen so far.
        let mut best_cost = EvictionCost::default();
        best_cost.set_max();
        let mut best_phys: Option<RegId> = None;
        let order_limit = self.get_order_limit(order, cost_per_use_limit)?;
        // When we are just looking for a reduced cost per use, don't break any
        // hints, and only evict smaller spill weights.
        if cost_per_use_limit < NO_COST_LIMIT {
            best_cost.broken_hints = 0;
            best_cost.max_weight = virt.weight();
        }
        let mut tried = 0usize;
        for (phys, is_hint) in order.iter() {
            if !is_hint {
                if tried == order_limit {
                    break;
                }
                tried += 1;
            }
            if !self.can_allocate_phys_reg(cost_per_use_limit, phys)
                || !self.can_evict_interference_based_on_cost(virt, phys, false, &mut best_cost, fixed)
            {
                continue;
            }
            // Best so far.
            best_phys = Some(phys);
            // Stop if the hint can be used.
            if is_hint {
                break;
            }
        }
        best_phys
    }

    /// `evictInterference` (RegAllocGreedy.cpp#L617): evicts any interfering
    /// registers that prevent `virt` from being assigned to `phys`.
    fn evict_interference(
        &mut self,
        virt: &Rc<LiveInterval>,
        phys: RegId,
        new_vregs: &mut Vec<u32>,
    ) {
        // Make sure that VirtReg has a cascade number, and assign that cascade
        // number to every evicted register. These live ranges than then only be
        // evicted by a newer cascade, preventing infinite loops.
        let cascade = self.extra.get_or_assign_new_cascade(virt.reg());
        // Collect all interfering virtregs first.
        let mut intfs: Vec<u32> = Vec::new();
        for unit in self.matrix.tri().regunits(phys) {
            intfs.extend(self.matrix.query_vregs(virt.reg(), &virt.range, unit, usize::MAX));
        }
        // Evict them second. This will invalidate the queries.
        for intf in intfs {
            // The same VirtReg may be present in multiple RegUnits. Skip
            // duplicates.
            if !self.matrix.vrm.has_phys(intf) {
                continue;
            }
            let li = self.lis.interval_rc(intf);
            self.matrix.unassign(&li);
            self.extra.set_cascade(intf, cascade);
            self.stats.evicted += 1;
            new_vregs.push(intf);
        }
    }

    /// `getOrderLimit` (RegAllocEvictionAdvisor.cpp#L669): how many registers
    /// of the order to look at when only a cost per use below the limit will
    /// do; none when no register of the class is cheaper.
    fn get_order_limit(
        &self,
        order: &AllocationOrder,
        cost_per_use_limit: u8,
    ) -> Option<usize> {
        let regs = order.get_order();
        let mut order_limit = regs.len();
        if cost_per_use_limit < NO_COST_LIMIT {
            // Check of any registers in RC are below CostPerUseLimit.
            let min_cost = regs.iter().map(|phys| self.env.reg_cost(*phys)).min().unwrap_or(u8::MAX);
            if min_cost >= cost_per_use_limit {
                return None;
            }
            // It is normal for register classes to have a long tail of
            // registers with the same cost. We don't need to look at them if
            // they're too expensive.
            if regs.last().is_some_and(|last| self.env.reg_cost(*last) >= cost_per_use_limit) {
                let mut last_change = 0usize;
                let mut last_cost = u8::MAX;
                for (at, phys) in regs.iter().enumerate() {
                    let cost = self.env.reg_cost(*phys);
                    if cost != last_cost {
                        last_change = at;
                    }
                    last_cost = cost;
                }
                order_limit = last_change;
            }
        }
        Some(order_limit)
    }

    /// `canAllocatePhysReg` (RegAllocEvictionAdvisor.cpp#L695).
    fn can_allocate_phys_reg(
        &self,
        cost_per_use_limit: u8,
        phys: RegId,
    ) -> bool {
        if self.env.reg_cost(phys) >= cost_per_use_limit {
            return false;
        }
        // The first use of a callee-saved register in a function has cost 1.
        // Don't start using a CSR when the CostPerUseLimit is low.
        !(cost_per_use_limit == 1 && is_unused_callee_saved_reg(self.env, &self.matrix, phys))
    }

    /// `tryEvict` (RegAllocGreedy.cpp#L715).
    fn try_evict(
        &mut self,
        virt: &Rc<LiveInterval>,
        order: &AllocationOrder,
        new_vregs: &mut Vec<u32>,
        cost_per_use_limit: u8,
        fixed: &HashSet<u32>,
    ) -> Option<RegId> {
        let best = self.try_find_eviction_candidate(virt, order, cost_per_use_limit, fixed);
        if llrm_support::env_flag!("LLRM_GREEDY_DECISIONS") {
            let verdict = best.map_or_else(|| "none".to_owned(), |phys| self.matrix.tri().name(phys));
            eprintln!("  try evict v{} -> {verdict}", virt.reg());
        }
        let best = best?;
        self.evict_interference(virt, best, new_vregs);
        Some(best)
    }

    // ---- selectOrSplit ------------------------------------------------------

    /// `selectOrSplit` (RegAllocGreedy.cpp#L2328).
    pub fn select_or_split(
        &mut self,
        virt: &Rc<LiveInterval>,
        new_vregs: &mut Vec<u32>,
    ) -> Select {
        let mut fixed: HashSet<u32> = HashSet::default();
        let mut recolor_stack: RecolorStack = Vec::new();
        self.select_or_split_impl(virt, new_vregs, &mut fixed, &mut recolor_stack, 0)
    }

    /// `initializeCSRCost` (RegAllocGreedy.cpp#L2423), the target's branch:
    /// `getCSRFirstUseCost` entry-block executions, scaled by
    /// `getCSRCostScale` percent. No split support, no cost: a range never
    /// pre-splits.
    fn initialize_csr_cost(&mut self) {
        self.csr_cost = BlockFrequency(0);
        let Some(split) = &self.split else { return };
        let entry = split.mbfi.get_entry_freq().get_frequency();
        self.csr_cost =
            csr_cost_of(self.env.csr_cost(), self.env.csr_first_use_cost(), self.env.csr_cost_scale(), entry);
        // DEVIATE CSR-OS-TRIAL: a push and a pop are bytes however cold the
        // call a value lives across.
        if OPT_SIZE.with(std::cell::Cell::get) && csr_free() {
            self.csr_cost = BlockFrequency(0);
        }
    }

    /// Whether a callee-saved register's first use costs anything here. Free,
    /// it is a read of CSR-OS-TRIAL's switch: the price could refuse the
    /// register.
    fn prices_first_use(&self) -> bool {
        if csr_free() {
            note_csr_free();
        }
        self.csr_cost.get_frequency() != 0
    }

    /// `tryAssignCSRFirstTime` (RegAllocGreedy.cpp#L2384): a callee-saved
    /// register costs a `push` and a `pop` the first time it is used, so a
    /// cheaper split (or spill) of the range wins over it. The register to use,
    /// or none, with the pre-split's ranges in `new_vregs`.
    /// A spill chosen over the register sets `cost_per_use_limit` to 1, so
    /// `tryEvict` does not move onto a callee-saved register either.
    fn try_assign_csr_first_time(
        &mut self,
        virt: &Rc<LiveInterval>,
        order: &AllocationOrder,
        phys: RegId,
        cost_per_use_limit: &mut u8,
        new_vregs: &mut Vec<u32>,
    ) -> Option<RegId> {
        let stage = self.extra.get_stage(virt.reg());
        if OPT_SIZE.with(std::cell::Cell::get) {
            CSR_DECIDED.with(|count| count.set(count.get() + 1));
        }
        let csr_cost = self.csr_cost;
        let spill_first = self.env.csr_spill_first();
        let ss = self.split.as_mut()?;
        let mut splitter = Splitter {
            lis: &mut self.lis,
            matrix: &mut self.matrix,
            extra: &mut self.extra,
            ss,
            env: self.env,
            original: &self.original,
            hints: &mut self.hints,
        };
        if OPT_SIZE.with(std::cell::Cell::get) && virt.is_spillable() {
            let (reads, writes, def_reads) = splitter.static_accesses(virt);
            if splitter.env.csr_spill_costs_less(virt.reg(), phys, reads, writes, def_reads) == Some(true) {
                // A split would only make the register this range is not
                // worth: spill it.
                splitter.extra.set_stage(virt.reg(), LiveRangeStage::Spill);
                *cost_per_use_limit = 1;
                return None;
            }
        }
        if stage == LiveRangeStage::Spill && virt.is_spillable() {
            // We choose spill over using the CSR for the first time if the
            // spill cost is lower than CSRCost.
            if splitter.csr_spill_is_dearer(virt, csr_cost, false) {
                return Some(phys);
            }
            // We are going to spill, set CostPerUseLimit to 1 to make sure that
            // we will not use a callee-saved register in tryEvict.
            *cost_per_use_limit = 1;
            return None;
        }
        if spill_first && virt.is_spillable() && !splitter.csr_spill_is_dearer(virt, csr_cost, true) {
            *cost_per_use_limit = 1;
            return None;
        }
        if stage < LiveRangeStage::Split {
            // We choose pre-splitting over using the CSR for the first time if
            // the cost of splitting is lower than CSRCost.
            return splitter.csr_pre_split(virt, order, csr_cost, new_vregs).then_some(phys);
        }
        Some(phys)
    }

    /// `selectOrSplitImpl` (RegAllocGreedy.cpp#L2655).
    fn select_or_split_impl(
        &mut self,
        virt: &Rc<LiveInterval>,
        new_vregs: &mut Vec<u32>,
        fixed: &mut HashSet<u32>,
        recolor_stack: &mut RecolorStack,
        depth: u32,
    ) -> Select {
        let mut cost_per_use_limit = NO_COST_LIMIT;
        // First try assigning a free register.
        let order = self.order_of(virt.reg());
        if let Some(phys) = self.try_assign(virt, &order, new_vregs, fixed) {
            // When NewVRegs is not empty, we may have made decisions such as
            // evicting a virtual register, go with the earlier decisions and
            // use the physical register.
            //
            // DEVIATE CSR2 (no number yet): not while recoloring (`depth > 0`).
            // A pre-split there makes new vregs, which
            // `tryRecoloringCandidates` takes for a failed recolor;
            // recpow -O1 m32 --isel=old went from allocating to an
            // error. The recolored range takes the CSR.
            if depth == 0
                && is_unused_callee_saved_reg(self.env, &self.matrix, phys)
                && new_vregs.is_empty()
                && self.prices_first_use()
            {
                let csr = self.try_assign_csr_first_time(virt, &order, phys, &mut cost_per_use_limit, new_vregs);
                // The price refused the register; taken, it is what a free
                // first use takes, and the function is the same
                // under either.
                if csr.is_none() {
                    note_csr_free();
                }
                // Return now if we decide to use a CSR or create new vregs due
                // to pre-splitting.
                if csr.is_some() || !new_vregs.is_empty() {
                    return csr.map_or(Select::None, Select::Reg);
                }
            } else {
                return Select::Reg(phys);
            }
        }
        // Non empty NewVRegs means VirtReg has been split.
        if !new_vregs.is_empty() {
            return Select::None;
        }
        let stage = self.extra.get_stage(virt.reg());
        // Try to evict a less worthy live range, but only for ranges from the
        // primary queue. The RS_Split ranges already failed to do this,
        // and they should not get a second chance until they have been
        // split.
        if stage != LiveRangeStage::Split {
            if let Some(phys) = self.try_evict(virt, &order, new_vregs, cost_per_use_limit, fixed) {
                // If VirtReg has a hint and that hint is broken record this
                // virtual register as a recoloring candidate for broken hint.
                // Since we evicted a variable in its neighborhood it is likely
                // we can at least partially recolor some of the copy-related
                // live-ranges.
                match self.simple_hint(virt.reg()) {
                    Some(Hint::Virt(_)) => self.record_broken_hint(virt.reg()),
                    Some(Hint::Phys(hint)) if hint != phys => self.record_broken_hint(virt.reg()),
                    _ => {}
                }
                return Select::Reg(phys);
            }
        }
        assert!(new_vregs.is_empty() || depth > 0, "Cannot append to existing NewVRegs");
        // The first time we see a live range, don't try to split or spill.
        // Wait until the second time, when all smaller ranges have been
        // allocated. This gives a better picture of the interference to
        // split around.
        if stage < LiveRangeStage::Split {
            self.extra.set_stage(virt.reg(), LiveRangeStage::Split);
            self.stats.waited += 1;
            new_vregs.push(virt.reg());
            return Select::None;
        }
        if stage < LiveRangeStage::Spill && !virt.empty() {
            // Try splitting VirtReg or interferences.
            if let Some(ss) = self.split.as_mut() {
                let before = new_vregs.len();
                let mut splitter = Splitter {
                    lis: &mut self.lis,
                    matrix: &mut self.matrix,
                    extra: &mut self.extra,
                    ss,
                    env: self.env,
                    original: &self.original,
                    hints: &mut self.hints,
                };
                let phys = splitter.try_split(virt, &order, new_vregs);
                if phys.is_some() || new_vregs.len() != before {
                    return phys.map_or(Select::None, Select::Reg);
                }
            }
        }
        // If we couldn't allocate a register from spilling, there is probably
        // some invalid inline assembly. The base class will report it.
        if stage >= LiveRangeStage::Done || !virt.is_spillable() {
            return self.try_last_chance_recoloring(virt, &order, new_vregs, fixed, recolor_stack, depth);
        }
        // Finally spill VirtReg itself.
        let mut spilled: Vec<u32> = Vec::new();
        let mut shrunk: Vec<u32> = Vec::new();
        {
            let mut vrai = VirtRegAuxInfo::new(self.env, &self.original);
            let ctx =
                SpillContext { lis: &mut self.lis, matrix: &mut self.matrix, vrai: &mut vrai, shrunk: &mut shrunk };
            self.spiller.spill(ctx, virt.reg(), &mut spilled);
            for (reg, hints) in vrai.hints {
                self.hints.insert(reg, hints);
            }
        }
        self.stats.spilled_ranges += 1;
        self.extra.set_stage_all(&spilled, LiveRangeStage::Done);
        new_vregs.extend(spilled);
        new_vregs.extend(shrunk);
        // The live virtual register requesting allocation was spilled, so tell
        // the caller not to allocate anything during this round.
        Select::None
    }

    // ---- last chance recoloring --------------------------------------------

    /// `mayRecolorAllInterferences` (RegAllocGreedy.cpp#L2043): whether the
    /// virtual registers that interfere with `virt` on `phys` may be recolored.
    fn may_recolor_all_interferences(
        &mut self,
        phys: RegId,
        virt: &Rc<LiveInterval>,
        candidates: &mut Vec<Rc<LiveInterval>>,
        fixed: &HashSet<u32>,
    ) -> bool {
        for unit in self.matrix.tri().regunits(phys) {
            // If there is LastChanceRecoloringMaxInterference or more
            // interferences, chances are one would not be
            // recolorable.
            let mut regs =
                self.matrix.query_vregs(virt.reg(), &virt.range, unit, LAST_CHANCE_RECOLORING_MAX_INTERFERENCE);
            if regs.len() >= LAST_CHANCE_RECOLORING_MAX_INTERFERENCE {
                return false;
            }
            regs = self.matrix.query_vregs(virt.reg(), &virt.range, unit, usize::MAX);
            for &intf_reg in regs.iter().rev() {
                // If Intf is done and sits on the same register class as
                // VirtReg, it would not be recolorable as it is
                // in the same state as VirtReg. Exceptions:
                // tied defs, and overlapping tuple members (a register that
                // partially overlaps its candidate may be recolored to a
                // different tuple).
                let assigned = self.matrix.vrm.get_phys(intf_reg);
                let partially_overlaps = assigned.is_some_and(|a| a != phys && self.matrix.tri().overlaps(phys, a));
                let done_same_class = self.extra.get_stage(intf_reg) == LiveRangeStage::Done
                    && self.env.same_reg_class(self.class_reg(intf_reg), self.class_reg(virt.reg()))
                    && !partially_overlaps;
                let tied_exception = self.env.has_tied_def(virt.reg()) && !self.env.has_tied_def(intf_reg);
                if (done_same_class && !tied_exception) || fixed.contains(&intf_reg) || self.pinned.contains(&intf_reg)
                {
                    return false;
                }
                let intf = self.lis.interval_rc(intf_reg);
                if !candidates.iter().any(|c| c.reg() == intf_reg) {
                    candidates.push(intf);
                }
            }
        }
        true
    }

    /// `tryLastChanceRecoloring` (RegAllocGreedy.cpp#L2145): assigns a color to
    /// `virt` by recoloring its interferences.
    fn try_last_chance_recoloring(
        &mut self,
        virt: &Rc<LiveInterval>,
        order: &AllocationOrder,
        new_vregs: &mut Vec<u32>,
        fixed: &mut HashSet<u32>,
        recolor_stack: &mut RecolorStack,
        depth: u32,
    ) -> Select {
        self.stats.last_chance += 1;
        let entry_stack_size = recolor_stack.len();
        // Ranges must be Done.
        assert!(self.extra.get_stage(virt.reg()) >= LiveRangeStage::Done || !virt.is_spillable());
        if depth >= LAST_CHANCE_RECOLORING_MAX_DEPTH {
            return Select::Fail;
        }
        // Mark VirtReg as fixed, i.e., it will not be recolored pass this point
        // in this recoloring "session".
        assert!(!fixed.contains(&virt.reg()));
        fixed.insert(virt.reg());
        for (phys, _) in order.iter() {
            let mut candidates: Vec<Rc<LiveInterval>> = Vec::new();
            let mut current_new_vregs: Vec<u32> = Vec::new();
            // It is only possible to recolor virtual register interference.
            if self.matrix.check_interference(virt, phys) > InterferenceKind::VirtReg {
                continue;
            }
            // Early give up on this PhysReg if it is obvious we cannot recolor
            // all the interferences.
            if !self.may_recolor_all_interferences(phys, virt, &mut candidates, fixed) {
                continue;
            }
            // RecoloringCandidates contains all the virtual registers that
            // interfere with VirtReg on PhysReg (or one of its
            // aliases). Enqueue them for recoloring and perform the
            // actual recoloring.
            let mut queue: BinaryHeap<(u32, u32)> = BinaryHeap::new();
            for rc in &candidates {
                let prio = self.get_priority(rc);
                queue.push((prio, !rc.reg()));
                // Record the current allocation.
                recolor_stack
                    .push((Rc::clone(rc), self.matrix.vrm.get_phys(rc.reg()).expect("interferences are assigned")));
                // unset the related struct.
                self.matrix.unassign(rc);
            }
            // Do as if VirtReg was assigned to PhysReg so that the underlying
            // recoloring has the right information about the interferes and
            // available colors.
            self.matrix.assign(virt, phys);
            let this_virt_reg = virt.reg();
            // Save the current recoloring state.
            let save_fixed = fixed.clone();
            if self.try_recoloring_candidates(&mut queue, &mut current_new_vregs, fixed, recolor_stack, depth) {
                // Push the queued vregs into the main queue.
                new_vregs.extend(current_new_vregs);
                // Do not mess up with the global assignment process. I.e.,
                // VirtReg must be unassigned.
                if self.matrix.vrm.has_phys(this_virt_reg) {
                    self.matrix.unassign(virt);
                    return Select::Reg(phys);
                }
                fixed.remove(&this_virt_reg);
                return Select::None;
            }
            // The recoloring attempt failed, undo the changes.
            *fixed = save_fixed;
            self.matrix.unassign(virt);
            // For a newly created vreg which is also in RecoloringCandidates,
            // don't add it to NewVRegs because its physical
            // register will be restored below.
            for r in &current_new_vregs {
                if candidates.iter().any(|c| c.reg() == *r) {
                    continue;
                }
                new_vregs.push(*r);
            }
            // Roll back our unsuccessful recoloring. Also roll back any
            // successful recolorings in any recursive recoloring
            // attempts. Perform all unassignments prior to
            // reassigning.
            for i in (entry_stack_size..recolor_stack.len()).rev() {
                let li = Rc::clone(&recolor_stack[i].0);
                if self.matrix.vrm.has_phys(li.reg()) {
                    self.matrix.unassign(&li);
                }
            }
            for i in entry_stack_size..recolor_stack.len() {
                let (li, phys) = (Rc::clone(&recolor_stack[i].0), recolor_stack[i].1);
                if !li.empty() && !self.lis.reg_nodbg_empty(li.reg()) {
                    self.matrix.assign(&li, phys);
                }
            }
            // Pop the stack of recoloring attempts.
            recolor_stack.truncate(entry_stack_size);
        }
        // Last chance recoloring did not worked either, give up.
        Select::Fail
    }

    /// `tryRecoloringCandidates` (RegAllocGreedy.cpp#L2276): assigns a new
    /// color to every register in the queue.
    fn try_recoloring_candidates(
        &mut self,
        queue: &mut BinaryHeap<(u32, u32)>,
        new_vregs: &mut Vec<u32>,
        fixed: &mut HashSet<u32>,
        recolor_stack: &mut RecolorStack,
        depth: u32,
    ) -> bool {
        while let Some((_, key)) = queue.pop() {
            let li = self.lis.interval_rc(!key);
            let phys = self.select_or_split_impl(&li, new_vregs, fixed, recolor_stack, depth + 1);
            match phys {
                // When splitting happens, the live-range may actually be empty.
                // In that case, this is okay to continue the recoloring even if
                // we did not find an alternative color for it.
                Select::Fail => return false,
                Select::None if !li.empty() => return false,
                Select::None => continue,
                Select::Reg(phys) => {
                    self.matrix.assign(&li, phys);
                    fixed.insert(li.reg());
                }
            }
        }
        true
    }
}

/// DEVIATE C5's prices of one vreg's candidate registers, one per encoding
/// class (`TargetInstrInfo::encoding_class`).
#[derive(Default)]
struct ClassPrices(Vec<(u8, i64)>);

impl ClassPrices {
    fn seed(
        &mut self,
        class: Option<u8>,
        bytes: i64,
    ) {
        if let Some(class) = class {
            self.0.push((class, bytes));
        }
    }

    /// The bytes of a register of `class`, from `compute` unless the class has
    /// been priced; a register with no class is always priced.
    fn price(
        &mut self,
        class: Option<u8>,
        compute: impl FnOnce() -> i64,
    ) -> i64 {
        let Some(class) = class else { return compute() };
        if let Some(&(_, known)) = self.0.iter().find(|(one, _)| *one == class) {
            return known;
        }
        let bytes = compute();
        self.0.push((class, bytes));
        bytes
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use llrm_lir::registers::Regs;

    use super::*;
    use crate::greedy::matrix::NoFixed;
    use crate::greedy::spill::SimpleSpiller;
    use crate::greedy::virtregmap::RegisterInfo;

    /// C5 priced every candidate register of a vreg by walking all its
    /// instructions (137 k `encoding_bytes` calls, 23.6 M Ir on
    /// memory_expansion O2); eight candidates of two classes are two prices.
    #[test]
    fn test_candidates_of_one_class_are_priced_once() {
        let mut prices = ClassPrices::default();
        prices.seed(Some(0), 0);
        let mut computed = 0;
        for class in [0, 1, 1, 0, 1, 1, 0, 1] {
            prices.price(Some(class), || {
                computed += 1;
                i64::from(class)
            });
        }
        assert_eq!(computed, 1, "class 0 was seeded; class 1 priced once");
        prices.price(None, || {
            computed += 1;
            0
        });
        assert_eq!(computed, 2, "a register without a class is always priced");
    }
    use crate::model::lir::{Block, Insn, LirBlock, LirBody};
    use crate::support::hash::IndexMap;

    /// The line `LLRM_GREEDY_DECISIONS` prints is the one a diff of two builds
    /// reads: it names the interval, its stage, size and weight, and the
    /// outcome. A sys.c function's allocation changed by one removed copy, and
    /// no line said which interval it was (v127, w 0.4365 to 0.3018).
    #[test]
    fn test_an_eviction_line_names_the_interval_the_register_and_the_rule() {
        let line = eviction_line(289, "ECX", "v545 w=6404.0000 is not lighter than v289 w=4717.0000");
        assert_eq!(line, "  evict? v289 ECX: v545 w=6404.0000 is not lighter than v289 w=4717.0000");
    }

    #[test]
    fn test_a_decision_line_names_the_interval_its_stage_weight_and_outcome() {
        let line = decision_line(127, LiveRangeStage::Split, 1, 0.30180937, "assign EBX");
        assert_eq!(line, "dec v127 stage=Split size=1 w=0.3018 -> assign EBX");
    }

    /// Using a callee-saved register for the first time was free
    /// (`tryAssignCSRFirstTime` untranslated), so a range live across one call
    /// in a cold block took EBX and the function paid a push and a pop on every
    /// entry. It costs 30% of two entry executions.
    #[test]
    fn test_a_first_use_of_a_callee_saved_register_costs_thirty_percent_of_two_entries() {
        // BranchProbability is 31-bit fixed point: 30/100 of 2000 rounds to
        // 599.
        let cost = csr_cost_of(0, 2, DEFAULT_CSR_COST_SCALE, 1000).get_frequency();
        assert!(cost.abs_diff(600) <= 1, "{cost}");
    }

    struct Env {
        regs: Vec<RegId>,
    }

    impl SpillWeightEnv for Env {
        fn block_freq_relative_to_entry(
            &self,
            _block: usize,
        ) -> f32 {
            1.0
        }

        fn is_loop_exiting(
            &self,
            _block: usize,
        ) -> bool {
            false
        }

        fn copy_of(
            &self,
            instr: &Insn,
        ) -> Option<(u32, u32)> {
            instr.copy_of()
        }

        fn pinned(
            &self,
            _reg: u32,
        ) -> Option<RegId> {
            None
        }

        fn is_rematerializable(
            &self,
            _instr: &Insn,
        ) -> bool {
            false
        }

        fn reg_mask_slots(&self) -> Vec<SlotIndex> {
            Vec::new()
        }

        fn spill_weight_scale(
            &self,
            _reg: u32,
        ) -> f32 {
            1.0
        }

        fn is_allocatable(
            &self,
            _reg: RegId,
        ) -> bool {
            true
        }
    }

    impl GreedyEnv for Env {
        fn allocation_order(
            &self,
            _virt: u32,
        ) -> Vec<RegId> {
            self.regs.clone()
        }

        fn num_allocatable_regs(
            &self,
            _virt: u32,
        ) -> usize {
            self.regs.len()
        }

        fn copy_cost(
            &self,
            _virt: u32,
        ) -> u32 {
            1
        }

        fn same_reg_class(
            &self,
            _a: u32,
            _b: u32,
        ) -> bool {
            true
        }

        fn has_tied_def(
            &self,
            _virt: u32,
        ) -> bool {
            false
        }

        fn callee_saved_alias(
            &self,
            phys: RegId,
        ) -> Option<RegId> {
            (phys == RegId::EBX).then_some(phys)
        }
    }

    fn insn(
        defines: Vec<u32>,
        uses: Vec<u32>,
    ) -> Arc<Insn> {
        Arc::new(Insn::new(0, None, None, defines, uses))
    }

    fn body(blocks: Vec<Vec<Arc<Insn>>>) -> LirBody {
        let count = blocks.len();
        let blocks = blocks
            .into_iter()
            .enumerate()
            .map(|(at, insns)| {
                let mut block = crate::model::lir::LirBlock::new(at as i64, insns);
                if at + 1 < count {
                    block.succ = vec![at as i64 + 1].into();
                }
                Block::from(block)
            })
            .collect();
        LirBody::new("greedy", 0, blocks, IndexMap::default(), IndexMap::default())
    }

    fn allocator<'a>(
        body: &LirBody,
        env: &'a Env,
    ) -> RAGreedy<'a> {
        let lis = LiveIntervals::new(body);
        let matrix = LiveRegMatrix::new(RegisterInfo::new(Regs(&llrm_x86_m16::REGISTER_INFO)), Box::new(NoFixed));
        let mut greedy = RAGreedy::new(lis, matrix, env, Box::new(SimpleSpiller::default()));
        greedy.calculate_spill_weights_and_hints();
        greedy
    }

    /// No two live values overlap in a register unit; every value that remains
    /// is assigned.
    fn check_valid(greedy: &mut RAGreedy) {
        let regs = greedy.lis.virt_regs();
        let tri = greedy.matrix.tri();
        let mut held: Vec<(Rc<LiveInterval>, RegId)> = Vec::new();
        for reg in regs {
            let li = greedy.lis.interval_rc(reg);
            if li.empty() {
                continue;
            }
            let phys =
                greedy.matrix.vrm.get_phys(reg).unwrap_or_else(|| panic!("value#{reg} was left without a register"));
            held.push((li, phys));
        }
        for (i, (a, ra)) in held.iter().enumerate() {
            for (b, rb) in &held[i + 1..] {
                if a.overlaps(&b.range) {
                    assert!(
                        !tri.overlaps(*ra, *rb),
                        "value#{} in {ra:?} and value#{} in {rb:?} are live together: {a} / {b}",
                        a.reg(),
                        b.reg()
                    );
                }
            }
        }
    }

    /// Fewer values live together than registers: nothing is spilled, nothing
    /// evicted.
    #[test]
    fn test_values_that_fit_are_assigned_without_a_spill() {
        let body = body(vec![vec![insn(vec![1], vec![]), insn(vec![2], vec![]), insn(vec![], vec![1, 2])]]);
        let env = Env { regs: vec![RegId::EAX, RegId::EBX, RegId::ECX] };
        let mut greedy = allocator(&body, &env);
        greedy.allocate_phys_regs();
        check_valid(&mut greedy);
        assert_eq!((greedy.stats.spilled_ranges, greedy.stats.failed), (0, 0));
        assert_ne!(greedy.matrix.vrm.get_phys(1), greedy.matrix.vrm.get_phys(2));
    }

    /// Six values live over one instruction with four registers: two are
    /// spilled, the reload ranges find registers, and the allocation is
    /// valid.
    #[test]
    fn test_values_that_do_not_fit_are_spilled_and_the_reloads_are_assigned() {
        let defs: Vec<Arc<Insn>> = (1..=6).map(|v| insn(vec![v], vec![])).collect();
        let mut insns = defs;
        for pair in [[1, 2], [3, 4], [5, 6], [1, 6], [2, 5]] {
            insns.push(insn(vec![], pair.to_vec()));
        }
        let body = body(vec![insns]);
        let env = Env { regs: vec![RegId::EAX, RegId::EBX, RegId::ECX, RegId::EDX] };
        let mut greedy = allocator(&body, &env);
        greedy.allocate_phys_regs();
        check_valid(&mut greedy);
        assert_eq!(greedy.stats.failed, 0, "every range found a register");
        assert!(greedy.stats.spilled_ranges >= 2, "{:?}", greedy.stats);
    }

    /// `tryAssignCSRFirstTime` chose a spill over the register, but `tryEvict`
    /// had no `CostPerUseLimit` and evicted a lighter range from the unused
    /// callee-saved EBX, paying the push and pop the spill was chosen to avoid.
    #[test]
    fn test_a_cost_limit_of_one_keeps_eviction_off_an_unused_callee_saved_register() {
        let body = body(vec![vec![insn(vec![1], vec![]), insn(vec![], vec![1])]]);
        let env = Env { regs: vec![RegId::EAX, RegId::EBX] };
        let greedy = allocator(&body, &env);
        assert!(!greedy.can_allocate_phys_reg(1, RegId::EBX));
        assert!(greedy.can_allocate_phys_reg(1, RegId::EAX));
        assert!(greedy.can_allocate_phys_reg(NO_COST_LIMIT, RegId::EBX));
    }

    /// A heavier value evicts a lighter one; the evicted one is requeued and
    /// still gets a register.
    #[test]
    fn test_a_heavier_value_evicts_a_lighter_one() {
        // %1 is live across the whole block and used once; %2..%4 are used many
        // times in a shorter range.
        let mut insns = vec![insn(vec![1], vec![]), insn(vec![2], vec![]), insn(vec![3], vec![])];
        for _ in 0..6 {
            insns.push(insn(vec![], vec![2, 3]));
        }
        insns.push(insn(vec![], vec![1]));
        let body = body(vec![insns]);
        let env = Env { regs: vec![RegId::EAX, RegId::EBX] };
        let mut greedy = allocator(&body, &env);
        greedy.allocate_phys_regs();
        check_valid(&mut greedy);
        assert_eq!(greedy.stats.failed, 0);
        assert!(greedy.stats.evicted > 0 || greedy.stats.spilled_ranges > 0, "{:?}", greedy.stats);
        let _ = LirBlock::new(0, Vec::new());
    }

    /// The same program with the definitions in another order allocates the
    /// same number of spills.
    #[test]
    fn test_equivalent_programs_spill_alike() {
        let run = |order: &[u32]| {
            let mut insns: Vec<Arc<Insn>> = order.iter().map(|v| insn(vec![*v], vec![])).collect();
            for pair in [[1, 2], [3, 4], [5, 6], [1, 6], [2, 5]] {
                insns.push(insn(vec![], pair.to_vec()));
            }
            let body = body(vec![insns]);
            let env = Env { regs: vec![RegId::EAX, RegId::EBX, RegId::ECX, RegId::EDX] };
            let mut greedy = allocator(&body, &env);
            greedy.allocate_phys_regs();
            check_valid(&mut greedy);
            greedy.stats.spilled_ranges
        };
        assert_eq!(run(&[1, 2, 3, 4, 5, 6]), run(&[6, 4, 2, 5, 3, 1]));
    }
}
