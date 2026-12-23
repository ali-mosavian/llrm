//! Phi elimination, two-address rewriting and the graph-colouring allocator,
//! over a [`Target`]'s register classes.
//!
//! [`GraphColoring`] is a spike allocator, not the pin's greedy one: precise
//! liveness, an interference graph, aggressive coalescing of copies (it never
//! joins registers that interfere), greedy colouring, no spilling. The emitter
//! and expander read only [`Assignment`].

use std::fmt::Debug;
use std::marker::PhantomData;

use llrm_codegen::coalescer::PinnedCopies;
use llrm_lir::registers::RegId;
use llrm_support::hash::{HashMap, HashSet};

use crate::mfunc::{Inst, Kind, MFunction, Operand, Reg};
use crate::sink::{Jump, split_critical_edge};

/// A copy about to be joined, as [`Target::should_coalesce`] sees it.
pub struct Join<'a> {
    pub source: Side<'a>,
    pub destination: Side<'a>,
    /// The registers the joined value may take.
    pub joined: &'a [RegId],
    /// The frequency of the copy's block, relative to the entry block: how
    /// often the copy the join removes would run.
    pub copy_frequency: f32,
}

impl Join<'_> {
    /// What the join costs the two values' other instructions, weighted by
    /// their blocks' frequencies: each is priced in the cheapest register the
    /// narrower class still has ([`Target::operand_cost`]).
    pub fn extra_cost(&self) -> f32 {
        self.source.extra_cost + self.destination.extra_cost
    }
}

/// One side of a [`Join`].
pub struct Side<'a> {
    /// The registers the value may take before the join.
    pub registers: &'a [RegId],
    /// The sum over the value's other instructions of their block's frequency
    /// times what the join adds to their cost.
    pub extra_cost: f32,
}

/// What the allocator needs to know of a register file.
pub trait Target {
    /// A virtual register's class (`TargetRegisterClass`).
    type Class: Copy + Debug + Eq + 'static;

    /// The class both allow (`constrainRegClass`), if any.
    fn meet(
        one: Self::Class,
        other: Self::Class,
    ) -> Option<Self::Class>;
    /// The class that allows every allocatable register.
    fn any() -> Self::Class;
    /// The registers (roots) a class may use, in allocation order.
    fn candidates(class: Self::Class) -> Vec<RegId>;
    /// `root`'s view for `class` (the byte or word of a register).
    fn view(
        root: RegId,
        class: Self::Class,
    ) -> RegId;
    /// The register a (sub)register is a part of.
    fn root(register: RegId) -> RegId;
    /// A root no allocator hands out (the frame and stack pointers).
    fn reserved(root: RegId) -> bool;
    /// `isIndirectBranch`: the instruction jumps through a register to one of
    /// the blocks it names. The shared SSA stages see it as an indirect jump
    /// (`tail-dup-indirect-size`).
    fn is_indirect_jump(_inst: &crate::mfunc::Inst) -> bool {
        false
    }
    /// `isNotDuplicable` ([`llrm_codegen`'s `Insn::not_duplicable`]).
    fn is_not_duplicable(_inst: &crate::mfunc::Inst) -> bool {
        false
    }
    /// DEVIATE HC1: how many independent instructions `HoistCommonCodeInSuccs`
    /// may look past for an identical one in the other successor. The pin
    /// compares heads only, an intended rule
    /// (<https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/BranchFolding.cpp#L2043>).
    /// Reason: a constant both successors need, one of them behind a load,
    /// stays twice (crc16: `move.l #65535,%d0` on both sides of a guard). Exit:
    /// 2026-11-12, or when the pin hoists past them.
    fn hoist_window() -> usize {
        0
    }
    /// The roots a call leaves unspecified.
    fn caller_saved() -> Vec<RegId>;
    /// Whether two allocatable registers share storage (a pair and its
    /// bytes); a register overlaps itself.
    fn overlaps(
        one: RegId,
        other: RegId,
    ) -> bool {
        one == other
    }
    /// The two byte registers a pair register is made of. Liveness follows
    /// the bytes: a pair read after its bytes were written is not live from
    /// the entry.
    fn lanes_of(_register: RegId) -> Option<[RegId; 2]> {
        None
    }
    /// Whether a register worth `weight` (its mentions, each scaled by its loop
    /// depth) should take `root`, when `first_use` says no other register
    /// of the function has taken it yet. A target whose registers cost
    /// something to use the first time (a callee-saved one is saved and
    /// restored) answers no for a register that gains less, and that register
    /// is spilled (`RAGreedy::tryAssignCSRFirstTime`,
    /// RegAllocGreedy.cpp#L2188).
    fn worth_taking(
        _root: RegId,
        _first_use: bool,
        _weight: u64,
    ) -> bool {
        true
    }

    /// Whether `inst` only moves the lanes of one register into those of
    /// another (the 6502's `PACK` and `UNPACK`): its operands may share
    /// storage, a lane at a time.
    fn moves_lanes(_inst: &Inst) -> bool {
        false
    }

    /// Where `inst` builds or splits a register from its lanes (a
    /// `REG_SEQUENCE`, the z80's `PACK`, the 6502's `PACK` and `UNPACK`):
    /// `(whole, [(part, byte offset, bytes)])`, as operand positions.
    /// DEVIATE: the pin places the lanes by coalescing the copies
    /// `eliminateRegSequence` makes; until the lane model lands (exit
    /// 2026-11-30) each part is hinted the lane of the register its whole is
    /// copied to or from.
    fn lane_moves(_inst: &Inst) -> Option<(usize, Vec<(usize, u32, u32)>)> {
        None
    }

    /// The part of `register` that `inst` reads through its use operand
    /// `operand`, where it reads less than the whole (the Z80's sign test of a
    /// pair reads the high byte). The pin writes the part as a subregister
    /// index on the operand.
    fn read_part(
        _inst: &Inst,
        _operand: usize,
        register: RegId,
    ) -> RegId {
        register
    }

    /// Whether `inst` reads the status flags set by the instruction before
    /// it, where a copy, spill or reload overwrites them: the two are one
    /// instruction to the allocator, which puts nothing between them.
    fn reads_flags_set_just_before(_inst: &Inst) -> bool {
        false
    }

    /// The instructions the first use of a callee-saved register adds, saved
    /// on entry and restored on exit (`getCSRFirstUseCost`).
    fn csr_first_use_cost() -> u32 {
        0
    }

    /// What a callee-saved register and a spill cost in bytes, where `-Os`
    /// prices the first use of a callee-saved register by them (DEVIATE CSR5).
    fn size_bytes() -> Option<llrm_codegen::greedy::targetinfo::SizeBytes> {
        None
    }

    /// The percentage of that cost greedy charges (LLVM's default 30 prices
    /// it below its own spill weights).
    fn csr_cost_scale() -> u32 {
        30
    }

    /// `getCSRCost`: a callee-saved register's cost against an entry block of
    /// frequency 2^14; nonzero, greedy reads it in place of the two above.
    fn csr_cost() -> u32 {
        0
    }

    /// `getCSRCost` where the compile is for size, which keeps the pin's:
    /// a push and a pop are bytes however cold the call a value lives across.
    fn csr_cost_at_size() -> u32 {
        Self::csr_cost()
    }

    /// `STI.enableJoinGlobalCopies()`: the coalescer's `JoinGlobalCopies`. The
    /// pin's is `enableMachineScheduler()`: x86 and AArch64 true; M68k and
    /// WebAssembly false (the default of a target that sets nothing). Here
    /// true, as before, until a target's owner states otherwise.
    ///
    /// m68k (owner greedy-subreg, exit 2026-11-29): keeps true. False is the
    /// pin's value and fixes `fib` -Os (the local copy `v7 = COPY a` joins
    /// before the global `a := b`), but makes 7-9 cells per CPU/level worse
    /// (68000 O2 div_constants_long +284 B), as in idiv_loop_os, where the
    /// pin's own order gives the same `bra` + `moveq #0`. Not flipped while
    /// a strict cell is worse.
    fn joins_global_copies() -> bool {
        true
    }

    /// Whether a join that leaves both values the registers they had is
    /// always taken, without pricing it ([`Target::should_coalesce`] prices
    /// only what a join takes away, so it says yes). A target whose
    /// `should_coalesce` can refuse such a join says no.
    fn joins_unnarrowed_for_free() -> bool {
        true
    }

    /// DEVIATE C15 (`CoalescerEnv::joins_loop_carried_first`): the pin's order.
    fn joins_loop_carried_first() -> bool {
        false
    }

    /// The bytes of a use operand `inst` reads, where it reads less than the
    /// whole: `(operand, byte offset, bytes)`. The sign test of a pair reads
    /// its high byte; liveness takes the rest of the pair as not read there.
    fn read_lanes(_inst: &Inst) -> Option<(usize, u32, u32)> {
        None
    }

    /// Whether `lane_moves`' building instruction (a `PACK`) is converted to
    /// one copy per part into its lane of the whole (`eliminateRegSequence`),
    /// which the coalescer then joins. False: it stays one instruction and the
    /// parts are hinted.
    fn lowers_lanes() -> bool {
        false
    }

    /// Whether a copy into or out of a byte above the low one of a wider value
    /// is joined (`CoalescerPair` with a `SubIdx`). False: such a copy stays.
    fn joins_lanes() -> bool {
        false
    }

    /// `canJoinPhys`: whether a copy between an ordinary value and a pinned
    /// one (an argument register, not reserved) is joined. The pin joins only
    /// reserved registers, so a target that states false leaves the copy to
    /// the allocator, as the pin does. Here joined, as before.
    fn pinned_copies() -> PinnedCopies {
        PinnedCopies::Joined
    }

    /// A jump to the block with id `block`, for a block a shared phase made on
    /// an edge (`PhiElimination`) or a jump it put where a branch fell through.
    /// None: the target has no such form, and a function that needs one is
    /// refused.
    fn branch_to(_block: u32) -> Option<Inst> {
        None
    }

    /// Whether the pre-RA machine scheduler (`MachineScheduler`, run after the
    /// register coalescer in the pin) orders the function before allocation.
    /// Here false: a target opts in once its numbers say so.
    fn schedules_before_allocation() -> bool {
        false
    }

    /// The processor the pre-RA scheduler schedules for
    /// (`TargetSchedModel`). Here the generic one, as before; DEVIATE MS7
    /// until a target states its own.
    fn scheduling_model() -> std::rc::Rc<dyn llrm_codegen::backend::schedmodel::SchedulingModel> {
        std::rc::Rc::new(llrm_codegen::backend::schedmodel::GenericModel)
    }

    /// Whether the row `name`, loading an incoming stack argument (a frame slot
    /// below zero) that nothing writes or takes the address of, is made again
    /// where it is read, not stored and reloaded: the pin's rule for an
    /// immutable fixed stack object (`isLoadFromInvariantOrConstantMemory`).
    /// Only a full-width row that takes any register the value may land in.
    fn is_invariant_argument_load(_name: &str) -> bool {
        false
    }

    /// Whether an instruction made again by the spiller stops setting the
    /// flags its original sets: the reader after the original reads that
    /// original's flags, not those of a copy that stands beside another
    /// instruction. A target whose loads set the flags in hardware (m68k's
    /// `move`) says true, and keeps the flags across the copy itself.
    fn remade_sets_no_flags() -> bool {
        false
    }

    /// The class an instruction must run in to keep the flag lanes it says it
    /// keeps ([`crate::mfunc::Inst::flags_kept`]), given the class of its
    /// operands: `inc` of `a` is `clc; adc #1` on the 6502, which writes carry.
    /// `None`: every class keeps them.
    fn keeping_flags(_class: &Self::Class) -> Option<Self::Class> {
        None
    }

    /// Whether the row `name` loads a frame object a call filled (see
    /// `frame_address`): made again where it is read.
    fn is_buffer_load(_name: &str) -> bool {
        false
    }

    /// The frame object whose address `inst` puts in a register (z80 `LEAFI`),
    /// for the buffers a call fills (`call_result_buffers`); None for the
    /// targets that pass no address of a local to a call this way.
    fn frame_address(_inst: &Inst) -> Option<i32> {
        None
    }

    /// Whether a value is spilled, not given a callee-saved register, when
    /// its spill costs less than the register's first use.
    fn csr_spill_first() -> bool {
        false
    }

    /// What using `register` costs beyond a free one (LLVM's `CostPerUse`):
    /// greedy tries to evict a lighter value from a cheaper register before
    /// it takes a dearer one.
    fn register_cost(_register: RegId) -> u8 {
        0
    }

    /// `TargetRegisterInfo::shouldCoalesce`: whether a copy between two values
    /// is joined into one that may take only the registers both could. A join
    /// narrows both for good, and the allocator cannot widen the survivor.
    fn should_coalesce(join: &Join) -> bool {
        join.extra_cost() <= join.copy_frequency * Self::copy_cost() as f32
    }

    /// Whether a move of a symbol's address is made again where it is read, as
    /// any literal is. The pin does for `MOV32ri` of a global; the price is
    /// the target's: z80's `ld hl, #sym` is 3 B against a spill and a reload,
    /// 6502's pair of immediates is not (the objects grew).
    fn remats_symbol_addresses() -> bool {
        false
    }

    /// `isAsCheapAsAMove` against the copy it replaces: whether making the
    /// literal move `literal` again for a copy from a value that may take
    /// `source` to one that may take `destination` costs no more than the
    /// copy. The pin asks no price, so the default always remats.
    fn literal_move_wins(
        _literal: &llrm_codegen::model::lir::Insn,
        _source: &[RegId],
        _destination: &[RegId],
        _size: bool,
    ) -> bool {
        true
    }

    /// Whether a rematerializable instruction may read registers (the pin's
    /// `isReMaterializable` with `allUsesAvailableAt`, not the trivial form):
    /// AArch64 flags every non-flag-setting `ADD`/`SUB`.
    fn remat_reads_registers() -> bool {
        false
    }

    /// Whether making the literal move `literal` again takes no more bytes than
    /// the copy it replaces, so that a build for size may do it where the
    /// constant stays read (DEVIATE C10 keeps the copy otherwise). The
    /// default is no: a literal move is longer than a register copy on the
    /// machines this was priced for.
    fn literal_move_is_copy_sized(_literal: &llrm_codegen::model::lir::Insn) -> bool {
        false
    }

    /// What one register-to-register copy costs, in the unit of
    /// [`Target::operand_cost`].
    fn copy_cost() -> u32 {
        1
    }

    /// `TII.getInstrCost(COPY, {to, from})`: what the copy of `from` into `to`
    /// costs, in the unit of [`Target::operand_cost`]. Greedy hints a value the
    /// register that makes the copies naming it cheapest (llvm-mos
    /// `getRegAllocationHints`, `COPY`); all 0 is the pin's order.
    fn copy_register_cost(
        _to: RegId,
        _from: RegId,
        _size: bool,
    ) -> u32 {
        0
    }

    /// What the instruction `inst` costs with its operand `operand` in
    /// `register` (clocks or bytes by the target's goal, from its instruction
    /// tables): the 6502's `dec` is one instruction on a zero-page cell and
    /// three in a register that has to be loaded and stored back. Greedy
    /// hints the cheapest register ([`getRegAllocationHints`] from the
    /// descriptor), and `should_coalesce` prices a join by it.
    fn operand_cost(
        _inst: &Inst,
        _operand: usize,
        _register: RegId,
    ) -> u32 {
        0
    }

    /// The registers of the next larger class that holds `order`
    /// (`getLargestLegalSuperClass`), or none when there is none. A value a
    /// join narrowed is a proper subclass: greedy isolates single instructions
    /// around it, and a piece no narrowing instruction names takes the larger
    /// class (`recomputeRegClass`).
    fn larger_order(_order: &[RegId]) -> Option<Vec<RegId>> {
        None
    }

    /// Whether the copy `from` into `to` lowers to an instruction that
    /// overwrites the condition codes (a `move` into an m68k data register).
    fn copy_sets_flags(
        _to: RegId,
        _from: RegId,
    ) -> bool {
        false
    }

    /// `TargetRegisterInfo::getSpillWeightScaleFactor` of the class whose
    /// registers are `order`: what spilling a value of that class costs next
    /// to a unit class (a pair of bytes takes two stores and two loads).
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/CodeGen/CalcSpillWeights.cpp#L398
    fn spill_weight_scale(_order: &[RegId]) -> f32 {
        1.0
    }

    /// The status-flags register, which a machine instruction that `sets_flags`
    /// writes without naming it (the pin's `implicit-def $ccr`). The SSA
    /// converter gives such an instruction a pinned value for it where a later
    /// instruction of the block reads the register by name.
    fn flags_register() -> Option<RegId> {
        None
    }

    /// Registers the code of a spill or a reload overwrites (the 6502's
    /// stack-mode spill goes through `y`): greedy writes spills after it has
    /// chosen registers, so no value may be held in one.
    fn spill_clobbers() -> Vec<RegId> {
        Vec::new()
    }

    /// Whether greedy allocation keeps an `early_clobber` instruction's defs
    /// out of the registers it reads. The spike allocator always does; a target
    /// opts in here where its expansion writes a result before it has read an
    /// address (m68k's zero-extending load).
    fn greedy_early_clobber() -> bool {
        false
    }

    /// The class the instruction `name` names for operand `index`, where it
    /// does (`MCInstrDesc::operands`).
    fn operand_class(
        _name: &str,
        _index: usize,
    ) -> Option<Self::Class> {
        None
    }
    /// Whether the instruction `name` can write its result to a memory place
    /// as it is, so a value it computes needs no move to get there.
    fn writes_memory_in_place(_name: &str) -> bool {
        false
    }

    /// Whether [`commute_accumulator`](crate::commute_accumulator) also
    /// commutes where a source is read by instructions that work on memory
    /// as it is. The caller learns when it did, to price the other choice.
    fn commutes_beyond_one_use() -> bool {
        false
    }
    /// The instruction that stores `register` (of `class`) to frame `slot`;
    /// `None` when the target cannot spill.
    fn spill_store(
        _class: Self::Class,
        _register: Reg,
        _slot: i32,
    ) -> Option<Inst> {
        None
    }
    /// Whether a spill store or reload of a byte of a wider register names the
    /// register of that lane, as every other instruction names the value. A
    /// target whose byte registers are not halves of the wider one (z80's `e`
    /// of `de`) numbers the value as before.
    fn spills_named_by_lane() -> bool {
        false
    }
    /// Whether `spill_store_lane` is stated.
    fn spills_lanes() -> bool {
        false
    }
    /// The instruction that stores `register`, one lane of a spilled value of
    /// `offset` bytes up, to frame `slot`.
    fn spill_store_lane(
        _class: Self::Class,
        _register: Reg,
        _slot: i32,
        _offset: u32,
    ) -> Option<Inst> {
        None
    }
    /// `foldMemoryOperand`: `inst` with its only read of the spilled `register`
    /// taken straight from frame `slot`, where the target has an
    /// instruction form for that; the reload then goes.
    fn fold_spill(
        _inst: &Inst,
        _register: Reg,
        _slot: i32,
    ) -> Option<Inst> {
        None
    }
    /// Whether an instruction named `name` only defines zero, so that spilling
    /// its value is a store of the zero register (`foldMemoryOperandImpl` of a
    /// `COPY` from a physical register).
    fn is_zero_def(_name: &str) -> bool {
        false
    }
    /// The instruction that stores the zero register to frame `slot`.
    fn zero_store(
        _class: Self::Class,
        _slot: i32,
    ) -> Option<Inst> {
        None
    }
    /// The instruction that loads frame `slot` into `register`.
    fn spill_load(
        _class: Self::Class,
        _register: Reg,
        _slot: i32,
    ) -> Option<Inst> {
        None
    }
}

/// No register fits `vreg`; `crowd` are the virtual registers (itself
/// included) that interfere with it or were joined to it.
#[derive(Clone, Debug)]
pub struct Uncolourable {
    pub vreg: u32,
    pub crowd: Vec<u32>,
    /// The virtual registers already coloured with a register that covers one
    /// `vreg` could have used: giving one up makes room.
    pub blockers: Vec<u32>,
}

/// The physical register of each virtual register.
#[derive(Clone, Debug, Default)]
pub struct Assignment(pub Vec<RegId>);

/// An allocator: what the rest of the backend reads.
pub trait Allocate<C> {
    fn allocate(
        &self,
        function: &MFunction<C>,
    ) -> Result<Assignment, String>;
}

/// Where a predecessor's copy of `source` for a successor's phi goes: before
/// the terminators, and before the instruction that sets the flags a
/// terminator reads, since a copy may set them too; but not above an
/// instruction that defines `source`, which must run first.
fn copy_point(
    insts: &[Inst],
    source: Reg,
) -> usize {
    let first = insts.iter().rposition(|inst| !inst.terminator).map_or(0, |last| last + 1);
    if !insts[first..].iter().any(|inst| inst.reads_flags()) {
        return first;
    }
    let Some(setter) = insts[..first].iter().rposition(|inst| inst.sets_flags()) else { return first };
    let defines_source = insts[setter..first]
        .iter()
        .any(|inst| inst.operands.iter().any(|o| matches!(o, Operand::Def(reg) if *reg == source)));
    if defines_source { first } else { setter }
}

/// Where the copy for a phi goes within its block: before the last read of
/// `source` there when `point` is later, so that read is the one that ends
/// `source`'s register and the instruction may reuse it in place (the phi's
/// copy of a value a later `add` consumes is then not the last use that keeps
/// the register). Not past a flag setter its reader needs.
///
/// DEVIATE from `PHIElimination`, which copies at the end of the block.
/// Reason: with the copy last, a value carried to the next iteration stays in
/// its register to the end and the loop's rotation of values costs a move
/// more (fib). Exit: never; a choice, off where the pin's output is wanted.
fn hoisted_point(
    insts: &[Inst],
    source: Reg,
    point: usize,
) -> usize {
    let uses_source = |inst: &Inst| inst.operands.iter().any(|o| matches!(o, Operand::Use(reg) if *reg == source));
    let Some(last) = insts[..point].iter().rposition(uses_source) else { return point };
    let strands_reader = (last..point).any(|at| {
        insts[at].reads_flags()
            && !insts[at].sets_flags()
            && insts[..at].iter().rposition(|i| i.sets_flags()).is_some_and(|setter| setter < last)
    });
    if strands_reader { point } else { last }
}

/// A forward critical edge into a phi gets a block of its own where the
/// copy for the phi would otherwise sit above the instruction that sets the
/// flags its branch reads (see [`copy_point`]): there the copy's register is
/// live across the compare, next to the register the compare reads, and the
/// two cannot share. On the edge the copy follows the compare and the branch.
///
/// DEVIATE from `PHIElimination::SplitPHIEdges`, which splits only an edge
/// whose source is live out past the phis, because the pin puts the copy after
/// the compare and saves `sr` around it. Reason: `move.w %sr` is privileged
/// from the 68010 on. Exit: never; a target choice.
pub fn split_flag_edges<T: Jump, C>(function: &mut MFunction<C>) {
    // built once; each split patches it (a rebuild read every instruction of
    // the function per split: 1,364 of them were 3% of a QB module's compile)
    let mut succs = successors(function);
    'again: loop {
        // how many distinct blocks leave for each block
        let mut preds = vec![0usize; function.blocks.len()];
        let mut last = vec![usize::MAX; function.blocks.len()];
        for (from, out) in succs.iter().enumerate() {
            for &to in out {
                if last[to] != from {
                    last[to] = from;
                    preds[to] += 1;
                }
            }
        }
        for to in 0..function.blocks.len() {
            if preds[to] < 2 {
                continue;
            }
            for phi in function.blocks[to].phis.clone() {
                for (pred, source) in phi.incoming {
                    let insts = &function.blocks[pred].insts;
                    let first = insts.iter().rposition(|inst| !inst.terminator).map_or(0, |last| last + 1);
                    if pred >= to || succs[pred].len() < 2 || copy_point(insts, source) == first {
                        continue;
                    }
                    if let Some(new) = split_critical_edge(function, pred, to, &T::jump) {
                        patch_after_split(function, &mut succs, new);
                        continue 'again;
                    }
                }
            }
        }
        return;
    }
}

/// `succs` after a block was made at `new`, right after the one that was cut
/// from the graph: the blocks from `new` on moved one up, and the two
/// around the cut are read again. What [`successors`] would return.
fn patch_after_split<C>(
    function: &MFunction<C>,
    succs: &mut Vec<Vec<usize>>,
    new: usize,
) {
    for out in succs.iter_mut() {
        for to in out.iter_mut() {
            if *to >= new {
                *to += 1;
            }
        }
    }
    succs.insert(new, Vec::new());
    let position = positions(function);
    for at in [new - 1, new] {
        succs[at] = block_successors(function, at, &position);
    }
    debug_assert_eq!(succs, &rebuilt_successors(function), "a patched table is the rebuilt one");
}

/// The `MFunction` form of the shared `PHIElimination` (`phielimination.rs`),
/// which m68k and z80 run it in place of while their allocators take an
/// `MFunction` (`CompileOptions::shared_prelude` is the bridge, off: the corpus
/// was tuned on this). Keep the two in the pin's order.
/// `PHIElimination`: a phi becomes a copy of each incoming value into a new
/// register at the end of its predecessor, and a copy of that register into
/// the phi's at the top of its block, so parallel phis do not overwrite each
/// other. The allocator joins the registers by their copy hints.
pub fn eliminate_phis<C: Copy>(function: &mut MFunction<C>) {
    eliminate_phis_with(function, false)
}

/// [`eliminate_phis`], with each copy hoisted before the last read of its
/// source in the block where `hoist` (see [`hoisted_point`]).
pub fn eliminate_phis_with<C: Copy>(
    function: &mut MFunction<C>,
    hoist: bool,
) {
    for at in 0..function.blocks.len() {
        let mut heads = Vec::new();
        for phi in std::mem::take(&mut function.blocks[at].phis) {
            function
                .classes
                .push(
                    function.classes[match phi.result {
                        Reg::Virt(v) => v as usize,
                        Reg::Phys(_) => 0,
                    }],
                );
            let temporary = Reg::Virt(function.classes.len() as u32 - 1);
            for (pred, incoming) in phi.incoming {
                let insts = &mut function.blocks[pred].insts;
                let point = copy_point(insts, incoming);
                let point = if hoist { hoisted_point(insts, incoming, point) } else { point };
                // The copy stands under the instruction it is placed before.
                let mut copy = Inst::copy(temporary, incoming);
                copy.origin = insts.get(point).or(insts.last()).map_or(0, |beside| beside.origin);
                insts.insert(point, copy);
            }
            heads.push(Inst::copy(phi.result, temporary));
        }
        // `LowerPHINode` inserts each copy before the earlier ones: the last
        // phi's copy is first. A phi that reads another phi's old value then
        // reads its register before that one is redefined, so the two can
        // share one.
        heads.reverse();
        function.blocks[at].insts.splice(0..0, heads);
    }
}

/// The blocks control can go to from each block: the targets its branches
/// name, and the next block unless the last instruction never falls through.
pub fn successors<C>(function: &MFunction<C>) -> Vec<Vec<usize>> {
    BUILT.with(|count| count.set(count.get() + 1));
    rebuilt_successors(function)
}

fn rebuilt_successors<C>(function: &MFunction<C>) -> Vec<Vec<usize>> {
    let position = positions(function);
    (0..function.blocks.len()).map(|at| block_successors(function, at, &position)).collect()
}

thread_local! {
    static BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times this thread built the table of [`successors`]; a test reads
/// it to see a pass build one per function, not one per split.
#[doc(hidden)]
pub fn successor_tables_built_on_this_thread() -> usize {
    BUILT.with(|count| count.get())
}

/// Block id to position, once: a branch names its target by id.
fn positions<C>(function: &MFunction<C>) -> Vec<usize> {
    let size = function.blocks.iter().map(|block| block.id as usize + 1).max().unwrap_or(0);
    let mut position = vec![usize::MAX; size];
    for (at, block) in function.blocks.iter().enumerate() {
        position[block.id as usize] = at;
    }
    position
}

/// The blocks `function.blocks[at]` branches to, then the one it falls into.
fn block_successors<C>(
    function: &MFunction<C>,
    at: usize,
    position: &[usize],
) -> Vec<usize> {
    let block = &function.blocks[at];
    let mut out: Vec<usize> = block
        .insts
        .iter()
        .flat_map(|inst| &inst.operands)
        .filter_map(|operand| match operand {
            Operand::Block(id) => position.get(*id as usize).copied().filter(|&at| at != usize::MAX),
            _ => None,
        })
        .collect();
    let stops = block.insts.last().is_some_and(|inst| inst.barrier);
    if !stops && at + 1 < function.blocks.len() {
        out.push(at + 1);
    }
    out
}

/// `two_address`: a tied use is copied into the register the instruction
/// defines, so it reads and writes one (`TwoAddressInstructionPass`). The copy
/// disappears when the source dies there and the allocator gives both one
/// register.
pub fn two_address<C>(function: &mut MFunction<C>) {
    for block in &mut function.blocks {
        let mut out = Vec::with_capacity(block.insts.len());
        for mut inst in std::mem::take(&mut block.insts) {
            for (def, used) in std::mem::take(&mut inst.ties) {
                let (Operand::Def(destination), Operand::Use(source)) =
                    (inst.operands[def].clone(), inst.operands[used].clone())
                else {
                    continue;
                };
                if destination == source {
                    continue;
                }
                let mut copy = Inst::copy(destination, source);
                copy.origin = inst.origin;
                out.push(copy);
                inst.operands[used] = Operand::Use(destination);
                // The other uses of the source read the copy too
                // (`processTiedPairs`, TwoAddressInstructionPass.cpp#L1722):
                // `x = add y, y` is `x = y; x = add x, x`, so `y` can die here
                // and share x's register. Not under early clobber, where x is
                // written before the uses read.
                if !inst.early_clobber {
                    for (at, operand) in inst.operands.iter_mut().enumerate() {
                        if at != used && matches!(operand, Operand::Use(other) if *other == source) {
                            *operand = Operand::Use(destination);
                        }
                    }
                }
            }
            out.push(inst);
        }
        block.insts = out;
    }
}

/// A copy of a reserved register into a register defined once is dropped and
/// the register read in its place, so a stack address is `(4,%sp)` and not
/// through an address register (`RegisterCoalescer::joinReservedPhysReg`).
/// Not where the reserved register is written inside the copy's live range
/// (the pin: "deny any overlapping intervals"): `stackrestore` of a
/// `stacksave` taken before a `dynamic_stackalloc` would read the lowered
/// pointer and restore nothing.
pub fn fold_reserved_copies<T: Target>(function: &mut MFunction<T::Class>) {
    let mut defs = vec![0usize; function.classes.len()];
    for operand in function.blocks.iter().flat_map(|block| &block.insts).flat_map(|inst| &inst.operands) {
        if let Operand::Def(Reg::Virt(v)) = operand {
            defs[*v as usize] += 1;
        }
    }
    let mut candidates: HashMap<u32, (usize, usize, RegId)> = HashMap::default();
    for (b, block) in function.blocks.iter().enumerate() {
        for (i, inst) in block.insts.iter().enumerate() {
            if let (Kind::Copy, [Operand::Def(Reg::Virt(v)), Operand::Use(Reg::Phys(p))]) =
                (inst.kind, &inst.operands[..])
                && defs[*v as usize] == 1
                && T::reserved(T::root(*p))
            {
                candidates.insert(*v, (b, i, *p));
            }
        }
    }
    if candidates.is_empty() {
        return;
    }
    let successors = successors(function);
    let mut predecessors = vec![Vec::new(); function.blocks.len()];
    for (b, out) in successors.iter().enumerate() {
        for &to in out {
            predecessors[to].push(b);
        }
    }
    let mentions = Mentions::of::<T>(function, &candidates);
    let mut replace: HashMap<u32, RegId> = HashMap::default();
    for (&v, &(copy_block, copy_at, p)) in &candidates {
        let writes = &mentions.writes[&T::root(p)];
        if !mentions.written_in_live_range(v, (copy_block, copy_at), writes, &successors, &predecessors) {
            replace.insert(v, p);
        }
    }
    for (b, block) in function.blocks.iter_mut().enumerate() {
        let mut at = 0;
        block.insts.retain(|inst| {
            let here = at;
            at += 1;
            !matches!(
                inst.operands.first(),
                Some(Operand::Def(Reg::Virt(v))) if replace.contains_key(v) && candidates[v] == (b, here, replace[v])
            )
        });
    }
    for operand in function.blocks.iter_mut().flat_map(|block| &mut block.insts).flat_map(|inst| &mut inst.operands) {
        if let Operand::Use(Reg::Virt(v)) = operand
            && let Some(p) = replace.get(v)
        {
            *operand = Operand::Use(Reg::Phys(*p));
        }
    }
}

thread_local! {
    static MENTIONS_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many instructions this thread read for the uses and writes
/// [`fold_reserved_copies`] asks about: what a test counts to see that one
/// reading serves every copy.
pub fn mentions_read() -> usize {
    MENTIONS_READ.with(std::cell::Cell::get)
}

/// Where the candidates of [`fold_reserved_copies`] are used and the registers
/// they copy are written, from one reading of the function.
struct Mentions {
    /// The block and instruction of each use of a candidate, in order.
    uses: HashMap<u32, Vec<(usize, usize)>>,
    in_phi: HashSet<u32>,
    /// By root and block, the instructions that write the register, in order.
    writes: HashMap<RegId, HashMap<usize, Vec<usize>>>,
}

impl Mentions {
    fn of<T: Target>(
        function: &MFunction<T::Class>,
        candidates: &HashMap<u32, (usize, usize, RegId)>,
    ) -> Self {
        let mut found = Mentions { uses: HashMap::default(), in_phi: HashSet::default(), writes: HashMap::default() };
        for (_, _, p) in candidates.values() {
            found.writes.entry(T::root(*p)).or_default();
        }
        for (b, block) in function.blocks.iter().enumerate() {
            for (_, register) in block.phis.iter().flat_map(|phi| &phi.incoming) {
                if let Reg::Virt(v) = register {
                    found.in_phi.insert(*v);
                }
            }
            MENTIONS_READ.with(|count| count.set(count.get() + block.insts.len()));
            for (i, inst) in block.insts.iter().enumerate() {
                for operand in &inst.operands {
                    match operand {
                        Operand::Use(Reg::Virt(v)) if candidates.contains_key(v) => {
                            found.uses.entry(*v).or_default().push((b, i));
                        }
                        Operand::Def(Reg::Phys(q)) => {
                            if let Some(blocks) = found.writes.get_mut(&T::root(*q)) {
                                blocks.entry(b).or_default().push(i);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        found
    }

    /// Whether one of `writes` stands between the copy at `(copy_block,
    /// copy_at)` that defines `v` and a use of `v`. A use in a phi counts as
    /// written: the edge's end is not placed here.
    fn written_in_live_range(
        &self,
        v: u32,
        (copy_block, copy_at): (usize, usize),
        writes: &HashMap<usize, Vec<usize>>,
        successors: &[Vec<usize>],
        predecessors: &[Vec<usize>],
    ) -> bool {
        if self.in_phi.contains(&v) {
            return true;
        }
        // the last use of `v` in each block, and the blocks `v` is live into
        let mut last_use: HashMap<usize, usize> = HashMap::default();
        let mut live_in: HashSet<usize> = HashSet::default();
        let mut work = Vec::new();
        for &(b, i) in self.uses.get(&v).into_iter().flatten() {
            last_use.insert(b, i);
            if (b != copy_block || i < copy_at) && live_in.insert(b) {
                work.push(b);
            }
        }
        while let Some(b) = work.pop() {
            work.extend(
                predecessors[b].iter().copied().filter(|&before| before != copy_block && live_in.insert(before)),
            );
        }
        // a block `v` is live out of is the copy's or one it is live into
        let elsewhere = live_in.iter().copied().filter(|&b| b != copy_block);
        elsewhere
            .chain([copy_block])
            .any(
                |b| {
                    let Some(written) = writes.get(&b) else { return false };
                    let from = if b == copy_block { copy_at + 1 } else { 0 };
                    let first = written.partition_point(|&at| at < from);
                    let live_out = successors[b].iter().any(|to| live_in.contains(to));
                    written.get(first).is_some_and(|&at| live_out || last_use.get(&b).is_some_and(|&last| at <= last))
                },
            )
    }
}

/// A node of the interference graph: a virtual register, or a physical one by
/// its root.
struct Nodes {
    count: usize,
    physical: Vec<RegId>,
}

impl Nodes {
    /// The nodes a register stands for: a physical pair is its two bytes.
    fn all<T: Target>(
        &mut self,
        register: Reg,
    ) -> Vec<usize> {
        if let Reg::Phys(p) = register
            && let Some(lanes) = T::lanes_of(T::root(p))
        {
            return lanes.iter().map(|lane| self.of::<T>(Reg::Phys(*lane))).collect();
        }
        vec![self.of::<T>(register)]
    }

    fn of<T: Target>(
        &mut self,
        register: Reg,
    ) -> usize {
        match register {
            Reg::Virt(v) => v as usize,
            Reg::Phys(p) => {
                let root = T::root(p);
                let at = self
                    .physical
                    .iter()
                    .position(|one| *one == root)
                    .unwrap_or_else(
                        || {
                            self.physical.push(root);
                            self.physical.len() - 1
                        },
                    );
                self.count + at
            }
        }
    }
}

/// What an instruction defines and reads, as nodes; a call defines the
/// registers it clobbers.
fn effects<T: Target>(
    inst: &Inst,
    nodes: &mut Nodes,
) -> (Vec<usize>, Vec<usize>) {
    let mut defs = Vec::new();
    let mut uses = Vec::new();
    for operand in &inst.operands {
        match operand {
            Operand::Def(r) if !matches!(r, Reg::Phys(p) if T::reserved(T::root(*p))) => {
                defs.extend(nodes.all::<T>(*r))
            }
            Operand::Use(r) if !matches!(r, Reg::Phys(p) if T::reserved(T::root(*p))) => {
                uses.extend(nodes.all::<T>(*r))
            }
            _ => {}
        }
    }
    if inst.call {
        let clobbered =
            inst.call_clobbers.as_ref().map_or_else(T::caller_saved, |known| known.iter().copied().collect());
        defs.extend(clobbered.iter().map(|root| nodes.of::<T>(Reg::Phys(*root))));
    }
    (defs, uses)
}

/// The nodes live into and out of each block, to a fixed point.
fn liveness<C>(
    function: &MFunction<C>,
    effects_of: &[Vec<(Vec<usize>, Vec<usize>)>],
) -> (Vec<HashSet<usize>>, Vec<HashSet<usize>>) {
    let blocks = function.blocks.len();
    let mut reads = vec![HashSet::default(); blocks];
    let mut writes = vec![HashSet::default(); blocks];
    for (at, block) in effects_of.iter().enumerate() {
        for (defs, uses) in block {
            for u in uses {
                if !writes[at].contains(u) {
                    reads[at].insert(*u);
                }
            }
            writes[at].extend(defs.iter().copied());
        }
    }
    let successors = successors(function);
    let mut live_in = reads.clone();
    let mut live_out = vec![HashSet::default(); blocks];
    loop {
        let mut changed = false;
        for at in (0..blocks).rev() {
            let out: HashSet<usize> = successors[at].iter().flat_map(|next| live_in[*next].iter().copied()).collect();
            let into: HashSet<usize> =
                reads[at].iter().copied().chain(out.iter().copied().filter(|v| !writes[at].contains(v))).collect();
            changed |= out != live_out[at] || into != live_in[at];
            live_out[at] = out;
            live_in[at] = into;
        }
        if !changed {
            return (live_in, live_out);
        }
    }
}

/// The calls each virtual register is live across, as (block, instruction),
/// the last instruction of a block first. One backward walk of each block over
/// its live set: the work is the registers live at each call.
pub(crate) fn call_crossings<T: Target>(function: &MFunction<T::Class>) -> Vec<Vec<(usize, usize)>> {
    let count = function.classes.len();
    let mut nodes = Nodes { count, physical: Vec::new() };
    let effects_of: Vec<Vec<(Vec<usize>, Vec<usize>)>> = function
        .blocks
        .iter()
        .map(|block| block.insts.iter().map(|inst| effects::<T>(inst, &mut nodes)).collect())
        .collect();
    let (_, live_out) = liveness(function, &effects_of);
    let mut crossings = vec![Vec::new(); count];
    for (at, block) in function.blocks.iter().enumerate() {
        let mut live = live_out[at].clone();
        for (i, (defs, uses)) in effects_of[at].iter().enumerate().rev() {
            if block.insts[i].call {
                for &v in live.iter().filter(|&&v| v < count && !defs.contains(&v)) {
                    crossings[v].push((at, i));
                }
            }
            for d in defs {
                live.remove(d);
            }
            live.extend(uses.iter().copied());
        }
    }
    crossings
}

/// The graph colouring allocator.
pub struct GraphColoring<T> {
    /// Join copies that run on every trip of a loop before the ones in a
    /// branch of it (see [`GraphColoring::colour`]).
    pub by_frequency: bool,
    /// Registers that cannot be spilled again (made by spill code), so a colour
    /// that costs more than the register is worth is better than none.
    unspillable: HashSet<u32>,
    marker: PhantomData<T>,
}

impl<T> Default for GraphColoring<T> {
    fn default() -> Self {
        GraphColoring { by_frequency: false, unspillable: HashSet::default(), marker: PhantomData }
    }
}

impl<T: Target> Allocate<T::Class> for GraphColoring<T> {
    fn allocate(
        &self,
        function: &MFunction<T::Class>,
    ) -> Result<Assignment, String> {
        self.colour(function).map_err(|failures| {
            let failed = &failures[0];
            format!(
                "no register for v{} ({:?}); spilling is not translated",
                failed.vreg, function.classes[failed.vreg as usize]
            )
        })
    }
}

impl<T: Target> GraphColoring<T> {
    /// A colourer that joins in the order [`GraphColoring::colour`] describes
    /// where `by_frequency`.
    pub fn by_frequency(by_frequency: bool) -> Self {
        GraphColoring { by_frequency, unspillable: HashSet::default(), marker: PhantomData }
    }

    /// The same, where the registers in `unspillable` take any colour that
    /// fits.
    pub fn with_unspillable(
        mut self,
        unspillable: &HashSet<u32>,
    ) -> Self {
        self.unspillable = unspillable.clone();
        self
    }

    /// The copies in the order the coalescer tries them. `RegisterCoalescer`
    /// goes by loop depth, deeper first, then block number
    /// (`compareMBBPriority`, RegisterCoalescer.cpp L4058). With
    /// `by_frequency`, within a depth the blocks every trip passes through
    /// (those that post-dominate the loop's header, or the entry) come before
    /// the others.
    ///
    /// DEVIATE: the second key. Reason: the pin's greedy allocator splits and
    /// hints around a join that blocks a better one; this one cannot, so a
    /// copy in one arm of a select joined first (the loaded value into the
    /// result) keeps the loop-carried copy, run every trip, from joining.
    /// Exit: the neutral-LIR task.
    fn copies_in_join_order<'a>(
        &self,
        function: &'a MFunction<T::Class>,
    ) -> Vec<&'a Inst> {
        let mut keyed: Vec<((std::cmp::Reverse<usize>, bool, usize), &Inst)> = Vec::new();
        let cfg = crate::cfg::Cfg::new(function);
        for (at, block) in function.blocks.iter().enumerate() {
            let depth = cfg.cycle_depth(at);
            let always = self.by_frequency
                && match cfg.cycle(at) {
                    Some(header) => cfg.post_dominates(at, header),
                    None => cfg.post_dominates(at, 0),
                };
            for inst in block.insts.iter().filter(|inst| inst.kind == Kind::Copy) {
                keyed.push(((std::cmp::Reverse(depth), !always, at), inst));
            }
        }
        if self.by_frequency {
            keyed.sort_by_key(|(key, _)| *key);
        }
        keyed.into_iter().map(|(_, inst)| inst).collect()
    }

    /// Colour every register, or name each one nothing fits, in colouring
    /// order. A register left uncoloured constrains no other, so one round
    /// names every victim the others still leave.
    /// The registers and virtual registers (as nodes) that hold different
    /// values at once, and so cannot share storage.
    fn interference(
        &self,
        function: &MFunction<T::Class>,
    ) -> (usize, Nodes, usize, Vec<HashSet<usize>>) {
        let count = function.classes.len();
        let mut nodes = Nodes { count, physical: Vec::new() };
        let effects_of: Vec<Vec<(Vec<usize>, Vec<usize>)>> = function
            .blocks
            .iter()
            .map(|block| block.insts.iter().map(|inst| effects::<T>(inst, &mut nodes)).collect())
            .collect();
        let total = count + nodes.physical.len();
        let (_, live_out) = liveness(function, &effects_of);
        let mut edges: Vec<HashSet<usize>> = vec![HashSet::default(); total];
        let connect = |a: usize, b: usize, edges: &mut Vec<HashSet<usize>>| {
            if a != b {
                edges[a].insert(b);
                edges[b].insert(a);
            }
        };
        // A register that holds the same value as the one being defined does
        // not interfere with it (`JoinVals`): within a block, a copy gives the
        // value of its source, anything else a new one; a register not yet
        // written in the block holds its own entry value.
        let mut fresh = total as u32;
        for (at, block) in function.blocks.iter().enumerate() {
            let mut current: HashMap<usize, u32> = HashMap::default();
            let mut before = Vec::with_capacity(block.insts.len());
            let mut made: Vec<Vec<u32>> = Vec::with_capacity(block.insts.len());
            for (inst, (defs, uses)) in block.insts.iter().zip(&effects_of[at]) {
                before.push(current.clone());
                let value_of =
                    |node: usize, current: &HashMap<usize, u32>| current.get(&node).copied().unwrap_or(node as u32);
                let copied = (inst.kind == Kind::Copy).then(|| uses.first().map(|u| value_of(*u, &current))).flatten();
                let new: Vec<u32> = defs
                    .iter()
                    .map(|_| {
                        copied.unwrap_or_else(|| {
                            fresh += 1;
                            fresh
                        })
                    })
                    .collect();
                for (d, value) in defs.iter().zip(&new) {
                    current.insert(*d, *value);
                }
                made.push(new);
            }
            let mut live = live_out[at].clone();
            for (i, (defs, uses)) in effects_of[at].iter().enumerate().rev() {
                for (d, value) in defs.iter().zip(&made[i]) {
                    for l in live.iter().filter(|l| !defs.contains(l)) {
                        let held = before[i].get(l).copied().unwrap_or(*l as u32);
                        if held != *value {
                            connect(*d, *l, &mut edges);
                        }
                    }
                    for other in defs {
                        connect(*d, *other, &mut edges);
                    }
                }
                if block.insts[i].early_clobber {
                    for (d, u) in defs.iter().flat_map(|d| uses.iter().map(move |u| (d, u))) {
                        connect(*d, *u, &mut edges);
                    }
                }
                for d in defs {
                    live.remove(d);
                }
                live.extend(uses.iter().copied());
            }
        }
        (count, nodes, total, edges)
    }

    /// Whether `assignment` gives two registers that interfere storage that
    /// overlaps; the first such pair, as text.
    pub fn check(
        &self,
        function: &MFunction<T::Class>,
        assignment: &Assignment,
    ) -> Result<(), String> {
        let (count, nodes, total, edges) = self.interference(function);
        // a virtual register live into the entry is read before anything sets
        // it
        let mut scratch = Nodes { count, physical: Vec::new() };
        let effects_of: Vec<Vec<(Vec<usize>, Vec<usize>)>> = function
            .blocks
            .iter()
            .map(|block| block.insts.iter().map(|inst| effects::<T>(inst, &mut scratch)).collect())
            .collect();
        let (live_in, _) = liveness(function, &effects_of);
        if let Some(entry) = live_in.first()
            && let Some(node) = entry.iter().filter(|node| **node < count).min()
        {
            return Err(format!("{}: {} is read before it is set", function.name, name_of(*node, count)));
        }
        let register_of = |node: usize| -> Option<RegId> {
            if node < count { assignment.0.get(node).copied().map(T::root) } else { Some(nodes.physical[node - count]) }
        };
        let mut lanes: HashSet<(usize, usize)> = HashSet::default();
        for block in &function.blocks {
            for inst in block.insts.iter().filter(|inst| T::moves_lanes(inst)) {
                let nodes_of: Vec<usize> = inst
                    .operands
                    .iter()
                    .filter_map(|operand| match operand {
                        Operand::Def(Reg::Virt(v)) | Operand::Use(Reg::Virt(v)) => Some(*v as usize),
                        _ => None,
                    })
                    .collect();
                for one in &nodes_of {
                    for other in &nodes_of {
                        lanes.insert((*one, *other));
                    }
                }
            }
        }
        for a in 0..total {
            for b in edges[a].iter().filter(|b| **b > a && (a < count || **b < count) && !lanes.contains(&(a, **b))) {
                if let (Some(x), Some(y)) = (register_of(a), register_of(*b))
                    && T::overlaps(x, y)
                {
                    let mut mentions = String::new();
                    for (at, block) in function.blocks.iter().enumerate() {
                        for (i, inst) in block.insts.iter().enumerate() {
                            let mentioned = inst
                                .operands
                                .iter()
                                .any(
                                    |operand| match operand {
                                        Operand::Def(Reg::Virt(v)) | Operand::Use(Reg::Virt(v)) => {
                                            *v as usize == a || *v as usize == *b
                                        }
                                        _ => false,
                                    },
                                );
                            if mentioned {
                                mentions.push_str(&format!("\n  bb{at}.{i}: {:?} {:?}", inst.kind, inst.operands));
                            }
                        }
                    }
                    if llrm_support::env_flag!("LLRM_SPIKE_DUMP") {
                        mentions.clear();
                        for (at, block) in function.blocks.iter().enumerate() {
                            for (i, inst) in block.insts.iter().enumerate() {
                                mentions.push_str(&format!("\n  bb{at}.{i}: {:?} {:?}", inst.kind, inst.operands));
                            }
                        }
                    }
                    return Err(format!(
                        "{}: {} and {} are live together in overlapping registers {x:?} and {y:?}{mentions}",
                        function.name,
                        name_of(a, count),
                        name_of(*b, count)
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn colour(
        &self,
        function: &MFunction<T::Class>,
    ) -> Result<Assignment, Vec<Uncolourable>> {
        let (count, mut nodes, total, mut edges) = self.interference(function);
        let mut parent: Vec<usize> = (0..total).collect();
        fn find(
            parent: &mut [usize],
            mut at: usize,
        ) -> usize {
            while parent[at] != at {
                parent[at] = parent[parent[at]];
                at = parent[at];
            }
            at
        }
        let mut classes: Vec<T::Class> = function.classes.clone();
        classes.resize(total, T::any());
        // `RegisterCoalescer`, aggressively: copies joined in program order
        // unless the two interfere
        for inst in self.copies_in_join_order(function) {
            let (Operand::Def(a), Operand::Use(b)) = (&inst.operands[0], &inst.operands[1]) else { continue };
            if matches!(a, Reg::Phys(p) if T::reserved(T::root(*p)))
                || matches!(b, Reg::Phys(p) if T::reserved(T::root(*p)))
            {
                continue;
            }
            let (a, b) = (find(&mut parent, nodes.of::<T>(*a)), find(&mut parent, nodes.of::<T>(*b)));
            if a == b || edges[a].contains(&b) || (a >= count && b >= count) {
                continue;
            }
            let (keep, drop) = if a >= count {
                (a, b)
            } else if b >= count {
                (b, a)
            } else {
                (a, b)
            };
            let class = if keep >= count {
                let root = nodes.physical[keep - count];
                if !T::candidates(classes[drop]).contains(&root) {
                    continue;
                }
                // `drop` is live with another physical register that shares
                // storage with `root`: joined, both would hold it at once
                if edges[drop]
                    .iter()
                    .any(|n| *n >= count && *n != keep && T::overlaps(nodes.physical[*n - count], root))
                {
                    continue;
                }
                classes[keep]
            } else {
                match T::meet(classes[keep], classes[drop]) {
                    Some(class) => class,
                    None => continue,
                }
            };
            classes[keep] = class;
            parent[drop] = keep;
            let moved: Vec<usize> = edges[drop].drain().collect();
            for n in moved {
                edges[n].remove(&drop);
                if n != keep {
                    edges[n].insert(keep);
                    edges[keep].insert(n);
                }
            }
        }
        let mut colour: HashMap<usize, RegId> = HashMap::default();
        for (at, root) in nodes.physical.iter().enumerate() {
            colour.insert(count + at, *root);
        }
        let mut assigned: Vec<Option<RegId>> = vec![None; count];
        let mentions = crate::spill::costs(function);
        let mut weight = vec![0u64; total];
        for v in 0..count {
            weight[find(&mut parent, v)] += mentions[v];
        }
        let mut taken_roots: Vec<RegId> = Vec::new();
        let mut failures: Vec<Uncolourable> = Vec::new();
        let mut failed_nodes: HashSet<usize> = HashSet::default();
        // the most constrained class first, so a word is not left with what
        // the bytes took
        let minimal = crate::spill::minimal_vregs(function);
        let mut order: Vec<usize> = (0..count).collect();
        let reach: Vec<usize> = (0..count)
            .map(|v| {
                let node = find(&mut parent, v);
                T::candidates(classes[node]).len()
            })
            .collect();
        order.sort_by_key(|v| reach[*v]);
        for v in order {
            let node = find(&mut parent, v);
            if node >= count {
                assigned[v] = Some(T::view(colour[&node], function.classes[v]));
                continue;
            }
            if failed_nodes.contains(&node) {
                continue;
            }
            if !colour.contains_key(&node) {
                let taken: HashSet<RegId> = edges[node].iter().filter_map(|n| colour.get(n).copied()).collect();
                let fits = |root: &RegId| !taken.iter().any(|one| T::overlaps(*one, *root));
                let first_use = |root: &RegId| !taken_roots.iter().any(|one| T::overlaps(*one, *root));
                let candidates = T::candidates(classes[node]);
                // a register the spill code made (one short run) cannot be
                // spilled again
                let chosen = candidates
                    .iter()
                    .copied()
                    .find(
                        |root| fits(root)
                            && (self.unspillable.contains(&(v as u32))
                                || minimal[v]
                                || T::worth_taking(*root, first_use(root), weight[node])),
                    );
                if chosen.is_none() && candidates.iter().any(|root| fits(root)) {
                    let crowd = (0..count as u32).filter(|u| find(&mut parent, *u as usize) == node).collect();
                    failed_nodes.insert(node);
                    failures.push(Uncolourable { vreg: v as u32, crowd, blockers: Vec::new() });
                    continue;
                }
                let Some(chosen) = chosen else {
                    let near: Vec<usize> = edges[node].iter().copied().chain([node]).collect();
                    let crowd = (0..count as u32).filter(|u| near.contains(&find(&mut parent, *u as usize))).collect();
                    let wanted = T::candidates(classes[node]);
                    let blockers = (0..count as u32)
                        .filter(|u| {
                            let other = find(&mut parent, *u as usize);
                            other != node
                                && edges[node].contains(&other)
                                && colour
                                    .get(&other)
                                    .is_some_and(|c| wanted.iter().any(|candidate| T::overlaps(*c, *candidate)))
                        })
                        .collect();
                    failed_nodes.insert(node);
                    failures.push(Uncolourable { vreg: v as u32, crowd, blockers });
                    continue;
                };
                taken_roots.push(chosen);
                colour.insert(node, chosen);
            }
            assigned[v] = Some(T::view(colour[&node], function.classes[v]));
        }
        if !failures.is_empty() {
            return Err(failures);
        }
        Ok(Assignment(assigned.into_iter().map(|one| one.expect("every register is coloured")).collect()))
    }
}

fn name_of(
    node: usize,
    count: usize,
) -> String {
    if node < count { format!("%{node}") } else { format!("physical#{}", node - count) }
}
