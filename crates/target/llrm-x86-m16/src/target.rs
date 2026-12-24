//! Real-mode DOS as a target, what analyses ask of it through
//! `llrm_mir::target::Machine`.

use std::collections::BTreeSet;

use llrm_lir::registers::RegId;
use llrm_mir::target::{AddressForm, Machine, OperationCosts};

use crate::timings;

/// The registers a value may be placed in.
pub const GENERAL: [RegId; 6] = [RegId::EAX, RegId::ECX, RegId::EDX, RegId::EBX, RegId::ESI, RegId::EDI];

/// The registers a 16-bit address is encoded with, `[bx+si]`: a base is BX or
/// BP and an index SI or DI.
pub const ENCODABLE_BASES: [RegId; 2] = llrm_x86::addressing16::BASES;
pub const WORD_INDEXES: [RegId; 2] = llrm_x86::addressing16::INDEXES;

/// The frame register: no value is held in it.
pub const FRAME: RegId = RegId::BP;

/// The bases a value may be held in: the encodable ones but the frame's.
pub fn word_bases() -> Vec<RegId> {
    ENCODABLE_BASES.into_iter().filter(|&one| one != FRAME).collect()
}

/// Those a C callee keeps, as their word halves.
pub const PRESERVED: [(RegId, RegId); 2] = [(RegId::ESI, RegId::SI), (RegId::EDI, RegId::DI)];

/// How real-mode operations are priced from the instruction forms:
/// `opcosts.txt`.
pub static DESCRIPTION: std::sync::LazyLock<llrm_target::opcosts::Description> = std::sync::LazyLock::new(|| {
    llrm_target::opcosts::Description::parse(include_str!("opcosts.txt")).expect("opcosts.txt parses")
});

thread_local! {
    static PIN_TUNING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `f` with every `Dos` this thread makes taking the pin's tuning limits
/// instead of the table's overrides: for tests of a pass's own thresholds.
pub fn with_pin_tuning<R>(f: impl FnOnce() -> R) -> R {
    let before = PIN_TUNING.with(|one| one.replace(true));
    let out = f();
    PIN_TUNING.with(|one| one.set(before));
    out
}

/// Real-mode DOS on one CPU: its prices and registers, and the built-in
/// description's foreign memory.
pub struct Dos {
    pub costs: OperationCosts,
    pub registers: i64,
    pub call_registers: i64,
    /// The floating values it holds in registers at once.
    pub float_registers: i64,
    pub address_forms: Vec<AddressForm>,
    /// Registers a far access takes for its selector.
    pub far_access: i64,
    /// What the description gives a function nothing outside the program
    /// reaches.
    pub private: Option<llrm_mir::target::PrivateConvention>,
    /// The conventions as the description states them: where arguments go and
    /// who removes them.
    pub calling: Option<&'static llrm_target::calling::Calling>,
    /// The pin's tuning limits instead of the table's overrides: for tests of
    /// a pass's own thresholds.
    pub pin_tuning: bool,
    /// `Tuning.constant_hoisting` on: m64 runs the pass first (CH-STAGED), so a
    /// test of the pass asks for it here.
    pub constant_hoisting: bool,
    /// REC-1: (depth, callee size) of the recursion the target copies at
    /// speed. None by default (the entry in `RealMode` below); tests of the
    /// mechanism set it.
    pub recursive_inlining: Option<(u32, i64)>,
    /// `Tuning::inline_threshold_o1`, `_o2` and `_o3`: none by default; tests
    /// of the per-level bar set them.
    pub inline_levels: [Option<i64>; 3],
}

/// The segment registers a selector is held in: ES, FS and GS, and DS where
/// no data is addressed through it, as the allocator takes it once those run
/// out.
pub const SEGMENT_REGISTERS: i64 = 4;

/// A far access sets a segment register from its selector, through a
/// general register.
pub const FAR_ACCESS: i64 = 1;

impl Default for Dos {
    /// On a 486.
    fn default() -> Self {
        let costs = costs("486");
        let address_forms = address_forms(&costs, 0);
        Self {
            costs,
            registers: GENERAL.len() as i64,
            call_registers: PRESERVED.len() as i64,
            float_registers: 8,
            address_forms,
            far_access: FAR_ACCESS,
            private: None,
            calling: None,
            pin_tuning: PIN_TUNING.with(std::cell::Cell::get),
            constant_hoisting: false,
            recursive_inlining: None,
            inline_levels: [None; 3],
        }
    }
}

impl Dos {
    /// On a 486 with the pin's tuning limits.
    pub fn pin_tuned() -> Self {
        Self { pin_tuning: true, ..Self::default() }
    }
}

impl Dos {
    pub fn private(
        self,
        private: Option<llrm_mir::target::PrivateConvention>,
    ) -> Self {
        Self { private, ..self }
    }

    /// With the conventions the description states.
    pub fn calling(
        self,
        calling: Option<&'static llrm_target::calling::Calling>,
    ) -> Self {
        Self { calling, ..self }
    }

    /// On the CPU whose instruction forms cost `table` clocks, with
    /// `prefix` per operand-size prefix and `address_stall` more for an
    /// address-size one.
    pub fn priced(
        table: &[(String, i64)],
        prefix: i64,
        address_stall: i64,
        registers: i64,
        call_registers: i64,
        float_registers: i64,
    ) -> Self {
        let cost =
            |kind: &str| table.iter().find(|(one, _)| one == kind).unwrap_or_else(|| panic!("no price for {kind}")).1;
        let costs = DESCRIPTION.operations(&cost, prefix);
        let address_forms = address_forms(&costs, address_stall);
        Self {
            costs,
            registers,
            call_registers,
            float_registers,
            address_forms,
            far_access: FAR_ACCESS,
            private: None,
            calling: None,
            pin_tuning: PIN_TUNING.with(std::cell::Cell::get),
            constant_hoisting: false,
            recursive_inlining: None,
            inline_levels: [None; 3],
        }
    }
}

impl Machine for Dos {
    /// Real mode's C: a 16-bit `int` and `size_t`, under C's decorated symbols
    /// (`_sin@3`).
    fn library(&self) -> Option<std::rc::Rc<dyn llrm_mir::libfunc::Library>> {
        Some(std::rc::Rc::new(llrm_mir::libfunc::Cdecl { int_bits: 16, size_t_bits: 16 }))
    }

    /// LLVM prices 16-bit code with the i386 X86 model (`-code16`: the same
    /// subtarget, operand-size prefixes), and every CPU the target accepts
    /// reads the x87 tables as on m32 (`llrm_x86::tti`, T3).
    fn tti(&self) -> Option<std::rc::Rc<dyn llrm_mir::tti::Tti>> {
        let scales: std::collections::BTreeSet<i64> =
            self.address_forms.iter().flat_map(|form| form.scales.iter().copied()).collect();
        let scale_costs: Vec<(i64, i64)> = scales
            .into_iter()
            .filter_map(|scale| {
                let cheapest =
                    self.address_forms.iter().filter(|form| form.scales.contains(&scale)).map(|form| form.use_cost);
                Some((scale, cheapest.min()?))
            })
            .collect();
        // A scaled index is an instruction that forms the scaled register (the
        // `lea`) and the cost of the prefixed form it is used in, once for each
        // register scaled.
        let scaled_index_insns =
            scale_costs.iter().filter(|(scale, _)| *scale > 1).map(|(_, cost)| 1 + *cost).min().unwrap_or(0);
        let real = llrm_x86::tti::RealMode {
            scale_costs,
            registers: self.registers as u32,
            scaled_index_insns: scaled_index_insns as u32,
            huge_space: crate::spaces().huge,
            address_registers: native_address_registers(&self.address_forms),
            inline_size_guard: true,
            float_code_size_percent: 200,
            unroll_size_few_trips: (3, 30),
            // DEVIATE REC-1-M16 (owner x86-m16, exit 2027-03-13): none. The
            // copies of a recursive body (fib 60 -> 152 B, rectwo 80 -> 259 B,
            // frames 169 -> 338 B at -O2) end past Borland C's bytes (83, 104,
            // 251) for clocks that were already ahead of it.
            recursive_inlining: self.recursive_inlining,
            priced_self_inlining: self.recursive_inlining.map(|_| (4, 150)),
            loop_term_fold: true,
        };
        let layout = crate::layout();
        llrm_x86::tti::X86::described(layout.tti.as_deref()?, layout.llvm_cpu.as_deref()?).map(|one| {
            std::rc::Rc::new(one.in_real_mode(real).with_tuning(self.tuning())) as std::rc::Rc<dyn llrm_mir::tti::Tti>
        })
    }

    fn kept_stack_align(&self) -> Option<u64> {
        crate::stack_keeps().0
    }

    fn emitted_global_alignments(&self) -> Option<&'static str> {
        crate::emitted_global_alignments()
    }

    fn max_alloca_align(&self) -> Option<u64> {
        crate::stack_keeps().1
    }

    fn realigned_above(&self) -> Option<u64> {
        crate::realigned_above()
    }

    fn lowering(&self) -> Option<std::rc::Rc<dyn llrm_mir::lowering::Lowering>> {
        Some(std::rc::Rc::new(llrm_x86::lowering::X86 { is_64bit: false }))
    }

    fn private_convention(&self) -> Option<llrm_mir::target::PrivateConvention> {
        self.private.clone()
    }

    fn callee_pop(
        &self,
        convention: u32,
    ) -> Option<u32> {
        match self.calling {
            Some(calling) => calling.callee_pop(convention),
            None => (convention == 0).then_some(llrm_mir::opcode::FAST),
        }
    }

    fn stack_argument_bytes(
        &self,
        convention: u32,
        arguments: &[llrm_mir::target::Argument],
    ) -> Option<i64> {
        let found = self.calling?.by_number(convention)?;
        let kinds: Vec<_> = arguments.iter().map(|one| found.kind(*one, found.slot_bytes)).collect();
        Some(found.place(&kinds).stack_bytes)
    }

    fn spaces(&self) -> llrm_mir::spaces::Spaces {
        crate::spaces()
    }

    /// The description's foreign memory: `real16.toml` states it once.
    fn foreign_span(
        &self,
        selectors: (i64, i64),
        offsets: (i64, i64),
        width: i64,
    ) -> Option<(i64, i64)> {
        crate::machine::BUILT_IN.foreign_span(selectors, offsets, width)
    }

    fn costs(&self) -> OperationCosts {
        self.costs.clone()
    }

    fn keeps_division(
        &self,
        bits: u32,
        size: bool,
    ) -> bool {
        llrm_target::keeps_division(i64::from(bits / 8), size)
    }

    fn fills_by_pattern(&self) -> bool {
        true
    }

    fn tuning(&self) -> llrm_mir::target::Tuning {
        let table = (|| {
            if self.pin_tuning {
                return llrm_mir::target::Tuning::PIN;
            }
            llrm_mir::target::Tuning {
                // DEVIATE ROTATION-HEADER-M16 (owner x86-m16, review
                // 2027-01-14, exit 2027-03-13): at -Os a loop's header is
                // copied above it only where the copy is no bigger than the
                // branches it removes; the pin copies up to its header limit.
                rotation_header_priced_at_size: true,
                // DEVIATE PACK-PUSH (see `Tti::packs_words_by_push_at_size`).
                packs_words_by_push_at_size: true,
                rep_stos_unit_min: 2,
                max_stores_per_memset: 4,
                max_stores_per_memcpy: 2,
                max_stores_per_memmove: 2,
                // DEVIATE SD223/SD225 (real mode): a dword store is 4 bytes
                // (prefix, opcode, ModRM, disp8) against 13 for the fill (`lea
                // di`,
                // `mov es,ss`, `mov cx`, `rep stos`, the zero) that also takes
                // ax, cx and di from the code around it, so four; a dword load
                // and store pair is 8 bytes against about 16 for `rep movs`, so
                // two.
                max_stores_per_memset_opt_size: 4,
                max_stores_per_memcpy_opt_size: 2,
                max_stores_per_memmove_opt_size: 2,
                // Tuning constant fitted to sc.c, weapons, mdl and lru, not
                // derived.
                size_milliclocks_per_byte: 10_000,
                // The user's rate for m16 at speed (one clock is two bytes):
                // the
                // `timings.times` row the judge reads too.
                speed_milliclocks_per_byte: crate::timings::speed_milliclocks_per_byte(),
                price_fills: true,
                multiply_chains_at_speed: true,
                // DEVIATE LSR-SIZE-M16 (owner m16, exit 2026-12-31): at -Os LSR
                // orders formulae by x86 bytes, as m32 does
                // (`Tuning::lsr_size_order`). A global's base with the field
                // offset in the displacement (`[bx+4]`) over a biased base
                // (`_V+4`) saved 3 to 6 B in 11 -Os objects, none larger.
                // Measured 2026-12-02 against the pin's order: -Os +466 B over
                // 31 of 230 programs (worst jpeg_fixed +48 B); bench -O1 +68
                // B over 5 of 110 cells, -O2 and -O3 no cell.
                lsr_size_order: true,
                // DEVIATE SD446 (owner m16, exit 2026-12-31): in size-optimized
                // code a divide by a constant weighs its bytes at the size rate
                // against the multiply-high sequence; the pin's
                // `isIntDivCheap` is `minsize` alone
                // (https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/CodeGen/TargetLowering.h#L593).
                // At speed it cost parity qlight (Nib) -O2/-O3 2% clocks for
                // 25 B, and applies there no longer (12-04).
                divide_by_bytes: true,
                // DEVIATE DIV-LIVE-M16 (owner m16, exit 2026-12-31; no pin
                // hook, as DIV-LIVE): at
                // -O1 and -Os a divide by a constant keeps its `div` only while
                // at most three 16-bit words are live across it (six registers
                // less the three it pins); `div` pins eax, edx and a divisor
                // register, the reciprocal's `mul` only eax and edx. huge `%
                // 251` at -O1: +9 B and +21% clk with the divide kept
                // (2026-11-11).
                narrow_divide_live_limit: 3,
                narrow_divide_live_max_bits: 32,
                // -Os keeps every divide by measurement (2026-11-11, limits
                // 3..6: frames +11 B, matmul~init +8 B, huge +13% clk over the
                // kept divide).
                narrow_divide_live_at_size: false,
                // DEVIATE: real mode weighs code bytes over clocks at every
                // level, so the full unroll takes the pin's size threshold
                // (`OptSizeThreshold`,
                // 0) and no boost: the 8-trip loops of matmul and fpbench were
                //    2045 and 1350 bytes unrolled, 306 and 418 not.
                unroll_threshold: Some(0),
                unroll_max_percent_threshold_boost: Some(100),
                x87_stack_slots: Some(8),
                x87_share_negated_products: true,
                unroll_promotion_fits_x87_stack: true,
                x87_zero_fill_at_size: true,
                // DEVIATE SLOTS-LOOPWIDTH (owner greedy-subreg, exit
                // 2026-12-31): the pin's ColorSlot shares any two slots whose
                // ranges do not overlap. Here a word shares no slot a double
                // word holds through a loop, in size-optimized code only
                // (`Profile::slots_loop_width_rule`): without it 2 of
                // 194 -Os bench cells grow (jpeg_fixed.nib +6 B,
                // jpeg_single.nib +5) and 4 shrink by 2 (12-21); at speed it
                // cost priced clocks (misaligned operands, 3 clk each) in 4 of
                // 6 -O2 bench cells (12-04).
                slots_loop_width_rule: true,
                // DEVIATE CARRY-SI-M16 (owner x86-m16, exit 2026-12-31): see
                // Tuning.
                carry_slot_indexes: false,
                // DEVIATE RA-CLK (owner x86-m16, exit 2027-03-31): see Tuning.
                address_reference_milliweight: 3000,
                // DEVIATE SPILL-FOLD (owner x86-m16, review 2027-01-14, exit
                // 2027-03-13): see Tuning.
                spill_fold: Some(llrm_mir::target::SpillFoldClocks {
                    read: self.costs.load,
                    update: (self.costs.memory_update - self.costs.add).max(0),
                    store: self.costs.store,
                    copy: self.costs.load.max(self.costs.store),
                    wide_copy: self.costs.prefix,
                }),
                // DEVIATE SUBREG-SPILL (owner x87, exit 2027-03-13): see
                // Tuning.
                folds_subreg_spills: true,
                // DEVIATE: the same bar for a partial unroll: the O3
                // unroll-and-jam (partial and runtime on) copied matmul's outer
                // body, 455 code bytes against 297, past Borland C's 298.
                unroll_partial_threshold: Some(0),
                // DEVIATE: the -O3 non-trivial unswitch copies the loop; the
                // byte bar holds at every level, so no candidate is cheap
                // enough (queens 178 -> 229 bytes, Borland C 172).
                unswitch_threshold: Some(0),
                // DEVIATE: bytes over clocks at every level: the inliner's bar
                // is the pin's `OptSizeThreshold`, 50, not 225.
                // jpeg_single.nib: 3178 instructions in 6 procedures at 225,
                // 1559 in 10 at 50 (main 1703).
                inline_threshold: Some(50),
                // DEVIATE: bytes over clocks at -O2 too: a callee that stays is
                // not copied into a speed caller where it grows the code (D11).
                // qlight c: `ls_scale_byte` x4, 376 -> 185 B. Open rows, clocks
                // above 854bb7efc4 (numbered, owner w10): parity/qlight c +19,
                // branch c +16, qmove c +41, qbsp c +36, sum_three c +2. Cause:
                // a constant `imul` where main has a shift chain (the pin keeps
                // imul; a priced chain measured 2 to 3 B per clock, not worth
                // it), and frame reloads in sum_three. Exit 2026-11-30: the
                // bytes those rows hold above main recovered by the register
                // allocator, then re-price the chain.
                // DEVIATE M16-JT-DENSITY (owner llrm-target-x86-m16, exit
                // 2026-12-31): a jump table pays from 40% of its range filled
                // at every level, as the pin asks only tuned for size (10%
                // otherwise): an entry is 2 B and a compare-and-branch about as
                // many, so a table 14% full is bytes lost for no clock won.
                // jpeg_fixed and jpeg_single -O1: four cases over 28 values, a
                // 56 B table, data +58 B and +60 B over bcc.
                // Measured 2026-12-03 against 10%: -O1 to -O3 +219 to +326 B
                // of code in 8 bench cells, clocks unchanged; -Os unchanged.
                min_jump_table_density: Some(40),
                // M16-KEEPDISP-1 (closed: the blanket refusal is gone): a
                // constant offset is a displacement of the access at m16;
                // behind a sunk phi it costs an add and a register
                // (qbsp `r_point_leaf`: two
                // `[bx+si+2|4]` loads became an index select, +6 B, +36 clk).
                // The flag tells SimplifyCFG's sink the offsets fold; the sink
                // prices it (`displacement_sink_pays`), so a long common tail
                // still sinks (`r_recursive_world_node` 194 -> 176).
                keep_constant_displacements: true,
                frame_slot_is_free_base: true,
                // DEVIATE EXT-LOAD-COST (owner llrm-target-x86-m16, exit
                // 2027-03-31): see
                // `Tuning::ext_load_extra_clocks`.
                ext_load_extra_clocks: (self.costs.extend - self.costs.load).max(0),
                lsr_address_fewest_registers: true,
                // DEVIATE M16-SD103-OS (owner llrm-target-x86-m16, review
                // 2027-01-14, exit 2027-03-13, measured 2026-12-19 on/off at
                // -Os: bench -356 B, corpus -254 B): byte registers are scarce
                // at every level, not only at optsize (SD103): merged,
                // sieve's `i*i >= n || i >= 32` is a
                // `setcc` pair and an `or` that took `bp` addressing out of the
                // loop; split, sieve bq16 -O2 is 8780 -> 8436 memory operands.
                split_merged_conditions: true,
                // DEVIATE LFTR1 (owner anyisa, review 2026-12-20):
                // see `Tuning::lftr_any_stride`.
                lftr_any_stride: true,
                // D13: the units undercount a 16-bit copy (inlinecost.rs).
                inline_dying_credit_at_os: false,
                // DEVIATE BFS-1 (owner x86-m16, exit 2026-12-31):
                // see `Tuning::cold_site_ignores_sinks`.
                cold_site_ignores_sinks: true,
                read_only_in_code: true,
                ..llrm_mir::target::Tuning::PIN
            }
        })();
        let [inline_threshold_o1, inline_threshold_o2, inline_threshold_o3] = self.inline_levels;
        llrm_mir::target::Tuning {
            constant_hoisting: self.constant_hoisting,
            inline_threshold_o1,
            inline_threshold_o2,
            inline_threshold_o3,
            ..table
        }
    }

    fn size_costs(&self) -> OperationCosts {
        // The by-pieces ratios are the CPU's, whichever table prices the rest.
        OperationCosts {
            pieces_set: self.costs.pieces_set,
            pieces_clear: self.costs.pieces_clear,
            pieces_set_size: self.costs.pieces_set_size,
            pieces_clear_size: self.costs.pieces_clear_size,
            huge_fill: llrm_x86::helpers::huge_fill(1).map_or(0, |routine| routine.code.len() as i64),
            huge_copy: [false, true]
                .into_iter()
                .filter_map(|down| llrm_x86::helpers::huge_copy(down).ok())
                .map(|routine| routine.code.len() as i64)
                .min()
                .unwrap_or(0),
            ..DESCRIPTION.size_costs()
        }
    }

    fn registers(&self) -> i64 {
        self.registers
    }

    fn call_registers(&self) -> i64 {
        self.call_registers
    }

    fn float_registers(&self) -> i64 {
        self.float_registers
    }

    fn far_access_registers(&self) -> i64 {
        self.far_access
    }

    fn segment_registers(&self) -> i64 {
        SEGMENT_REGISTERS
    }

    /// DEVIATE: under `-Os` a header is copied only when it has four
    /// instructions or fewer (`RotationMaxHeaderSize` is 16 in the pin,
    /// `hasMinSize` alone lowers it; LoopRotation.cpp#L80-L85). Fitted,
    /// sweep-confirmed: code bytes m16 -Os, corpus 65 modules + 71 vsgcc
    /// programs, by limit: 16 = 262435 + 14831, 4 = 262098 + 14745 (-337 B,
    /// -86 B) with no object larger than at 16; 3 and 2 save more (261979,
    /// 260491) but x_mergesort +21 and, at 2, x_base64 +23 and corpus module
    /// +20. Not derived from the sheet: a copied header (cmp + jcc, 4 B or
    /// more) outweighs the 2-3 B jmp rotation removes, so the gain is the
    /// follow-on (an unrotated counted loop loses its SCEV trip count, a
    /// `div` appears; sum loop: 21 B rotated, 23 B with -fno-tree-ch). Exit
    /// 2026-11-20: a priced follow-on replaces the 4, or the pin's 16
    /// returns.
    fn size_rotation_header_limit(&self) -> Option<u32> {
        Some(4)
    }

    fn two_address(&self) -> bool {
        true
    }

    fn address_registers(&self) -> i64 {
        (word_bases().len() + WORD_INDEXES.len()) as i64
    }

    fn address_forms(&self) -> Vec<AddressForm> {
        self.address_forms.clone()
    }

    /// The description's: `real16.toml` states when an access faults.
    fn load_may_trap(
        &self,
        width: u64,
        align: u64,
    ) -> bool {
        crate::machine::BUILT_IN.access_may_trap(width, align)
    }

    /// A far pointer (`p1`) whose offset is below one selector step: 64K
    /// from it, less that step's last byte, never carries.
    fn huge_window(&self) -> Option<(u32, i64)> {
        let step = 1_i64 << (16 - crate::machine::BUILT_IN.huge_shift()?);
        Some((crate::spaces().far, (1 << 16) - (step - 1)))
    }

    /// The description's: `real16.toml` states each device's reach.
    fn port_touches_memory(
        &self,
        ports: (i64, i64),
    ) -> bool {
        crate::machine::BUILT_IN.port_memory(ports) != crate::machine::PortMemory::None
    }
}

/// The two indexed addresses real mode has. A word one is bx or bp plus si
/// or di, and bp is the frame: one register pairs with at most two others.
/// An address-size prefix buys any register as base or index, scaled by
/// 1, 2, 4 or 8, for `costs.prefix` and `address_stall` more a use and an
/// extension of the index to a dword.
pub fn address_forms(
    costs: &OperationCosts,
    address_stall: i64,
) -> Vec<AddressForm> {
    vec![
        // BX is the base and SI and DI the indices: BP is the frame's.
        AddressForm {
            partners: Some(2),
            bases: Some(1),
            indices: Some(2),
            ..AddressForm::new(2, BTreeSet::from([1]), 0, 0, 0, false, None).expect("no fallback to disagree")
        },
        AddressForm::new(4, BTreeSet::from([1, 2, 4, 8]), 1, costs.prefix + address_stall, costs.extend, true, None)
            .expect("no fallback to disagree"),
    ]
}

/// The registers the cheapest address form names: its base class and its
/// index class (the frame's register is in neither); none where the form has
/// no classes.
fn native_address_registers(forms: &[AddressForm]) -> Option<u32> {
    let native = forms.iter().filter(|form| !form.secondary).min_by_key(|form| form.use_cost)?;
    Some((native.bases? + native.indices?) as u32)
}

/// `arch`'s (one of `timings::ARCHS`) price of each operation, as the
/// instructions lowering picks for it.
pub fn costs(arch: &str) -> OperationCosts {
    let at = timings::ARCHS.iter().position(|one| *one == arch).expect("a listed arch");
    OperationCosts {
        pieces_set: timings::SET_RATIO[at],
        pieces_clear: timings::CLEAR_RATIO[at],
        pieces_set_size: timings::SET_RATIO_SIZE[at],
        pieces_clear_size: timings::CLEAR_RATIO_SIZE[at],
        jump_table: timings::JUMP_TABLE[at],
        cache_line: timings::CACHE_LINE[at],
        line_fill_clocks: timings::LINE_FILL_CLOCKS[at],
        ..DESCRIPTION.operations(&|kind| timings::COST[kind][at], timings::PREFIX[at])
    }
}

/// Bytes of `op r, r` on `width`-byte registers; a dword runs under the 66h
/// prefix.
pub fn register_bytes(width: i64) -> i64 {
    llrm_x86::encoding::register_bytes(width, 2)
}

/// Bytes of a shift of a `width`-byte register by `count`.
pub fn shift_bytes(
    count: i64,
    width: i64,
) -> i64 {
    llrm_x86::encoding::shift_bytes(count, width, 2)
}

/// Bytes of `imul r, r, number` on `width`-byte registers.
pub fn imul_immediate_bytes(
    number: i64,
    width: i64,
) -> i64 {
    llrm_x86::encoding::imul_immediate_bytes(number, width, 2)
}

#[cfg(test)]
mod tests {
    use llrm_mir::target::Machine;

    use super::Dos;

    /// The x87 byte rows were a flat 6: a register `faddp` (2 B encoded) priced
    /// at 3x, and the memory operand of `fadd m` at 0 (`x87_add_m` =
    /// `x87_add`), so folding a load looked free at -Os. A register form is
    /// the integer register row.
    #[test]
    fn m16_x87_byte_rows_split_register_and_memory_forms() {
        let sizes = super::DESCRIPTION.size_costs();
        // Mean encoded bytes of the 16 float bench programs at -Os, per form.
        for (form, estimate, measured) in [
            ("register add", sizes.float_add, 2.00),
            ("fld m", sizes.float_load, 3.28),
            ("fstp m", sizes.float_store, 2.92),
            ("add m", sizes.float_add + sizes.float_load_folded, 3.69),
            ("fstp st", sizes.float_release, 2.00),
        ] {
            let ratio = estimate as f64 / measured;
            assert!((0.85..=2.15).contains(&ratio), "{form}: {estimate} B estimated, {measured} B encoded");
        }
        assert_eq!(sizes.float_add, sizes.add, "a register x87 add is the integer register row");
        assert!(sizes.float_load_folded > 0, "a memory operand costs bytes over the register form");
    }

    /// BASIC's convention (MIR's cc 1000, `pascal far`) had no row in
    /// calling.toml, so the DAG path took a call of it to destroy every
    /// register, SI and DI too, and spilled the pointer it kept in SI (the
    /// ABI's contract kept them). The row states what it destroys.
    #[test]
    fn basic_has_a_calling_row_that_keeps_si_and_di() {
        use llrm_target::Target;
        let found = super::super::M16.calling().by_number(llrm_mir::opcode::BASIC).expect("a row for cc 1000");
        assert_eq!(found.cc.as_deref(), Some("basic"));
        assert!(found.clobbered.iter().all(|name| !matches!(name.as_str(), "si" | "di")), "{:?}", found.clobbered);
        assert!(found.clobbered.iter().any(|name| name == "bx"), "{:?}", found.clobbered);
    }

    /// An address in real mode is a base (bx) and an index (si or di), the
    /// frame's bp in neither: three registers, where six hold values. LSR's
    /// pressure on the address class read the six.
    #[test]
    fn the_cheapest_address_form_names_three_registers_of_six() {
        let costs = super::costs("486");
        let dos = Dos { address_forms: super::address_forms(&costs, 1), costs, ..Dos::default() };
        let tti = dos.tti().expect("m16 states its cost model");
        assert_eq!((tti.address_registers(), tti.number_of_gpr_registers()), (3, 6));
    }

    /// LSR reads the addressing hooks of the model: real mode's `[bx+si]` is
    /// free, a scaled or any-register address pays the prefix and its stall,
    /// and a value sits in one of six registers. The 32-bit mode's model made
    /// every second register cost 1 and counted eight.
    #[test]
    fn the_model_reads_real_modes_addressing_and_registers() {
        let costs = super::costs("486");
        let dos = Dos { address_forms: super::address_forms(&costs, 1), costs, ..Dos::default() };
        let tti = dos.tti().expect("m16 states its cost model");
        let cost = |scale| tti.scaling_factor_cost(false, 0, true, scale).value;
        assert_eq!((cost(0), cost(1)), (0, 0), "plain and bx+si are free");
        assert_eq!((cost(2), cost(4), cost(8)), (2, 2, 2), "the prefix (1) and the stall (1)");
        for scale in [2, 4, 8] {
            assert!(tti.is_legal_addressing_mode(false, 0, true, scale), "scale {scale} is the prefixed form");
        }
        assert_eq!(tti.scaled_index_insns(), 3, "the lea, the prefix and the stall, once for each scaled register");
        let costs = super::costs("486");
        let dos = Dos { address_forms: super::address_forms(&costs, 0), costs, ..Dos::default() };
        let scaled = dos.tti().expect("m16 states its cost model").scaled_index_insns();
        assert_eq!(scaled, 2, "the lea and the prefix: no address stall");
        assert!(!tti.is_legal_addressing_mode(false, 1 << 16, true, 1), "a displacement is 16 bits");
        assert_eq!(tti.number_of_gpr_registers(), 6);
    }

    /// A huge pointer's offset carries into its selector: `[base + index]` and
    /// a displacement are not addressing modes there, while a far pointer's
    /// are the ordinary ones.
    #[test]
    fn a_huge_pointer_is_addressed_by_one_register_and_a_far_one_as_usual() {
        let costs = super::costs("486");
        let dos = Dos { address_forms: super::address_forms(&costs, 1), costs, ..Dos::default() };
        let tti = dos.tti().expect("m16 states its cost model");
        let (huge, far) = (crate::spaces().huge.expect("m16 has a huge space"), crate::spaces().far);
        assert!(tti.is_legal_addressing_mode_in(huge, false, 0, true, 0), "the pointer itself");
        assert!(!tti.is_legal_addressing_mode_in(huge, false, 0, true, 1), "no index");
        assert!(!tti.is_legal_addressing_mode_in(huge, false, 2, true, 0), "no displacement");
        assert!(tti.is_legal_addressing_mode_in(far, false, 2, true, 1), "a far pointer takes both");
    }

    /// Dos prices at the 486's clocks: a 16-bit divide and multiply, and a
    /// fill's setup around `rep stos`.
    #[test]
    fn dos_prices_the_486() {
        let costs = Dos::default().costs();
        assert_eq!((costs.divide, costs.multiply, costs.prefix, costs.fill_cell), (24, 13, 1, 4));
    }

    /// A word address is one of three registers and unscaled; a prefixed one
    /// scales any register by 1, 2, 4 or 8 for a clock a use on the 486.
    #[test]
    fn dos_states_its_address_forms() {
        let forms: Vec<_> = Dos::default()
            .address_forms()
            .iter()
            .map(|one| {
                (one.index_width, one.scales.iter().copied().collect::<Vec<_>>(), one.use_cost, one.address_registers())
            })
            .collect();
        assert_eq!(forms, [(2, vec![1], 0, Some(3)), (4, vec![1, 2, 4, 8], 1, None)]);
    }
}

#[cfg(test)]
mod encoding_tests {
    use super::{imul_immediate_bytes, register_bytes, shift_bytes};

    /// The coarse table and the exact helpers agree on a word, so `size_costs`
    /// read what isel's -Os pricing reads.
    #[test]
    fn the_size_table_and_the_encodings_agree_on_a_word() {
        // Twice the instruction: an operation is the instruction and what goes
        // around it.
        let doubled = |kind: &str| super::DESCRIPTION.bytes(kind).expect("opcosts.txt has the bytes");
        assert_eq!(
            (doubled("alu_rr"), doubled("mov_rr"), doubled("shift_ri")),
            (2 * register_bytes(2), 2 * register_bytes(2), 2 * shift_bytes(2, 2))
        );
    }

    /// The byte prices MIR decides inlining and the calling convention by: a
    /// call is its 5 bytes and each argument word 2 more (push and
    /// cleanup), a cleanup by pop is 1 a word against `add sp` 3, and `ret
    /// N` 2 over `ret`; any other operation is its instruction's bytes
    /// twice, the instructions an operation becomes. In clocks an argument is
    /// its store and load.
    #[test]
    fn the_size_costs_are_the_bytes_of_the_code_an_operation_becomes() {
        use llrm_mir::target::Machine;
        let dos = super::Dos::default();
        let sized = dos.size_costs();
        assert_eq!((sized.call, sized.argument, sized.pop, sized.adjust, sized.return_pops), (5, 2, 1, 3, 2));
        let bytes = |kind: &str| super::DESCRIPTION.bytes(kind).expect("opcosts.txt has the bytes");
        assert_eq!(
            (sized.load, sized.store, sized.add, sized.branch),
            (bytes("mov_rm"), bytes("mov_mr"), bytes("alu_rr"), bytes("jcc"))
        );
        let clocks = dos.costs();
        assert_eq!(clocks.argument, clocks.load + clocks.store);
    }

    /// `lea` in real mode is 3 bytes in words (`8D 40 07`), 5 as dwords behind
    /// both prefixes (`67 66 8D 40 07`) and 6 with a base, an index and a
    /// displacement (`67 66 8D 44 01 07`; jwasm). The table priced every dword
    /// form at the word form plus the prefixes, 8 of its unit (twice the
    /// bytes): inc + add (5 bytes) lost to the six-byte `lea`.
    #[test]
    fn a_lea_is_priced_at_its_encoding_by_width_and_parts() {
        use llrm_mir::target::{LeaParts, Machine, three_operand, three_operand_of};
        let sized = super::Dos::default().size_costs();
        let forms = super::address_forms(&sized, 0);
        let price = |width, word| three_operand(&sized, &forms, width, 2, 1, word).expect("a form");
        let three = three_operand_of(&sized, &forms, 4, 2, false, LeaParts { scale: 1, count: 3, indexed: true })
            .expect("a form");
        assert_eq!((price(2, true), price(4, false), three), (2 * 3, 2 * 5, 2 * 6));
    }

    /// A fill's bytes are the instructions it becomes as encoded: `rep stos`
    /// 2, `push es` and `pop es` 1 each, two 3-byte loads of a word. The
    /// doubled `mov_ri` estimate made it 18, which the loop-idiom pass then
    /// cut by a fitted three quarters.
    #[test]
    fn a_fill_is_priced_at_its_encoded_bytes() {
        use llrm_mir::target::Machine;
        assert_eq!(super::Dos::default().size_costs().fill, 2 + 2 + 2 + 3 + 3);
    }

    /// The shared call price is read off the 486 table and the byte table:
    /// the call, the return and two argument words, in clocks and in bytes.
    #[test]
    fn the_call_price_of_two_arguments_is_the_486_tables_call_return_and_words() {
        use llrm_mir::target::Machine;
        let dos = super::Dos::default();
        let clocks = super::costs("486");
        let price = llrm_mir::callprice::CallPrice::new(&clocks, &dos.size_costs(), 2, 500);
        assert_eq!((clocks.call, clocks.return_, clocks.argument), (18, 13, 2));
        assert_eq!((price.clocks, price.bytes), (18 + 13 + 2 * 2, 5 + 1 + 2 * 2));
        assert!(price.pays(305.0, 62.0, 1.0) && !price.pays(30.0, 62.0, 1.0));
    }

    /// A dword takes 66h, a shift by one is D1, and `imul` takes a byte
    /// immediate only where it fits.
    #[test]
    fn a_dword_form_has_the_operand_size_prefix() {
        assert_eq!((register_bytes(2), register_bytes(4)), (2, 3));
        assert_eq!((shift_bytes(1, 4), shift_bytes(3, 4), shift_bytes(1, 2)), (3, 4, 2));
        assert_eq!((imul_immediate_bytes(6, 4), imul_immediate_bytes(446, 4), imul_immediate_bytes(446, 2)), (4, 7, 4));
    }
}
