//! The x86-64 target: flat, one 64-bit pointer, System V AMD64, ELF.
//! Its descriptions are the files beside this one; this answers what they
//! cannot say.

include!(concat!(env!("OUT_DIR"), "/effects.rs"));
include!(concat!(env!("OUT_DIR"), "/register_info.rs"));

use std::sync::LazyLock;

use llrm_lir::registers::RegId;
use llrm_mir::target::{AddressForm, OperationCosts};
use llrm_target::CostModel;
use llrm_target::machine::Machine;

/// A Linux user program: flat, no ports.
/// `Tuning::trial_insts_max` of the m64 target.
pub const TRIAL_INSTS_MAX: usize = 2000;

pub const LINUX64: &str = include_str!("../../../../machine/platform/linux/flat64.toml");

/// The processors flat code is priced for: the columns of `timings.times`.
pub static CPUS: LazyLock<Vec<&'static str>> = LazyLock::new(|| TIMINGS.cpus());

/// The data layout and address spaces: `machines/datalayout.toml`.
pub const DATALAYOUT_TOML: &str = include_str!("machines/datalayout.toml");

/// `DATALAYOUT_TOML`, parsed once.
static LAYOUT: LazyLock<llrm_target::layout::Layout> =
    LazyLock::new(|| llrm_target::layout::Layout::parse(DATALAYOUT_TOML).expect("x86-64 datalayout.toml parses"));

/// The calling conventions: `calling.toml`.
static CALLING: LazyLock<llrm_target::calling::Calling> = LazyLock::new(|| {
    llrm_target::calling::Calling::parse(include_str!("machines/calling.toml")).expect("calling.toml parses")
});

/// Their names, the first being the language's own.
static CONVENTIONS: LazyLock<Vec<&'static str>> = LazyLock::new(|| CALLING.names());

/// The x86-64 target's layout.
pub fn layout() -> llrm_target::layout::Layout {
    LAYOUT.clone()
}

/// The x86-64 target as `llrm-driver` names it.
pub struct M64;

/// The registers and the address forms the descriptions state.
static REGISTERS: LazyLock<std::sync::Arc<Vec<llrm_target::registers::Register>>> =
    LazyLock::new(|| llrm_target::registers::file(include_str!("registers.regs")).expect("registers.regs parses"));

/// How flat operations are priced from the instruction forms: `opcosts.txt`.
static OPCOSTS: LazyLock<llrm_target::opcosts::Description> = LazyLock::new(|| {
    llrm_target::opcosts::Description::parse(include_str!("opcosts.txt")).expect("opcosts.txt parses")
});

/// DEVIATE THROUGHPUT (owner x86-m64, exit 2027-03-10): unreached at m64 since
/// `unroll_milliclocks_per_byte` is 0 (0 of 124 QB modules at O1..Os, 0 bench
/// programs, counted 2026-12-10); the x86-64 column's
/// processor resources (`machine/tune/x86/x86-64.toml` `[schedule]`, the pin's
/// SandyBridgeModel) and latencies, each operation the sum of its forms as the
/// clock table is. A form the schedule does not list occupies no resource.
static THROUGHPUT: LazyLock<llrm_mir::target::Throughput> = LazyLock::new(|| {
    let table = TIMINGS.cpu("x86-64").expect("timings.times states the x86-64 column");
    let find = |rows: &[(String, i64)], form: &str| rows.iter().find(|(one, _)| one == form).map(|(_, value)| *value);
    let latency = |form: &str| 1000 * find(&table.latency, form).or_else(|| find(&table.clocks, form)).unwrap_or(1);
    let text = llrm_target::tune::X86
        .iter()
        .find(|(name, _)| *name == "x86-64")
        .map(|(_, text)| *text)
        .expect("the x86-64 tune file");
    llrm_target::schedule::Schedule::parse(text)
        .expect("x86-64.toml's [schedule] parses")
        .throughput(table.issue, OPCOSTS.operations(&latency, 0), &|price| OPCOSTS.operations(price, 0))
});

/// The CPUs' timings: `timings.times`.
static TIMINGS: LazyLock<llrm_target::timings::Timings> = LazyLock::new(|| {
    llrm_target::timings::Timings::parse_tuned(include_str!("timings.times"), llrm_target::tune::X86)
        .expect("timings.times parses")
});

static ADDRESS_FORMS: LazyLock<Vec<AddressForm>> = LazyLock::new(|| {
    llrm_target::addressing::forms(include_str!("machines/datalayout.toml")).expect("datalayout.toml parses")
});

impl llrm_target::Target for M64 {
    fn fixed_copies_at(&self) -> llrm_target::FixedCopiesAt {
        llrm_target::FixedCopiesAt::AfterScheduler
    }

    fn copies_in_selection_order(&self) -> bool {
        true
    }

    fn objects(&self) -> &'static dyn llrm_debug::DebugObjectTarget {
        &llrm_x86::mc::X86Objects
    }

    fn debug_target(&self) -> llrm_debug::DebugTarget {
        llrm_x86::mc::fixup::debug_target(64)
    }

    fn dialect(&self) -> &'static llrm_target::instr::Dialect {
        llrm_x86::instructions::dialect()
    }

    /// SSE holds a float at its own size.
    fn float_width(
        &self,
        bytes: u32,
    ) -> u32 {
        bytes
    }

    fn move_bytes(&self) -> Option<llrm_target::MoveBytes> {
        Some(llrm_target::MoveBytes {
            plain: 4,
            copy: llrm_x86::encoding::copy_move_bytes,
            literal: llrm_x86::encoding::literal_move_bytes,
        })
    }

    fn register_op_bytes(
        &self,
        width: i64,
    ) -> i64 {
        llrm_x86::encoding::register_bytes(width, 4)
    }

    fn shift_op_bytes(
        &self,
        count: i64,
        width: i64,
    ) -> i64 {
        llrm_x86::encoding::shift_bytes(count, width, 4)
    }

    fn multiply_immediate_bytes(
        &self,
        number: i64,
        width: i64,
    ) -> i64 {
        llrm_x86::encoding::imul_immediate_bytes(number, width, 4)
    }

    fn register_named(
        &self,
        name: &str,
    ) -> llrm_lir::registers::RegId {
        llrm_x86::calling::register(name)
    }

    fn convention_results(
        &self,
        convention: &llrm_target::calling::Convention,
        width: u32,
    ) -> Vec<llrm_lir::registers::RegId> {
        llrm_x86::calling::results(convention, width)
    }

    fn convention_callee_saved(
        &self,
        convention: &llrm_target::calling::Convention,
    ) -> Vec<(llrm_lir::registers::RegId, llrm_lir::registers::RegId)> {
        llrm_x86::calling::callee_saved(convention)
    }

    fn registers(&self) -> &'static llrm_lir::registers::Info {
        &REGISTER_INFO
    }

    fn selects_by_dag(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "x86-m64"
    }

    fn machine(&self) -> Machine {
        Machine::parse(LINUX64, TIMINGS.default_cpu().expect("timings.times states a default CPU"))
            .expect("the Linux description parses")
            .with_layout(layout())
    }

    fn flat_foreign(&self) -> llrm_target::Foreign {
        static FOREIGN: LazyLock<Vec<(i64, i64)>> = LazyLock::new(|| M64.machine().flat_foreign());
        llrm_target::Foreign(|| &FOREIGN)
    }

    fn flat_ports(&self) -> llrm_target::PortTable {
        static PORTS: LazyLock<Vec<llrm_target::machine::Port>> = LazyLock::new(|| M64.machine().ports);
        llrm_target::PortTable(|| &PORTS)
    }

    fn cpus(&self) -> &'static [&'static str] {
        &CPUS
    }

    fn conventions(&self) -> &'static [&'static str] {
        &CONVENTIONS
    }

    fn runtime(
        &self,
        language: &str,
    ) -> Option<llrm_target::runtime::Description> {
        match language {
            "c" => Some(llrm_target::runtime::Description {
                directory: concat!(env!("CARGO_MANIFEST_DIR"), "/../../../runtime/hosted/x86-m64"),
                text: include_str!("../../../../runtime/hosted/x86-m64/c.toml"),
                files: &[],
            }),
            _ => None,
        }
    }

    fn calling(&self) -> &'static llrm_target::calling::Calling {
        &CALLING
    }

    fn layout(&self) -> llrm_target::layout::Layout {
        LAYOUT.clone()
    }

    fn address_roles(&self) -> llrm_mir::spaces::Spaces {
        LAYOUT.spaces.roles
    }

    /// An argument takes a dword at least: `calling.toml`'s.
    fn stack_slot_bytes(&self) -> i64 {
        CALLING.native().slot_bytes
    }

    fn aligned_calls(&self) -> bool {
        CALLING.native().aligned_calls
    }

    fn stack_alignment(&self) -> i64 {
        CALLING.native().stack_alignment.unwrap_or(CALLING.native().slot_bytes)
    }

    fn frame_register(&self) -> RegId {
        llrm_x86::calling::frame(CALLING.native())
    }

    fn callee_pops(&self) -> bool {
        CALLING.conventions.iter().any(|one| one.cleanup == llrm_target::calling::Cleanup::Callee)
    }

    fn frame_optional(&self) -> bool {
        CALLING.native().frame_optional
    }

    fn frame_saved_first(&self) -> bool {
        CALLING.native().frame_saved_first
    }

    fn frame_enter(&self) -> bool {
        CALLING.native().frame_enter
    }

    fn frame_slot_scratch(&self) -> Option<(RegId, RegId)> {
        let (push, pop) = CALLING.native().frame_slot_scratch.as_ref()?;
        Some((llrm_x86::calling::register(push), llrm_x86::calling::register(pop)))
    }

    /// `GR32_NOSP`/`GR64_NOSP`'s caller-saved registers, in the pin's order.
    fn frame_slot_pop_order(&self) -> Vec<RegId> {
        vec![RegId::RAX, RegId::RCX, RegId::RDX, RegId::RSI, RegId::RDI, RegId::R8, RegId::R9, RegId::R10, RegId::R11]
    }

    fn frame_wrap_split_size(&self) -> bool {
        CALLING.native().frame_wrap_split_size
    }

    fn frame_object_aligned(&self) -> bool {
        CALLING.native().frame_object_aligned
    }

    fn frame_red_zone(&self) -> i64 {
        CALLING.native().frame_red_zone
    }

    /// Past EBP and the return address; there is no far call.
    fn first_argument_offset(
        &self,
        far: bool,
    ) -> i64 {
        llrm_x86::calling::first_argument_offset(CALLING.native(), far)
    }

    /// Flat: no segments, one model.
    fn object(&self) -> llrm_target::object::ObjectFormat {
        static OBJECT: std::sync::LazyLock<llrm_target::object::ObjectFormat> = std::sync::LazyLock::new(|| {
            llrm_target::object::ObjectFormat::parse(include_str!("machines/object.toml"))
                .expect("x86-64 object.toml parses")
        });
        OBJECT.clone()
    }

    fn return_address_bytes(
        &self,
        far: bool,
    ) -> i64 {
        llrm_x86::calling::return_address_bytes(CALLING.native(), far)
    }

    fn stack_pointer(&self) -> RegId {
        llrm_x86::calling::stack(CALLING.native())
    }

    fn string_roots(&self) -> Option<llrm_target::StringRoots> {
        Some(llrm_x86::registers::STRING_ROOTS)
    }

    fn x87_stack_top(&self) -> Option<RegId> {
        Some(llrm_x86::registers::X87_TOP)
    }

    fn asm_register(
        &self,
        name: &str,
    ) -> llrm_target::inline_asm::AsmRegister {
        llrm_x86::constraints::asm_register(name)
    }

    fn inline_asm(&self) -> Option<llrm_target::inline_asm::InlineAsm> {
        let mode = u8::try_from(self.layout().mode).expect("an x86 mode is 16, 32 or 64");
        Some(llrm_x86::constraints::inline_asm(mode, self.registers_text()))
    }

    /// What cdecl32 keeps, but the frame register.
    fn callee_saved(&self) -> Vec<(RegId, RegId)> {
        llrm_x86::calling::callee_saved(CALLING.native())
    }

    fn march(
        &self,
        name: &str,
    ) -> Option<&'static str> {
        TIMINGS.march(name)
    }

    fn marches(&self) -> Vec<&'static str> {
        TIMINGS.marches()
    }

    fn registers_text(&self) -> String {
        include_str!("registers.regs").to_owned()
    }

    fn forms_text(&self) -> String {
        llrm_x86::instructions::joined(include_str!("instructions/x86.instr"))
    }

    fn operand_bytes(&self) -> i64 {
        8
    }

    fn huge_fill_routine(
        &self,
        _cell: u32,
    ) -> Result<llrm_target::routines::HugeString, String> {
        Err("long mode has no huge pointers".to_owned())
    }

    fn huge_copy_routine(
        &self,
        _down: bool,
    ) -> Result<llrm_target::routines::HugeString, String> {
        Err("long mode has no huge pointers".to_owned())
    }

    fn divide_routine(
        &self,
        _signed: bool,
        _wide_divisor: bool,
    ) -> Result<llrm_target::routines::Divide, String> {
        Err("long mode divides 64 bits natively".to_owned())
    }

    fn default_cpu(&self) -> &'static str {
        TIMINGS.default_cpu().expect("timings.times states a default CPU")
    }

    /// X86ISelLowering.cpp: `setPrefFunctionAlignment(Align(16))`.
    fn pref_function_alignment(&self) -> u8 {
        4
    }

    /// X86ISelLowering.cpp: `setPrefLoopAlignment(Align(16))`.
    fn pref_loop_alignment(&self) -> u8 {
        4
    }

    /// The pin's x86-64 tuning has `TuningFast15ByteNOP`: X86AsmBackend's
    /// `getMaximumNopSize` is 15, one instruction for a pad of up to 15 bytes
    /// (the 10-byte form behind `0x66` prefixes). Ten made two instructions of
    /// a 14-byte pad, executed twice a call where the pad falls into the loop
    /// (rectwo -O1: +48k of 1.78M).
    fn max_nop_bytes(&self) -> u8 {
        15
    }

    fn cpu_table(
        &self,
        name: &str,
    ) -> Option<llrm_target::timings::CpuTable> {
        TIMINGS.cpu(name).cloned()
    }

    fn operation_costs(
        &self,
        price: &dyn Fn(&str) -> i64,
        prefix: i64,
    ) -> OperationCosts {
        // SSE2 is the baseline: a constant memset is stores of an xmm register.
        OperationCosts { memset_store: 16, ext_tsp_for_size: true, ..OPCOSTS.operations(price, prefix) }
    }

    fn register_capacity(&self) -> i64 {
        llrm_target::registers::allocatable(&REGISTERS) as i64
    }

    fn address_forms(
        &self,
        _: &OperationCosts,
        _: i64,
    ) -> Vec<AddressForm> {
        ADDRESS_FORMS.clone()
    }

    fn cost_model(&self) -> CostModel {
        |prices| {
            llrm_target::described_throughput(
                prices,
                Some(OPCOSTS.size_costs()),
                llrm_x86::tti::X86::of_cpu("x86-64")
                    .map(|one| {
                        one.with_tuning(llrm_mir::target::Tuning {
                            inline_size_guard_at_size: true,
                            // DEVIATE OS-OUTLINE-TRIAL (owner
                            // llrm-target-m68k, exit 2026-12-31): see Tuning.
                            // The pin inlines these copies too.
                            inline_outline_trial_at_size: true,
                            inline_outline_trial_max_callees: Some(8),
                            // DEVIATE LATE-MEMCPYOPT-SIZE (owner x86-m32-b,
                            // exit 2026-12-12): see Tuning. QB m64 Os -119 B
                            // (synth -63, dialog -56), no file worse.
                            late_memcpyopt_at_size: true,
                            // DEVIATE SINK-COMMON-SIZE-M64 (owner x86-m64, exit
                            // 2026-12-31; pin SimplifyCFG.cpp
                            // sinkCommonCodeFromPredecessors in the late slot
                            // only, gcc cfgcleanup.c try_crossjump_bb): the m32
                            // entry; see `Tuning::sink_common_at_size`. QB
                            // synth.c m64 Os
                            // -23,386 B (`voice` 31,808 -> 8,620; gcc 27,346).
                            // Phi cost 1: unpriced, 13 of 14 QB programs retire
                            // 1.4-8.9% more instructions (row
                            // SINK-COMMON-SIZE-M64).
                            sink_common_at_size: true,
                            sink_common_phi_cost: 1,
                            // DEVIATE MEMSET-GAP (owner x86-m64,
                            // exit 2026-12-31): see Tuning.
                            memset_gap_merge_at_size: true,
                            // DEVIATE LFTR-SIZE (owner x86-m64): see Tuning.
                            lftr_size_budget: 1,
                            // DEVIATE IPRA-OS-TRIAL (owner x87, exit
                            // 2026-12-31): see Tuning.
                            ipra_trial_at_size: true,
                            // DEVIATE PHIOPT-ARM (owner x87, exit
                            // 2027-01-31, or when the pin's is within 0.2%
                            // instructions on sfm16_dbg m64 -O2): see
                            // `Tuning::phiopt_one_feeding_statement`; gcc's
                            // phiopt keeps a nested diamond. Measured
                            // 2026-12-01, pin's vs this: m64 sfm16_dbg
                            // +1.9..+2.3% instructions, loop_epilogue_sum
                            // +0.5..+0.9%, +16..+48 B; QB +16..+49 B.
                            phiopt_one_feeding_statement: true,
                            // DEVIATE SD443 (owner x86, exit 2026-12-31: a
                            // constant-argument pass after inlining, as gcc's
                            // IPA-CP): see the m32 entry; m64 -O2
                            // memory_expansion.c text -3281 B.
                            second_ipsccp: true,
                            // DEVIATE SD-DIVMAG (owner x86, exit 2027-03-10):
                            // the m32 entry at m64;
                            // see `Tuning::sdiv_by_magnitude`.
                            sdiv_by_magnitude: true,
                            // DEVIATE MERGEFUNC-OS-M64 (owner x86-m64, exit
                            // 2026-12-22): see `Tuning`. DEVIATE
                            // GVN-PRE-OPTSIZE, REP-MOVS-OS (owner x86, exit
                            // 2027-03-10): m32's -Os entries, see
                            // their `Tuning` fields. QB -Os 11-24: m64 -778 /
                            // -154 / -135 B, none crosses the best bar.
                            load_pre_off_at_size: true,
                            merge_functions_at_size: true,
                            rep_movs_at_size: true,
                            rep_movs_at_size_max: u64::MAX,
                            // DEVIATE REP-MOVS-SPEED (owner x86-m64): see
                            // Tuning.
                            rep_movs_at_speed_max: 8192,
                            // LLVM's order: `IVUsers` walks use lists.
                            lsr_users_in_use_list_order: true,
                            // DEVIATE IU1-PHI (owner x86-m64): see
                            // `Tti::lsr_phi_users_first`.
                            lsr_phi_users_first: true,
                            lsr_size_order: true,
                            // The pin's float-lane vector rows: see Tuning.
                            vector_float_costs: true,
                            // DEVIATE LSR-DROP-AT-SIZE (owner x86-m64): see
                            // Tuning.
                            lsr_drop_worse_at_size: true,
                            // Pin order: visitADD's or-disjoint, then
                            // pushAddIntoCmovOfConsts; see Tuning.
                            add_to_or_disjoint: true,
                            // DEVIATE LV-OS (owner x86-m64, exit 2026-12-31):
                            // see Tuning.
                            vectorize_at_size: false,
                            // The selector has `pcmp*`, `cmpps`, `cmppd` and
                            // the mask select.
                            vector_compares: true,
                            // DEVIATE LV-BW (owner x86-m64, exit 2027-03-31,
                            // row LV-BW): see Tuning.
                            interleave_groups: true,
                            maximize_vector_bandwidth: true,
                            // LI-18 (owner llrm-target-x86-m64-b): `bsr`/`bsf`
                            // are one instruction.
                            shift_loop_counts: true,
                            lsr_size_x86_64: true,
                            // DEVIATE X64-PIE-SCALE (owner
                            // llrm-target-x86-m64-b, exit 2027-03-10): see
                            // Tuning.
                            pie_scaled_symbol: true,
                            // DEVIATE X64-TRUTH-XOR (owner
                            // llrm-target-x86-m64-b, exit 2027-03-10): see
                            // Tuning.
                            truth_compare_xor: true,
                            // DEVIATE MUL-OS64 (owner x86-m64, exit
                            // 2026-12-31): the m32 MUL-OS entry at m64; gcc
                            // keeps the 3-byte `imul` at -Os where the pin
                            // makes `mov; shl; sub` (x * 31). Row MUL-OS64.
                            imul_at_size: true,
                            // DEVIATE SD447 (owner x86-m64, exit 2026-12-31):
                            // see Tuning.
                            imul_over_chains: true,
                            // DEVIATE INLINE-BARS-M64 (owner
                            // llrm-target-x86-m64-b, exit 2027-03-10): see
                            // `Tuning::inline_threshold_o1`. gcc's -O1 and -O2
                            // inline less than the pin's 225: QB m64 text was
                            // over the best of gcc and clang by 43390 B (O1, 94
                            // of 126 modules) and 28798 B (O2, 76). Rule: the
                            // smallest DefaultThreshold at which no bench
                            // program newly exceeds the best bar in
                            // instructions (the strict levels keep both axes at
                            // or under it). O1 112: +4210 B, 78 cells,
                            // instructions 0.806 of best; O2 150: +4865 B, 59
                            // cells, 0.947. `strings` bounds both: O1 100 puts
                            // it 1.5% and O2 125 and 138 put it 4.8% over best
                            // (its string calls are what the bar admits),
                            // though the bytes reach the bar there.
                            inline_threshold_o1: Some(112),
                            inline_threshold_o2: Some(150),
                            // TRIAL-CAP (`Tuning::trial_insts_max`), as
                            // m32: the pin builds once. A module with a
                            // function of more than `TRIAL_INSTS_MAX` IR
                            // instructions takes no -Os trial, each of which
                            // re-runs the mid-end over all of it.
                            trial_insts_max: Some(TRIAL_INSTS_MAX),
                            rep_stos_at_size: true,
                            rep_stos_at_size_max: u64::MAX,
                            // DEVIATE REP-STOS-UNIT (owner x86-m64): see
                            // `Tuning::rep_stos_priced_unit`. gcc fills a frame
                            // object with `rep stosb`.
                            rep_stos_priced_unit: true,
                            // DEVIATE UNROLL-OS-TRIAL-M64 (owner x86-m64, exit
                            // 2026-12-31): the m32 entry, see
                            // `Tuning::unroll_trial_at_size`. gcc completely
                            // peels a small loop at -Os when the code does not
                            // grow.
                            unroll_trial_at_size: Some(30),
                            // DEVIATE UNROLL-O1-M64 (owner x86-m64, exit
                            // 2026-12-31): the m32 entry, see
                            // `Tuning::unroll_never_grows_at_o1`.
                            unroll_never_grows_at_o1: true,
                            // DEVIATE UNROLL-O1-TRIAL-M64 (owner x86-m64, exit
                            // 2026-12-31): see `Tuning::unroll_trial_at_o1`.
                            unroll_trial_at_o1: Some(150),
                            // DEVIATE CARRY-SI-M64 (owner x86-m64, exit
                            // 2026-12-31): see Tuning.
                            carry_slot_indexes: false,
                            // DEVIATE LSR-CONST (owner x86-m64, exit
                            // 2026-12-31): see Tuning.
                            lsr_constant_setup_is_one: true,
                            // DEVIATE BACKTHREAD-REL (owner x86-m64, exit
                            // 2027-02-15): see Tuning.
                            threads_by_relation: true,
                            // DEVIATE SZ2-M64 (owner x86-m64, exit 2026-12-31):
                            // the bound holds a callee with one site too; the
                            // pin copies it (crc, floats, tile -Os: gcc keeps
                            // the call, +40 B each). QB m64 Os: the pin's form
                            // is +1,265 B (33 files worse).
                            inline_size_guard_single_site: true,
                            // The SZ1 guard yields where the
                            // pin's `updateThreshold` raises an `inlinehint`
                            // callee to 325 at an `optsize` caller, as at m32
                            // (QB operands.c `hot_operand` into `hot_int`:
                            // 16,542 -> 11,101 B).
                            inline_size_guard_yields_to_inlinehint: true,
                            // UP1 is retired at m64: bytes are
                            // not counted at -O1..-O3 (ruling 2026-11-14), so a
                            // full unroll is the pin's threshold, not a price.
                            // At 312 milliclocks a byte `rotate_small` kept its
                            // 3-trip outer loop ("saves 18 clk, adds 241 B")
                            // and ran 6351 instructions; unrolled, 4442 (clang
                            // 5116 at -O3). The x86-m32 target keeps its own
                            // rate.
                            unroll_milliclocks_per_byte: 0,
                            // DEVIATE LASTCALL-COLD (owner x87, exit
                            // 2026-12-31): see `Tuning`.
                            inline_last_call_in_cold_site: true,
                            unroll_prices_nest: true,
                            rotation_guard_must_fold_at_size: true,
                            // DEVIATE SELOPT-C (owner x86-m64): see
                            // `selectoptimize::SelectOptimizePass`.
                            branch_constant_arm_selects: true,
                            // DEVIATE SELOPT-SIZE (owner x86-m64): see
                            // `Tti::select_branch_smaller_at_size`.
                            select_branch_smaller_at_size: true,
                            // INL-O2 RATE is retired at m64: bytes are not
                            // counted at -O1..-O3 (ruling 2026-11-14), so a
                            // speed caller's inline is the pin's threshold, not
                            // a price in bytes. At 312 milliclocks a byte
                            // loop_fusion kept `clear` a call (22 calls against
                            // 11); inlined, it runs fewer instructions at -O2
                            // and -O3. -O1 and -Os unchanged.
                            speed_inline_milliclocks_per_byte: 0,
                            inline_trial_keeps_shrinking_copy: true,
                            // DEVIATE INL-O1-TRIAL-M64 (owner x86-m64): see
                            // Tuning.
                            inline_trials_at_o1: true,
                            inline_chain_trial: true,
                            // DEVIATE ROTATION-TRIAL-M64 (owner x86-m64,
                            // exit 2026-12-31, as m32's
                            // #9141): -Os rotates a counted loop whose copied
                            // guard does not fold, then compiles the module
                            // again with those loops unrotated (gcc's `-Os`
                            // shape) and keeps the smaller object.
                            rotation_trial_at_size: true,
                            // DEVIATE ROTATION-HOT at m64 (owner x86-m64, exit
                            // 2026-12-05), as m32's: an uncounted loop RS1
                            // leaves is also tried rotated, as the pin rotates
                            // it, and kept by the -Os choice.
                            rotation_hot_at_size: true,
                            stores_merge_in_backend: true,
                            // DEVIATE LFTR1 (owner anyisa, review 2026-12-20):
                            // see `Tuning::lftr_any_stride`.
                            lftr_any_stride: true,
                            // DEVIATE REC-2, as m32
                            recursive_inlining: Some((8, 450)),
                            // gcc's 15/30 size units in `gcc_insns` (m64 counts
                            // the sext/gep of its IR).
                            recursive_edge_growth: Some((16, 31)),
                            // DEVIATE REC-2, as m32: -O2 takes gcc's 450 (fib
                            // 25941 -> 10793 clk, frames -20%, rectwo -12%; -O3
                            // stays at 150). Owner m64, exit 2026-11-20.
                            recursive_inlining_growth: Some((450, 150)),
                            // DEVIATE REC-7-M64 (owner x86-m64, exit
                            // 2026-12-31), as m32: copies are 2 deep at -O2
                            // and -O3, not gcc's 8.
                            recursive_inlining_depth: Some((2, 2)),
                            // DEVIATE REC-11-M64 (owner x86-m64, exit
                            // 2027-03-10, row REC-11-M64): the sheet's byte
                            // rate (a 64 B line filled in 10 clocks) prices the
                            // copies of a recursion that exposes only its
                            // calls.
                            recursion_milliclocks_per_byte: TIMINGS.cpu("x86-64").and_then(|cpu| cpu.byte_rate()),
                            // DEVIATE REC5-1 (owner x86,
                            // exit 2026-12-31), as m32.
                            ipsccp_widen_keeps_sign: true,
                            ipsccp_widen_keeps_sign_at_size: true,
                            // DEVIATE UJ2 (owner x86-m64, exit 2027-03-10, row
                            // UJ2, or when the pin's instructions:u on particle
                            // are within 1%; measured 2026-12-01 at 8839355d1e,
                            // native m64 bench, the pin's instructions:u over
                            // ours: O3 1.802 (particle)):
                            // BasicTTIImpl's 28-micro-op loop buffer gave the
                            // jam of an outer loop of that size a count of 0
                            // (particle -O3: 15850 cycles, gcc's jam 10262);
                            // the full-unroll threshold instead.
                            unroll_jam_partial_threshold: Some(300),
                            // CH-STAGED (owner m64, exit 2026-11-20): the pin
                            // hoists constants after LSR on every target; m64
                            // first.
                            constant_hoisting: true,
                            // DEVIATE ZIMM-M64 (owner x86-m64, exit
                            // 2026-12-31): see Tuning.
                            zext_imm_is_basic: true,
                            // DEVIATE MEM-OS (owner anyisa, exit 2026-12-31):
                            // see Tuning. A piece is a load and a store
                            // at `[reg+disp8]` (`movups` and a qword 4 + 4, a
                            // dword and a byte 3 + 3, a word 4 + 4); the call
                            // is `mov edx, n` 5 and the jump 5, 14 with the
                            // setup of a frame object's pointers.
                            size_copy_price: Some(llrm_mir::target::CopyPrice {
                                call: 14,
                                wide_piece: 8,
                                narrow_piece: 6,
                            }),
                            // DEVIATE DIVCONST-SIZE (owner x86-m64): see
                            // Tuning.
                            div_by_constant_size_cost: Some(4),
                            // DEVIATE DIVVAR-SIZE (owner x87, exit
                            // 2027-01-31): see Tuning.
                            div_by_variable_size_cost: Some(4),
                            // DEVIATE SP-O3 (owner x86-m64): see Tuning.
                            split_paths_at_o3: true,
                            // DEVIATE FUNCSPEC-O3 (owner x86-m64, exit
                            // 2026-12-31): see Tuning.
                            funcspec_min_function_size_at_o3: Some(0),
                            ..llrm_mir::target::Tuning::PIN
                        })
                    })
                    .map(|one| std::rc::Rc::new(one) as std::rc::Rc<dyn llrm_mir::tti::Tti>),
                Some(std::rc::Rc::new(llrm_x86::lowering::X86 { is_64bit: true })),
                Some(THROUGHPUT.clone()),
            )
        }
    }

    fn results(
        &self,
        width: u32,
    ) -> Vec<RegId> {
        llrm_x86::calling::results(CALLING.native(), width)
    }
}

#[cfg(test)]
mod tests {
    /// The pin's stop below a large switch at every level: at m64 -Os it cut
    /// QB 284 B (exec.c).
    #[test]
    fn test_m64_licm_stops_below_a_large_switch_at_every_level() {
        let stop = llrm_target::Target::licm_large_switch(&super::M64);
        assert_eq!([stop(false), stop(true)], [Some(25), Some(25)]);
    }

    /// A loop header's alignment pad had a 10 byte limit (gcc's `.p2align
    /// 4,,10`, the retired SD545) where the pin's X86 sets none: it left the
    /// header misaligned and the layout off the pin's.
    #[test]
    fn test_a_loop_header_pad_has_no_byte_limit_as_the_pin() {
        assert_eq!(llrm_target::Target::loop_alignment_max_skip(&super::M64), 0);
    }

    /// CARRY-SI: carrying the coalescer's slot indexes through the scheduler
    /// moved x86 cells worse at -O1 (2026-11-07), so m64 numbers the function
    /// afresh until it has priced them.
    #[test]
    fn test_m64_does_not_carry_the_slot_indexes_yet() {
        let layout = M64.layout();
        let prices = llrm_target::CpuPrices {
            costs: Vec::new(),
            prefix: 1,
            address_stall: 0,
            registers: 6,
            call_registers: 3,
            float_registers: 0,
            address_forms: Vec::new(),
            operations: OperationCosts::default(),
            spaces: layout.spaces.roles,
            private: None,
            calling: None,
            foreign: llrm_target::Foreign::none(),
            ports: M64.flat_ports(),
        };
        let tti = (M64.cost_model())(&prices).tti().expect("m64 states its cost model");
        assert!(!tti.carries_slot_indexes());
    }

    /// Dropping IU1 at m64 (12-01) left `IVUsers` in descending program order,
    /// which is not the pin's: the pin walks use lists. It also lost
    /// phi-first, which costs shellsort O2/O3 1.9% more instructions:u.
    #[test]
    fn test_m64_walks_iv_users_in_use_list_order_phis_first() {
        let layout = M64.layout();
        let prices = llrm_target::CpuPrices {
            costs: Vec::new(),
            prefix: 1,
            address_stall: 0,
            registers: 6,
            call_registers: 3,
            float_registers: 0,
            address_forms: Vec::new(),
            operations: OperationCosts::default(),
            spaces: layout.spaces.roles,
            private: None,
            calling: None,
            foreign: llrm_target::Foreign::none(),
            ports: M64.flat_ports(),
        };
        let tti = (M64.cost_model())(&prices).tti().expect("m64 states its cost model");
        assert!(tti.lsr_users_in_use_list_order());
        assert!(tti.lsr_phi_users_first());
    }

    /// spill_store_order -O3: a full-unroll threshold of 400 (the pin's is 300)
    /// unrolled a 19-trip loop of 19 units that folds to nothing, 35 times
    /// over an inlined nest: 650 to 2,609 instructions, 2,018 M compile
    /// instructions against clang's 133 M, 8,113 B against 1,943 B. The pin
    /// keeps it (325 over 300, too many trips to analyze).
    #[test]
    fn test_m64_keeps_the_pins_full_unroll_threshold() {
        let layout = M64.layout();
        let prices = llrm_target::CpuPrices {
            costs: Vec::new(),
            prefix: 1,
            address_stall: 0,
            registers: 6,
            call_registers: 3,
            float_registers: 0,
            address_forms: Vec::new(),
            operations: OperationCosts::default(),
            spaces: layout.spaces.roles,
            private: None,
            calling: None,
            foreign: llrm_target::Foreign::none(),
            ports: M64.flat_ports(),
        };
        let tti = (M64.cost_model())(&prices).tti().expect("m64 states its cost model");
        assert_eq!(tti.unroll_threshold_at_o3(), None);
        assert_eq!(tti.unroll_threshold_overrides(), (None, None));
    }

    /// m64 -O3 made gcc's ipa-cp clones the pin does not: spill_store_order
    /// 857 M compile instructions against 323 M (IPACP-O3 ended 2026-11-26).
    #[test]
    fn test_m64_makes_no_ipa_cp_clone_by_default() {
        let layout = M64.layout();
        let prices = llrm_target::CpuPrices {
            costs: Vec::new(),
            prefix: 1,
            address_stall: 0,
            registers: 6,
            call_registers: 3,
            float_registers: 0,
            address_forms: Vec::new(),
            operations: OperationCosts::default(),
            spaces: layout.spaces.roles,
            private: None,
            calling: None,
            foreign: llrm_target::Foreign::none(),
            ports: M64.flat_ports(),
        };
        let tti = (M64.cost_model())(&prices).tti().expect("m64 states its cost model");
        assert!(!tti.ipa_cp_clones_at_speed());
        assert!(!tti.ipa_cp_clones_at_o2());
        // A `-fipa-cp-clone` build clones to the shared depth: m64's own 7
        // outlived the clones it was tuned for (IPACP-O3 ended).
        assert_eq!(tti.ipa_cp_max_clones(), llrm_mir::target::Tuning::PIN.ipa_cp_max_clones);
    }

    /// REC-7 at m64: recursion copies went 8 deep (gcc's default), so rectwo
    /// -O2 ran 719563 instructions in 2120 B where depth 2 runs 161513 in
    /// 392 B.
    #[test]
    fn test_m64_copies_a_recursion_two_deep_at_o2_and_o3() {
        let layout = M64.layout();
        let prices = llrm_target::CpuPrices {
            costs: Vec::new(),
            prefix: 1,
            address_stall: 0,
            registers: 6,
            call_registers: 3,
            float_registers: 0,
            address_forms: Vec::new(),
            operations: OperationCosts::default(),
            spaces: layout.spaces.roles,
            private: None,
            calling: None,
            foreign: llrm_target::Foreign::none(),
            ports: M64.flat_ports(),
        };
        let tti = (M64.cost_model())(&prices).tti().expect("m64 states its cost model");
        assert_eq!(tti.recursive_inlining_depth(), Some((2, 2)));
    }

    /// The inline bar was the pin's 225 at -O1 and -O2, 94 and 76 of the 126 QB
    /// modules over the best of gcc and clang in text (+43057 B and +28798 B).
    #[test]
    fn test_m64_inlines_below_the_pins_bar_at_o1_and_o2_only() {
        let layout = M64.layout();
        let prices = llrm_target::CpuPrices {
            costs: Vec::new(),
            prefix: 1,
            address_stall: 0,
            registers: 6,
            call_registers: 3,
            float_registers: 0,
            address_forms: Vec::new(),
            operations: OperationCosts::default(),
            spaces: layout.spaces.roles,
            private: None,
            calling: None,
            foreign: llrm_target::Foreign::none(),
            ports: M64.flat_ports(),
        };
        let tti = (M64.cost_model())(&prices).tti().expect("m64 states its cost model");
        assert_eq!([1, 2, 3].map(|level| tti.inline_threshold_at_level(level)), [Some(112), Some(150), None]);
    }

    /// The m64 sheet had a cache line and no line fill, so no byte rate was
    /// derivable at m64 and the borrowed 312 had no number to be compared with.
    /// Zen 5 fills a 64 B line from L2 in 10 clk: 156 mclk/B.
    #[test]
    fn test_the_sheet_states_the_measured_line_fill_and_derives_its_byte_rate() {
        let cpu = super::TIMINGS.cpu("x86-64").expect("the default CPU");
        assert_eq!((cpu.cache_line, cpu.line_fill_clocks), (Some(64), Some(10)));
        assert_eq!(cpu.byte_rate(), Some(156));
    }

    /// x86-64 described no x87 registers, so an x87 value (a QB `fatan`, a
    /// `long double`) had no register class and the DAG path refused it.
    #[test]
    fn test_the_x87_stack_and_its_seven_rfp_registers_are_described() {
        use llrm_target::Target;
        let file = llrm_target::registers::parse(&M64.registers_text()).unwrap();
        let named = |class: &str| -> Vec<&str> {
            file.iter().filter(|one| one.is(class)).map(|one| one.name.as_str()).collect()
        };
        assert_eq!(named("x87"), ["st0", "st1", "st2", "st3", "st4", "st5", "st6", "st7"]);
        assert_eq!(named("rfp"), ["mm0", "mm1", "mm2", "mm3", "mm4", "mm5", "mm6"]);
        assert_eq!(M64.float_stack(), 8);
    }

    /// `object()` and the runtime tables are parsed once and kept; each must
    /// equal a fresh parse of its toml (35 parses of object.toml and 4 of the
    /// runtime table cost 3.3 M Ir of every compile).
    #[test]
    fn test_cached_tomls_equal_a_fresh_parse() {
        use llrm_target::Target;
        let fresh = llrm_target::object::ObjectFormat::parse(include_str!("machines/object.toml")).unwrap();
        assert_eq!(M64.object(), fresh);
        assert_eq!(M64.object(), fresh, "a second ask");
        for language in ["c", "nib"] {
            let Some(description) = M64.runtime(language) else { continue };
            let fresh: toml::Table = description.text.parse().unwrap();
            assert_eq!(*description.table().unwrap(), fresh, "{language}");
            assert!(std::sync::Arc::ptr_eq(&description.table().unwrap(), &description.table().unwrap()));
        }
    }

    use llrm_target::Target;

    use super::*;

    /// The roles the description names: RBP frames, RSP is the stack, and SysV
    /// keeps rbx, r12-r15 (rbp is the frame).
    #[test]
    fn the_register_file_names_sysv_amd64s_roles() {
        assert_eq!((M64.frame_register(), M64.stack_pointer()), (RegId::RBP, RegId::RSP));
        // Each is the root its family is named by and the quadword a prologue
        // pushes.
        let (roots, pushed): (Vec<RegId>, Vec<RegId>) = M64.callee_saved().into_iter().unzip();
        assert_eq!(roots, [RegId::EBX, RegId::R12D, RegId::R13D, RegId::R14D, RegId::R15D]);
        assert_eq!(pushed, [RegId::RBX, RegId::R12, RegId::R13, RegId::R14, RegId::R15]);
        assert_eq!((M64.stack_slot_bytes(), M64.stack_alignment(), M64.return_address_bytes(false)), (8, 16, 8));
        assert_eq!(M64.first_argument_offset(false), 16);
    }

    /// The pointer is a quadword and the layout string is the pin's clang's for
    /// x86_64-linux-gnu.
    #[test]
    fn the_layout_is_the_pins_clangs() {
        let layout = M64.layout();
        assert_eq!(layout.mode, 64);
        assert_eq!(
            layout.datalayout,
            "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
        );
    }

    /// A `double` argument went to the stack (floats were not placed in
    /// registers): it must take XMM0-7 beside the integer registers, and a
    /// ninth leave on the stack.
    #[test]
    fn sysv_places_floats_in_xmm_registers_and_returns_one_in_xmm0() {
        use llrm_target::calling::{Kind, Place};
        let convention = M64.calling().named("sysv64").unwrap();
        let mut arguments = vec![Kind::Word, Kind::Float(8), Kind::Float(8), Kind::Word];
        arguments.extend([Kind::Float(8); 7]);
        let placement = convention.place(&arguments);
        let register = |name: &str| Place::Registers(vec![name.to_owned()]);
        assert_eq!(placement.places[..4], [register("rdi"), register("xmm0"), register("xmm1"), register("rsi")]);
        assert_eq!(placement.places[10], Place::Stack(0));
        assert_eq!(convention.float_result_register(), Some("xmm0"));
        assert!(convention.clobbered.iter().any(|one| one == "xmm15"));
    }

    /// A 128-bit vector took no place at all (refused as "a <4 x i32> value"):
    /// it takes the next of XMM0-7, the floats' too; one with none left is 16
    /// bytes of the stack (`CCAssignToStack<16, 16>`), and a float after it the
    /// next slot.
    #[test]
    fn sysv_places_vectors_in_the_xmm_registers_and_then_in_sixteen_aligned_stack_bytes() {
        use llrm_mir::target::Argument;
        use llrm_target::calling::{Kind, Place};
        let convention = M64.calling().named("sysv64").unwrap();
        let vector =
            Argument { bytes: 16, integer: false, pointer: false, floating: false, vector: true, memory: false };
        assert_eq!(convention.kind(vector, 8), Kind::Vector(16));
        let mut arguments = vec![Kind::Float(8)];
        arguments.extend([Kind::Vector(16); 8]);
        arguments.push(Kind::Float(8));
        let placement = convention.place(&arguments);
        let register = |name: &str| Place::Registers(vec![name.to_owned()]);
        assert_eq!(placement.places[..3], [register("xmm0"), register("xmm1"), register("xmm2")]);
        assert_eq!(placement.places[7], register("xmm7"));
        assert_eq!(placement.places[8], Place::Stack(0));
        assert_eq!(placement.places[9], Place::Stack(16));
        assert_eq!(placement.stack_bytes, 24);
    }
}
