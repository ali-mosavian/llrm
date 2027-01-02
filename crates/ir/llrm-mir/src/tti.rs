//! `TargetTransformInfo`'s interface: what an instruction costs on the target,
//! for the readers that price code (InlineCost, the SCEV expander, loop
//! strength reduction, unrolling). A target implements [`Tti`]; the X86 one is
//! `llrm_x86::tti`, translated from `BasicTTIImplBase` and `X86TTIImpl`.
//!
//! # How it works
//! Every query answers a [`Cost`] for one instruction of a scalar type under a
//! [`CostKind`], as the pinned `opt -passes='print<cost-model>'` does for the
//! target (the target crate checks its rows against `opt`). Vector types have
//! no [`Ty`] (T1).
//!
//! # See also
//! `llrm_x86::tti`; the plan page `tti-plan` in docs/architecture.

/// `InstructionCost`: a number of units, or invalid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cost {
    pub value: i64,
    pub valid: bool,
}

/// The inserts of `lanes` priced one by one (`BasicTTIImplBase::
/// getScalarizationOverhead`).
pub fn per_lane_insert_overhead<T: Tti + ?Sized>(
    tti: &T,
    ty: VectorTy,
    lanes: &[u32],
    cost_kind: CostKind,
) -> Option<Cost> {
    let mut total = 0;
    for &index in lanes {
        let cost =
            tti.vector_instr_cost(LaneOp::Insert, ty, Some(index), index == 0, VectorInstrContext::None, cost_kind)?;
        if !cost.valid {
            return None;
        }
        total += cost.value;
    }
    Some(Cost::of(total))
}

/// `BasicTTIImpl::getScalarizationOverhead`: the sum of every lane's insert
/// (lane 0 into poison) and extract rows.
pub fn per_lane_scalarization_overhead<T: Tti + ?Sized>(
    tti: &T,
    ty: VectorTy,
    insert: bool,
    extract: bool,
    cost_kind: CostKind,
) -> Option<Cost> {
    let mut total = 0;
    for index in 0..ty.count {
        for (wanted, op) in [(insert, LaneOp::Insert), (extract, LaneOp::Extract)] {
            if !wanted {
                continue;
            }
            let cost = tti.vector_instr_cost(op, ty, Some(index), index == 0, VectorInstrContext::None, cost_kind)?;
            if !cost.valid {
                return None;
            }
            total += cost.value;
        }
    }
    Some(Cost::of(total))
}

impl Cost {
    pub const FREE: Cost = Cost { value: 0, valid: true };
    pub const BASIC: Cost = Cost { value: 1, valid: true };
    pub const EXPENSIVE: Cost = Cost { value: 4, valid: true };
    pub const INVALID: Cost = Cost { value: 0, valid: false };

    pub const fn of(value: i64) -> Cost {
        Cost { value, valid: true }
    }
}

impl std::ops::Add for Cost {
    type Output = Cost;

    fn add(
        self,
        other: Cost,
    ) -> Cost {
        Cost { value: self.value + other.value, valid: self.valid && other.valid }
    }
}

impl std::ops::Mul<i64> for Cost {
    type Output = Cost;

    fn mul(
        self,
        count: i64,
    ) -> Cost {
        Cost { value: self.value * count, valid: self.valid }
    }
}

/// `TTI::TargetCostKind`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CostKind {
    RecipThroughput,
    Latency,
    CodeSize,
    SizeAndLatency,
}

impl CostKind {
    pub fn index(self) -> usize {
        self as usize
    }
}

/// `TTI::AddressingModeKind`: the indexed addressing modes loop strength
/// reduction favors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddressingMode {
    None,
    PreIndexed,
    PostIndexed,
    All,
}

impl AddressingMode {
    /// `AMK & AMK_PostIndexed`.
    pub fn has_post_indexed(self) -> bool {
        matches!(self, AddressingMode::PostIndexed | AddressingMode::All)
    }
}

/// A fixed-width vector as the vector cost hooks see it: `count` lanes of a
/// scalar type. The scalar [`Ty`] stays scalar (T1); a target that prices
/// vectors answers the `vector_*` hooks of [`Tti`], the others keep their
/// defaults ("no vectors").
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VectorTy {
    pub lane: Ty,
    pub count: u32,
}

/// See [`Tti::instruction_bytes`]: only their ratio is read.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InstructionBytes {
    pub scalar: i64,
    pub vector: i64,
}

/// The element instruction `getVectorInstrCost` prices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LaneOp {
    Insert,
    Extract,
}

/// `TargetTransformInfo::VectorInstrContext` (`getVectorInstrContextHint`): how
/// the scalar of a lane instruction is made or used. An insert of a one-use
/// load is `Load`; an extract whose only user is a store is `Store`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VectorInstrContext {
    None,
    Load,
    Store,
}

/// `TargetTransformInfo::ShuffleKind` (`SK_*`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShuffleKind {
    Broadcast,
    Reverse,
    Select,
    Transpose,
    InsertSubvector,
    ExtractSubvector,
    PermuteSingleSrc,
    PermuteTwoSrc,
    Splice,
}

/// An operand that is a `sext` or a `zext` of `src` lanes, as the pin's `Args`
/// (the operand values of the instruction priced) show it to the widening
/// rules of `getArithmeticInstrCost` and `getCastInstrCost`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExtOperand {
    pub kind: CastKind,
    pub src: Ty,
    /// For a `zext` that is an operand of a `mul`: the leading zero bits
    /// `computeKnownBits` finds in the other operand
    /// (`isBinExtWideningInstruction`, the `umull` form); 0 elsewhere.
    pub other_zero_bits: u32,
}

/// A user of an extension, for `GetUserAbsorbedCastCost`: `op` is the user's
/// operation if it is an `add`, `sub` or `mul` (none: a user that cannot
/// absorb the extension), `operands` what its two operands are, `index` the
/// one that is the extension.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExtUser {
    pub op: Option<ArithOp>,
    pub operands: [Option<ExtOperand>; 2],
    pub index: usize,
}

/// `TargetTransformInfo::RegisterClass`, by the pin's class id: 0 scalar, 1
/// vector.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum RegisterClass {
    Scalar,
    Vector,
}

/// A scalar type as the cost model sees it (T1: vectors are not modelled).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ty {
    Int(u32),
    Float,
    Double,
    X87,
    Pointer,
}

impl Ty {
    /// The cost model's view of an MIR type; none for a vector, aggregate or
    /// other (T1).
    pub fn of(
        types: &crate::types::Types,
        ty: crate::types::TypeId,
    ) -> Option<Ty> {
        use crate::types::{FloatKind, Type};
        match types.get(ty) {
            Type::Int(bits) => Some(Ty::Int(*bits)),
            Type::Float(FloatKind::Float) => Some(Ty::Float),
            Type::Float(FloatKind::Double) => Some(Ty::Double),
            Type::Float(FloatKind::X86Fp80) => Some(Ty::X87),
            Type::Pointer(_) => Some(Ty::Pointer),
            _ => None,
        }
    }

    pub fn is_float(self) -> bool {
        matches!(self, Ty::Float | Ty::Double | Ty::X87)
    }
}

/// `TTI::OperandValueInfo`: what is known of an operand's value.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct OperandInfo {
    pub constant: bool,
    pub power_of_two: bool,
    pub negated_power_of_two: bool,
    /// A vector constant whose lanes differ (`OP_NonUniformConstant`); a
    /// scalar, or a splat, is uniform.
    pub non_uniform: bool,
    /// The constant, sign-extended from its width, where a target prices the
    /// size of an immediate by it; the pin's `OperandValueInfo` has none, and
    /// no target but the m68k reads it.
    pub value: Option<i128>,
}

impl OperandInfo {
    pub const ANY: OperandInfo = OperandInfo {
        constant: false,
        power_of_two: false,
        negated_power_of_two: false,
        non_uniform: false,
        value: None,
    };

    /// A constant operand of this value at `width` bits.
    pub fn constant(
        value: i128,
        width: u32,
    ) -> OperandInfo {
        let bits = if width >= 128 { value as u128 } else { (value as u128) & ((1u128 << width) - 1) };
        let negated = if width >= 128 {
            (value.wrapping_neg()) as u128
        } else {
            ((value.wrapping_neg()) as u128) & ((1u128 << width) - 1)
        };
        OperandInfo {
            constant: true,
            power_of_two: bits != 0 && bits & (bits - 1) == 0,
            negated_power_of_two: negated != 0 && negated & (negated - 1) == 0,
            non_uniform: false,
            value: Some(if width >= 128 || width == 0 {
                value
            } else {
                let shift = 128 - width;
                (((value as u128) << shift) as i128) >> shift
            }),
        }
    }
}

/// The binary operations a cost is asked of, `FNeg` included
/// (`getArithmeticInstrCost`'s opcodes).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArithOp {
    Add,
    Sub,
    Mul,
    SDiv,
    UDiv,
    SRem,
    URem,
    Shl,
    LShr,
    AShr,
    And,
    Or,
    Xor,
    FAdd,
    FSub,
    FMul,
    FDiv,
    FRem,
    FNeg,
}

/// The casts a cost is asked of (`getCastInstrCost`'s opcodes).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CastKind {
    Trunc,
    ZExt,
    SExt,
    FPTrunc,
    FPExt,
    FPToUI,
    FPToSI,
    UIToFP,
    SIToFP,
    PtrToInt,
    IntToPtr,
    BitCast,
}

/// What `getUnrollingPreferences` reads of a loop beyond its cost: AArch64 sets
/// its thresholds by nesting depth and exit count.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LoopShape {
    /// It calls something that is lowered to a call.
    pub has_calls: bool,
    /// The loop's nesting depth, 1 for an outermost loop.
    pub depth: u32,
    /// The blocks outside the loop it can exit to, and the blocks inside that
    /// exit.
    pub exit_blocks: u32,
    pub exiting_blocks: u32,
}

/// The predicate of a comparison.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Predicate {
    Int(crate::opcode::IntPredicate),
    Float(crate::opcode::FloatPredicate),
}

/// A comparison or a select (`getCmpSelInstrCost`'s opcodes).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CmpSel {
    ICmp,
    FCmp,
    Select,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryOp {
    Load,
    Store,
}

/// How a load or store names its memory, for the bytes its address takes in
/// code (`Tti::access_address_cost`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AddressForm {
    pub base: AddressBase,
    /// The offset from the base is a constant of this many bytes' encoding:
    /// 0 none, 1 a byte, 4 a word.
    pub displacement_bytes: u8,
    /// A register scaled into the address.
    pub indexed: bool,
}

/// What an address starts from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddressBase {
    /// A global's own address: the access names it absolutely.
    Global,
    /// A stack slot of the function.
    Frame,
    /// A pointer in a register.
    Register,
}

/// The instruction a constant is an operand of (`getIntImmCostInst`'s opcodes).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImmUser {
    GetElementPtr,
    Store,
    ICmp,
    And,
    Add,
    Sub,
    Divide,
    Mul,
    Or,
    Xor,
    Shift,
    /// A cast, `phi`, call, select, `ret` or load.
    Other,
    /// Anything else: free.
    Unknown,
}

/// One operation of the code LSR's choice leaves behind: its encoded bytes
/// and its clocks, in thousandths (the clocks are read where a level prices
/// both axes; 0 = unstated).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct OpCost {
    pub bytes: u32,
    pub clocks_milli: u32,
}

impl OpCost {
    pub const fn bytes(bytes: u32) -> Self {
        Self { bytes, clocks_milli: 0 }
    }
}

/// Deviations LSR-SIZE-M32 and LSR-SIZE-M16: the target's byte table for the
/// code LSR's formulae leave behind, in the place of the numbers `lsr_use.rs`
/// held. `None` from [`Tti::lsr_size_model`] is the pin's order.
#[derive(Clone, Copy, Debug)]
pub struct LsrSizeModel {
    /// A displacement from a global's address.
    pub disp_global: OpCost,
    /// A frame slot's displacement, laid out after the pass.
    pub disp_frame: OpCost,
    /// A displacement that fits a signed byte.
    pub disp_short: OpCost,
    /// Any other nonzero displacement. A zero one is free.
    pub disp_long: OpCost,
    /// The add or lea for each register not folded into the address, with
    /// its immediate.
    pub base_add: OpCost,
    /// The bytes of the step added each trip to a `bits`-wide counter, by
    /// the step where it is a constant.
    pub step: fn(bits: u32, constant: Option<i64>) -> u32,
    /// The bytes of loading a counter's constant start in the preheader, where
    /// the target prices it by the value (a zero, a byte, a dword). `None`:
    /// `setup` for each, as the pin counts them.
    pub constant_start: Option<fn(bits: u32, value: i64) -> u32>,
    /// A `mov` or `lea` of a register's start in the preheader.
    pub setup: OpCost,
    /// Setup instructions counted for one formula, at most.
    pub setup_cap: u32,
    /// DEVIATE LSR-DERIVED: a recurrence the loop as written derives from its
    /// counter in one instruction a trip has no setup to count
    /// ([`Tuning::lsr_derived_setup_free`]).
    pub derived_setup_free: bool,
    /// Ordering by the model's bytes applies at -Os only; at -O1 the pin's
    /// order stands (LG3's byte test included).
    pub size_only: bool,
    /// The `cmp` an exit test costs when the counter does not end at zero
    /// (a count down to zero takes its flags from the step): its bytes for a
    /// compare of `bits` against an immediate, or a register where `None`.
    pub exit_compare: fn(bits: u32, immediate: Option<i64>) -> u32,
}

impl LsrSizeModel {
    /// The bytes of x86's `[reg + disp]`, as `lsr_use.rs` counted them; one
    /// number (3) for an add, lea or mov with its immediate.
    pub const X86: Self = Self {
        disp_global: OpCost::bytes(4),
        disp_frame: OpCost::bytes(2),
        disp_short: OpCost::bytes(1),
        disp_long: OpCost::bytes(4),
        base_add: OpCost::bytes(3),
        step: |_, _| 3,
        constant_start: None,
        setup: OpCost::bytes(3),
        setup_cap: 4,
        derived_setup_free: false,
        size_only: false,
        exit_compare: |_, _| 0,
    };

    /// The bytes of one address displacement.
    pub fn displacement(
        &self,
        offset: i64,
        global: bool,
        frame: bool,
    ) -> u32 {
        if global {
            self.disp_global.bytes
        } else if frame {
            self.disp_frame.bytes
        } else if offset == 0 {
            0
        } else if i8::try_from(offset).is_ok() {
            self.disp_short.bytes
        } else {
            self.disp_long.bytes
        }
    }
}

/// The bytes of the instructions LSR's setup and exit test are made of.
#[derive(Clone, Copy, Debug)]
pub struct LsrBytes {
    /// A constant's opcode, before its LEB128.
    pub constant: u32,
    /// Reading a local.
    pub local_get: u32,
    /// Writing a local.
    pub local_set: u32,
    /// An add or a compare.
    pub op: u32,
}

/// `TTI::LSRCost`: what loop strength reduction compares formulas by.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LsrCost {
    pub insns: u32,
    pub num_regs: u32,
    pub add_rec_cost: u32,
    /// DEVIATE LSR-PREFIX: the steps of recurrences wider than the target's
    /// own width, each at `Tti::lsr_wide_step_cost` (the pin's rating has no
    /// such term).
    pub wide_steps: u32,
    pub num_iv_muls: u32,
    /// DEVIATE LU17: the target's instructions for the in-line multiplies the
    /// loop as written does to form its induction variables
    /// (`Tti::lsr_written_step_work`), which the pin's rating leaves at zero.
    pub written_work: u32,
    pub num_base_adds: u32,
    pub imm_cost: u32,
    pub setup_cost: u32,
    pub scale_cost: u32,
    /// DEVIATE LU13: frame words a trip reloads or stores for the registers
    /// kept across a call that clobbers them (0 unless the target says so).
    /// Renewed 2026-12-15 on row LU13 (docs/working/z80-deviation-rows.md);
    /// re-measure by 2027-01-07, owner z80.
    pub spills: u32,
}

/// `TTI::MemIndexedMode`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemIndexedMode {
    PreInc,
    PreDec,
    PostInc,
    PostDec,
}

/// Where the trip count a loop is unrolled by comes from. A source of the trip
/// estimate, as the pin's `getSmallBestKnownTC` names them (w9's trip-estimate
/// card, due 2026-12-28).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TripSource {
    /// The pin's own: an exact constant trip count, or its constant maximum.
    #[default]
    Pin,
    /// A bound the pin has no trip count for (DEVIATE OB1): the extent of the
    /// object the loop's accesses run through.
    ObjectBound,
}

/// `TTI::UnrollingPreferences`: what the unroller may do, as the target sets
/// it.
#[derive(Clone, Debug)]
pub struct UnrollingPreferences {
    pub threshold: u32,
    pub max_percent_threshold_boost: u32,
    pub opt_size_threshold: u32,
    pub partial_threshold: u32,
    pub partial_opt_size_threshold: u32,
    pub default_unroll_runtime_count: u32,
    pub max_count: u32,
    pub max_upper_bound: u32,
    pub full_unroll_max_count: u32,
    pub be_insns: u32,
    pub partial: bool,
    pub runtime: bool,
    pub allow_remainder: bool,
    pub unroll_remainder: bool,
    pub allow_expensive_trip_count: bool,
    pub force: bool,
    pub upper_bound: bool,
    pub max_iterations_count_to_analyze: u32,
    /// `UnrollAndJam`: unroll and jam the loop nest (the pin's default: no).
    pub unroll_and_jam: bool,
    /// `UnrollAndJamInnerLoopThreshold`: the size the jammed inner loop may
    /// have (the pin's default: 60).
    pub unroll_and_jam_inner_loop_threshold: u32,
    /// Where the trip count the loop is judged by comes from, set once where
    /// the trips are derived.
    pub trip_source: TripSource,
}

/// `TTI::MemCmpExpansionOptions`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MemCmpExpansionOptions {
    /// Load sizes in bytes, largest first.
    pub load_sizes: Vec<u32>,
    pub max_num_loads: u32,
    pub num_loads_per_block: u32,
    pub allow_overlapping_loads: bool,
    /// Sizes a run of loads may be merged into (three-way compares only).
    pub allowed_tail_expansions: Vec<u32>,
}

/// The fields of `HardwareLoopInfo` a target sets in
/// `isHardwareLoopProfitable`; the pass keeps the rest (the exit block, branch
/// and count it finds).
///
/// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/Analysis/TargetTransformInfo.h#L104>
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HardwareLoopTarget {
    /// `CountType`'s width: the pin's default is 32
    /// (`hardware-loop-counter-bitwidth`).
    pub count_bits: u32,
    /// `LoopDecrement`: what `llvm.loop.decrement` takes off the counter.
    pub loop_decrement: u64,
    /// `IsNestingLegal`: a loop inside another may be a hardware loop.
    pub is_nesting_legal: bool,
    /// `CounterInReg`: the counter is a register value carried round the loop
    /// by a phi (`loop.decrement.reg`), not state the target keeps.
    pub counter_in_reg: bool,
    /// `PerformEntryTest`: the loop's entry guard may be folded into the
    /// counter's set (`test.set.loop.iterations`).
    pub perform_entry_test: bool,
    /// Beyond the pin (PPC's `checkCallInLoop` is its own check): the counter
    /// is lost across a call, so a loop that calls is left alone.
    pub rejects_calls: bool,
    /// Beyond the pin: the counter is one more register, so a loop is
    /// converted only where its own counter dies, replaced by this one.
    pub requires_dead_counter: bool,
}

impl Default for HardwareLoopTarget {
    /// `HardwareLoopInfo(L)`'s defaults.
    fn default() -> Self {
        HardwareLoopTarget {
            count_bits: 32,
            loop_decrement: 1,
            is_nesting_legal: false,
            counter_in_reg: false,
            perform_entry_test: false,
            rejects_calls: false,
            requires_dead_counter: false,
        }
    }
}

/// An argument of a call, as the call sequence sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CallArgument {
    /// The value's type; none for an aggregate or a vector.
    pub ty: Option<Ty>,
    /// The bytes copied onto the stack, for a `byval` argument.
    pub byval_bytes: Option<u64>,
}

/// Rule 1 of the inliner's policy: an `optsize` caller's inline of a callee
/// that stays must not grow the code (SZ1).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SizeRule {
    /// The fewest calls a callee has in the module for the rule to hold its
    /// sites (a callee called once is the pin's: the copy meets constants the
    /// cost model follows, and folds with the sites around it).
    pub min_sites: i64,
    /// Whether the rule stands down where the pin's own cost, net of the
    /// instructions it folds, is below zero: the pin counts that inline as
    /// shrinking the caller (a one-instruction wrapper, a callee whose body
    /// folds away).
    pub yields_to_negative_cost: bool,
    /// Whether the rule stands down for a callee the pin's threshold raises
    /// for `inlinehint` (the C `inline` keyword): where its own cost is under
    /// that threshold the pin's verdict is the rule's.
    pub yields_to_inlinehint: bool,
}

/// What a target states of the inliner's verdict beyond the pin's analyzer.
/// The inliner reads this and nothing else of the target's inline hooks:
/// `Tti::inline_policy` is the one place a target says it.
///
/// DEVIATE: the pin's `getInlineCost` is `cost < threshold` alone (the default
/// policy states nothing). Reason: a small platform's call is 3 bytes and its
/// cycles are few; the two rules of the user's 11-04 ruling are bytes against
/// the call at `-Os`, and bytes against clocks on a hot path at `-O2`/`-O3`.
/// Exit: none; step 4 of `handoff/inline-cost-model-design.md`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InlinePolicy {
    /// Rule 1, at `-Os` and `-Oz`; none: not held.
    pub by_size: Option<SizeRule>,
    /// Rule 2, at `-O2` and `-O3`: what a byte of growth is worth in
    /// thousandths of a clock against the call's latency, weighted by the
    /// site's frequency. 0: the pin's threshold alone.
    pub by_rate: i64,
    /// Whether the rate refuses a speed site whose cost is under the level's
    /// bar; false: it only prices the trials past the bar.
    pub rate_cuts_under_bar: bool,
}

impl InlinePolicy {
    /// The pin's verdict: neither rule.
    pub const PIN: InlinePolicy = InlinePolicy { by_size: None, by_rate: 0, rate_cuts_under_bar: true };
}

/// A call site: its arguments and the static frame its callee builds.
#[derive(Clone, Debug, PartialEq)]
pub struct CallShape {
    pub arguments: Vec<CallArgument>,
    /// The bytes of the callee's static allocas.
    pub callee_frame_bytes: u64,
    /// The bytes of the caller's static allocas: a caller with none has no
    /// frame, and an inlined callee's moves into it instead of vanishing.
    pub caller_frame_bytes: u64,
}

/// A change in cost on both axes a target prices: positive is cheaper.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Saving {
    pub clocks: i32,
    pub bytes: i32,
}

impl std::ops::Add for Saving {
    type Output = Saving;

    fn add(
        self,
        other: Saving,
    ) -> Saving {
        Saving { clocks: self.clocks + other.clocks, bytes: self.bytes + other.bytes }
    }
}

impl std::ops::Sub for Saving {
    type Output = Saving;

    fn sub(
        self,
        other: Saving,
    ) -> Saving {
        Saving { clocks: self.clocks - other.clocks, bytes: self.bytes - other.bytes }
    }
}

/// What `sinkUnusedInvariants` moves to a loop's exit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InvariantSink {
    /// Every value the loop never reads, as the pin.
    Always,
    /// Those chains that keep no operand live across the loop, or leave
    /// fewer values live; with `ties`, as many too.
    Guarded {
        ties: bool,
    },
    Never,
}

/// `SCEVCheapExpansionBudget`: its `cl::opt` default.
pub const SCEV_CHEAP_EXPANSION_BUDGET: u32 = 4;

/// The target a cost is for.
pub trait Tti {
    /// The implementation's name, for what reports which target priced a
    /// decision.
    fn name(&self) -> &'static str {
        "generic"
    }

    /// `TargetLowering::convertSelectOfConstantsToMath`: whether a select
    /// between two scalar integer constants may become arithmetic on its
    /// condition (X86: yes for every scalar integer).
    fn convert_select_of_constants_to_math(&self) -> bool {
        true
    }

    /// Whether a `sext` or `zext` of a simple load is free: the target has the
    /// extending load and both types legalize alike
    /// (`BasicTTIImplBase::getCastInstrCost`, BasicTTIImpl.h:1298-1311, which
    /// `cast_cost` cannot see without the instruction).
    fn ext_load_free(
        &self,
        _op: CastKind,
        _dst: Ty,
        _src: Ty,
    ) -> bool {
        false
    }

    /// Whether a compare with a constant of a `dst`-wide value costs more
    /// than the `src`-wide compare of the same value (x86 real mode: a 32-bit
    /// operand takes a prefix, a byte tests in a byte register or `cmp byte
    /// [m], 0`). `ree` leaves a load whose reader is such a compare: the pin
    /// has no `ree`, and the extension it makes beside the load is what
    /// lets `extload` widen the compare.
    fn wide_compare_dear(
        &self,
        _dst: Ty,
        _src: Ty,
    ) -> bool {
        false
    }

    /// Whether the target's pipeline takes vector values
    /// (`Machine::has_vector_mir`): a function holding one is refused
    /// before the mid-end where it does not. Independent of
    /// [`Self::vector_register_bits`]: a target may hold a vector value and not
    /// widen loops.
    fn vector_values(&self) -> bool {
        false
    }

    /// A general register holds a vector of lanes narrower than itself: the
    /// vectorizer widens bitwise loops by it, and the vectors are lowered to
    /// the integer of their width before selection
    /// (`crate::vectorlower`, gcc's `tree-vect-generic.cc`). Where the target
    /// has vector registers the vectors stay.
    fn word_vectors(&self) -> bool {
        false
    }

    /// `getRegisterBitWidth(RGK_Scalar)`: the bits of a scalar register, 0
    /// where the target does not say.
    fn scalar_register_bits(&self) -> u32 {
        0
    }

    /// `getRegisterBitWidth(FixedWidthVector)`: the bits of the widest vector
    /// register, 0 where the target has none (and the SLP vectorizer is off).
    fn vector_register_bits(&self) -> u32 {
        0
    }

    /// Whether the backend selects a vector `icmp`, `fcmp` and `select`: the
    /// loop vectorizer widens them only where it does. DEVIATE: the pin's
    /// targets all do; here each backend says when its selector has them.
    fn selects_vector_compares(&self) -> bool {
        false
    }

    /// `-enable-early-exit-vectorization` (default true in the pin) where the
    /// backend selects what the vector loop makes: a vector `icmp`,
    /// `reduce.or` of an `i1` vector, and `select` and `reduce.umin` of the
    /// lane numbers. Every port with vector registers says so.
    fn vectorizes_early_exit(&self) -> bool {
        false
    }

    /// `getNumberOfRegisters(ClassID)`: 0 where the target has no vector
    /// registers.
    fn number_of_registers(
        &self,
        _class: RegisterClass,
    ) -> u32 {
        0
    }

    /// `getMaxInterleaveFactor(VF, HasUnorderedReductions)`.
    fn max_interleave_factor(
        &self,
        _vf: u32,
        _has_unordered_reductions: bool,
    ) -> u32 {
        1
    }

    /// Whether the vectorizer widens the remainder of a vector loop too
    /// (`EpilogueVectorizerMainLoop`; `preferEpilogueVectorization`, which
    /// the pin answers by `getMaxInterleaveFactor > 1`). DEVIATE LV-E1 arm64
    /// 2027-01-14 (closes when class row VEC lands; re-measure by 2027-01-07,
    /// owner arm64): opt-in, so a target's vector backend is shown to
    /// select the epilogue's vectors before the planner asks for them.
    fn vectorizes_epilogues(&self) -> bool {
        false
    }

    /// `isFMAFasterThanFMulAndFAdd`: `llvm.fmuladd` is one fused multiply-add
    /// (priced as the multiply). Else it is a multiply and an add.
    fn fmuladd_is_fused(&self) -> bool {
        true
    }

    /// See `Tuning::lsr_constant_setup_is_one`.
    fn lsr_constant_setup_is_one(&self) -> bool {
        false
    }

    /// `shouldMaximizeVectorBandwidth(RGK_FixedWidthVector)`: size the widest
    /// VF by the smallest type in the loop, not the widest.
    fn should_maximize_vector_bandwidth(&self) -> bool {
        false
    }

    /// `enableAggressiveInterleaving(HasReductions)`: interleave a loop that is
    /// not small.
    fn enable_aggressive_interleaving(&self) -> bool {
        false
    }

    /// Whether the backend selects the wide access and shuffles of an
    /// interleave group (`ld2`/`st2` and their zip/uzp fallbacks): the loop
    /// vectorizer widens a strided access only where it does. DEVIATE LV-I0
    /// arm64 2027-01-14 (closes when class row VEC lands; re-measure by
    /// 2027-01-07, owner arm64): the pin's targets all do; here each
    /// backend says when its selector has them.
    fn selects_interleaved_accesses(&self) -> bool {
        false
    }

    /// `isLegalInterleavedAccessType` of a `count`-lane vector of
    /// `element_bits`-bit lanes: one `ldN`/`stN` takes it.
    fn interleaved_access_legal(
        &self,
        _element_bits: u32,
        _count: u32,
    ) -> bool {
        false
    }

    /// `getInterleavedMemoryOpCost` of a full group of `factor` members, each
    /// a `ty` vector (the wide access is `factor * ty.count` lanes, `align`
    /// bytes aligned). `None`: not priced (the BasicTTI fallback is not
    /// translated, LV-I1).
    fn interleaved_memory_op_cost(
        &self,
        _op: MemoryOp,
        _ty: VectorTy,
        _factor: u32,
        _align: u64,
        _kind: CostKind,
    ) -> Option<Cost> {
        None
    }

    /// `getMemoryOpCost` of a vector access of `align` bytes. `None`: the
    /// target does not price (so does not take) vector accesses of this type.
    fn vector_memory_op_cost(
        &self,
        _op: MemoryOp,
        _ty: VectorTy,
        _align: u64,
        _kind: CostKind,
    ) -> Option<Cost> {
        None
    }

    /// What `getMemoryOpCost(Store, <count x lane>, ..., OpInfo)` adds when the
    /// stored vector is a constant: BasicTTIImpl nothing, x86 the load of the
    /// constant (a scalar's is `memory_op_cost`'s `stored_constant`), once for
    /// all its pieces when every lane is the same (`OpInfo.isUniform()`).
    fn constant_store_extra_cost(
        &self,
        _ty: VectorTy,
        _uniform: bool,
        _kind: CostKind,
    ) -> Cost {
        Cost::of(0)
    }

    /// `getArithmeticInstrCost` of a vector operation. `None`: not priced.
    fn vector_arithmetic_cost(
        &self,
        _op: ArithOp,
        _ty: VectorTy,
        _kind: CostKind,
    ) -> Option<Cost> {
        None
    }

    /// `getArithmeticInstrCost` of a vector operation by `second` (`Op2Info`):
    /// a divide by a constant is a few multiplies, not a division. The default
    /// is the cost with no operand information.
    fn vector_arithmetic_cost_op2(
        &self,
        op: ArithOp,
        ty: VectorTy,
        _second: OperandInfo,
        kind: CostKind,
    ) -> Option<Cost> {
        self.vector_arithmetic_cost(op, ty, kind)
    }

    /// The backend selects `llvm.vector.reduce.*` of a vector (the horizontal
    /// step the pin's `ExpandReductions` or the target's lowering makes). A
    /// port that does not yet lowers none, and no loop with a reduction is
    /// widened.
    fn lowers_vector_reductions(&self) -> bool {
        true
    }

    /// DEVIATE LV-NARROW-IV (owner x86-m64, exit 2027-03-10, row LV-NARROW-IV,
    /// or when the pin's instructions:u on scroll are within 1%; measured
    /// 2026-12-01 at 8839355d1e, native m64 bench, the pin's instructions:u
    /// over ours: O2 1.209, O3 1.213 (scroll)): a loop chosen for widening
    /// has its integer chains of the counter narrowed first
    /// (`loopvectorizenarrow`), as gcc's over-widening pattern does.
    fn narrows_induction_chains(&self) -> bool {
        false
    }

    /// The backend selects a vector under a register (`<8 x i8>`): the pin's
    /// `TypeWidenVector` makes it one register, as the x86 targets do. A port
    /// whose backend takes none keeps the loop scalar.
    fn selects_sub_register_vectors(&self) -> bool {
        false
    }

    /// `getArithmeticReductionCost` / `getMinMaxReductionCost` of the
    /// horizontal step of a vector reduction (`llvm.vector.reduce.*` of `ty`);
    /// `ordered`: a float add or multiply in lane order (no `reassoc`). `None`:
    /// not priced.
    fn vector_reduction_cost(
        &self,
        _kind: crate::intrinsics::ReduceKind,
        _ty: VectorTy,
        _ordered: bool,
        _cost_kind: CostKind,
    ) -> Option<Cost> {
        None
    }

    /// `getIntrinsicInstrCost` of `llvm.{s,u}{max,min}` of the fixed vector
    /// `ty`. `None`: not priced.
    fn vector_min_max_cost(
        &self,
        _signed: bool,
        _max: bool,
        _ty: VectorTy,
        _cost_kind: CostKind,
    ) -> Option<Cost> {
        None
    }

    /// `getExtendedReductionCost` of `llvm.vector.reduce.add` of `vec` extended
    /// to the lane `result`, where the target has a native form (AArch64's
    /// `uaddlv`, `uaddlp`). `None`: `BaseT`'s: the reduction of the extended
    /// vector and the extension.
    fn vector_extended_reduction_cost(
        &self,
        _kind: crate::intrinsics::ReduceKind,
        _unsigned: bool,
        _result: Ty,
        _vec: VectorTy,
        _cost_kind: CostKind,
    ) -> Option<Cost> {
        None
    }

    /// `getArithmeticInstrCost` of a vector operation whose operands `args` are
    /// extensions (the widening forms: `smull`, `uaddl`, ...). `Err(())`: the
    /// pin's cost depends on known bits this port does not compute. The
    /// default is the cost with no operand information.
    fn vector_arithmetic_cost_ext(
        &self,
        op: ArithOp,
        ty: VectorTy,
        _args: [Option<ExtOperand>; 2],
        kind: CostKind,
    ) -> Result<Option<Cost>, ()> {
        Ok(self.vector_arithmetic_cost(op, ty, kind))
    }

    /// `getCastInstrCost` of an extension between fixed vectors whose users
    /// are `users`: free where every user absorbs it
    /// (`GetUserAbsorbedCastCost`), else as [`Tti::vector_cast_cost`].
    fn vector_ext_cost(
        &self,
        kind: CastKind,
        dst: VectorTy,
        src: VectorTy,
        _users: &[ExtUser],
        cost_kind: CostKind,
    ) -> Option<Cost> {
        self.vector_cast_cost(kind, dst, src, cost_kind)
    }

    /// `getCastInstrCost` between fixed vectors of one lane count. `None`: not
    /// priced, which is not scalarized: the pin's cost is one this port does
    /// not know.
    fn vector_cast_cost(
        &self,
        _kind: CastKind,
        _dst: VectorTy,
        _src: VectorTy,
        _cost_kind: CostKind,
    ) -> Option<Cost> {
        None
    }

    /// `getCmpSelInstrCost` of a vector compare, or of a select of `ty` by a
    /// vector of conditions; `predicate` is the compare's, or the one that
    /// feeds the select. `None`: not priced.
    fn vector_cmp_sel_cost(
        &self,
        _op: CmpSel,
        _ty: VectorTy,
        _predicate: Option<Predicate>,
        _cost_kind: CostKind,
    ) -> Option<Cost> {
        None
    }

    /// `getCmpSelInstrCost` of a vector compare, where the target prices a
    /// constant second operand differently (`CmpWithConstant`): the default is
    /// [`Tti::vector_cmp_sel_cost`] of one that is not.
    fn vector_compare_cost(
        &self,
        op: CmpSel,
        ty: VectorTy,
        predicate: Predicate,
        _second_constant: bool,
        cost_kind: CostKind,
    ) -> Option<Cost> {
        self.vector_cmp_sel_cost(op, ty, Some(predicate), cost_kind)
    }

    /// `getScalarizationOverhead` of every lane of `ty`: the inserts that build
    /// it from scalars and the extracts that take it apart (`BasicTTIImpl`:
    /// each lane's `getVectorInstrCost`). `None`: a lane is not priced.
    fn scalarization_overhead(
        &self,
        ty: VectorTy,
        insert: bool,
        extract: bool,
        cost_kind: CostKind,
    ) -> Option<Cost> {
        per_lane_scalarization_overhead(self, ty, insert, extract, cost_kind)
    }

    /// `getScalarizationOverhead` of the `lanes` of `ty` alone, as
    /// `BoUpSLP::getGatherCost` asks it: the inserts of the scalars a gather
    /// packs. The default prices each lane (`getVectorInstrCost`, a lane 0
    /// insert into poison free); a target whose hook does not (AArch64's
    /// integer vectors: every lane the same) overrides it.
    fn demanded_insert_overhead(
        &self,
        ty: VectorTy,
        lanes: &[u32],
        cost_kind: CostKind,
    ) -> Option<Cost> {
        per_lane_insert_overhead(self, ty, lanes, cost_kind)
    }

    /// Whether the SLP vectorizer's tree and store chains run: only where the
    /// target's vector costs are priced against the pin (arm64, and x86-64
    /// where it holds vector values). DEVIATE SLP2 arm64 2027-01-14 (closes
    /// when class row SLP lands; re-measure by 2027-01-07, owner arm64): a
    /// target with vector registers and no priced hooks keeps its scalar
    /// code.
    fn slp_priced(&self) -> bool {
        false
    }

    /// The bytes of a common scalar and of a common vector instruction.
    /// `CostKind::CodeSize` counts instructions, which says nothing of bytes
    /// where the two differ.
    fn instruction_bytes(&self) -> InstructionBytes {
        InstructionBytes { scalar: 1, vector: 1 }
    }

    /// Whether `ISD::FMA` is legal, so `getIntrinsicInstrCost` of `fmuladd`
    /// is one fused operation; else it is the `fmul` plus the `fadd`
    /// (BasicTTIImpl.h L2835). The x86 baseline has no FMA.
    fn fused_multiply_add(&self) -> bool {
        true
    }

    /// `getMinVectorRegisterBitWidth`: the narrowest vector the SLP vectorizer
    /// forms (TargetTransformInfoImpl L654: 128).
    fn min_vector_register_bits(&self) -> u32 {
        128
    }

    /// `getMaximumVF(ElemWidth, Opcode)`: the widest VF for `elem_bits`-bit
    /// lanes of `opcode`; 0 where the target puts no limit.
    fn maximum_vf(
        &self,
        _elem_bits: u32,
        _opcode: crate::opcode::Opcode,
    ) -> u32 {
        0
    }

    /// `getStoreMinimumVF(VF, ScalarMemTy, ScalarValTy, ...)`: the VF a store
    /// chain of `vf` lanes of `mem` is cut to at least; `vf` where the target
    /// does not say (TargetTransformInfoImpl L672).
    fn store_minimum_vf(
        &self,
        vf: u32,
        _mem: Ty,
        _value: Ty,
    ) -> u32 {
        vf
    }

    /// `getVectorInstrCost` of one `insertelement` or `extractelement` of
    /// `ty`, at the constant lane `index` (`None`: a variable one).
    /// `into_poison`: the vector inserted into is poison. `None`: not priced.
    fn vector_instr_cost(
        &self,
        _op: LaneOp,
        _ty: VectorTy,
        _index: Option<u32>,
        _into_poison: bool,
        _context: VectorInstrContext,
        _cost_kind: CostKind,
    ) -> Option<Cost> {
        None
    }

    /// `isLegalBroadcastLoad` (pin AArch64TargetTransformInfo.cpp, used at
    /// `getShuffleCost` L7150; the default is a target with no `ld1r`): a load
    /// of one `ty` lane splatted over its vector is one instruction
    /// (AArch64 `ld1r`), so a `CodeSize` splat of a load costs nothing.
    fn legal_broadcast_load(
        &self,
        _ty: VectorTy,
    ) -> bool {
        false
    }

    /// A shuffle whose operands are all constants is constant folded away and
    /// costs nothing (`X86TTIImpl::getShuffleCost`, X86TargetTransformInfo.cpp
    /// L1966: `all_of(Args, isa<Constant>)`). The unroll analysis shows it the
    /// operands it simplified, so a vector loop of folded lanes is priced as
    /// the pin prices it.
    fn shuffle_of_constants_is_free(&self) -> bool {
        false
    }

    /// A price the target gives a shuffle of `source` by `mask` from the mask
    /// alone, before the kind of shuffle is looked at: AArch64's 4-lane
    /// perfect-shuffle table (`getShuffleCost` L7160). `None`: the mask is
    /// priced by its kind.
    fn mask_shuffle_cost(
        &self,
        _source: VectorTy,
        _mask: &[i32],
    ) -> Option<Cost> {
        None
    }

    /// `getShuffleCost` of a `kind` shuffle of `ty` by `mask`. `None`: not
    /// priced (the SLP vectorizer then does not form a tree that needs it).
    fn shuffle_cost(
        &self,
        _kind: ShuffleKind,
        _ty: VectorTy,
        _mask: &[i32],
        _cost_kind: CostKind,
    ) -> Option<Cost> {
        None
    }

    /// Two compares joined by `and`/`or` stay two branches at every level, as
    /// the pin does at optsize (the target's `split_merged_conditions`);
    /// false: the pin's cost rule decides.
    fn splits_merged_conditions(&self) -> bool {
        false
    }

    /// DEVIATE SD103: at optsize two compares joined by `and`/`or` stay two
    /// branches. The pin has no such rule (x86 and the 16-bit table need it
    /// for their registers); false: the target's cost rule decides at optsize
    /// as at any level.
    fn splits_merged_conditions_at_optsize(&self) -> bool {
        true
    }

    /// DEVIATE LSR-OUTER: whether an outer loop's address stepped by `size`
    /// bytes an iteration (`g[i]` over elements of `size`) is reduced to a
    /// counter: what the addressing mode's scale does not absorb is computed
    /// every trip (gcc's ivopts reduces every loop). false: the pin's, which
    /// leaves a loop with a subloop alone.
    fn reduces_outer_address_scale(
        &self,
        size: u128,
    ) -> bool {
        let _ = size;
        false
    }

    /// DEVIATE LSR-OUTER: whether reducing a multiply of the outer loop's
    /// counter (by `multiplier`, none: not a constant) to a counter stepped by
    /// it pays: the clocks of the cheaper of the multiply and its shift-and-add
    /// chain against what a counter held across the inner loop costs each trip.
    /// false: the pin's, which leaves a loop with a subloop alone.
    fn reduces_outer_multiply(
        &self,
        multiplier: Option<u128>,
    ) -> bool {
        let _ = multiplier;
        false
    }

    /// `getJumpConditionMergingParams`: the budget for keeping the compares
    /// of a branch on `a && b` or `a || b` one condition. Split always, where
    /// the target says nothing.
    fn jump_condition_merging_params(
        &self,
        query: &crate::jumpmerge::JumpMergeQuery,
    ) -> crate::jumpmerge::CondMerging {
        let _ = query;
        crate::jumpmerge::CondMerging::SPLIT
    }

    /// The inliner's policy for this target. The default is built from the
    /// hooks below that a target already states, so a target may keep stating
    /// those or return a policy of its own.
    fn inline_policy(&self) -> InlinePolicy {
        InlinePolicy {
            by_size: self
                .opt_size_inline_by_code_size()
                .then(
                    || SizeRule {
                        min_sites: self.opt_size_inline_guard_min_sites(),
                        yields_to_negative_cost: self.opt_size_inline_guard_yields_to_negative_cost(),
                        yields_to_inlinehint: self.opt_size_inline_guard_yields_to_inlinehint(),
                    },
                ),
            by_rate: self.speed_inline_milliclocks_per_byte(),
            rate_cuts_under_bar: self.speed_inline_rate_cuts_under_bar(),
        }
    }

    /// Whether `speed_inline_milliclocks_per_byte` refuses a speed site the
    /// level's bar inlines. True (the default): bytes are priced at every
    /// site; false: the pin's bar decides under it, the rate the trials above.
    fn speed_inline_rate_cuts_under_bar(&self) -> bool {
        true
    }

    /// Whether isel selects a load or store of an integer whose byte size is no
    /// register or power of two (an `i24`: SROA cuts a three-byte slice
    /// into one, as the pin does). DEVIATE (default no): SROA keeps such a
    /// slice whole, where a target's isel has no lowering for
    /// the width (the x87 `long double` slices). Exit: every target that lowers
    /// odd widths says yes.
    fn selects_odd_sized_integers(&self) -> bool {
        false
    }

    /// Whether a callee that allocates may be copied into a recursive caller,
    /// as the pin's `getInlineCost` allows up to 1024 bytes of it
    /// (`TotalAllocaSizeRecursiveCaller`). DEVIATE (default no): a recursion's
    /// depth times the callee's frame overflows a small platform's stack.
    /// Exit: a target that says yes.
    fn inline_frames_into_recursive_callers(&self) -> bool {
        false
    }

    /// Whether an `optsize` caller's inline of a callee that stays must not
    /// grow the code: the callee's `CodeSize` over the instructions the
    /// inline cost did not fold, against the call and the pushes of its
    /// arguments (SZ1). The pin's `OptSizeThreshold` 50 allows growth.
    fn opt_size_inline_by_code_size(&self) -> bool {
        false
    }

    /// Whether the `opt_size_inline_by_code_size` rule also holds a speed
    /// caller at -O1 (a small target's choice). false: -O1 keeps the pin's
    /// threshold, which inlines a small callee that grows the code (clang
    /// -O1, the bar where clocks are judged).
    fn opt_size_inline_rule_at_o1(&self) -> bool {
        false
    }

    /// The cost model the inliner counts a callee's size with, where the
    /// target's `CodeSize` is not bytes: the same model with `CodeSize` in
    /// bytes of code. None: `CodeSize` as it is. The other passes keep
    /// `CodeSize` in the pin's units, which their thresholds are in.
    fn inline_size_view(&self) -> Option<std::rc::Rc<dyn Tti>> {
        None
    }

    /// [`Self::inline_size_view`] for a caller lowered for `speed` (-O2,
    /// -O3), where the target's lowering of an operation is larger than a
    /// size caller's. The default is the one view.
    fn inline_size_view_at(
        &self,
        _speed: bool,
    ) -> Option<std::rc::Rc<dyn Tti>> {
        self.inline_size_view()
    }

    /// What the address of a load or store adds to its `CodeSize`, beyond
    /// the access itself (`memory_op_cost`): the bytes of a global's absolute
    /// address, a frame slot's, a displacement or a scaled index. Free: the
    /// access is priced alone, as the pin does.
    fn access_address_cost(
        &self,
        form: AddressForm,
        kind: CostKind,
    ) -> Cost {
        let _ = (form, kind);
        Cost::FREE
    }

    /// What a `memcpy`, `memmove` or `memset` of `length` bytes (none: not a
    /// constant) costs under `kind`, where the target expands it inline or
    /// into a call by its length. None: `intrinsic_cost` answers.
    fn memory_intrinsic_cost(
        &self,
        family: &str,
        length: Option<u64>,
        kind: CostKind,
    ) -> Option<Cost> {
        let _ = (family, length, kind);
        None
    }

    /// Units a size-optimized caller's inline guard (D11) counts for a
    /// `memcpy`, `memmove` or `memset` of constant `length` bytes that the
    /// target expands inline, as the loads and stores it becomes; the pin
    /// counts one instruction. None: the call-shaped count stands.
    fn size_caller_memory_units(
        &self,
        family: &str,
        length: u64,
    ) -> Option<i64> {
        let _ = (family, length);
        None
    }

    /// Units the inline guard counts for such an intrinsic that stays a call
    /// (an unknown length, or one past the inline limit): its call with
    /// three arguments. None: the pin's count stands.
    fn size_caller_memory_call_units(&self) -> Option<i64> {
        None
    }

    /// Units the SZ2 trial's body sizes count for such an intrinsic of
    /// unknown length at a size-optimized caller: its call with three
    /// arguments, in the units of `CodeSize`. None: the pin's one instruction.
    fn size_trial_memory_call_units(&self) -> Option<i64> {
        None
    }

    /// What computing an address that no addressing mode holds costs (a
    /// `lea` or an add): one unit, as the pin prices it.
    fn address_computation_cost(
        &self,
        kind: CostKind,
    ) -> Cost {
        let _ = kind;
        Cost::BASIC
    }

    /// `getAddressComputationCost` of a scalar access's value type, which is
    /// what `getMemoryInstructionCost` adds to a load or store at VF 1: the
    /// base model answers 0 (AArch64's 1 is the default here).
    fn scalar_access_address_cost(
        &self,
        kind: CostKind,
    ) -> Cost {
        self.address_computation_cost(kind)
    }

    /// `getAddressComputationCost` of one lane of a scalarized access
    /// (`getMemInstScalarizationCost`, which passes a vector of pointers and
    /// the pointer's SCEV): `stride_bytes` is the constant step of the
    /// address between iterations, `None` where it is not one.
    fn scalarized_address_cost(
        &self,
        stride_bytes: Option<i64>,
        kind: CostKind,
    ) -> Cost {
        let _ = stride_bytes;
        self.address_computation_cost(kind)
    }

    /// `prefersVectorizedAddressing`: a scalarized load takes its pointers
    /// apart from a vector (a target with gathers). A store does so always.
    fn prefers_vectorized_addressing(&self) -> bool {
        true
    }

    /// What a call of a function the target lowers to a call, with
    /// `arguments` arguments, costs: one unit for the call and one per
    /// argument, as the pin's `TargetTransformInfoImplBase` prices it.
    fn direct_call_cost(
        &self,
        arguments: i64,
        kind: CostKind,
    ) -> Cost {
        let _ = kind;
        Cost::BASIC * (arguments + 1)
    }

    /// What one call costs the caller and the callee together, in `kind`:
    /// the call and return, the arguments' setup (a by-value copy, a push
    /// past the argument registers), and the frame the callee builds and tears
    /// down. Inlining removes all of it, so the inliner's size and rate bounds
    /// read it in place of the call instruction's flat price. None: the pin's
    /// flat price (the call as one instruction and one per argument).
    fn call_sequence_cost(
        &self,
        shape: &CallShape,
        kind: CostKind,
    ) -> Option<Cost> {
        let _ = (shape, kind);
        None
    }

    /// What a direct call inside a callee's body adds to the caller once the
    /// body is inlined, in `kind`: the call and the arguments' setup, not the
    /// return or the frame, which belong to the function called. None: the
    /// call's flat price.
    fn body_call_cost(
        &self,
        shape: &CallShape,
        kind: CostKind,
    ) -> Option<Cost> {
        let _ = (shape, kind);
        None
    }

    /// DEVIATE INLINE-FRAME: the code-size guard counts the frame a caller
    /// with none builds for the callee's static allocas where the callee
    /// stays (the pin's cost has no frame term). False: the frame is taken to
    /// move, as before.
    fn inline_callee_that_stays_adds_a_caller_frame(&self) -> bool {
        false
    }

    /// What building and tearing down the callee's frame costs in `kind`,
    /// once per call executed. Inlining removes it from the callee, which then
    /// stays or dies: in bytes it is saved once, when the callee dies, and
    /// only where the caller already has a frame. None: no frame term.
    fn callee_frame_cost(
        &self,
        shape: &CallShape,
        kind: CostKind,
    ) -> Option<Cost> {
        let _ = (shape, kind);
        None
    }

    /// What a byte of growth is worth, in thousandths of a clock, to a speed
    /// caller's inline (D11 at speed): the growth is refused when it costs
    /// more than the call's latency saves, weighted by the site's frequency.
    /// 0: the pin's threshold alone.
    fn speed_inline_milliclocks_per_byte(&self) -> i64 {
        0
    }

    /// DEVIATE OB1 (`unrollbound.rs`): the most trips the unroller takes from
    /// the size of the object a loop's accesses run through, as a bound it
    /// unrolls completely by; none: the pin's bound alone.
    fn unroll_object_bound(&self) -> Option<u32> {
        None
    }

    /// Whether a priced inline trial keeps a copy that leaves the module no
    /// larger and saves clocks though no callee goes with it. False: the
    /// callee's credit decides (arm64 -O3 jpeg `decode`: 5,828 -> 7,324 B and
    /// +1.2M instructions when the copies were kept).
    fn inline_trial_keeps_shrinking_copy(&self) -> bool {
        false
    }

    /// Whether a one-slot frame is released by `add` where callee-saved
    /// registers are restored, as the pin does: `emitEpilogue` stands at the
    /// first callee-saved `pop`, where `findDeadCallerSavedReg` answers 0.
    /// DEVIATE SLOT-POP-OS (owner x86, exit 2027-03-31): false, the default,
    /// pops a dead register there instead, at -Os (speed levels never pop the
    /// slot). 2 B (m32) or 3 B (m64) less a site, clocks more on a 486. Row
    /// SLOT-POP-OS.
    fn frame_slot_add_with_saved(&self) -> bool {
        false
    }

    /// DEVIATE SZ2-COLD (owner x86-m32, exit 2027-03-13; measured #10038
    /// 2026-11-15: sfm16 -76 B each, Os counted 99 -> 100; re-measure by
    /// 2027-01-14): the instruction units an -Os trial must save, beyond a
    /// tie, for a copy that runs at most once per run of the program and
    /// whose callee stays. The units count a call as its arguments, not the
    /// argument and result moves it carries, so a copy that wins by a unit
    /// or two grows the code (`unpack`, an out-parameter decode, 6 sites:
    /// +50 B on every soft-float cell once `x == 0 ? 1 : x` became `umax`
    /// and saved two units). A hot copy is kept by its clocks, so the
    /// margin is not taken there. 0: none. Measured 2026-12-01 by ablation
    /// (the pin's value for this id, stamp 4d95b42c51), the pin's minus
    /// ours: QB m32 Os whole -26 B (6 modules: 4 smaller, 2 larger,
    /// control.c +9); vsgcc Os +645 B in 13 cells, clocks -0.4%. Row
    /// M32-SZ2-COLD-OS. Exit 2026-12-21: re-measured; it goes when
    /// the pin's is no worse.
    fn inline_trial_cold_margin(&self) -> i64 {
        0
    }

    /// The largest caller, in instructions, whose refused sites SZ2 tries
    /// inline: a trial runs the simplifier over the whole caller once per
    /// callee tried.
    fn inline_trial_caller_limit(&self) -> usize {
        300
    }

    /// Whether SZ2 trials simplify their copy with the cleanup list, not the
    /// whole one: a trial only counts instructions. False: the whole list.
    fn inline_trial_light_simplify(&self) -> bool {
        false
    }

    /// Whether SZ2 tries all the sites of a callee that stays in one caller as
    /// one unit, not one site at a time: the pin inlines each site on its
    /// cost and lets later passes merge the copies (three `report(const)`
    /// calls sink into one), which a trial of one site cannot see. False: a
    /// site alone. Part of DEVIATE SZ1 (the pin has no SZ2 trial): wasm, exit
    /// 2026-11-20.
    fn inline_trial_groups_sites(&self) -> bool {
        false
    }

    /// Whether a later round of the inliner over one caller skips a callee SZ2
    /// rejected in an earlier round: a round costs the simplifier over the
    /// caller per callee. False: tried again.
    fn inline_trial_skips_rejected(&self) -> bool {
        false
    }

    /// Whether the inliner's size view is measured in encoded bytes: it also
    /// prices what the pin counts free (phis, jumps, the first return, casts)
    /// and the call by its whole sequence, and it serves speed callers only,
    /// a size caller keeping the units its bound was fitted in (DEVIATE
    /// INL-O1 SIZE). False: the view, where there is one, prices every
    /// caller as it did.
    fn inline_size_view_is_measured(&self) -> bool {
        false
    }

    /// Whether a recursive call whose result joins a phi, one associative
    /// operation and the `ret` is turned into an accumulator loop
    /// (TCE-ACC-PHI, `tailcallelim`). The pin does not; GCC's
    /// `pass_tail_recursion` does, so a target with GCC in its bar keeps it and
    /// one measured against the pin alone (wasm) does not.
    fn eliminates_accumulator_through_join(&self) -> bool {
        true
    }

    /// Whether `indirectbr` is expanded to a `switch` over block numbers
    /// before selection (`TargetSubtargetInfo::enableIndirectBrExpand`): the
    /// target has no jump through a register to a block's address.
    fn expands_indirect_br(&self) -> bool {
        false
    }

    /// Whether the -O1 pipeline walks the call graph a second time after the
    /// dead globals and loops are gone, repricing a callee the folds emptied
    /// (`Options::second_inline`, which a driver may turn on at every level).
    fn inline_second_round_at_o1(&self) -> bool {
        false
    }

    /// DEVIATE OS-INLINE-TRIAL-CLOCKS (owner m68k, exit 2027-01-31, measured
    /// 2026-12-01 by ablation, llc c3f83d32e0): whether an -Os call the
    /// target's size bound alone refused (the pin's cost accepts it) is built
    /// inlined as well, the driver keeping the finished code that prices
    /// better (fewer clocks within the target's bytes ceiling). False: the
    /// bound's verdict stands. m68k -Os: QB 126 modules unchanged; tests/run/c
    /// 13 cells change, net -70 B (fix_unsigned64 -16 B, memmove_overlap +10).
    /// Exit: the pin's is no larger on QB and tests/run/c.
    fn opt_size_inline_finished_trial(&self) -> bool {
        false
    }

    /// DEVIATE OS-INLINE-TRIAL (arm64): the most a refused site's modelled
    /// growth may be, in percent of the caller's bytes, for the finished-code
    /// trial to be asked about it: the units refused it, the bytes say it is
    /// about the same, and the loads the copies share are what the model
    /// cannot place. A site the bytes say grows more is not built. None:
    /// every refused site.
    fn opt_size_inline_finished_trial_band(&self) -> Option<i64> {
        None
    }

    /// Whether a run of copies of adjacent cells is `llvm.memcpy` at every
    /// level, where the bytes of the call are fewer (`mergestores`): the
    /// pin's MemCpyOpt forms it, and the size gate is this target's to lift.
    /// False: only when tuned for size.
    fn string_runs_at_speed(&self) -> bool {
        false
    }

    /// `MaxStoresPer{Memset,Memcpy,Memmove}` and their `...OptSize` (in that
    /// order, as [`Tuning`](crate::target::Tuning) has them) where this target
    /// states them: the DAG builder's limits for a constant fill or copy by
    /// pieces. A `Described` machine's `tuning()` was the pin's, so a limit set
    /// only in the target's own table reached the TTI and never the selector
    /// (an -Os experiment changed nothing until traced). None: the pin's.
    fn memory_limits(&self) -> Option<[usize; 6]> {
        None
    }

    /// DEVIATE OS-OUTLINE-TRIAL (owner llrm-target-m68k, exit 2026-12-31):
    /// whether a cold -Os site the size bound accepts, of a callee that
    /// goes with its calls, is also built as a call in a second compile, the
    /// driver keeping the finished code with fewer bytes. The units price a
    /// copy under the bytes the backend writes for it (jpeg_fixed
    /// `put32`: 15 units a copy, a call 18; -20 B outlined). False: the bound's
    /// verdict stands.
    fn opt_size_inline_outline_trial(&self) -> bool {
        false
    }

    /// With `opt_size_inline_outline_trial`: the most distinct callees a module
    /// may have among the candidate sites and still be compiled again. The
    /// trial's compile cost follows the candidates and its gain does not (QB
    /// x86 Os: modules of at most 8 callees hold 75% / 100% of the bytes at
    /// m64 / m32 for a third of the cost). None: no limit.
    fn opt_size_inline_outline_max_callees(&self) -> Option<usize> {
        None
    }

    /// DEVIATE OS-OUTLINE-HOT (owner x86-m32, exit 2027-03-31): with
    /// `opt_size_inline_outline_trial`, a site in a loop is a candidate too.
    /// The trial's verdict is the finished object's bytes and modelled
    /// clocks, as for a cold site; the units cannot see the operands a copy
    /// keeps live across the loop's other call (QB m32 -Os `insp_params`:
    /// the pin inlines, gcc keeps the call, 226 B against 142). False: a
    /// site in a loop is not tried.
    /// Renewed 2026-12-28 at 657263c9c5: switch off, m32 -Os QB +400 B (126
    /// modules), C corpus +106 B.
    fn opt_size_inline_outline_hot_sites(&self) -> bool {
        false
    }

    /// With `opt_size_inline_outline_trial`: a site whose copy the caller folds
    /// to nothing is not a candidate, a copy that costs no byte has none to
    /// save (a QB module m64: 430 such sites, the trial compile +9016 B and a
    /// quarter of the trials' compile cost). False: every accepted cold site
    /// is.
    fn opt_size_inline_outline_skips_folded_copies(&self) -> bool {
        false
    }

    /// Whether a callee the -O1 size bound refused is tried inline as at -Os
    /// (SZ2: the copy stays if the caller comes out smaller), where -O1
    /// prices no byte in clocks. False: the bound's verdict stands.
    fn inline_trials_at_o1(&self) -> bool {
        false
    }

    /// Whether `speed_inline_milliclocks_per_byte` also binds at -O1. False
    /// (the default; -O1 is strict): -O1 prices no byte in clocks and keeps
    /// the pin's threshold alone.
    /// `Tuning::sdiv_by_magnitude`.
    fn sdiv_by_magnitude(&self) -> bool {
        false
    }

    fn speed_inline_rate_at_o1(&self) -> bool {
        false
    }

    /// What a call to a callee whose peak register pressure is `peak` values
    /// costs in clocks to save and restore the registers it must preserve (a
    /// register the callee takes beyond the scratch ones is pushed and popped
    /// once per call). Inlining removes it; the trial prices it. 0: not priced.
    fn callee_saved_clocks(
        &self,
        peak: usize,
    ) -> i64 {
        let _ = peak;
        0
    }

    /// Deviation INL-SPEED-OS-Z80 (arm64 dropped it for the pin's one -Os
    /// threshold): at a size build an SZ2 trial the byte count refuses is
    /// kept where its sites run at least this many times per call of the
    /// caller and the copies save clocks, for at most
    /// `INLINE_SPEED_BYTES_PER_SITE` bytes a site. The pin's
    /// `OptSizeThreshold` and gcc's `-Os` inline a small callee in a hot
    /// loop (jpeg_single -Os: `clamp`, 1.18 M calls, 7% of
    /// the instructions). None: bytes alone.
    fn inline_trial_speed_at_size(&self) -> Option<i64> {
        None
    }

    /// Whether a call over the pin's threshold, in a loop that
    /// `inline_trial_speed_at_size` keeps, is also tried inlined at a size
    /// build (the sites the by-size bound refused are always tried).
    fn inline_hot_trial_at_size(&self) -> bool {
        false
    }

    /// Whether a full unroll's saving is counted over `ASSUMED_TRIPS` runs
    /// of each unknown-count loop around it, as the pin's branch weights
    /// say (up to two). False: such a loop counts once, the runs the
    /// compiler can show.
    fn unroll_assumes_unknown_loops_run(&self) -> bool {
        true
    }

    /// Whether a call to a function of the module destroys what that function
    /// writes, not every caller-saved register (`-enable-ipra`; off in the
    /// pin, on in GCC from -O1).
    fn interprocedural_register_use(&self) -> bool {
        false
    }

    /// DEVIATE IPRA-DSO-LOCAL: see `Tuning::ipra_binds_local`.
    fn ipra_binds_local(&self) -> bool {
        false
    }

    /// DEVIATE IPRA-OS-TRIAL: `Tuning::ipra_trial_at_size`.
    fn ipra_trial_at_size(&self) -> bool {
        false
    }

    /// PINLESS-X86-CSR-SCALE: `Tuning::csr_cost_scale`, the pin's 30 by
    /// default.
    fn csr_cost_scale(&self) -> u32 {
        30
    }

    /// DEVIATE SUBREG-SPILL: `Tuning::folds_subreg_spills`, or its form for
    /// size in a function that is optimized for `size`.
    fn folds_subreg_spills(
        &self,
        _size: bool,
    ) -> bool {
        false
    }

    /// Whether one wider store of constants may start off its own size
    /// (`allowsMemoryAccess` calls the unaligned store fast). False: it starts
    /// at a multiple of its size.
    fn merges_unaligned_stores(&self) -> bool {
        false
    }

    /// Whether a size build's loop rotation copies a header only when the copy
    /// is no bigger than the branches the rotation removes: the loop-closing
    /// jump and the header's own exit test, in `CodeSize`. False: the pass's
    /// header limit alone.
    fn rotation_header_priced_at_size(&self) -> bool {
        false
    }

    /// `Tuning::size_rotation_header_limit`.
    fn size_rotation_header_limit(&self) -> Option<u32> {
        None
    }

    /// Whether a priced full unroll counts a promoted local array's float
    /// accesses as free only while its elements fit the x87 stack's slots.
    fn unroll_promotion_fits_x87_stack(&self) -> bool {
        false
    }

    /// DEVIATE ARM64-UNROLL-PRICE arm64 2027-01-14 (closes when class row LOOP
    /// lands; re-measure by 2027-01-07, owner arm64): whether a loop of a nest
    /// of known trips that reads no counter of the loops around it is
    /// priced like any other full unroll instead of following the nest's
    /// decision (unrolling the nest folds nothing there), and a priced
    /// unroll counts the constant trips of the loops around it, not 32
    /// each. False: the nest bypass holds for every such loop, the pin's
    /// threshold alone, and 32 a loop. A load's address does not count as a
    /// counter read (2026-11-07, owner w15, exit 2026-11-30: tile -O2 364 B
    /// and 2,155 instructions, rolled 68 B and 4,181).
    fn unroll_prices_nest_loops_without_outer_counter(&self) -> bool {
        false
    }

    /// DEVIATE PHICONST-2 (owner x86-m32, exit 2027-03-13, re-measure by
    /// 2027-01-14, measured 2026-12-01 by ablation (the pin's value for
    /// this id, stamp d41ccca1c3), the pin's minus ours: x_cordic m32 -O3
    /// +3.0% clk (+800), equal bytes; goes when the pin's is no worse): a
    /// phi of constants is folded into the users that fold, in a loop, and
    /// through a phi of constants behind a diamond. A move per edge the
    /// fold adds is paid by the operation it removes, which pays only where
    /// a byte is cheap against a clock: x86 m32 (x_cordic -O3 -800 clk);
    /// m16 grew 5 to 11 B (rate 2 B a clock).
    fn folds_phi_constant_chains(&self) -> bool {
        false
    }

    /// Whether a size build's loop rotation copies a header only when its
    /// exit test folds in the preheader (RS1). False: the pass's header limit
    /// alone.
    fn rotation_guard_must_fold_at_size(&self) -> bool {
        false
    }

    /// Deviations ROTATION-TRIAL (exit 2027-03-13) and ROTATION-TRIAL-ARM64
    /// (beyond the pin): at a size build a counted loop RS1 still rotates is
    /// also tried unrotated in a second compile, and the smaller object is
    /// kept. Needs [`Self::rotation_guard_must_fold_at_size`]. False: no
    /// trial. DEVIATE ROTATION-HOT (beyond the pin, owner x86-m32, exit
    /// 2027-03-13; measured #9326 2026-11-12: m32 -Os 10 cells faster
    /// (-0.5..-10.6% clk), +0..+10 B; re-measure by 2027-01-14): at a size
    /// build with the rotation trial, a loop RS1 leaves (unfolded guard,
    /// trips not counted) is also tried rotated as the pin does, and kept
    /// where the finished code executes less for a few bytes a loop. False:
    /// RS1 alone.
    fn rotation_hot_at_size(&self) -> bool {
        false
    }

    /// DEVIATE GVN-PRE-OPTSIZE: GVN's load PRE inserts no load into a
    /// predecessor in a function marked `optsize` or `minsize` (gcc's
    /// `tree-ssa-pre.cc` inserts at -Os only on a hot edge, and none is
    /// hot). The pin's `PerformLoadPRE` has no size gate.
    fn load_pre_off_at_size(&self) -> bool {
        false
    }

    fn rotation_trial_at_size(&self) -> bool {
        false
    }

    /// DEVIATE PACK-PUSH (beyond the pin, owner x86-m16, exit 2027-03-13):
    /// at a size build a dword joined from two word
    /// registers (a `long` in `dx:ax`) is `push hi; push lo; pop r32`, 4
    /// bytes against `shl`/`shrd`'s 9, two clocks more on the 486. The pin's
    /// size-over-speed push/pop is `MOV32ImmSExti8`
    /// ([X86InstrCompiler.td:353], expanded by `ExpandMOVImmSExti8`,
    /// [X86InstrInfo.cpp:6236]): at `minsize` only, and of an immediate.
    /// False: the `shl`/`shrd` pack.
    ///
    /// [X86InstrCompiler.td:353]:
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86InstrCompiler.td#L353
    /// [X86InstrInfo.cpp:6236]:
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86InstrInfo.cpp#L6236
    fn packs_words_by_push_at_size(&self) -> bool {
        false
    }

    /// DEVIATE LICM-FRAME arm64 2027-01-14 (closes when class row LOOP lands;
    /// re-measure by 2027-01-07, owner arm64): the speculative LICM does
    /// not hoist an instruction the loop might never execute into the entry
    /// block of a function when the loop calls: the value would live across
    /// the call in a callee-saved register and the frame could no longer
    /// start after the guard (shrink wrapping). False: the pin's rule.
    fn licm_speculation_keeps_frame_late(&self) -> bool {
        false
    }

    /// DEVIATE LSPLIT (owner wasm, exit 2027-03-13; row LSPLIT in
    /// docs/working/above-main-rows.md, 2026-12-15; re-measure by
    /// 2027-01-14): `loopsplit`, GCC's `-fsplit-loops`
    /// (`tree-ssa-loop-split.cc`), a pass the pin does not have. False: the
    /// loop is left whole.
    fn loop_split(&self) -> bool {
        false
    }

    /// DEVIATE LM2 arm64 2027-01-14 (closes when nbody_fixed -O3 stays at
    /// 645,136 instrs under the pin's rule; cost +68 B O3 arm64; row LM2): LICM
    /// may hoist a load behind a loop guard when SCEV bounds the offset of
    /// its pointer inside the object it is based on (`licm::range_deref`),
    /// not only where the pin's constant-offset rule proves it
    /// dereferenceable. Not at `optsize` or `minsize`: the hoisted value
    /// costs a register for the loop's length. Recorded measure: nbody_fixed
    /// -O3 instructions and bytes; re-measure by 2027-01-07, owner arm64.
    /// False: the pin's rule.
    fn licm_range_deref(&self) -> bool {
        false
    }

    /// DEVIATE RL-EXITING-LATCH: whether `LoopRotate` also rotates a loop whose
    /// latch already exits when the copy of its header folds away in the
    /// preheader (the pin: only when a header phi dies or the latch's exit
    /// count becomes computable). gcc's header copy does it. False: the
    /// pin's.
    fn rotation_of_exiting_latch_when_guard_folds(&self) -> bool {
        false
    }

    /// `visitADD`'s or-disjoint for adds of operands that share no bits
    /// (`Tuning::add_to_or_disjoint`).
    fn add_to_or_disjoint(&self) -> bool {
        false
    }

    /// `visitSUB`'s algebraic folds (`Tuning::sub_algebra_folds`).
    fn sub_algebra_folds(&self) -> bool {
        false
    }

    /// `Tuning::vectorize_at_size`: `LoopVectorize` runs on an `optsize` loop.
    fn vectorizes_at_size(&self) -> bool {
        true
    }

    /// DEVIATE LV-SIZE arm64 2027-01-14 (as in loopvectorizeplan.rs): at
    /// `optsize` a vector loop is taken only where its body and the work
    /// outside it (the accumulators' start, the reduction's horizontal
    /// step) cost less than the scalar loop. The pin prices the loop region
    /// alone (`VPlan::cost`, VPlan.cpp L1024) and, short of `minsize`, by
    /// throughput. Recorded measure: dot Os, 140 B under the pin; re-measure by
    /// 2027-01-07, owner arm64. false: the pin.
    fn vectorizes_size_priced(&self) -> bool {
        false
    }

    fn opt_size_inline_chain_trial(&self) -> bool {
        false
    }

    /// Whether an -Os caller's SZ2 trial prices the dying callee once and
    /// refuses copies that grow the bytes where the callee's credit alone
    /// made the count accept. Only where `function_bytes` is calibrated
    /// against objects (m68k, `size_calibration.rs`); the x86 model is not, and
    /// a truthful credit refuses trials that shrink the build there.
    fn opt_size_inline_byte_gate(&self) -> bool {
        false
    }

    /// `Tuning::inline_trial_credit_gate`: at a size caller, a trial the
    /// instruction count accepts only through the dying callee's credit must
    /// leave the bytes no larger (the byte gate's rule, where the estimate is
    /// calibrated but not exact enough for the -O1 eighth).
    fn opt_size_inline_credit_gate(&self) -> bool {
        false
    }

    /// DEVIATE INLINE-SPEED-TRIAL (owner 6502, exit 2027-01-14, row
    /// 6502-INLINE-RATE): whether a copy the -O2/-O3 byte rate
    /// refused within the trial's band is built inlined as well, the driver
    /// keeping the finished code that is smaller. The rate prices the copy
    /// alone, not what it folds (a constant, a dead callee). Only with a
    /// byte rate (`speed_inline_milliclocks_per_byte`) and
    /// `opt_size_inline_trial_limits`.
    /// Renewed 2026-12-15 on row 6502-INLINE-RATE (first recorded in #10033,
    /// 2026-11-15); re- measure by 2027-01-07, owner 6502.
    fn speed_inline_finished_trial(&self) -> bool {
        false
    }

    /// Measured 2026-12-01 against the pin's value by a switch (81 programs,
    /// 6502 product link, llc bdecfe9cc0): loop_fusion -506 B and -1,548 clk at
    /// -O2/-O3, -505 B at -Os, the only program it changes. Exit: the pin's
    /// value is no larger on loop_fusion at -Os. DEVIATE WRITEONLY-LATE
    /// (beyond the pin; owner 6502, exit 2027-03-13, measured 2026-12-24 in
    /// deviation-card-6502-2026-12-24, row 6502-INLINE-RATE): whether the
    /// stores of a global no body loads any more are removed after the late
    /// unroll as well. The pin's GlobalOpt runs before it, so an array the
    /// unrolled loops fold every read of keeps its stores (loop_fusion -O2
    /// inlined and unrolled: 1,237 B against 133 B).
    fn write_only_after_late_unroll(&self) -> bool {
        false
    }

    /// Whether an -Os caller's SZ2 trial is decided by the bytes alone: the
    /// copies stay when they leave the module smaller, the dying callee
    /// counted once. Only where `function_bytes` is calibrated against objects
    /// and the unit count (instructions of the pin's x86) means nothing: an
    /// 8-bit target's instruction is one to four bytes of work.
    fn opt_size_inline_trial_by_bytes(&self) -> bool {
        false
    }

    fn opt_size_inline_guard_min_sites(&self) -> i64 {
        1
    }

    /// Whether the bound above stands down where the pin's own cost, net of
    /// the instructions it folds, is below zero: the pin counts that inline as
    /// shrinking the caller (a one-instruction wrapper, a callee whose body
    /// folds away). False: the bound holds whatever the cost.
    fn opt_size_inline_guard_yields_to_negative_cost(&self) -> bool {
        false
    }

    /// Whether the bound above stands down for a callee that is `inlinehint`
    /// at an `optsize` caller: the pin's `updateThreshold` raises the threshold
    /// to `InlineHintThreshold` (325) there, and the bound refused what that
    /// threshold passed (a QB module -Os `hot_operand` into
    /// `hot_int`: 15,344 B against the pin's 9,464 B). False: the bound holds.
    fn opt_size_inline_guard_yields_to_inlinehint(&self) -> bool {
        false
    }

    /// Whether a constant address offset may become a phi: false where the
    /// access folds it as a displacement and the target says to keep it. A
    /// boolean as the pin's `replacingOperandWithVariableIsCheap` is: a
    /// register offset costs an add and a register at m16 (6 GPRs, base+index
    /// already taken), nothing at m32.
    fn constant_offset_phi_is_cheap(&self) -> bool {
        true
    }

    /// DEVIATE LU30: whether a static alloca in an address is the frame
    /// register and a displacement, which costs no register (`[bp+si+disp]`).
    fn frame_slot_is_free_base(&self) -> bool {
        false
    }

    /// DEVIATE LU31: whether LSR's over-complex search keeps, for every
    /// address use, only the formulae of the fewest registers (the pin does
    /// it for post-indexed targets only): where registers are scarcer than
    /// the winner-register heuristic assumes (x86-m16: six).
    fn lsr_address_fewest_registers(&self) -> bool {
        false
    }

    /// Whether a constant operand of an arithmetic instruction may become a phi
    /// in `sinkLastInstruction`: false where the join then costs a `mov` and a
    /// taken jump per use (DEVIATE SINK-CONST-PHI). Never at size.
    fn constant_arith_phi_is_cheap(
        &self,
        _optsize: bool,
    ) -> bool {
        true
    }

    /// How many percent of its `CodeSize` units a call and the pushes of its
    /// arguments take in code, where they are bigger than the average
    /// instruction (X86: a far call is 5 bytes and a push 1 to 4, against 2 to
    /// 3 for an ALU instruction); 100: as counted.
    fn call_code_size_percent(&self) -> i64 {
        100
    }

    /// How many percent of its `CodeSize` units an instruction that touches a
    /// float takes in code, where the target's unit undercounts it (16-bit
    /// x87: every operand moves through the register stack, a load or store
    /// each side of an operation the unit counts once); 100: as counted.
    fn float_code_size_percent(&self) -> i64 {
        100
    }

    /// The cost of an integer-to-float cast whose operand is a load, where the
    /// target prices it apart (X86: the extension of a narrow integer to i32 is
    /// free for a load, `FILD` reads it from memory); none: as any cast (T4).
    fn cast_of_load_cost(
        &self,
        op: CastKind,
        dst: Ty,
        src: Ty,
        kind: CostKind,
    ) -> Option<Cost> {
        let _ = (op, dst, src, kind);
        None
    }

    /// The cost of a store whose address is a GEP with a non-constant index,
    /// for a target that prices it apart from other stores (X86: "a store
    /// with index and scale costs 2 uops", for every kind but throughput);
    /// none: as any store (T4).
    fn indexed_store_cost(
        &self,
        kind: CostKind,
    ) -> Option<Cost> {
        let _ = kind;
        None
    }

    /// `getSchedModel().LoopMicroOpBufferSize`: the micro-ops the target's loop
    /// buffer holds; 0 where its scheduling model has none (X86: 28 for the
    /// `SandyBridgeModel` cpus; the others' models are not known here).
    /// The program's code is (not) position independent: addressing modes
    /// differ (`isPositionIndependent`). Set once per program.
    fn set_position_independent(
        &self,
        _position_independent: bool,
    ) {
    }

    /// The object calls libgcc's `__divdi3` family for a 64-bit divide on a
    /// 32-bit target (no routine returning both). Set by the driver.
    fn set_wide_divide_libcall(
        &self,
        _libcall: bool,
    ) {
    }

    fn loop_micro_op_buffer_size(&self) -> u32 {
        0
    }

    /// `getSchedModel().IssueWidth`; 0: the model states none.
    fn issue_width(&self) -> u32 {
        0
    }

    /// `Tuning::ctpop_libcall_at_size`.
    fn ctpop_libcall_at_size(&self) -> bool {
        false
    }

    /// `Tuning::threads_by_relation`.
    fn threads_by_relation(&self) -> bool {
        false
    }

    /// `Tuning::backward_threading`.
    fn backward_threading(&self) -> bool {
        true
    }

    /// The blocks between `q` and the branch a backward-threaded path copies
    /// (GCC's `max-fsm-thread-length`), and with more than one, the ranger's
    /// entry ranges (`BackwardThreading::entered_with`). 1 is the path `q`,
    /// `p`, `bb`: x86_64 `known_loads_walks` -O2 pays +3.4% executed
    /// instructions for a longer one until it is judged there.
    fn backward_threading_chain(&self) -> usize {
        1
    }

    /// DEVIATE COMMON-INSTS-O1: the SimplifyCFG that ends the -O2 function
    /// pipeline (L832) hoists and sinks common code at -O1 too, where the
    /// pin's `default<O1>` ends with a plain one (L621). Off: the pin.
    fn common_insts_at_o1(&self) -> bool {
        false
    }

    /// `Tuning::sink_common_at_size`.
    fn sink_common_at_size(&self) -> bool {
        false
    }

    /// `Tuning::late_memcpyopt_at_size`.
    fn late_memcpyopt_at_size(&self) -> bool {
        false
    }

    /// `Tuning::sink_common_phi_cost`.
    fn sink_common_phi_cost(&self) -> usize {
        0
    }

    /// What a byte of code is worth in thousandths of a clock at speed, where
    /// the target trades bytes for clocks; 0: it does not.
    fn speed_milliclocks_per_byte(&self) -> i64 {
        0
    }

    /// Whether a full unroll is credited a `move` for each read, in the loops
    /// inside it, of a value its copies make constant: true where an immediate
    /// operand saves a register copy (two-address or stack machines). False
    /// where it saves nothing (3-address arm64: `cmp x, #n` = `cmp x, y`).
    /// Credited, a nested read counts a run of the inner loop's assumed trips
    /// (shellsort -O3 at 20 clocks a byte: 12,491 clocks "saved", 6,177 ->
    /// 7,090 instructions run, 164 -> 560 B).
    fn unroll_credits_immediate_operands(&self) -> bool {
        true
    }

    /// DEVIATE UP1: what a code byte a full unroll adds is worth in
    /// thousandths of a clock at -O2/-O3, where the unroll must save that many
    /// clocks to be made (`loopunrollprice`); 0: the pin's threshold alone.
    fn unroll_milliclocks_per_byte(&self) -> i64 {
        0
    }

    /// DEVIATE UNROLL-MUL-CALL (owner m68k, exit 2027-03-13): the clocks of an
    /// `i32` multiply by `factor` (`None`: not known) on a target that runs it
    /// as a call (the 68000 has no `muls.l`); 0 where it is an instruction or
    /// a short chain. A loop whose counter is multiplied by an invariant is
    /// rolled to an add by strength reduction; its copies keep one multiply
    /// each, so the unroll is priced on that loss, whatever the byte rate.
    /// Renewed 2026-12-15 on #10911 (a 64-trip nest: 1,672 B and 199,200 clk
    /// unrolled, 96 B and 96,556 rolled). Renewed 2026-12-17: no corpus or QB
    /// cell exercises it (0 of every cell moved with it off); it pays only
    /// on that loop (552 B against 1,272 B at -O2/-O3). Retire at the next
    /// review if still zero in the corpus. Exit 2027-03-13, owner m68k.
    fn multiply_by_constant_clocks(
        &self,
        _factor: Option<i64>,
    ) -> i64 {
        0
    }

    /// DEVIATE UNROLL-TRIAL (beyond the pin; owner 6502, exit 2027-03-13,
    /// measured 2026-12-24 in deviation-card-6502-2026-12-24): the unrolled
    /// size, in the unroll units, up to which a loop the threshold
    /// refused is unrolled on trial: the function is simplified and priced
    /// whole, and the unroll stays only if it pays. `None`: no trial.
    fn unroll_trial_threshold(&self) -> Option<u32> {
        None
    }

    /// DEVIATE OS-INLINE-TRIAL-6502: the limits of the Os inline trial, which
    /// prices a copy the byte model refuses by the finished code. `(band,
    /// instructions)`: a refusal is tried if it is within `band` percent of the
    /// caller's bytes, in a module of at most `instructions` instructions (it
    /// compiles the mid-end twice). None: no trial, as on every target but
    /// the 6502.
    fn opt_size_inline_trial_limits(&self) -> Option<(i64, usize)> {
        None
    }

    /// DEVIATE Z80-UNROLL-SPEED-TRIAL (owner z80, exit 2027-03-25): whether the
    /// driver compiles the module again under unroll variants at -O2 and
    /// -O3 (`llrm_transforms::trial::SpeedUnroll`), so the pass notes which of
    /// its decisions a variant would change.
    /// Renewed 2026-12-15 on row Z80-UNROLL-SPEED-TRIAL
    /// (docs/working/above-main-rows.md); re-measure by 2027-01-07, owner z80.
    fn unroll_speed_trial(&self) -> bool {
        false
    }

    /// Measured 2026-12-01 against the pin's value by a switch (81 programs,
    /// 6502 product link, llc bdecfe9cc0): huffman_decode -37 B at -Os, the
    /// only program it changes. Exit: the pin's value is no larger on
    /// huffman_decode at -Os. DEVIATE UNROLL-PRICED-OS (owner 6502, exit
    /// 2027-03-13): whether a full unroll that `-Os` admits by the pin's
    /// size estimate (`LoopSize + 1`, counted in IR instructions) is priced
    /// on the backend's bytes as at -O2, so one that adds a byte stays a
    /// loop. The estimate counts the loop's counter and exit test as code
    /// the copies lose; a target whose loop control is cheaper than the
    /// copies it replaces writes the unrolled code larger.
    fn unroll_priced_at_size(&self) -> bool {
        false
    }

    /// DEVIATE UNROLL-OS-TRIAL: see `Tuning::unroll_trial_at_size`.
    fn unroll_trial_at_size(&self) -> Option<u32> {
        None
    }

    /// DEVIATE UNROLL-TRIAL-NEST (owner 6502): whether, at -O2 and -O3, an
    /// innermost loop is held to the trial's threshold by `shouldFullUnroll`'s
    /// analysis (the cost once the trips' constants fold, boosted) instead of
    /// by its unrolled size alone, so that a loop the pin unrolls under its own
    /// threshold is tried where this target's units count it larger.
    fn unroll_trial_analyzed_at_speed(&self) -> bool {
        false
    }

    /// Measured 2026-12-01 against the pin's value by a switch (81 programs,
    /// 6502 product link, llc bdecfe9cc0): int64_division -3,099 B at -Os, the
    /// only program it changes. Exit: the pin's value is no larger on
    /// int64_division at -Os. DEVIATE UNROLL-TRIAL-NEST-OS (owner 6502,
    /// exit 2027-03-13, measured 2026-12-24 in deviation-card-6502-2026-12-24):
    /// the same at -Os: an innermost loop the pin refuses by `LoopSize + 1`
    /// is tried at the cost the analysis finds once the trips' constants
    /// fold, scaled by the boost the pin gives at -O2 (its -Os boost is
    /// 100), and kept only if the module is smaller (`trial_pays`). A nest
    /// the pin unrolls whole at -O2 folds to 62 B (int64_division); at -Os
    /// it stayed 3,336 B.
    fn unroll_trial_analyzed_at_size(&self) -> bool {
        false
    }

    /// DEVIATE UNROLL-OS-TRIAL-ANALYZED (owner m68k, exit 2027-03-13): whether
    /// the -Os trial measures a loop by the cost `analyzeLoopUnrollCost`
    /// finds once the trips' constants fold (a switch on the counter keeps
    /// one arm a trip), not by the copies' size. gcc's `cunroll`
    /// counts what folds away; the pin's optsize threshold is 0 and never
    /// looks.
    fn unroll_trial_by_analyzed_cost(&self) -> bool {
        false
    }

    /// `Tuning::unroll_trial_nests_only`.
    fn unroll_trial_nests_only(&self) -> bool {
        false
    }

    /// DEVIATE UNROLL-NEST-TRIAL: at -O2 and -O3 the loops with a subloop that
    /// the target's own `unroll_threshold_overrides` refused but the pin's
    /// threshold admits, and with `unroll_trial_by_analyzed_cost` the
    /// innermost ones under `unroll_trial_at_size`, are noted; the driver
    /// compiles the module again with them unrolled and keeps that where the
    /// finished code prices better. The pin never judges a loop with a subloop
    /// by its savings (`analyzeLoopUnrollCost` skips it), only by size.
    fn unroll_trial_nests_at_speed(&self) -> bool {
        false
    }

    /// DEVIATE UNROLL-NEST-O1: a trial at -O1, where clang marks each loop
    /// `unroll.disable` and the pin
    /// never unrolls it: a loop with a subloop that the pin's threshold
    /// (150) admits is noted, and the driver keeps the unrolled module where
    /// the finished code prices better. -O1 is judged by clocks, so an outer
    /// loop over a constant table that folds away is gcc's result.
    fn unroll_trial_nests_at_o1(&self) -> bool {
        false
    }

    /// `Tuning::memset_gap_merge_at_size` (MEMSET-GAP).
    fn memset_gap_merge_at_size(&self) -> bool {
        false
    }

    /// `Tuning::inline_dying_credit_at_os` (D13).
    fn inline_dying_credit_at_os(&self) -> bool {
        true
    }

    /// D13 keeps the credit at -Os for a hot call site (the pin's
    /// `HotCallSiteRelFreq`): a copy in a loop saves the call's clocks
    /// every trip, which the byte trial does not price. Off by default (x86-m16
    /// is strict bytes).
    fn inline_hot_dying_credit_at_os(&self) -> bool {
        false
    }

    /// `Tuning::unroll_never_grows_at_o1`.
    fn unroll_never_grows_at_o1(&self) -> bool {
        false
    }

    /// DEVIATE UNROLL-O1: whether at -O1 a loop with more than one exit is
    /// fully unrolled only where that does not grow it, whatever the byte
    /// price says.
    fn unroll_early_exits_never_grow_at_o1(&self) -> bool {
        false
    }

    /// Whether the -O1 unroll walk may peel a loop (the pin does, under
    /// `-funroll-loops`). A peel copies the loop body, which -O1 on a
    /// bytes-strict target cannot pay for.
    fn peels_at_o1(&self) -> bool {
        true
    }

    /// `Tuning::second_ipsccp`.
    fn second_ipsccp(&self) -> bool {
        false
    }

    /// DEVIATE WIDEN-RETURNS: a function only its own module calls, whose every
    /// caller extends its result (`zext` or `sext` to one type), returns the
    /// wider value itself, extended once where it returns rather than at each
    /// call (`widenreturns`). A target whose wide return costs the callee one
    /// extension and the callers none opts in; false: the result is returned as
    /// written.
    fn widen_private_returns(&self) -> bool {
        false
    }

    /// DEVIATE UNROLL-THROUGH-CALLS (`loopunrollpass.rs`): whether the full
    /// unroll's cost analysis goes on past a call, which it prices as one
    /// instruction the copies keep. The pin gives up at the first call, so a
    /// loop that calls is unrolled only under its size threshold; what the
    /// unrolling folds around the call (a `switch` on the counter) is not
    /// counted. gcc's `tree_estimate_loop_size` prices calls and counts what
    /// becomes constant, and unrolls such a loop completely. Off by default.
    fn unroll_prices_calls(&self) -> bool {
        false
    }

    /// DEVIATE UP1-CALL-O1 (owner m68k, exit 2027-03-13, re-measure by
    /// 2027-01-14, card docs/working/x87-expiry-card.md): the size-neutral
    /// rule above prices a call the copies keep as one instruction with its
    /// operands, where the pin's analysis gives up on a call (gcc's
    /// `estimate_num_insns` prices it). Without it a 16-trip loop around a call
    /// is unrolled 16 times at -O1 (68000: 210 B rolled, 638 B unrolled; clocks
    /// 3,968 rolled, 3,718 unrolled, 6.3% fewer; 68020: 212 B, 700 B; 1,575,
    /// 1,463 clk, 7.1% fewer): the price of the ruled "an -O1 unroll never
    /// grows" (UNROLL-O1-M68K). 2026-12-16: 0 of 280 corpus cells and 0 of 252
    /// QuickrBasic module texts differ.
    fn unroll_o1_prices_calls(&self) -> bool {
        false
    }

    /// `Tuning::pops_arguments_at_size`.
    fn pops_arguments_at_size(&self) -> bool {
        true
    }

    /// `Tuning::call_frames_in_bytes`.
    fn call_frames_in_bytes(&self) -> bool {
        false
    }

    /// `Tuning::extension_by_count`.
    fn extension_by_count(&self) -> bool {
        false
    }

    /// `Tuning::pops_arguments_cold_only_at_size`.
    fn pops_arguments_cold_only_at_size(&self) -> bool {
        false
    }

    /// `Tuning::pushes_pad_at_size`.
    fn pushes_pad_at_size(&self) -> bool {
        false
    }

    /// `Tuning::libc_memcpy`.
    fn libc_memcpy(&self) -> bool {
        false
    }

    /// `Tuning::multiply_chains_at_speed`.
    fn multiply_chains_at_speed(&self) -> bool {
        false
    }

    /// `Tuning::keeps_sahf_where_bytes_are_held`.
    fn keeps_sahf_where_bytes_are_held(&self) -> bool {
        false
    }

    /// `Tuning::narrow_divide_live_limit`.
    fn narrow_divide_live_limit(&self) -> u32 {
        0
    }

    /// `Tuning::narrow_divide_live_max_bits`.
    fn narrow_divide_live_max_bits(&self) -> u32 {
        31
    }

    /// `Tuning::narrow_divide_live_at_size`.
    fn narrow_divide_live_at_size(&self) -> bool {
        true
    }

    /// DEVIATE SWITCH-LOOKUP-TRIAL: `Tuning::switch_lookup_trial_at_size`.
    fn switch_lookup_trial_at_size(&self) -> bool {
        false
    }

    /// DEVIATE LSR-OFF-TRIAL (owner x86-m32, exit 2027-03-10):
    /// `Tuning::lsr_off_trial_at_size`.
    fn lsr_off_trial_at_size(&self) -> bool {
        false
    }

    /// DEVIATE PINLESS-INLINE-LOOPSITE: `Tuning::inline_loop_site_credit`.
    fn inline_loop_site_credit(&self) -> Option<(u32, u32, u32)> {
        None
    }

    /// DEVIATE PINLESS-INLINE-CONSTARG:
    /// `Tuning::inline_constarg_credit_percent`.
    fn inline_constarg_credit_percent(&self) -> u32 {
        0
    }

    /// DEVIATE CSR-OS-TRIAL: `Tuning::csr_trial_at_size`.
    fn csr_trial_at_size(&self) -> bool {
        false
    }

    /// DEVIATE LIR-COPY-TRIAL: `Tuning::loop_idiom_copy_trial_at_size`.
    fn loop_idiom_copy_trial_at_size(&self) -> bool {
        false
    }

    /// DEVIATE JT-LATCH-TRIAL: `Tuning::jump_threading_latch_trial_at_size`.
    fn jump_threading_latch_trial_at_size(&self) -> bool {
        false
    }

    /// DEVIATE BFS-1: `Tuning::cold_site_ignores_sinks`.
    fn cold_site_ignores_sinks(&self) -> bool {
        false
    }

    /// DEVIATE LASTCALL-COLD: `Tuning::inline_last_call_in_cold_site`.
    fn inline_last_call_in_cold_site(&self) -> bool {
        false
    }

    /// DEVIATE LASTCALL-NOGROWTH: the `LastCallToStatic` bonus also applies
    /// where the call's block ends in `unreachable` (the pin: threshold 0, no
    /// bonus). Off: the pin's.
    fn inline_last_call_when_growth_barred(&self) -> bool {
        false
    }

    /// `Tuning::inline_o1_weighs_entry`.
    fn inline_o1_weighs_entry(&self) -> bool {
        false
    }

    /// `Tuning::inline_o1_unit_bytes_milli`.
    fn inline_o1_unit_bytes_milli(&self) -> i64 {
        1000
    }

    /// DEVIATE VASTART-PROMOTE (owner x86-m32, exit 2027-03-13; measured #8029
    /// 2026-11-07: m32 -Os sum/walk/after_struct 46/22/33 -> 27/9/20 B;
    /// re-measure by 2027-01-14; users: x86-m32, m68k with `va_arg_slot` =
    /// 4): `Tuning::promote_va_list`.
    fn promote_va_list(&self) -> bool {
        false
    }

    /// DEVIATE VASTART-PROMOTE: the slot every stack argument takes where
    /// `va_arg` is left in the IR as an instruction (clang writes it for
    /// targets without a `va_arg` lowering of its own) and `va_list` is one
    /// pointer: each read loads the pointer, loads the value, steps the
    /// pointer by the type's size (alignment capped to the slot) and stores
    /// it back, so SROA can keep the pointer in a register. `None`: `va_arg`
    /// stays an instruction.
    fn va_arg_slot(&self) -> Option<u32> {
        None
    }

    /// DEVIATE SETCC-TREE-BRANCH: `Tuning::branch_compare_trees_at_size`.
    fn branch_compare_trees_at_size(&self) -> bool {
        false
    }

    /// DEVIATE SINK-EXT (owner x86-m32, exit 2027-03-13; measured #8008
    /// 2026-11-07: x_idioms -Os -61 B; other programs identical; re-measure by
    /// 2027-01-14): `Tuning::sink_spares_ranges`.
    fn sink_spares_ranges(&self) -> bool {
        false
    }

    /// `Tuning::stores_merge_in_backend`.
    fn stores_merge_in_backend(&self) -> bool {
        false
    }

    /// `Tuning::lftr_any_stride` (DEVIATE LFTR1).
    fn lftr_any_stride(&self) -> bool {
        false
    }

    /// DEVIATE LFTR-SPARE (owner 6502, exit 2027-03-13): an exit test already
    /// `==` or `!=` moves off a counter nothing else reads to another counter
    /// of the loop, and the first dies. The pin leaves such a test.
    fn lftr_spares_a_counter(
        &self,
        _for_size: bool,
    ) -> bool {
        false
    }

    /// DEVIATE LSR-COND-STEP: extra `add_rec_cost` of an addrec register rated
    /// for an address use that does not run every trip. The pin charges a
    /// register one step however often its uses run; here the step is paid
    /// each trip, and a use that runs on a few (a switch's table lookup, 28
    /// of 256 trips) saves its computation only then (switch_peeled_table:
    /// four counters stepped 256 times for a lookup run 28 times).
    fn lsr_conditional_use_step_cost(&self) -> u32 {
        0
    }

    /// DEVIATE LSR-CMP-IMM: the exit test's immediate is not rated by its bit
    /// width in `RateFormula`'s `ImmCost` (the pin counts the bits of every
    /// non-zero offset, a compare's too). A compare against a constant is one
    /// `cmp` per byte where a zero test is an `ora`: the exit test's own cost,
    /// priced by the target, not an immediate a formula adds.
    fn lsr_exit_compare_immediate_is_free(&self) -> bool {
        false
    }

    /// llvm-mos's `TargetTransformInfo::allowIllegalIntegerIV` (not in the
    /// pin): a loop counter of a width the datalayout does not hold is
    /// still a counter `IndVarSimplify` may rewrite the exit test on
    /// (`findLoopCounter`'s `isLegalInteger` check is skipped). The users of
    /// its extensions are simplified first, while the test bounds it.
    /// [llvm-mos](https://github.com/llvm-mos/llvm-mos/blob/a40207a371b6/llvm/lib/Target/MOS/MOSTargetTransformInfo.h#L47)
    fn allow_illegal_integer_iv(&self) -> bool {
        false
    }

    /// `Tuning::mul_chains_hot_at_size`.
    fn mul_chains_hot_at_size(&self) -> bool {
        false
    }

    /// `Tuning::imul_at_size`.
    fn imul_at_size(&self) -> bool {
        false
    }

    /// `Tuning::imul_over_chains`.
    fn imul_over_chains(&self) -> bool {
        false
    }

    /// `Tuning::merge_functions_at_size`.
    fn merge_functions_at_size(&self) -> bool {
        false
    }

    /// Drop the local functions that are the same code at the levels that
    /// allow no trade between bytes and clocks, and at speed
    /// (`MergeLocalFunctions`); no thunk is written.
    fn merge_local_functions_at_speed(&self) -> bool {
        false
    }

    /// `Tuning::sdiv_pow2_stays_at_size`.
    fn sdiv_pow2_stays_at_size(&self) -> bool {
        false
    }

    /// `Tuning::rep_movs_at_size`.
    fn rep_movs_at_size(&self) -> bool {
        false
    }

    /// `Tuning::rep_movs_at_size_max`.
    fn rep_movs_at_size_max(&self) -> u64 {
        128
    }

    /// `Tuning::rep_movs_at_speed_max`.
    fn rep_movs_at_speed_max(&self) -> u64 {
        0
    }

    /// The bytes a constant fill too long for stores writes at once, of memory
    /// at `alignment`.
    fn fill_cell_bytes(
        &self,
        _alignment: u64,
        _at_size: bool,
    ) -> u64 {
        1
    }

    /// `Tuning::rep_stos_at_size_max`.
    fn rep_stos_at_size_max(&self) -> u64 {
        128
    }

    /// `Tuning::trial_builds`: every one where the target states no cap.
    fn trial_builds(
        &self,
        _at_size: bool,
        _largest: usize,
        full: usize,
    ) -> usize {
        full
    }

    /// `Tuning::rep_stos_at_size`.
    fn rep_stos_at_size(&self) -> bool {
        false
    }

    /// `Tuning::rep_stos_priced_unit`.
    fn rep_stos_priced_unit(&self) -> bool {
        false
    }

    /// `Tuning::rep_stos_unit_min`.
    fn rep_stos_unit_min(&self) -> u64 {
        1
    }

    /// `Subtarget.canUseCMOV()`: false where a `select` is lowered to a branch.
    fn has_cmov(&self) -> bool {
        true
    }

    /// DEVIATE D5 (`twoentryphi.rs`): what each select costs beyond its own
    /// price when folding a two-entry phi (a select is a branch and a move
    /// where there is no conditional move). 0: as at the pin, which does not
    /// count the selects. `optsize`: the function is a size build.
    fn select_branch_extra(
        &self,
        optsize: bool,
    ) -> i64 {
        let _ = optsize;
        0
    }

    /// `Tuning::carry_slot_indexes`.
    fn carries_slot_indexes(&self) -> bool {
        true
    }

    /// `Tuning::sink_select_arms`.
    fn sinks_select_arms(&self) -> bool {
        false
    }

    /// DEVIATE CS2 (owner x86-m32, exit 2027-03-10), with `sinks_select_arms`:
    /// only an arm that reads the select's other operand is made on its own
    /// path (`c ? x - K : x`). The pin's form copies that operand and operates
    /// on the copy; sunk, the operation is in place under the branch, and the
    /// copy is all the sink saves. An arm that does not read it (`c ? m == 4 :
    /// y`, `3 * x`) saves no copy and pays a branch, a split block and a live
    /// range (m32 -O3 spill_store_order +0.2% from one such site). false: any
    /// single-use arm.
    fn sinks_select_arms_needs_other_operand(&self) -> bool {
        false
    }

    /// DEVIATE SELBR-SPEED (owner m64, exit 2027-03-13; measured 2026-12-17,
    /// m64 instructions:u: `single` -3.8%, arrays -2.4%, locelem -2.4%; none of
    /// the 14 programs worse): at speed, with a conditional move, a select
    /// whose single-use arm is one operation on its other operand (`c ? x >> 29
    /// : x`, `c ? x : -x`) is a branch around the operation, at the width of a
    /// register and even where it parts an address from its access. The pin's
    /// `X86CmovConversion` visits only innermost loops (X86CmovConversion.cpp:
    /// 246-249): a select in a loop with an inner loop stays a `cmov` after
    /// both operands. false: the pin's.
    fn sinks_select_arms_at_speed(&self) -> bool {
        false
    }

    /// Whether the target makes `x op K` of `bits` bits in one instruction
    /// that needs no copy of `x` (x86's `lea r, [x + K]`), so that as the arm
    /// of a select a branch around it saves nothing
    /// (`sinks_select_arms_at_speed` leaves such a select).
    /// `constant_operand`: the operation is `x op K` (a commutative one
    /// with K first is the same); `disjoint`: an `or` of bits that are
    /// never both set. false: no arm is one.
    fn select_arm_is_one_instruction(
        &self,
        _op: crate::opcode::BinaryOp,
        _bits: u32,
        _constant_operand: bool,
        _disjoint: bool,
    ) -> bool {
        false
    }

    /// `Tuning::select_optimize_penalty`: `SelectOptimize` runs (the pin's
    /// `llc` leaves it off) and a mispredicted branch costs this many
    /// clocks.
    fn select_optimize_penalty(&self) -> Option<u64> {
        None
    }

    /// `Tuning::branch_constant_arm_selects`.
    fn branches_constant_arm_selects(&self) -> bool {
        false
    }

    /// DEVIATE SELOPT-SIZE (owner x86-m64, exit 2027-03-31): at -Os a
    /// target with a conditional move still makes a select's single-use arm
    /// on its own path where the branch is smaller than the `cmov` and the
    /// copy it needs (`c ? x - 32 : x`: a byte `sub` under a `jcc`; gcc's
    /// `-Os` shape). The pin keeps the `cmov`.
    fn select_branch_smaller_at_size(&self) -> bool {
        false
    }

    /// Whether `sinks_select_arms` also holds in a size build: the branch form
    /// leaves out the copy of the other arm, so it is not longer.
    fn sinks_select_arms_for_size(&self) -> bool {
        false
    }

    /// `Tuning::size_copy_price`.
    fn copy_price_for_size(&self) -> Option<crate::target::CopyPrice> {
        None
    }

    /// DEVIATE LG3: the bytes of the instructions a loop's setup and exit test
    /// are made of, where the target's code size is what its cost is (wasm).
    /// LSR then breaks a tie between the end-biased solution and the pin's by
    /// bytes. None: the pin's order stands. owner: w12, exit: 2026-11-20.
    fn lsr_bytes(&self) -> Option<LsrBytes> {
        None
    }

    /// DEVIATE LG1, LG2 (owner anyisa, exit 2027-03-31):
    /// `GenerateICmpZeroScales` scales a compare against zero by a factor
    /// whose product may wrap, where it is still a zero test
    /// (`lsr_generate`). False: `getExactSDiv`'s no-overflow check alone,
    /// as the pin has it. Shared, decided by oversight: arm64, 6502, z80
    /// and the x86 family (pending w9's A/B: its override to the pin hangs
    /// on it) inherit true; wasm, m68k (odd half only) and z80 (even half
    /// only) opt out. Exit:
    /// this default flips to the pin's (false) unless an inheriting target
    /// carries its own row. Measured 2026-12-24, each half off against on
    /// (`tests/run/c` and `bench`). LG1: 6502 -Os +42 B, -O2 +38 B; arm64 +8,
    /// +4 B; x86_64 +3, -16 B; m16 clocks +0.02% (recsum C +2.4%), -51 to
    /// -197 B at -O1 to -O3. LG2: arm64 -O1 to -O3 +36 to +68 B; m68k +24 to
    /// +40 B a level; m16 clocks +0.01 to +0.03% (stft_fixed BASIC up to
    /// +3.8%); x86_32 -16 to -32 B and x86_64 -16 to +16 B, one to three
    /// objects each.
    fn lsr_scales_zero_compare_past_overflow(&self) -> bool {
        true
    }

    /// DEVIATE LG2 alone: the even-factor half of
    /// [`Tti::lsr_scales_zero_compare_past_overflow`], which a target can keep
    /// where it turns the odd half (LG1) off. Follows it by default.
    fn lsr_scales_even_zero_compare(&self) -> bool {
        self.lsr_scales_zero_compare_past_overflow()
    }

    /// `Tuning::ipsccp_widen_keeps_sign`.
    fn ipsccp_widen_keeps_sign(&self) -> bool {
        false
    }

    /// `Tuning::ipsccp_widen_keeps_sign_at_size`.
    fn ipsccp_widen_keeps_sign_at_size(&self) -> bool {
        false
    }

    /// DEVIATE U1: the bar (unrolled size) an `optsize` loop of at most this
    /// many trips is fully unrolled under, where the target says so: its
    /// body's tests fold on the trip, and few copies cost little; none: the
    /// pin's.
    fn unroll_size_few_trips(&self) -> Option<(u32, u32)> {
        None
    }

    /// The target's `DefaultThreshold` for the inliner (its tuning table);
    /// none: the pass's own.
    fn inline_threshold_override(&self) -> Option<i64> {
        None
    }

    /// The target's `DefaultThreshold` at one optimization level (1, 2 or 3:
    /// -O1, -O2, -O3), ahead of [`Tti::inline_threshold_override`]; none: that
    /// one, then the level's own.
    fn inline_threshold_at_level(
        &self,
        level: u8,
    ) -> Option<i64> {
        let _ = level;
        None
    }

    /// DEVIATE REC-1 arm64 2027-01-14 (closes when class row LOOP lands;
    /// re-measure by 2027-01-07, owner arm64): the bounds of the recursion
    /// the target takes by default when optimizing for speed: (depth of a
    /// function's copies of itself, the largest recursive body in
    /// `gcc_insns` that is copied); none: the pin's inliner, which copies
    /// no recursive callee (`-finline-recursive` asks for gcc's).
    fn recursive_inlining(&self) -> Option<(u32, i64)> {
        None
    }

    /// DEVIATE IPACP-O3: whether a function is copied for the constants its
    /// callers pass at -O2 and -O3 (gcc: -O3 only), as gcc's `-fipa-cp-clone`
    /// (on at -O3) does and the pin's pipeline does not;
    /// `-f[no-]ipa-cp-clone` decides when given.
    fn ipa_cp_clones_at_speed(&self) -> bool {
        false
    }

    /// DEVIATE IPACP-O2: whether the clones are also made at -O2, where gcc
    /// has none; default: as at -O3.
    fn ipa_cp_clones_at_o2(&self) -> bool {
        self.ipa_cp_clones_at_speed()
    }

    /// DEVIATE IPACP-DEPTH: the most clones ipa-cp makes of one function
    /// (gcc's `ipa-cp-max-recursive-depth` is 8).
    fn ipa_cp_max_clones(&self) -> usize {
        4
    }

    /// DEVIATE LSR-SPILL-PRICE: how many registers past the target's the
    /// loop's other values must need for LSR to keep the pressure in its cost
    /// (`Tuning::lsr_spill_pressure_margin`); none: the pin's.
    fn lsr_spill_pressure_margin(&self) -> Option<u32> {
        None
    }

    /// DEVIATE PL6: whether a loop's first iteration is peeled where its entry
    /// constants fold enough of it to pay the copy at the speed rate.
    fn peels_folded_entry(&self) -> bool {
        false
    }

    /// DEVIATE REC-2: gcc's growth bar of the recursive edge at (-O2, -O3),
    /// in `gcc_insns` of the callee;
    /// none: no bar.
    fn recursive_edge_growth(&self) -> Option<(i64, i64)> {
        None
    }

    /// DEVIATE REC-2: what the copies of a recursive function in itself may add
    /// at (-O2, -O3), in `gcc_insns`; none: the pass's own.
    fn recursive_inlining_growth(&self) -> Option<(i64, i64)> {
        None
    }

    /// DEVIATE REC-1 (arm64): the least share (numerator, denominator) of a
    /// recursion's body clocks that its calls to itself spend on the call,
    /// return and argument words for its copies to be made: a copy removes
    /// those and nothing else. None: no bound.
    fn recursive_inlining_call_share(&self) -> Option<(i64, i64)> {
        None
    }

    /// DEVIATE REC-7: the depth of the copies at (-O2, -O3); none: the depth
    /// of `recursive_inlining`.
    fn recursive_inlining_depth(&self) -> Option<(u32, u32)> {
        None
    }

    /// DEVIATE REC-11: what a byte of a recursion's copies is worth in
    /// thousandths of a clock. A recursion whose copies expose only the
    /// removal of its calls (`walk::exposes_only_calls`) is copied to the depth
    /// this price pays for; 0: gcc's depth is the rule.
    fn recursion_milliclocks_per_byte(&self) -> i64 {
        0
    }

    /// DEVIATE REC-1 arm64 2027-01-14 (closes when class row LOOP lands;
    /// re-measure by 2027-01-07, owner arm64): the ceilings (depth, callee
    /// size in `gcc_insns`) within which a tree-recursive function's copies
    /// of itself are chosen by price: each level of copies is made while
    /// the clocks it saves, at `speed_milliclocks_per_byte`, are worth the
    /// bytes it adds. None: the bounds of `recursive_inlining` are the
    /// rule.
    fn priced_self_inlining(&self) -> Option<(u32, i64)> {
        None
    }

    /// The target's `Threshold` and `MaxPercentThresholdBoost` for the full
    /// unroll (its tuning table); none: the pass's own.
    fn unroll_threshold_overrides(&self) -> (Option<u32>, Option<u32>) {
        (None, None)
    }

    /// The instructions the unroll cost analysis simulates before it gives up
    /// (the target's table); none: the pass's own.
    fn unroll_analysis_budget(&self) -> Option<u64> {
        None
    }

    /// `Tuning::funcspec_min_function_size_at_o3`.
    fn funcspec_min_function_size_at_o3(&self) -> Option<u32> {
        None
    }

    /// Whether the target takes gcc's path splitting at `-O3`
    /// (`Tuning::split_paths_at_o3`).
    fn split_paths_at_o3(&self) -> bool {
        false
    }

    /// The target's full-unroll `Threshold` at `-O2` and `-O3`, where bytes are
    /// free (ruling 2026-11-14); `-O1` and `-Os` do not read it. None: the
    /// target's `unroll_threshold_overrides`, else the pass's own.
    fn unroll_threshold_at_speed(&self) -> Option<u32> {
        None
    }

    /// The target's full-unroll `Threshold` at `-O3` alone; none: the pass's
    /// own (`Tuning::unroll_threshold_at_o3`).
    fn unroll_threshold_at_o3(&self) -> Option<u32> {
        None
    }

    /// How many values the x87 stack holds where this subtarget keeps floats
    /// there (no SSE2 floating point); none: floats are in registers a
    /// pressure rule need not count.
    fn x87_stack_slots(&self) -> Option<u32> {
        None
    }

    /// Whether a product by a constant and one by its negation are made once
    /// on the x87 stack (`Tuning::x87_share_negated_products`).
    fn x87_share_negated_products(&self) -> bool {
        false
    }

    /// `shouldConvertConstantLoadToIntImm`: whether an inline copy from a
    /// constant global stores the bytes it would load as an immediate of
    /// `bits` bits, `value` as an unsigned number. The pin's default: false,
    /// the copy loads from the data. A zero constant is always an immediate.
    fn converts_constant_load_to_int_imm(
        &self,
        _value: u128,
        _bits: u32,
    ) -> bool {
        false
    }

    /// DEVIATE MEMCPY-EXACT-TAIL: whether an inline copy's last piece
    /// overlaps the one before it also where the next narrower type covers
    /// the rest exactly (the pin only where it cannot), for a target whose
    /// misaligned accesses are fast: a load straddling the split of a
    /// narrower tail forwards from no single store.
    fn overlapping_copy_tail(&self) -> bool {
        false
    }

    /// Whether a zero fill is stored as zero doubles through the FPU at `-Os`
    /// (`Tuning::x87_zero_fill_at_size`).
    fn x87_zero_fill_at_size(&self) -> bool {
        false
    }

    /// DEVIATE FPTOINT-CHECKED: the width of the integer a float is converted
    /// into in one instruction (the x87's `fistp` stores a dword or a qword,
    /// and NaN and overflow come out as its most negative value) when the
    /// result is `bits` wide; none: the range of the integer is checked on the
    /// float.
    fn wide_float_to_int(
        &self,
        bits: u32,
    ) -> Option<u32> {
        let _ = bits;
        None
    }

    /// `Tuning::size_fill`: the encoded bytes of a constant fill at size.
    fn size_fill(&self) -> Option<crate::target::SizeFill> {
        None
    }

    /// The target's `PartialThreshold` (its tuning table); none: the pass's
    /// own.
    fn unroll_partial_threshold_override(&self) -> Option<u32> {
        None
    }

    /// The `PartialThreshold` of the unroll-and-jam's outer loop (its tuning
    /// table); none: `unroll_partial_threshold_override`'s.
    fn unroll_jam_partial_threshold_override(&self) -> Option<u32> {
        None
    }

    /// Tuning `constant_hoisting`.
    fn constant_hoisting(&self) -> bool {
        false
    }

    /// `Tuning::min_jump_table_density`.
    fn min_jump_table_density(&self) -> Option<u64> {
        None
    }

    /// `Tuning::jump_table_by_bytes`.
    fn jump_table_by_bytes(&self) -> bool {
        false
    }

    /// The target's `-unswitch-threshold` (its tuning table); none: the pin's
    /// 50.
    fn unswitch_threshold_override(&self) -> Option<i64> {
        None
    }

    /// `Tuning::phiopt_one_feeding_statement`: gcc's phiopt arm rule in
    /// `foldTwoEntryPHINode`; off: the pin's cost bar alone.
    fn phiopt_one_feeding_statement(&self) -> bool {
        false
    }

    /// `isHardwareLoopProfitable`: whether the target counts loops in hardware
    /// (`djnz`, `dbra`, `loop`), and how, in `info`. The hook sees no loop
    /// yet: no target reads one (DEVIATE 3 of `hardwareloops`). Off by
    /// default; the pass does not run for a target that says no.
    fn is_hardware_loop_profitable(
        &self,
        _info: &mut HardwareLoopTarget,
    ) -> bool {
        false
    }

    /// `getUnrollingPreferences` given the loop's shape, which targets read
    /// (nesting depth, exits); by default the loop-blind
    /// `get_unrolling_preferences`.
    fn get_unrolling_preferences_for(
        &self,
        shape: &LoopShape,
        up: &mut UnrollingPreferences,
    ) {
        self.get_unrolling_preferences(shape.has_calls, up)
    }

    /// `BasicTTIImplBase::getUnrollingPreferences`: partial and runtime
    /// unrolling up to the loop buffer's size, unless the loop calls something
    /// that is lowered to a call (`has_calls`).
    fn get_unrolling_preferences(
        &self,
        has_calls: bool,
        up: &mut UnrollingPreferences,
    ) {
        let max_ops = self.loop_micro_op_buffer_size();
        if max_ops == 0 || has_calls {
            return;
        }
        // Enable runtime and partial unrolling up to the specified size, and
        // the trip count upper bound.
        up.partial = true;
        up.runtime = true;
        up.upper_bound = true;
        up.partial_threshold = max_ops;
        // Avoid unrolling when optimizing for size.
        up.opt_size_threshold = 0;
        up.partial_opt_size_threshold = 0;
        // Instructions optimized when the back edge becomes a fall through.
        up.be_insns = 2;
    }

    /// `getCmpSelInstrCost`.
    fn cmp_sel_cost(
        &self,
        op: CmpSel,
        ty: Ty,
        kind: CostKind,
    ) -> Cost;

    /// `getIntrinsicInstrCost` of `smax(x, 0)` or `smin(x, 0)`, which
    /// `SCEVExpander` prices as the compare and the select of any minimum
    /// or maximum. A target with an instruction for it says so.
    fn zero_clamp_cost(
        &self,
        ty: Ty,
        kind: CostKind,
    ) -> Cost {
        Cost::of(self.cmp_sel_cost(CmpSel::ICmp, ty, kind).value + self.cmp_sel_cost(CmpSel::Select, ty, kind).value)
    }

    /// `getCmpSelInstrCost` with the comparison's predicate, which some targets
    /// price by (AArch64: an `fcmp one` or `ueq` takes two conditions). Callers
    /// that know the predicate ask this; by default it is `cmp_sel_cost`.
    fn cmp_sel_cost_for(
        &self,
        op: CmpSel,
        ty: Ty,
        kind: CostKind,
        predicate: Option<Predicate>,
    ) -> Cost {
        let _ = predicate;
        self.cmp_sel_cost(op, ty, kind)
    }

    /// `getMemoryOpCost`; `stored_constant`: the stored value is a constant.
    fn memory_op_cost(
        &self,
        op: MemoryOp,
        ty: Ty,
        kind: CostKind,
        stored_constant: bool,
    ) -> Cost;

    /// `getCFInstrCost` of a `phi` or a branch.
    fn cf_instr_cost(
        &self,
        phi: bool,
        kind: CostKind,
    ) -> Cost;

    /// `getIntImmCost`: materializing an integer constant.
    fn int_imm_cost(
        &self,
        imm: i128,
        bits: u32,
    ) -> Cost;

    /// `getIntImmCostInst`: the constant at operand `index` of an instruction.
    fn int_imm_cost_inst(
        &self,
        op: ImmUser,
        index: u32,
        imm: i128,
        bits: u32,
    ) -> Cost;

    /// `int_imm_cost_inst` for a pass that also knows whether the function is
    /// built for size (`ConstantHoisting`'s `OptForSize`). The pin's cost
    /// does not depend on it; a target's DEVIATE may (x86 ZIMM).
    fn int_imm_cost_inst_for_size(
        &self,
        op: ImmUser,
        index: u32,
        imm: i128,
        bits: u32,
        _for_size: bool,
    ) -> Cost {
        self.int_imm_cost_inst(op, index, imm, bits)
    }

    /// `int_imm_cost_inst` as the pin prices it, before any DEVIATE of the
    /// target's own (x86 ZIMM): what `ConstantHoisting` asks to keep a
    /// constant a candidate.
    fn int_imm_cost_inst_pin(
        &self,
        op: ImmUser,
        index: u32,
        imm: i128,
        bits: u32,
    ) -> Cost {
        self.int_imm_cost_inst(op, index, imm, bits)
    }

    /// `isTruncateFree`.
    fn is_truncate_free(
        &self,
        from: Ty,
        to: Ty,
    ) -> bool;

    /// `isZExtFree`: whether widening `from` to `to` by zeros costs no
    /// instruction. Beyond the pin's loop strength reduction (llvm-mos's
    /// `GenerateZExts` reads it): a register of an illegal width whose range
    /// fits a narrower legal integer is kept narrow and extended at its use.
    /// False: no formula is narrowed.
    fn is_zext_free(
        &self,
        _from: Ty,
        _to: Ty,
    ) -> bool {
        false
    }

    /// `hasDivRemOp(iN, IsSigned)`: whether the target has one divide that
    /// makes the quotient and the remainder. The base class has none.
    fn has_div_rem_op(
        &self,
        bits: u32,
        signed: bool,
    ) -> bool {
        let _ = (bits, signed);
        false
    }

    /// `enableMemCmpExpansion(OptSize, IsZeroCmp)`: how a `memcmp` may be
    /// expanded to loads and compares; none (the base class) leaves the call.
    fn enable_mem_cmp_expansion(
        &self,
        opt_size: bool,
        is_zero_cmp: bool,
    ) -> Option<MemCmpExpansionOptions> {
        let _ = (opt_size, is_zero_cmp);
        None
    }

    /// `allowsMisalignedMemoryAccesses` of an `bits`-wide integer access in
    /// `address_space` at `align` bytes. The base class has none.
    fn allows_misaligned_memory_accesses(
        &self,
        bits: u32,
        address_space: u32,
        align: u64,
    ) -> bool {
        let _ = (bits, address_space, align);
        false
    }

    /// `isLegalAddressingMode`: `base_gv + base_offset + base_reg + scale *
    /// index`.
    fn is_legal_addressing_mode(
        &self,
        base_gv: bool,
        base_offset: i64,
        has_base_reg: bool,
        scale: i64,
    ) -> bool;

    /// `isLegalAddressingMode` in address space `addr_space` (LLVM's `AS`): a
    /// space can have fewer forms than the machine's, as a huge pointer's
    /// offset carries into its selector and takes no index. By default every
    /// space has the target's forms.
    fn is_legal_addressing_mode_in(
        &self,
        addr_space: u32,
        base_gv: bool,
        base_offset: i64,
        has_base_reg: bool,
        scale: i64,
    ) -> bool {
        let _ = addr_space;
        self.is_legal_addressing_mode(base_gv, base_offset, has_base_reg, scale)
    }

    /// `isLegalAddressingMode` in `addr_space` for an access of `access_bytes`
    /// (0: unknown): the two together, as LSR asks it of a use.
    fn is_legal_addressing_mode_at(
        &self,
        addr_space: u32,
        access_bytes: u64,
        base_gv: bool,
        base_offset: i64,
        has_base_reg: bool,
        scale: i64,
    ) -> bool {
        let _ = access_bytes;
        self.is_legal_addressing_mode_in(addr_space, base_gv, base_offset, has_base_reg, scale)
    }

    /// [`Self::is_legal_addressing_mode_at`] where the widths of the base and
    /// scaled registers are known (llvm-mos's `AddrMode::BaseType` and
    /// `ScaleType`, which the pin's `AddrMode` lacks): 0 for an absent, pointer
    /// or unknown register. By default the widths are not asked.
    fn is_legal_addressing_mode_typed(
        &self,
        addr_space: u32,
        access_bytes: u64,
        base_gv: bool,
        base_offset: i64,
        has_base_reg: bool,
        scale: i64,
        base_bits: u32,
        scale_bits: u32,
    ) -> bool {
        let _ = (base_bits, scale_bits);
        self.is_legal_addressing_mode_at(addr_space, access_bytes, base_gv, base_offset, has_base_reg, scale)
    }

    /// `isLegalAddressingMode` for an access of `access_bytes` (LLVM's
    /// `AccessTy`): an immediate offset's legality depends on the access
    /// size on AArch64 (`ldr x` takes an offset `ldr w` does not). By
    /// default the size is not asked: `is_legal_addressing_mode`.
    fn is_legal_addressing_mode_for(
        &self,
        access_bytes: u64,
        base_gv: bool,
        base_offset: i64,
        has_base_reg: bool,
        scale: i64,
    ) -> bool {
        let _ = access_bytes;
        self.is_legal_addressing_mode(base_gv, base_offset, has_base_reg, scale)
    }

    /// `getScalingFactorCost` for an access of `access_bytes` (0: unknown), as
    /// LSR asks it of a use; by default the size is not asked.
    fn scaling_factor_cost_at(
        &self,
        access_bytes: u64,
        base_gv: bool,
        base_offset: i64,
        has_base_reg: bool,
        scale: i64,
    ) -> Cost {
        let _ = access_bytes;
        self.scaling_factor_cost(base_gv, base_offset, has_base_reg, scale)
    }

    /// `getScalingFactorCost` for an access of `access_bytes`.
    fn scaling_factor_cost_for(
        &self,
        access_bytes: u64,
        base_gv: bool,
        base_offset: i64,
        has_base_reg: bool,
        scale: i64,
    ) -> Cost {
        if self.is_legal_addressing_mode_for(access_bytes, base_gv, base_offset, has_base_reg, scale) {
            Cost::FREE
        } else {
            Cost::INVALID
        }
    }

    /// `getIntImmCodeSizeCost`: the code size of the constant at operand
    /// `index` of an `op`; the base class has none.
    fn int_imm_code_size_cost(
        &self,
        op: ImmUser,
        index: u32,
        imm: i128,
        bits: u32,
    ) -> Cost {
        let _ = (op, index, imm, bits);
        Cost::FREE
    }

    /// `getIntImmCostIntrin`: the constant at operand `index` of a call to the
    /// intrinsic `name`; the base class makes it free.
    fn int_imm_cost_intrin(
        &self,
        name: &str,
        index: u32,
        imm: i128,
        bits: u32,
    ) -> Cost {
        let _ = (name, index, imm, bits);
        Cost::FREE
    }

    /// `preferToKeepConstantsAttached` (`BasicTTIImpl`): a divide or remainder
    /// by a constant keeps it unless `isIntDivCheap`, which the base class
    /// says it is not. `min_size`: the function is `minsize`.
    fn prefer_to_keep_constants_attached(
        &self,
        div_rem_by_constant: bool,
        min_size: bool,
    ) -> bool {
        let _ = min_size;
        div_rem_by_constant
    }

    /// Part of ZIMM-M64: a zero-extended 32-bit constant that is
    /// one arm of a `select` beside zero. The target turns it into a mask
    /// `and` with the constant as an immediate, so hoisting it only holds a
    /// register. The pin's `preferToKeepConstantsAttached` has no such case.
    fn keeps_select_mask_attached(
        &self,
        bits: u128,
        width: u32,
    ) -> bool {
        let _ = (bits, width);
        false
    }

    /// `TargetLowering::shouldConsiderGEPOffsetSplit`: whether
    /// `splitLargeGEPOffsets` runs. Default no.
    fn should_consider_gep_offset_split(&self) -> bool {
        false
    }

    /// `TargetLowering::getPreferredLargeGEPBaseOffset`: the base the `gep`s
    /// at offsets `min..=max` of one object share, or 0 for the smallest
    /// offset.
    fn preferred_large_gep_base_offset(
        &self,
        min: i64,
        max: i64,
    ) -> i64 {
        let _ = (min, max);
        0
    }

    /// `TargetTransformInfoImplBase::isLegalAddImmediate`: none.
    fn is_legal_add_immediate(
        &self,
        imm: i64,
    ) -> bool {
        let _ = imm;
        false
    }

    /// `TargetTransformInfoImplBase::isLegalICmpImmediate`: none.
    fn is_legal_icmp_immediate(
        &self,
        imm: i64,
    ) -> bool {
        let _ = imm;
        false
    }

    /// `getScalingFactorCost`: every legal addressing mode is free, the rest
    /// invalid (`TargetTransformInfoImplBase`'s guess).
    fn scaling_factor_cost(
        &self,
        base_gv: bool,
        base_offset: i64,
        has_base_reg: bool,
        scale: i64,
    ) -> Cost {
        if self.is_legal_addressing_mode(base_gv, base_offset, has_base_reg, scale) {
            Cost::FREE
        } else {
            Cost::INVALID
        }
    }

    /// DEVIATE LSR-PREFIX (owner anyisa, exit 2027-03-13): measured -2.16%
    /// modelled clocks, row LSR-PREFIX in docs/working/above-main-rows.md
    /// (#10785, 2026-11-24); re-measure by 2027-01-14. What stepping a
    /// recurrence of type `ty` costs beyond one add. Real mode steps a 32-bit
    /// value with an operand-size prefix, a clock the pin's `LSRCost` does not
    /// see: a 16-bit counter built as a truncation of a wider recurrence
    /// (grep~bounds -O2, 1049600 clocks, the same instructions) is no longer
    /// free.
    fn lsr_wide_step_cost(
        &self,
        _ty: Ty,
    ) -> u32 {
        0
    }

    /// `isLSRCostLess`: registers first, then the add-recurrence cost, the IV
    /// multiplies, the base adds, the scale, the immediates and the setup.
    fn is_lsr_cost_less(
        &self,
        a: &LsrCost,
        b: &LsrCost,
    ) -> bool {
        let key = |c: &LsrCost| {
            (c.num_regs, c.add_rec_cost, c.num_iv_muls, c.num_base_adds, c.scale_cost, c.imm_cost, c.setup_cost)
        };
        key(a) < key(b)
    }

    /// DEVIATE LG4 (owner m68k, exit 2026-12-31): where post-indexed addressing
    /// is favored, a pointer walk the end-biased formula would replace
    /// stays unless that formula saves a recurrence or a register
    /// (m68k `(An)+`). `false`: the end-biased formula wins on its saved
    /// compare.
    fn lsr_free_walk_beats_end_biased(&self) -> bool {
        false
    }

    /// DEVIATE LSR-TIE: a loop with an address that LSR rates no better than
    /// the loop as written is left as written where a recurrence steps by a
    /// register and the loop's values number more than this (the pin
    /// rewrites on a tie). None: the pin's.
    fn lsr_register_step_loses_a_tie_above(&self) -> Option<u32> {
        None
    }

    /// Deviations LSR-SIZE-M32 and LSR-SIZE-M16: LSR ranks formulae by
    /// the bytes of this table first when the function is built for size;
    /// none is the pin's order at every level.
    fn lsr_size_model(&self) -> Option<LsrSizeModel> {
        None
    }

    /// DEVIATE CIV1 (owner x86, exit 2027-03-31): `replaceCongruentIVs`
    /// maps each wide counter's truncation to the type of the header's last
    /// phi (`Phis.back()`, ScalarEvolutionExpander.cpp#L1965), which is a
    /// pointer phi when the loop has one (pointers sort to the back), and
    /// `isTruncateFree` to a pointer is false: a loop that steps a pointer
    /// keeps a narrow counter beside the wide one it truncates to. True
    /// takes the narrowest integer phi. The divergence is our real-mode
    /// `huge_space` addressing mode (a bare base register only), which the
    /// pin has no counterpart for: under the pin's ordinary p3 modes LSR
    /// shares the wide counter (GenerateTruncates) and `llc
    /// -print-after=loop-reduce` leaves no duplicate i16 phi. m16 huge bq16
    /// -O1: 357 -> 339 B.
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Utils/ScalarEvolutionExpander.cpp#L1965
    fn congruent_ivs_truncate_to_narrowest_integer(&self) -> bool {
        false
    }

    /// DEVIATE LU13 (owner z80, exit 2027-01-14: a per-class register model in
    /// the LSR cost): a call clobbers every register, so each register the
    /// loop keeps across one is a frame slot, reloaded each trip and, for a
    /// recurrence, stored each trip. The pin has no call term in
    /// `LoopStrengthReduce.cpp` (it reads `getNumberOfRegisters` at L1613,
    /// `isLSRCostLess` at L1663 and `isNumRegsMajorCostOfLSR` at L6385 only).
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/LoopStrengthReduce.cpp#L1613
    fn lsr_call_clobbers_registers(&self) -> bool {
        false
    }

    /// DEVIATE LSR-KEY-TRIAL (owner z80, exit 2027-01-14): the target rates
    /// solutions by a second order (`is_lsr_cost_less` under
    /// `trial::lsr_alternate_order`) and its driver keeps the module that
    /// comes out cheaper where the two orders choose differently.
    /// Renewed 2026-12-15 on row LSR-KEY-TRIAL
    /// (docs/working/z80-deviation-rows.md); re-measure by 2027-01-07, owner
    /// z80.
    fn lsr_alternate_order(&self) -> bool {
        false
    }

    /// Whether a global's address as the base of an address is an immediate
    /// loaded at the access, so it costs no register of its own (DEVIATE
    /// LU33). Off: it is a base register, as in the pin.
    fn lsr_global_address_is_free(&self) -> bool {
        false
    }

    /// DEVIATE LSR-CALL-SCALE (owner z80, exit 2027-01-14; no pin pass: GCC's
    /// ivopts expresses a use as `candidate * ratio`,
    /// `get_computation_cost`): in a loop with a call and
    /// `lsr_call_clobbers_registers`, the largest shift of an induction
    /// variable a basic use may take instead of an induction variable of its
    /// own, which the call would leave in the frame (the pin's `isLegalUse`
    /// takes no scale for a basic use). 0: none.
    /// Renewed 2026-12-15 on row LSR-CALL-SCALE
    /// (docs/working/z80-deviation-rows.md); re-measure by 2027-01-07, owner
    /// z80.
    fn lsr_basic_use_scale_shifts(&self) -> u32 {
        0
    }

    /// `getPreferredAddressingMode`: which indexed addressing LSR favors.
    fn preferred_addressing_mode(&self) -> AddressingMode {
        AddressingMode::None
    }

    /// DEVIATE LSR-POSTINC-TRIPS arm64 2027-01-14 (closes when LSR-POSTINC's 13
    /// O1 cells hold without it; gcc's ivopts divides what an invariant
    /// costs by the loop's average trip count, no pin pass): a loop that
    /// makes few trips keeps no post-indexed preference, since each of its
    /// pointers is started again on every entry to it (a copy and an add)
    /// and the walk saves one add a trip; a size build keeps none, as ARM's
    /// `getPreferredAddressingMode` (the walk's setup is code). Recorded
    /// measure: LSR-POSTINC's 13 O1 cells; re-measure by 2027-01-07, owner
    /// arm64. `false`: the preference holds in every loop, as the pin's.
    fn lsr_post_indexed_amortized(&self) -> bool {
        false
    }

    /// DEVIATE LSR-POSTINC-WALKS (owner m68k, exit 2027-01-14; gcc's ivopts
    /// counts registers against the loop's pointers): a loop that indexes more
    /// objects than this keeps no post-indexed preference, since each walk
    /// holds an address register and the ones past the class are spilled
    /// and reloaded every trip (early_exit_widths `reset`: eight walks, six
    /// address registers). None: the preference holds at any count, as the
    /// pin's. Measure: #10375 (early_exit_widths `reset`). Renewed
    /// 2026-12-15; re-measure by 2027-01-07, owner m68k.
    fn lsr_post_indexed_walk_limit(&self) -> Option<u32> {
        None
    }

    /// DEVIATE LSR-POSTINC-PAIR arm64 2027-01-14 (closes when the pin's
    /// per-access imm_cost ties on the 37 cells it changes; row
    /// LSR-POSTINC-PAIR): the pair form of a load or store (`ldp`/`stp`)
    /// folds a pointer's bump only into its first access, so a post-indexed
    /// walk rates the lower access of an adjacent pair before the pointer
    /// (a negative offset) as costlier. The pin's two's complement
    /// `ImmCost` rates `-4` below `4` and starts the walk at the second
    /// access (gcc's ivopts starts it at the first). Recorded measure: the
    /// 37 cells' instructions; re-measure by 2027-01-07, owner arm64. `false`:
    /// the pin's rating.
    fn lsr_pair_first_walk(&self) -> bool {
        false
    }

    /// `isIndexedLoadLegal(MIM_PostInc, ty)`: a load that steps its pointer by
    /// the access size after it (`(An)+`).
    fn is_post_inc_load_legal(
        &self,
        _ty: Ty,
    ) -> bool {
        false
    }

    /// `isIndexedStoreLegal(MIM_PostInc, ty)`.
    fn is_post_inc_store_legal(
        &self,
        _ty: Ty,
    ) -> bool {
        false
    }

    /// Beyond the pin (AArch64 and ARM step by any small immediate): whether a
    /// post-increment access of `access_bytes` may step its pointer by `step`
    /// bytes. m68k's `(An)+` steps by the access size and no other amount.
    fn is_post_inc_step_legal(
        &self,
        _access_bytes: i64,
        _step: i64,
    ) -> bool {
        true
    }

    /// Beyond the pin: whether a size build keeps a loop whose closed form
    /// (`rewriteLoopExitValues`) costs more code than the loop, as the 16-bit
    /// targets do. m68k's wide multiplies are library calls.
    fn sizes_exit_values(&self) -> bool {
        false
    }

    /// Beyond the pin: whether `LoopIdiomRecognize` turns a shift loop into a
    /// `ctlz`/`cttz` count (`recognizeAndInsertFFS`, `recognizeShiftUntil*`).
    /// The pin does on every target; one that expands `ctlz` to a long
    /// sequence, or weighs bytes against the loop, keeps the loop and says
    /// false until its `Tti` prices the intrinsics.
    fn shift_loop_counts(&self) -> bool {
        false
    }

    // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/Analysis/TargetTransformInfoImpl.h#L569
    /// `getPopcntSupport(bits) == PSK_FastHardware`: whether `ctpop` of an
    /// integer of `bits` is one fast instruction. The base class says
    /// software; `LoopIdiomRecognize` forms `ctpop` only where it is fast.
    fn popcnt_support_fast(
        &self,
        _bits: u32,
    ) -> bool {
        false
    }

    /// Beyond the pin: whether a function built for size turns a store or
    /// copy loop into a `memset` or `memcpy` call (`LoopIdiomRecognize`),
    /// by whether its length is a compile-time constant. The pin does either
    /// way; a target may keep the loop whose call is more bytes than it is.
    fn memory_idioms_at_optsize(
        &self,
        _constant_length: bool,
    ) -> bool {
        true
    }

    /// Beyond the pin: how many values a function built for size keeps across a
    /// `strlen` that replaces a loop, where no other call has them saved
    /// already (`LoopIdiomRecognize`). Each is a register saved and restored;
    /// the loop keeps it where it is. The pin forms the call for any number.
    fn strlen_idiom_saves_at_optsize(&self) -> usize {
        1
    }

    /// `Tuning::fills_pattern_at_speed`: isel fills a word or dword pattern
    /// itself (`rep stosw`/`rep stosd`), so the pass forms it and no pre-ISel
    /// store loop is made.
    fn fills_pattern_at_speed(&self) -> bool {
        false
    }

    /// Beyond the pin: whether a shift by a variable amount needs the count
    /// in one fixed register (x86's `cl`), which costs a move and holds the
    /// register. A size build then keeps `mul X, select(c, 8, 2)` rather than
    /// the pin's `shl X, select(c, 3, 1)` (`visitMul`'s `tryGetLog2`).
    fn variable_shift_count_in_fixed_register(&self) -> bool {
        false
    }

    /// DEVIATE WIDEN-COLD-CHREC (`widen.rs`): whether `WidenIV` leaves a
    /// counter narrow when its wide start is a chained recurrence
    /// (`{a,+,b,+,c}`, a square) of an enclosing loop that no phi carries
    /// and the counter's loop is entered on only some trips of it.
    /// `SCEVExpander` then adds one phi a level to every trip of the outer
    /// loop for a start the written code computes where the loop is entered
    /// (sieve: `i * i` feeding the marking loop of a prime, 11 entries in
    /// 1022 trips); the pin widens regardless. gcc's ivopts weighs a use's
    /// cost by the frequency of its block. Off by default.
    fn avoids_cold_outer_addrec_expansion(&self) -> bool {
        false
    }

    /// Beyond the pin: whether a strict exit compare of a unit-stride counter
    /// that never passes its bound should become `!=` (`exitne`). Counting to
    /// zero and testing `!=` is cheap where a decrement sets the flags and one
    /// branch follows (m68k `subq; bne`, `dbra`), not where the compare is
    /// free anyway (x86: the rewrite moved `bq32` rows the wrong way). Off by
    /// default; a target opts in where it measured a win.
    fn prefers_exit_ne(&self) -> bool {
        false
    }

    /// Beyond the pin: whether a counter of an integer width the target does
    /// not hold natively (`DataLayout::legal_integer`) whose range provably
    /// fits a native width becomes a counter of that width (`narrowiv`). LLVM
    /// only widens counters; `for (long i = 0; i < 12; ++i)` keeps four bytes a
    /// compare on an 8-bit target. Off by default; a target opts in where it
    /// measured a win (IV-NARROW, `llrm_transforms::narrowiv`).
    fn narrows_counters(&self) -> bool {
        false
    }

    /// Beyond the pin: whether [`Tti::narrows_counters`] also applies when the
    /// function is not sized for bytes. A narrower counter is fewer bytes of
    /// code but can cost clocks (a scaled byte index is a shift chain the
    /// pointer recurrence did not need); a target that has not priced that
    /// says no and narrows at `-Os` only.
    fn narrows_counters_at_speed(&self) -> bool {
        true
    }

    /// `MOSIndexIV` and the late `IndVarSimplify` that follows it (llvm-mos's
    /// late loop optimizations): a pointer recurrence whose step and offset
    /// fit this many bits becomes a base plus a counter of that width, so the
    /// backend reads the high byte of the index as zero. None (the default)
    /// runs neither.
    fn index_iv_width(&self) -> Option<u32> {
        None
    }

    /// Beyond the pin: whether a cycle through a phi whose values only matter
    /// at a narrower native width (read through `and` masks, `trunc`s and
    /// values known zero above it) is carried at that width (`narrowcycle`),
    /// when [`Tti::narrowing_gain`] prices every operation of it no dearer, the
    /// whole cheaper and no axis dearer, the extensions at its uses counted.
    /// `TruncInstCombine` starts from a `trunc` and wants every value of its
    /// graph unused outside it; a phi cycle read by a mask and a compare of
    /// masked bits has neither. Off by default.
    /// DEVIATE NARROW-CYCLE (owner m68k, exit 2026-12-31).
    fn narrows_demanded_cycles(&self) -> bool {
        false
    }

    /// What `op` at `narrow_bits` saves against `wide_bits` (negative: dearer);
    /// `constant` is its constant operand, `source_dies` whether the other
    /// operand has no use after it (a two-address target copies it
    /// otherwise); `narrow_bits` 0 is the operation gone. Zero where the
    /// target does not price it apart.
    fn narrowing_gain(
        &self,
        _op: crate::opcode::BinaryOp,
        _wide_bits: u32,
        _narrow_bits: u32,
        _constant: Option<u64>,
        _source_dies: bool,
    ) -> Saving {
        Saving::default()
    }

    /// What a cycle at `narrow_bits` saves per iteration when it doubles a
    /// value (`shl x, 1`) and tests that value's top bit (`and x, 1 <<
    /// (narrow_bits - 1)`): the shift leaves the bit in the carry at that
    /// width only, so the target reads it there and drops the copy and the
    /// test (m68k `cmpcarry`). Zero where the target has no such flag.
    /// DEVIATE NARROW-CYCLE (owner m68k, exit 2026-12-31).
    fn shift_out_test_gain(
        &self,
        _narrow_bits: u32,
    ) -> Saving {
        Saving::default()
    }

    /// What reading a value of `narrow_bits` where `wide_bits` is wanted costs
    /// (the zero extension), as a positive saving lost.
    fn extension_cost(
        &self,
        _narrow_bits: u32,
        _wide_bits: u32,
    ) -> Saving {
        Saving::default()
    }

    /// How `IndVarSimplify` runs `sinkUnusedInvariants`. The pin runs it
    /// whole on every target and for either goal; z80 opts out (DEVIATE
    /// SINKINV-Z80), x86-m16 guards it where bytes rank first (DEVIATE
    /// SINKINV-M16), and the 6502 too (DEVIATE SINKINV-6502).
    /// [pin](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/Transforms/Scalar/IndVarSimplify.cpp)
    fn invariant_sink(
        &self,
        _for_size: bool,
    ) -> InvariantSink {
        InvariantSink::Always
    }

    /// `TargetLowering::preferSelectsOverBooleanArithmetic` of a scalar: the
    /// price of `scmp`/`ucmp` is two selects, not two extensions and a `sub`.
    fn prefers_selects_over_boolean_arithmetic(&self) -> bool {
        false
    }

    /// Whether InstCombine makes `scmp`/`ucmp` of a select chain
    /// (`foldSelectToCmp`). The pin does so on every target.
    /// DEVIATE (2026-11-07, owner wasm, exit 2026-11-21): off by default; on,
    /// x86-16 grew 12,159 B in 9 soft-float programs outside the pin's reach
    /// (the others: arm64 +184 B, x86-32 +10 B, m68k -80 B, x86-64 -96 B).
    /// Flip the default when the soft-float path is traced and fixed.
    /// [pin](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/Transforms/InstCombine/InstCombineSelect.cpp#L4172)
    fn folds_select_to_cmp(&self) -> bool {
        false
    }

    /// Whether InstCombine folds `icmp (phi C1, C2), C` into a phi of the
    /// folded compares (`foldICmpWithConstant`). The pin does so on every
    /// target. DEVIATE ICMPPHI-1 (2026-11-12, owner wasm, exit 2027-03-31):
    /// on for wasm only. Elsewhere the exit test of a counted loop becomes
    /// a live i1 value the lowering handles badly. Measured 2026-12-24
    /// (`tests/run/c` and `bench`, the pin's form against this): -Os +48 B z80,
    /// +45 6502, +32 x86_16, +28 arm64, +16 x86_32, +14 m68k-68000, +18
    /// m68k-68020, +9 x86_64; -O2 +22 z80, +14 6502, 0 elsewhere. Larger on all
    /// of them: `long_shift_by_a_call_result`. Exit: re-measure at every pin
    /// move; the flag is true everywhere when no target's -Os net is above
    /// 0.
    ///    [pin](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/Transforms/InstCombine/InstCombineCompares.cpp#L1369)
    fn folds_icmp_of_constant_phi(&self) -> bool {
        false
    }

    /// Whether InstCombine leaves `icmp (udiv X, C), K` alone while the
    /// quotient has another use. The pin folds it into a range test of `X`
    /// on every target (`foldICmpDivConstant`). DEVIATE ICMPDIV-1 (owner 6502,
    /// exit 2027-03-13, measured 2026-12-24 in deviation-card-6502-2026-12-24):
    /// where a divide is a library call, the fold keeps the dividend live
    /// across it beside the quotient the loop carries. Measured 2026-12-26
    /// against the pin's value, 6502, 169 programs and 81 kernels: k_itoa is
    /// 13 to 17 B larger with the pin's, idioms 4 to 7 B smaller, no other
    /// changes. Exit: the pin's value no larger on k_itoa.
    /// [pin](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/Transforms/InstCombine/InstCombineCompares.cpp#L2857)
    fn keeps_icmp_of_shared_division(&self) -> bool {
        false
    }

    /// Whether InstCombine leaves `icmp eq/ne (select c, a, b), (select c, b,
    /// a)` alone. The pin compares the arms, `icmp eq/ne a, b`
    /// (`matchSymmetricPair`), on every target. DEVIATE SYMPAIR-1 (owner
    /// llrm-target-wasm, exit 2027-03-31): at m16 a 64-bit arm compare is a
    /// longer sequence than the two selects it replaces. Measured 2026-12-24
    /// (the pin's form against this, m16, 152 bench cells a level): +4 B in
    /// each of 8 cells at -O1 to -O3, clocks the same; -Os the same over 244
    /// programs. Exit: re-measure at every pin move; the pin's form when no
    /// cell is larger.
    /// [pin](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/Transforms/InstCombine/InstCombineCompares.cpp)
    fn keeps_icmp_of_swapped_selects(&self) -> bool {
        false
    }

    /// The pin's `cl::opt` `SCEVCheapExpansionBudget`, for a function built for
    /// size or not: the operations `IndVarSimplify` may spend on a loop's exit
    /// limit or on a value read after the loop.
    /// [pin](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/Transforms/Utils/ScalarEvolutionExpander.cpp#L41)
    ///
    /// DEVIATE LFTR-SIZE (owner arm64, exit 2027-03-10, row LFTR-SIZE, or when
    /// the pin's 4 is no larger): x86-m32, x86-m64 and arm64 spend one
    /// operation at size. A second one (`smax(n, 1)` is a compare and a
    /// select) is more code than the counter it replaces.
    fn cheap_expansion_budget(
        &self,
        _optsize: bool,
    ) -> u32 {
        SCEV_CHEAP_EXPANSION_BUDGET
    }

    /// `isNumRegsMajorCostOfLSR`.
    fn is_num_regs_major_cost_of_lsr(&self) -> bool {
        true
    }

    /// DEVIATE LSR-LIVE-IV (beyond the pin; a target opts in): an induction
    /// variable that an instruction of the loop reads, and LSR does not
    /// rewrite, is live in every solution. The pin credits a formula that
    /// replaces it with the register it frees, so a count-up counter beside
    /// the live one wins on a tie of registers (m68k `countdown`: `addq;
    /// cmpi.l #-1; bne` where the loop ends on its own `subq` flags).
    fn lsr_unmanaged_iv_reads_stay_live(&self) -> bool {
        false
    }

    /// `shouldDropLSRSolutionIfLessProfitable`.
    fn should_drop_lsr_solution_if_less_profitable(&self) -> bool {
        false
    }

    /// DEVIATE LSR-DROP-AT-SIZE (owner x86-m64, exit 2027-03-10, row
    /// LSR-DROP-AT-SIZE, or when the pin's is no larger on QB m64 Os whole
    /// bytes; measured 2026-12-01 at 8839355d1e, the pin's minus ours: QB
    /// m64 Os whole +259 B; native Os queens instructions:u pin/ours 0.903,
    /// for the pin): as gcc's ivopts keeps the original candidates when its
    /// set costs more (`find_optimal_iv_set` against `origset`,
    /// tree-ssa-loop-ivopts.cc), in a function built for size, a solution
    /// that needs more registers or more instructions than the loop as
    /// written is dropped. queens -Os: three counters for 24 B more than
    /// the one the loop had.
    fn lsr_drops_worse_solution_at_size(&self) -> bool {
        false
    }

    /// DEVIATE LU15 (owner z80, exit 2027-03-25: a baseline that prices the
    /// loop as written): with `should_drop_lsr_solution_if_less_profitable`,
    /// a loop that has an address use keeps LSR's solution. The baseline
    /// rates every address as one pointer register, so a solution that adds
    /// the pointer beside a count always looks worse, and dropping it keeps
    /// `base + i` (strlen: +17 B, a frame). The pin has no drop here.
    /// Renewed 2026-12-25 on row Z80-LSR-1 (above-main-rows.md).
    fn lsr_dropped_solution_spares_addresses(&self) -> bool {
        false
    }

    /// Instructions the exit test of a counter that ends at zero costs beyond
    /// the step: 0 where the step's flags (or a branch on the register) end
    /// the loop, 1 where the zero has to be tested by its own instruction
    /// (z80's 16-bit `inc`). A counter that does not end at zero pays the
    /// compare instead.
    fn zero_test_cost(&self) -> u32 {
        0
    }

    /// The registers an address can be formed from by the target's cheapest
    /// address form (m16: bx, si, di); the general registers where any
    /// register serves.
    fn address_registers(&self) -> u32 {
        self.number_of_gpr_registers()
    }

    /// DEVIATE LG3: instructions one base register that names a global's
    /// address costs in the preheader (arm64: `adrp` + `add`, and a symbol
    /// plus a constant is a new pair, not the pair the pin's bases already
    /// hold). LSR keeps the pin's solution over the end-biased one when
    /// those new bases outweigh the loop instructions the latter saves over
    /// the trips the loop is known to run. 0: bases are not priced (the
    /// pin's rule).
    fn lsr_symbol_base_setup_insns(&self) -> u32 {
        0
    }

    /// Whether a one-register formula of the first use makes its register a
    /// loser for the later uses (`VisitedRegs`, `SolveRecurse` L5600): the
    /// pin's rule. DEVIATE LS1-LSR turns it off for `size` where the target has
    /// too few registers for the narrower search to hide a counter that serves
    /// two uses.
    fn lsr_visited_registers_lose(
        &self,
        _size: bool,
    ) -> bool {
        true
    }

    /// DEVIATE LU14: whether `Solve` also searches the uses in the opposite
    /// order and keeps the cheaper solution (a tie keeps the pin's order).
    /// `SolveRecurse` requires of a use the registers the uses before it
    /// chose, so a cheaper combination that starts with a later use is never
    /// rated. The pin searches one order.
    fn lsr_solves_both_use_orders(&self) -> bool {
        false
    }

    /// DEVIATE LU3: whether a rewrite the cost model rates worse than the loop
    /// as written is dropped when it needs more registers than exist.
    fn lsr_drops_spilling_solution(&self) -> bool {
        false
    }

    /// DEVIATE LU5: whether a formula whose base register is a non-affine
    /// addrec of an enclosing loop is charged the induction variables its
    /// expansion keeps live across that loop (one for each order past the
    /// first), not one register. The pin charges one and survives on 7
    /// registers; with 6 they spill every outer iteration.
    fn lsr_charges_outer_nonaffine_ivs(&self) -> bool {
        false
    }

    /// Beyond the pin (which treats a counter only some trips step as no
    /// induction variable, `createSimpleAffineAddRec`): such a counter gets a
    /// pointer that steps with it, where the address takes no scale. False
    /// keeps the pin's loops. Exit: none, a pass of its own.
    fn mirrors_conditional_counters(&self) -> bool {
        false
    }

    /// Whether `LoopTermFold` runs after LSR for this target, for a function
    /// built for size or not: the pin enables it for RISCV, AVR and Mips only
    /// (`EnableLoopTermFold`,
    /// [TargetPassConfig.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/CodeGen/TargetPassConfig.cpp#L875)).
    fn enables_loop_term_fold(
        &self,
        _optsize: bool,
    ) -> bool {
        false
    }

    /// `TargetTransformInfo::isProfitableToHoist` (the pin's `TargetLowering`
    /// hook, overridden by AArch64 and PowerPC to keep a fused multiply-add or
    /// a load pattern): whether `inst`, identical in every arm of a branch,
    /// should run once before it. Asked by SimplifyCFG's
    /// `hoistCommonCodeFromSuccessors`.
    fn is_profitable_to_hoist(
        &self,
        _context: &crate::context::Context,
        _function: &crate::module::Function,
        _inst: crate::module::InstId,
    ) -> bool {
        true
    }

    /// `TargetTransformInfo::isProfitableToSinkOperands`: the uses of `inst`'s
    /// operands (and of theirs, dominating ones first) the target folds into
    /// `inst` when they sit in its block; pushed onto `ops`. Asked by
    /// CodeGenPrepare's `tryToSinkFreeOperands`.
    fn is_profitable_to_sink_operands(
        &self,
        _context: &crate::context::Context,
        _function: &crate::module::Function,
        _inst: crate::module::InstId,
        _ops: &mut Vec<crate::module::Use>,
    ) -> bool {
        false
    }

    /// `canMacroFuseCmp`: a compare fuses with the branch that reads it.
    fn can_macro_fuse_cmp(&self) -> bool {
        false
    }

    /// `isIndexedLoadLegal` and `isIndexedStoreLegal`: a pre- or post-indexed
    /// access of the mode.
    fn is_indexed_access_legal(
        &self,
        mode: MemIndexedMode,
        ty: Ty,
    ) -> bool {
        let _ = (mode, ty);
        false
    }

    /// `getNumberOfRegisters` of the general-purpose class.
    fn number_of_gpr_registers(&self) -> u32 {
        8
    }

    /// The values LICM may hold across a loop before it refuses a promotion
    /// (DEVIATE LP1, `licm/pressure.rs` in llrm-transforms): the register count
    /// by default; `None` where registers are not what a value is held in and
    /// the pin promotes without a cap.
    fn licm_register_limit(&self) -> Option<u32> {
        Some(self.number_of_gpr_registers())
    }

    /// DEVIATE LICM-SPEC: whether LICM prices the hoisting of an integer or
    /// pointer value the loop computes on some trips only, as it does a
    /// promotion (`licm_register_limit`). False: the pin's, which hoists it.
    fn licm_prices_speculated_values(&self) -> bool {
        false
    }

    /// LP1-FP: the values LICM (`licm/pressure.rs`) and GVN
    /// (`float_carry_fits`) may hold in the float file across a loop before
    /// they stop hoisting or carrying float loads; `None`: no limit, as the
    /// pin.
    fn licm_float_register_limit(&self) -> Option<u32> {
        None
    }

    /// DEVIATE IND-MASK arm64 2027-01-14 (closes when class row VEC lands;
    /// re-measure by 2027-01-07, owner arm64): whether `indvars` also
    /// widens a counter of an illegal narrow width whose chain is masked by
    /// a constant and then extended (`(i*5+3)&1023` indexing a table,
    /// `short i`). The pin sees only an extension of the counter's own
    /// recurrence, so the chain stays narrow and `LSR` skips it.
    fn indvars_widens_narrow_counter_through_masks(&self) -> bool {
        false
    }

    /// DEVIATE IND-PREFIX (beyond the pin; owner x86-m32, exit 2027-03-12): an
    /// integer width `indvars_widens_narrow_counter_through_masks` also
    /// covers although it is legal, because every operation on it pays more
    /// than the register's width (the 486's operand-size prefix on 16
    /// bits).
    fn narrow_counter_is_taxed(
        &self,
        _bits: u32,
    ) -> bool {
        false
    }

    /// DEVIATE LSR-N (owner 6502, exit 2027-03-13, measured 2026-12-24 in
    /// deviation-card-6502-2026-12-24): integer widths LSR takes as
    /// native induction variables besides the datalayout's `n`. The pin's
    /// `IVUsers` skips every type `isLegalInteger` refuses, so on a
    /// datalayout of `n8` no 16- or 32-bit counter, product or pointer is
    /// reduced. None: the datalayout's. Held at `-Os` too.
    fn lsr_native_integer_widths(&self) -> &'static [u32] {
        &[]
    }

    /// DEVIATE IU1: whether `IVUsers` meets the users of a value in use-list
    /// order, as the pin does, where the default is descending program order.
    /// LSR's ties follow it: wasm32 memory_expansion -O2 was 1307 B over the
    /// pin and is 367 B under. Other targets state it when their cells agree.
    /// Owner llrm-target-wasm; exit: every target judged, 2026-11-24.
    fn lsr_users_in_use_list_order(&self) -> bool {
        false
    }

    /// DEVIATE LSR-PHI (owner x86-m32, exit 2027-03-13, re-measure by
    /// 2027-01-14): whether `IVUsers` makes a use of each incoming value of
    /// a phi that is a user, where the pin's `Processed` check
    /// (`IVUsers.cpp` `AddUsersImpl`, "do not recurse into a phi twice")
    /// keeps the first and drops the rest, so `i*300+21472` and
    /// `i*300-81472` merging in one phi leave one of the two a multiply
    /// chain. x_cordic m32 -O3: 100 trips of a 5-instruction chain gcc does
    /// not pay.
    fn lsr_phi_operand_uses(&self) -> bool {
        false
    }

    /// DEVIATE IU1-PHI (owner x86-m64, exit 2027-03-10, row IU1-PHI, or when
    /// the pin's instructions:u on shellsort O2 and O3 are within 1%;
    /// measured 2026-12-01 at 8839355d1e, the pin's over ours: shellsort O2
    /// 1.0190, O3 1.0193, +22 B; QB m64 Os 0 B): with use-list order,
    /// whether `IVUsers` meets a phi before the other users of a value. The
    /// pin keeps the one operand of a phi it meets first (`Processed`, "do
    /// not recurse into a phi twice"); use-list order is edit history, so
    /// which operand that is changes with edits. A phi first is the order
    /// program order gives.
    fn lsr_phi_users_first(&self) -> bool {
        false
    }

    /// The registers LSR keeps back from `number_of_gpr_registers` when it
    /// also counts what the loop keeps live (DEVIATE LU3c); the pin's one.
    fn lsr_reserved_registers(&self) -> u32 {
        1
    }

    /// `TCC_Basic` in this target's cost units for `kind` (DEVIATE TB1; the
    /// pin's is the constant 1): the SCEV expansion budgets
    /// (`isHighCostExpansion`, 4 of them) are counted in it. A target whose
    /// costs are not about one per instruction (the Z80 prices in machine
    /// cycles) says what a basic instruction costs.
    fn tcc_basic(
        &self,
        _kind: CostKind,
    ) -> Cost {
        Cost::BASIC
    }

    /// DEVIATE LU12: whether the adds of a use whose fixups all lie after the
    /// loop are rated as run once, not every trip (the pin rates them every
    /// trip). Off: they cost the loop an add each, as in the pin.
    fn lsr_exit_use_adds_run_once(&self) -> bool {
        false
    }

    /// Whether a stack slot's address is a displacement off the frame register
    /// in an addressing mode, so as the base of an address it costs no
    /// register of its own.
    fn frame_address_is_free(&self) -> bool {
        false
    }

    /// DEVIATE EXT-LOAD-COST: whether a load that widens costs clocks over
    /// the plain load, so CGP's `optimizeExt` leaves an extension in the
    /// block that reads it. The pin has no such cost: it moves it.
    fn ext_load_costs_extra(&self) -> bool {
        false
    }

    /// The bits one general-purpose register holds: an `i32` takes one at 32,
    /// two at 16 (the 386 registers of a 16-bit target are 32 wide).
    fn gpr_bits(&self) -> u32 {
        32
    }

    /// Instructions a scaled index (`base + scale * index`, scale above 1)
    /// costs beyond the address itself, once for each scaled register: the
    /// backend forms it once and every use of the register shares it. 0
    /// where the scale is part of the address form, as at the pin (DEVIATE
    /// LU1, `lsr_use.rs`).
    fn scaled_index_insns(&self) -> u32 {
        0
    }

    /// Whether an index scaled by `scale` is part of the access it addresses:
    /// one with instructions of its own (`scaled_index_insns`) is formed apart
    /// from the access, wherever the address is made.
    fn scale_folds(
        &self,
        scale: i64,
    ) -> bool {
        scale <= 1 || self.scaled_index_insns() == 0
    }

    /// DEVIATE GEP-BYTE-INDEX (owner 6502, exit 2027-03-13, measured 2026-12-24
    /// in deviation-card-6502-2026-12-24): measured 2026-12-01 against the
    /// pin's value by a switch (81 programs, 6502 product link, llc
    /// 0d2de4a353): no change on the corpus at any level; the
    /// test `gep_byte_index.rs` fails without it (the sat_builtins `la[i]`
    /// stays a 16-bit shift and add in a pointer pair, no `g,x`). Exit: the
    /// pin's value passes that test, or the corpus holds a program they
    /// differ on. The largest object offset a byte index reaches in one
    /// address instruction (the 6502's `abs,x`: 255). An `inbounds` GEP
    /// into a global no larger than this has a byte offset
    /// (`gepbyteindex`). None: the pass is off.
    fn address_index_max(&self) -> Option<u64> {
        None
    }

    /// The width of the narrow divide instruction, where an unsigned divide or
    /// remainder whose operands ScalarEvolution proves that narrow is done
    /// in the narrow type (`narrowrange`); none: the pass does not run.
    fn range_narrowing_width(&self) -> Option<u32> {
        None
    }

    /// Whether the loop as written keeps the bound of its exit test live next
    /// to the counter. LSR rates an exit test against a variable bound as one
    /// add-recurrence, `{-bound,+,1}` compared with zero (`getUse`, ICmpZero:
    /// `N - other`), so the baseline holds one register where the written
    /// loop holds two (`i` and `bound`) and any rewrite that keeps the bound
    /// in a register looks one register dearer; with `should_drop_lsr_
    /// solution_if_less_profitable` the tie then drops the rewrite. The rating
    /// of the baseline adds a register for it. DEVIATE LU20 (`lsr_use.rs`);
    /// false where a register is not the scarce thing.
    fn lsr_written_exit_bound_is_live(&self) -> bool {
        false
    }

    /// Multiplies the loop as written does to form an induction variable that
    /// steps by `step` (`bits` wide) and is not a phi of its own: `i * 54`
    /// where the loop only has `i`. LSR's baseline sees one add-recurrence
    /// either way; the pin's note on `AddRecCost` is "This should be a
    /// function of the stride" (LoopStrengthReduce.cpp, RateRegister). The
    /// rating of the baseline adds this to `num_iv_muls`. DEVIATE LU17
    /// (`lsr_use.rs`); 0 where multiplying is cheap.
    fn lsr_written_step_multiplies(
        &self,
        _step: i64,
        _bits: u32,
    ) -> u32 {
        0
    }

    /// The instructions of the in-line multiply the loop as written does to
    /// form an induction variable that steps by `step` (`bits` wide): the
    /// shifts and the add of `i * 7`. Added to `LsrCost::written_work`;
    /// 0 where the multiply is a call (`lsr_written_step_multiplies` prices
    /// that) or free. DEVIATE LU17 (`lsr_use.rs`).
    fn lsr_written_step_work(
        &self,
        _step: i64,
        _bits: u32,
    ) -> u32 {
        0
    }

    /// DEVIATE LU24 (`lsr_solve.rs`): the search's required-register rule
    /// ("formulae that do not use a register the solution so far could
    /// share are ignored") is left off for address uses, as the pin does for
    /// post-indexed targets: the cost model weighs a pointer that steps
    /// against the index and base add it replaces.
    fn lsr_address_left_to_cost_model(&self) -> bool {
        false
    }

    /// DEVIATE LU23 (`lsr_use.rs`): in the baseline, an address `gep p, n` of
    /// a pointer in a register and a counter that is the only phi is a base
    /// add each trip (`num_base_adds`), not a recurrence of its own. False
    /// where the add folds into the access (the pin's x86).
    fn lsr_written_pointer_add_is_base_add(&self) -> bool {
        false
    }

    /// DEVIATE LU22 (`lsr_use.rs`): an addrec of another loop that is the
    /// extension of a phi of that loop (`zext i8 j`) is as free as the phi
    /// itself. Without it an outer loop's reduction (LSR-OUTER) rates every
    /// formula naming the inner loop's narrowed counter a loser.
    fn lsr_extension_of_phi_exists(&self) -> bool {
        false
    }

    /// DEVIATE LU32 (`lsr_use.rs`): an addrec of another loop that no phi
    /// carries and that has several recurrence levels (`{a,+,b,+,c}`, a squared
    /// counter) is expanded by one phi a level in that loop, so the rating
    /// counts a register for each; the pin counts one. Otherwise `i * i`
    /// feeding an inner loop's start becomes a quadratic pair of induction
    /// variables that an outer loop holding its own counter, sum and bound
    /// spills.
    fn lsr_outer_addrec_regs_per_level(&self) -> bool {
        false
    }

    /// Whether an offset LSR leaves unfolded in an address that has one base
    /// register and no scale is folded into that address after LSR (the 6502's
    /// `(zp),y` with a constant `y`): then it costs no add. DEVIATE LU16
    /// (`lsr_use.rs`); the pin counts it as a base add.
    fn unfolded_address_offsets_fold(&self) -> bool {
        false
    }

    /// Whether the target adds registers and an immediate in one instruction
    /// whatever the use (x86's `lea`): an unfolded offset beside two or more
    /// registers then costs no add of its own, for a value of `bits` bits.
    /// `optsize` is the function's, for a target that holds this only at -Os.
    /// DEVIATE LU2 (`lsr_use.rs`).
    fn address_form_adds_offsets(
        &self,
        _bits: u32,
        _optsize: bool,
    ) -> bool {
        false
    }

    /// `getCastInstrCost`.
    fn cast_cost(
        &self,
        op: CastKind,
        dst: Ty,
        src: Ty,
        kind: CostKind,
    ) -> Cost;

    /// `getArithmeticInstrCost`.
    fn arithmetic_cost(
        &self,
        op: ArithOp,
        ty: Ty,
        kind: CostKind,
        first: OperandInfo,
        second: OperandInfo,
    ) -> Cost;

    /// `isLoweredToCall` of a named function that is not an intrinsic
    /// (`TargetTransformInfoImplBase`): the libm functions that become one
    /// selection node, and `abs`, `pow`... that are likely to be optimized
    /// into something smaller, are not calls.
    fn is_lowered_to_call(
        &self,
        name: Option<&str>,
        local_linkage: bool,
    ) -> bool {
        let Some(name) = name else { return true };
        if local_linkage {
            return true;
        }
        // A libm function that becomes one selection node, and the functions
        // "likely to be optimized into something smaller"; the suffixes are
        // LLVM's, `exp10`'s lacking `l`.. as listed there.
        const ONE_NODE: &[&str] = &[
            "copysign",
            "copysignf",
            "copysignl",
            "fabs",
            "fabsf",
            "fabsl",
            "fmin",
            "fminf",
            "fminl",
            "fmax",
            "fmaxf",
            "fmaxl",
            "sin",
            "sinf",
            "sinl",
            "cos",
            "cosf",
            "cosl",
            "tan",
            "tanf",
            "tanl",
            "asin",
            "asinf",
            "asinl",
            "acos",
            "acosf",
            "acosl",
            "atan",
            "atanf",
            "atanl",
            "atan2",
            "atan2f",
            "atan2l",
            "sinh",
            "sinhf",
            "sinhl",
            "cosh",
            "coshf",
            "coshl",
            "tanh",
            "tanhf",
            "tanhl",
            "sqrt",
            "sqrtf",
            "sqrtl",
            "exp10",
            "exp10l",
            "exp10f",
            "pow",
            "powf",
            "powl",
            "exp2",
        ];
        const SMALLER: &[&str] = &["exp2l", "exp2f", "floor", "floorf", "ceil", "round", "ffs", "ffsl"];
        const MORE: &[&str] = &["abs", "labs", "llabs"];
        !(ONE_NODE.contains(&name) || SMALLER.contains(&name) || MORE.contains(&name))
    }

    /// `isTypeLegal`: whether the target holds a value of `ty` in a register
    /// (`TargetLowering::isTypeLegal`). The default is a 32-bit target
    /// with no wider integer.
    fn is_type_legal(
        &self,
        ty: Ty,
    ) -> bool {
        matches!(
            ty,
            Ty::Int(8 | 16 | 32) | Ty::Float | Ty::Double | Ty::Pointer
        )
    }

    /// `getFPOpCost(ty) == TCC_Expensive`
    /// ([BasicTTIImpl.h:698](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/CodeGen/BasicTTIImpl.h#L698)):
    /// no legal `FADD` on `ty`, so a float operation or cast on it is a library
    /// call. Default: legal (an FPU, or the x87).
    fn fp_op_expensive(
        &self,
        _ty: Ty,
    ) -> bool {
        false
    }

    /// Whether `llvm.ldexp` of `ty` is instructions of the target, not a call
    /// of the C library's `ldexp`: a pass may then form it where the program
    /// links no such routine. Default: a call.
    fn computes_ldexp_in_line(
        &self,
        _ty: Ty,
    ) -> bool {
        false
    }

    /// `haveFastSqrt`: a legal `FSQRT` on `ty`
    /// ([BasicTTIImpl.h:674](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/CodeGen/BasicTTIImpl.h#L674)).
    /// Default: none, for a target without an FPU or a sqrt instruction.
    fn have_fast_sqrt(
        &self,
        _ty: Ty,
    ) -> bool {
        false
    }

    /// `isFCmpOrdCheaperThanFCmpZero`
    /// ([TargetTransformInfoImpl.h:581](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/Analysis/TargetTransformInfoImpl.h#L581)):
    /// whether `fcmp ord v, v` is cheaper than `fcmp oge v, 0.0` (X86: no).
    fn is_fcmp_ord_cheaper_than_fcmp_zero(
        &self,
        _ty: Ty,
    ) -> bool {
        true
    }

    /// `shouldBuildLookupTables`: whether the target jumps through a table
    /// (X86 and AArch64: `BRIND` is legal).
    fn should_build_lookup_tables(&self) -> bool {
        true
    }

    /// `getMinimumLookupTableEntryBitWidth`: the narrowest cell of a lookup
    /// table, so that a load of it is a native one.
    fn minimum_lookup_table_entry_bit_width(&self) -> u32 {
        8
    }

    /// `getEstimatedNumberOfCaseClusters`
    /// ([BasicTTIImpl.h:584](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/CodeGen/BasicTTIImpl.h#L584)):
    /// the clusters a switch on `cases` (sign-extended values, `index_bits`
    /// wide) is estimated to lower to, and the size of its jump table where it
    /// gets one (0: none). The generic answer, [`basic_case_clusters`]; a
    /// target with its own jump table limits or bit tests overrides it
    /// (T1).
    fn estimated_number_of_case_clusters(
        &self,
        cases: &[i128],
        index_bits: u32,
        for_size: bool,
    ) -> (u64, u64) {
        basic_case_clusters(cases, index_bits, for_size)
    }

    /// DEVIATE M68K-SWITCH-CODE-SIZE m68k 2027-03-12: the code size, in the
    /// unit of the inliner's size view, of a switch's compares and jump
    /// table beyond its one branch; `clusters` and `table` as
    /// [`Self::estimated_number_of_case_clusters`]. The pin counts a switch
    /// as one control-flow instruction in `CodeSize`, so a callee with a
    /// 7-compare switch looked to SZ1 like a branch. 0: the branch alone.
    fn switch_code_size(
        &self,
        _clusters: u64,
        _table: u64,
    ) -> i64 {
        0
    }

    /// `getIntrinsicInstrCost` of the call `name(args)` returning `ret`
    /// (none for `void`): invalid where the target has no answer (T7).
    fn intrinsic_cost(
        &self,
        name: &str,
        ret: Option<Ty>,
        args: &[Ty],
        kind: CostKind,
    ) -> Cost {
        basic_intrinsic_cost(self, name, ret, args, kind)
    }

    /// `intrinsic_cost` of a `ctlz` or `cttz` whose `is_zero_poison` argument
    /// is the constant true: some targets price it apart
    /// (`X86TTIImpl::getIntrinsicInstrCost`, `CTLZ_ZERO_POISON`). The same
    /// price as `intrinsic_cost` where a target has no such rows.
    fn zero_poison_intrinsic_cost(
        &self,
        name: &str,
        ret: Option<Ty>,
        args: &[Ty],
        kind: CostKind,
    ) -> Cost {
        self.intrinsic_cost(name, ret, args, kind)
    }
}

/// `BasicTTIImplBase::getEstimatedNumberOfCaseClusters`, T1: bit tests
/// (`isSuitableForBitTests`) are not translated; a jump table is allowed with
/// `getMinimumJumpTableEntries()` = 4, density 10% (40% for size), at most 64K
/// entries. The clusters, and the jump table's size, if one.
pub fn basic_case_clusters(
    cases: &[i128],
    index_bits: u32,
    for_size: bool,
) -> (u64, u64) {
    let count = cases.len() as u64;
    let _ = index_bits;
    if count < 4 {
        return (count, 0);
    }
    let (low, high) = (cases.iter().min().copied().unwrap_or(0), cases.iter().max().copied().unwrap_or(0));
    let range = (high - low) as u64 + 1;
    let density = if for_size { 40 } else { 10 };
    if range <= 1 << 16 && count * 100 >= range * density {
        return (1, range);
    }
    (count, 0)
}

/// An intrinsic that makes no code: `assume`, `lifetime`, the scope marks of
/// `noalias` (`getIntrinsicInstrCost` returns `TCC_Free` for them).
/// The intrinsics `BasicTTIImplBase::getTypeBasedIntrinsicInstrCost` prices
/// itself, whatever the target and the kind: `memset.pattern` is 4, "set to
/// match the cost of the `memset_pattern16` libcall" (BasicTTIImpl.h:2658). A
/// loop that holds one is not small to the unroller.
pub fn base_intrinsic_cost(name: &str) -> Option<Cost> {
    const MEMSET_PATTERN: &str = "llvm.experimental.memset.pattern";
    (name == MEMSET_PATTERN || name.strip_prefix(MEMSET_PATTERN).is_some_and(|rest| rest.starts_with('.')))
        .then(|| Cost::of(4))
}

/// `BasicTTIImplBase::getTypeBasedIntrinsicInstrCost` for a target that names
/// no operation legal (the generic profile, which `ISD`-mapped intrinsics need:
/// `isOperationLegalOrPromote` is false for all of them). Targets with their
/// own tables override it and are authoritative: x86, arm64 and wasm price from
/// the pin's own numbers (`tti_intrinsics.txt`), m68k's integer rows from its
/// lowering table; m68k, z80 and 6502 reach this for the rest. An intrinsic
/// that makes no code is free; `fmuladd` is the fused operation or the multiply
/// and the add it expands to; the `with.overflow` family is its add, sub or
/// widened multiply and the compares that find the overflow; any other
/// intrinsic "is going to be turned into a library call, make it expensive":
/// `SingleCallCost`, 1 for code size, else 10; one the pin names by a case not
/// carried here (`fshl`, `ctpop`) stays INVALID.
/// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/CodeGen/BasicTTIImpl.h#L2835>
pub fn basic_intrinsic_cost<T: Tti + ?Sized>(
    tti: &T,
    name: &str,
    ret: Option<Ty>,
    args: &[Ty],
    kind: CostKind,
) -> Cost {
    if is_free_intrinsic(name) {
        return Cost::FREE;
    }
    if let Some(cost) = base_intrinsic_cost(name) {
        return cost;
    }
    let arith = |op, ty| tti.arithmetic_cost(op, ty, kind, OperandInfo::ANY, OperandInfo::ANY);
    let compare = |ty| tti.cmp_sel_cost(CmpSel::ICmp, ty, kind);
    let family = name.strip_prefix("llvm.").unwrap_or(name);
    let is = |stem: &str| family.strip_prefix(stem).is_some_and(|rest| rest.starts_with('.'));
    match (ret, args.first().copied()) {
        // `case Intrinsic::fmuladd`
        (Some(ty @ (Ty::Float | Ty::Double | Ty::X87)), _) if is("fmuladd") => {
            if tti.fmuladd_is_fused() {
                arith(ArithOp::FMul, ty)
            } else {
                arith(ArithOp::FMul, ty) + arith(ArithOp::FAdd, ty)
            }
        }
        // `case Intrinsic::sadd_with_overflow`, `ssub_with_overflow`: the sum,
        // two compares and the xor of their results
        (_, Some(sum @ Ty::Int(_))) if is("sadd.with.overflow") || is("ssub.with.overflow") => {
            let op = if is("sadd.with.overflow") { ArithOp::Add } else { ArithOp::Sub };
            arith(op, sum) + compare(sum) * 2 + arith(ArithOp::Xor, Ty::Int(1))
        }
        // `uadd_with_overflow`, `usub_with_overflow`
        (_, Some(sum @ Ty::Int(_))) if is("uadd.with.overflow") || is("usub.with.overflow") => {
            let op = if is("uadd.with.overflow") { ArithOp::Add } else { ArithOp::Sub };
            arith(op, sum) + compare(sum)
        }
        // `smul_with_overflow`, `umul_with_overflow`: the product in twice
        // the width, the two extensions and truncations, the shift, for a
        // signed one the arithmetic shift of the low half, and the compare
        (_, Some(Ty::Int(bits))) if is("smul.with.overflow") || is("umul.with.overflow") => {
            let (narrow, wide) = (Ty::Int(bits), Ty::Int(bits.saturating_mul(2)));
            let signed = is("smul.with.overflow");
            let extend = if signed { CastKind::SExt } else { CastKind::ZExt };
            let mut cost = tti.cast_cost(extend, wide, narrow, kind) * 2
                + arith(ArithOp::Mul, wide)
                + tti.cast_cost(CastKind::Trunc, narrow, wide, kind) * 2
                + arith(ArithOp::LShr, wide);
            if signed {
                cost = cost + arith(ArithOp::AShr, narrow);
            }
            cost + compare(narrow)
        }
        // the final line: a library call, for an intrinsic none of the pin's
        // cases names; one it names by a case not carried here (`fshl`,
        // `ctpop`...) stays unpriced for the caller's own expansion
        _ => library_call_intrinsic_cost(name, kind).unwrap_or(Cost::INVALID),
    }
}

/// The intrinsics `BasicTTIImplBase::getIntrinsicInstrCost` and
/// `getTypeBasedIntrinsicInstrCost` name a case for (the pin, `BasicTTIImpl.h`
/// L1792..L3217), by their `Intrinsic::` names: an intrinsic with none of them
/// is "going to be turned into a library call" and costs
/// [`library_call_intrinsic_cost`].
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/CodeGen/BasicTTIImpl.h#L3217
const PIN_INTRINSIC_CASES: &[&str] = &[
    "vp_load",
    "vp_store",
    "vp_udiv",
    "vp_sdiv",
    "vp_urem",
    "vp_srem",
    "vp_load_ff",
    "vp_scatter",
    "vp_gather",
    "vp_merge",
    "experimental_vp_reverse",
    "vector_reverse",
    "vector_reduce_fadd",
    "vector_reduce_fmul",
    "powi",
    "cttz",
    "ctlz",
    "memcpy",
    "masked_scatter",
    "masked_gather",
    "masked_compressstore",
    "masked_expandload",
    "experimental_vp_strided_store",
    "experimental_vp_strided_load",
    "stepvector",
    "vector_extract",
    "vector_insert",
    "vector_splice_left",
    "vector_splice_right",
    "vector_reduce_add",
    "vector_reduce_mul",
    "vector_reduce_and",
    "vector_reduce_or",
    "vector_reduce_xor",
    "vector_reduce_smax",
    "vector_reduce_smin",
    "vector_reduce_fmax",
    "vector_reduce_fmin",
    "vector_reduce_fmaximum",
    "vector_reduce_fminimum",
    "vector_reduce_fmaximumnum",
    "vector_reduce_fminimumnum",
    "vector_reduce_umax",
    "vector_reduce_umin",
    "fshl",
    "fshr",
    "experimental_cttz_elts",
    "get_active_lane_mask",
    "experimental_vector_match",
    "experimental_vector_histogram_add",
    "experimental_vector_histogram_uadd_sat",
    "experimental_vector_histogram_umax",
    "experimental_vector_histogram_umin",
    "masked_udiv",
    "masked_sdiv",
    "masked_urem",
    "masked_srem",
    "modf",
    "sincos",
    "sincospi",
    "loop_dependence_war_mask",
    "loop_dependence_raw_mask",
    "abs",
    "sqrt",
    "sin",
    "cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "atan2",
    "sinh",
    "cosh",
    "tanh",
    "exp",
    "exp2",
    "exp10",
    "log",
    "log10",
    "log2",
    "ldexp",
    "fabs",
    "canonicalize",
    "minnum",
    "maxnum",
    "minimum",
    "maximum",
    "minimumnum",
    "maximumnum",
    "copysign",
    "floor",
    "ceil",
    "trunc",
    "nearbyint",
    "rint",
    "lrint",
    "llrint",
    "round",
    "roundeven",
    "lround",
    "llround",
    "pow",
    "fma",
    "fmuladd",
    "experimental_constrained_fmuladd",
    "lifetime_start",
    "lifetime_end",
    "sideeffect",
    "pseudoprobe",
    "arithmetic_fence",
    "masked_store",
    "masked_load",
    "uadd_sat",
    "umax",
    "umin",
    "experimental_memset_pattern",
    "smax",
    "smin",
    "sadd_sat",
    "ssub_sat",
    "usub_sat",
    "smul_fix",
    "umul_fix",
    "sadd_with_overflow",
    "ssub_with_overflow",
    "uadd_with_overflow",
    "usub_with_overflow",
    "smul_with_overflow",
    "umul_with_overflow",
    "fptosi_sat",
    "fptoui_sat",
    "ctpop",
    "bswap",
    "bitreverse",
    "ucmp",
    "scmp",
    "clmul",
    "smulh",
    "umulh",
    "experimental_constrained_fmul",
    "experimental_constrained_fadd",
];

/// The last line of `getTypeBasedIntrinsicInstrCost`: a scalar intrinsic none
/// of the pin's cases names (`stacksave`, `stackrestore`, `trap`, `expect`...)
/// "is going to be turned into a library call, make it expensive":
/// `SingleCallCost`, 1 for code size, else 10. `None` for an intrinsic the pin
/// does price by a case this port does not carry.
pub fn library_call_intrinsic_cost(
    name: &str,
    kind: CostKind,
) -> Option<Cost> {
    let family = name.strip_prefix("llvm.")?.replace('.', "_");
    let named = PIN_INTRINSIC_CASES
        .iter()
        .any(|case| family == *case || family.strip_prefix(case).is_some_and(|rest| rest.starts_with('_')));
    (!named).then(|| Cost::of(if kind == CostKind::CodeSize { 1 } else { 10 }))
}

pub fn is_free_intrinsic(name: &str) -> bool {
    const FREE: [&str; 8] = [
        "llvm.assume",
        "llvm.lifetime.start",
        "llvm.lifetime.end",
        "llvm.invariant.start",
        "llvm.invariant.end",
        "llvm.noalias.scope.decl",
        "llvm.experimental.noalias.scope.decl",
        "llrm.noalias.scope.decl",
    ];
    FREE.iter().any(|one| name == *one || name.strip_prefix(one).is_some_and(|rest| rest.starts_with('.')))
}

/// The generic profile: `TargetTransformInfoImplBase`'s defaults, what a target
/// with no cost model of its own is priced by (T10): one unit for an operation,
/// nothing for a `phi` (unless throughput is asked), a constant, or a
/// truncation; no addressing mode folds.
#[derive(Clone, Copy, Debug, Default)]
pub struct Basic;

impl Tti for Basic {
    fn cmp_sel_cost(
        &self,
        _: CmpSel,
        _: Ty,
        _: CostKind,
    ) -> Cost {
        Cost::BASIC
    }

    fn memory_op_cost(
        &self,
        _: MemoryOp,
        _: Ty,
        _: CostKind,
        _: bool,
    ) -> Cost {
        Cost::BASIC
    }

    fn cf_instr_cost(
        &self,
        phi: bool,
        kind: CostKind,
    ) -> Cost {
        if phi && kind != CostKind::RecipThroughput { Cost::FREE } else { Cost::BASIC }
    }

    fn int_imm_cost(
        &self,
        _: i128,
        _: u32,
    ) -> Cost {
        Cost::BASIC
    }

    fn int_imm_cost_inst(
        &self,
        _: ImmUser,
        _: u32,
        _: i128,
        _: u32,
    ) -> Cost {
        Cost::FREE
    }

    fn is_truncate_free(
        &self,
        _: Ty,
        _: Ty,
    ) -> bool {
        false
    }

    fn is_legal_addressing_mode(
        &self,
        _: bool,
        _: i64,
        _: bool,
        _: i64,
    ) -> bool {
        false
    }

    fn cast_cost(
        &self,
        _: CastKind,
        _: Ty,
        _: Ty,
        _: CostKind,
    ) -> Cost {
        Cost::BASIC
    }

    fn arithmetic_cost(
        &self,
        _: ArithOp,
        _: Ty,
        _: CostKind,
        _: OperandInfo,
        _: OperandInfo,
    ) -> Cost {
        Cost::BASIC
    }
}

#[cfg(test)]
mod pin_default_tests {
    use super::*;

    /// The sink was off by default and on for wasm alone, so every other
    /// target ran a pin the pin does not have (the sweeps of 2026-12-21: z80
    /// is the one target that is worse with it).
    #[test]
    fn a_target_that_states_nothing_runs_the_pins_sink() {
        assert_eq!(
            (Basic.invariant_sink(false), Basic.invariant_sink(true)),
            (InvariantSink::Always, InvariantSink::Always)
        );
    }
}

#[cfg(test)]
mod access_tests {
    use super::*;

    /// A target that states none of the access-aware questions answers them as
    /// the older ones: nothing existing changes when a caller asks the new.
    #[test]
    fn the_questions_that_take_more_default_to_the_older_ones() {
        let basic = Basic;
        assert_eq!(
            basic.cmp_sel_cost_for(CmpSel::FCmp, Ty::Double, CostKind::RecipThroughput, None),
            basic.cmp_sel_cost(CmpSel::FCmp, Ty::Double, CostKind::RecipThroughput)
        );
        assert_eq!(
            basic.is_legal_addressing_mode_for(4, false, 8, true, 1),
            basic.is_legal_addressing_mode(false, 8, true, 1)
        );
        assert_eq!(basic.scaling_factor_cost_for(8, false, 0, true, 2), basic.scaling_factor_cost(false, 0, true, 2));
        struct Counts(Basic);
        impl Tti for Counts {
            fn get_unrolling_preferences(
                &self,
                has_calls: bool,
                up: &mut UnrollingPreferences,
            ) {
                up.max_count = if has_calls { 7 } else { 9 };
            }

            fn cmp_sel_cost(
                &self,
                op: CmpSel,
                ty: Ty,
                kind: CostKind,
            ) -> Cost {
                self.0.cmp_sel_cost(op, ty, kind)
            }

            fn memory_op_cost(
                &self,
                op: MemoryOp,
                ty: Ty,
                kind: CostKind,
                stored_constant: bool,
            ) -> Cost {
                self.0.memory_op_cost(op, ty, kind, stored_constant)
            }

            fn cf_instr_cost(
                &self,
                phi: bool,
                kind: CostKind,
            ) -> Cost {
                self.0.cf_instr_cost(phi, kind)
            }

            fn int_imm_cost(
                &self,
                imm: i128,
                bits: u32,
            ) -> Cost {
                self.0.int_imm_cost(imm, bits)
            }

            fn int_imm_cost_inst(
                &self,
                op: ImmUser,
                index: u32,
                imm: i128,
                bits: u32,
            ) -> Cost {
                self.0.int_imm_cost_inst(op, index, imm, bits)
            }

            fn int_imm_cost_inst_for_size(
                &self,
                op: ImmUser,
                index: u32,
                imm: i128,
                bits: u32,
                for_size: bool,
            ) -> Cost {
                self.0.int_imm_cost_inst_for_size(op, index, imm, bits, for_size)
            }

            fn int_imm_cost_inst_pin(
                &self,
                op: ImmUser,
                index: u32,
                imm: i128,
                bits: u32,
            ) -> Cost {
                self.0.int_imm_cost_inst_pin(op, index, imm, bits)
            }

            fn is_truncate_free(
                &self,
                from: Ty,
                to: Ty,
            ) -> bool {
                self.0.is_truncate_free(from, to)
            }

            fn is_legal_addressing_mode(
                &self,
                gv: bool,
                offset: i64,
                base: bool,
                scale: i64,
            ) -> bool {
                self.0.is_legal_addressing_mode(gv, offset, base, scale)
            }

            fn is_legal_addressing_mode_in(
                &self,
                addr_space: u32,
                gv: bool,
                offset: i64,
                base: bool,
                scale: i64,
            ) -> bool {
                self.0.is_legal_addressing_mode_in(addr_space, gv, offset, base, scale)
            }

            fn scaling_factor_cost_at(
                &self,
                access_bytes: u64,
                gv: bool,
                offset: i64,
                base: bool,
                scale: i64,
            ) -> Cost {
                self.0.scaling_factor_cost_at(access_bytes, gv, offset, base, scale)
            }

            fn is_legal_addressing_mode_at(
                &self,
                addr_space: u32,
                access_bytes: u64,
                gv: bool,
                offset: i64,
                base: bool,
                scale: i64,
            ) -> bool {
                self.0.is_legal_addressing_mode_at(addr_space, access_bytes, gv, offset, base, scale)
            }

            fn cast_cost(
                &self,
                op: CastKind,
                dst: Ty,
                src: Ty,
                kind: CostKind,
            ) -> Cost {
                self.0.cast_cost(op, dst, src, kind)
            }

            fn arithmetic_cost(
                &self,
                op: ArithOp,
                ty: Ty,
                kind: CostKind,
                a: OperandInfo,
                b: OperandInfo,
            ) -> Cost {
                self.0.arithmetic_cost(op, ty, kind, a, b)
            }
        }
        let mut up = UnrollingPreferences {
            threshold: 0,
            max_percent_threshold_boost: 0,
            opt_size_threshold: 0,
            partial_threshold: 0,
            partial_opt_size_threshold: 0,
            default_unroll_runtime_count: 0,
            max_count: 0,
            max_upper_bound: 0,
            full_unroll_max_count: 0,
            be_insns: 0,
            partial: false,
            runtime: false,
            allow_remainder: false,
            unroll_remainder: false,
            allow_expensive_trip_count: false,
            force: false,
            upper_bound: false,
            max_iterations_count_to_analyze: 0,
            unroll_and_jam: false,
            unroll_and_jam_inner_loop_threshold: 0,
            trip_source: TripSource::Pin,
        };
        Counts(Basic).get_unrolling_preferences_for(&LoopShape { has_calls: true, ..LoopShape::default() }, &mut up);
        assert_eq!(up.max_count, 7);
    }
}

#[cfg(test)]
mod size_model_tests {
    use super::*;

    /// A table whose every number differs: a displacement read from the wrong
    /// field, or a literal left behind, shows as the wrong value.
    const DISTINCT: LsrSizeModel = LsrSizeModel {
        disp_global: OpCost::bytes(40),
        disp_frame: OpCost::bytes(20),
        disp_short: OpCost::bytes(10),
        disp_long: OpCost::bytes(70),
        base_add: OpCost::bytes(5),
        step: |_, _| 6,
        constant_start: None,
        setup: OpCost::bytes(7),
        setup_cap: 2,
        derived_setup_free: false,
        size_only: false,
        exit_compare: |bits, _| bits,
    };

    /// Each displacement form is read from its own field; zero is free.
    #[test]
    fn a_displacement_is_priced_by_its_form_from_the_table() {
        let m = DISTINCT;
        assert_eq!(m.displacement(123, true, false), 40);
        assert_eq!(m.displacement(0, false, true), 20);
        assert_eq!(m.displacement(0, false, false), 0);
        assert_eq!(m.displacement(-128, false, false), 10);
        assert_eq!(m.displacement(128, false, false), 70);
    }

    /// x86's table is the numbers `lsr_use.rs` held as literals (0/1/4, 2 for a
    /// frame slot, 3 per add, step and setup, at most 4 setups): moving them
    /// into the table changes no x86 object.
    #[test]
    fn the_x86_table_is_the_numbers_lsr_held() {
        let m = LsrSizeModel::X86;
        assert_eq!((m.disp_global.bytes, m.disp_frame.bytes, m.disp_short.bytes, m.disp_long.bytes), (4, 2, 1, 4));
        assert_eq!((m.base_add.bytes, (m.step)(32, Some(1)), m.setup.bytes, m.setup_cap), (3, 3, 3, 4));
    }
}

#[cfg(test)]
mod intrinsic_cost_tests {
    use super::*;

    /// Every intrinsic but `memset.pattern` was INVALID on the generic profile:
    /// a loop holding `fmuladd`, `with.overflow` or `stacksave` had no size and
    /// the unroller kept it ("loop size not computed"). The pin prices each.
    #[test]
    fn a_default_intrinsic_has_the_pins_price() {
        let tti = Basic;
        let cost = |name: &str, ret, args: &[Ty], kind| tti.intrinsic_cost(name, ret, args, kind);
        let fmul = Cost::BASIC;
        assert_eq!(cost("llvm.fmuladd.f64", Some(Ty::Double), &[Ty::Double; 3], CostKind::CodeSize), fmul);
        let (i32s, size) = ([Ty::Int(32); 2], CostKind::CodeSize);
        // add + 2 compares + xor
        assert_eq!(cost("llvm.sadd.with.overflow.i32", None, &i32s, size), Cost::of(4));
        // add + compare
        assert_eq!(cost("llvm.uadd.with.overflow.i32", None, &i32s, size), Cost::of(2));
        assert_eq!(cost("llvm.stacksave.p0", Some(Ty::Pointer), &[], size), Cost::of(1));
        assert_eq!(cost("llvm.stacksave.p0", Some(Ty::Pointer), &[], CostKind::RecipThroughput), Cost::of(10));
        // the pin names a case for these: unpriced here, the caller expands
        // them (funnel_shift_cost)
        assert!(!cost("llvm.ctpop.i32", Some(Ty::Int(32)), &[Ty::Int(32)], size).valid);
        assert!(!cost("llvm.fshl.i8", Some(Ty::Int(8)), &[Ty::Int(8); 3], size).valid);
        assert!(cost("llvm.lifetime.start.p0", None, &[], size) == Cost::FREE);
    }
}
