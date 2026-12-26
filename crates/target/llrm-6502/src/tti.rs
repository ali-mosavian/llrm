//! The 6502's cost model: what an instruction costs in byte-wide operations.
//!
//! The unit is one byte-wide ALU operation (`clc; lda; adc; sta`: 7 bytes, 11
//! clocks). A type is `ceil(bits / native)` of them, the native width read from
//! the data layout (`n8`) as `BasicTTIImplBase::getTypeLegalizationCost` splits
//! a type until it is legal.
//!
//! DEVIATE: `BasicTTIImplBase` scales only `RecipThroughput` and prices an
//! expanded scalar at 1; here every kind scales (as `X86TTIImpl` and
//! `AArch64TTIImpl` do) and a multiply, divide or variable shift is the call it
//! emits. Reason: `SimplifyCFG`'s speculation budget asks `SizeAndLatency`, and
//! a 16-bit `add` or `icmp` is two byte operations here, not one. Exit: none;
//! the numbers below are the target's.
//!
//! Derived by hand from the emitted code (`llrm-cc --target=6502-sim65 -O2
//! -S`), unit = i8 add:
//!
//! | operation | bytes, clocks | units |
//! |---|---|---|
//! | add/sub/and/or/xor, i8 / i16 | 7 / 13, 11 / 22 | 1 / 2 |
//! | icmp, i8 / i16 (`lda; cmp` / `lda; cmp; lda; sbc`) | 4 / 8 | 1 / 2 |
//! | select, i8 / i16 (`lda #1; bcc; lda #0` per byte) | 7 / 13 | parts + 1 |
//! | load or store through a pointer, i8 / i16 (`ldy #n; lda (rc),y` per byte, one copy) | 4 / 13, 7 / 22 | 1 / 2 (measured 1 / 3) |
//! | shift by a constant (`asl; rol` pairs, per bit) | 4 per bit at i16 | parts |
//! | multiply by a constant (shifts and adds), i16 | 28, 70 | 3 * parts |
//! | `__mulqi3`, `__mulhi3` (8 / 16 iterations of about 25 / 45 clocks) | 200, 700 | 10 * parts^2 + 10 |
//! | `__udivhi3` (16 iterations of about 60 clocks) | 960 | 22 * parts^2 + 3 |
//! | `__ashlhi3`, `__lshrhi3`, `__ashrhi3` (a loop of about 16 clocks per bit, 8 on average) | 130 | 6 * parts |
//! | a call as code (`jsr`, two operands in `rc2..`) | 3 + 4 * parts | 2 + parts |
//!
//! A memory operation is `parts`, as `BasicTTIImplBase::getMemoryOpCost` prices
//! it, not the measured 2 * parts - 1: with 3 for a word load, `SimplifyCFG`'s
//! two-entry-phi budget (4) refused to flatten `c >= '0' && c <= '9'`
//! (compare 2 + load 3), and `InstCombine` never saw its range check (isdigit
//! 28 -> 50 bytes, isalpha 30 -> 74). The speed-priority form of such a limit
//! belongs in the per-target override table.
//!
//! A trunc is free (a register is a byte); a zero extension is the new high
//! bytes cleared, a sign extension twice that.

use llrm_mir::datalayout::DataLayout;
use llrm_mir::tti::*;
use llrm_target::Target as _;

use crate::target::Mos;

/// The most the unrolled copy of a loop may cost, in the units above. A trip
/// of a loop costs its counter add, its compare and its branch beyond the body
/// (one unit each); unrolling pays for itself while the whole copy is no more
/// than a few trips of that control.
const FULL_UNROLL_UNITS: u32 = 24;

/// The cost model of the 6502 and 65C02.
#[derive(Clone, Copy, Debug)]
pub struct Mos6502 {
    /// The native integer, in bits (`n8`).
    byte_bits: u32,
    /// The pointer, in bits (`p:16`).
    pointer_bits: u32,
    /// `CostKind::CodeSize` is bytes of code, not byte-wide operations: the
    /// view the inliner counts a callee in ([`Tti::inline_size_view`]). The
    /// other passes' limits are in the units above.
    code_size_bytes: bool,
}

impl Mos6502 {
    pub fn new() -> Mos6502 {
        let layout = DataLayout::parse(&Mos.layout().datalayout).expect("the 6502's datalayout parses");
        Mos6502 {
            byte_bits: layout.largest_legal_integer(),
            pointer_bits: layout.pointer(0).bits,
            code_size_bytes: false,
        }
    }

    /// The byte-wide operations a value of `ty` takes.
    fn parts(
        &self,
        ty: Ty,
    ) -> i64 {
        let bits = match ty {
            Ty::Int(bits) => bits,
            Ty::Pointer => self.pointer_bits,
            Ty::Float => 32,
            Ty::Double => 64,
            Ty::X87 => 80,
        };
        i64::from(bits.div_ceil(self.byte_bits).max(1))
    }

    /// Bytes of code of `units` byte-wide operations of one kind, where the
    /// view counts bytes: `price(parts)` for the operation, `units` otherwise.
    fn code(
        &self,
        kind: CostKind,
        units: i64,
        price: impl FnOnce() -> i64,
    ) -> Cost {
        if self.code_size_bytes && kind == CostKind::CodeSize { Cost::of(price()) } else { Cost::of(units) }
    }

    /// A call to a runtime routine: `jsr` and the operands in `rc2..` (4 bytes
    /// a byte-wide part), or past a word the long form (`x * C` of 32 bits:
    /// 59 bytes through `__sa`/`__sb`, 17 now). The larger price stays: it also
    /// stands for the routine a call links where an expansion does not
    /// (div_constants_short: +168 B at the smaller).
    fn routine_bytes(parts: i64) -> i64 {
        if parts <= 2 { 3 + 4 * parts } else { 14 * parts + 3 }
    }

    /// A call to a runtime routine whose loop costs `clocks` units.
    fn call(
        &self,
        parts: i64,
        kind: CostKind,
        clocks: i64,
    ) -> Cost {
        match kind {
            CostKind::CodeSize if self.code_size_bytes => Cost::of(Self::routine_bytes(parts)),
            CostKind::CodeSize | CostKind::SizeAndLatency => Cost::of(2 + parts),
            CostKind::RecipThroughput | CostKind::Latency => Cost::of(clocks),
        }
    }
}

impl Default for Mos6502 {
    fn default() -> Mos6502 {
        Mos6502::new()
    }
}

impl Tti for Mos6502 {
    /// DEVIATE 6502-CONSTCOPY-IMM (owner 6502, exit 2027-03-13, measured
    /// 2026-12-24 in deviation-card-6502-2026-12-24): the pin's
    /// default loads a constant copy from its data; here `lda #` per byte is
    /// shorter (struct_of_bytes_field -O2: 243 B against 293).
    fn converts_constant_load_to_int_imm(
        &self,
        _value: u128,
        _bits: u32,
    ) -> bool {
        true
    }

    /// No jump through a register: `indirectbr` is a `switch` over block
    /// numbers (`IndirectBrExpandPass`).
    fn expands_indirect_br(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "mos6502"
    }

    /// DEVIATE COMMON-INSTS-O1 (owner m68k, exit 2027-03-13, row
    /// COMMON-INSTS-O1): the -O2 function pipeline's hoisting and sinking
    /// SimplifyCFG (L832) also runs at -O1, as before the pin's plain one
    /// (L621) was mirrored; the flip is not measured here (computed_goto
    /// -O1 +369 B, word_compare_branches +265 B on 6502 without it).
    fn common_insts_at_o1(&self) -> bool {
        true
    }

    /// Bytes first at -Os: SimplifyCFG sinks common code in every slot
    /// (`Tuning::sink_common_at_size`, gcc's -fcrossjumping).
    fn sink_common_at_size(&self) -> bool {
        true
    }

    /// A run of copies is a `memcpy` at every level where the call and its
    /// routine are fewer bytes. The size gate is lifted by bytes alone: at
    /// -O2/-O3, where clocks and 3 B per clock judge, a run the loop would
    /// copy faster costs clocks (6502-UNROLL-RATE).
    fn string_runs_at_speed(&self) -> bool {
        true
    }

    fn cmp_sel_cost(
        &self,
        op: CmpSel,
        ty: Ty,
        kind: CostKind,
    ) -> Cost {
        let parts = self.parts(ty);
        match op {
            // `lda; cmp` per byte (4 B; 11 B a byte past a word, which is a
            // chain of byte compares and the booleans that join them)
            CmpSel::ICmp => self.code(kind, parts, || if parts <= 2 { 4 * parts } else { 11 * parts }),
            // `lda #1; bcc; lda #0` per byte
            CmpSel::Select => self.code(kind, parts + 1, || 6 * parts + 1),
            // soft float: a call
            CmpSel::FCmp => self.call(parts, kind, 10 * parts * parts + 10),
        }
    }

    // The 6502 has no conditional move: `selects.rs` expands every select to a
    // branch.
    /// `getUnrollingPreferences`: full unrolling only. The pin's default
    /// threshold (300) unrolls an 8-trip bit loop to 222 bytes where the
    /// rolled loop is 88; partial and runtime unrolling stay off
    /// (`loop_micro_op_buffer_size` is 0). At `-Os` the pin's zero
    /// `OptSizeThreshold` lets a loop go only where the unrolled body costs
    /// nothing more than the rolled one.
    fn get_unrolling_preferences(
        &self,
        _has_calls: bool,
        up: &mut UnrollingPreferences,
    ) {
        up.threshold = FULL_UNROLL_UNITS;
    }

    /// Measured 2026-12-01 against the pin's value by a switch (81 programs,
    /// 6502 product link, llc 0d2de4a353): -778 B and +8,739 clk at -O1 over 5
    /// programs (frameless -228, loop_fusion -215, idioms -155, memmove_overlap
    /// -147 B), no program larger; other levels unchanged. Exit: the pin's -O1
    /// no larger on those programs. DEVIATE 6502-UNROLL-O1 (owner 6502,
    /// exit 2027-03-13, measured 2026-12-24 in deviation-card-6502-2026-12-24,
    /// with the rows' `unroll_at_o1` and x86-m32's UNROLL-O1): at -O1,
    /// which is strict on bytes, a full unroll is made only where the
    /// copies cost no more than the rolled loop, by size or by the cost the
    /// analysis finds once the trip's constants fold. clang marks every
    /// loop `unroll.disable` at -O1, so 6502 -O1 kept
    /// float_in_place_update's two-trip loop (9441 B against 19 B at -Os);
    /// the bare `-funroll-loops` grew byval_struct +178 B, frameless +27 B,
    /// loop_fusion +10 B and shrank double_to_int64 -1466 B.
    fn unroll_never_grows_at_o1(&self) -> bool {
        true
    }

    /// 6502-UNROLL-O1: no peeling at -O1. `-funroll-loops` turned it on there
    /// and known_loads_walks grew +4 B (6502) and +47 B (65C02) for -94k
    /// clocks; -O1 is strict on bytes.
    fn peels_at_o1(&self) -> bool {
        false
    }

    /// SZ1: at -Os an inline that stays must not grow the code. The pin's
    /// `OptSizeThreshold` 50 inlines a 27-instruction `chrget` into nine
    /// callers, 84 bytes each against a 3-byte call.
    fn opt_size_inline_by_code_size(&self) -> bool {
        true
    }

    /// DEVIATE SZ1-O1 (row SZ1-O1): the SZ1 rule holds -O1 too; a small
    /// platform pays for bytes at every level.
    fn opt_size_inline_rule_at_o1(&self) -> bool {
        true
    }

    /// `function_bytes` is calibrated against the objects
    /// (tests/size_calibration.rs).
    fn opt_size_inline_trial_by_bytes(&self) -> bool {
        true
    }

    /// DEVIATE INLINE-SPEED-TRIAL (owner 6502, exit 2027-01-14, row
    /// 6502-INLINE-RATE): a copy the rate refused is built inlined as well
    /// and kept where the finished program wins in clocks at 3 a byte
    /// (`driver::inline_pays`). Exit: the inliner's own price sees what a copy
    /// folds and what the outliner shares, and copy_runs and split_loops are
    /// no larger in clocks + 3 B at -O2 and -O3 without the trial.
    fn speed_inline_finished_trial(&self) -> bool {
        true
    }

    /// Measured 2026-12-01 against the pin's value by a switch (81 programs,
    /// 6502 product link, llc bdecfe9cc0): -584 B at -O1 over 6 programs
    /// (local_initializers -271), no program larger; -O2 to -Os unchanged.
    /// Exit: the pin's value is no larger on local_initializers, split_loops,
    /// loop_fusion and memcpy_libcall at -O1. DEVIATE INL-O1-TRIAL-6502
    /// (owner 6502, exit 2027-03-13, measured 2026-12-24 in
    /// deviation-card-6502-2026-12-24): at -O1 a callee the bound refused is
    /// tried in the caller and kept where the caller comes out smaller, and
    /// a shrink the -O1 rule refuses is priced as the finished chain
    /// (`trial_inlined`). The pin's -O1 inliner takes the copy at its
    /// threshold of 225 (local_initializers: `sum` inlined at cost 5).
    fn inline_trials_at_o1(&self) -> bool {
        true
    }

    fn write_only_after_late_unroll(&self) -> bool {
        true
    }

    fn opt_size_inline_guard_yields_to_negative_cost(&self) -> bool {
        true
    }

    /// The rate refuses under the pin's bar too: the 6502's -O2/-O3 price a
    /// byte at 3 clocks (user ruling 2026-11-25).
    fn speed_inline_rate_cuts_under_bar(&self) -> bool {
        true
    }

    /// The inliner itself refuses every copy that grows the code at -O2/-O3,
    /// at a rate no clocks repay; the refused copies it notes are judged on
    /// finished programs at 3 clocks a byte (`driver::inline_pays`, user
    /// ruling 2026-11-25). DEVIATE 6502-RATE (owner 6502, exit 2027-01-14,
    /// row 6502-INLINE-RATE): a price in the inliner sees neither the outliner
    /// nor what the copy folds, and the pin's threshold alone does not price
    /// the bytes.
    /// Renewed 2026-12-15 on row 6502-INLINE-RATE (first recorded in #9943,
    /// 2026-11-15); re- measure by 2027-01-07, owner 6502.
    fn speed_inline_milliclocks_per_byte(&self) -> i64 {
        1 << 40
    }

    /// A full unroll at -O2/-O3 may add no byte: bytes first at every level
    /// (user ruling 2026-11-14), on the real clock and byte tables
    /// (`crate::opcosts`, `DEVIATE 6502-OPCOSTS`). The rate no clocks can
    /// repay, the one the no-growth trial uses. It was 3 clocks a byte.
    fn unroll_milliclocks_per_byte(&self) -> i64 {
        1 << 40
    }

    /// DEVIATE ROTATION-6502 (exit 2027-03-13): see `driver::rotation_trial`. A
    /// rotated loop's exit merges the guard's values with the loop's, each
    /// merged value copies on two edges.
    fn rotation_guard_must_fold_at_size(&self) -> bool {
        true
    }

    fn rotation_trial_at_size(&self) -> bool {
        true
    }

    /// DEVIATE UNROLL-PRICED-OS: see `Tti::unroll_priced_at_size`. Bytes are
    /// first at -Os (`sum4`, a four-trip loop over a global: the loop is 18 B,
    /// the unroll the pin's estimate admits 20 B).
    fn unroll_priced_at_size(&self) -> bool {
        true
    }

    /// DEVIATE SINKINV-6502 (owner 6502, exit 2027-03-13, row SINKINV-6502): at
    /// size a chain stays where its operands are more values live across the
    /// loop than its results, each one or more zero-page bytes.
    fn invariant_sink(
        &self,
        for_size: bool,
    ) -> InvariantSink {
        if for_size { InvariantSink::Guarded { ties: true } } else { InvariantSink::Always }
    }

    /// DEVIATE UNROLL-TRIAL (owner llrm-target-6502, exit 2027-03-13; measured
    /// 2026-12-06, the trial off (an env switch on one binary), 81 programs at
    /// pad 0: +19,146 B at -Os (19 programs move), +16,020 B at -O1, +12,760 B
    /// at -O2, +9,113 B at -O3; float_in_place_update +6,518 B,
    /// int64_division +3,198 B at -Os): the
    /// pin's threshold of 300 counts IR instructions, about 4 a trip of a
    /// small loop; this target counts 15 units a trip (`LLRM_DEBUG=unroll`:
    /// `trips 64, size 15`), so the pin's reach is 300 * 15 / 4 = about 1100
    /// here. A loop under it that the threshold refused is unrolled on trial
    /// and kept if the simplified function pays (loop_fusion's `clear`, 64
    /// trips of 15). Evidence: raising the threshold alone to 1100 changed 37
    /// programs, 5 for the worse on both axes (div_constants_ulong +15,986 B).
    fn unroll_trial_threshold(&self) -> Option<u32> {
        Some(1100)
    }

    /// Measured 2026-12-01 against the pin's value by a switch (81 programs,
    /// 6502 product link, llc bdecfe9cc0): bit_test -21 B, bit_setclear -10 B
    /// at -O1 to -O3 (-10, -5 at -Os); -O2 clocks +4, clocks + 3 B -89. Exit:
    /// the pin's value is no larger on bit_test and bit_setclear at -Os.
    /// DEVIATE WIDEN-RETURNS (owner 6502, exit 2027-03-13, measured 2026-12-24
    /// in deviation-card-6502-2026-12-24): a private function whose callers
    /// all extend its result returns the long (`a`, `x`, `rc2`,
    /// `rc3`, where the call that takes it reads them) extended once. The
    /// zero high word of `report(f(x))` was 6 B at every call (bit_setclear
    /// O2: 151 B against a bar of 147).
    fn widen_private_returns(&self) -> bool {
        // `LLRM_6502_WIDEN_RETURNS=0` is the kill switch, for an A/B of one
        // binary
        std::env::var_os("LLRM_6502_WIDEN_RETURNS").is_none_or(|value| value != "0")
    }

    /// DEVIATE UNROLL-TRIAL-NEST: see `Tti::unroll_trial_analyzed_at_speed`.
    fn unroll_trial_analyzed_at_speed(&self) -> bool {
        true
    }

    /// DEVIATE UNROLL-TRIAL-NEST-OS: see `Tti::unroll_trial_analyzed_at_size`.
    fn unroll_trial_analyzed_at_size(&self) -> bool {
        true
    }

    /// DEVIATE OS-INLINE-TRIAL-6502 (owner 6502, exit 2027-03-13; measured at
    /// `driver::trial_inlined`): the byte model
    /// is within 25% of the written bytes for two functions in three; a
    /// module over 512 instructions takes seconds to compile once
    /// (div_constants_long -Os: 3.0 s, 13.0 s with the trial).
    fn opt_size_inline_trial_limits(&self) -> Option<(i64, usize)> {
        Some((25, 512))
    }

    /// A 32-bit counter or product is four byte adds; the datalayout's `n8`
    /// made LSR leave all of them (shrink_wrapped_frame: `n * i` a 32-bit
    /// multiply per trip, 56k of its 64k clocks). Not 16: with it the
    /// switch_* and byval_inline cells grew on both axes (DEVIATE LSR-N,
    /// owner 6502, exit 2027-03-13).
    ///
    /// 16 since 2026-11-10: `n8` made LSR leave every `p16` pointer and index,
    /// so `g[i]` over 54-byte rows called `__mulhi3` each trip (rep_count at
    /// -O1: 147,011 clocks, 133,095 now). The wider LSR needs the cost model
    /// below (`is_lsr_cost_less`, the immediates, the drop hooks); without it
    /// switch_*, function_table and byval_inline grew. Cells still above the
    /// tip: row 6502-LSR-WORSE (owner 6502-d, exit 2026-11-24).
    fn lsr_native_integer_widths(&self) -> &'static [u32] {
        &[16, 32]
    }

    /// A divide is a call here: `v / 10 >= 10` stays a compare of the quotient
    /// the loop carries, not `v >= 100` with `v` kept across the call
    /// (DEVIATE ICMPDIV-1, `tti.rs` of llrm-mir).
    fn keeps_icmp_of_shared_division(&self) -> bool {
        true
    }

    /// `isLSRCostLess` with the target's own instruction counts, the shape of
    /// the pin's x86 override ("instruction number 1st priority",
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86TargetTransformInfo.cpp#L7202)
    /// but with the terms weighed. LSR counts a 16-bit counter step and a
    /// 16-bit base add as one instruction each; here a step is `inc; bne;
    /// inc` (3), an add of two cells seven, a multiply a call (40), an
    /// immediate added four. Zero-page cells are cheap: registers come after.
    fn is_lsr_cost_less(
        &self,
        a: &LsrCost,
        b: &LsrCost,
    ) -> bool {
        let key = |c: &LsrCost| {
            // u64: a rejected formula carries `u32::MAX` terms.
            // Half instructions: a step counts 2 for a width `n8` does not
            // hold and 1 for a byte (llvm-mos `RateRegister`), at 4 each: a
            // word step is `inc; bne; inc` and its branch, a byte step is
            // half that. The other terms are doubled to match.
            let work = 4 * u64::from(c.add_rec_cost)
                + 14 * u64::from(c.num_base_adds)
                + 80 * u64::from(c.num_iv_muls)
                + 2 * u64::from(c.written_work)
                + 8 * u64::from(c.imm_cost);
            (work, c.num_regs, c.scale_cost, c.setup_cost)
        };
        key(a) < key(b)
    }

    /// A byte index (`index_iv_width`) steps by its element's size.
    fn lftr_any_stride(&self) -> bool {
        true
    }

    /// A counter kept for its own exit test is a cell saved around the loop's
    /// calls, a step and a compare each trip. Not at size: the outliner shares
    /// less of fcmp_all's 48 loops without it (+83 B).
    fn lftr_spares_a_counter(
        &self,
        for_size: bool,
    ) -> bool {
        !for_size
    }

    /// A 16-bit counter step is three instructions: a register stepped each
    /// trip for a use that runs on a few pays that many more.
    fn lsr_conditional_use_step_cost(&self) -> u32 {
        3
    }

    /// A 16-bit compare of the exit test costs two `cmp`s against zero's `ora`:
    /// the bits of its constant do not make a formula worse (the countdown
    /// counter that avoids it costs a second counter).
    fn lsr_exit_compare_immediate_is_free(&self) -> bool {
        true
    }

    /// llvm-mos: `n8` makes a 16-bit counter illegal, and LFTR still tests the
    /// exit on it.
    fn allow_illegal_integer_iv(&self) -> bool {
        true
    }

    fn address_index_max(&self) -> Option<u64> {
        Some(u64::from(u8::MAX))
    }

    /// `narrowiv`: a counter of a width the datalayout does not hold (`n8`
    /// only) whose range fits a byte is a byte counter.
    fn narrows_counters(&self) -> bool {
        true
    }

    /// `MOSIndexIV`: a pointer recurrence with a byte step and offset is a
    /// base plus a byte counter, as llvm-mos does before its late IndVars.
    fn index_iv_width(&self) -> Option<u32> {
        Some(8)
    }

    /// `shouldDropLSRSolutionIfLessProfitable`: a loop keeps its code where
    /// LSR's own model rates the rewrite worse, as on the z80 (DEVIATE LU15):
    /// with 16-bit widths on, switch_empty_cases, switch_jump_table and
    /// function_table grew by an extra counter (owner z80, exit 2027-01-14).
    fn should_drop_lsr_solution_if_less_profitable(&self) -> bool {
        true
    }

    /// `i * 54` is a `__mulhi3` call where the step is not `(2^k +- 1) * 2^z`
    /// (`mul_by_constant_stays_in_line`): LSR's baseline charges the call that
    /// the reduction removes (DEVIATE LU17).
    fn lsr_written_step_multiplies(
        &self,
        step: i64,
        bits: u32,
    ) -> u32 {
        u32::from(!crate::dagisel::combine::mul_by_constant_stays_in_line(bits, i128::from(step), false))
    }

    /// `i * 7` the loop writes is a shift-and-add chain a counter stepped by 7
    /// removes: its instructions (a 16-bit shift is `asl; rol`, an add seven),
    /// where the baseline read 0 and LSR kept the multiply (copy_runs -O1: the
    /// 48-trip init loop, `i * 7 + 1` and `i * 5 + 2`, 170 clk a trip against
    /// llvm-mos's ~100, which strength-reduces both).
    fn lsr_written_step_work(
        &self,
        step: i64,
        bits: u32,
    ) -> u32 {
        let parts = bits.div_ceil(8);
        crate::dagisel::combine::in_line_multiply_steps(bits, i128::from(step))
            .map_or(0, |(shifts, adds)| shifts * parts + adds * (3 * parts + 1))
    }

    /// DEVIATE LSR-OUTER (hook of x87's #9182): `i * 54` feeding an inner loop
    /// is a `__mulhi3` call on every trip of the outer loop; a counter held
    /// across the inner loop is a pair of zero-page cells. Reduced where the
    /// multiply is no shift-and-add chain (`mul_by_constant_stays_in_line`),
    /// or not a constant.
    fn reduces_outer_multiply(
        &self,
        multiplier: Option<u128>,
    ) -> bool {
        multiplier.is_none_or(|m| !crate::dagisel::combine::mul_by_constant_stays_in_line(16, m as i128, false))
    }

    /// DEVIATE LSR-OUTER-SIZE: at -Os the `__mulhi3` call of `i * 54` is a
    /// dozen bytes of setup and the routine's own bytes per use, against one
    /// 16-bit add of a counter (rep_count: a call in its third loop nest).
    /// Owner: llrm-target-6502. Exit: 2026-11-24.
    fn reduces_outer_multiply_at_size(&self) -> bool {
        true
    }

    /// DEVIATE LU24: a pointer that steps is weighed against `p + n`.
    fn lsr_address_left_to_cost_model(&self) -> bool {
        true
    }

    /// DEVIATE LU23: an address `p + n` is an add of two cells each trip.
    fn lsr_written_pointer_add_is_base_add(&self) -> bool {
        true
    }

    /// DEVIATE LU22: the inner loop's byte counter, extended, is the counter.
    fn lsr_extension_of_phi_exists(&self) -> bool {
        true
    }

    /// DEVIATE LU20: the bound of an exit test is a cell next to the counter.
    fn lsr_written_exit_bound_is_live(&self) -> bool {
        true
    }

    /// A constant offset in an address with one pointer cell is the `y` of
    /// `(zp),y`, loaded after LSR (`gepoffset`): LSR's unfolded add of it is
    /// no instruction. 54 stores of `g[i][k]` otherwise cost 53 base adds and
    /// the loop kept its `__mulhi3` call (DEVIATE LU16).
    fn unfolded_address_offsets_fold(&self) -> bool {
        true
    }

    /// `adc #k` and `cmp #k` take any constant a byte at a time. The pin's
    /// base answer is "none", which made LSR bake every offset into a counter
    /// of its own (switch_jump_table: a second counter for the exit test).
    fn is_legal_add_immediate(
        &self,
        imm: i64,
    ) -> bool {
        i32::try_from(imm).is_ok()
    }

    /// See [`Self::is_legal_add_immediate`]: `cmp #k` per byte.
    fn is_legal_icmp_immediate(
        &self,
        imm: i64,
    ) -> bool {
        i32::try_from(imm).is_ok()
    }

    /// `jsr` and `rts`, and each argument byte through a cell (`lda`, `sta`).
    fn call_sequence_cost(
        &self,
        shape: &CallShape,
        kind: CostKind,
    ) -> Option<Cost> {
        let bytes: i64 = shape
            .arguments
            .iter()
            .map(|argument| match argument.byval_bytes {
                Some(bytes) => bytes as i64,
                None => argument.ty.map_or(1, |ty| self.parts(ty)),
            })
            .sum();
        Some(match kind {
            CostKind::CodeSize if self.code_size_bytes => Cost::of(3 + 4 * bytes),
            CostKind::CodeSize | CostKind::SizeAndLatency => Cost::of(2 + bytes),
            CostKind::RecipThroughput | CostKind::Latency => Cost::of(12 + 6 * bytes),
        })
    }

    /// The soft-stack frame a callee with static allocas builds and tears
    /// down: `rs0` adjusted both ways (30 clocks, `staticlocals`).
    fn callee_frame_cost(
        &self,
        shape: &CallShape,
        kind: CostKind,
    ) -> Option<Cost> {
        (shape.callee_frame_bytes > 0).then(|| match kind {
            CostKind::CodeSize if self.code_size_bytes => Cost::of(24),
            CostKind::CodeSize | CostKind::SizeAndLatency => Cost::of(2),
            CostKind::RecipThroughput | CostKind::Latency => Cost::of(30),
        })
    }

    // The same model counting encoded bytes where `CostKind::CodeSize` asks.
    fn inline_size_view(&self) -> Option<std::rc::Rc<dyn Tti>> {
        Some(std::rc::Rc::new(Mos6502 { code_size_bytes: true, ..*self }))
    }

    fn has_cmov(&self) -> bool {
        false
    }

    /// A select is a branch around a copy: an arm only it reads (`x - 32` of
    /// `c - 97 < 26 ? c - 32 : c`) is made on its own path (`cgpselectarms`).
    fn sinks_select_arms(&self) -> bool {
        true
    }

    fn sinks_select_arms_for_size(&self) -> bool {
        true
    }

    fn memory_op_cost(
        &self,
        _: MemoryOp,
        ty: Ty,
        kind: CostKind,
        _: bool,
    ) -> Cost {
        // `ldy #n; lda (rc),y` is 4 bytes a byte
        self.code(kind, self.parts(ty), || 4 * self.parts(ty))
    }

    fn cf_instr_cost(
        &self,
        phi: bool,
        kind: CostKind,
    ) -> Cost {
        // a phi is a copy the allocator coalesces; a branch is `bne l` (2) and
        // the jump past the other arm (3)
        self.code(kind, Basic.cf_instr_cost(phi, kind).value, || if phi { 0 } else { 3 })
    }

    fn int_imm_cost(
        &self,
        _: i128,
        bits: u32,
    ) -> Cost {
        Cost::of(i64::from(bits.div_ceil(self.byte_bits).max(1)))
    }

    fn int_imm_cost_inst(
        &self,
        op: ImmUser,
        index: u32,
        imm: i128,
        bits: u32,
    ) -> Cost {
        Basic.int_imm_cost_inst(op, index, imm, bits)
    }

    fn is_truncate_free(
        &self,
        from: Ty,
        to: Ty,
    ) -> bool {
        matches!((from, to), (Ty::Int(from), Ty::Int(to)) if to < from)
    }

    /// llvm-mos `MOSTargetLowering::isZExtFree`: a byte widened by zeros is
    /// the byte and a zero in the high lane.
    fn is_zext_free(
        &self,
        from: Ty,
        to: Ty,
    ) -> bool {
        matches!((from, to), (Ty::Int(from), Ty::Int(to)) if from < to)
    }

    fn is_legal_addressing_mode(
        &self,
        gv: bool,
        offset: i64,
        base: bool,
        scale: i64,
    ) -> bool {
        // `(zp),y` with a constant `y` (a pointer cell and 0..=255), or an
        // absolute `lda g+k`; no scaled index (a 16-bit add is not an address).
        match (gv, base) {
            _ if scale != 0 => false,
            (false, true) => (0..=255).contains(&offset),
            (true, true) => false,
            _ => (0..=0xFFFF).contains(&offset),
        }
    }

    // llvm-mos's `isLegalAddressingMode`, which reads the widths of the base
    // and the scaled register: a byte register is the `x` or `y` of an
    // absolute indexed (`lda g,x`) or indirect indexed (`lda (zp),y`)
    // address, so a 16-bit base and a byte index fold. Widths not known (0)
    // answer as the untyped hook does.
    fn is_legal_addressing_mode_typed(
        &self,
        _addr_space: u32,
        _access_bytes: u64,
        gv: bool,
        offset: i64,
        base: bool,
        scale: i64,
        base_bits: u32,
        scale_bits: u32,
    ) -> bool {
        let byte = |bits: u32| bits == 8;
        match scale {
            // Absolute indexed: a global and a byte register.
            0 if base && byte(base_bits) => true,
            // Absolute indexed on the scaled register, or indirect indexed: a
            // pointer cell and a byte index, whichever register is the byte.
            1 if !base && byte(scale_bits) => true,
            1 if base && !gv && offset == 0 && (byte(base_bits) || byte(scale_bits)) => true,
            _ => self.is_legal_addressing_mode(gv, offset, base, scale),
        }
    }

    // The runtime's unsigned divide leaves the remainder behind (`rc6:rc7`),
    // the signed word one too (`__divmodhi4`), and the long ones
    // (`__divmodsi4`, `__udivmodsi4`: the remainder in rc4..rc7), so a pair is
    // one call.
    fn has_div_rem_op(
        &self,
        bits: u32,
        signed: bool,
    ) -> bool {
        bits == 2 * self.byte_bits || bits == 4 * self.byte_bits || (!signed && bits < 2 * self.byte_bits)
    }

    fn cast_cost(
        &self,
        op: CastKind,
        dst: Ty,
        src: Ty,
        kind: CostKind,
    ) -> Cost {
        let (to, from) = (self.parts(dst), self.parts(src));
        match op {
            CastKind::Trunc | CastKind::BitCast => Cost::FREE,
            // `lda #0; sta` a new byte; the sign byte is a branch and a fill
            CastKind::ZExt | CastKind::PtrToInt | CastKind::IntToPtr => {
                self.code(kind, (to - from).max(0), || 4 * (to - from).max(0))
            }
            CastKind::SExt => self.code(kind, 2 * (to - from).max(0), || 8 * (to - from).max(0)),
            // soft float: a call
            _ => self.call(to.max(from), kind, 10 * to.max(from).pow(2) + 10),
        }
    }

    fn arithmetic_cost(
        &self,
        op: ArithOp,
        ty: Ty,
        kind: CostKind,
        first: OperandInfo,
        second: OperandInfo,
    ) -> Cost {
        use ArithOp::*;
        let parts = self.parts(ty);
        let constant = first.constant || second.constant;
        match op {
            // `lda; adc; sta` a byte, `clc` once
            Add | Sub | And | Or | Xor | FNeg => self.code(kind, parts, || 6 * parts + 1),
            // a rotate chain, 4 bytes a byte
            Shl | LShr | AShr if second.constant => self.code(kind, parts, || 4 * parts),
            Shl | LShr | AShr => self.call(parts, kind, 6 * parts),
            Mul if second.power_of_two || first.power_of_two => self.code(kind, parts, || 4 * parts),
            Mul if constant => self.code(kind, 3 * parts, || 14 * parts),
            Mul => self.call(parts, kind, 10 * parts * parts + 10),
            UDiv if second.power_of_two => self.code(kind, parts, || 4 * parts),
            URem if second.power_of_two => self.code(kind, parts, || 2 * parts),
            UDiv | URem | SDiv | SRem => self.call(parts, kind, 22 * parts * parts + 3),
            // soft float: a call
            FAdd | FSub | FMul | FDiv | FRem => self.call(parts, kind, 10 * parts * parts + 10),
        }
    }
}
