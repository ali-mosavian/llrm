//! What the shared mid-end asks of m68k: [`Machine`] and the
//! [`Tti`] its loop strength reduction prices addresses with.
//!
//! The pin's M68k overrides no `TargetTransformInfo` hook and no
//! `isLegalAddressingMode`, so it takes `BasicTTIImpl`'s defaults over
//! `TargetLoweringBase::isLegalAddressingMode` (a 16-bit offset, no global
//! base, `r+r` or `r+i` but not `r+r+i`, `2*r` only alone); this file states
//! those answers.
//!
//! # See also
//! `llvm/lib/CodeGen/TargetLoweringBase.cpp` (`isLegalAddressingMode`),
//! pin d1106deb71cc.

use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::OnceLock;

use llrm_mir::spaces::Spaces;
use llrm_mir::target::{AddressForm, Machine, OperationCosts};
use llrm_mir::tti::{
    AddressingMode, ArithOp, Basic, CastKind, CmpSel, Cost, CostKind, ImmUser, MemoryOp, OperandInfo, Tti, Ty,
};

/// The m68k cost model the passes of the mid-end read.
#[derive(Clone, Copy, Debug, Default)]
pub struct M68kMachine {
    /// The processor the code is for: a fact of the target description, read
    /// by the cost model through [`M68k::cpu`].
    pub cpu: crate::dagisel::hooks::Cpu,
}

impl Machine for M68kMachine {
    fn foreign_span(
        &self,
        _selectors: (i64, i64),
        _offsets: (i64, i64),
        _width: i64,
    ) -> Option<(i64, i64)> {
        None
    }

    fn tti(&self) -> Option<Rc<dyn Tti>> {
        Some(Rc::new(M68k::for_cpu(self.cpu)))
    }

    fn tuning(&self) -> llrm_mir::target::Tuning {
        crate::dagisel::function::tuning()
    }

    /// Frames keep what the shipped targets ask for (m68k Linux, AmigaOS and
    /// TOS: 4) and nothing realigns them (`frame.rs`): an object asking more
    /// is clamped to it, so the optimizer never folds `ptr & 7` to 0 on a
    /// frame that gives an address ending in 4.
    fn kept_stack_align(&self) -> Option<u64> {
        Some(crate::frame::SHIPPED_STACK_ALIGN as u64)
    }

    /// The datalayout gives `double` an 8-byte alignment and `i64` an 8-byte
    /// preferred one, so locals of those are accepted (and clamped to what the
    /// frame keeps). An object aligned further is kept: the frame realigns
    /// the stack pointer for it (`frame::Layout`).
    fn max_alloca_align(&self) -> Option<u64> {
        None
    }

    fn realigned_above(&self) -> Option<u64> {
        Some(crate::frame::REALIGN_ABOVE as u64)
    }

    /// DEVIATE M68K-ALLOCA-ALIGN4: a dynamic `alloca` of any alignment is
    /// masked into place by `DYNAMIC_STACKALLOC`, which is stated against the
    /// 4 the frames keep (the pin's `getStackAlignment` is 8, with frames that
    /// keep 8): an align-8 request is masked here where the pin's is not.
    /// Clamping it instead would hand back 4-aligned memory for
    /// `__builtin_alloca_with_align(n, 64)`. Owner m68k. Exit: when the
    /// frames keep 8, or 2026-11-30.
    fn honors_dynamic_alloca_align(&self) -> bool {
        true
    }

    fn lowering(&self) -> Option<Rc<dyn llrm_mir::lowering::Lowering>> {
        Some(Rc::new(crate::lowering::M68kLowering))
    }

    fn spaces(&self) -> Spaces {
        Spaces::FLAT
    }

    fn costs(&self) -> OperationCosts {
        OperationCosts::default()
    }

    /// Code bytes per operation at this CPU ([`crate::opcosts`]); clocks are
    /// still one per operation.
    fn size_costs(&self) -> OperationCosts {
        // A function of the CPU alone, asked once per instruction costed by the
        // unroller: encode the forms once.
        static BY_CPU: [OnceLock<OperationCosts>; 6] = [const { OnceLock::new() }; 6];
        BY_CPU[self.cpu as usize]
            .get_or_init(|| {
                crate::opcosts::size_costs(self.cpu).unwrap_or_else(|why| panic!("m68k operation sizes: {why}"))
            })
            .clone()
    }

    /// The Os inline trial's byte estimate prices a value wider than the word
    /// per word ([`crate::opcosts::trial_costs`]).
    fn trial_costs(&self) -> OperationCosts {
        crate::opcosts::trial_costs(self.cpu).unwrap_or_else(|why| panic!("m68k operation sizes: {why}"))
    }

    /// `d0`..`d7`, `a0`..`a5`.
    fn registers(&self) -> i64 {
        14
    }

    /// `d2`..`d7`, `a2`..`a5`.
    fn call_registers(&self) -> i64 {
        10
    }

    /// Every arithmetic instruction names its destination as a source.
    fn two_address(&self) -> bool {
        true
    }

    /// `(d8, An, Xn)`: a base and an index of the same size, unscaled (the
    /// 68020's scale is a later subtarget).
    fn address_forms(&self) -> Vec<AddressForm> {
        let scales: BTreeSet<i64> = [1].into_iter().collect();
        vec![AddressForm::new(4, scales, 0, 0, 0, false, None).expect("a well-formed address form")]
    }
}

/// Whether `(d8,An,Xn)` is dearer than `(An)` on `cpu`, read from the timing
/// tables: clocks first, then the extension word's bytes at the CPU's price
/// (`timing::order`). On the 68000 it is 14 clk against 8 for a long.
pub fn index_is_dearer_than_plain(cpu: crate::dagisel::hooks::Cpu) -> bool {
    static DEARER: crate::percpu::PerCpu<bool> = crate::percpu::PerCpu::new();
    *DEARER.get(cpu, |cpu| {
        let price = |text: &str, bytes: u32| {
            let clocks = crate::timing::cost(cpu, text, bytes, false).expect("a priced move").clocks;
            crate::timing::order(cpu, false, clocks, bytes)
        };
        price("move.l (0,%a1,%d1), %d0", 4) > price("move.l (%a1), %d0", 2)
    })
}

/// The m68k `TargetTransformInfo`: the base class's answers.
#[derive(Clone, Copy, Debug, Default)]
pub struct M68k {
    /// The processor the code is for; the 68000 where none is given.
    pub cpu: crate::dagisel::hooks::Cpu,
    /// The 68020's scaled index, `(d8, An, Xn*2/4/8)`; the 68000 has none.
    ///
    /// DEVIATE M68K-TTI-SCALED (owner m68k, review 2026-12-20): the pin's
    /// `isLegalAddressingMode` is the base class's, which allows `2*r` alone
    /// and no scale of 4 or 8
    /// ([TargetLoweringBase.cpp#L2139-L2171](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/TargetLoweringBase.cpp#L2139-L2171));
    /// the 68020 addresses `(d8, An, Xn*2/4/8)` in one instruction. A hardware
    /// fact, so the exit is the pin giving M68k its own hook.
    pub scaled_index: bool,
    /// `CodeSize` in bytes of code, which the inliner counts a callee with
    /// ([`Tti::inline_size_view`]); the other passes' thresholds are in the
    /// pin's units, where it is false.
    pub code_size_bytes: bool,
    /// With `code_size_bytes`: the bytes are a speed caller's, where a
    /// quotient by a constant is the magic multiply, not the divide
    /// (`sizes::constant_division`).
    pub speed_lowering: bool,
}

impl M68k {
    /// Clocks of `__mulsi3` on a CPU without `muls.l`, from the timing table:
    /// `jsr`, three `mulu.w` partial products, two `add.l`, a `swap`, `rts`.
    fn mulsi3_clocks(&self) -> i64 {
        let of = |text: &str, bytes: u32| {
            crate::timing::cost(self.cpu, text, bytes, false).map_or(0, |cost| i64::from(cost.clocks))
        };
        of("jsr (%a0)", 2)
            + 3 * of("mulu.w %d1, %d0", 2)
            + 2 * of("add.l %d1, %d0", 2)
            + of("swap %d0", 2)
            + of("rts", 2)
    }
}

impl M68k {
    /// The cost model of `cpu`.
    pub fn for_cpu(cpu: crate::dagisel::hooks::Cpu) -> M68k {
        M68k { cpu, ..M68k::default() }
    }

    /// The clocks of one instruction of `bytes` bytes.
    fn clocks(
        &self,
        text: &str,
        bytes: u32,
    ) -> Option<i32> {
        crate::timing::cost(self.cpu, text, bytes, false).ok().map(|one| i32::try_from(one.clocks).unwrap_or(0))
    }

    /// `(clocks, bytes)` of the cheapest way to write `op` with `constant` on a
    /// data register at `bits`, by clocks and then bytes.
    fn op_price(
        &self,
        op: llrm_mir::opcode::BinaryOp,
        bits: u32,
        constant: Option<u64>,
        source_dies: bool,
    ) -> Option<(i32, i32)> {
        use llrm_mir::opcode::BinaryOp;
        let size = size_letter(bits)?;
        let mnemonic = match op {
            BinaryOp::And => "and",
            BinaryOp::Or => "or",
            BinaryOp::Xor => "eor",
            BinaryOp::Add => "add",
            BinaryOp::Sub => "sub",
            BinaryOp::Shl => "lsl",
            _ => return None,
        };
        let long = bits == 32;
        let mut forms: Vec<(i32, i32)> = Vec::new();
        let mut form = |text: String, bytes: i32| {
            if let Some(clocks) = self.clocks(&text, bytes as u32) {
                forms.push((clocks, bytes));
            }
        };
        let register =
            |m: &str| if m == "eor" { format!("eor.{size} %d1, %d0") } else { format!("{m}.{size} %d1, %d0") };
        match (op, constant) {
            (BinaryOp::Shl, Some(amount)) if (1..=8).contains(&amount) => form(format!("lsl.{size} #{amount}, %d0"), 2),
            (BinaryOp::Shl, _) => return None,
            (_, None) => form(register(mnemonic), 2),
            (_, Some(value)) => {
                let width = if long { u64::MAX >> 32 } else { (1u64 << bits) - 1 };
                let value = value & width;
                let small = value <= 8 || width - value < 8;
                // The immediate forms overwrite their operand: one that lives
                // on is copied first.
                let (copy_clocks, copy_bytes) =
                    if source_dies { (0, 0) } else { (self.clocks("move.l %d1, %d0", 2)?, 2) };
                if matches!(op, BinaryOp::Add | BinaryOp::Sub) && small {
                    if let Some(clocks) = self.clocks(&format!("addq.{size} #4, %d0"), 2) {
                        forms.push((clocks + copy_clocks, 2 + copy_bytes));
                    }
                }
                if let Some(clocks) = self.clocks(&format!("{mnemonic}.{size} #{value}, %d0"), if long { 6 } else { 4 })
                {
                    forms.push((clocks + copy_clocks, if long { 6 } else { 4 } + copy_bytes));
                }
                let signed = if long { value as u32 as i32 } else { 0 };
                if long && op != BinaryOp::Sub && (-128..=127).contains(&signed) {
                    // moveq + register form: the operation commutes
                    if let (Some(load), Some(clocks)) =
                        (self.clocks("moveq #1, %d1", 2), self.clocks(&register(mnemonic), 2))
                    {
                        forms.push((load + clocks, 4));
                    }
                }
            }
        }
        forms.into_iter().min()
    }
}

/// The size letter of a native integer width.
fn size_letter(bits: u32) -> Option<char> {
    match bits {
        8 => Some('b'),
        16 => Some('w'),
        32 => Some('l'),
        _ => None,
    }
}

impl Tti for M68k {
    /// DEVIATE SINKINV-M68K (owner x86-m64, exit 2027-03-13, row
    /// SINKINV-M68K): the pin's `sinkUnusedInvariants` holds a constant in an
    /// address register across a loop (a corpus program -O2 +12 B, another
    /// -Os +166 B).
    fn sinks_unused_invariants(&self) -> bool {
        false
    }

    /// DEVIATE M68K-CONST-COPY-IMM (owner m68k, exit 2026-12-31): a copy from
    /// a constant global stores its bytes as immediates. The pin keeps the
    /// default and loads from the data: QB was +18 to +164 B per level.
    fn converts_constant_load_to_int_imm(
        &self,
        _value: u128,
        _bits: u32,
    ) -> bool {
        true
    }

    /// The -O1 bar of `Tuning::inline_threshold_o1`; -O2 and -O3 keep the
    /// pass's own.
    fn inline_threshold_at_level(
        &self,
        level: u8,
    ) -> Option<i64> {
        match level {
            1 => crate::dagisel::function::tuning().inline_threshold_o1,
            _ => None,
        }
    }

    /// The pin's M68k has no FP register class: `FADD` is not legal on `float`
    /// or `double`, so `getFPOpCost` is `TCC_Expensive` (every float
    /// operation is a soft-float call).
    fn fp_op_expensive(
        &self,
        ty: Ty,
    ) -> bool {
        matches!(ty, Ty::Float | Ty::Double)
    }

    /// A pair of `i64` divide and remainder is one call (`__divmoddi4`) where
    /// the multiply back is not the 68020's `muls.l`: the pin's
    /// `DivRemPairs` would divide and then multiply the quotient by the divisor
    /// with two `__mulsi3` calls (DEVIATE M68K-DIVMOD64: the pin's M68k has no
    /// such routine; exit: none).
    fn has_div_rem_op(
        &self,
        bits: u32,
        _signed: bool,
    ) -> bool {
        bits == 64 && !self.cpu.has_wide_multiply()
    }

    /// DEVIATE VASTART-PROMOTE (owner x86-m32, exit 2027-03-13; measured #8029
    /// 2026-11-07: m32 -Os sum/walk/after_struct 46/22/33 -> 27/9/20 B;
    /// re-measure by 2027-01-14; m68k joins it): `va_list` is `char *`, so
    /// `va_start` is a store of the first variadic argument's address and
    /// the list lives in a register, as gcc has it.
    fn promote_va_list(&self) -> bool {
        true
    }

    fn va_arg_slot(&self) -> Option<u32> {
        Some(crate::dagisel::lowering::VA_SLOT)
    }

    /// DEVIATE LFTR1 (owner anyisa, review 2026-12-20): any constant
    /// non-wrapping stride counts; the pin's step-one rule costs bytes here.
    fn lftr_any_stride(&self) -> bool {
        true
    }

    /// `BasicTTIImplBase::getTypeBasedIntrinsicInstrCost`, which the pin's M68k
    /// runs: legal 1, custom 2, expanded `SingleCallCost`, by the table the
    /// lowering itself
    /// uses ([`llrm_codegen::backend::selectiondag::intrinsic_cost`]). An
    /// intrinsic that translation does not reach keeps the trait's price.
    fn intrinsic_cost(
        &self,
        name: &str,
        ret: Option<Ty>,
        args: &[Ty],
        kind: CostKind,
    ) -> Cost {
        if let Some(Ty::Int(bits)) = ret {
            let lowering = lowering_of(self.cpu);
            // DEVIATE M68K-INTRINSIC-EXPANSION (owner m68k-68020, review
            // 2026-12-20): the pin prices an expansion at 1 under
            // `TCK_CodeSize` (one call); the loop unroller asks
            // that kind, so a `smul.fix.sat` that expands to dozens of
            // instructions read as one and the 3x3 loops of
            // `fixed_point` unrolled (-O2 1644 -> 3604 B at the 68020).
            // Here an expansion costs the same under every kind.
            let _ = kind;
            let code_size = false;
            if let Some(cost) =
                llrm_codegen::backend::selectiondag::intrinsic_cost::cost(&lowering, name, bits, code_size)
            {
                return Cost::of(cost);
            }
        }
        llrm_mir::tti::basic_intrinsic_cost(self, name, ret, args, kind)
    }

    /// `isFMAFasterThanFMulAndFAdd`: the 68000 family has no fused
    /// multiply-add, so `llvm.fmuladd` is a multiply and an add.
    fn fmuladd_is_fused(&self) -> bool {
        false
    }

    fn opt_size_inline_byte_gate(&self) -> bool {
        true
    }

    /// DEVIATE NARROW-CYCLE (owner m68k, exit 2026-12-31): crc16's `crc` lives
    /// in a word and is carried in a long; a word `add` or `eor` is 4 clk
    /// against 8 on the 68000.
    fn narrows_demanded_cycles(&self) -> bool {
        true
    }

    /// `op` at each size as the target would write it: the register form, the
    /// immediate form, the `moveq` and register form of a long constant that
    /// fits it, `addq` and `lsl #n`; clocks from the timing tables.
    fn narrowing_gain(
        &self,
        op: llrm_mir::opcode::BinaryOp,
        wide_bits: u32,
        narrow_bits: u32,
        constant: Option<u64>,
        source_dies: bool,
    ) -> llrm_mir::tti::Saving {
        let gone = |bits| if bits == 0 { Some((0, 0)) } else { self.op_price(op, bits, constant, source_dies) };
        let (Some(wide), Some(narrow)) = (gone(wide_bits), gone(narrow_bits)) else {
            return llrm_mir::tti::Saving::default();
        };
        llrm_mir::tti::Saving { clocks: wide.0 - narrow.0, bytes: wide.1 - narrow.1 }
    }

    /// The `move.l` copy and `tst` of the old value that `cmpcarry` drops
    /// when a word or byte `add` doubles it and the carry is its top bit.
    fn shift_out_test_gain(
        &self,
        narrow_bits: u32,
    ) -> llrm_mir::tti::Saving {
        let Some(size) = size_letter(narrow_bits) else { return llrm_mir::tti::Saving::default() };
        let (Some(copy), Some(test)) = (self.clocks("move.l %d0, %d1", 2), self.clocks(&format!("tst.{size} %d1"), 2))
        else {
            return llrm_mir::tti::Saving::default();
        };
        llrm_mir::tti::Saving { clocks: copy + test, bytes: 4 }
    }

    /// `moveq #0, %d0; move.<s> %d1, %d0`.
    fn extension_cost(
        &self,
        narrow_bits: u32,
        wide_bits: u32,
    ) -> llrm_mir::tti::Saving {
        let (Some(size), 32) = (size_letter(narrow_bits), wide_bits) else { return llrm_mir::tti::Saving::default() };
        let (Some(zero), Some(copy)) =
            (self.clocks("moveq #0, %d0", 2), self.clocks(&format!("move.{size} %d1, %d0"), 2))
        else {
            return llrm_mir::tti::Saving::default();
        };
        llrm_mir::tti::Saving { clocks: zero + copy, bytes: 4 }
    }

    /// DEVIATE UNROLL-O1-M68K (owner m68k, exit 2027-03-13, with `unroll_at_o1`
    /// in `targets.toml`): clang marks every loop `unroll.disable` at -O1,
    /// so a two-trip float loop stayed rolled at 170 B where gcc's complete
    /// unroll folds it to 16 (float_in_place_update). At -O1 a loop is
    /// unrolled where the copies cost no more than the rolled loop after
    /// the folding the analysis simulates (gcc's size-neutral complete
    /// unroll); a call the copies keep is priced as one instruction, where
    /// the pin's analysis gives up on it.
    ///
    /// Without it (2026-12-08; UNROLL-O1-TRIAL and UNROLL-NEST-O1 note inside
    /// its walk and go with it): corpus clocks of the -O1 programs that change
    /// +120%/+34% geomean (68000/68020; 49 of 53 and 38 of 41 slower). Against
    /// it: QuickrBasic -O1 is 4.9/5.5 KB smaller without.
    /// Re-measured 2026-12-15 (off minus on, tests/run/c -O1): 68000 +1,754 B,
    /// +9.08 M clk (43 of 157 cells change, 40 slower off); 68020 +1,484 B,
    /// +314 K clk (26 of 110, 24 slower off); QuickrBasic -O1 off is 4,568 B /
    /// 5,402 B smaller and its compile 9.8% / 12.1% cheaper. Renewed
    /// 2026-12-15, exit 2027-03-13, re-measure by 2027-01-14, owner m68k.
    fn unroll_never_grows_at_o1(&self) -> bool {
        true
    }

    fn unroll_o1_prices_calls(&self) -> bool {
        true
    }

    /// `UnrollingPreferences::Threshold` of the full unroll, 32 where the pin's
    /// is 300: an iteration's loop control is about 24 clk on the 68000 (an
    /// `addq`, a `cmp` and a taken `bcc`), 6 B at 4 clk/B, so a copy of the
    /// body pays for itself only when the body is a couple of instructions.
    /// The 400% boost stays, which keeps a hot small loop unrolled (crc16
    /// -O2: 3894 against 5264 clk). 300 seeds -O2 68020: 669352 -> 516950 B,
    /// the 24 programs unchanged. DEVIATE: the pin's target sets none. Exit:
    /// review 2026-11-20.
    fn unroll_threshold_overrides(&self) -> (Option<u32>, Option<u32>) {
        (Some(32), Some(400))
    }

    /// DEVIATE UNROLL-BAR-68000 (owner wasm-3, exit 2026-12-31): the 68000 at
    /// -O2/-O3 takes 400, over the pin's -O3 bar (300). It has no cache and
    /// bytes are free at speed (ruling 2026-11-14). Measured 2026-12-13 (bars
    /// 150/200/300 vs 400, tests/run/c, qemu-traced clocks, 68000 O2/O3): the
    /// pin's bar is slower in 38 of 53 cells; bar 300 in 22 of 55 (median
    /// 0.00%, bytes -27..-40%, sum +9.1% of which 99% is one program). No
    /// loop property (call, size, analysis) separates winners from losers. The
    /// 68020 keeps 32: its 256 B cache holds the rolled loop (word_compares
    /// 49581 -> 61030 clk unrolled). -O1 and -Os do not read it. Exit:
    /// re-measure at every pin move; the pin's bar when no 68000 O2/O3 cell
    /// is slower by clocks.
    fn unroll_threshold_at_speed(&self) -> Option<u32> {
        (self.cpu == crate::dagisel::hooks::Cpu::M68000).then_some(400)
    }

    /// -O1, -O2 and -O3 are judged by clocks (user ruling 2026-11-14): a byte
    /// of growth costs nothing there, so an inline into a speed caller stops
    /// at the pin's threshold (225) alone. The rate that held a growing inline
    /// to its clocks at -O2/-O3 (M68K-INLINE-RATE, 0.5 B per clk on the
    /// 68000) is gone; -Os keeps its size rule (`inline_policy`).
    fn speed_inline_milliclocks_per_byte(&self) -> i64 {
        0
    }

    /// -O1 takes the same threshold-alone verdict as -O2.
    fn speed_inline_rate_at_o1(&self) -> bool {
        true
    }

    /// A `select` is a branch: `M68kISD::CMOV` is expanded to a diamond
    /// (`EmitLoweredSelect`); the 68000 family has no conditional move. The
    /// speculation of a branch into selects then takes the limit of targets
    /// without one (condtocond D3).
    fn has_cmov(&self) -> bool {
        false
    }

    fn name(&self) -> &'static str {
        "M68k"
    }

    /// DEVIATE SINK-COMMON-SIZE-M68K (owner m68k, exit 2026-12-31;
    /// M32-SINK-COMMON-SIZE, gcc `-fcrossjumping`): at -Os SimplifyCFG
    /// sinks common code in every slot; the pin does so only in the late
    /// one. Priced by the phis it makes.
    fn sink_common_at_size(&self) -> bool {
        true
    }

    fn sink_common_phi_cost(&self) -> usize {
        1
    }

    fn call_sequence_cost(
        &self,
        shape: &llrm_mir::tti::CallShape,
        kind: CostKind,
    ) -> Option<Cost> {
        Some(crate::sizes::call_sequence(self.cpu, shape, kind))
    }

    /// DEVIATE INLINE-BODY-CALL (the z80's `body_call_cost`; the pin prices a
    /// call as one instruction): a call inside an inlined body is its `jsr` and
    /// pushed arguments, as bytes. Priced flat, a helper of two calls looked 15
    /// B and was copied into seven wrappers at -Os (num_fpmath +252 B).
    fn body_call_cost(
        &self,
        shape: &llrm_mir::tti::CallShape,
        kind: CostKind,
    ) -> Option<Cost> {
        Some(crate::sizes::body_call_sequence(self.cpu, shape, kind))
    }

    /// D11-MEM, as x86: the size guard counts a memset, memmove or memcpy of
    /// unknown length, in bytes, as the call it stays (three pushed words and
    /// a `jsr`), not the pin's one instruction: `justify` (94 B of fills and
    /// a move) read as 12 B and went into `set` three times (file.c Os 408 B
    /// against gcc's 336).
    fn size_caller_memory_call_units(&self) -> Option<i64> {
        use llrm_mir::tti::{CallArgument, CallShape, Ty};
        let word = CallArgument { ty: Some(Ty::Int(32)), byval_bytes: None };
        let shape = CallShape { arguments: vec![word; 3], callee_frame_bytes: 0, caller_frame_bytes: 0 };
        Some(crate::sizes::body_call_sequence(self.cpu, &shape, CostKind::CodeSize).value)
    }

    /// D11-MEM in the SZ2 trial's units: the same call, as the plain
    /// `CodeSize` count prices three arguments.
    fn size_trial_memory_call_units(&self) -> Option<i64> {
        Some(self.direct_call_cost(3, CostKind::CodeSize).value)
    }

    fn callee_frame_cost(
        &self,
        shape: &llrm_mir::tti::CallShape,
        kind: CostKind,
    ) -> Option<Cost> {
        crate::sizes::callee_frame(self.cpu, shape, kind)
    }

    /// A size build refuses an inline of a callee that stays when it grows
    /// the code (SZ1): the callee's bytes against the call sequence's.
    fn opt_size_inline_by_code_size(&self) -> bool {
        true
    }

    /// DEVIATE SZ1-O1 (row SZ1-O1): the SZ1 rule holds -O1 too; a small
    /// platform pays for bytes at every level.
    fn opt_size_inline_rule_at_o1(&self) -> bool {
        true
    }

    /// DEVIATE LASTCALL-COLD (gcc `-finline-functions-called-once`): a static
    /// function with one caller is inlined at -Os wherever its call sits;
    /// the pin drops the bonus at a cold site.
    fn inline_last_call_in_cold_site(&self) -> bool {
        true
    }

    /// DEVIATE LASTCALL-NOGROWTH (gcc `-finline-functions-called-once`): a
    /// static function called once before a noreturn call is inlined at -Os;
    /// the pin's `allowSizeGrowth` gives threshold 0 and no last-call bonus.
    fn inline_last_call_when_growth_barred(&self) -> bool {
        true
    }

    /// DEVIATE INLINEHINT-GROWTH-TRIAL: the size bound stands down for the
    /// pin's `inlinehint` threshold; `driver::lowered` compiles the module
    /// with those calls kept too and keeps the fewer bytes.
    fn opt_size_inline_guard_yields_to_inlinehint(&self) -> bool {
        true
    }

    /// The same for a call the pin's cost counts as shrinking the caller.
    fn opt_size_inline_guard_yields_to_negative_cost(&self) -> bool {
        true
    }

    /// D13 (owner llrm-target-m68k, exit 2026-12-20; the m16 rule): at -Os a
    /// callee that goes with its last call takes no credit in instruction
    /// units. A copy carries its argument setup and the call's result moves
    /// that the units leave out: jpeg_fixed's `message`, 10 sites of a loop
    /// and a call, was copied ten times (+198 B against gcc). The sites are
    /// tried in bytes instead (SZ2).
    fn inline_dying_credit_at_os(&self) -> bool {
        false
    }

    /// D13 keeps the credit for a hot site: shift_int64_masked_amount's `mix`,
    /// called three times per trip of a nested loop, stayed a call at -Os
    /// (188,470 -> 276,962 clocks, -6 B).
    fn inline_hot_dying_credit_at_os(&self) -> bool {
        true
    }

    /// DEVIATE MERGEFUNC-OS-M68K (owner m68k, exit 2026-12-31; z80 and x86 m32
    /// have it): `MergeFunctions` is off in the pin's pipeline; at -Os two
    /// functions of one body are one, the other a `bra` to it. gcc's
    /// `-fipa-icf` folds them (shift_int32_variable: `shl`/`shl2`,
    /// `shr`/`shr2`, `sar`/`sar2`). Without it (2026-12-07): -Os +2.7 KB
    /// corpus, +184/+194 B QuickrBasic (68000/68020).
    fn merge_functions_at_size(&self) -> bool {
        true
    }

    /// DEVIATE OS-OUTLINE-TRIAL (owner llrm-target-m68k, exit 2026-12-31): a
    /// cold -Os site the units accept is also built as a call, kept where
    /// the finished code has fewer bytes (jpeg_fixed `put32`, `next16`, `tmul`:
    /// -54 B).
    fn opt_size_inline_outline_trial(&self) -> bool {
        true
    }

    /// -Os counts bytes and clocks against the best compiler's (user ruling
    /// 2026-11-14): a call the size bound refused is built inlined too, and
    /// kept where the finished code is faster within the bytes ceiling.
    fn opt_size_inline_finished_trial(&self) -> bool {
        true
    }

    /// -O1 walks the call graph a second time once the dead globals are gone,
    /// as m32 does: `bar` stored a sum nothing reads, ends as a `ret`, and
    /// `foo` drops its call (byvalue_struct_address -O1, 24 B above clang).
    fn inline_second_round_at_o1(&self) -> bool {
        true
    }

    /// A switch lowers to a compare and a branch a cluster (`cmpi.l #imm` 6 B,
    /// `bcc.w` 4 B; the peeled `pick` of switch_peeled_table: 7 of them), or a
    /// range check, the dispatch and a word a case.
    fn switch_code_size(
        &self,
        clusters: u64,
        table: u64,
    ) -> i64 {
        if !self.code_size_bytes {
            return 0;
        }
        if table > 0 { 18 + 2 * table as i64 } else { 10 * clusters as i64 }
    }

    /// DEVIATE NRW-1 (`narrowrange`, owner m68k, exit 2026-12-31): where the
    /// CPU has no 32-bit divide instruction (68000, 68010) the divide is a
    /// libcall, and `divu.w` (16 bits) is one instruction.
    fn range_narrowing_width(&self) -> Option<u32> {
        let has_long_divide = self.cpu.at_least(crate::dagisel::hooks::Cpu::M68020);
        (!has_long_divide).then_some(16)
    }

    /// DEVIATE UNROLL-MUL-CALL: without `muls.l` a multiply by `(2^n +- 1) <<
    /// k` is the combiner's chain, which the loop's own overhead repays;
    /// any other is `__mulsi3`, priced from the timing table as its
    /// sequence: the call, three `mulu.w` partial products, two adds, a
    /// `swap` and the return.
    fn multiply_by_constant_clocks(
        &self,
        factor: Option<i64>,
    ) -> i64 {
        if self.cpu.at_least(crate::dagisel::hooks::Cpu::M68020) {
            return 0;
        }
        match factor {
            Some(0 | 1) => 0,
            Some(factor) => {
                crate::dagisel::mulprice::chain(self.cpu, factor as u32).map_or_else(|| self.mulsi3_clocks(), |_| 0)
            }
            None => self.mulsi3_clocks(),
        }
    }

    /// DEVIATE UNROLL-OS-TRIAL-M68K (owner m68k, exit 2027-03-13): the unrolled
    /// size up to which a loop the -Os threshold refused is unrolled on
    /// trial; the driver keeps it where the finished functions are smaller
    /// (as x86-m32's 30). The pin never unrolls at -Os past its threshold.
    /// Without it (2026-12-10): corpus -Os +3.6/+3.4 KB (68000/68020; 26
    /// and 27 programs larger, none smaller), QuickrBasic unchanged. The
    /// speed trials read it too (-O2/-O3, judged by clocks): off, 57 of 62
    /// moved corpus cells are slower and QB 68020 is 1.6/1.8 KB smaller.
    /// Renewed 2026-12-15 (trial on minus off, one binary,
    /// `LLRM_NO_UNROLL_TRIAL`): corpus -Os -3,456/-3,212 B (68000/68020;
    /// 23/24 programs smaller, none larger), QB -Os 0 B (29/30 trials run,
    /// none kept), compile +13.5/+13.9%. Renewed 2026-12-17 (knob off, tip
    /// a5caae9350): Os +996/+320 B, 68020 QB -O2/-O3 -1.7/-1.9 KB off (the
    /// cost of the knob). Exit 2027-03-13, owner m68k.
    fn unroll_trial_at_size(&self) -> Option<u32> {
        Some(100)
    }

    /// DEVIATE UNROLL-OS-TRIAL-ANALYZED (owner m68k, exit 2027-03-13): the -Os
    /// trial's bar is met by a loop whose copies fold to under it
    /// (switch_jump_table: ten trips of a switch on a constant counter are
    /// ten calls), not only by one whose copies are that small.
    fn unroll_trial_by_analyzed_cost(&self) -> bool {
        true
    }

    /// DEVIATE UNROLL-O1-TRIAL (owner m68k, exit 2027-03-13): the same bar at
    /// -O1, where the pin does not unroll past its threshold and gcc does:
    /// the driver keeps the unrolled module where its finished functions are
    /// no larger and no slower (float_in_memory_loop: 16 `fadd`s on a constant
    /// fold to one, 100 B and 1264 B of soft-float routines against gcc's 70
    /// B).
    ///
    /// Without it (2026-12-08): corpus clocks of the -O1 programs that change
    /// +104%/+18% geomean (68000/68020; float_in_memory_loop 2,200x,
    /// mul_constants 13x), corpus +1.8/+0.9 KB. Against it: jpeg_fixed 68000
    /// is 10% faster without (enough to make the 68000 net 58 M clk faster),
    /// and QuickrBasic 1.5/1.9 KB smaller.
    /// Renewed 2026-12-15 (trial on minus off, corpus -O1): 68000 -998 B, 40
    /// cells changed, 3 slower (worst +2.8%), net -8.81 M clk; 68020 +178 B, 25
    /// changed, 2 slower (worst +1.4%), net -314 K clk; QB -O1 +4,482/+5,298 B,
    /// compile +10.7/+13.5%. The 68020 clock verdict covers 112 of 180 cells
    /// (the rest are bounds). Re-measure by 2027-01-14, owner m68k.
    fn unroll_trial_threshold(&self) -> Option<u32> {
        Some(100)
    }

    /// DEVIATE COMMON-INSTS-O1 (owner m68k, exit 2027-03-13, row
    /// COMMON-INSTS-O1): the -O2 function pipeline's hoisting and sinking
    /// SimplifyCFG (L832) also runs at -O1, as before the pin's plain one
    /// (L621) was mirrored; the flip is not measured here (computed_goto
    /// -O1 +369 B, word_compare_branches +265 B on 6502 without it).
    /// Renewed 2026-12-15 on the row COMMON-INSTS-O1's A/B (6502 +436 B net if
    /// off); re-measure (on/off on 6502, z80, m68k at O1) by 2027-02-15.
    fn common_insts_at_o1(&self) -> bool {
        true
    }

    /// DEVIATE BACKTHREAD-REL-M68K (owner m68k, exit 2027-01-14; row
    /// M68K-WORDCMP-O3): the compares of one pair of values decide each other
    /// along a path, as gcc's `threadfull1` and `vrp1` do. Not on the 68000:
    /// the threaded `word_compare_branches` loop falls under its full-unroll
    /// bar of 400 (`unroll_threshold_at_speed`) and grows 276 -> 2,224 B for
    /// clocks the harness can only bound; the bar's pricing is the finder item
    /// (`m68k/unroll-bar-68000`).
    /// Renewed 2026-12-15 on row M68K-WORDCMP-O3 (word_compare_branches 276 ->
    /// 2,224 B on the 68000); re-measure by 2027-01-07, owner m68k.
    fn threads_by_relation(&self) -> bool {
        self.cpu.at_least(crate::dagisel::hooks::Cpu::M68020)
    }

    /// DEVIATE UNROLL-NEST-TRIAL (owner m68k, exit 2027-03-13): without it
    /// (2026-12-08) -O2 and -O3 are worse than -O1. With it, corpus clocks of
    /// the programs that change: 68000 all 5 faster (mul_constants 39x,
    /// recsum and sfm16_dbg fold); 68020 geomean -33%/-32% (-O2/-O3). Costs:
    /// at -O3 68020 the net is +23.5 M clk, all memfuncs_runtime (+3.0%, 588 B
    /// to 1,488); QuickrBasic +2.6/+3.7 KB and corpus +2.8/+2.7 KB at the
    /// 68020 (68000: QuickrBasic unchanged, corpus 5.9 KB smaller); QuickrBasic
    /// clocks equal within noise (#11132); compiling the corpus at -O2 68020
    /// runs 24% more instructions (recdeep 7x).
    /// Renewed 2026-12-15 (trial on minus off; outputs equal in 174-176 of 180
    /// cells a level, big ratios are folds read in the asm): 68020 -O2/-O3
    /// corpus +954/+10,350 B, 20/19 cells faster, no cell more than +1.3%
    /// slower, net -323 K/-43.2 M clk; 68000 -O2/-O3 3 cells, -5,670 B,
    /// -3.13 M clk; compile +24%. The clock verdict covers 88-119 of 180
    /// cells on the 68020 (the rest are bounds). Renewed 2026-12-17 (knob off,
    /// tip a5caae9350): 68020 -O3 off +43.2 M clk (memfuncs_runtime +42.5 M),
    /// -1,572 B; QB 68020 -O2/-O3 off 2.6/3.7 KB smaller. Exit 2027-03-13,
    /// owner m68k.
    fn unroll_trial_nests_at_speed(&self) -> bool {
        true
    }

    /// DEVIATE FUNCSPEC-O3-M68K (owner m68k, exit 2026-12-31): at -O3 a small
    /// recursive function called with a constant is cloned (the pin's minimum
    /// is 500), as gcc's `place.constprop.0`; the m64 hook of FUNCSPEC-O3.
    fn funcspec_min_function_size_at_o3(&self) -> Option<u32> {
        Some(0)
    }

    /// DEVIATE UNROLL-NEST-O1 (owner m68k, exit 2027-01-14; row
    /// M68K-ROTATE-O1): rotate_small -O1 276 B against gcc's complete unroll
    /// and fold. The nest trial keeps an unrolled nest only where the module
    /// does not grow (a trial whose nests grow it runs again without them):
    /// off minus on, tests/run/c -O1, the 4 nests that shrink gain 93-99% in
    /// clocks, and the unrolls that grew the code were 691,494 clk (68000) and
    /// 4,344 clk slower. Card docs/working/m68k-nest-o1-card.md: decide the
    /// refusal inside the first trial; fix or retire by 2027-01-14.
    fn unroll_trial_nests_at_o1(&self) -> bool {
        true
    }

    /// The inliner counts a callee in bytes of code (`sizes`).
    fn inline_size_view(&self) -> Option<Rc<dyn Tti>> {
        Some(Rc::new(M68k { code_size_bytes: true, ..*self }))
    }

    fn inline_size_view_at(
        &self,
        speed: bool,
    ) -> Option<Rc<dyn Tti>> {
        Some(Rc::new(M68k { code_size_bytes: true, speed_lowering: speed, ..*self }))
    }

    /// `TargetLoweringBase::isLegalAddressingMode`.
    fn is_legal_addressing_mode(
        &self,
        base_gv: bool,
        base_offset: i64,
        has_base_reg: bool,
        scale: i64,
    ) -> bool {
        if base_offset <= -(1 << 16) || base_offset >= (1 << 16) - 1 || base_gv {
            return false;
        }
        match scale {
            0 => true,
            1 => !(has_base_reg && base_offset != 0),
            2 if !self.scaled_index => !(has_base_reg || base_offset != 0),
            2 | 4 | 8 => self.scaled_index,
            _ => false,
        }
    }

    /// `getScalingFactorCost`: a second register in the address is one where
    /// the tables say it is dearer than a plain address
    /// ([`index_is_dearer_than_plain`]), else nothing; an illegal mode is
    /// invalid. The pin's M68k has no override (the base class prices every
    /// legal mode 0); x86 and arm64 state the rule
    /// ([X86TargetTransformInfo.cpp#L8045](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86TargetTransformInfo.cpp#L8045)).
    /// DEVIATE M68K-LSR-INDEX (owner m68k-lsr-addressing, exit none: the
    /// table is the cause): LSR keeps a pointer where an index needs as many
    /// registers. Closes M68K-LSR-IDX-CLOCKS.
    fn scaling_factor_cost(
        &self,
        base_gv: bool,
        base_offset: i64,
        has_base_reg: bool,
        scale: i64,
    ) -> Cost {
        if self.is_legal_addressing_mode(base_gv, base_offset, has_base_reg, scale) {
            Cost::of(i64::from(scale != 0 && index_is_dearer_than_plain(self.cpu)))
        } else {
            Cost::INVALID
        }
    }

    /// DEVIATE LSR-LIVE-IV (owner m68k, exit 2026-12-31).
    fn lsr_unmanaged_iv_reads_stay_live(&self) -> bool {
        true
    }

    /// The per-target value of `SCEVCheapExpansionBudget`: one operation. A
    /// limit that costs a single operation (`n - 1`) is repaid by the counter
    /// that goes (`subq`+`bne` for `addq`+`cmp`+`blt`); one that costs more
    /// (`smax(n, 1)`) is not. Measured at -Os on the matrix at 0, 1 and the
    /// pin's 4: 1 shrinks partition and memset (4 and 2 B) and changes no
    /// other cell; 4 grows arrmax, arrsum, copy, countgt, fib and sum by 6 to
    /// 14 B. The same value serves every level, so no `optsize` split.
    /// A per-target table value, not a deviation with an exit: the pin's budget
    /// is 4.
    fn lftr_expansion_budget(
        &self,
        _optsize: bool,
    ) -> u32 {
        1
    }

    /// DEVIATE M68K-LSR-FRAME (owner m68k-lsr-addressing, exit none while the
    /// backend folds `(d8,%sp,Xn)`, `frameindexed.rs`): a stack slot is `%sp`
    /// and a displacement, so as the base of an address it takes no register.
    /// The pin counts every `alloca` as one (`llc -debug-only=loop-reduce`,
    /// d1106deb: 7 regs for 4 stack arrays and 3 IVs). Its M68k has no TTI, so
    /// the default registers-first order keeps one pointer IV per array (6
    /// regs); its x86 shares one index (`reg(%a) + 1*reg({0,+,4})`) because
    /// `X86TTIImpl::isLSRCostLess` ranks instructions first (4 against 7,
    /// [X86TargetTransformInfo.cpp#L7202](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86TargetTransformInfo.cpp#L7202)),
    /// not because the slot is free.
    ///
    /// Rows, owner m68k-lsr-addressing, exit 2026-11-30, fix a general
    /// index-versus-pointer cost via Tti (no per-program patch):
    /// - M68K-LSR-IDX-CLOCKS: `(d8,An,Xn)` is 14 clk against 8 for `(An)`. O1
    ///   cells leaving the bar (clocks, executed): bintree 68000 +1784
    ///   (+0.06%), 68020 +894 (+0.18%), each for -4 B; frameless O1 68000 +68
    ///   (+0.12%), 68020 +10 (+0.05%), each for -2 B. O2/Os frameless cost the
    ///   same clocks.
    /// - M68K-LSR-D2U64-BYTES (owner m68k-lsr-addressing and w12):
    ///   pin-faithful. The pin's LSR picks the single IV with a compare for
    ///   double_to_uint64's loops (`llc -print-after=loop-reduce`); our earlier
    ///   two-IV end-biased form (LG3) was smaller: +10 B at 68000 O1/O2/Os,
    ///   68020 O1 +8, O2 +26, Os +10, executed clocks equal. 68000 -Os: 304 B
    ///   against gcc 330 and clang 386, so below the bar. Closes through the
    ///   LSR size model (the exit compare's `moveq`+`cmp` is in `insns`, which
    ///   the registers-first order ignores).
    fn frame_address_is_free(&self) -> bool {
        true
    }

    /// DEVIATE: the pin's M68k states no preference; `(An)+` steps a pointer
    /// by the access size for free (descriptors in `indexed.rs`), so LSR keeps
    /// a pointer walk rather than an index beside a counter, up to one walk
    /// for each address register a function always has (`%a6` may hold the
    /// frame). Exit: 2026-12-17, when LSR rates the indexed formula beside the
    /// walk (M68K-COPY-OS).
    fn lsr_post_indexed_walk_limit(&self) -> Option<u32> {
        Some(crate::regalloc::ADDRESS.len() as u32)
    }

    fn preferred_addressing_mode(&self) -> AddressingMode {
        AddressingMode::PostIndexed
    }

    /// DEVIATE LSPLIT (owner wasm, exit 2027-03-13; row LSPLIT in
    /// docs/working/above-main-rows.md, 2026-12-15; re-measure by
    /// 2027-01-14): see `Tti::loop_split`. A test of the counter against an
    /// invariant leaves the loop for a second one (`split_loops` -O3 68000:
    /// gcc's four instructions a trip against six).
    fn loop_split(&self) -> bool {
        true
    }

    fn lsr_free_walk_beats_end_biased(&self) -> bool {
        true
    }

    fn is_post_inc_load_legal(
        &self,
        ty: Ty,
    ) -> bool {
        matches!(ty, Ty::Int(8 | 16 | 32) | Ty::Pointer)
    }

    fn is_post_inc_store_legal(
        &self,
        ty: Ty,
    ) -> bool {
        matches!(ty, Ty::Int(8 | 16 | 32) | Ty::Pointer)
    }

    /// `(An)+` steps by the access size: a walk by 1, 2 or 4 bytes, upward.
    fn is_post_inc_step_legal(
        &self,
        access_bytes: i64,
        step: i64,
    ) -> bool {
        step == access_bytes
    }

    fn cmp_sel_cost(
        &self,
        op: CmpSel,
        ty: Ty,
        kind: CostKind,
    ) -> Cost {
        if kind == CostKind::CodeSize && self.code_size_bytes {
            return crate::sizes::cmp_sel(op, ty);
        }
        // `BasicTTIImplBase::getCmpSelInstrCost`: a legal operation costs 1
        // times the type-legalization overhead, `LT.first`: the registers the
        // type splits into (an `i64` or a `double` two, an `i128` four).
        // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/CodeGen/BasicTTIImpl.h#L1454
        let registers = match ty {
            Ty::Int(bits) => bits.div_ceil(32).max(1),
            Ty::Double => 2,
            Ty::Float | Ty::X87 | Ty::Pointer => 1,
        };
        Basic.cmp_sel_cost(op, ty, kind) * i64::from(registers)
    }

    fn memory_op_cost(
        &self,
        op: MemoryOp,
        ty: Ty,
        kind: CostKind,
        indexed: bool,
    ) -> Cost {
        if kind == CostKind::CodeSize && self.code_size_bytes {
            return crate::sizes::memory(op, ty, indexed);
        }
        Basic.memory_op_cost(op, ty, kind, indexed)
    }

    fn cf_instr_cost(
        &self,
        phi: bool,
        kind: CostKind,
    ) -> Cost {
        if kind == CostKind::CodeSize && self.code_size_bytes {
            return crate::sizes::control_flow(phi);
        }
        Basic.cf_instr_cost(phi, kind)
    }

    fn int_imm_cost(
        &self,
        value: i128,
        bits: u32,
    ) -> Cost {
        Basic.int_imm_cost(value, bits)
    }

    fn int_imm_cost_inst(
        &self,
        user: ImmUser,
        operand: u32,
        value: i128,
        bits: u32,
    ) -> Cost {
        Basic.int_imm_cost_inst(user, operand, value, bits)
    }

    fn is_truncate_free(
        &self,
        from: Ty,
        to: Ty,
    ) -> bool {
        Basic.is_truncate_free(from, to)
    }

    fn cast_cost(
        &self,
        op: CastKind,
        to: Ty,
        from: Ty,
        kind: CostKind,
    ) -> Cost {
        if kind == CostKind::CodeSize && self.code_size_bytes {
            return crate::sizes::cast(op, to, from);
        }
        Basic.cast_cost(op, to, from, kind)
    }

    /// DEVIATE 20: each select a two-entry phi would become costs the branch
    /// and move it lowers to, in bytes as in clocks (a fold saves one branch
    /// and adds a move per select). gcd -O2 44 -> 26 B, 236 -> 138 clk; -Os
    /// 44 -> 26 B. Exit 2026-11-12.
    fn select_branch_extra(
        &self,
        _optsize: bool,
    ) -> i64 {
        1
    }

    fn sizes_exit_values(&self) -> bool {
        true
    }

    /// The pin's odd-factor `GenerateICmpZeroScales`: an exit compare is scaled
    /// by an odd factor only where `getExactSDiv` proves the product does not
    /// wrap. With LG1 the exit test of a loop that also steps `3n` moved to
    /// that counter and kept both live (loop_countdown_sum 68020 -O2: `moveq;
    /// cmp; bne` and a fourth data register where the pin tests `n`). LG2
    /// (even factors) stays: a byte-indexed copy loop counts by 2 on one
    /// register (loop_copy_directions -Os +40 B without it).
    fn lsr_scales_zero_compare_past_overflow(&self) -> bool {
        false
    }

    fn lsr_scales_even_zero_compare(&self) -> bool {
        true
    }

    /// DEVIATE 19: `addi`/`subi`/`addq` and `cmpi` take any 32-bit immediate;
    /// the pin's M68k lowering keeps the base class's `false`. Exit
    /// 2026-11-12.
    fn is_legal_add_immediate(
        &self,
        imm: i64,
    ) -> bool {
        i32::try_from(imm).is_ok()
    }

    fn is_legal_icmp_immediate(
        &self,
        imm: i64,
    ) -> bool {
        i32::try_from(imm).is_ok()
    }

    /// DEVIATE 17 (gcc 15.2 -Os: a call for a constant length, the loop for a
    /// runtime one): a `memset` call is three pushes, `jsr` and `lea` (16 B,
    /// the loop 10 to 14), repaid in clocks by a long constant copy. Owner
    /// m68k. Review: 2026-12-20.
    fn memory_idioms_at_optsize(
        &self,
        constant_length: bool,
    ) -> bool {
        constant_length
    }

    fn arithmetic_cost(
        &self,
        op: ArithOp,
        ty: Ty,
        kind: CostKind,
        left: OperandInfo,
        right: OperandInfo,
    ) -> Cost {
        if kind == CostKind::CodeSize && self.code_size_bytes {
            return crate::sizes::arithmetic(
                op,
                ty,
                right,
                self.cpu.at_least(crate::dagisel::hooks::Cpu::M68020),
                self.speed_lowering,
            );
        }
        // A quotient by a constant is the magic multiply the DAG makes of it:
        // its clocks, not one operation's (the unsigned and the signed differ
        // by the sign's three instructions a trip).
        if kind == CostKind::Latency
            && let Some(clocks) = crate::sizes::constant_division_clocks(
                self.cpu,
                op,
                ty,
                right,
                self.cpu.at_least(crate::dagisel::hooks::Cpu::M68020),
            )
        {
            return Cost::of(clocks);
        }
        // DEVIATE: the pin's base class prices a multiply or divide it expands
        // at one operation (`BasicTTIImpl::getArithmeticInstrCost`'s last
        // line). Past 32 bits the m68k makes a library call of it, and the
        // closed form of a sum (`(n-1)(n-2)/2` in `i33`) is then 250 B of
        // `__mulsi3` calls for a loop of 16. Only the call is priced so: a
        // multiply `ExpandIntRes_MUL` makes of 32-bit `UMUL_LOHI`s
        // (`mulu.l`, 68020), or `visitMUL` makes of shifts and an add, is the
        // pin's one operation. Exit: none, a target's prices.
        if matches!(
            op,
            ArithOp::Mul | ArithOp::SDiv | ArithOp::UDiv | ArithOp::SRem | ArithOp::URem
        )
            && matches!(ty, Ty::Int(bits) if bits > 32)
            && !(op == ArithOp::Mul && self.multiply_makes_no_call(left, right))
        {
            return Cost::EXPENSIVE;
        }
        Basic.arithmetic_cost(op, ty, kind, left, right)
    }
}

impl M68k {
    /// Whether the lowering writes a wide multiply of `left` by `right` with no
    /// library call: from 32-bit `UMUL_LOHI`s when the target has them
    /// (`ExpandIntRes_MUL`), else only a power of two, its negation, or a
    /// constant whose word multiplies are all chains
    /// ([`Self::constant_product_is_chains`]).
    fn multiply_makes_no_call(
        &self,
        left: OperandInfo,
        right: OperandInfo,
    ) -> bool {
        use llrm_codegen::backend::selectiondag::{
            Action,
            isd::ISD,
            mvt::{EVT, MVT},
        };
        let wide = lowering_of(self.cpu).operation_action(ISD::UMulLoHi, EVT::Simple(MVT::I32));
        if matches!(wide, Action::Legal | Action::Custom | Action::Promote) {
            return true;
        }
        [left, right]
            .into_iter()
            .any(
                |operand| operand.power_of_two
                    || operand.negated_power_of_two
                    || operand
                        .value
                        .and_then(|value| i64::try_from(value).ok())
                        .is_some_and(|value| self.constant_product_is_chains(value)),
            )
    }
}

impl M68k {
    /// Whether `x * value` in 64 bits is shifts and adds only. The expansion
    /// (`forceExpandMultiply`) multiplies each 32-bit word of `x` by the
    /// constant's low word, its two 16-bit halves and its high word; a
    /// multiplier with no priced chain (DEVIATE G2, `dagisel::synth`) is a
    /// `__mulsi3` call. Priced at speed: a chain's clocks count in the loops
    /// the unroller prices, so the call is taken only where none exists.
    fn constant_product_is_chains(
        &self,
        value: i64,
    ) -> bool {
        let (low, high) = (value as u32, (value >> 32) as u32);
        [low, low & 0xFFFF, low >> 16, high].into_iter().all(|word| {
            word < 2
                || word.is_power_of_two()
                || word == u32::MAX
                || crate::dagisel::synth::plan(self.cpu, crate::timing::Price::Rate, 32, u128::from(word)).is_some()
        })
    }
}

/// The CPU's SelectionDAG lowering, built once per thread.
fn lowering_of(cpu: crate::dagisel::hooks::Cpu) -> Rc<llrm_codegen::backend::selectiondag::TargetLowering> {
    thread_local! {
        static LOWERING: std::cell::RefCell<Vec<(crate::dagisel::hooks::Cpu, Rc<llrm_codegen::backend::selectiondag::TargetLowering>)>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }
    LOWERING.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((_, one)) = cache.iter().find(|(known, _)| *known == cpu) {
            return one.clone();
        }
        let made = Rc::new(crate::dagisel::lowering::target_lowering_with(cpu, true));
        cache.push((cpu, made.clone()));
        made
    })
}

#[cfg(test)]
mod lftr_tests {
    use super::*;
    /// DEVIATE LFTR1: following the pin's step-one rule left byte-loops of
    /// stride 2..8 unreduced and cost bytes; the knob must stay on here.
    #[test]
    fn lftr_counts_any_constant_stride() {
        assert!(M68k::default().lftr_any_stride());
    }
}
