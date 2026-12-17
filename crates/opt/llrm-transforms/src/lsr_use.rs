//! The uses and the price of LLVM's loop strength reduction: `LSRFixup`,
//! `LSRUse`, `Cost` and the addressing-mode checks they rate by
//! (LoopStrengthReduce.cpp at `d1106deb71cc`, l.1070-2130).
//!
//! # How it works
//! An `LsrUse` is one thing the loop computes (an address, a compare against
//! zero, a plain value) with the `Formula`s that could compute it. `Cost` rates
//! a formula against the registers already chosen for the other uses: registers
//! first, then add recurrences, IV multiplies, base adds, scale, immediates and
//! the setup in the preheader. The target answers what an address mode folds
//! (`Tti`).
//!
//! # Example
//! `p[i] = 0` in a loop is an address use with one fixup at offset 0; its
//! formula `{%p,+,4}` costs one register and one recurrence (1 instruction).
//!
//! # Runs
//! Nothing runs it yet: stage 2 of the translation of LSR (the old pass in
//! [`crate::lsr_pass`] is the pass that runs them).
//!
//! # Limits
//! DEVIATE LU1: `Cost::rate_formula` adds the target's `scaled_index_insns`
//! (m16: the `lea` that forms the scaled register, and the prefixed form's
//! own cost) to `Insns` once for each scaled register (an `Address` formula
//! with scale above 1), beyond the pin. The pin has no real-mode model: its x86
//! prices a scaled address as part of the address form, and `ScaleCost` is the
//! last key of the comparison, so a scaled index always beat a pointer
//! induction variable (m16 listed `lea bx,[ecx+ecx]` for one array) or lost to
//! six of them (particle's six far arrays, which the narrowing then left only
//! the pointer forms of). 0 elsewhere, so the pin's rule. Owner
//! laa-runtime-checks-loadelim; exit: when the target description prices the
//! prefixed `lea` itself or the pin gains a real-mode model; reviewed
//! 2026-11-30.
//!
//! Known row of LU1: QCport `d_faces.c` -Os, `_clip_w` (six near float arrays
//! on one index, an x87 loop) is 6262 B against main's 6208. The model rates
//! the scaled solution at 10 instructions (9 registers, 2 recurrences) and the
//! pointer recurrences at 13 (9 registers, 9 recurrences), so it keeps the
//! scaled index, whose bases then reload from the frame; particle's `ADVANCE`
//! (six far arrays) wins by 3 more instructions at the same charge. Neither a
//! segment register class (the bases are near), an address-register budget
//! (both forms need the same) nor sparing each use's cheapest formula in the
//! narrowing (tried: the pointer form was kept and still lost) separates the
//! two; only a tuned charge (7 to 8) does, which is not derived. Owner
//! laa-runtime-checks-loadelim; exit: a fill cost for near pointer bases past
//! the four addressing registers; reviewed 2026-11-30.
//!
//! Its -O2 cost is measured, not counted statically (static counts said
//! smaller): QCport's 61-frame BENCH run in the dosrun emulator, every object
//! main's but `d_faces.obj` (the DFACES-DYN harness: build.py, run.py).
//! Executed instructions: main 485,835,518; parity +2,383,382 (+0.49%); head
//! +2,816,018 (+0.58%), so this charge adds +432,636 (+0.09%). The parity loss
//! is row DFACES-DYN-1, not LU1's.
//!
//! DEVIATE: the target hooks have no access type or address space on the
//! legality call, and no per-instruction query (`LSRWithInstrQueries`); x86 has
//! neither. `getPreferredAddressingMode` is none on x86; the post-indexed
//! branch of `RateRegister` is ported (m68k prefers it), the pre-indexed one
//! is not, nor are the post-indexed sites in the other LSR modules. A
//! scalable `Immediate` does not exist (see [`crate::lsr_formula`]).

use llrm_analysis::scev::expr::{Scev, Ty, Type, Use as ScevUse};
use llrm_analysis::scev::{Cx, ScalarEvolution};
use llrm_mir::context::{ConstantKind, signed};
use llrm_mir::module::{BlockId, InstId, Operand, ValueDef};
use llrm_mir::opcode::{CastOp, Opcode};
use llrm_mir::tti::{AddressingMode, Cost as TtiCost, LsrBytes, LsrCost, Tti};
use llrm_mir::valuetracking::pattern::{phi_incoming, result_of};
use llrm_support::hash::{HashSet, IndexSet};

use crate::cold_chrec::expands_cold_outer_chrec;
use crate::lsr_formula::{Formula, Immediate, MemAccessTy, RegBits, RegUseTracker, Symbol};

/// `SetupCostDepthLimit`.
const SETUP_COST_DEPTH_LIMIT: u32 = 7;

/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/LoopStrengthReduce.cpp#L1324
/// `LSRUse::KindType`: what kinds of scaled and immediate operands a use takes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Kind {
    /// A normal use, with no folding.
    Basic,
    /// A basic use allowing -1 scales.
    Special,
    /// An address use: folding as the target allows.
    Address,
    /// An equality icmp with both operands folded into one.
    ICmpZero,
}

/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/LoopStrengthReduce.cpp#L1293
/// An operand of an instruction that is to be replaced with some equivalent,
/// possibly strength-reduced, value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fixup {
    /// The instruction that is updated.
    pub user: InstId,
    /// The operand of `user` that is replaced; every instance is.
    pub operand: Operand,
    /// The loops (by header) whose induction variable's post-incremented value
    /// the user takes; empty for the pre-incremented one.
    pub post_inc_loops: Vec<BlockId>,
    /// A constant added to the use's expression, so fixups with different
    /// offsets (an unrolled loop) share one use.
    pub offset: Immediate,
}

impl Fixup {
    pub fn new(
        user: InstId,
        operand: Operand,
    ) -> Self {
        Self { user, operand, post_inc_loops: Vec::new(), offset: Immediate::ZERO }
    }

    /// `LSRFixup::isUseFullyOutsideLoop`: whether the fixup always uses its
    /// value outside the loop of header `l`.
    pub fn is_use_fully_outside_loop(
        &self,
        cx: &Cx,
        l: BlockId,
    ) -> bool {
        let Some(lp) = cx.loops.get_loop_for(l) else { return true };
        let user = cx.function.instruction(self.user);
        // A phi uses its value in its incoming blocks.
        if user.opcode == Opcode::Phi {
            return !phi_incoming(user).any(|(value, from)| value == self.operand && lp.contains(from));
        }
        !lp.contains_instruction(cx.function, self.user)
    }
}

/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/LoopStrengthReduce.cpp#L1324
/// What LSR keeps for each use: its kind and fixups, and the formulae that
/// could satisfy it.
#[derive(Clone, Debug)]
pub struct Use {
    uniquifier: HashSet<Vec<Scev>>,
    pub kind: Kind,
    pub access_ty: MemAccessTy,
    pub fixups: Vec<Fixup>,
    /// The least and greatest offsets of the fixups.
    pub min_offset: Immediate,
    pub max_offset: Immediate,
    /// Whether all fixups are outside the loop.
    pub all_fixups_outside_loop: bool,
    /// Whether all fixups run on every path to the latch.
    pub all_fixups_unconditional: bool,
    /// The use has the one formula that first matched: some SCEVs cannot be
    /// expanded again, and their registers are still counted.
    pub rigid_formula: bool,
    /// An address use whose recurrence the loop's exit test can be moved to
    /// once the counter it reads dies (`Collection::exit_follows`).
    pub exit_follows: bool,
    pub formulae: Vec<Formula>,
    /// The registers of all the formulae, first inserted first.
    pub regs: IndexSet<Scev>,
}

impl Use {
    pub fn new(
        kind: Kind,
        access_ty: MemAccessTy,
    ) -> Self {
        Self {
            uniquifier: HashSet::default(),
            kind,
            access_ty,
            fixups: Vec::new(),
            min_offset: Immediate::FIXED_MAX,
            max_offset: Immediate::FIXED_MIN,
            all_fixups_outside_loop: true,
            all_fixups_unconditional: true,
            rigid_formula: false,
            exit_follows: false,
            formulae: Vec::new(),
            regs: IndexSet::default(),
        }
    }

    /// `pushFixup`: the fixup, with the offsets widened to it.
    pub fn push_fixup(
        &mut self,
        fixup: Fixup,
    ) {
        if fixup.offset > self.max_offset {
            self.max_offset = fixup.offset;
        }
        if fixup.offset < self.min_offset {
            self.min_offset = fixup.offset;
        }
        self.fixups.push(fixup);
    }

    /// The registers of `f`, sorted: what makes two formulae the same.
    fn key(f: &Formula) -> Vec<Scev> {
        let mut key = f.base_regs.clone();
        key.extend(f.scaled_reg);
        key.sort_unstable();
        key
    }

    /// `HasFormulaWithSameRegs`.
    pub fn has_formula_with_same_regs(
        &self,
        f: &Formula,
    ) -> bool {
        self.uniquifier.contains(&Self::key(f))
    }

    /// `getNotSelectedProbability`: the share of formulae without `reg`.
    pub fn not_selected_probability(
        &self,
        reg: Scev,
    ) -> f32 {
        let with = self.formulae.iter().filter(|f| f.references_reg(reg)).count();
        (self.formulae.len() - with) as f32 / self.formulae.len() as f32
    }

    /// `InsertFormula`: adds `f` unless it is there already (or the use is
    /// rigid and has one); whether it did. `f` must be canonical.
    pub fn insert_formula(
        &mut self,
        se: &ScalarEvolution,
        f: &Formula,
        l: BlockId,
    ) -> bool {
        debug_assert!(f.is_canonical(se, l), "Invalid canonical representation");
        if !self.formulae.is_empty() && self.rigid_formula {
            return false;
        }
        if !self.uniquifier.insert(Self::key(f)) {
            return false;
        }
        // A register holding zero is not profitable.
        debug_assert!(f.scaled_reg.is_none_or(|reg| !se.match_zero(reg)), "Zero allocated in a scaled register!");
        debug_assert!(f.base_regs.iter().all(|&reg| !se.match_zero(reg)), "Zero allocated in a base register!");
        self.formulae.push(f.clone());
        self.regs.extend(f.base_regs.iter().copied());
        self.regs.extend(f.scaled_reg);
        true
    }

    /// `DeleteFormula`: the last formula takes the place of the one at `at`.
    pub fn delete_formula(
        &mut self,
        at: usize,
    ) {
        self.formulae.swap_remove(at);
    }

    /// `RecomputeRegs`: the registers of the formulae that are left, and the
    /// tracker told of those no longer used by use `lu_idx`.
    pub fn recompute_regs(
        &mut self,
        lu_idx: usize,
        reg_uses: &mut RegUseTracker,
    ) {
        let old = std::mem::take(&mut self.regs);
        for f in &self.formulae {
            self.regs.extend(f.scaled_reg);
            self.regs.extend(f.base_regs.iter().copied());
        }
        for reg in old {
            if !self.regs.contains(&reg) {
                reg_uses.drop_register(reg, lu_idx);
            }
        }
    }
}

// ---- addressing modes ----

/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/LoopStrengthReduce.cpp#L1851
/// `isAMCompletelyFolded`: whether the target folds `base_gv + base_offset +
/// base_reg + scale * index` into a use of `kind`.
pub fn is_am_completely_folded_at(
    tti: &dyn Tti,
    kind: Kind,
    access: MemAccessTy,
    base_gv: bool,
    base_offset: Immediate,
    has_base_reg: bool,
    scale: i64,
    bits: RegBits,
) -> bool {
    match kind {
        Kind::Address => tti.is_legal_addressing_mode_typed(
            access.addr_space,
            access.bytes,
            base_gv,
            base_offset.0,
            has_base_reg,
            scale,
            bits.base,
            bits.scaled,
        ),
        Kind::ICmpZero => {
            // There is no hook for folding a global into a compare.
            if base_gv {
                return false;
            }
            // A compare has two operands: no more than two non-trivial parts.
            if scale != 0 && has_base_reg && base_offset.is_non_zero() {
                return false;
            }
            // Only no scale or -1: the scaled register goes to the other side.
            if scale != 0 && scale != -1 {
                return false;
            }
            if base_offset.is_non_zero() {
                // `BaseReg + Off` is `cmp BaseReg, -Off`; `-1*ScaleReg + Off`
                // is `cmp ScaleReg, Off`.
                let immediate = if scale == 0 { base_offset.0.wrapping_neg() } else { base_offset.0 };
                return tti.is_legal_icmp_immediate(immediate);
            }
            // `BaseReg + -1*ScaleReg` is `cmp BaseReg, ScaleReg`.
            true
        }
        Kind::Basic => !base_gv && scale == 0 && base_offset.is_zero(),
        Kind::Special => !base_gv && (scale == 0 || scale == -1) && base_offset.is_zero(),
    }
}

/// The same for every offset from `min_offset` to `max_offset` added to
/// `base_offset`.
#[allow(clippy::too_many_arguments)]
pub fn is_am_completely_folded_between(
    tti: &dyn Tti,
    min_offset: Immediate,
    max_offset: Immediate,
    kind: Kind,
    access: MemAccessTy,
    base_gv: bool,
    base_offset: Immediate,
    has_base_reg: bool,
    scale: i64,
    bits: RegBits,
) -> bool {
    // Check for overflow.
    let (base, min, max) = (base_offset.0, min_offset.0, max_offset.0);
    let low = base.wrapping_add(min);
    if (low > base) != (min > 0) {
        return false;
    }
    let high = base.wrapping_add(max);
    if (high > base) != (max > 0) {
        return false;
    }
    is_am_completely_folded_at(tti, kind, access, base_gv, Immediate(low), has_base_reg, scale, bits)
        && is_am_completely_folded_at(tti, kind, access, base_gv, Immediate(high), has_base_reg, scale, bits)
}

/// `isAMCompletelyFolded(TTI, MinOffset, MaxOffset, Kind, AccessTy, F, L)`.
pub fn is_am_completely_folded_formula(
    tti: &dyn Tti,
    se: &ScalarEvolution,
    min_offset: Immediate,
    max_offset: Immediate,
    kind: Kind,
    access: MemAccessTy,
    f: &Formula,
    l: BlockId,
) -> bool {
    // Either a canonical formula or a scale is right; a non-canonical one with
    // no scale is not.
    debug_assert!(f.is_canonical(se, l) || f.scale != 0);
    let Some(mode) = f.mode_in(se) else { return false };
    is_am_completely_folded_between(
        tti,
        min_offset,
        max_offset,
        kind,
        access,
        mode.global,
        f.base_offset,
        mode.has_base_reg,
        mode.scale,
        mode.bits,
    )
}

/// `isAMCompletelyFolded(TTI, LU, F)`: whether `lu` accommodates what `f`
/// defines, up to one base, one scaled register and an offset. A formula with
/// more base registers or an unfolded offset still costs more than this says.
pub fn is_am_completely_folded(
    tti: &dyn Tti,
    se: &ScalarEvolution,
    lu: &Use,
    f: &Formula,
) -> bool {
    let Some(mode) = f.mode_in(se) else { return false };
    is_am_completely_folded_between(
        tti,
        lu.min_offset,
        lu.max_offset,
        lu.kind,
        lu.access_ty,
        mode.global,
        f.base_offset,
        mode.has_base_reg,
        mode.scale,
        mode.bits,
    )
}

/// `isLegalUse`: whether the formula can be expanded: it folds, or its
/// registers sum into one base register.
#[allow(clippy::too_many_arguments)]
pub fn is_legal_use(
    tti: &dyn Tti,
    min_offset: Immediate,
    max_offset: Immediate,
    kind: Kind,
    access: MemAccessTy,
    base_gv: bool,
    base_offset: Immediate,
    has_base_reg: bool,
    scale: i64,
    bits: RegBits,
) -> bool {
    is_am_completely_folded_between(
        tti,
        min_offset,
        max_offset,
        kind,
        access,
        base_gv,
        base_offset,
        has_base_reg,
        scale,
        bits,
    ) || (scale == 1
        && is_am_completely_folded_between(
            tti,
            min_offset,
            max_offset,
            kind,
            access,
            base_gv,
            base_offset,
            true,
            0,
            RegBits::default(),
        ))
}

/// `isLegalUse(TTI, MinOffset, MaxOffset, Kind, AccessTy, F)`.
pub fn is_legal_use_formula(
    tti: &dyn Tti,
    se: &ScalarEvolution,
    min_offset: Immediate,
    max_offset: Immediate,
    kind: Kind,
    access: MemAccessTy,
    f: &Formula,
) -> bool {
    let Some(mode) = f.mode_in(se) else { return false };
    is_legal_use(
        tti,
        min_offset,
        max_offset,
        kind,
        access,
        mode.global,
        f.base_offset,
        mode.has_base_reg,
        mode.scale,
        mode.bits,
    )
}

/// `isLegalAddImmediate`.
pub fn is_legal_add_immediate(
    tti: &dyn Tti,
    offset: Immediate,
) -> bool {
    tti.is_legal_add_immediate(offset.0)
}

/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/LoopStrengthReduce.cpp#L1979
/// `getScalingFactorCost`: what the scale of `f` costs `lu`.
pub fn scaling_factor_cost(
    tti: &dyn Tti,
    se: &ScalarEvolution,
    lu: &Use,
    f: &Formula,
    l: BlockId,
) -> TtiCost {
    if f.scale == 0 {
        return TtiCost::FREE;
    }
    // Not completely folded: an extra cost only for a scale other than 1.
    if !is_am_completely_folded_formula(tti, se, lu.min_offset, lu.max_offset, lu.kind, lu.access_ty, f, l) {
        return TtiCost::of(i64::from(f.scale != 1));
    }
    match lu.kind {
        Kind::Address => {
            // The price at both ends of the offsets.
            // Folded above, so the formula has a mode.
            let mode = f.mode_in(se).expect("a folded formula has a mode");
            let at = |offset: Immediate| {
                let offset = f.base_offset.add_unsigned(offset).0;
                let cost =
                    tti.scaling_factor_cost_at(lu.access_ty.bytes, mode.global, offset, mode.has_base_reg, mode.scale);
                // llvm-mos's `getScalingFactorCost` reads the widths too: a
                // mode legal for them is free, not invalid.
                if !cost.valid
                    && tti.is_legal_addressing_mode_typed(
                        lu.access_ty.addr_space,
                        lu.access_ty.bytes,
                        mode.global,
                        offset,
                        mode.has_base_reg,
                        mode.scale,
                        mode.bits.base,
                        mode.bits.scaled,
                    )
                {
                    return TtiCost::FREE;
                }
                cost
            };
            let (min, max) = (at(lu.min_offset), at(lu.max_offset));
            assert!(min.valid && max.valid, "Legal addressing mode has an illegal cost!");
            TtiCost::of(min.value.max(max.value))
        }
        // Completely folded into the instruction.
        Kind::ICmpZero | Kind::Basic | Kind::Special => TtiCost::FREE,
    }
}

// ---- cost ----

/// What `Cost` rates against: the analyses, the target and the loop.
pub struct Rating<'a, 'b> {
    pub se: &'a mut ScalarEvolution,
    pub cx: &'a Cx<'b>,
    pub tti: &'a dyn Tti,
    /// The header of the loop.
    pub l: BlockId,
    /// `TTI.isHardwareLoopProfitable`: a counted-down loop's recurrence is
    /// folded into the loop instruction.
    pub hardware_loop_profitable: bool,
    /// The formulae rated are the loop as it stands: its values exist, and
    /// nothing is expanded (DEVIATE LU5 charges only an expansion).
    pub as_written: bool,
    /// Registers held across the loop by values LSR does not manage.
    pub other_register_units: u32,
    /// The compile is for size.
    pub size: bool,
    /// The bytes of the code a formula leaves are counted (-Os, and -O1 where
    /// bytes outrank clocks), which `size` alone did.
    pub bytes_counted: bool,
    /// The loop calls, and the target's call takes every register (LU13).
    pub across_call: bool,
    /// `AMK`: the indexed addressing this loop favors.
    pub amk: AddressingMode,
}

/// The index and scale of `address` as written: a `gep` of one variable index.
fn written_scaled_index(
    cx: &Cx,
    address: Operand,
) -> Option<(Operand, i64)> {
    let Operand::Value(value) = address else { return None };
    let ValueDef::Instruction(gep) = cx.function.value(value).def else { return None };
    let instruction = cx.function.instruction(gep);
    let Opcode::GetElementPtr { source } = instruction.opcode else { return None };
    let known: Vec<Option<i128>> = instruction.operands[1..]
        .iter()
        .map(|&one| {
            let Operand::Constant(id) = one else { return None };
            let constant = cx.context.get(id);
            match constant.kind {
                ConstantKind::Int(bits) => Some(signed(bits, cx.context.types.int_bits(constant.ty)?)),
                _ => None,
            }
        })
        .collect();
    let (_, variable) = cx.layout.collect_offset(&cx.context.types, source, &known);
    let &[(at, scale)] = &variable[..] else { return None };
    Some((instruction.operands[1 + at], i64::try_from(scale).ok()?))
}

/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/LoopStrengthReduce.cpp#L1232
/// Measures and compares candidate formulae.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Cost {
    pub c: LsrCost,
    /// The registers rated scaled so far, with their scale: the target's
    /// `scaled_index_insns` is paid once for each (DEVIATE LU1).
    scaled: Vec<(Scev, i64)>,
    /// The registers rated so far as part of an address (DEVIATE LU8).
    pub(crate) addressed: Vec<Scev>,
    /// The base registers, offset and access size of each address rated so
    /// far, for the pairs of LSR-POSTINC-PAIR.
    walked: Vec<(Vec<Scev>, i64, i64)>,
    /// Rated for size (set by `rate_formula`).
    pub(crate) size: bool,
    /// DEVIATE LU32: the phis the formulae's starts add to outer loops.
    pub(crate) outer_phis: u32,
    /// DEVIATE LG3: the bytes of the setup and exit-test code, for a target
    /// that gives a byte model (`Tti::lsr_bytes`); 0 elsewhere.
    pub bytes: u32,
    /// DEVIATE LSR-SIZE: x86 bytes of the displacements, adds and setup the
    /// formulae need, where the target sizes by `Tti::lsr_size_model`.
    pub size_bytes: u32,
    /// DEVIATE LSR-TIE: the recurrences rated that step by a register, not a
    /// constant.
    pub(crate) variable_steps: u32,
}

/// DEVIATE LSR-POSTINC-PAIR: the two a pointer's accesses cost more when they
/// are exactly an adjacent pair with the lower one before the pointer.
fn pair_walk_penalty(
    walked: &[(Vec<Scev>, i64, i64)],
    base: &[Scev],
) -> u32 {
    let mut same = walked.iter().filter(|(regs, _, _)| regs == base);
    match (same.next(), same.next(), same.next()) {
        (Some(&(_, a, size)), Some(&(_, b, other)), None) if size == other => {
            let (low, high) = (a.min(b), a.max(b));
            if low < 0 && high == low + size { 2 } else { 0 }
        }
        _ => 0,
    }
}

impl Cost {
    pub fn new() -> Self {
        Self::default()
    }

    /// `Lose`: every metric at its greatest.
    pub fn lose(&mut self) {
        self.c = LsrCost {
            insns: u32::MAX,
            num_regs: u32::MAX,
            add_rec_cost: u32::MAX,
            wide_steps: u32::MAX,
            num_iv_muls: u32::MAX,
            written_work: u32::MAX,
            num_base_adds: u32::MAX,
            imm_cost: u32::MAX,
            setup_cost: u32::MAX,
            scale_cost: u32::MAX,
            spills: u32::MAX,
        };
    }

    pub fn is_loser(&self) -> bool {
        self.c.num_regs == u32::MAX
    }

    /// `isLess`: the target's order. The pin ranks by instructions first only
    /// when `-lsr-insns-cost` is on the command line
    /// (`getNumOccurrences() > 0`), which nothing here passes; x86 puts them
    /// first in its own `isLSRCostLess`, AArch64 second.
    pub fn is_less(
        &self,
        tti: &dyn Tti,
        other: &Cost,
    ) -> bool {
        // DEVIATE LU8: where the address forms name fewer registers than the
        // target has (m16: bx, si, di), a solution that fits them beats one
        // that does not, whatever the model counts: the registers past the
        // class are reloaded every trip. Between two that both fit, or both
        // overflow, the target's order stands.
        // The reloads an overflow costs are about two instructions a trip: a
        // fitting solution that spends more than that on other instructions
        // (the bases computed into non-address registers) does not win.
        let (mine, theirs) = (self.overflows(tti), other.overflows(tti));
        if mine != theirs {
            let (fits, over) = if mine { (&other.c, &self.c) } else { (&self.c, &other.c) };
            // For size the reloads fold into memory operands and cost bytes
            // only, while every extra instruction costs its own (DEVIATE LU8).
            let spare = if self.size || other.size { 0 } else { 2 };
            if fits.insns <= over.insns.saturating_add(spare) {
                return theirs;
            }
        }
        // DEVIATE LSR-SIZE: sized for bytes, the bytes of the displacements,
        // adds and setup come before the cost of the recurrences, the
        // instructions and registers staying first. Where addresses take a
        // class smaller than the register file (real mode: bx, bp, si, di),
        // the registers an address holds come next: LLVM's `NumRegs` comes
        // before the rest in `isLess`, and an address register is the scarcer
        // one there (DEVIATE LU8).
        if (self.size || other.size) && tti.lsr_size_model().is_some() {
            let restricted = tti.address_registers() < tti.number_of_gpr_registers();
            let key = |x: &Cost| {
                let c = &x.c;
                (
                    c.insns,
                    c.num_regs,
                    if restricted { x.addressed.len() } else { 0 },
                    x.size_bytes,
                    c.add_rec_cost,
                    c.num_iv_muls,
                    c.num_base_adds,
                    c.scale_cost,
                    c.imm_cost,
                    c.setup_cost,
                )
            };
            return key(self) < key(other);
        }
        tti.is_lsr_cost_less(&self.c, &other.c)
    }

    /// Whether the address registers rated exceed the target's address class.
    fn overflows(
        &self,
        tti: &dyn Tti,
    ) -> bool {
        let class = tti.address_registers();
        class < tti.number_of_gpr_registers() && self.addressed.len() > class as usize && !self.is_loser()
    }

    /// `RateFormula`: the cost of `f` for `lu`, `regs` the registers already
    /// chosen. A formula that names a register of `visited` or of `losers` is
    /// a loser.
    pub fn rate_formula(
        &mut self,
        r: &mut Rating,
        f: &Formula,
        regs: &mut HashSet<Scev>,
        visited: &HashSet<Scev>,
        lu: &Use,
        mut losers: Option<&mut HashSet<Scev>>,
    ) {
        self.size = r.size;
        if self.is_loser() {
            return;
        }
        debug_assert!(f.is_canonical(r.se, r.l), "Cost is accurate only for canonical formula");
        let (prev_add_rec, prev_regs, prev_base_adds) = (self.c.add_rec_cost, self.c.num_regs, self.c.num_base_adds);
        let bytes_model = r.tti.lsr_bytes();
        for reg in f.scaled_reg.into_iter().chain(f.base_regs.iter().copied()) {
            if visited.contains(&reg) {
                self.lose();
                return;
            }
            self.rate_primary_register(r, f, reg, regs, lu, losers.as_deref_mut());
            if self.is_loser() {
                return;
            }
        }

        // DEVIATE LU8: tally the registers the address forms hold, for
        // `overflows`.
        if lu.kind == Kind::Address {
            for reg in f.scaled_reg.into_iter().chain(f.base_regs.iter().copied()) {
                // A constant or a global folds into the displacement; a far
                // pointer cast from a segment alone has no offset to hold.
                if !holds_no_offset(r, reg) && !self.addressed.contains(&reg) {
                    self.addressed.push(reg);
                }
            }
        }

        // The unfolded adds inside the loop.
        // DEVIATE LU12: the pin counts the adds of a use whose fixups all lie
        // outside the loop as if they ran every trip; they run once. Where the
        // target says so, they do not weigh against the formulae that share
        // the loop's counter (z80 find: an exit value `i` taken from a second
        // counter beat `base + i` and a `dec` after the loop). Off for x86: a
        // short loop entered often (m16 fib, frames) pays the once-run adds
        // on every entry.
        let inside = !(lu.all_fixups_outside_loop && r.tti.lsr_exit_use_adds_run_once());
        let parts = f.num_regs();
        if parts > 1 && inside {
            // Not the base and a possible second register, if the target folds
            // two.
            let folded = f.scale != 0 && is_am_completely_folded(r.tti, r.se, lu, f);
            self.c.num_base_adds += (parts - (1 + usize::from(folded))) as u32;
        }
        // DEVIATE LU2 (owner x86-m32, exit 2027-01-31): the offset beside two
        // registers is the displacement of the `lea` that adds them, when the
        // form is a legal address for the target; only a Basic or ICmpZero use
        // pays an add for it. Which targets and levels is the hook's: x86-32
        // at -Os, and real mode (x86-m16's).
        let absorbed = f.unfolded_offset.is_non_zero()
            && lu.kind != Kind::Address
            && parts >= 2
            && r.tti.address_form_adds_offsets(narrowest_bits(r, lu, f), r.size)
            && r.tti.is_legal_addressing_mode(f.has_global(), f.unfolded_offset.0, true, f.scale);
        // DEVIATE LU16: where the target says so, the unfolded offset of an
        // address use that the target takes beside its one base register
        // (no scale) is the address's own immediate once the offset is folded
        // after this pass: no add.
        let absorbed = absorbed
            || (f.unfolded_offset.is_non_zero()
                && lu.kind == Kind::Address
                && f.scale == 0
                && r.tti.unfolded_address_offsets_fold()
                && r.tti.is_legal_addressing_mode(f.has_global(), f.unfolded_offset.0, true, 0));
        if !absorbed && inside {
            self.c.num_base_adds += u32::from(f.unfolded_offset.is_non_zero());
        }

        if let Some(m) = bytes_model {
            let constant = |v: i64| m.constant + leb_len(v);
            if !absorbed && inside && f.unfolded_offset.is_non_zero() {
                self.bytes += constant(f.unfolded_offset.0) + m.op;
            }
            if lu.kind == Kind::ICmpZero && !f.has_zero_end() {
                self.bytes += constant(f.base_offset.0) + m.op;
            }
            if lu.kind == Kind::Address {
                for fixup in &lu.fixups {
                    let offset = fixup.offset.add_unsigned(f.base_offset);
                    if offset.is_non_zero() {
                        self.bytes += leb_len(offset.0);
                    }
                }
            }
        }

        if r.bytes_counted
            && let Some(m) = r.tti.lsr_size_model()
        {
            if lu.kind == Kind::Address {
                for fixup in &lu.fixups {
                    let offset = fixup.offset.add_unsigned(f.base_offset).0;
                    self.size_bytes +=
                        m.displacement(offset, f.has_global(), matches!(f.symbol, Some(Symbol::Frame(_))));
                }
            }
            // An add or lea for each register not folded, and its immediate.
            self.size_bytes += m.base_add.bytes * (self.c.num_base_adds - prev_base_adds);
            // The exit test's `cmp` unless the counter ends at zero.
            if lu.kind == Kind::ICmpZero && !f.has_zero_end() {
                let immediate = f.base_regs.len() == 1 && f.scaled_reg.is_none();
                let immediate = immediate.then_some(f.base_offset.0);
                self.size_bytes += (m.exit_compare)(narrowest_bits(r, lu, f), immediate);
            }
        }

        // Scaling amounts that are not free.
        self.c.scale_cost += scaling_factor_cost(r.tti, r.se, lu, f, r.l).value as u32;
        // DEVIATE LU1: a scaled index is an instruction the backend forms once
        // and every use of the register shares.
        let scaled_insns = r.tti.scaled_index_insns();
        if scaled_insns > 0 && lu.kind == Kind::Address && f.scale > 1 {
            if let Some(reg) = f.scaled_reg {
                if !self.scaled.contains(&(reg, f.scale)) {
                    self.scaled.push((reg, f.scale));
                    self.c.insns += scaled_insns;
                }
            }
        }
        // DEVIATE LU1: so does the loop as written, whose address scales an
        // index the access cannot hold, where a pointer can take the exit
        // test and the counter dies: the formula rates it one register. Not
        // where bytes count, as LU1b.
        if scaled_insns > 0 && !r.bytes_counted && r.as_written && lu.exit_follows {
            for fixup in &lu.fixups {
                if let Some((index, scale)) = written_scaled_index(r.cx, fixup.operand)
                    && !r.tti.scale_folds(scale)
                {
                    let reg = r.se.get_scev(r.cx, index);
                    if !self.scaled.contains(&(reg, scale)) {
                        self.scaled.push((reg, scale));
                        self.c.insns += scaled_insns;
                    }
                }
            }
        }

        // The non-zero immediates.
        for fixup in &lu.fixups {
            let offset = fixup.offset.add_unsigned(f.base_offset);
            if f.has_global() {
                // Symbolic values are rated conservatively.
                self.c.imm_cost += 64;
            } else if offset.is_non_zero() && !(lu.kind == Kind::ICmpZero && r.tti.lsr_exit_compare_immediate_is_free())
            {
                let bits = 65 - (offset.0 ^ (offset.0 >> 63)).leading_zeros();
                self.c.imm_cost += bits;
            }
            // DEVIATE LSR-POSTINC-PAIR arm64 2027-01-14 (as in tti.rs): a
            // walked pointer's writeback folds into the first access of an
            // adjacent pair (`ldp [p], #n`), so the walk starts there: a pair
            // that is all a pointer reaches, its lower access before the
            // pointer (a negative offset), costs two more; a third access
            // takes the bump alone from the last, as the pin starts it. The
            // pin's two's complement width rates `-4` cheaper than `4` and
            // starts every walk at the last access.
            if lu.kind == Kind::Address
                && r.amk.has_post_indexed()
                && r.tti.lsr_pair_first_walk()
                && !f.has_global()
                && f.scaled_reg.is_none()
            {
                let size = lu.access_ty.bytes as i64;
                // Only a 4-, 8- or 16-byte access has a pair form (`ldp`).
                if matches!(size, 4 | 8 | 16) {
                    let before = pair_walk_penalty(&self.walked, &f.base_regs);
                    self.walked.push((f.base_regs.clone(), offset.0, size));
                    let after = pair_walk_penalty(&self.walked, &f.base_regs);
                    self.c.imm_cost = (self.c.imm_cost + after).saturating_sub(before);
                }
            }
            // The target may not support this offset for this instruction.
            if lu.kind == Kind::Address
                && inside
                && offset.is_non_zero()
                && !f.mode_in(r.se).is_some_and(|mode| {
                    is_am_completely_folded_at(
                        r.tti,
                        Kind::Address,
                        lu.access_ty,
                        mode.global,
                        offset,
                        mode.has_base_reg,
                        mode.scale,
                        mode.bits,
                    )
                })
            {
                self.c.num_base_adds += 1;
            }
        }

        // Every register past the target's, less one, is another instruction
        // (a fill).
        // DEVIATE LU3c: the pin keeps one register back for what it does not
        // count; where the target says LU3b's live count is exact it is not
        // taken twice.
        let reserve = if r.other_register_units == 0 { 1 } else { r.tti.lsr_reserved_registers() };
        let target_regs = (r.tti.number_of_gpr_registers() - reserve).saturating_sub(r.other_register_units);
        if self.c.num_regs > target_regs {
            // Already past: only the newly added registers add instructions.
            if prev_regs > target_regs {
                self.c.insns += self.c.num_regs - prev_regs;
            } else {
                self.c.insns += self.c.num_regs - target_regs;
            }
        }

        // An ICmpZero formula that does not end at 0 cannot be a plain add or
        // sub: the final value is compared, one more instruction unless the
        // target fuses the compare with its branch.
        if lu.kind == Kind::ICmpZero && !f.has_zero_end() && !r.tti.can_macro_fuse_cmp() {
            self.c.insns += 1;
        }
        // A counter that ends at zero pays the target's zero test.
        if lu.kind == Kind::ICmpZero && f.has_zero_end() {
            self.c.insns += r.tti.zero_test_cost();
        }
        // Each new addrec adds one instruction.
        self.c.insns += self.c.add_rec_cost - prev_add_rec;
        // The base adds are instructions for unfolded registers.
        if lu.kind != Kind::ICmpZero {
            self.c.insns += self.c.num_base_adds - prev_base_adds;
        }
        if let Some(m) = bytes_model {
            self.bytes += (self.c.num_base_adds - prev_base_adds) * (m.op + m.local_get);
        }
    }

    /// `RatePrimaryRegister`: rates `reg` once; a loser register is recorded.
    fn rate_primary_register(
        &mut self,
        r: &mut Rating,
        f: &Formula,
        reg: Scev,
        regs: &mut HashSet<Scev>,
        lu: &Use,
        losers: Option<&mut HashSet<Scev>>,
    ) {
        if losers.as_ref().is_some_and(|losers| losers.contains(&reg)) {
            self.lose();
            return;
        }
        if regs.insert(reg) {
            self.rate_register(r, f, reg, regs, lu);
            if let Some(losers) = losers
                && self.is_loser()
            {
                losers.insert(reg);
            }
        }
    }

    /// `RateRegister`: tallies what `reg` costs.
    fn rate_register(
        &mut self,
        r: &mut Rating,
        f: &Formula,
        reg: Scev,
        regs: &mut HashSet<Scev>,
        lu: &Use,
    ) {
        if let Some(header) = r.se.addrec_header(reg) {
            // An addrec of another loop is invariant in `l` (LSR handles
            // innermost loops only).
            if header != r.l {
                // One that exists as a phi is free (unless post-indexed
                // addressing is favored).
                if (is_existing_phi(r.se, r.cx, reg)
                    || r.tti.lsr_extension_of_phi_exists() && is_extension_of_existing_phi(r.se, r.cx, reg))
                    && !r.amk.has_post_indexed()
                {
                    return;
                }
                // A sibling's induction variable is not for this loop to add.
                let contains = cx_loop_contains(r.cx, header, r.l);
                if !contains {
                    self.lose();
                    return;
                }
                // DEVIATE COLD-CHREC: not one the loop that holds it steps on
                // every trip for an inner loop entered on some.
                if !r.as_written
                    && r.tti.avoids_cold_outer_addrec_expansion()
                    && expands_cold_outer_chrec(r.se, r.cx, reg, r.l)
                {
                    self.lose();
                    return;
                }
                self.c.num_regs += 1;
                return;
            }

            // llvm-mos `RateRegister`: a step of an illegal width is several
            // machine adds. Not translated: its `RateFormula` doubling of the
            // base adds: a word-wide table pointer kept beside a counter, the
            // loop one counter shorter without it (+42 B at -Os); the 6502
            // prices base adds by width itself.
            let reg_ty = r.se.type_of(reg);
            let mut loop_cost =
                if r.cx.layout.is_illegal_width(r.se.get_type_size_in_bits(r.cx, reg_ty)) { 2 } else { 1 };
            // A pointer that steps by a constant from an invariant start is a
            // post-indexed access's own increment: free where every fixup of
            // the use runs each trip.
            let ty = crate::lsr_generate::tti_ty(r.se.type_of(reg));
            if r.amk.has_post_indexed()
                && (r.tti.is_post_inc_load_legal(ty) || r.tti.is_post_inc_store_legal(ty))
                && let Some((start, step, _)) = r.se.match_affine_add_rec(reg)
                && let Some(step_bytes) = r.se.as_constant(step).map(|c| c.sext_value() as i64)
                && lu
                    .access_ty
                    .mem_ty
                    .and_then(|t| r.cx.context.types.int_bits(t))
                    .is_none_or(|bits| r.tti.is_post_inc_step_legal(i64::from(bits / 8), step_bytes))
                && r.se.as_constant(start).is_none()
                && r.se.is_loop_invariant(r.cx, start, Some(r.l))
                && lu.all_fixups_unconditional
            {
                loop_cost = 0;
            }
            // A loop that counts down to zero under a hardware loop folds its
            // addrec into the loop instruction.
            if lu.kind == Kind::ICmpZero && f.counts_down_to_zero(r.se) && r.hardware_loop_profitable {
                loop_cost = 0;
            }
            self.c.add_rec_cost += loop_cost;
            if loop_cost > 0 {
                self.c.wide_steps += r.tti.lsr_wide_step_cost(ty);
            }
            if loop_cost > 0 && !lu.all_fixups_unconditional && lu.kind == Kind::Address {
                self.c.add_rec_cost += r.tti.lsr_conditional_use_step_cost();
            }
            if loop_cost > 0
                && r.se.match_affine_add_rec(reg).is_some_and(|(_, step, _)| r.se.as_constant(step).is_none())
            {
                self.variable_steps += 1;
            }
            // DEVIATE LU32: a start that is a multi-level addrec of an outer
            // loop no phi carries is expanded there by a phi a level.
            if r.tti.lsr_outer_addrec_regs_per_level() && !r.as_written {
                let start = r.se.operands(reg)[0].scev;
                let phis = outer_addrec_phis(r.se, r.cx, start, r.l);
                self.outer_phis += phis;
                self.c.num_regs += phis;
            }
            // DEVIATE COLD-CHREC: nor a start that expands to such phis.
            if !r.as_written && r.tti.avoids_cold_outer_addrec_expansion() {
                let start = r.se.operands(reg)[0].scev;
                if expands_cold_outer_chrec(r.se, r.cx, start, r.l) {
                    self.lose();
                    return;
                }
            }
            // DEVIATE LU17: the loop as written forms an addrec that is no phi
            // by multiplying a counter; the target says what that costs.
            if r.as_written
                && !is_existing_phi(r.se, r.cx, reg)
                && let Some((_, step, _)) = r.se.match_affine_add_rec(reg)
                && let Some(c) = r.se.as_constant(step)
            {
                let bits = r.se.get_type_size_in_bits(r.cx, r.se.type_of(reg));
                self.c.num_iv_muls += r.tti.lsr_written_step_multiplies(c.sext_value() as i64, bits);
                self.c.written_work =
                    self.c.written_work.saturating_add(r.tti.lsr_written_step_work(c.sext_value() as i64, bits));
            }
            // DEVIATE LU23: `gep p, n` where only `n` is a phi forms the
            // pointer addrec by an add each trip it is used, not a recurrence
            // of its own: LSR's baseline counted it as one and so kept the
            // index and the add.
            if r.as_written
                && lu.kind == Kind::Address
                && lu.all_fixups_unconditional
                && r.tti.lsr_written_pointer_add_is_base_add()
                && !is_existing_phi(r.se, r.cx, reg)
                && r.se.type_of(reg).is_pointer()
                && let Some((start, _, _)) = r.se.match_affine_add_rec(reg)
                && r.se.as_constant(start).is_none()
            {
                self.c.add_rec_cost = self.c.add_rec_cost.saturating_sub(loop_cost);
                self.c.num_base_adds += 1;
            }
            // DEVIATE LU20: the loop as written keeps the bound of its exit
            // test next to the counter; the folded `{-bound,+,1}` counts one.
            if r.as_written
                && lu.kind == Kind::ICmpZero
                && r.tti.lsr_written_exit_bound_is_live()
                && let Some((start, _, _)) = r.se.match_affine_add_rec(reg)
                && r.se.as_constant(start).is_none()
                && r.se.is_loop_invariant(r.cx, start, Some(r.l))
            {
                self.c.num_regs += 1;
            }
            if loop_cost > 0
                && r.bytes_counted
                && let Some(m) = r.tti.lsr_size_model()
            {
                let bits = r.se.get_type_size_in_bits(r.cx, r.se.type_of(reg));
                let (start, step) = match r.se.match_affine_add_rec(reg) {
                    Some((start, step, _)) => (r.se.as_constant(start), r.se.as_constant(step)),
                    None => (None, None),
                };
                self.size_bytes += (m.step)(bits, step.map(|c| c.sext_value() as i64));
                if let (Some(start), Some(bytes)) = (start, m.constant_start) {
                    self.size_bytes += bytes(bits, start.sext_value() as i64);
                }
            }
            if loop_cost > 0
                && let Some(m) = r.tti.lsr_bytes()
            {
                // The step added each trip.
                let step = r.se.operands(reg)[1].scev;
                let step_bytes =
                    r.se.as_constant(step).map_or(m.local_get, |c| m.constant + leb_len(c.sext_value() as i64));
                self.bytes += m.local_get + step_bytes + m.op + m.local_set;
            }

            // DEVIATE LU5: a start that is a non-affine addrec of an enclosing
            // loop is expanded as an induction variable for each of its steps,
            // live through that loop.
            if r.tti.lsr_charges_outer_nonaffine_ivs() && !r.as_written {
                let start = r.se.operands(reg)[0].scev;
                if let Some(outer) = r.se.addrec_header(start).filter(|&h| h != r.l && cx_loop_contains(r.cx, h, r.l)) {
                    let _ = outer;
                    if !r.se.is_affine(start) {
                        self.c.num_regs += (r.se.operands(start).len() as u32).saturating_sub(1);
                    }
                }
            }

            // The step, if it needs a register of its own.
            let step = r.se.operands(reg)[1].scev;
            if !r.se.is_affine(reg) || r.se.as_constant(step).is_none() {
                if !regs.contains(&step) {
                    self.rate_register(r, f, step, regs, lu);
                    if self.is_loser() {
                        return;
                    }
                }
            }
        }
        // DEVIATE LU6: a stack slot alone under an address is its frame
        // register and a displacement, so it takes no register; the pin counts
        // it (x86 `isLegalAddressingMode` sees an alloca as a base register).
        if lu.kind == Kind::Address && f.base_regs.len() == 1 && r.tti.frame_address_is_free() && is_stack_slot(r, reg)
        {
            return;
        }
        // DEVIATE LU33: a global's address under an address is an immediate
        // loaded where it is used (`ld hl,#sym`), so as a base it holds no
        // register through the loop; the pin counts it one (x86 folds the
        // symbol into the access, so there it is no base register).
        if lu.kind == Kind::Address && r.tti.lsr_global_address_is_free() && is_global_address(r, reg) {
            return;
        }
        self.c.num_regs += 1;
        // DEVIATE LU13: kept across a call, a recurrence is reloaded and
        // stored every trip, an invariant reloaded.
        if r.across_call {
            self.c.spills += if r.se.addrec_header(reg) == Some(r.l) { 2 } else { 1 };
        }

        // Favor registers that need no setup in the preheader.
        let prev_setup = self.c.setup_cost;
        let (cx, tti) = (r.cx, r.tti);
        self.c.setup_cost += r.se.memoized_setup_cost(reg, |se| setup_cost(se, cx, tti, reg, SETUP_COST_DEPTH_LIMIT));
        // Even with the depth limit, the cost stays valid.
        self.c.setup_cost = self.c.setup_cost.min(1 << 16);
        if r.bytes_counted
            && let Some(m) = r.tti.lsr_size_model()
        {
            // A `mov` or `lea` of the register's start in the preheader; a
            // constant start the model prices by value is counted already.
            let priced_start = m.constant_start.is_some()
                && r.se.match_affine_add_rec(reg).is_some_and(|(start, _, _)| r.se.as_constant(start).is_some());
            // DEVIATE LSR-DERIVED (a target fact, off by default: m16 -Os grew
            // without it checked): not for an integer recurrence
            // the loop as written derives from its counter by one
            // instruction each trip (`i << 4`, `i - 192`): it is no
            // register stepped from a start, so there is nothing to
            // set up. The pin counts it a recurrence
            // like any other; a byte model prices the two apart.
            let derived = m.derived_setup_free
                && r.as_written
                && r.se.addrec_header(reg) == Some(r.l)
                && !r.se.type_of(reg).is_pointer()
                && r.se.match_affine_add_rec(reg).is_some_and(|(_, step, _)| r.se.as_constant(step).is_some())
                && !is_existing_phi(r.se, r.cx, reg);
            if !priced_start && !derived {
                self.size_bytes += m.setup.bytes * (self.c.setup_cost - prev_setup).min(m.setup_cap);
            }
        }
        if let Some(m) = r.tti.lsr_bytes() {
            // A local set in the preheader, and a constant for each
            // immediate the setup makes.
            self.bytes += m.local_set + setup_bytes(r.se, r.cx, &m, reg, SETUP_COST_DEPTH_LIMIT);
        }

        if r.se.scev_type(reg) == Type::Mul && r.se.has_computable_loop_evolution(r.cx, reg, Some(r.l)) {
            self.c.num_iv_muls += 1;
        }
    }
}

/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/LoopStrengthReduce.cpp#L3960
/// `mayUsePostIncMode`: `s` steps by a constant from a start invariant in the
/// loop, and the target has a post-indexed access of its type, for an integer
/// address use.
pub fn may_use_post_inc_mode(
    tti: &dyn Tti,
    se: &mut ScalarEvolution,
    cx: &Cx,
    lu: &Use,
    s: Scev,
    l: BlockId,
) -> bool {
    let access_bits = lu.access_ty.mem_ty.and_then(|ty| cx.context.types.int_bits(ty));
    let Some(access_bits) = access_bits.filter(|_| lu.kind == Kind::Address) else { return false };
    let Some((start, step, _)) = se.match_affine_add_rec(s) else { return false };
    let Some(step_bytes) = se.as_constant(step).map(|c| c.sext_value() as i64) else { return false };
    let ty = crate::lsr_generate::tti_ty(se.type_of(s));
    // DEVIATE LSR-POSTINC-COND arm64 2027-01-14 (closes when quicksort O2/O3
    // hold 119,494 without it; cost +12,000 Ir O2 arm64; where
    // `lsr_post_indexed_amortized`): a use with a conditional fixup cannot
    // fold the step into an access on every trip (`RateRegister` prices it as
    // a step), so the pointer walk is no better than the index with a scaled
    // address, and reassociation still offers that one. Recorded measure:
    // quicksort O2/O3 instructions; re-measure by 2027-01-07, owner arm64.
    (lu.all_fixups_unconditional || !tti.lsr_post_indexed_amortized())
        && (tti.is_post_inc_load_legal(ty) || tti.is_post_inc_store_legal(ty))
        && tti.is_post_inc_step_legal(i64::from(access_bits / 8), step_bytes)
        && se.as_constant(start).is_none()
        && se.is_loop_invariant(cx, start, Some(l))
}

/// Whether the loop of header `outer` contains the loop of header `inner`.
fn cx_loop_contains(
    cx: &Cx,
    outer: BlockId,
    inner: BlockId,
) -> bool {
    cx.loops.get_loop_for(outer).is_some_and(|lp| lp.contains_loop(cx.loops.get_loop_for(inner)))
}

/// DEVIATE LU32 (`Tti::lsr_outer_addrec_regs_per_level`): the phis expanding
/// `s` adds to the loops other than `l`: a phi a level of each addrec with
/// more than one that no phi carries.
fn outer_addrec_phis(
    se: &mut ScalarEvolution,
    cx: &Cx,
    s: Scev,
    l: BlockId,
) -> u32 {
    use llrm_analysis::scev::expr::Kind as K;
    match se.node(s).kind.clone() {
        K::AddRec(operands, header) if header != l => {
            if is_existing_phi(se, cx, s) {
                0
            } else if operands.len() > 2 {
                operands.len() as u32 - 1
            } else {
                operands.iter().map(|op| outer_addrec_phis(se, cx, op.scev, l)).sum()
            }
        }
        K::Add(operands) | K::Mul(operands) | K::AddRec(operands, _) => {
            operands.iter().map(|op| outer_addrec_phis(se, cx, op.scev, l)).sum()
        }
        _ => 0,
    }
}

/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/LoopStrengthReduce.cpp#L1123
/// `isExistingPhi`: a phi of the addrec's loop header is the addrec.
pub fn is_existing_phi(
    se: &mut ScalarEvolution,
    cx: &Cx,
    ar: Scev,
) -> bool {
    let Some(header) = se.addrec_header(ar) else { return false };
    let ty = se.get_effective_scev_type(cx, se.type_of(ar));
    for inst in cx.function.iter_block(header) {
        let phi = cx.function.instruction(inst);
        if phi.opcode != Opcode::Phi {
            break;
        }
        let value = result_of(phi);
        if se.is_value_scevable(cx, value) && se.get_scev(cx, value) == ar {
            let own = cx.function.operand_type(cx.context, value).and_then(|t| se.ty_of(cx, t));
            if own.is_some_and(|own| se.get_effective_scev_type(cx, own) == ty) {
                return true;
            }
        }
    }
    false
}

/// DEVIATE LU22 (`Tti::lsr_extension_of_phi_exists`): a phi of the addrec's
/// loop header narrower than the addrec, whose zero or sign extension is the
/// addrec. The extension is an instruction the loop already has (`zext i8 j`).
pub fn is_extension_of_existing_phi(
    se: &mut ScalarEvolution,
    cx: &Cx,
    ar: Scev,
) -> bool {
    extension_of_existing_phi(se, cx, ar).is_some()
}

/// The phi `is_extension_of_existing_phi` found, and whether the extension is
/// a sign extension.
pub fn extension_of_existing_phi(
    se: &mut ScalarEvolution,
    cx: &Cx,
    ar: Scev,
) -> Option<(InstId, bool)> {
    let header = se.addrec_header(ar)?;
    let ty = se.type_of(ar);
    let bits = se.get_type_size_in_bits(cx, ty);
    for inst in cx.function.iter_block(header) {
        let phi = cx.function.instruction(inst);
        if phi.opcode != Opcode::Phi {
            break;
        }
        let value = result_of(phi);
        if !se.is_value_scevable(cx, value) {
            continue;
        }
        let narrow = se.get_scev(cx, value);
        if se.get_type_size_in_bits(cx, se.type_of(narrow)) >= bits || se.addrec_header(narrow) != Some(header) {
            continue;
        }
        if se.get_zero_extend_expr(cx, ScevUse::of(narrow), ty, 0) == ar {
            return Some((inst, false));
        }
        if se.get_sign_extend_expr(cx, ScevUse::of(narrow), ty, 0) == ar {
            return Some((inst, true));
        }
    }
    None
}

/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Scalar/LoopStrengthReduce.cpp#L1397
/// `getSetupCost`: the instructions `reg` needs in the preheader, to a depth.
/// The length of the LEB128 of `v`.
fn leb_len(v: i64) -> u32 {
    let bits = 65 - (v ^ (v >> 63)).leading_zeros();
    bits.div_ceil(7).max(1)
}

/// What the code in the preheader that makes `reg` is in bytes, as
/// `setup_cost` walks it.
fn setup_bytes(
    se: &ScalarEvolution,
    cx: &Cx,
    m: &LsrBytes,
    reg: Scev,
    depth: u32,
) -> u32 {
    match se.scev_type(reg) {
        Type::Unknown => m.local_get,
        Type::Constant => m.constant + leb_len(se.as_constant(reg).expect("a constant").sext_value() as i64),
        _ if depth == 0 => 0,
        Type::AddRec => setup_bytes(se, cx, m, se.operands(reg)[0].scev, depth - 1),
        Type::Truncate | Type::ZeroExtend | Type::SignExtend | Type::PtrToAddr => {
            setup_bytes(se, cx, m, se.operands(reg)[0].scev, depth - 1)
        }
        Type::Add | Type::Mul => {
            let ops = se.operands(reg);
            ops.iter().map(|op| setup_bytes(se, cx, m, op.scev, depth - 1)).sum::<u32>() + (ops.len() as u32 - 1) * m.op
        }
        _ => 0,
    }
}

pub fn setup_cost(
    se: &ScalarEvolution,
    cx: &Cx,
    tti: &dyn Tti,
    reg: Scev,
    depth: u32,
) -> u32 {
    llrm_mir::counts::bump(llrm_mir::counts::Event::LsrSetupVisits);
    match se.scev_type(reg) {
        Type::Unknown => 1,
        Type::Constant => {
            let value = se.as_constant(reg).expect("a constant");
            let bits = se.get_type_size_in_bits(cx, se.type_of(reg));
            u32::from(tti.lsr_constant_setup_is_one() || tti.int_imm_cost(value.sext_value(), bits) != TtiCost::FREE)
        }
        _ if depth == 0 => 0,
        Type::AddRec => setup_cost(se, cx, tti, se.operands(reg)[0].scev, depth - 1),
        Type::Truncate | Type::ZeroExtend | Type::SignExtend | Type::PtrToAddr => {
            setup_cost(se, cx, tti, se.operands(reg)[0].scev, depth - 1)
        }
        Type::Add | Type::Mul | Type::UMax | Type::SMax | Type::UMin | Type::SMin | Type::SequentialUMin => {
            se.operands(reg).iter().map(|op| setup_cost(se, cx, tti, op.scev, depth - 1)).sum()
        }
        Type::UDiv => {
            let (lhs, rhs) = se.udiv_operands(reg);
            setup_cost(se, cx, tti, lhs.scev, depth - 1) + setup_cost(se, cx, tti, rhs.scev, depth - 1)
        }
        _ => 0,
    }
}

/// Whether `s` takes no register in an address: a constant, or an address-space
/// cast (a far pointer made of a segment, its offset zero).
fn holds_no_offset(
    r: &mut Rating,
    s: Scev,
) -> bool {
    // A local is addressed off the frame register, outside the class.
    if is_stack_slot(r, s) {
        return true;
    }
    match r.se.unknown_value(s) {
        Some(Operand::Constant(_)) => true,
        Some(Operand::Value(v)) => {
            let llrm_mir::module::ValueDef::Instruction(def) = r.cx.function.value(v).def else { return false };
            matches!(
                r.cx.function.instruction(def).opcode,
                Opcode::Cast(CastOp::AddrSpaceCast)
            )
        }
        _ => false,
    }
}

/// Whether `s` is the address of a global.
fn is_global_address(
    r: &mut Rating,
    s: Scev,
) -> bool {
    let Some(Operand::Constant(id)) = r.se.unknown_value(s) else { return false };
    matches!(
        r.cx.context.get(id).kind,
        llrm_mir::context::ConstantKind::Global(_)
    )
}

/// Whether `s` is the address of a stack slot: an `alloca`.
fn is_stack_slot(
    r: &mut Rating,
    s: Scev,
) -> bool {
    let Some(Operand::Value(v)) = r.se.unknown_value(s) else { return false };
    let llrm_mir::module::ValueDef::Instruction(def) = r.cx.function.value(v).def else { return false };
    matches!(r.cx.function.instruction(def).opcode, Opcode::Alloca { .. })
}

/// The width the offset is added at: the formula's, or the use's own when the
/// formula is a wider one truncated back.
fn narrowest_bits(
    r: &Rating,
    lu: &Use,
    f: &Formula,
) -> u32 {
    let bits = |ty: Option<Ty>| match ty {
        Some(Ty::Int(bits)) => bits,
        _ => u32::MAX,
    };
    lu.fixups
        .iter()
        .map(|fixup| bits(r.cx.function.operand_type(r.cx.context, fixup.operand).and_then(|t| r.se.ty_of(r.cx, t))))
        .chain([bits(f.ty(r.se, r.cx))])
        .min()
        .unwrap_or(u32::MAX)
}
