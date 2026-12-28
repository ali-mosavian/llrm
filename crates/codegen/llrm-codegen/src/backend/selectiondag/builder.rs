//! `SelectionDAGBuilder`: one block of MIR as a DAG, for the scalar integer
//! subset (arithmetic, casts, `icmp`, `select`, `br`, `load`, `store`,
//! `getelementptr`, and the register copies a `phi` needs).

use llrm_mir::context::{ConstantId, ConstantKind};
use llrm_mir::datalayout::DataLayout;
use llrm_mir::dense::IdMap;
use llrm_mir::module::{BlockId, Function, InstId, Module, Operand, ValueDef, ValueId};
use llrm_mir::opcode::{BinaryOp, CastOp, IntPredicate, Opcode};
use llrm_mir::types::{Type, TypeId};
use llrm_support::hash::HashMap;

mod aggregates;
mod asmcall;
mod codecall;
mod mathops;
mod memops;
mod mergedcond;
mod strictfp;
mod switch;
mod tailcall;
mod vaarg;
use llrm_lir::registers::RegId;
pub use tailcall::tail_position;

use super::dag::{DagConfig, MemBase, MemInfo, SDNodeFlags, SDValue, SelectionDAG};
use super::fold::mask;
use super::function_lowering::FunctionLoweringInfo;
use super::isd::{CondCode, ISD};
use super::mvt::{EVT, MVT};
use super::target_calling::{ByVal, Consecutive, Ext, In, Out, Site, TargetCalling};
use crate::backend::isel::{Convention, Parameter, convention_for};

/// An instruction the builder does not translate yet; the shadow harness
/// counts these per reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused(pub &'static str);

/// Where a runtime routine leaves its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeAnswer {
    /// The registers its convention names.
    Registers,
    /// The flags, as a compare of the answer with zero leaves them
    /// (`Contract::flags_result`).
    Flags,
}

/// The target's cost model (`TTI` in the pin), held where the builder is
/// debug-printed.
#[derive(Clone)]
pub struct TtiHandle(pub std::rc::Rc<dyn llrm_mir::tti::Tti>);

impl std::fmt::Debug for TtiHandle {
    fn fmt(
        &self,
        out: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        out.write_str("Tti")
    }
}

impl BuilderTarget {
    /// `getScalarShiftAmountTy(vt)`.
    pub fn shift_amount_for(
        &self,
        vt: EVT,
    ) -> EVT {
        self.shift_amount_of.map_or(self.shift_amount, |amount| amount(vt))
    }
}

/// What the middle end proves of a divide's dividend: it lies in
/// `low..=high`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DividendRange {
    pub low: i64,
    pub high: i64,
}

/// The target facts the builder asks (`TLI->` in the pin).
#[derive(Clone, Debug)]
pub struct BuilderTarget {
    /// The cost model `shouldKeepJumpConditionsTogether` prices with; none:
    /// conditions stay together.
    pub tti: Option<TtiHandle>,
    pub dag: DagConfig,
    /// `getShiftAmountTy`: x86 shifts by `i8`.
    pub shift_amount: EVT,
    /// `getScalarShiftAmountTy` for a target whose amount depends on the type
    /// shifted (wasm); none: `shift_amount`.
    pub shift_amount_of: Option<fn(EVT) -> EVT>,
    /// `getMinimumJumpTableEntries`.
    pub min_jump_table_entries: usize,
    /// `getMinimumJumpTableDensity`, where the target states one.
    pub min_jump_table_density: Option<u64>,
    /// `SwitchTarget::by_bytes`.
    pub jump_table_by_bytes: bool,
    /// Name prefix of the blocks the target added to the IR before selection
    /// (phi edges): the pin has none at this point, so a switch's layout
    /// successor is the next block without it.
    pub preselection_blocks: Option<&'static str>,
    /// `isOperationLegal(SHL, pointer)`: a switch may be bit tests (`1 << x`).
    pub variable_shift_legal: bool,
    /// The pin optimizes (`getOptLevel() != None`): the jump table search, bit
    /// tests and peeling run.
    pub switch_optimize: bool,
    /// `TargetOptions::TrapUnreachable`: an `unreachable` is a trap, so control
    /// that reaches it stops.
    pub trap_unreachable: bool,
    /// The integer widths with a register class, ascending.
    pub legal_ints: Vec<u32>,
    /// The vector types with a register class (`isTypeLegal`); a wider one
    /// is carried across blocks in several of them
    /// (`getVectorTypeBreakdown`).
    pub legal_vectors: Vec<MVT>,
    /// A vector type with no register class and the legal one a register
    /// carries it as (`getVectorTypeBreakdown`: `TypeWidenVector` and
    /// `TypePromoteInteger` come before the halving).
    pub vector_registers: Vec<(MVT, MVT)>,
    /// The narrowest integer an argument register carries: a narrower one is
    /// promoted to it (`CCPromoteToType`).
    pub min_argument_bits: u32,
    /// The target description has no floating-point registers: the same as
    /// `use-soft-float` on every function (`TypeSoftenFloat`).
    pub soft_float: bool,
    /// The library routines the target's runtime has, each with the calling
    /// convention and the symbol a call of it uses (`options.libcalls`); none
    /// given, the names its `c.toml` states.
    pub libcalls: Option<Vec<(String, u32, String)>>,
    /// The runtime's `memcpy`, `memmove` and `memset` return their
    /// destination (as the C library's do), so a later use of the
    /// intrinsic's destination reads the call's result, not a copy kept
    /// across the call (the pin drops the result, MEMLIB-RETURNED).
    pub mem_libcalls_return_dest: bool,
    /// The stack alignment `alloca` rounds to, when not the target's own: the
    /// pin's i486-linux goldens say 16.
    pub stack_align: Option<u64>,
    /// The largest alignment the target's frames keep; none: it realigns the
    /// stack. An object asking more is rounded up in a larger one
    /// (`aligned_stack_object`).
    pub max_alloca_align: Option<u64>,
    /// The largest alignment the platform ABI gives a variadic argument's
    /// stack slot; `VAARG` rounds its list pointer to the type's ABI alignment
    /// capped at this. None: the type's own, as the pin's `expandVAArg` does.
    ///
    /// DEVIATE VA-ALIGN (row M68K-VA-DOUBLE): m68k sets 4. The pin leaves it
    /// to the IR alignment (`double` is 8 under a datalayout with no `f64`
    /// entry, [`M68kISelLowering.cpp:169`]: `VAARG` is `Expand`), so a callee
    /// skipped the word a gcc caller, and ours, put the first `double` in.
    /// Exit: none while the ABI packs stack arguments at 4.
    ///
    /// [`M68kISelLowering.cpp:169`]:
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/M68k/M68kISelLowering.cpp#L169
    pub va_arg_align_cap: Option<u32>,
    /// Sibling calls become `TC_RETURN`s (tail-call step 3); off until the
    /// emitter lays them (step 5).
    pub tail_calls: bool,
    /// `TargetLowering::isZExtFree(Val, VT)`: the zero extension of `Val` to
    /// `VT` costs nothing. A value exported to another block that this
    /// holds for is zero extended, not any extended.
    pub is_zext_free: fn(&SelectionDAG, SDValue, EVT) -> bool,
    /// `-fexcess-precision=standard`: an integer too wide for its float type's
    /// mantissa is rounded to that type (x87 would keep it exact).
    pub float_store: bool,
    /// The bits the middle end proves a divide's dividend needs, by divide:
    /// the divide libcall's target hook reads them
    /// (`SelectionDAG::libcall_dividend`). DEVIATE DIV-RANGE-NOTE (owner
    /// z80, exit 2027-03-13): the pin's libcall has no operand facts but
    /// the DAG's known bits; a target opt-in (z80), none elsewhere. Exit:
    /// the ranges ride on the IR as metadata the builder reads and the DAG
    /// asserts.
    pub dividend_ranges: std::sync::Arc<IdMap<InstId, DividendRange>>,
    /// A dense switch may be a jump table: the target prices one (the MIR pass
    /// reads the same cost).
    pub jump_tables: bool,
    /// The function is tuned for size (`-Os`, `optsize`, `minsize`: the pin's
    /// `hasOptSize`): a jump table needs 40% density.
    pub opt_size: bool,
    /// Bytes decide over clocks (`Profile::bytes_strict`: -O1, -Os): a
    /// deviation that trades bytes for clocks at speed stays off.
    pub bytes_strict: bool,
    /// The build is for the least size (`-Oz`, the pin's `minsize`).
    pub min_size: bool,
    /// The store limits a memset, memcpy or memmove is inlined for: the
    /// target description's tuning table.
    pub tuning: llrm_mir::target::Tuning,
    /// What a size-only pick gives up in clocks for a byte; none: bytes alone
    /// decide.
    pub size_trade: Option<SizeTrade>,
    /// The pairs of an inline constant memcpy are chained one after another in
    /// address order, not left unordered for the scheduler
    /// (`getMemcpyLoadsAndStores` puts every load and store on the root).
    /// DEVIATE: a target that steps a pointer with each access wants that
    /// order. Off for x86.
    pub ordered_copies: bool,
    /// The target has x86's `rep movs` and `rep stos`; without them a copy or
    /// fill past the inline limit is a call (the pin's `memcpy`, `memset`).
    pub string_instructions: bool,
    /// The target selects `ATOMIC_LOAD`, `ATOMIC_STORE` and the
    /// read-modify-write nodes itself; x86 gets only the exchange its lock
    /// prefix covers.
    pub native_atomics: bool,
    /// The target selects `ATOMIC_LOAD_MIN`/`MAX`/`UMIN`/`UMAX` too (AArch64's
    /// LSE has `ldsmin` and its siblings); elsewhere those are a
    /// compare-exchange loop made before selection.
    pub native_minmax_atomics: bool,
    /// The weakest ordering whose system-scope fence the target has an
    /// instruction for; a weaker fence, a single-thread one, and every fence
    /// where this is none order only the compiler (`MEMBARRIER`: X86's
    /// `LowerATOMIC_FENCE` below seq_cst, M68k's `LowerATOMICFENCE`, a
    /// WebAssembly without atomics).
    pub fence_instruction: Option<llrm_mir::opcode::AtomicOrdering>,
    /// For a program whose ABI gives its runtime routines contracts: whether
    /// the convention models each call of a `llrm.qb.` routine, by call. A call
    /// not listed, or listed with a reason, is refused.
    pub runtime_calls: Option<IdMap<InstId, Result<RuntimeAnswer, &'static str>>>,
    /// The nodes and facts of a target that is not x86: none for x86, whose
    /// `CALL`, `RET_GLUE` and stack pointer the builder names itself.
    pub target_nodes: Option<TargetNodes>,
    /// `f128` is a legal type with a register class (AArch64's `FPR128`): its
    /// operations are library calls on `q` registers, not routines on its
    /// bits as an `i128` (`SoftenFloat`).
    pub legal_f128: bool,
}

/// What the builder asks of a target other than x86 to lower calls and
/// returns: its `CALL` and `RET` nodes (the pin's numbers), the stack pointer
/// by name, and whether a narrow argument sits at the high end of its stack
/// slot.
#[derive(Clone, Copy, Debug)]
pub struct TargetNodes {
    pub call: ISD,
    pub ret: ISD,
    pub stack_pointer: &'static str,
    pub big_endian: bool,
    /// The target's `LowerCall`, `LowerReturn` and `LowerFormalArguments`;
    /// none: the builder places values by the `Convention`, as x86's do.
    pub calling: Option<&'static dyn TargetCalling>,
}

/// The target nodes the shared builder creates beyond the generic ones: each
/// is a role the target may or may not have, named by what it does. A target
/// supplies its own (x86's `REP_MOVS`, wasm's none); the builder refuses a
/// construct whose node the target lacks.
#[derive(Clone, Copy, Debug, Default)]
pub struct LoweringNodes {
    pub call: Option<ISD>,
    pub ret: Option<ISD>,
    /// A repeated string move and store (`rep movs`, `rep stos`).
    pub string_move: Option<ISD>,
    pub string_store: Option<ISD>,
    /// A float call's result, popped from the target's float stack.
    pub pop_float_result: Option<ISD>,
    /// A sibling call, and the far form where the target has one.
    pub tail_return: Option<ISD>,
    pub far_tail_return: Option<ISD>,
    /// `va_start`'s save of the vector argument registers.
    pub vector_save: Option<ISD>,
    /// A 64-by-32 divide in one instruction.
    pub wide_divide: Option<ISD>,
    /// The flags a call leaves, read back.
    pub call_flags: Option<ISD>,
    pub port_io: Option<ISD>,
    /// The flags pushed before a call of an interrupt function.
    pub push_flags: Option<ISD>,
    /// Huge-pointer arithmetic: the window move, the difference, the byte add.
    pub window: Option<ISD>,
    pub ptrdiff: Option<ISD>,
    pub huge_add: Option<ISD>,
    /// The selector of the segment a global lives in.
    pub segment_of: Option<ISD>,
    /// A symbol's address wrapped for the target, and the form addressed from
    /// the program counter (used for a 64-bit pointer unless the symbols are
    /// absolute).
    pub wrapper: Option<ISD>,
    pub wrapper_rip: Option<ISD>,
    /// Far-pointer nodes: a load of the offset leaving the selector in a
    /// segment register (offset-only and data-segment forms), the register it
    /// leaves it in, and a call through a far pointer.
    pub far_load_es: Option<ISD>,
    pub far_load_ds: Option<ISD>,
    pub far_selector_register: Option<u32>,
    pub far_call: Option<ISD>,
    /// A boolean from a condition of the flags (`0` or `1`).
    pub flag_boolean: Option<ISD>,
    /// The vector shifts by an immediate (`X86ISD::VSHLI`, `VSRLI`, `VSRAI`),
    /// whose known bits are the shifted operand's.
    pub vector_shifts_by_immediate: Option<[ISD; 3]>,
    /// The 128-bit unpack shuffles (`X86ISD::UNPCKL`, `UNPCKH`): the lanes of
    /// the result are read off the operands (`getTargetShuffleMask`).
    pub vector_unpacks: Option<[ISD; 2]>,
    /// `computeKnownBitsForTargetNode` of the target's own nodes, after the
    /// shared ones (see `DagConfig::known_bits_for_target_node`, which wins).
    pub known_bits: Option<super::dag::TargetKnownBits>,
    /// An inline assembly block, and inline code naming frame places.
    pub asm: Option<ISD>,
    pub code: Option<ISD>,
}

impl LoweringNodes {
    /// The nodes of the installed backend (`backend::hooks`), none where no
    /// backend is installed.
    pub fn installed() -> LoweringNodes {
        crate::backend::hooks::installed().map_or_else(LoweringNodes::default, |hooks| hooks.lowering_nodes())
    }

    /// The wrapper node for a symbol address of type `vt`.
    pub fn wrapper_of(
        &self,
        dag: &SelectionDAG,
        vt: EVT,
    ) -> Result<ISD, Refused> {
        let rip = vt == EVT::I64 && !dag.config().absolute_symbols;
        Self::need(if rip { self.wrapper_rip } else { self.wrapper }, "symbol wrapper")
    }

    /// `node`, or the refusal for a target without it.
    pub fn need(
        node: Option<ISD>,
        what: &'static str,
    ) -> Result<ISD, Refused> {
        node.ok_or(Refused(what))
    }
}

/// The clock side of a fill at speed (`fill_is_smaller`): the longer form is
/// taken only while the bytes it saves, at the target's speed rate, pay for
/// the clocks it adds. Tuned for size the bytes decide and no price is read.
/// All prices come from the target description.
#[derive(Clone, Copy, Debug)]
pub struct SizeTrade {
    /// Clocks a byte of code is worth at speed, in thousandths.
    pub milliclocks_per_byte: i64,
    /// A `rep stos` fill: its fixed clocks, and each byte it stores.
    pub fill: i64,
    pub fill_cell: i64,
    /// One store of a register-sized and of a wide (prefixed) value.
    pub store: i64,
    pub prefix: i64,
}

impl BuilderTarget {
    /// This target with its clock price of a byte of code.
    pub fn with_size_trade(
        mut self,
        trade: Option<SizeTrade>,
    ) -> BuilderTarget {
        self.size_trade = trade;
        self
    }

    /// This target with the cost model of its CPU.
    pub fn with_tti(
        mut self,
        tti: Option<std::rc::Rc<dyn llrm_mir::tti::Tti>>,
    ) -> BuilderTarget {
        self.tti = tti.map(TtiHandle);
        self
    }

    /// This target with its `isZExtFree`.
    pub fn with_zext_free(
        mut self,
        is_zext_free: fn(&SelectionDAG, SDValue, EVT) -> bool,
    ) -> BuilderTarget {
        self.is_zext_free = is_zext_free;
        self
    }

    /// This target with `f128` a legal register type.
    pub fn with_legal_f128(
        mut self,
        on: bool,
    ) -> BuilderTarget {
        self.legal_f128 = on;
        self
    }

    /// This target with sibling calls made.
    pub fn with_tail_calls(
        mut self,
        on: bool,
    ) -> BuilderTarget {
        self.tail_calls = on;
        self
    }

    /// This target with the dividend ranges of its divides asserted
    /// ([`BuilderTarget::dividend_ranges`]).
    pub fn with_dividend_ranges(
        mut self,
        ranges: IdMap<InstId, DividendRange>,
    ) -> BuilderTarget {
        self.dividend_ranges = std::sync::Arc::new(ranges);
        self
    }

    /// This target rounding conversions to their float type.
    pub fn with_float_store(
        mut self,
        on: bool,
    ) -> BuilderTarget {
        self.float_store = on;
        self
    }

    /// This target with a signed divide or remainder of operands that fit the
    /// legal type `narrow` made at that type ([`super::narrow_divrem`]).
    pub fn with_narrow_divrem(
        mut self,
        narrow: EVT,
        srem_overflow_defined: bool,
    ) -> BuilderTarget {
        self.dag.narrow_divrem = Some(narrow);
        self.dag.narrow_srem_overflow_defined = srem_overflow_defined;
        self
    }

    /// This target with divides by constants kept as divides (`isIntDivCheap`).
    pub fn with_int_div_cheap(
        mut self,
        on: bool,
    ) -> BuilderTarget {
        self.dag.int_div_cheap = on;
        self
    }

    /// This target with an `exact` divide by a constant a multiply where
    /// divides are kept (`DagConfig::exact_div_inverse`).
    pub fn with_exact_div_inverse(
        mut self,
        on: bool,
    ) -> BuilderTarget {
        self.dag.exact_div_inverse = on;
        self
    }

    /// This target with divides by constants of at most `bits` bits kept as
    /// divides (`isIntDivCheap`, per width; see
    /// `DagConfig::int_div_cheap_narrow`).
    pub fn with_int_div_cheap_narrow(
        mut self,
        bits: u32,
    ) -> BuilderTarget {
        self.dag.int_div_cheap_narrow = bits;
        self
    }

    /// DEVIATE DIV-LIVE-M16: see `Tuning::narrow_divide_live_limit`.
    pub fn with_div_live_limit(
        mut self,
        limit: u32,
        max_bits: u32,
    ) -> BuilderTarget {
        self.dag.div_live_limit = limit;
        self.dag.div_live_max_bits = max_bits;
        self
    }

    /// This target with a divide by a constant kept where its priced clocks
    /// beat the multiply-high sequence's.
    /// This target with a signed divide by a negative constant made from the
    /// divide by its magnitude ([`DagConfig::sdiv_by_magnitude`]).
    pub fn with_sdiv_pow2_stays(
        mut self,
        on: bool,
    ) -> BuilderTarget {
        self.dag.sdiv_pow2_stays = on;
        self
    }

    pub fn with_sdiv_by_magnitude(
        mut self,
        on: bool,
    ) -> BuilderTarget {
        self.dag.sdiv_by_magnitude = on;
        self
    }

    pub fn with_divide_by_lane_constants(
        mut self,
        on: bool,
    ) -> BuilderTarget {
        self.dag.divide_by_lane_constants = on;
        self
    }

    pub fn with_div_prices(
        mut self,
        prices: Option<super::dag::DivPrices>,
    ) -> BuilderTarget {
        self.dag.div_prices = prices;
        self
    }

    /// This target with jump tables priced in bytes against the compares at
    /// size.
    pub fn with_jump_table_by_bytes(
        mut self,
        by_bytes: bool,
    ) -> BuilderTarget {
        self.jump_table_by_bytes = by_bytes;
        self
    }

    /// This target with `getMinimumJumpTableDensity` stated at every level.
    pub fn with_min_jump_table_density(
        mut self,
        percent: Option<u64>,
    ) -> BuilderTarget {
        self.min_jump_table_density = percent;
        self
    }

    /// This target with jump tables on or off.
    pub fn with_jump_tables(
        mut self,
        on: bool,
    ) -> BuilderTarget {
        self.jump_tables = on;
        self
    }

    /// This target tuned for size or not.
    pub fn with_opt_size(
        mut self,
        on: bool,
    ) -> BuilderTarget {
        self.opt_size = on;
        self
    }

    /// This target's bytes decide over clocks (-O1, -Os) or not.
    pub fn with_bytes_strict(
        mut self,
        on: bool,
    ) -> BuilderTarget {
        self.bytes_strict = on;
        self
    }

    /// This target tuned for the least size or not.
    pub fn with_min_size(
        mut self,
        on: bool,
    ) -> BuilderTarget {
        self.min_size = on;
        self
    }

    /// This target with the tuning table of its description.
    pub fn with_tuning(
        mut self,
        tuning: llrm_mir::target::Tuning,
    ) -> BuilderTarget {
        self.tuning = tuning;
        self
    }

    /// This target with a stack alignment, whatever the target's is.
    pub fn with_stack_alignment(
        mut self,
        bytes: u64,
    ) -> BuilderTarget {
        self.stack_align = Some(bytes);
        self
    }

    /// This target with the verdict on each call of a runtime routine.
    pub fn with_runtime_call_verdicts(
        mut self,
        verdicts: Option<IdMap<InstId, Result<RuntimeAnswer, &'static str>>>,
    ) -> BuilderTarget {
        self.runtime_calls = verdicts;
        self
    }

    /// This target with the runtime routines the driver states.
    pub fn with_runtime_calls(
        mut self,
        calls: &[(String, u32, String)],
    ) -> BuilderTarget {
        self.libcalls = Some(calls.to_vec());
        self
    }

    /// This target with a runtime that has `names`, in the default convention
    /// under their own names, whatever its `c.toml` says.
    pub fn with_libcalls(
        mut self,
        names: &[&str],
    ) -> BuilderTarget {
        self.libcalls = Some(names.iter().map(|name| ((*name).to_owned(), 0, (*name).to_owned())).collect());
        self
    }

    /// A target with `bits`-bit pointers: integers up to the larger of 32 and
    /// the pointer are legal in registers (the pin's `In16BitMode` has `GR32`
    /// legal).
    pub fn for_pointer_bits(bits: u32) -> BuilderTarget {
        BuilderTarget {
            dag: DagConfig { pointer: EVT::integer(bits), offset_folding: true, ..DagConfig::default() },
            shift_amount: EVT::I8,
            shift_amount_of: None,
            min_jump_table_entries: 4,
            min_jump_table_density: None,
            jump_table_by_bytes: false,
            preselection_blocks: None,
            variable_shift_legal: true,
            switch_optimize: true,
            trap_unreachable: false,
            legal_ints: std::iter::successors(Some(8), |width| Some(width * 2))
                .take_while(|width| *width <= bits.max(32))
                .collect(),
            legal_vectors: Vec::new(),
            vector_registers: Vec::new(),
            min_argument_bits: 32,
            soft_float: false,
            libcalls: None,
            mem_libcalls_return_dest: false,
            stack_align: None,
            max_alloca_align: None,
            va_arg_align_cap: None,
            float_store: false,
            dividend_ranges: Default::default(),
            jump_tables: true,
            opt_size: false,
            bytes_strict: false,
            min_size: false,
            tuning: llrm_mir::target::Tuning::PIN,
            size_trade: None,
            ordered_copies: false,
            string_instructions: true,
            native_atomics: false,
            native_minmax_atomics: false,
            fence_instruction: Some(llrm_mir::opcode::AtomicOrdering::SeqCst),
            tail_calls: false,
            is_zext_free: |_, _, _| false,
            tti: None,
            runtime_calls: None,
            target_nodes: None,
            legal_f128: false,
        }
    }
}

/// A selected block: its DAG and the phi inputs it exports.
pub struct BlockDag {
    pub dag: SelectionDAG,
    /// `PHINodesToUpdate`: the phi and the register its incoming value is in.
    pub phi_updates: Vec<(ValueId, u32)>,
    /// The argument registers copied to virtual registers, in the entry block.
    pub live_ins: Vec<(RegId, u32)>,
    /// The blocks a `switch` lowering made, built after it: their ids start
    /// at the function's block capacity.
    pub extra: Vec<(BlockId, BlockDag)>,
    /// The calls in tail position (`isInTailCallPosition`); step 3 makes them
    /// `TC_RETURN`s.
    pub tail_calls: Vec<InstId>,
    /// The DAG value each IR value of the block was built as.
    pub values: Vec<(ValueId, SDValue)>,
}

/// `SelectionDAGISel::SelectBasicBlock` for `block`; the entry block also
/// lowers the arguments (`LowerArguments`), so it must be built first.
/// The allocas copies fill are aligned for them before any frame is laid out.
pub fn raise_copy_destinations(
    module: &Module,
    function: &Function,
    layout: &DataLayout,
    target: &BuilderTarget,
    arch: &dyn llrm_target::BuilderArch,
    convention: &Convention,
    info: &mut FunctionLoweringInfo,
) {
    let Some(entry) = function.entry() else { return };
    let order = function.layout().to_vec();
    let next = info.next_block.max(function.block_capacity() as u32);
    Builder::new(module, function, layout, target, arch, convention, info, entry, order, next, None)
        .raise_copy_destinations();
}

pub fn build_block(
    module: &Module,
    function: &Function,
    layout: &DataLayout,
    target: &BuilderTarget,
    arch: &dyn llrm_target::BuilderArch,
    convention: &Convention,
    info: &mut FunctionLoweringInfo,
    block: BlockId,
) -> Result<BlockDag, Refused> {
    let order = function.layout().to_vec();
    let mut builder = Builder::new(
        module,
        function,
        layout,
        target,
        arch,
        convention,
        info,
        block,
        order,
        info.next_block.max(function.block_capacity() as u32),
        None,
    );
    if Some(block) == function.entry() {
        builder.lower_arguments()?;
    } else if builder.target.dag.fixed_args_in_every_block
        && let Some((offsets, objects)) = builder.info.fixed_args.clone()
    {
        builder.dag.fixed_offsets.extend(offsets);
        builder.dag.fixed_objects.extend(objects);
    }
    // selection starts at the first non-phi (`getFirstNonPHIIt`)
    for inst in
        function.iter_block(block).filter(|inst| function.instruction(*inst).opcode != Opcode::Phi).collect::<Vec<_>>()
    {
        builder.visit(inst)?;
        if builder.had_tail_call {
            break;
        }
    }
    let root = builder.control_root();
    builder.dag.set_root(root);
    let switch_name = dag_name(&builder.dag, block);
    let values: Vec<(ValueId, SDValue)> = builder.node_map.iter().map(|(id, one)| (id, *one)).collect();
    let Builder { dag, phi_updates, live_ins, deferred, order, info, next_synthetic, tail_calls, .. } = builder;
    // `FinishBasicBlock`: the blocks the switch lowering made, in a layout that
    // is final
    let mut extra = Vec::new();
    let mut next = next_synthetic;
    // the blocks the lowerings made are emitted in the layout they were placed
    // in: a branch to the next block falls through, so the order they were
    // built in (a jump table's block before the header that precedes it) is
    // wrong. The pin builds them in `SwitchCases`/`JTCases` order and lays the
    // blocks out as they were inserted.
    let mut deferred = deferred;
    deferred.sort_by_key(|item| order.iter().position(|one| *one == item.block()));
    for item in deferred {
        let block = item.block();
        let mut one = Builder::new(
            module,
            function,
            layout,
            target,
            arch,
            convention,
            info,
            block,
            order.clone(),
            next,
            Some(switch_name.clone()),
        );
        one.visit_deferred(item)?;
        let root = one.control_root();
        one.dag.set_root(root);
        next = one.next_synthetic;
        extra.push((
            block,
            BlockDag {
                dag: one.dag,
                phi_updates: Vec::new(),
                live_ins: Vec::new(),
                extra: Vec::new(),
                tail_calls: one.tail_calls,
                values: Vec::new(),
            },
        ));
    }
    info.next_block = next;
    Ok(BlockDag { dag, phi_updates, live_ins, extra, tail_calls, values })
}

/// The empty DAG of `block`, with the function's names: the one `Builder`
/// starts from and FastISel's blocks do.
pub fn fresh_dag(
    module: &Module,
    function: &Function,
    target: &BuilderTarget,
    info: &mut FunctionLoweringInfo,
    block: BlockId,
    synthetic_name: Option<String>,
) -> SelectionDAG {
    let fp_extended = function.attrs.iter().any(|attr| {
        matches!(
            attr,
            llrm_mir::Attribute::Str(name, Some(value))
                if name == llrm_mir::constantfolding::FP_EVAL && value == llrm_mir::constantfolding::FP_EVAL_EXTENDED
        )
    });
    let opt_size = target.opt_size
        || llrm_mir::memory::has(&function.attrs, "optsize")
        || llrm_mir::memory::has(&function.attrs, "minsize");
    let mut dag = SelectionDAG::new(DagConfig { fp_extended, opt_size, ..target.dag.clone() });
    let module_tables = info.module_tables.clone();
    let tables = info
        .tables
        .get_or_insert_with(|| {
            let (global_names, local_symbols) = module_tables.unwrap_or_else(|| {
                super::function_lowering::module_tables(
                    module,
                    target.dag.dso_local_symbols,
                    target.dag.defined_dso_local,
                )
            });
            super::function_lowering::Tables {
                global_names,
                local_symbols,
                block_names: std::rc::Rc::new(
                    (0..function.block_capacity())
                        .map(|at| function.block(BlockId(at as u32)).name.clone().unwrap_or_else(|| format!("bb{at}")))
                        .collect(),
                ),
                abi_layout: module
                    .datalayout
                    .as_deref()
                    .and_then(|text| DataLayout::parse(text).ok())
                    .map(std::rc::Rc::new),
            }
        })
        .clone();
    dag.global_names = tables.global_names;
    dag.local_symbols = tables.local_symbols;
    dag.block_names = tables.block_names;
    dag.synthetic_fill = synthetic_name.unwrap_or_else(|| dag_name(&dag, block));
    dag.abi_layout = tables.abi_layout;
    dag
}

fn dag_name(
    dag: &SelectionDAG,
    block: BlockId,
) -> String {
    dag.block_name(block.0).to_owned()
}

/// An attribute that moves an argument out of the place its type gives it
/// (`sret` to `x8`, `byval` to memory, `inreg`, `nest`, the Swift ones): a
/// target's calling hook that does not place them refuses.
fn has_sret(attrs: &[llrm_mir::opcode::Attribute]) -> bool {
    attrs
        .iter()
        .any(
            |attr| matches!(
                attr,
                llrm_mir::opcode::Attribute::Type(name, _) if name == "sret"
            ),
        )
}

fn relocating_attribute(attrs: &[llrm_mir::opcode::Attribute]) -> Option<&'static str> {
    use llrm_mir::opcode::Attribute;
    const TYPED: [&str; 5] = ["sret", "byval", "byref", "inalloca", "preallocated"];
    const FLAGS: [&str; 5] = ["inreg", "nest", "swiftself", "swifterror", "swiftasync"];
    attrs
        .iter()
        .find_map(
            |attr| match attr {
                Attribute::Type(name, _) => TYPED.into_iter().find(|one| name == one),
                Attribute::Flag(name) => FLAGS.into_iter().find(|one| name == one),
                _ => None,
            },
        )
}

impl<'a> Builder<'a> {
    /// The whole target description, for the paths that read x86-style
    /// `calling.toml` conventions, string registers and runtime routines.
    /// `Target::string_registers`; none for a target with no x86-style
    /// description.
    fn string_instructions(&self) -> Option<llrm_target::StringRegisters> {
        self.arch.full().and_then(|arch| arch.string_registers())
    }

    fn full_arch(&self) -> Result<&'a dyn llrm_target::Target, Refused> {
        self.arch.full().ok_or(Refused("a target with no x86-style description"))
    }

    #[allow(clippy::too_many_arguments)]
    fn new(
        module: &'a Module,
        function: &'a Function,
        layout: &'a DataLayout,
        target: &'a BuilderTarget,
        arch: &'a dyn llrm_target::BuilderArch,
        convention: &'a Convention,
        info: &'a mut FunctionLoweringInfo,
        block: BlockId,
        order: Vec<BlockId>,
        next_synthetic: u32,
        synthetic_name: Option<String>,
    ) -> Builder<'a> {
        let dag = fresh_dag(module, function, target, info, block, synthetic_name);
        Builder {
            current: None,
            prelowered: Default::default(),
            module,
            function,
            layout,
            target,
            arch,
            convention,
            info,
            live_ins: Vec::new(),
            dag,
            node_map: IdMap::new(),
            pending_loads: Vec::new(),
            pending_exports: Vec::new(),
            pending_constrained_fp: Vec::new(),
            pending_constrained_fp_strict: Vec::new(),
            constants_out: HashMap::default(),
            phi_updates: Vec::new(),
            tail_calls: Vec::new(),
            tail_candidate: None,
            sibcall: false,
            variadic_call: false,
            interrupt_call: false,
            variadic_count: None,
            win64_va: false,
            variadic_shadows: Vec::new(),
            call_clobbers: Vec::new(),
            call_attrs_move_arguments: false,
            call_sret: Vec::new(),
            call_blocks: Vec::new(),
            call_pointers: Vec::new(),
            call_convention: 0,
            call_result_assert: None,
            call_result_range_bits: None,
            fixed_args: 0,
            had_tail_call: false,
            volatile_memory: false,
            block,
            order,
            deferred: Vec::new(),
            next_synthetic,
            plan: None,
        }
    }
}

struct Builder<'a> {
    /// The instruction being visited.
    current: Option<InstId>,
    /// Compares made early, at the call whose flags they read.
    prelowered: llrm_mir::dense::IdSet<InstId>,
    module: &'a Module,
    function: &'a Function,
    layout: &'a DataLayout,
    target: &'a BuilderTarget,
    arch: &'a dyn llrm_target::BuilderArch,
    convention: &'a Convention,
    live_ins: Vec<(RegId, u32)>,
    info: &'a mut FunctionLoweringInfo,
    dag: SelectionDAG,
    node_map: IdMap<ValueId, SDValue>,
    pending_loads: Vec<SDValue>,
    pending_exports: Vec<SDValue>,
    /// `PendingConstrainedFP`: the out chains of `fpexcept.ignore` and
    /// `maytrap` constrained operations, not yet joined to the root.
    pending_constrained_fp: Vec<SDValue>,
    /// `PendingConstrainedFPStrict`: the same for `fpexcept.strict`.
    pending_constrained_fp_strict: Vec<SDValue>,
    constants_out: HashMap<ConstantId, u32>,
    phi_updates: Vec<(ValueId, u32)>,
    tail_calls: Vec<InstId>,
    /// The call being built if it is in tail position (step 1), until
    /// `visit_call` has its convention to ask the target about.
    tail_candidate: Option<InstId>,
    /// The call `visit_call` is lowering is a sibling call: `lower_call` makes
    /// a `TC_RETURN`.
    sibcall: bool,
    /// The call `visit_call` is lowering is to a variadic function: at m64
    /// `lower_call` sets `al` to the vector registers it uses.
    variadic_call: bool,
    /// The call `visit_call` is lowering is to an interrupt function, which
    /// returns by `iret`: `lower_call` pushes the flags it pops.
    interrupt_call: bool,
    /// The convention of the variadic call being lowered counts its vector
    /// registers in `al` (SysV); Win64 has no count.
    /// The register a variadic call sets to the number of vector registers it
    /// uses, in the call's convention.
    variadic_count: Option<RegId>,
    /// The function being lowered keeps Win64's `va_list`, the bare pointer.
    win64_va: bool,
    /// Win64: the integer register of each argument position, where a vector
    /// argument of a variadic call is copied as well
    /// (`LowerCall`'s "XMM reg to the corresponding shadow reg").
    variadic_shadows: Vec<RegId>,
    /// The pin numbers of the registers the call being lowered clobbers (its
    /// `RegisterMask`).
    call_clobbers: Vec<u16>,
    /// The call being lowered has an argument whose attribute moves it
    /// (`relocating_attribute`).
    call_attrs_move_arguments: bool,
    /// The arguments of the call being lowered that carry `sret`.
    call_sret: Vec<bool>,
    /// The block each value of the call being lowered belongs to.
    call_blocks: Vec<Consecutive>,
    /// The arguments of the call being lowered that are pointers
    /// (`ArgFlags.isPointer()`); none listed means none are.
    call_pointers: Vec<bool>,
    /// The LLVM calling convention of the call `visit_call` is lowering.
    call_convention: u32,
    /// The `AssertSext`/`AssertZext` a call's `signext`/`zeroext` result asks
    /// for.
    call_result_assert: Option<ISD>,
    /// The signed bits a call's `range` return attribute (the call's or the
    /// callee's, `CallBase::getRange`) leaves its result: `AssertSext` of that
    /// width.
    call_result_range_bits: Option<u32>,
    /// The parameters the callee declares: the arguments after them are
    /// variadic.
    fixed_args: usize,
    /// A `TC_RETURN` ended the block: nothing after the call is built.
    had_tail_call: bool,
    /// The memory intrinsic being lowered is volatile.
    volatile_memory: bool,
    block: BlockId,
    /// The blocks in layout order, with the ones a switch lowering adds.
    order: Vec<BlockId>,
    deferred: Vec<switch::Deferred>,
    next_synthetic: u32,
    plan: Option<super::switchcg::SwitchPlan>,
}

fn flags_of(flags: llrm_mir::opcode::Flags) -> SDNodeFlags {
    use llrm_mir::opcode::Flags;
    SDNodeFlags::default()
        .with(SDNodeFlags::NO_UNSIGNED_WRAP, flags.contains(Flags::NUW))
        .with(SDNodeFlags::NO_SIGNED_WRAP, flags.contains(Flags::NSW))
        .with(SDNodeFlags::EXACT, flags.contains(Flags::EXACT))
        .with(SDNodeFlags::DISJOINT, flags.contains(Flags::DISJOINT))
        .with(SDNodeFlags::NON_NEG, flags.contains(Flags::NNEG))
        .with(SDNodeFlags::SAME_SIGN, flags.contains(Flags::SAMESIGN))
        .with(SDNodeFlags::NO_NANS, flags.contains(Flags::NNAN))
        .with(SDNodeFlags::NO_INFS, flags.contains(Flags::NINF))
        .with(SDNodeFlags::NO_SIGNED_ZEROS, flags.contains(Flags::NSZ))
        .with(SDNodeFlags::ALLOW_RECIPROCAL, flags.contains(Flags::ARCP))
        .with(SDNodeFlags::ALLOW_CONTRACT, flags.contains(Flags::CONTRACT))
        .with(SDNodeFlags::ALLOW_REASSOC, flags.contains(Flags::REASSOC))
}

fn float_cond_code(predicate: llrm_mir::opcode::FloatPredicate) -> CondCode {
    use llrm_mir::opcode::FloatPredicate as P;
    match predicate {
        P::False => CondCode::SetFalse,
        P::Oeq => CondCode::SetOEq,
        P::Ogt => CondCode::SetOGt,
        P::Oge => CondCode::SetOGe,
        P::Olt => CondCode::SetOLt,
        P::Ole => CondCode::SetOLe,
        P::One => CondCode::SetONe,
        P::Ord => CondCode::SetO,
        P::Ueq => CondCode::SetUEq,
        P::Ugt => CondCode::SetUGt,
        P::Uge => CondCode::SetUGe,
        P::Ult => CondCode::SetULt,
        P::Ule => CondCode::SetULe,
        P::Une => CondCode::SetUNe,
        P::Uno => CondCode::SetUo,
        P::True => CondCode::SetTrue,
    }
}

fn cond_code(predicate: IntPredicate) -> CondCode {
    match predicate {
        IntPredicate::Eq => CondCode::SetEq,
        IntPredicate::Ne => CondCode::SetNe,
        IntPredicate::Ugt => CondCode::SetUGt,
        IntPredicate::Uge => CondCode::SetUGe,
        IntPredicate::Ult => CondCode::SetULt,
        IntPredicate::Ule => CondCode::SetULe,
        IntPredicate::Sgt => CondCode::SetGt,
        IntPredicate::Sge => CondCode::SetGe,
        IntPredicate::Slt => CondCode::SetLt,
        IntPredicate::Sle => CondCode::SetLe,
    }
}

impl Builder<'_> {
    /// `EVT::getVectorVT` of a whole-byte lane: the type legalizer widens a
    /// lane count no `MVT` has to the next power of two, and splits a power of
    /// two (`<64 x i32>`) to the vectors a register class holds.
    ///
    /// A target with no vector register takes any lane count: the legalizer
    /// takes the vector apart (`<1 x i32>` was refused).
    fn vector_type(
        &self,
        lane: MVT,
        count: u32,
    ) -> Option<EVT> {
        if self.target.legal_vectors.is_empty() {
            return Some(EVT::vector(lane, count));
        }
        if let Some(vector) = MVT::vector(lane, count) {
            return Some(EVT::Simple(vector));
        }
        let held = if count.is_power_of_two() {
            count > 1 && MVT::vectors().any(|vector| vector.element() == Some(lane))
        } else {
            MVT::vector(lane, count.next_power_of_two()).is_some()
        };
        // Booleans too (`<32 x i1>`, a compare of `<32 x i16>`): split in
        // halves to `v16i1`, whose lanes are promoted.
        let split = lane == MVT::I1 && count.is_power_of_two() && held;
        ((EVT::Simple(lane).size_in_bits() % 8 == 0 && held) || split).then(|| EVT::vector(lane, count))
    }

    fn type_of(
        &self,
        ty: TypeId,
    ) -> Result<EVT, Refused> {
        match self.module.context.types.get(ty) {
            Type::Int(bits) if (1..=128).contains(bits) => Ok(EVT::integer(*bits)),
            Type::Pointer(0) => Ok(self.target.dag.pointer),
            // a pair (selector, offset) is `far`; a flat space as wide as a
            // near pointer is one
            Type::Pointer(space) if self.layout.is_pair(*space) => Ok(MVT::Far.into()),
            Type::Pointer(space) if self.layout.pointer(*space).bits == self.layout.pointer(0).bits => {
                Ok(self.target.dag.pointer)
            }
            Type::Pointer(_) => Err(Refused("pointer in another address space")),
            Type::Float(kind) => Ok(EVT::Simple(match kind {
                llrm_mir::types::FloatKind::Float => MVT::F32,
                llrm_mir::types::FloatKind::Double => MVT::F64,
                llrm_mir::types::FloatKind::X86Fp80 => MVT::F80,
                llrm_mir::types::FloatKind::F128 => MVT::F128,
            })),
            Type::Vector { element, count } if self.target.dag.vectors => {
                // `v16i8`, `v8i16`, `v4i32`, `v2i64`: the vectors VR128 holds.
                match self.module.context.types.get(*element) {
                    // A lane count no `MVT` has (`<3 x i8>`) is an extended
                    // vector type: the type legalizer widens it.
                    Type::Int(bits) => MVT::integer(*bits)
                        .and_then(|lane| self.vector_type(lane, *count))
                        .ok_or(Refused("vector with no register class")),
                    // `v4f32`, `v2f64`
                    Type::Float(kind @ (llrm_mir::types::FloatKind::Float | llrm_mir::types::FloatKind::Double)) => {
                        let lane = if matches!(kind, llrm_mir::types::FloatKind::Float) { MVT::F32 } else { MVT::F64 };
                        self.vector_type(lane, *count).ok_or(Refused("vector with no register class"))
                    }
                    // `<2 x ptr>` lanes are the integers of the pointer's width
                    // (`getValueType`: a vector of pointers is `v2i64` on m64).
                    Type::Pointer(0) => match self.target.dag.pointer {
                        EVT::Simple(lane) => {
                            self.vector_type(lane, *count).ok_or(Refused("vector with no register class"))
                        }
                        _ => Err(Refused("vector with no register class")),
                    },
                    _ => Err(Refused("vector with no register class")),
                }
            }
            _ => Err(Refused("aggregate or vector value")),
        }
    }

    /// The register type a value of `vt` is carried in across blocks:
    /// itself when legal, else the next legal width up.
    fn register_type(
        &self,
        vt: EVT,
    ) -> Result<EVT, Refused> {
        if vt.is_vector() {
            return self.vector_breakdown(vt).map(|(register, _)| register);
        }
        if vt.is_floating_point() || vt == MVT::Far.into() {
            return Ok(vt);
        }
        let bits = vt.size_in_bits();
        self.target
            .legal_ints
            .iter()
            .find(|legal| **legal >= bits)
            .map(|legal| EVT::integer(*legal))
            .ok_or(Refused("integer wider than a register"))
    }

    /// `getVectorTypeBreakdown`: the vector is halved until a half has a
    /// register class; that type, and how many of it make the vector. The pin's
    /// intermediate and register types are one here (every legal vector is a
    /// register type).
    fn vector_breakdown(
        &self,
        vt: EVT,
    ) -> Result<(EVT, usize), Refused> {
        // no vector register at all: a register for each lane
        if self.target.legal_vectors.is_empty() && vt.is_vector() {
            return Ok((self.register_type(vt.element())?, vt.lanes() as usize));
        }
        let refused = Refused("vector with no register class");
        // A lane count that is no power of two is not halved: a register for
        // each lane (`getVectorTypeBreakdownImpl`: "Fall back to scalars if
        // there is no legal vector decomposition", TargetLoweringBase.cpp
        // L1750-1760; AArch64's `preferVectorizedNonPowerOfTwoTypeBreakdown`
        // is not translated).
        if let EVT::Vector(element, lanes) = vt
            && !lanes.is_power_of_two()
        {
            return Ok((self.register_type(EVT::Simple(element))?, lanes as usize));
        }
        let (element, mut lanes) = match vt {
            EVT::Simple(mvt) if vt.is_vector() => {
                if let Some(&(_, register)) = self.target.vector_registers.iter().find(|&&(from, _)| from == mvt) {
                    return Ok((EVT::Simple(register), 1));
                }
                (mvt.element().ok_or(refused)?, mvt.lanes().ok_or(refused)?)
            }
            EVT::Vector(element, lanes) if lanes.is_power_of_two() => (element, lanes),
            _ => return Err(refused),
        };
        let mut count = 1usize;
        loop {
            // DEVIATE VBD1 (owner x86-m64, exit 2027-03-10, row VBD1): booleans
            // are carried across blocks in the registers their
            // halves are promoted to; the pin's breakdown halves
            // `v32i1` down to scalars.
            let promoted = |half: MVT| {
                let found = self.target.vector_registers.iter().find(|&&(from, _)| from == half);
                found.filter(|_| element == MVT::I1).map(|&(_, register)| register)
            };
            match MVT::vector(element, lanes) {
                Some(half) if self.target.legal_vectors.contains(&half) => return Ok((EVT::Simple(half), count)),
                Some(half) if promoted(half).is_some() => return Ok((EVT::Simple(promoted(half).unwrap()), count)),
                _ if lanes > 1 => (lanes, count) = (lanes / 2, count * 2),
                _ => return Err(Refused("vector with no register class")),
            }
        }
    }

    /// How a value of `vt` is carried across blocks and calls: the type of
    /// each register and how many (an integer of twice the widest register
    /// is two of them).
    fn parts(
        &self,
        vt: EVT,
    ) -> Result<(EVT, usize), Refused> {
        if vt.is_vector() {
            // Arguments, results and calls carry one register.
            return match self.vector_breakdown(vt)? {
                (register, count) if count == 1 || !register.is_vector() => Ok((register, count)),
                _ => Err(Refused("vector wider than a register")),
            };
        }
        match self.register_type(vt) {
            Ok(reg_vt) => Ok((reg_vt, 1)),
            Err(_) => {
                let widest = EVT::integer(*self.target.legal_ints.last().expect("a legal integer"));
                // `getNumRegisters`: an integer wider than a register is
                // that many registers when the width is a power of two of them;
                // an odd width is first promoted to the next power of two
                // (`getTypeConversion`: `i63` is `i64`, as many registers as
                // that).
                let bits = vt.size_in_bits().next_power_of_two();
                let count = bits / widest.size_in_bits();
                if vt.is_integer() && bits % widest.size_in_bits() == 0 && count.is_power_of_two() {
                    Ok((widest, count as usize))
                } else {
                    Err(Refused("integer wider than a power-of-two count of registers"))
                }
            }
        }
    }

    /// `parts` for a value carried across blocks in virtual registers: a far
    /// pointer is two `i16` registers (offset, then selector), as the pin
    /// splits any expanded type (`RegsForValue`).
    fn register_parts(
        &self,
        vt: EVT,
    ) -> Result<(EVT, usize), Refused> {
        if vt == MVT::Far.into() {
            return Ok((EVT::I16, 2));
        }
        // the three words of its image, as a call passes it: an `i80` split
        // as an integer of 128 bits was three registers and a zero
        if self.is_f80_image(vt) {
            return Ok((EVT::I32, 3));
        }
        if let Some(int) = self.soft_float_integer(vt) {
            return self.parts(int);
        }
        if vt.is_vector() {
            return self.vector_breakdown(vt);
        }
        self.parts(vt)
    }

    /// Under soft float a float crosses blocks in the integer registers of
    /// its width; none of the float types has a register.
    fn soft_float_integer(
        &self,
        vt: EVT,
    ) -> Option<EVT> {
        self.softens(vt).then(|| EVT::integer(vt.size_in_bits()))
    }

    /// `getNumRegistersForCallingConv`: an integer a convention returns in
    /// `registers` registers is that many equal parts, even when it is a
    /// register type itself (an `i32` in `dx:ax` at real mode).
    fn parts_in(
        &self,
        vt: EVT,
        registers: usize,
    ) -> Result<(EVT, usize), Refused> {
        if registers == 2 && vt == MVT::Far.into() {
            return Ok((EVT::I16, 2));
        }
        if registers == 2 && vt.is_integer() && vt.size_in_bits() % 2 == 0 {
            return Ok((EVT::integer(vt.size_in_bits() / 2), 2));
        }
        self.parts(vt)
    }

    /// `getCopyToParts` for two parts: the high half is extracted first.
    fn split_value(
        &mut self,
        value: SDValue,
        part: EVT,
    ) -> [SDValue; 2] {
        let pointer = self.target.dag.pointer;
        let one = self.dag.get_constant(1, pointer);
        let zero = self.dag.get_constant(0, pointer);
        let high = self.dag.get_node(ISD::ExtractElement, part, &[value, one]);
        let low = self.dag.get_node(ISD::ExtractElement, part, &[value, zero]);
        [low, high]
    }

    /// A vector of `count` of `vt`'s lanes.
    fn lanes_of(
        vt: EVT,
        count: u32,
    ) -> EVT {
        let EVT::Simple(lane) = vt.element() else { unreachable!("a vector's lane is a simple type") };
        EVT::vector(lane, count)
    }

    /// `getCopyToParts` for `count` equal parts, a power of two: halves, then
    /// the halves' halves, the low part first.
    fn split_parts(
        &mut self,
        value: SDValue,
        part: EVT,
        count: usize,
    ) -> Vec<SDValue> {
        // a vector with no register of its own: a part for each lane
        let whole = self.dag.value_type(value);
        if whole.is_vector() && !part.is_vector() {
            return (0..count)
                .map(|at| {
                    let index = self.dag.get_constant(at as u128, self.target.dag.pointer);
                    let lane = self.dag.get_node(ISD::ExtractElement, whole.element(), &[value, index]);
                    if whole.element() == part { lane } else { self.dag.get_node(ISD::AnyExtend, part, &[lane]) }
                })
                .collect();
        }
        // `getCopyToPartsVector`, as many parts as intermediates: the vector is
        // cut into its register-sized pieces.
        if part.is_vector() {
            let lanes = part.lanes();
            // Promoted lanes (booleans): each piece is cut in the value's lane
            // type, then extended to the register's.
            let piece = Self::lanes_of(self.dag.value_type(value), lanes);
            return (0..count)
                .map(|at| {
                    let index = self.dag.get_constant(u128::from(at as u32 * lanes), EVT::I64);
                    let cut = self.dag.get_node(ISD::ExtractSubvector, piece, &[value, index]);
                    if piece == part { cut } else { self.dag.get_node(ISD::AnyExtend, part, &[cut]) }
                })
                .collect();
        }
        // `getCopyToParts`: a value narrower than its parts together (`i63` in
        // eight bytes) is extended to their width first.
        let total = part.size_in_bits() * count as u32;
        let value = if self.dag.value_type(value).size_in_bits() < total {
            self.dag.get_node(ISD::AnyExtend, EVT::integer(total), &[value])
        } else {
            value
        };
        if count == 2 {
            return self.split_value(value, part).to_vec();
        }
        let half = EVT::integer(self.dag.value_type(value).size_in_bits() / 2);
        let [low, high] = self.split_value(value, half);
        let mut all = self.split_parts(low, part, count / 2);
        all.extend(self.split_parts(high, part, count / 2));
        all
    }

    /// `getCopyFromParts` for equal parts: the halves are paired, then the
    /// pairs.
    fn join_parts(
        &mut self,
        vt: EVT,
        pieces: &[SDValue],
        pointer: bool,
    ) -> SDValue {
        // `getCopyFromPartsVector`: the registers' vectors, concatenated, or
        // the vector of the lanes they hold.
        if vt.is_vector() && !self.dag.value_type(pieces[0]).is_vector() {
            let lanes: Vec<SDValue> = pieces
                .iter()
                .map(|&piece| {
                    if self.dag.value_type(piece) == vt.element() {
                        piece
                    } else {
                        self.dag.get_node(ISD::Truncate, vt.element(), &[piece])
                    }
                })
                .collect();
            return self.dag.get_build_vector(vt, &lanes);
        }
        if vt.is_vector() {
            let part = self.dag.value_type(pieces[0]);
            let piece = Self::lanes_of(vt, part.lanes());
            if piece == part {
                return self.dag.get_node(ISD::ConcatVectors, vt, pieces);
            }
            let cut: Vec<SDValue> = pieces.iter().map(|one| self.dag.get_node(ISD::Truncate, piece, &[*one])).collect();
            return self.dag.get_node(ISD::ConcatVectors, vt, &cut);
        }
        // `getCopyFromParts`: parts wider together than the value (eight bytes
        // for an `i63`) are joined at their width and truncated.
        let total = pieces.iter().map(|piece| self.dag.value_type(*piece).size_in_bits()).sum::<u32>();
        if vt.is_integer() && total > vt.size_in_bits() {
            let wide = EVT::integer(total);
            let joined = self.join_parts(wide, pieces, false);
            return self.dag.get_node(ISD::Truncate, vt, &[joined]);
        }
        if pieces.len() == 2 {
            return self.dag.get_node_flags(ISD::BuildPair, vt, pieces, pair_kind(vt, pointer));
        }
        let half = EVT::integer(vt.size_in_bits() / 2);
        let (low, high) = pieces.split_at(pieces.len() / 2);
        let pair = [self.join_parts(half, low, false), self.join_parts(half, high, false)];
        self.dag.get_node_flags(ISD::BuildPair, vt, &pair, pair_kind(vt, pointer))
    }

    /// The path of the plan-based conventions carries one register or two.
    fn at_most_two(parts: usize) -> Result<(), Refused> {
        if parts > 2 { Err(Refused("integer wider than two registers")) } else { Ok(()) }
    }

    fn operand_type(
        &self,
        operand: Operand,
    ) -> Result<EVT, Refused> {
        let ty = self.function.operand_type(&self.module.context, operand).ok_or(Refused("block operand"))?;
        self.type_of(ty)
    }

    // ---- roots (SelectionDAGBuilder::updateRoot and friends)

    fn update_root(
        &mut self,
        pending: Vec<SDValue>,
    ) -> SDValue {
        let mut root = self.dag.get_root();
        if pending.is_empty() {
            return root;
        }
        let mut pending = pending;
        if self.dag.opcode(root) != ISD::EntryToken && !pending.iter().any(|chain| self.dag.operand(*chain, 0) == root)
        {
            pending.push(root);
        }
        root = if pending.len() == 1 { pending[0] } else { self.dag.get_token_factor(&pending) };
        self.dag.set_root(root);
        root
    }

    fn memory_root(&mut self) -> SDValue {
        let pending = std::mem::take(&mut self.pending_loads);
        self.update_root(pending)
    }

    /// `getRoot`: the pending constrained operations are chained with the
    /// pending loads.
    fn root(&mut self) -> SDValue {
        let constrained = std::mem::take(&mut self.pending_constrained_fp);
        let strict = std::mem::take(&mut self.pending_constrained_fp_strict);
        self.pending_loads.extend(constrained);
        self.pending_loads.extend(strict);
        self.memory_root()
    }

    /// `getControlRoot`: an `fpexcept.strict` operation is exported with the
    /// block's values.
    fn control_root(&mut self) -> SDValue {
        let strict = std::mem::take(&mut self.pending_constrained_fp_strict);
        self.pending_exports.extend(strict);
        let pending = std::mem::take(&mut self.pending_exports);
        self.update_root(pending)
    }

    // ---- values

    fn get_value(
        &mut self,
        operand: Operand,
    ) -> Result<SDValue, Refused> {
        match operand {
            Operand::Constant(constant) => self.constant_value(constant),
            Operand::Block(_) => Err(Refused("block as a value")),
            Operand::Value(value) => {
                if let Some(found) = self.node_map.get(&value) {
                    return Ok(*found);
                }
                if let Some(copy) = self.copy_from_regs(value)? {
                    return Ok(copy);
                }
                let made = self.value_impl(value)?;
                self.node_map.insert(value, made);
                Ok(made)
            }
        }
    }

    /// `LowerArguments` with X86's `LowerFormalArguments` over the target's
    /// `Convention`: a stack parameter is a load from a fixed object (indices
    /// -1, -2, ... in parameter order), a register parameter the copy of a
    /// live-in virtual register. A parameter read outside the entry block is
    /// also copied to a register of its own.
    fn lower_arguments(&mut self) -> Result<(), Refused> {
        let entry = self.function.entry();
        let mut outside = llrm_mir::dense::IdSet::<ValueId>::new();
        for &block in self.function.layout() {
            for inst in self.function.iter_block(block) {
                let instruction = self.function.instruction(inst);
                for operand in &instruction.operands {
                    if let Operand::Value(value) = operand {
                        if Some(block) != entry || instruction.opcode == Opcode::Switch {
                            outside.insert(*value);
                        }
                    }
                }
            }
        }
        if let Some(calling) = self.calling() {
            return self.lower_arguments_with(calling, &outside);
        }
        let mut fixed = 0;
        let mut elided_chains: Vec<SDValue> = Vec::new();
        for (at, &arg) in self.function.parameters().to_vec().iter().enumerate() {
            let declared = self.type_of(self.function.value(arg).ty)?;
            // No FPU: a float in registers arrives as the integer of its width.
            let soft = self.softens(declared)
                && declared.is_floating_point()
                && matches!(
                    self.convention.parameters.get(at),
                    Some(Parameter::Registers(_))
                );
            let vt = if soft { EVT::integer(declared.size_in_bits()) } else { declared };
            // the registers a convention names split a value as
            // `getNumRegisters` does
            let (mut part_vt, parts) = match self.convention.parameters.get(at) {
                Some(Parameter::Registers(regs)) => self.parts_in(vt, regs.len())?,
                _ => self.parts(vt)?,
            };
            Self::at_most_two(parts)?;
            // `CCPromoteToType<i32>`: a byte or word in a register is the
            // dword, whose high bits `zeroext`/`signext` assert
            if matches!(
                self.convention.parameters.get(at),
                Some(Parameter::Registers(_))
            )
                && parts == 1
                && vt.is_integer()
                && vt.size_in_bits() < 32
                && self.target.dag.pointer.size_in_bits() >= 32
            {
                part_vt = EVT::I32;
            }
            let entry_node = self.dag.entry_node();
            let mut pieces = Vec::new();
            match self.convention.parameters.get(at) {
                // a byval parameter is its bytes in the caller's frame: the
                // value is their address
                Some(Parameter::Bytes(offset)) => {
                    fixed += 1;
                    self.dag.fixed_offsets.insert(-fixed, *offset);
                    pieces.push(self.dag.get_frame_index(self.target.dag.pointer, -fixed));
                }
                Some(Parameter::Cell(offset)) => {
                    for part in 0..parts {
                        fixed += 1;
                        self.dag
                            .fixed_offsets
                            .insert(
                                -fixed,
                                offset
                                    + part as i64 * i64::from(part_vt.size_in_bits() / 8)
                                    + self.slot_end_adjust(part_vt),
                            );
                        let ptr = self.dag.get_frame_index(self.target.dag.pointer, -fixed);
                        // The fixed object is a whole stack slot
                        // (`CreateFixedObject`),
                        // aligned as one: a narrow argument's load is as
                        // aligned as the slot, which
                        // lets it widen (`loadi32` of an any-extend).
                        let align = (self.layout.align(&self.module.context.types, self.function.value(arg).ty) as u32)
                            .max(self.target.dag.pointer.size_in_bits() / 8);
                        let info = MemInfo {
                            mem_vt: part_vt,
                            align,
                            volatile: false,
                            base: MemBase::Stack(-fixed),
                            ext: None,
                            space: 0,
                            ordering: None,
                        };
                        let load = self.dag.get_load(part_vt, entry_node, ptr, info);
                        // `LowerMemArgument` makes the object immutable unless
                        // it is byval
                        // (`isImmutableObjectIndex`): the load is
                        // `isDereferenceableInvariantLoad`.
                        if self.info.elided_args.contains(&arg) {
                            // `tryToElideArgumentCopy`: the slot is the local
                            // now, written
                            // by the stores after this load, which orders them
                            elided_chains.push(SDValue { node: load.node, res: 1 });
                        } else {
                            self.dag.invariant_loads.insert(load.node);
                        }
                        pieces.push(load);
                    }
                }
                Some(Parameter::Registers(regs)) if regs.len() == parts => {
                    for reg in regs {
                        let vreg = self.info.new_reg();
                        self.live_ins.push((*reg, vreg));
                        pieces.push(self.dag.get_copy_from_reg(entry_node, vreg, part_vt));
                    }
                }
                _ => return Err(Refused("argument passed in several places or by value")),
            }
            let value = if parts == 2 {
                self.dag.get_node_flags(
                    ISD::BuildPair,
                    vt,
                    &pieces,
                    pair_kind(vt, self.is_pointer_type(self.function.value(arg).ty)),
                )
            } else if vt.is_integer() && vt.size_in_bits() < part_vt.size_in_bits() {
                // a narrow argument arrives in a register-sized slot, and
                // `zeroext`/`signext` says what is in the bits above it
                // (`getCopyFromParts` with the `AssertOp` of `LowerArguments`)
                let attrs = self.function.parameter_attrs.get(at).map_or(&[][..], Vec::as_slice);
                let assert = if llrm_mir::memory::has(attrs, "signext") {
                    Some(ISD::AssertSext)
                } else if llrm_mir::memory::has(attrs, "zeroext") {
                    Some(ISD::AssertZext)
                } else {
                    None
                };
                let piece = match assert {
                    Some(code) => {
                        let narrow = self.dag.get_value_type_node(vt);
                        self.dag.get_node(code, part_vt, &[pieces[0], narrow])
                    }
                    None => pieces[0],
                };
                self.dag.get_node(ISD::Truncate, vt, &[piece])
            } else {
                pieces[0]
            };
            let value = if soft { self.dag.get_node(ISD::BitCast, declared, &[value]) } else { value };
            self.node_map.insert(arg, value);
            if self.function.parameter_attrs.get(at).is_some_and(|attrs| {
                attrs
                    .iter()
                    .any(
                        |attr| matches!(
                            attr,
                            llrm_mir::opcode::Attribute::Type(name, _) if name == "sret"
                        ),
                    )
            }) {
                // X86 keeps the sret pointer in a register to return it
                let reg = self.info.new_reg();
                self.info.sret_reg = Some(reg);
                let copy = self.dag.get_copy_to_reg(entry_node, reg, value);
                self.dag.set_root(copy);
            }
            if self.arrives_in_virtual_register(arg, value) {
                continue;
            }
            if outside.contains(&arg) {
                let reg = self.info.create_reg(arg);
                self.copy_value_to_register(Operand::Value(arg), reg, ISD::AnyExtend)?;
            }
        }
        if !elided_chains.is_empty() {
            // `Chains.push_back(NewRoot)`: a TokenFactor of the loads and the
            // root
            let root = self.dag.get_root();
            elided_chains.push(root);
            let joined = self.dag.get_node(ISD::TokenFactor, EVT::OTHER, &elided_chains);
            self.dag.set_root(joined);
        }
        // `LowerFormalArguments`: the first variadic argument is the next
        // fixed object, which `va_start` stores the address of
        if self.module.signature(self.function.ty).2 {
            self.dag.var_args_frame_index = Some(-(fixed + 1));
            self.info.vararg_frame_index = Some(-(fixed + 1));
            if self.target.dag.pointer == EVT::I64 {
                self.save_variadic_registers(fixed)?;
            }
        }
        Ok(())
    }

    /// Whether the target cannot return a result of type `result` in
    /// registers: it is returned through a hidden pointer (`CanLowerReturn`
    /// false), asked of all its parts.
    fn demoted_result(
        &self,
        calling: &'static dyn TargetCalling,
        result: TypeId,
    ) -> Result<bool, Refused> {
        if self.module.context.types.is_void(result) {
            return Ok(false);
        }
        let mut parts = Vec::new();
        if self.is_aggregate(result) {
            for (leaf, _) in self.leaves(result)? {
                let pointer = self.is_pointer_type(leaf);
                parts.extend(self.calling_parts(self.type_of(leaf)?)?.into_iter().map(|vt| (vt, pointer)));
            }
        } else {
            let vt = self.type_of(result)?;
            let f80 = self.is_f80_image(vt);
            if f80 && calling.returns_f80_in_registers() {
                return Ok(false);
            }
            // Under soft float a float result is the integer of its width.
            let vt = if f80 { vt } else { self.soft_float_integer(vt).unwrap_or(vt) };
            if !f80 && self.lane_registers(vt).is_none() && (vt.is_floating_point() || !vt.is_integer()) {
                return Ok(false);
            }
            let pointer = self.is_pointer_type(result);
            parts.extend(self.calling_parts(vt)?.into_iter().map(|vt| (vt, pointer)));
        }
        Ok(!calling.can_lower_return(&parts))
    }

    /// The leaves of a result returned through memory, and their offsets.
    fn memory_result_leaves(
        &self,
        result: TypeId,
    ) -> Result<Vec<(TypeId, u64)>, Refused> {
        if self.is_aggregate(result) { self.leaves(result) } else { Ok(vec![(result, 0)]) }
    }

    /// `LowerArguments` with the target's `LowerFormalArguments`, which takes
    /// every parameter at once.
    fn lower_arguments_with(
        &mut self,
        calling: &'static dyn TargetCalling,
        outside: &llrm_mir::dense::IdSet<ValueId>,
    ) -> Result<(), Refused> {
        let parameters = self.function.parameters().to_vec();
        if self.function.parameter_attrs.iter().any(|attrs| self.moves_argument(calling, attrs)) {
            return Err(Refused("a parameter attribute that moves it, with a target's calling hook"));
        }
        let mut ins = Vec::new();
        let mut shapes = Vec::new();
        let (result, _, _) = self.module.signature(self.function.ty);
        let demoted = self.demoted_result(calling, result)?;
        if demoted {
            // `LowerArguments`: "put in an sret pointer parameter before all
            // the other parameters"
            let pointer = self.target.dag.pointer;
            let hidden = self.calling_parts(pointer)?;
            let split = hidden.len() > 1;
            ins.extend(hidden.into_iter().map(|vt| In {
                vt,
                pointer: true,
                arg_vt: pointer,
                split,
                sret: true,
                ext: Ext::Any,
                byval: None,
                consecutive: Consecutive::No,
            }));
        }
        let hidden_parts = ins.len();
        for &arg in &parameters {
            let ty = self.function.value(arg).ty;
            // An aggregate is passed leaf by leaf (`ComputeValueVTs`).
            let leaf_types: Vec<TypeId> = if self.is_aggregate(ty) {
                self.leaves(ty)?.into_iter().map(|(leaf, _)| leaf).collect()
            } else {
                vec![ty]
            };
            let at = parameters.iter().position(|one| *one == arg).unwrap_or(0);
            let attrs = self.function.parameter_attrs.get(at).map_or(&[][..], Vec::as_slice);
            let sret = has_sret(attrs);
            // `CCPassByVal`: a target that copies the bytes into the argument
            // area is told their size and alignment
            let byval = if calling.byval_in_area() { self.byval_of(attrs) } else { None };
            let ext = if llrm_mir::memory::has(attrs, "signext") {
                Ext::Sign
            } else if llrm_mir::memory::has(attrs, "zeroext") {
                Ext::Zero
            } else {
                Ext::Any
            };
            let mut leaves = Vec::new();
            let leaf_count = leaf_types.len();
            for (leaf_at, leaf) in leaf_types.into_iter().enumerate() {
                let vt = self.type_of(leaf)?;
                let pointer = self.is_pointer_type(leaf);
                let parts = self.calling_parts(vt)?;
                leaves.push((vt, parts.len(), pointer));
                let split = parts.len() > 1;
                let (count, last_leaf) = (parts.len(), leaf_at + 1 == leaf_count);
                ins.extend(parts.into_iter().enumerate().map(|(part_at, part)| In {
                    vt: part,
                    pointer,
                    arg_vt: vt,
                    split,
                    sret,
                    ext,
                    byval,
                    consecutive: self.block_member(ty, last_leaf && part_at + 1 == count),
                }));
            }
            shapes.push(leaves);
        }
        calling.accepts(&self.dag, Site::Arguments, &[], &ins).map_err(Refused)?;
        let entry = self.dag.entry_node();
        let mut offsets = Vec::new();
        let first_object = self.info.next_stack_object();
        let mut live_in = |reg: RegId| {
            let vreg = self.info.new_reg();
            self.live_ins.push((reg, vreg));
            vreg
        };
        let mut objects: Vec<(u32, bool)> = Vec::new();
        let mut make_object = |size: u32, offset: i64, immutable: bool| {
            offsets.push(offset);
            objects.push((size, immutable));
            -(offsets.len() as i32)
        };
        let mut parts = calling.lower_formal_arguments_in(
            self.function.calling_convention,
            &mut self.dag,
            entry,
            &ins,
            &mut make_object,
            &mut live_in,
        );
        // `SaveVarArgRegisters`: the save areas are stack objects made after
        // the allocas', numbered from the next frame index.
        let mut requests: Vec<(u32, u32)> = Vec::new();
        let area = if self.module.signature(self.function.ty).2 {
            let mut stack = |size: u32, align: u32| {
                requests.push((size, align));
                first_object + requests.len() as i32 - 1
            };
            calling.variadic_area(&mut self.dag, entry, &ins, &mut make_object, &mut stack, &mut live_in)
        } else {
            None
        };
        for (size, align) in requests {
            self.info.new_stack_object(size, align);
        }
        if let Some(area) = &area {
            self.dag.set_root(area.chain);
        }
        if demoted {
            // `DemoteRegister`: the hidden pointer is kept to store the result
            let rest = parts.split_off(hidden_parts);
            let hidden = self.join_from_calling(&parts, self.target.dag.pointer, None, true);
            parts = rest;
            let reg = self.info.new_reg();
            self.info.demote_reg = Some(reg);
            let copy = self.dag.get_copy_to_reg(self.dag.entry_node(), reg, hidden);
            self.dag.set_root(copy);
        }
        let (mut slot_offsets, mut slot_objects) =
            (std::collections::BTreeMap::new(), std::collections::BTreeMap::new());
        for (at, offset) in offsets.iter().enumerate() {
            self.dag.fixed_offsets.insert(-(at as i32 + 1), *offset);
            self.dag.fixed_objects.insert(-(at as i32 + 1), objects[at]);
            slot_offsets.insert(-(at as i32 + 1), *offset);
            slot_objects.insert(-(at as i32 + 1), objects[at]);
        }
        self.info.fixed_args = Some((slot_offsets, slot_objects));
        let mut next = 0;
        for (at, (&arg, leaves)) in parameters.iter().zip(shapes).enumerate() {
            let attrs = self.function.parameter_attrs.get(at).map_or(&[][..], Vec::as_slice);
            let mut values = Vec::new();
            for (vt, count, pointer) in leaves {
                values.push(self.join_from_calling(&parts[next..next + count], vt, extension_assert(attrs), pointer));
                next += count;
            }
            let value = self.merge(&values);
            self.node_map.insert(arg, value);
            if calling.returns_sret_pointer()
                && attrs.iter().any(|attr| {
                    matches!(
                        attr,
                        llrm_mir::opcode::Attribute::Type(name, _) if name == "sret"
                    )
                })
            {
                // `SRetReturnReg`: kept to be returned
                let reg = self.info.new_reg();
                self.info.sret_reg = Some(reg);
                let entry = self.dag.entry_node();
                let copy = self.dag.get_copy_to_reg(entry, reg, value);
                self.dag.set_root(copy);
            }
            if self.arrives_in_virtual_register(arg, value) {
                continue;
            }
            if outside.contains(&arg) {
                let reg = self.info.create_reg(arg);
                self.copy_value_to_register(Operand::Value(arg), reg, ISD::AnyExtend)?;
            }
        }
        if let Some(area) = area {
            self.info.variadic_area = Some(area);
        } else if self.module.signature(self.function.ty).2 {
            if let Some(buffer) = calling.variadic_buffer(&mut self.dag, ins.len()) {
                let reg = self.info.new_reg();
                let root = self.root();
                let copy = self.dag.get_copy_to_reg(root, reg, buffer);
                self.dag.set_root(copy);
                self.info.variadic_buffer = Some(reg);
            }
            let index = -(offsets.len() as i32 + 1);
            if let Some(offset) = calling.variadic_frame_offset(&ins) {
                self.dag.fixed_offsets.insert(index, offset);
            }
            self.dag.var_args_frame_index = Some(index);
            // `llrm.vararg.address` (DEVIATE VASTART-PROMOTE) names the same
            // first variadic argument
            self.info.vararg_frame_index = Some(index);
        }
        Ok(())
    }

    /// X86's `LowerFormalArguments` for a SysV x86-64 variadic function: the
    /// integer argument registers the named parameters did not take are stored
    /// in the register save area (one 8-byte slot each, in order) that
    /// `va_start` names. The vector registers' half of the area (48..176)
    /// is left unwritten until floating point is selected at m64 (DEVIATE
    /// SD238: a `double` passed to such a function is not read back).
    fn save_variadic_registers(
        &mut self,
        fixed: i32,
    ) -> Result<(), Refused> {
        let calling = self.full_arch()?.calling();
        let Some(found) = calling.by_number(self.function.calling_convention) else {
            return Err(Refused("va_start in a function with no convention"));
        };
        if found.positional {
            return self.home_variadic_registers(found, fixed);
        }
        let named: usize = self
            .convention
            .parameters
            .iter()
            .map(|parameter| match parameter {
                Parameter::Registers(regs) => regs.iter().filter(|reg| !reg.is_xmm()).count(),
                _ => 0,
            })
            .sum();
        let registers: Vec<RegId> =
            found.argument_registers.iter().map(|name| self.arch.register_named(name)).collect();
        let Some(save) = self.info.variadic_save else {
            return Err(Refused("va_start with no register save area"));
        };
        let pointer = self.target.dag.pointer;
        for (at, &register) in registers.iter().enumerate().skip(named) {
            let vreg = self.info.new_reg();
            self.live_ins.push((register, vreg));
            let entry = self.dag.entry_node();
            let value = self.dag.get_copy_from_reg(entry, vreg, pointer);
            let base = self.dag.get_frame_index(pointer, save);
            let slot = self.dag.get_constant(at as u128 * 8, pointer);
            let address = self.dag.get_node(ISD::Add, pointer, &[base, slot]);
            let info = MemInfo {
                mem_vt: pointer,
                align: 8,
                volatile: false,
                base: MemBase::Stack(save),
                ext: None,
                space: 0,
                ordering: None,
            };
            let root = self.control_root();
            let store = self.dag.get_store(root, value, address, info);
            self.dag.set_root(store);
        }
        // The vector argument registers named parameters did not take go to
        // the other half of the area, if `al` says any were used
        // (`VASTART_SAVE_XMM_REGS`).
        let vector_registers = found.float_argument_registers.len();
        let named_vectors = self
            .convention
            .parameters
            .iter()
            .map(|parameter| match parameter {
                Parameter::Registers(regs) => regs.iter().filter(|reg| reg.is_xmm()).count(),
                _ => 0,
            })
            .sum::<usize>();
        let vector_unread = vaarg::leaves_vector_save_unread(self.module, self.layout, self.function);
        if vector_registers > named_vectors && !vector_unread {
            let vreg = self.info.new_reg();
            let count = found.variadic_vector_register.as_deref().expect("a save area with a vector count register");
            self.live_ins.push((self.byte_view(self.arch.register_named(count)), vreg));
            let entry = self.dag.entry_node();
            let al = self.dag.get_copy_from_reg(entry, vreg, EVT::I8);
            let frame = self.dag.get_constant_with(save as u128, EVT::I32, true, false);
            let first = self
                .dag
                .get_constant_with(
                    (found.argument_registers.len() * 8 + named_vectors * 16) as u128,
                    EVT::I32,
                    true,
                    false,
                );
            let root = self.control_root();
            let saved = self
                .dag
                .get_node(
                    LoweringNodes::need(self.target.dag.nodes.vector_save, "va_start vector save")?,
                    EVT::OTHER,
                    &[root, al, frame, first],
                );
            self.dag.set_root(saved);
        }
        let fp_offset = (found.argument_registers.len() * 8 + named_vectors * 16) as u32;
        self.dag.var_args_save = Some((save, named as u32 * 8, fp_offset));
        self.dag.var_args_fp_unread = vector_unread;
        Ok(())
    }

    /// `LowerFormalArguments` under Win64: each unnamed integer register is
    /// stored to its home slot in the caller's shadow space, and `va_start`
    /// points at the first of them, a plain `char *` (no register save area,
    /// no vector registers).
    fn home_variadic_registers(
        &mut self,
        found: &llrm_target::calling::Convention,
        fixed: i32,
    ) -> Result<(), Refused> {
        let pointer = self.target.dag.pointer;
        let named = self.convention.parameters.len();
        let first = self.full_arch()?.first_argument_offset(false);
        let mut object = fixed;
        for (at, name) in found.argument_registers.iter().enumerate().skip(named) {
            object += 1;
            self.dag.fixed_offsets.insert(-object, first + at as i64 * 8);
            let vreg = self.info.new_reg();
            self.live_ins.push((self.arch.register_named(name), vreg));
            let entry = self.dag.entry_node();
            let value = self.dag.get_copy_from_reg(entry, vreg, pointer);
            let address = self.dag.get_frame_index(pointer, -object);
            let info = MemInfo {
                mem_vt: pointer,
                align: 8,
                volatile: false,
                base: MemBase::Stack(-object),
                ext: None,
                space: 0,
                ordering: None,
            };
            let root = self.control_root();
            let store = self.dag.get_store(root, value, address, info);
            self.dag.set_root(store);
        }
        self.dag.var_args_frame_index = Some(-(fixed + 1));
        self.win64_va = true;
        Ok(())
    }

    /// `visitInvoke`: the call, then the branch to the normal block. The
    /// unwind edge is a CFG edge only; QB's runtime enters its pad, so no
    /// `EH_LABEL`s or tables (DEVIATE SD102).
    fn visit_invoke(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
        info: &llrm_mir::opcode::CallInfo,
    ) -> Result<(), Refused> {
        // the arguments, the normal and unwind blocks, then the callee
        let [.., Operand::Block(normal), Operand::Block(_), callee] = instruction.operands[..] else {
            return Err(Refused("invoke without its blocks"));
        };
        let mut call = instruction.clone();
        call.operands.truncate(instruction.operands.len() - 3);
        call.operands.push(callee);
        self.visit_call(&call, info)?;
        // `visitInvoke`: the result, if read outside this block, is made a
        // virtual register here (a terminator is skipped by the export in
        // `visit`).
        if let Some(result) = instruction.result {
            if let Some(reg) = self.info.value_regs.get(&result).copied() {
                self.copy_value_to_register(Operand::Value(result), reg, ISD::AnyExtend)?;
            }
        }
        let root = self.control_root();
        let dest = self.dag.get_basic_block(normal.0);
        let node = self.dag.get_node(ISD::Br, EVT::OTHER, &[root, dest]);
        self.dag.set_root(node);
        Ok(())
    }

    /// `visitCall` through `LowerCallTo` and X86's `LowerCall`, for a direct
    /// call of a function whose arguments and result fit single registers or
    /// the stack: `callseq_start`, the stack stores, the register copies,
    /// What `llrm_mir::atomic::lowered` left for x86: `atomicrmw xchg`, or a
    /// store that must be ordered, is `ATOMIC_SWAP` (the machine locks `xchg`
    /// without asking, so every ordering is met); `add`, `sub`, `and`, `or` and
    /// `xor` are `ATOMIC_LOAD_*` and a `cmpxchg` is
    /// `ATOMIC_CMP_SWAP_WITH_SUCCESS` (`visitAtomicRMW`,
    /// `visitAtomicCmpXchg`), which the target's tables select as `lock
    /// xadd`, `lock add` and `lock cmpxchg`.
    /// Whether the fence `info` orders only the compiler: single-thread scope,
    /// or weaker than the target's fence instruction, or no such instruction.
    fn compiler_fence(
        &self,
        info: llrm_mir::opcode::AtomicInfo,
    ) -> bool {
        info.single_thread || self.target.fence_instruction.is_none_or(|weakest| info.ordering < weakest)
    }

    /// A fence that needs no instruction is `MEMBARRIER`: no code, and no
    /// memory access moves across it.
    fn visit_compiler_fence(&mut self) -> Result<(), Refused> {
        let root = self.root();
        let barrier = self.dag.get_membarrier(root);
        self.dag.set_root(barrier);
        Ok(())
    }

    /// `visitFence`: an `ATOMIC_FENCE` the target lowers to its fence
    /// instruction.
    fn visit_fence(
        &mut self,
        info: llrm_mir::opcode::AtomicInfo,
    ) -> Result<(), Refused> {
        use llrm_mir::opcode::AtomicOrdering::*;
        let ordering = match info.ordering {
            Unordered => 1,
            Monotonic => 2,
            Acquire => 4,
            Release => 5,
            AcqRel => 6,
            SeqCst => 7,
        };
        let root = self.root();
        let fence = self.dag.get_atomic_fence(root, ordering, info.single_thread);
        self.dag.set_root(fence);
        Ok(())
    }

    fn visit_atomic(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
        info: llrm_mir::opcode::AtomicInfo,
    ) -> Result<(), Refused> {
        use llrm_mir::opcode::{AtomicKind, RmwOp};
        if info.kind == AtomicKind::Fence {
            return if self.compiler_fence(info) { self.visit_compiler_fence() } else { self.visit_fence(info) };
        }
        let arguments = &instruction.operands[..instruction.operands.len() - 1];
        if self.target.native_atomics {
            return self.visit_native_atomic(instruction, info);
        }
        let (pointer, value) = match info.kind {
            AtomicKind::Rmw(_) | AtomicKind::CmpXchg { .. } => (arguments[0], arguments[1]),
            AtomicKind::Store => (arguments[1], arguments[0]),
            _ => return Err(Refused("an atomic other than a store or a locked read-modify-write")),
        };
        if self.operand_type(pointer)? == MVT::Far.into() {
            return Err(Refused("an atomic access through a far pointer"));
        }
        let ty = self.function.operand_type(&self.module.context, value).ok_or(Refused("block operand"))?;
        let (src, ptr) = (self.get_value(value)?, self.get_value(pointer)?);
        let mem = self.mem_info(ty, info.align, true, pointer)?;
        let root = self.root();
        let (node, chain) = match info.kind {
            AtomicKind::Rmw(RmwOp::Xchg) | AtomicKind::Store => (self.dag.get_atomic_swap(root, ptr, src, mem), 1),
            AtomicKind::Rmw(op) => {
                let isd = match op {
                    RmwOp::Add => ISD::AtomicLoadAdd,
                    RmwOp::Sub => ISD::AtomicLoadSub,
                    RmwOp::And => ISD::AtomicLoadAnd,
                    RmwOp::Or => ISD::AtomicLoadOr,
                    RmwOp::Xor => ISD::AtomicLoadXor,
                    _ => return Err(Refused("an atomic read-modify-write that needs a compare-exchange loop")),
                };
                (self.dag.get_atomic_rmw(isd, root, ptr, src, mem), 1)
            }
            AtomicKind::CmpXchg { .. } => {
                let new = self.get_value(arguments[2])?;
                (self.dag.get_atomic_cmp_swap(Some(EVT::I1), root, ptr, src, new, mem), 2)
            }
            AtomicKind::Load | AtomicKind::Fence => unreachable!("refused above"),
        };
        self.dag.set_root(SDValue { node: node.node, res: chain });
        if let Some(result) = instruction.result {
            self.set_value(result, node);
        }
        Ok(())
    }

    /// `visitAtomicLoad`, `visitAtomicStore` and `visitAtomicRMW`: the node
    /// carries the instruction's ordering in its memory info.
    fn visit_native_atomic(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
        info: llrm_mir::opcode::AtomicInfo,
    ) -> Result<(), Refused> {
        use llrm_mir::opcode::{AtomicKind, RmwOp};
        let arguments = &instruction.operands[..instruction.operands.len() - 1];
        let (pointer, value) = match info.kind {
            AtomicKind::Load => (arguments[0], None),
            AtomicKind::Store => (arguments[1], Some(arguments[0])),
            AtomicKind::Rmw(_) | AtomicKind::CmpXchg { .. } => (arguments[0], Some(arguments[1])),
            _ => return Err(Refused("an atomic other than a load, store or read-modify-write")),
        };
        if self.operand_type(pointer)? == MVT::Far.into() {
            return Err(Refused("an atomic access through a far pointer"));
        }
        let ty = match value {
            Some(value) => self.function.operand_type(&self.module.context, value).ok_or(Refused("block operand"))?,
            None => instruction.ty,
        };
        let ptr = self.get_value(pointer)?;
        let mut mem = self.mem_info(ty, info.align, true, pointer)?;
        mem.ordering = Some(match info.kind {
            AtomicKind::CmpXchg { failure, .. } => info.ordering.merged(failure),
            _ => info.ordering,
        });
        let root = self.root();
        match (info.kind, value) {
            (AtomicKind::Load, _) => {
                let vt = self.type_of(ty)?;
                let load = self.dag.get_atomic_load(vt, root, ptr, mem);
                self.dag.set_root(SDValue { node: load.node, res: 1 });
                if let Some(result) = instruction.result {
                    self.set_value(result, load);
                }
            }
            (AtomicKind::Store, Some(value)) => {
                let src = self.get_value(value)?;
                let store = self.dag.get_atomic_store(root, ptr, src, mem);
                self.dag.set_root(store);
            }
            (AtomicKind::Rmw(op), Some(value)) => {
                let src = self.get_value(value)?;
                let old = match op {
                    RmwOp::Xchg => self.dag.get_atomic_swap(root, ptr, src, mem),
                    RmwOp::Add => self.dag.get_atomic_rmw(ISD::AtomicLoadAdd, root, ptr, src, mem),
                    RmwOp::Sub => self.dag.get_atomic_rmw(ISD::AtomicLoadSub, root, ptr, src, mem),
                    RmwOp::And => self.dag.get_atomic_rmw(ISD::AtomicLoadAnd, root, ptr, src, mem),
                    RmwOp::Or => self.dag.get_atomic_rmw(ISD::AtomicLoadOr, root, ptr, src, mem),
                    RmwOp::Xor => self.dag.get_atomic_rmw(ISD::AtomicLoadXor, root, ptr, src, mem),
                    RmwOp::Min if self.target.native_minmax_atomics => {
                        self.dag.get_atomic_rmw(ISD::AtomicLoadMin, root, ptr, src, mem)
                    }
                    RmwOp::Max if self.target.native_minmax_atomics => {
                        self.dag.get_atomic_rmw(ISD::AtomicLoadMax, root, ptr, src, mem)
                    }
                    RmwOp::UMin if self.target.native_minmax_atomics => {
                        self.dag.get_atomic_rmw(ISD::AtomicLoadUMin, root, ptr, src, mem)
                    }
                    RmwOp::UMax if self.target.native_minmax_atomics => {
                        self.dag.get_atomic_rmw(ISD::AtomicLoadUMax, root, ptr, src, mem)
                    }
                    _ => return Err(Refused("an atomic read-modify-write the DAG path does not take")),
                };
                self.dag.set_root(SDValue { node: old.node, res: 1 });
                if let Some(result) = instruction.result {
                    self.set_value(result, old);
                }
            }
            (AtomicKind::CmpXchg { .. }, Some(expected)) => {
                let expected = self.get_value(expected)?;
                let new = self.get_value(arguments[2])?;
                let swap = self.dag.get_atomic_cmp_swap(Some(EVT::I1), root, ptr, expected, new, mem);
                self.dag.set_root(SDValue { node: swap.node, res: 2 });
                if let Some(result) = instruction.result {
                    self.set_value(result, swap);
                }
            }
            _ => unreachable!("the kinds were matched above"),
        }
        Ok(())
    }

    /// `visitTargetIntrinsic`: `INTRINSIC_WO_CHAIN` without side effects,
    /// else `INTRINSIC_W_CHAIN` (or `INTRINSIC_VOID` with no result), the id
    /// a target constant before the arguments.
    fn visit_target_intrinsic(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
        info: &llrm_mir::opcode::CallInfo,
        found: super::target_calling::TargetIntrinsic,
    ) -> Result<(), Refused> {
        let arguments = &instruction.operands[..instruction.operands.len() - 1];
        let (result_type, _, _) = self.module.signature(info.function_type);
        let void = self.module.context.types.is_void(result_type);
        let mut ops = Vec::with_capacity(arguments.len() + 2);
        if found.chained {
            ops.push(self.root());
        }
        ops.push(self.dag.get_constant_with(u128::from(found.id), self.target.dag.pointer, true, false));
        for argument in arguments {
            ops.push(self.get_value(*argument)?);
        }
        let node = match (found.chained, void) {
            (false, true) => return Err(Refused("a target intrinsic with no result and no side effects")),
            (false, false) => {
                let vt = self.type_of(result_type)?;
                self.dag.get_node_multi(ISD::IntrinsicWoChain, &[vt], &ops)
            }
            (true, true) => {
                let node = self.dag.get_node_multi(ISD::IntrinsicVoid, &[EVT::OTHER], &ops);
                self.dag.set_root(node);
                return Ok(());
            }
            // An aggregate result (`ld3`'s three vectors) is the node's results
            // in order, then the chain, as `ComputeValueVTs` makes them.
            (true, false) if self.is_aggregate(result_type) => {
                let mut vts = Vec::new();
                for (leaf, _) in self.leaves(result_type)? {
                    vts.push(self.type_of(leaf)?);
                }
                vts.push(EVT::OTHER);
                let node = self.dag.get_node_multi(ISD::IntrinsicWChain, &vts, &ops);
                let chain = vts.len() as u8 - 1;
                self.dag.set_root(SDValue { node: node.node, res: chain });
                let parts: Vec<SDValue> = (0..chain).map(|res| SDValue { node: node.node, res }).collect();
                let merged = self.merge(&parts);
                if let Some(result) = instruction.result {
                    self.set_value(result, merged);
                }
                return Ok(());
            }
            (true, false) => {
                let vt = self.type_of(result_type)?;
                self.dag.get_node_multi(ISD::IntrinsicWChain, &[vt, EVT::OTHER], &ops)
            }
        };
        if found.chained {
            self.dag.set_root(SDValue { node: node.node, res: 1 });
        }
        if let Some(result) = instruction.result {
            self.set_value(result, SDValue { node: node.node, res: 0 });
        }
        Ok(())
    }

    /// A call of `llrm.x86.udiv64by32 hi, lo, d` (DEVIATE DV1): the divide
    /// instruction's quotient and remainder as the low and high halves of the
    /// `i64` result.
    fn visit_wide_divide(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
    ) -> Result<(), Refused> {
        let arguments = &instruction.operands[..instruction.operands.len() - 1];
        let [hi, lo, divisor] = arguments else { return Err(Refused("a wide divide of other than three operands")) };
        let (hi, lo, divisor) = (self.get_value(*hi)?, self.get_value(*lo)?, self.get_value(*divisor)?);
        let node = self
            .dag
            .get_node_multi(
                LoweringNodes::need(self.target.dag.nodes.wide_divide, "wide divide")?,
                &[EVT::I32, EVT::I32],
                &[hi, lo, divisor],
            );
        let pair = [SDValue { node: node.node, res: 0 }, SDValue { node: node.node, res: 1 }];
        let value = self.dag.get_node(ISD::BuildPair, EVT::I64, &pair);
        self.set_value(instruction.result.ok_or(Refused("a wide divide without a result"))?, value);
        Ok(())
    }

    /// `X86ISD::CALL`, `callseq_end`, then the result read back.
    fn visit_call(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
        info: &llrm_mir::opcode::CallInfo,
    ) -> Result<(), Refused> {
        let (callee, arguments) = instruction.operands.split_last().expect("a call names its callee");
        // A direct call names a function; an indirect one calls the value.
        let direct = match *callee {
            Operand::Constant(id) => match self.module.context.get(id).kind {
                ConstantKind::Global(global) => Some(global),
                // a constant expression (`inttoptr`, a cast of a global): the
                // value is the callee, as for a pointer in a register
                _ => None,
            },
            _ => None,
        };
        if let Some(atomic) = direct
            .and_then(|global| self.module.global(global).name.owned())
            .and_then(|name| llrm_mir::atomic::decode(&name))
        {
            return self.visit_atomic(instruction, atomic);
        }
        if direct
            .and_then(|global| self.module.global(global).name.owned())
            .is_some_and(|name| llrm_mir::intrinsics::is_wide_divide(&name))
        {
            return self.visit_wide_divide(instruction);
        }
        if let Some(intrinsic) = direct.and_then(|global| self.module.global(global).intrinsic()) {
            let name = direct.and_then(|global| self.module.global(global).name.owned()).unwrap_or_default();
            if intrinsic == llrm_mir::intrinsics::Intrinsic::Asm {
                return self.visit_asm(instruction, &name);
            }
            if intrinsic == llrm_mir::intrinsics::Intrinsic::Code {
                return self.visit_code(instruction, &name);
            }
            // the refusal names the intrinsic; the few that are never built are
            // leaked once each
            return self
                .visit_intrinsic(instruction, info, &intrinsic)
                .map_err(
                    |why| if why.0 == "intrinsic call" {
                        Refused(Box::leak(format!("intrinsic call {name}").into_boxed_str()))
                    } else {
                        why
                    },
                );
        }
        if let Some(found) = direct
            .and_then(|global| self.module.global(global).name.owned())
            .and_then(|name| self.calling().and_then(|calling| calling.intrinsic(&name)))
        {
            return self.visit_target_intrinsic(instruction, info, found);
        }
        // An `llvm.` name that no case above lowered is an intrinsic nobody
        // wrote (the pin's `visitIntrinsicCall` has a case for each): a call to
        // a symbol of that name is silent wrong code, no library defines it
        // (`llvm.frameaddress` was tail called by name on z80, `llvm.pow.f64`
        // called by name on m68k).
        if let Some(name) = direct.and_then(|global| self.module.global(global).name.owned())
            && name.starts_with("llvm.")
        {
            return Err(Refused(Box::leak(format!("intrinsic call {name}").into_boxed_str())));
        }
        if let Some(global) = direct
            && self.visit_float_libcall(instruction, info, global)?
        {
            return Ok(());
        }
        if let Some(calling) = self.calling()
            && !calling.supports_convention(info.calling_convention)
        {
            return Err(Refused("a calling convention the target's hook does not place"));
        }
        let mut flags_answer = false;
        if let Some(verdicts) = &self.target.runtime_calls
            && direct
                .and_then(|global| self.module.global(global).name.owned())
                .is_some_and(|name| name.starts_with(llrm_hir::mir::RUNTIME))
        {
            match self.current.and_then(|inst| verdicts.get(&inst)) {
                Some(Ok(answer)) => flags_answer = *answer == RuntimeAnswer::Flags,
                Some(Err(why)) => return Err(Refused(why)),
                None => return Err(Refused("call of a QB runtime routine nobody checked")),
            }
        }
        let mut arg_types = Vec::new();
        for argument in arguments {
            arg_types
                .push(self.function.operand_type(&self.module.context, *argument).ok_or(Refused("block argument"))?);
        }
        let (result_type, named, variadic) = self.module.signature(info.function_type);
        let named = named.len();
        // A target with a calling hook places every part itself: it reads no
        // plan.
        let hooked = self.calling().is_some();
        let first = if hooked { 0 } else { self.full_arch()?.first_argument_offset(false) };
        let plan = if hooked {
            Convention {
                parameters: Vec::new(),
                returns: Vec::new(),
                float_result: None,
                popped: 0,
                saved: Vec::new(),
                stack_arguments: 0,
                first: 0,
            }
        } else {
            crate::backend::isel::convention_for_abi(
                self.module,
                self.layout,
                self.full_arch()?,
                first,
                info.calling_convention,
                result_type,
                variadic,
                &arg_types,
                &info.argument_attrs,
                self.soft_float(),
            )
            .map_err(|_| Refused("call the convention does not describe"))?
        };
        // The callee's result as the caller's convention places it, and
        // whether it is an x87 result nobody reads
        // (`isEligibleForSiblingCallOpt` asks the pop of such a result
        // of the call that follows).
        let as_caller = if hooked || info.calling_convention == self.function.calling_convention {
            plan.clone()
        } else {
            crate::backend::isel::convention_for_abi(
                self.module,
                self.layout,
                self.full_arch()?,
                first,
                self.function.calling_convention,
                result_type,
                variadic,
                &arg_types,
                &info.argument_attrs,
                self.soft_float(),
            )
            .unwrap_or_else(|_| plan.clone())
        };
        let unused_x87_result = !hooked
            && !self.module.context.types.is_void(result_type)
            && plan.returns.is_empty()
            && plan.float_result.is_none()
            && !self.soft_float()
            && matches!(
                self.module.context.types.get(result_type),
                llrm_mir::types::Type::Float(_)
            )
            && self
                .current
                .and_then(|inst| self.function.instruction(inst).result)
                .is_none_or(|value| self.function.users(value).is_empty());
        if !hooked
            && let Some(tail) = self.tail_candidate.take()
            && self.eligible_for_sibling_call(
                info,
                &plan,
                variadic,
                direct,
                first,
                &arguments.iter().copied().map(Some).collect::<Vec<_>>(),
                &as_caller,
                unused_x87_result,
            )
        {
            self.tail_calls.push(tail);
            self.sibcall = self.target.tail_calls;
        }
        // A call of a function with more arguments than it declares (an
        // old-style `()` definition): the callee pops what it declares, the
        // rest is the caller's to remove.
        let mut plan = plan;
        // A runtime routine pops what its contract says, which the verdict
        // checked against what is pushed: its declaration names no parameters.
        let runtime = is_runtime_routine(self, direct);
        let declared = direct.and_then(|id| self.module.global(id).function()).map(|one| one.parameters().len());
        if let Some(declared) =
            declared.filter(|declared| !runtime && *declared < arg_types.len() && !variadic && plan.popped > 0)
        {
            plan.popped = crate::backend::isel::convention_for_abi(
                self.module,
                self.layout,
                self.full_arch()?,
                first,
                info.calling_convention,
                result_type,
                variadic,
                &arg_types[..declared],
                &info.argument_attrs,
                self.soft_float(),
            )
            .map_err(|_| Refused("call the convention does not describe"))?
            .popped;
        }
        // Evaluate the callee and the arguments before the call sequence
        // starts.
        let called = self.get_value(*callee)?;
        let callee_node = match direct {
            Some(global) => self.dag.get_target_global_address(self.target.dag.pointer, global.0, 0),
            None => called,
        };
        let mut values = Vec::new();
        // The argument each value belongs to: a target's hook is given an
        // aggregate argument leaf by leaf (`ComputeValueVTs` in `visitCall`).
        let mut owner: Vec<usize> = Vec::new();
        for (at, argument) in arguments.iter().enumerate() {
            let aggregate = self.calling().is_some()
                && self.function.operand_type(&self.module.context, *argument).is_some_and(|ty| self.is_aggregate(ty));
            if aggregate {
                for leaf in self.value_parts(*argument)? {
                    self.argument_parts(self.dag.value_type(leaf))?;
                    values.push(leaf);
                    owner.push(at);
                }
                continue;
            }
            owner.push(at);
            let value = self.get_value(*argument)?;
            // The dword is for a stack cell or an integer register; a target
            // that owns the call (`calling`) or an xmm argument takes the
            // float.
            let integer = self.calling().is_none()
                && !matches!(
                    plan.parameters.get(at),
                    Some(Parameter::Registers(regs)) if regs.iter().any(|reg| reg.is_xmm())
                );
            let value = if integer { self.pass_float_bits(*argument, value) } else { value };
            self.argument_parts(self.dag.value_type(value))?;
            values.push(value);
        }
        let attrs = |at: usize| info.argument_attrs.get(owner[at]).map_or(&[][..], Vec::as_slice);
        let extends: Vec<ISD> = (0..values.len())
            .map(|at| {
                if llrm_mir::memory::has(attrs(at), "signext") {
                    ISD::SignExtend
                } else if llrm_mir::memory::has(attrs(at), "zeroext") {
                    ISD::ZeroExtend
                } else {
                    ISD::AnyExtend
                }
            })
            .collect();
        let byvals: Vec<Option<(u64, u64)>> = (0..values.len())
            .map(|at| {
                let attrs = attrs(at);
                let ty = attrs
                    .iter()
                    .find_map(
                        |attr| match attr {
                            llrm_mir::opcode::Attribute::Type(name, ty) if name == "byval" => Some(*ty),
                            _ => None,
                        },
                    )?;
                let align = attrs
                    .iter()
                    .find_map(
                        |attr| match attr {
                            llrm_mir::opcode::Attribute::Int(name, value) if name == "align" => Some(*value),
                            _ => None,
                        },
                    );
                let types = &self.module.context.types;
                // `getByValTypeAlignment`: the type's own, 4 at least on x86
                let by_reference = self.calling().is_some_and(|calling| calling.byval_by_reference());
                let unstated = if by_reference { self.layout.align(types, ty) } else { 4 };
                Some((self.layout.alloc_size(types, ty), align.unwrap_or(unstated)))
            })
            .collect();
        if flags_answer {
            // only a compare with zero reads them
            let reads = instruction
                .result
                .is_none_or(
                    |value| self.function
                        .users(value)
                        .iter()
                        .all(
                            |one| {
                                let user = self.function.instruction(one.user);
                                matches!(user.opcode, Opcode::ICmp(_))
                                    && matches!(
                                        user.operands.get(1),
                                        Some(Operand::Constant(zero)) if matches!(self.module.context.get(*zero).kind, ConstantKind::Null | ConstantKind::Zero | ConstantKind::Int(0))
                                    )
                            },
                        ),
                );
            if !reads {
                return Err(Refused("a runtime routine's flags read other than by a compare with zero"));
            }
        }
        self.variadic_call = variadic;
        self.interrupt_call = info.calling_convention == llrm_mir::opcode::X86_INTR;
        let found = self.full_arch().ok().and_then(|arch| arch.calling().by_number(info.calling_convention));
        self.variadic_count = found
            .and_then(|found| found.variadic_vector_register.as_deref())
            .map(|name| self.byte_view(self.arch.register_named(name)));
        self.variadic_shadows = found
            .filter(|found| variadic && found.positional)
            .map(|found| found.argument_registers.iter().map(|name| self.arch.register_named(name)).collect())
            .unwrap_or_default();
        self.call_clobbers = match self.full_arch() {
            Ok(arch) => super::dagisel_adapter::clobbered_by(arch, found),
            Err(_) => super::dagisel_adapter::call_clobbered_flags(),
        };
        self.call_result_assert = extension_assert(&info.return_attrs);
        self.call_result_range_bits = llrm_mir::valuetracking::pattern::call_range(
            &llrm_mir::valuetracking::Query::new(self.module, self.function, self.layout),
            instruction,
        )
        .map(|range| range.get_min_signed_bits());
        self.fixed_args = owner.iter().filter(|argument| **argument < named).count();
        self.call_sret = owner
            .iter()
            .map(|argument| info.argument_attrs.get(*argument).is_some_and(|attrs| has_sret(attrs)))
            .collect();
        self.call_pointers = owner.iter().map(|argument| self.is_pointer_type(arg_types[*argument])).collect();
        self.call_blocks = owner
            .iter()
            .enumerate()
            .map(|(at, argument)| {
                let last = owner.get(at + 1) != Some(argument);
                self.block_member(arg_types[*argument], last)
            })
            .collect();
        self.call_convention = info.calling_convention;
        self.call_attrs_move_arguments = match self.calling() {
            Some(calling) => info.argument_attrs.iter().any(|attrs| self.moves_argument(calling, attrs)),
            None => info.argument_attrs.iter().any(|attrs| relocating_attribute(attrs).is_some()),
        };
        let result =
            self.lower_call(callee_node, values, &extends, &byvals, &plan, first, result_type, flags_answer)?;
        if let (true, Some(answer)) = (flags_answer, result) {
            self.settle_flags_answer(instruction, answer)?;
        }
        if let (Some(value), Some(result)) = (instruction.result, result) {
            self.set_value(value, result);
        }
        Ok(())
    }

    /// A runtime routine's answer in the flags: a compare of it that feeds only
    /// branches reads the flags where they are. Any other compare is made at
    /// once and tied to the call's chain, so no instruction that rewrites the
    /// flags comes between the call and it.
    fn settle_flags_answer(
        &mut self,
        call: &llrm_mir::module::Instruction,
        answer: SDValue,
    ) -> Result<(), Refused> {
        let Some(value) = call.result else { return Ok(()) };
        self.set_value(value, answer);
        for one in self.function.users(value) {
            let compare = self.function.instruction(one.user).clone();
            let Opcode::ICmp(predicate) = compare.opcode else {
                return Err(Refused("flags read other than by a compare"));
            };
            if self.function.parent(one.user) != Some(self.block) {
                return Err(Refused("a runtime routine's flags read in another block"));
            }
            let result = compare.result.expect("a compare has a result");
            let branches = self
                .function
                .users(result)
                .iter()
                .all(
                    |user| self.function.instruction(user.user).opcode == Opcode::Br
                        && self.function.parent(user.user) == Some(self.block),
                );
            if branches {
                continue;
            }
            self.visit_icmp(&compare, predicate)?;
            let settled = self.get_value(Operand::Value(result))?;
            let root = self.root();
            let reg = self.info.new_reg();
            let byte = self.dag.get_node(ISD::ZeroExtend, EVT::I8, &[settled]);
            let tied = self.dag.get_copy_to_reg(root, reg, byte);
            self.dag.set_root(tied);
            // Later users read the saved byte: the compare itself would be
            // selected where it is used, from flags a later call has rewritten.
            let saved = self.dag.get_copy_from_reg(tied, reg, EVT::I8);
            let kept = self.dag.get_node(ISD::Truncate, self.dag.value_type(settled), &[saved]);
            self.set_value(result, kept);
            self.prelowered.insert(one.user);
        }
        Ok(())
    }

    /// `LowerCall` for arguments already evaluated: the sequence from
    /// `callseq_start` to the result read back; the result, if any.
    /// DEVIATE SD256: at optsize an `f32` argument that is only a memory value
    /// (its load has no other user) is passed as the dword it is. The pin
    /// loads it onto the x87 stack and stores it to the argument slot (`fld;
    /// fstp`); the integer load folds (`visit_bitcast`) and the store becomes
    /// `push dword ptr [m]`. Only for an argument the convention passes in a
    /// stack cell or an integer register: in a float register (xmm0, s0) the
    /// bits are the wrong class
    /// (`movd xmm0, xmm0`; arm64 `fmov w0, s16`; wasm an `i32` for an `f32`).
    fn pass_float_bits(
        &mut self,
        argument: Operand,
        value: SDValue,
    ) -> SDValue {
        let sole = matches!(
            argument,
            Operand::Value(result) if self.function.users(result).into_iter().count() == 1
        );
        if sole
            && self.has_opt_size()
            && self.dag.value_type(value) == EVT::Simple(MVT::F32)
            && self.dag.opcode(value) == ISD::Load
        {
            return self.dag.get_node(ISD::BitCast, EVT::Simple(MVT::I32), &[value]);
        }
        value
    }

    /// The stack pointer register: the target's, or the one its node set names.
    fn stack_pointer_register(&self) -> RegId {
        self.target
            .target_nodes
            .map_or_else(|| self.arch.stack_pointer(), |t| self.arch.register_named(t.stack_pointer))
    }

    /// Whether an attribute of `attrs` moves its argument out of the ordinary
    /// place, for a target whose hook leaves some (`sret` on wasm: a
    /// pointer like any other) where they are.
    fn moves_argument(
        &self,
        calling: &dyn TargetCalling,
        attrs: &[llrm_mir::opcode::Attribute],
    ) -> bool {
        relocating_attribute(attrs).is_some_and(|name| !calling.passes_in_place(name))
    }

    /// `ArgFlags.getByValSize()` and `getNonZeroByValAlign()` of a parameter
    /// or call argument with `attrs`: the pointee's size and the `align`
    /// attribute (4 where absent, `CCPassByVal<4, 4>`'s minimum).
    fn byval_of(
        &self,
        attrs: &[llrm_mir::opcode::Attribute],
    ) -> Option<ByVal> {
        use llrm_mir::opcode::Attribute;
        let ty = attrs
            .iter()
            .find_map(
                |attr| match attr {
                    Attribute::Type(name, ty) if name == "byval" => Some(*ty),
                    _ => None,
                },
            )?;
        let align = attrs
            .iter()
            .find_map(
                |attr| match attr {
                    Attribute::Int(name, value) if name == "align" => Some(*value),
                    _ => None,
                },
            );
        Some(ByVal {
            size: self.layout.alloc_size(&self.module.context.types, ty) as u32,
            align: align.unwrap_or(4) as u32,
        })
    }

    fn calling(&self) -> Option<&'static dyn TargetCalling> {
        self.target.target_nodes.and_then(|t| t.calling)
    }

    /// A vector no register holds even in part: carried a lane to a register.
    fn lane_registers(
        &self,
        vt: EVT,
    ) -> Option<(EVT, usize)> {
        if !vt.is_vector() {
            return None;
        }
        self.vector_breakdown(vt).ok().filter(|(register, _)| !register.is_vector())
    }

    /// `getNumRegistersForCallingConv` for an integer: halves until the type
    /// is legal, low part first (`getCopyToParts`).
    fn calling_parts(
        &self,
        vt: EVT,
    ) -> Result<Vec<EVT>, Refused> {
        if self.is_f80_image(vt) {
            return Ok(vec![EVT::I32; 3]);
        }
        if let Some((register, count)) = self.lane_registers(vt) {
            return Ok(vec![register; count]);
        }
        // Without floating-point registers a float is the integer of its width.
        let vt = self.soft_float_integer(vt).unwrap_or(vt);
        // A float is one part, in a register of its own class: the target's
        // `accepts` says which.
        if vt.is_floating_point() {
            return Ok(vec![vt]);
        }
        if vt.is_vector() && self.calling().is_some_and(|calling| calling.passes_vectors()) {
            let (register, count) = self.vector_breakdown(vt)?;
            // A vector the register type widens is not a part of its own type;
            // one with wider lanes (`v4i8` in a `v4i16`) is.
            if count == 1
                && register != vt
                && !(register.lanes() == vt.lanes() && register.element().is_integer() && vt.element().is_integer())
            {
                return Err(Refused("a vector the calling convention widens"));
            }
            return Ok(vec![calling_vector_type(register); count]);
        }
        if !vt.is_integer() {
            return Err(Refused("a value that is no integer, with a target's calling hook"));
        }
        if let Ok(reg_vt) = self.register_type(vt) {
            return Ok(vec![reg_vt]);
        }
        let bits = vt.size_in_bits();
        if bits % 2 != 0 {
            return Err(Refused("integer that does not halve to a register"));
        }
        let half = self.calling_parts(EVT::integer(bits / 2))?;
        Ok([half.clone(), half].concat())
    }

    /// `functionArgumentNeedsConsecutiveRegisters`: a part of an array
    /// argument whose members are all one type is a member of a block, the
    /// last one if `last`.
    fn block_member(
        &self,
        ty: TypeId,
        last: bool,
    ) -> Consecutive {
        if self.calling().is_none() || !matches!(self.module.context.types.get(ty), Type::Array { .. }) {
            return Consecutive::No;
        }
        let Ok(leaves) = self.leaves(ty) else { return Consecutive::No };
        let types: Vec<Option<EVT>> = leaves.iter().map(|(leaf, _)| self.type_of(*leaf).ok()).collect();
        if types.iter().any(Option::is_none) || types.windows(2).any(|pair| pair[0] != pair[1]) {
            return Consecutive::No;
        }
        if last { Consecutive::Last } else { Consecutive::Member }
    }

    /// `parts` of a call's argument: a vector a target's calling hook passes in
    /// several registers is not refused for being wider than one.
    fn argument_parts(
        &self,
        vt: EVT,
    ) -> Result<(EVT, usize), Refused> {
        if vt.is_vector() && self.calling().is_some_and(|calling| calling.passes_vectors()) {
            let parts = self.calling_parts(vt)?;
            return Ok((parts[0], parts.len()));
        }
        self.parts(vt)
    }

    /// `getCopyToParts`: `value` as legal parts, a narrow one extended to its
    /// register type by `ext`.
    fn split_for_calling(
        &mut self,
        value: SDValue,
        ext: Ext,
    ) -> Result<Vec<SDValue>, Refused> {
        let mut value = value;
        let mut vt = self.dag.value_type(value);
        if self.is_f80_image(vt) {
            // the three words of its image, the first at the lowest address
            let bits = self.dag.get_node(ISD::BitCast, super::f80::bits_type(), &[value]);
            return Ok(super::f80::image_words(&mut self.dag, bits).to_vec());
        }
        if let Some(int) = self.soft_float_integer(vt) {
            // `getCopyToParts` of a softened float: its bits as an integer.
            vt = int;
            value = self.dag.get_node(ISD::BitCast, vt, &[value]);
        }
        let parts = self.calling_parts(vt)?;
        if self.lane_registers(vt).is_some() {
            return Ok(self.split_parts(value, parts[0], parts.len()));
        }
        if vt.is_vector() {
            return Ok(self.split_vector_for_calling(value, &parts, ext));
        }
        if parts.len() == 1 {
            let narrow = vt.size_in_bits() < parts[0].size_in_bits();
            return Ok(vec![if narrow { self.dag.get_node(ext.node(), parts[0], &[value]) } else { value }]);
        }
        let [low, high] = self.split_value(value, EVT::integer(vt.size_in_bits() / 2));
        // `getCopyToParts`: the parts of a big-endian target are reversed, the
        // high half first
        let (first, second) = if self.is_big_endian() { (high, low) } else { (low, high) };
        let mut all = self.split_for_calling(first, ext)?;
        all.extend(self.split_for_calling(second, ext)?);
        Ok(all)
    }

    /// `getCopyFromParts`: the parts joined into a `vt`.
    fn join_from_calling(
        &mut self,
        parts: &[SDValue],
        vt: EVT,
        assert: Option<ISD>,
        pointer: bool,
    ) -> SDValue {
        if let (true, [first, second, third]) = (self.is_f80_image(vt), parts) {
            let bits = super::f80::from_image_words(&mut self.dag, [*first, *second, *third]);
            return self.dag.get_node(ISD::BitCast, vt, &[bits]);
        }
        if let Some(int) = self.soft_float_integer(vt) {
            // `getCopyFromParts` of a softened float: the integer, bitcast.
            let bits = self.join_from_calling(parts, int, None, false);
            return self.dag.get_node(ISD::BitCast, vt, &[bits]);
        }
        if self.lane_registers(vt).is_some() {
            return self.join_parts(vt, parts, false);
        }
        if vt.is_vector() {
            return self.join_vector_from_calling(parts, vt);
        }
        if let [one] = parts {
            if self.dag.value_type(*one) == vt {
                return *one;
            }
            // `getCopyFromParts` with the `AssertOp` of
            // `LowerArguments`/`LowerCallTo`
            let one = match assert {
                Some(code) => {
                    let narrow = self.dag.get_value_type_node(vt);
                    self.dag.get_node(code, self.dag.value_type(*one), &[*one, narrow])
                }
                None => *one,
            };
            return self.dag.get_node(ISD::Truncate, vt, &[one]);
        }
        let half = EVT::integer(vt.size_in_bits() / 2);
        let (first, second) = parts.split_at(parts.len() / 2);
        // `getCopyFromParts`: a big-endian target's first half is the high one
        let (low, high) = if self.is_big_endian() { (second, first) } else { (first, second) };
        let pair = [self.join_from_calling(low, half, None, false), self.join_from_calling(high, half, None, false)];
        self.dag.get_node_flags(ISD::BuildPair, vt, &pair, pair_kind(vt, pointer))
    }

    /// `getCopyToParts` of a vector: the value bitcast to the type a float
    /// vector travels as, then halved low part first into `parts`.
    fn split_vector_for_calling(
        &mut self,
        value: SDValue,
        parts: &[EVT],
        ext: Ext,
    ) -> Vec<SDValue> {
        if let [one] = parts {
            let from = self.dag.value_type(value);
            if from == *one {
                return vec![value];
            }
            // `getCopyToParts`: lanes promoted to the register type's
            let promoted = from.lanes() == one.lanes() && from.size_in_bits() < one.size_in_bits();
            return vec![self.dag.get_node(if promoted { ext.node() } else { ISD::BitCast }, *one, &[value])];
        }
        let vt = self.dag.value_type(value);
        let (half_vt, step) = (vector_half(vt), (vt.lanes() / 2) as u128);
        let zero = self.dag.get_constant(0, EVT::I64);
        let high = self.dag.get_constant(step, EVT::I64);
        let low = self.dag.get_node(ISD::ExtractSubvector, half_vt, &[value, zero]);
        let top = self.dag.get_node(ISD::ExtractSubvector, half_vt, &[value, high]);
        let (low, top) = (self.split_vector_for_calling(low, &parts[..parts.len() / 2], ext), top);
        let mut all = low;
        all.extend(self.split_vector_for_calling(top, &parts[parts.len() / 2..], ext));
        all
    }

    /// `getCopyFromParts` of a vector: the parts concatenated, low part first,
    /// and bitcast back to `vt`.
    fn join_vector_from_calling(
        &mut self,
        parts: &[SDValue],
        vt: EVT,
    ) -> SDValue {
        let joined = match parts {
            // `getCopyFromParts`: lanes promoted to the register type's, cut
            // back
            [one]
                if self.dag.value_type(*one).lanes() == vt.lanes()
                    && self.dag.value_type(*one).size_in_bits() > vt.size_in_bits() =>
            {
                return self.dag.get_node(ISD::Truncate, vt, &[*one]);
            }
            [one] => *one,
            _ => {
                let half = vector_half(vt);
                let (first, second) = parts.split_at(parts.len() / 2);
                let pair = [self.join_vector_from_calling(first, half), self.join_vector_from_calling(second, half)];
                self.dag.get_node(ISD::ConcatVectors, vt, &pair)
            }
        };
        if self.dag.value_type(joined) == vt { joined } else { self.dag.get_node(ISD::BitCast, vt, &[joined]) }
    }

    /// An `f80` carried as the three words of the 68881's image: softened, on
    /// a big-endian target (`F80Image::ExponentPadMantissa`).
    fn is_f80_image(
        &self,
        vt: EVT,
    ) -> bool {
        vt == EVT::Simple(MVT::F80) && self.softens(vt) && self.is_big_endian()
    }

    fn is_big_endian(&self) -> bool {
        matches!(
            self.target.target_nodes,
            Some(TargetNodes { big_endian: true, .. })
        )
    }

    fn is_pointer_type(
        &self,
        ty: TypeId,
    ) -> bool {
        matches!(self.module.context.types.get(ty), Type::Pointer(_))
    }

    /// `LowerCall` through the target's hook.
    fn lower_call_with(
        &mut self,
        calling: &'static dyn TargetCalling,
        callee_node: SDValue,
        values: &[SDValue],
        extends: &[ISD],
        byvals: &[Option<(u64, u64)>],
        result_type: TypeId,
        flags_answer: bool,
    ) -> Result<Option<SDValue>, Refused> {
        let sibling = std::mem::take(&mut self.sibcall);
        // This call's own state, taken before the byval copies below: a copy
        // that is a library call is itself a `lower_call_with` and
        // would otherwise take it (a variadic call's unnamed-argument state
        // sent the `memcpy` count and source to the stack, and left the
        // call it was for a fixed one).
        let variadic = std::mem::take(&mut self.variadic_call);
        let sret_args = std::mem::take(&mut self.call_sret);
        let pointer_args = std::mem::take(&mut self.call_pointers);
        let block_args = std::mem::take(&mut self.call_blocks);
        let call_convention = std::mem::take(&mut self.call_convention);
        let in_area = calling.byval_in_area();
        if sibling || flags_answer || (byvals.iter().any(Option::is_some) && !calling.byval_by_reference() && !in_area)
        {
            return Err(Refused("tail call, flags answer or byval with a target's calling hook"));
        }
        if std::mem::take(&mut self.call_attrs_move_arguments) {
            return Err(Refused("an argument attribute that moves it, with a target's calling hook"));
        }
        // a `byval` argument is the address of a copy in this frame
        let mut values = values.to_vec();
        for (value, byval) in values.iter_mut().zip(byvals) {
            let Some((size, align)) = *byval else { continue };
            // the hook copies the bytes into the argument area itself
            if size == 0 || in_area {
                continue;
            }
            let opt_size = self.has_opt_size();
            let destination_align = self.copy_destination_alignment(size, align, opt_size);
            let copy_to = self.aligned_stack_object(size, align, destination_align);
            let size_node = self.dag.get_constant(u128::from(size), self.target.dag.pointer);
            self.lower_hooked_mem_intrinsic(
                calling,
                &llrm_mir::intrinsics::Intrinsic::MemCpy,
                [copy_to, *value, size_node],
                [destination_align, align],
                opt_size,
            )?;
            *value = copy_to;
        }
        let mut outs = Vec::new();
        let variadic_from = if variadic { self.fixed_args } else { usize::MAX };
        for (at, value) in values.iter().enumerate() {
            let ext = match extends.get(at) {
                Some(ISD::SignExtend) => Ext::Sign,
                Some(ISD::ZeroExtend) => Ext::Zero,
                _ => Ext::Any,
            };
            let arg_vt = self.dag.value_type(*value);
            let pieces = self.split_for_calling(*value, ext)?;
            let split = pieces.len() > 1;
            for piece in pieces {
                outs.push(Out {
                    value: piece,
                    ext,
                    pointer: pointer_args.get(at).copied().unwrap_or(false),
                    arg_vt,
                    split,
                    variadic: at >= variadic_from,
                    sret: sret_args.get(at).copied().unwrap_or(false),
                    consecutive: block_args.get(at).copied().unwrap_or_default(),
                    byval: byvals
                        .get(at)
                        .copied()
                        .flatten()
                        .filter(|_| in_area)
                        .map(|(size, align)| ByVal { size: size as u32, align: align as u32 }),
                });
            }
        }
        let mut void = self.module.context.types.is_void(result_type);
        // `LowerCallTo`, `CanLowerReturn` false: the result comes back through
        // a stack slot whose address is the first argument
        let demoted = self.demoted_result(calling, result_type)?;
        let mut slot = None;
        if demoted {
            let types = &self.module.context.types;
            let size = self.layout.alloc_size(types, result_type) as u32;
            // `LowerCallTo`: the object has the result type's preferred
            // alignment.
            let align = self.layout.pref_align(types, result_type) as u32;
            let index = self.info.new_stack_object(size, align);
            let address = self.dag.get_frame_index(self.target.dag.pointer, index);
            let pointer = self.target.dag.pointer;
            let pieces = self.split_for_calling(address, Ext::Any)?;
            let split = pieces.len() > 1;
            let hidden: Vec<Out> = pieces
                .into_iter()
                .map(|value| Out {
                    value,
                    ext: Ext::Any,
                    pointer: true,
                    arg_vt: pointer,
                    split,
                    variadic: false,
                    sret: true,
                    consecutive: Consecutive::No,
                    byval: None,
                })
                .collect();
            outs.splice(0..0, hidden);
            slot = Some((index, address));
            void = true;
        }
        // `ComputeValueVTs`: an aggregate result is its leaves, each answered
        // like a scalar result.
        let mut layout: Vec<(EVT, usize, bool)> = Vec::new();
        let mut ins: Vec<In> = Vec::new();
        let aggregate = !void && self.is_aggregate(result_type);
        if !void {
            let leaf_types: Vec<TypeId> = if aggregate {
                self.leaves(result_type)?.into_iter().map(|(leaf, _)| leaf).collect()
            } else {
                vec![result_type]
            };
            let leaf_count = leaf_types.len();
            for (at, leaf) in leaf_types.into_iter().enumerate() {
                let vt = self.type_of(leaf)?;
                let pointer = self.is_pointer_type(leaf);
                let parts = self.calling_parts(vt)?;
                let split = parts.len() > 1;
                layout.push((vt, parts.len(), pointer));
                let (count, last_leaf) = (parts.len(), at + 1 == leaf_count);
                ins.extend(parts.into_iter().enumerate().map(|(part_at, part)| In {
                    vt: part,
                    pointer,
                    arg_vt: vt,
                    split,
                    sret: false,
                    ext: Ext::Any,
                    byval: None,
                    consecutive: self.block_member(result_type, last_leaf && part_at + 1 == count),
                }));
            }
        }
        let vt = layout.first().map_or(EVT::OTHER, |(vt, _, _)| *vt);
        calling.accepts(&self.dag, Site::Call, &outs, &ins).map_err(Refused)?;
        let root = self.root();
        // `IsTailCall`: the call in tail position, if the target takes it, ends
        // the block
        if let Some(tail) = self.tail_candidate.take()
            && !(calling.byval_parameter_blocks_tail_call()
                && self.function.parameter_attrs.iter().any(|attrs| self.byval_of(attrs).is_some()))
            && let Some(node) = calling.lower_tail_call(&mut self.dag, root, callee_node, &outs)
        {
            self.tail_calls.push(tail);
            self.dag.set_root(node);
            self.had_tail_call = true;
            return Ok(None);
        }
        let info = &mut *self.info;
        let (chain, parts) = calling.lower_call_in(
            call_convention,
            &mut self.dag,
            root,
            callee_node,
            &outs,
            &ins,
            variadic,
            &mut |size, align| info.new_stack_object(size, align),
        );
        self.dag.set_root(chain);
        if let Some((index, address)) = slot {
            let align = self.layout.pref_align(&self.module.context.types, result_type);
            let mut loads = Vec::new();
            for (leaf, offset) in self.memory_result_leaves(result_type)? {
                let vt = self.type_of(leaf)?;
                let info = MemInfo {
                    mem_vt: vt,
                    align: Self::leaf_align(align, offset) as u32,
                    volatile: false,
                    base: if offset == 0 { MemBase::Stack(index) } else { MemBase::Unknown },
                    ext: None,
                    space: 0,
                    ordering: None,
                };
                let at = self.dag.get_object_ptr_offset(address, offset as i64);
                let load = self.dag.get_load(vt, chain, at, info);
                self.pending_loads.push(SDValue { node: load.node, res: 1 });
                loads.push(load);
            }
            return Ok(Some(if self.is_aggregate(result_type) { self.merge(&loads) } else { loads[0] }));
        }
        if void {
            return Ok(None);
        }
        let mut rest = &parts[..];
        let mut leaves = Vec::new();
        let assert = if aggregate { None } else { std::mem::take(&mut self.call_result_assert) };
        for (leaf_vt, count, pointer) in layout {
            let (mine, tail) = rest.split_at(count);
            leaves.push(self.join_from_calling(mine, leaf_vt, assert, pointer));
            rest = tail;
        }
        let _ = vt;
        // `CallBase::getRange`
        // ([L381](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/IR/Instructions.cpp#L381))
        // asserts through `lowerRangeToAssertZExt`
        // ([L10947](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/SelectionDAGBuilder.cpp#L10947)),
        // which takes only a range that zero extends. A signed range gives the
        // sign bits `ComputeNumSignBits` reads, so a divide of the result is
        // narrowed ([`super::narrow_divrem`]).
        if let Some(bits) = std::mem::take(&mut self.call_result_range_bits)
            && !aggregate
            && assert.is_none()
        {
            let wide = self.dag.value_type(leaves[0]);
            if wide.is_integer() && bits > 0 && bits < wide.size_in_bits() {
                let narrow = self.dag.get_value_type_node(EVT::integer(bits));
                leaves[0] = self.dag.get_node(ISD::AssertSext, wide, &[leaves[0], narrow]);
            }
        }
        Ok(Some(if aggregate { self.merge(&leaves) } else { leaves[0] }))
    }

    /// `visitUnreachable`: a trap for a target that traps
    /// (`NoTrapAfterNoreturn` is off for it).
    ///
    /// DEVIATE: no exception for the call before it being a `llvm.trap`, which
    /// has no intrinsic here. Exit: with the intrinsic.
    fn visit_unreachable(&mut self) {
        if !self.target.trap_unreachable {
            return;
        }
        let root = self.root();
        let trap = self.dag.get_node(ISD::Trap, EVT::OTHER, &[root]);
        self.dag.set_root(trap);
    }

    fn call_node(&self) -> ISD {
        self.target
            .target_nodes
            .map_or_else(|| self.target.dag.nodes.call.expect("a target with a call node"), |t| t.call)
    }

    fn ret_node(&self) -> ISD {
        self.target
            .target_nodes
            .map_or_else(|| self.target.dag.nodes.ret.expect("a target with a return node"), |t| t.ret)
    }

    /// Where a narrow argument sits in its stack slot: the high end on a
    /// big-endian target (`LowerMemArgument`: +3 for a byte, +2 for a word).
    fn slot_end_adjust(
        &self,
        vt: EVT,
    ) -> i64 {
        match self.target.target_nodes {
            Some(TargetNodes { big_endian: true, .. }) => {
                (self.arch.stack_slot_bytes() - i64::from(vt.size_in_bits() / 8)).max(0)
            }
            _ => 0,
        }
    }

    pub(super) fn lower_call(
        &mut self,
        callee_node: SDValue,
        values: Vec<SDValue>,
        extends: &[ISD],
        byvals: &[Option<(u64, u64)>],
        plan: &Convention,
        first: i64,
        result_type: TypeId,
        flags_answer: bool,
    ) -> Result<Option<SDValue>, Refused> {
        if let Some(calling) = self.calling() {
            return self.lower_call_with(calling, callee_node, &values, extends, byvals, result_type, flags_answer);
        }
        let types = &self.module.context.types;
        // a sibling call reuses the caller's frame: no call sequence, and its
        // stack arguments are already where the callee reads them
        let sibling = std::mem::take(&mut self.sibcall);
        let bytes = if sibling { 0 } else { (plan.stack_arguments - first).max(0) as u64 };
        let root = self.root();
        let mut chain = if sibling { root } else { self.dag.get_callseq_start(root, bytes) };
        let mut stores = Vec::new();
        let mut copies: Vec<(RegId, SDValue)> = Vec::new();
        let mut stack_pointer = None;
        let shadows = std::mem::take(&mut self.variadic_shadows);
        for (at, (value, parameter)) in values.iter().zip(&plan.parameters).enumerate() {
            let vt = self.dag.value_type(*value);
            let (part_vt, parts) = match parameter {
                Parameter::Registers(regs) => self.parts_in(vt, regs.len())?,
                _ => self.parts(vt)?,
            };
            Self::at_most_two(parts)?;
            let pieces = if parts == 2 { self.split_value(*value, part_vt).to_vec() } else { vec![*value] };
            match parameter {
                Parameter::Cell(_) | Parameter::Bytes(_) if sibling => {}
                Parameter::Cell(displacement) => {
                    for (index, piece) in pieces.iter().enumerate() {
                        // a narrow argument fills its stack slot
                        // (`CCPromoteToType`)
                        let slot = EVT::integer(self.arch.stack_slot_bytes() as u32 * 8);
                        let narrow = self.dag.value_type(*piece);
                        let piece = &if narrow.is_integer() && narrow.bits_lt(slot) {
                            self.dag.get_node(extends.get(at).copied().unwrap_or(ISD::AnyExtend), slot, &[*piece])
                        } else {
                            *piece
                        };
                        let sp = *stack_pointer.get_or_insert_with(|| {
                            let sp = self.stack_pointer_register();
                            self.dag.get_copy_from_phys_reg_plain(chain, sp, self.target.dag.pointer)
                        });
                        let part_bytes = i64::from(part_vt.size_in_bits() / 8);
                        let offset = self
                            .dag
                            .get_constant(
                                (displacement - first + index as i64 * part_bytes) as u128,
                                self.target.dag.pointer,
                            );
                        let address = self.dag.get_node(ISD::Add, self.target.dag.pointer, &[sp, offset]);
                        let vt = self.dag.value_type(*piece);
                        let mem = MemInfo {
                            mem_vt: vt,
                            align: 1,
                            volatile: false,
                            base: MemBase::CallArgument((displacement - first + index as i64 * part_bytes) as i32),
                            ext: None,
                            space: 0,
                            ordering: None,
                        };
                        stores.push(self.dag.get_store(chain, *piece, address, mem));
                    }
                }
                Parameter::Bytes(displacement) => {
                    // `CreateCopyOfByValArgument`: the pointee copied into the
                    // slot, always inline
                    let (size, align) =
                        byvals.get(at).copied().flatten().ok_or(Refused("byval argument of an unknown size"))?;
                    let sp = *stack_pointer.get_or_insert_with(|| {
                        let sp = self.stack_pointer_register();
                        self.dag.get_copy_from_phys_reg_plain(chain, sp, self.target.dag.pointer)
                    });
                    let offset = self.dag.get_constant((displacement - first) as u128, self.target.dag.pointer);
                    let address = self.dag.get_node(ISD::Add, self.target.dag.pointer, &[sp, offset]);
                    let _size = self.dag.get_constant(u128::from(size), self.target.dag.pointer);
                    let copy =
                        self.always_inline_memcpy(chain, address, *value, size, align)?.ok_or(Refused("byval copy"))?;
                    stores.push(copy);
                }
                Parameter::Registers(regs) if regs.len() == pieces.len() => {
                    for (reg, piece) in regs.iter().copied().zip(pieces) {
                        // a narrow argument fills its register
                        // (`CCPromoteToType`)
                        let width = self.arch.registers().bytes(reg).map_or(0, |bytes| bytes as u32 * 8);
                        let vt = self.dag.value_type(piece);
                        // At -m16 a word argument goes in the word register
                        // (`AX`, not `EAX`): the callee reads AX, and a word
                        // required in a dword register is a dword to the
                        // allocator.
                        let word = (vt == EVT::I16 && self.target.dag.pointer == EVT::I16)
                            .then(|| self.arch.registers().view(self.arch.registers().root(reg), 16))
                            .flatten();
                        if let Some(word) = word {
                            copies.push((word, piece));
                            continue;
                        }
                        // and a byte one in the byte register (`DL`, not
                        // `EDX`): the callee truncates
                        // it, so extending it is a 6-byte
                        // `mov edx, 12` for a 2-byte `mov dl, 12`
                        let byte = (vt == EVT::I8 && self.target.dag.pointer == EVT::I16)
                            .then(|| self.arch.registers().view(self.arch.registers().root(reg), 8))
                            .flatten();
                        if let Some(byte) = byte {
                            copies.push((byte, piece));
                            continue;
                        }
                        // A byte or word is promoted to `i32`, a dword goes
                        // in the dword register (`EDI`, not `RDI`); an
                        // integer between a dword and the register is
                        // promoted to the register (`i40` to `i64`, as
                        // `getCopyToParts` does).
                        let bits = vt.size_in_bits();
                        let least = self.target.min_argument_bits;
                        let promoted = if bits > least && bits < width { width } else { width.min(bits.max(least)) };
                        let piece = if vt.is_integer() && vt.size_in_bits() < promoted {
                            let code = extends.get(at).copied().unwrap_or(ISD::AnyExtend);
                            self.dag.get_node(code, EVT::integer(promoted), &[piece])
                        } else {
                            piece
                        };
                        let reg = if vt.is_integer() && promoted < width {
                            self.arch.registers().view(self.arch.registers().root(reg), promoted).unwrap_or(reg)
                        } else {
                            reg
                        };
                        if reg.is_xmm()
                            && let Some(&shadow) = shadows.get(at)
                        {
                            let bits = self.dag.get_node(ISD::BitCast, EVT::I64, &[piece]);
                            copies.push((shadow, bits));
                        }
                        copies.push((reg, piece));
                    }
                }
                _ => return Err(Refused("argument passed in several places or by value")),
            }
        }
        // X86's `LowerCall`: a variadic call under SysV x86-64 passes the
        // number of vector registers it uses in `al`
        let variadic_call = std::mem::take(&mut self.variadic_call);
        if let Some(register) = self.variadic_count.filter(|_| variadic_call) {
            let vectors = plan
                .parameters
                .iter()
                .map(|parameter| match parameter {
                    Parameter::Registers(regs) => regs.iter().filter(|reg| reg.is_xmm()).count(),
                    _ => 0,
                })
                .sum::<usize>();
            let count = self.dag.get_constant(vectors as u128, EVT::I8);
            copies.push((register, count));
        }
        if !stores.is_empty() {
            chain = self.dag.get_token_factor(&stores);
        }
        // The handler is entered as an interrupt enters it, with the flags
        // pushed for its `iret` (net stack effect none).
        if std::mem::take(&mut self.interrupt_call) && !sibling {
            let node = self
                .dag
                .get_node_multi(
                    LoweringNodes::need(self.target.dag.nodes.push_flags, "flags push")?,
                    &[EVT::OTHER],
                    &[chain],
                );
            chain = SDValue { node: node.node, res: 0 };
        }
        let mut glue: Option<SDValue> = None;
        for (reg, value) in &copies {
            let copy = self.dag.get_copy_to_phys_reg(chain, *reg, *value, glue);
            chain = SDValue { node: copy.node, res: 0 };
            glue = Some(SDValue { node: copy.node, res: 1 });
        }
        let mut ops = vec![chain, callee_node];
        for (reg, value) in &copies {
            ops.push(self.dag.get_phys_register(self.dag.value_type(*value), *reg));
        }
        let clobbers = std::mem::take(&mut self.call_clobbers);
        ops.push(self.dag.get_register_mask_clobbering(&clobbers));
        ops.extend(glue);
        if sibling {
            // `X86ISD::TC_RETURN`: the callee, the stack adjustment (none: the
            // arguments are in place), the registers
            let fpdiff = self.dag.get_constant_with(0, EVT::I32, true, false);
            ops.insert(2, fpdiff);
            // the pin has no 16-bit pattern: m16 has a node of its own
            let node = if self.target.dag.pointer == EVT::I16 {
                LoweringNodes::need(self.target.dag.nodes.far_tail_return, "far sibling call")?
            } else {
                LoweringNodes::need(self.target.dag.nodes.tail_return, "sibling call")?
            };
            let tc = self.dag.get_node_multi(node, &[EVT::OTHER], &ops);
            self.dag.set_root(tc);
            self.had_tail_call = true;
            return Ok(None);
        }
        let call = self.dag.get_node_multi(self.call_node(), &[EVT::OTHER, EVT::GLUE], &ops);
        let end = self
            .dag
            .get_callseq_end(
                SDValue { node: call.node, res: 0 },
                bytes,
                plan.popped as u64,
                SDValue { node: call.node, res: 1 },
            );
        let mut chain = SDValue { node: end.node, res: 0 };
        let glue = SDValue { node: end.node, res: 1 };
        if types.is_void(result_type) {
            self.dag.set_root(chain);
            return Ok(None);
        }
        if self.is_aggregate(result_type) {
            // `LowerCallResult` over the leaves `ComputeValueVTs` gives: one
            // return register each
            let leaves = self.leaves(result_type)?;
            // A struct of one float is answered as the float is: in st(0), or
            // in the vector register the convention names.
            if let ([(leaf, _)], true) = (leaves.as_slice(), plan.returns.is_empty()) {
                let leaf_vt = self.type_of(*leaf)?;
                if leaf_vt.is_floating_point() {
                    let piece = self.float_call_result(leaf_vt, plan.float_result, chain, glue);
                    return Ok(Some(self.merge(&[piece])));
                }
            }
            if plan.returns.len() != leaves.len() {
                return Err(Refused("an aggregate result that is not one register a member"));
            }
            let mut glue = glue;
            let mut pieces = Vec::new();
            for ((leaf, _), reg) in leaves.into_iter().zip(plan.returns.clone()) {
                let leaf_vt = self.type_of(leaf)?;
                // `getCopyFromParts`: a member between the legal widths comes
                // in a register of the register type and is truncated
                let reg_vt = match self.register_type(leaf_vt) {
                    Ok(reg_vt) if leaf_vt.is_integer() => reg_vt,
                    _ => leaf_vt,
                };
                let reg = self.sized_register(reg, reg_vt);
                let copy = self.dag.get_copy_from_phys_reg(chain, reg, reg_vt, glue);
                chain = SDValue { node: copy.node, res: 1 };
                glue = SDValue { node: copy.node, res: 2 };
                pieces.push(if reg_vt == leaf_vt { copy } else { self.dag.get_node(ISD::Truncate, leaf_vt, &[copy]) });
            }
            self.dag.set_root(chain);
            return Ok(Some(self.merge(&pieces)));
        }
        let vt = self.type_of(result_type)?;
        if flags_answer {
            let flags = self.dag.get_copy_from_phys_reg(chain, super::dagisel_adapter::EFLAGS_ID, EVT::I32, glue);
            self.dag.set_root(SDValue { node: flags.node, res: 1 });
            let flags = SDValue { node: flags.node, res: 0 };
            return Ok(Some(self.dag.get_node(
                LoweringNodes::need(self.target.dag.nodes.call_flags, "call flags")?,
                vt,
                &[flags],
            )));
        }
        // No FPU: a float comes back as the integer of its width.
        let soft = self.softens(vt);
        if (vt.is_floating_point() && !soft) || (vt.is_vector() && plan.float_result.is_some()) {
            return Ok(Some(self.float_call_result(vt, plan.float_result, chain, glue)));
        }
        let float_vt = vt;
        let vt = if soft { EVT::integer(vt.size_in_bits()) } else { vt };
        let (part_vt, parts) = self.parts_in(vt, plan.returns.len())?;
        Self::at_most_two(parts)?;
        if plan.returns.len() != parts {
            return Err(Refused("result in registers the value does not fill"));
        }
        // each register read after the one before, on its chain and glue
        let mut glue = glue;
        let mut pieces = Vec::new();
        for reg in plan.returns.clone() {
            let reg = self.sized_register(reg, part_vt);
            let copy = self.dag.get_copy_from_phys_reg(chain, reg, part_vt, glue);
            chain = SDValue { node: copy.node, res: 1 };
            glue = SDValue { node: copy.node, res: 2 };
            pieces.push(copy);
        }
        self.dag.set_root(chain);
        let result = if parts == 2 {
            self.dag.get_node_flags(ISD::BuildPair, vt, &pieces, pair_kind(vt, self.is_pointer_type(result_type)))
        } else if part_vt != vt && part_vt.is_integer() && vt.is_integer() {
            // `getCopyFromParts`: a value narrower than its register (an `i1`
            // in `al`) is the register's truncate; left at
            // the register's type, `xor i1 %call, true` was an i8 xor with an
            // i1 constant that legalization refused.
            // The `zeroext`/`signext` of the return is
            // `AssertZext`/`AssertSext` on the register, so the
            // narrow value is known extended.
            let one = match std::mem::take(&mut self.call_result_assert) {
                Some(code) => {
                    let narrow = self.dag.get_value_type_node(vt);
                    self.dag.get_node(code, part_vt, &[pieces[0], narrow])
                }
                None => pieces[0],
            };
            self.dag.get_node(ISD::Truncate, vt, &[one])
        } else {
            pieces[0]
        };
        Ok(Some(if soft { self.dag.get_node(ISD::BitCast, float_vt, &[result]) } else { result }))
    }

    /// The convention names a result register by its widest view; the DAG
    /// names the one the value's width is (`AX` for an `i16`, not `EAX`).
    /// The byte view of `reg`'s root.
    fn byte_view(
        &self,
        reg: RegId,
    ) -> RegId {
        let registers = self.arch.registers();
        registers.view(registers.root(reg), 8).expect("the register file has a byte view")
    }

    fn sized_register(
        &self,
        reg: RegId,
        vt: EVT,
    ) -> RegId {
        self.arch.registers().named(reg, i64::from(vt.size_in_bits().div_ceil(8)))
    }

    /// `visitRet` and X86's `LowerReturn`: the value copied to the return
    /// register, then `RET_GLUE chain, popped, register, glue`.
    /// X86's `LowerCallResult` for a float: read from the vector register the
    /// convention names, else popped from st(0), which the allocator knows as
    /// `FP0`.
    fn float_call_result(
        &mut self,
        vt: EVT,
        xmm: Option<RegId>,
        chain: SDValue,
        glue: SDValue,
    ) -> SDValue {
        if let Some(xmm) = xmm {
            let copy = self.dag.get_copy_from_phys_reg(chain, xmm, vt, glue);
            self.dag.set_root(SDValue { node: copy.node, res: 1 });
            return SDValue { node: copy.node, res: 0 };
        }
        let top = self.arch.x87_stack_top().expect("a float result popped from the x87 stack");
        let fp0 = self.dag.get_phys_register(vt, top);
        let pop = self
            .dag
            .get_node_multi(
                self.target.dag.nodes.pop_float_result.expect("a float result popped from the target's float stack"),
                &[vt, EVT::OTHER, EVT::GLUE],
                &[chain, fp0, glue],
            );
        self.dag.set_root(SDValue { node: pop.node, res: 1 });
        pop
    }

    /// `visitRet` with the target's `LowerReturn`.
    fn visit_ret_with(
        &mut self,
        calling: &'static dyn TargetCalling,
        chain: SDValue,
        instruction: &llrm_mir::module::Instruction,
    ) -> Result<(), Refused> {
        let mut outs = Vec::new();
        if let (Some(reg), Some(&operand)) = (self.info.demote_reg, instruction.operands.first()) {
            // `visitRet` with a demoted result: stored through the hidden
            // pointer, nothing is returned in registers
            let values = self.value_parts(operand)?;
            let pointer = self.target.dag.pointer;
            let address = self.dag.get_copy_from_reg(chain, reg, pointer);
            let ty = self.function.operand_type(&self.module.context, operand).ok_or(Refused("a return of no type"))?;
            // `visitRet`: stored at the preferred alignment of the returned
            // type, a store for each leaf.
            let align = self.layout.pref_align(&self.module.context.types, ty);
            let mut stores = Vec::new();
            for (value, (_, offset)) in values.into_iter().zip(self.memory_result_leaves(ty)?) {
                let info = MemInfo {
                    mem_vt: self.dag.value_type(value),
                    align: Self::leaf_align(align, offset) as u32,
                    volatile: false,
                    base: MemBase::Unknown,
                    ext: None,
                    space: 0,
                    ordering: None,
                };
                let at = self.dag.get_object_ptr_offset(address, offset as i64);
                stores.push(self.dag.get_store(chain, value, at, info));
            }
            let stored = match stores[..] {
                [one] => one,
                _ => self.dag.get_token_factor(&stores),
            };
            let node = calling.lower_return(&mut self.dag, stored, &[]);
            self.dag.set_root(node);
            return Ok(());
        }
        if let Some(&operand) = instruction.operands.first() {
            let ty = self.function.operand_type(&self.module.context, operand).ok_or(Refused("a return of no type"))?;
            let values = self.value_parts(operand)?;
            let leaf_types: Vec<TypeId> = if self.is_aggregate(ty) {
                self.leaves(ty)?.into_iter().map(|(leaf, _)| leaf).collect()
            } else {
                vec![ty]
            };
            let attrs = &self.function.return_attrs;
            let ext = if llrm_mir::memory::has(attrs, "signext") {
                Ext::Sign
            } else if llrm_mir::memory::has(attrs, "zeroext") {
                Ext::Zero
            } else {
                Ext::Any
            };
            let leaf_count = leaf_types.len();
            for (at, (value, leaf)) in values.into_iter().zip(leaf_types).enumerate() {
                let pointer = self.is_pointer_type(leaf);
                let arg_vt = self.dag.value_type(value);
                let pieces = self.split_for_calling(value, ext)?;
                let split = pieces.len() > 1;
                let (count, last_leaf) = (pieces.len(), at + 1 == leaf_count);
                for (piece_at, piece) in pieces.into_iter().enumerate() {
                    outs.push(Out {
                        value: piece,
                        ext,
                        pointer,
                        arg_vt,
                        split,
                        variadic: false,
                        sret: false,
                        byval: None,
                        consecutive: self.block_member(ty, last_leaf && piece_at + 1 == count),
                    });
                }
            }
        }
        if let Some(reg) = self.info.sret_reg {
            // `LowerReturn`: the saved `sret` pointer is a result too, marked
            // so the hook can put it where its convention returns it
            let pointer = self.target.dag.pointer;
            let saved = self.dag.get_copy_from_reg(chain, reg, pointer);
            outs.push(Out {
                value: saved,
                ext: Ext::Any,
                pointer: false,
                arg_vt: pointer,
                split: false,
                sret: true,
                variadic: false,
                byval: None,
                consecutive: Consecutive::No,
            });
        }
        calling.accepts(&self.dag, Site::Return, &outs, &[]).map_err(Refused)?;
        let node = calling.lower_return(&mut self.dag, chain, &outs);
        self.dag.set_root(node);
        Ok(())
    }

    /// A float carried as the integer of its width: any float without an FPU,
    /// and `f128` everywhere (no target has a quad register; `SoftenFloat`).
    fn softens(
        &self,
        vt: EVT,
    ) -> bool {
        (vt == MVT::F128.into() && !self.target.legal_f128) || (self.soft_float() && vt.is_floating_point())
    }

    /// `useSoftFloat()` of the function being built.
    fn soft_float(&self) -> bool {
        self.target.soft_float || crate::backend::isel::soft_float(&self.function.attrs)
    }

    fn visit_ret(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
    ) -> Result<(), Refused> {
        let mut chain = self.control_root();
        if let Some(calling) = self.calling() {
            return self.visit_ret_with(calling, chain, instruction);
        }
        let mut ops = Vec::new();
        let mut glue = None;
        let aggregate = instruction
            .operands
            .first()
            .and_then(|&operand| self.function.operand_type(&self.module.context, operand))
            .is_some_and(|ty| self.is_aggregate(ty));
        if let (true, Some(&operand)) = (aggregate, instruction.operands.first()) {
            // `LowerReturn` over the leaves: one return register each
            let parts = self.value_parts(operand)?;
            // A struct of one float leaves as the float does: in st(0), or in
            // the vector register the convention names.
            let float_leaf = match (parts.as_slice(), self.convention.returns.is_empty()) {
                ([leaf], true) if self.dag.value_type(*leaf).is_floating_point() => Some(*leaf),
                _ => None,
            };
            if let Some(leaf) = float_leaf {
                let vt = self.dag.value_type(leaf);
                if let Some(xmm) = self.convention.float_result {
                    let copy = self.dag.get_copy_to_phys_reg(chain, xmm, leaf, glue);
                    chain = SDValue { node: copy.node, res: 0 };
                    glue = Some(SDValue { node: copy.node, res: 1 });
                    ops.push(self.dag.get_phys_register(vt, xmm));
                } else {
                    ops.push(leaf);
                }
            } else {
                if parts.len() != self.convention.returns.len() {
                    return Err(Refused("an aggregate result that is not one register a member"));
                }
                for (piece, reg) in parts.into_iter().zip(self.convention.returns.clone()) {
                    // `getCopyToParts`: a member between the legal widths
                    // (`i48`) is any-extended to the
                    // register type
                    let piece = match self.register_type(self.dag.value_type(piece)) {
                        Ok(reg_vt)
                            if reg_vt != self.dag.value_type(piece) && self.dag.value_type(piece).is_integer() =>
                        {
                            self.dag.get_node(ISD::AnyExtend, reg_vt, &[piece])
                        }
                        _ => piece,
                    };
                    let piece_vt = self.dag.value_type(piece);
                    let reg = self.sized_register(reg, piece_vt);
                    let copy = self.dag.get_copy_to_phys_reg(chain, reg, piece, glue);
                    chain = SDValue { node: copy.node, res: 0 };
                    glue = Some(SDValue { node: copy.node, res: 1 });
                    ops.push(self.dag.get_phys_register(piece_vt, reg));
                }
            }
        } else if let Some(&operand) = instruction.operands.first() {
            let value = self.get_value(operand)?;
            let vt = self.dag.value_type(value);
            // No FPU: a float leaves as the integer of its width.
            let (value, vt) = if self.softens(vt) {
                let int = EVT::integer(vt.size_in_bits());
                (self.dag.get_node(ISD::BitCast, int, &[value]), int)
            } else {
                (value, vt)
            };
            if let (true, Some(xmm)) = (vt.is_floating_point() || vt.is_vector(), self.convention.float_result) {
                // `LowerReturn` with SSE: copied to the vector register
                let copy = self.dag.get_copy_to_phys_reg(chain, xmm, value, glue);
                chain = SDValue { node: copy.node, res: 0 };
                glue = Some(SDValue { node: copy.node, res: 1 });
                ops.push(self.dag.get_phys_register(vt, xmm));
            } else if vt.is_floating_point() {
                // x87 returns in st(0), which no register names: the value is
                // RET_GLUE's operand
                ops.push(value);
            } else {
                let (part_vt, parts) = self.parts_in(vt, self.convention.returns.len())?;
                Self::at_most_two(parts)?;
                // a narrow integer fills its register (`getCopyToParts`, by the
                // return's `zeroext`/`signext`)
                let value = if parts == 1 && vt.is_integer() && vt.size_in_bits() < part_vt.size_in_bits() {
                    let attrs = &self.function.return_attrs;
                    let code = if llrm_mir::memory::has(attrs, "signext") {
                        ISD::SignExtend
                    } else if llrm_mir::memory::has(attrs, "zeroext") {
                        ISD::ZeroExtend
                    } else {
                        ISD::AnyExtend
                    };
                    self.dag.get_node(code, part_vt, &[value])
                } else {
                    value
                };
                let vt = self.dag.value_type(value);
                if self.convention.returns.len() != parts || (parts == 1 && part_vt != vt) {
                    return Err(Refused("result in registers the value does not fill"));
                }
                let pieces = if parts == 2 { self.split_value(value, part_vt).to_vec() } else { vec![value] };
                for (piece, reg) in pieces.into_iter().zip(self.convention.returns.clone()) {
                    let reg = self.sized_register(reg, part_vt);
                    let copy = self.dag.get_copy_to_phys_reg(chain, reg, piece, glue);
                    chain = SDValue { node: copy.node, res: 0 };
                    glue = Some(SDValue { node: copy.node, res: 1 });
                    ops.push(self.dag.get_phys_register(part_vt, reg));
                }
            }
        }
        if let Some(reg) = self.info.sret_reg {
            // the pointer is returned in the result register as well
            let pointer = self.target.dag.pointer;
            let saved = self.dag.get_copy_from_reg(chain, reg, pointer);
            let found = self.full_arch()?.calling().by_number(self.function.calling_convention);
            let name = found
                .and_then(|found| found.pointer_result_register(i64::from(pointer.size_in_bits() / 8)))
                .ok_or(Refused("an sret pointer with no result register"))?;
            let eax = self.sized_register(self.arch.register_named(name), pointer);
            let copy = self.dag.get_copy_to_phys_reg(chain, eax, saved, glue);
            chain = SDValue { node: copy.node, res: 0 };
            glue = Some(SDValue { node: copy.node, res: 1 });
            ops.push(self.dag.get_phys_register(pointer, eax));
        }
        let popped = self.dag.get_constant_with(self.convention.popped as u128, EVT::I32, true, false);
        let mut all = vec![chain, popped];
        all.extend(ops);
        all.extend(glue);
        let node = self.dag.get_node(self.ret_node(), EVT::OTHER, &all);
        self.dag.set_root(node);
        Ok(())
    }

    /// `getNonRegisterValue`.
    fn non_register_value(
        &mut self,
        operand: Operand,
    ) -> Result<SDValue, Refused> {
        match operand {
            Operand::Value(value) => {
                if let Some(found) = self.node_map.get(&value) {
                    return Ok(*found);
                }
                let made = self.value_impl(value)?;
                self.node_map.insert(value, made);
                Ok(made)
            }
            other => self.get_value(other),
        }
    }

    /// `getValueImpl` of a `ConstantVector`, `ConstantDataVector` or
    /// `ConstantAggregateZero`: a `BUILD_VECTOR` of its lanes, each made as the
    /// scalar constant it is. `undef` and `poison` are the vector's own.
    fn vector_constant(
        &mut self,
        vt: EVT,
        id: ConstantId,
    ) -> Result<SDValue, Refused> {
        let lane_vt = vt.element();
        match self.module.context.get(id).kind.clone() {
            ConstantKind::Undef => Ok(self.dag.get_undef(vt)),
            ConstantKind::Poison => Ok(self.dag.get_poison(vt)),
            ConstantKind::Null | ConstantKind::Zero => {
                let zero = if lane_vt.is_floating_point() {
                    self.dag.get_constant_fp(0, lane_vt)
                } else {
                    self.dag.get_constant(0, lane_vt)
                };
                Ok(self.dag.get_splat_build_vector(vt, zero))
            }
            ConstantKind::Aggregate(lanes) => {
                if lanes.len() as u32 != vt.lanes() {
                    return Err(Refused("a vector constant of the wrong lane count"));
                }
                let ops = lanes
                    .iter()
                    .map(|lane| match self.module.context.get(*lane).kind {
                        ConstantKind::Int(bits) => Ok(self.dag.get_constant(bits, lane_vt)),
                        ConstantKind::Float(bits) => Ok(self.dag.get_constant_fp(u128::from(bits), lane_vt)),
                        ConstantKind::Null | ConstantKind::Zero if lane_vt.is_floating_point() => {
                            Ok(self.dag.get_constant_fp(0, lane_vt))
                        }
                        ConstantKind::Null | ConstantKind::Zero => Ok(self.dag.get_constant(0, lane_vt)),
                        ConstantKind::Undef => Ok(self.dag.get_undef(lane_vt)),
                        ConstantKind::Poison => Ok(self.dag.get_poison(lane_vt)),
                        _ => Err(Refused("a vector constant lane that is not an integer or a float")),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(self.dag.get_build_vector(vt, &ops))
            }
            // A vector the folder made out of an integer (`bitcast (i128 N to
            // <4 x i32>)`): its lanes are the integer's slices, the first in
            // the low bits (little-endian lane order).
            ConstantKind::Expr(llrm_mir::context::ConstantExpr::Cast { op: CastOp::BitCast, value }) => {
                let ConstantKind::Int(image) = self.module.context.get(value).kind else {
                    return Err(Refused("a vector constant cast from something other than an integer"));
                };
                let lane_bits = lane_vt.size_in_bits();
                if lane_bits == 0 || lane_bits * vt.lanes() > 128 {
                    return Err(Refused("a vector constant image wider than 128 bits"));
                }
                let mask = u128::MAX >> (128 - lane_bits);
                let ops: Vec<SDValue> = (0..vt.lanes())
                    .map(|at| {
                        let bits = (image >> (at * lane_bits)) & mask;
                        if lane_vt.is_floating_point() {
                            self.dag.get_constant_fp(bits, lane_vt)
                        } else {
                            self.dag.get_constant(bits, lane_vt)
                        }
                    })
                    .collect();
                Ok(self.dag.get_build_vector(vt, &ops))
            }
            _ => Err(Refused("a vector constant that is not a list of integers")),
        }
    }

    fn constant_value(
        &mut self,
        id: ConstantId,
    ) -> Result<SDValue, Refused> {
        let constant = self.module.context.get(id);
        if self.is_aggregate(constant.ty) {
            return self.aggregate_constant(constant.ty, id);
        }
        let vt = self.type_of(constant.ty)?;
        if vt.is_vector() {
            return self.vector_constant(vt, id);
        }
        match &constant.kind {
            // A far constant is its offset and its selector (a null pointer is
            // two zero words): `get_constant` of the pair's type panicked
            // ('integer constant of Far', 35 corpus functions).
            ConstantKind::Int(bits) if vt == MVT::Far.into() => {
                let half = EVT::from(MVT::Far).size_in_bits() / 2;
                let part = EVT::integer(half);
                let mask = (1u128 << half) - 1;
                let offset = self.dag.get_constant(*bits & mask, part);
                let segment = self.dag.get_constant((*bits >> half) & mask, part);
                Ok(self.dag.get_node_flags(ISD::BuildPair, vt, &[offset, segment], super::dag::SDNodeFlags::PAIR_FAR))
            }
            ConstantKind::Null | ConstantKind::Zero if vt == MVT::Far.into() => {
                let zero = self.dag.get_constant(0, EVT::integer(EVT::from(MVT::Far).size_in_bits() / 2));
                Ok(self.dag.get_node_flags(ISD::BuildPair, vt, &[zero, zero], super::dag::SDNodeFlags::PAIR_FAR))
            }
            ConstantKind::Int(bits) => Ok(self.dag.get_constant(*bits, vt)),
            // MIR holds an `x86_fp80` constant a double holds exactly as that
            // double; the DAG's is the 80-bit encoding.
            ConstantKind::Float(bits) if vt == EVT::Simple(MVT::F80) => {
                Ok(self.dag.get_constant_fp(f80_from_double_bits(*bits), vt))
            }
            ConstantKind::Float80(bits) => Ok(self.dag.get_constant_fp(*bits, vt)),
            ConstantKind::Float128(bits) => Ok(self.dag.get_constant_fp(*bits, vt)),
            ConstantKind::Float(bits) => Ok(self.dag.get_constant_fp(u128::from(*bits), vt)),
            ConstantKind::Null | ConstantKind::Zero if vt.is_floating_point() => Ok(self.dag.get_constant_fp(0, vt)),
            ConstantKind::Null | ConstantKind::Zero => Ok(self.dag.get_constant(0, vt)),
            ConstantKind::Undef => Ok(self.dag.get_undef(vt)),
            ConstantKind::Poison => Ok(self.dag.get_poison(vt)),
            // a far global: its offset and the selector of its segment
            ConstantKind::Global(global) if vt == MVT::Far.into() => {
                self.note_global_alignment(id, global.0);
                let offset = self.dag.get_global_address(EVT::I16, global.0, 0);
                let segment = self.segment_of(Some(global.0));
                Ok(self.dag.get_node_flags(ISD::BuildPair, vt, &[offset, segment], super::dag::SDNodeFlags::PAIR_FAR))
            }
            ConstantKind::Global(global) => {
                self.note_global_alignment(id, global.0);
                Ok(self.dag.get_global_address(vt, global.0, 0))
            }
            ConstantKind::Expr(llrm_mir::context::ConstantExpr::GetElementPtr {
                source,
                inbounds,
                nusw,
                nuw,
                operands,
            }) => {
                let base = self.constant_value(operands[0])?;
                let indices: Vec<Operand> = operands[1..].iter().map(|id| Operand::Constant(*id)).collect();
                if self.dag.value_type(base) == MVT::Far.into() {
                    let pointer = Operand::Constant(operands[0]);
                    return self.far_gep(pointer, base, *source, *nuw, *nusw || *inbounds, *inbounds, &indices);
                }
                self.gep_value(base, *source, *nuw, *nusw || *inbounds, *inbounds, &indices)
            }
            ConstantKind::Expr(llrm_mir::context::ConstantExpr::Cast { op, value }) => {
                let operand = self.constant_value(*value)?;
                if *op == CastOp::AddrSpaceCast
                    || self.dag.value_type(operand) == MVT::Far.into()
                    || vt == MVT::Far.into()
                {
                    return self.pointer_cast(*op, Operand::Constant(*value), operand, constant.ty);
                }
                self.cast_value(*op, operand, vt, SDNodeFlags::default())
            }
            // `getValueImpl` visits a constant expression as the instruction it
            // is: `add (ptrtoint @a), 3` is an add of the two.
            ConstantKind::Expr(llrm_mir::context::ConstantExpr::Binary { op, lhs, rhs }) => {
                let opcode = match op {
                    BinaryOp::Add => ISD::Add,
                    BinaryOp::Sub => ISD::Sub,
                    BinaryOp::Xor => ISD::Xor,
                    _ => return Err(Refused("a constant binary operator")),
                };
                let (lhs, rhs) = (self.constant_value(*lhs)?, self.constant_value(*rhs)?);
                Ok(self.dag.get_node(opcode, vt, &[lhs, rhs]))
            }
            // `getValueImpl` of a `BlockAddress`: the address of the block's
            // symbol, or `inttoptr 1` where the block is gone (the printer's).
            ConstantKind::Expr(llrm_mir::context::ConstantExpr::BlockAddress { function, block }) => {
                let target = match &self.module.global(*function).kind {
                    llrm_mir::module::GlobalKind::Function(target) => target.resolve_block_address(*block),
                    _ => None,
                };
                match target {
                    Some(block) => {
                        Ok(self.dag.get_global_address(vt, function.0, crate::backend::blockaddress::offset(block)))
                    }
                    None => Ok(self.dag.get_constant(1, vt)),
                }
            }
            _ => Err(Refused("aggregate constant")),
        }
    }

    /// `getValueImpl` for an instruction or argument.
    fn value_impl(
        &mut self,
        value: ValueId,
    ) -> Result<SDValue, Refused> {
        if let Some(index) = self.info.static_allocas.get(&value) {
            let vt = self.type_of(self.function.value(value).ty)?;
            return Ok(self.dag.get_frame_index(vt, *index));
        }
        match self.function.value(value).def {
            ValueDef::Argument(_) => Err(Refused("argument read before the entry block was built")),
            // an exported value read before its definition's block: its
            // register
            ValueDef::Instruction(_) => {
                let reg = *self.info.value_regs.get(&value).ok_or(Refused("value with no register"))?;
                let ty = self.function.value(value).ty;
                if self.is_aggregate(ty) {
                    return self.copy_aggregate_from_regs(reg, ty);
                }
                let vt = self.type_of(ty)?;
                Ok(self.copy_from_reg(reg, vt, self.is_pointer_type(ty))?)
            }
        }
    }

    fn copy_from_regs(
        &mut self,
        value: ValueId,
    ) -> Result<Option<SDValue>, Refused> {
        let Some(reg) = self.info.value_regs.get(&value).copied() else { return Ok(None) };
        let ty = self.function.value(value).ty;
        if self.is_aggregate(ty) {
            return Ok(Some(self.copy_aggregate_from_regs(reg, ty)?));
        }
        let vt = self.type_of(ty)?;
        Ok(Some(self.copy_from_reg(reg, vt, self.is_pointer_type(ty))?))
    }

    /// `RegsForValue::getCopyFromRegs`: the register's type, truncated to the
    /// value's when the register is wider.
    fn copy_from_reg(
        &mut self,
        reg: u32,
        vt: EVT,
        pointer: bool,
    ) -> Result<SDValue, Refused> {
        let entry = self.dag.entry_node();
        self.copy_from_reg_on(entry, reg, vt, pointer)
    }

    /// [`Self::copy_from_reg`] after `entry`, a chain.
    pub(super) fn copy_from_reg_on(
        &mut self,
        entry: SDValue,
        reg: u32,
        vt: EVT,
        pointer: bool,
    ) -> Result<SDValue, Refused> {
        if self.is_f80_image(vt) {
            let mut pieces: Vec<SDValue> = Vec::new();
            for reg in self.info.part_regs(reg, 3) {
                let after = pieces.last().map_or(entry, |last| SDValue { node: last.node, res: 1 });
                pieces.push(self.dag.get_copy_from_reg(after, reg, EVT::I32));
            }
            return Ok(self.join_from_calling(&pieces, vt, None, false));
        }
        if let Some(int) = self.soft_float_integer(vt) {
            let bits = self.copy_from_reg_on(entry, reg, int, false)?;
            return Ok(self.dag.get_node(ISD::BitCast, vt, &[bits]));
        }
        let (reg_vt, parts) = self.register_parts(vt)?;
        if parts > 1 {
            // each part's copy chained to the one before; the parts paired
            let regs = self.info.part_regs(reg, parts);
            let mut pieces: Vec<SDValue> = Vec::new();
            for reg in regs {
                let after = pieces.last().map_or(entry, |last| SDValue { node: last.node, res: 1 });
                pieces.push(self.dag.get_copy_from_reg(after, reg, reg_vt));
            }
            return Ok(self.join_parts(vt, &pieces, pointer));
        }
        let copy = self.dag.get_copy_from_reg(entry, reg, reg_vt);
        Ok(if reg_vt == vt {
            copy
        } else if vt.is_vector() && vt.lanes() != reg_vt.lanes() {
            // `getCopyFromParts`: a widened vector's low lanes.
            let zero = self.dag.get_constant(0, EVT::I64);
            self.dag.get_node(ISD::ExtractSubvector, vt, &[copy, zero])
        } else {
            self.dag.get_node(ISD::Truncate, vt, &[copy])
        })
    }

    /// `LowerArguments`: an argument that is a `CopyFromReg` of a virtual
    /// register (an `AssertZext` around it aside) is that register to the other
    /// blocks, "skipping an unnecessary vreg" and the second copy into it.
    /// Whether it was.
    fn arrives_in_virtual_register(
        &mut self,
        arg: ValueId,
        value: SDValue,
    ) -> bool {
        let mut res = value;
        if self.dag.opcode(res) == ISD::AssertZext {
            res = self.dag.operand(res, 0);
        }
        if self.dag.opcode(res) != ISD::CopyFromReg {
            return false;
        }
        let super::dag::NodeData::Register(reg) = self.dag.node(self.dag.operand(res, 1)).data else { return false };
        self.info.value_regs.insert(arg, reg);
        true
    }

    /// `CopyValueToVirtualRegister`.
    fn copy_value_to_register(
        &mut self,
        operand: Operand,
        reg: u32,
        extend: ISD,
    ) -> Result<(), Refused> {
        if self.function.operand_type(&self.module.context, operand).is_some_and(|ty| self.is_aggregate(ty)) {
            return self.copy_aggregate_to_registers(operand, reg);
        }
        let value = self.non_register_value(operand)?;
        let extend = match operand {
            Operand::Value(result) if extend == ISD::AnyExtend => self.preferred_extend(result),
            _ => extend,
        };
        self.copy_leaf_to_register(value, reg, extend)
    }

    /// `PreferredExtendType[V]` (`getPreferredExtendForValue`,
    /// FunctionLoweringInfo.cpp#L59), which `CopyValueToVirtualRegister`
    /// takes over `ANY_EXTEND`: a value its other blocks compare or
    /// pass signed more often than unsigned is exported sign-extended. Set for
    /// instructions only and not at -O0.
    fn preferred_extend(
        &self,
        result: ValueId,
    ) -> ISD {
        if !self.target.switch_optimize || !matches!(self.function.value(result).def, ValueDef::Instruction(_)) {
            return ISD::AnyExtend;
        }
        let (mut signed, mut unsigned) = (0usize, 0usize);
        for one in self.function.users(result).iter() {
            let user = self.function.instruction(one.user);
            match &user.opcode {
                Opcode::ICmp(predicate) => {
                    signed += usize::from(predicate.is_signed());
                    unsigned += usize::from(predicate.is_unsigned());
                }
                Opcode::Call(info) | Opcode::Invoke(info) if (one.index as usize) + 1 < user.operands.len() => {
                    let site = info.argument_attrs.get(one.index as usize);
                    let callee = llrm_mir::memory::callee(&self.module.context, self.function, one.user)
                        .and_then(|global| self.module.global(global).function())
                        .and_then(|callee| callee.parameter_attrs.get(one.index as usize));
                    let has = |name| {
                        site.is_some_and(|attrs| llrm_mir::memory::has(attrs, name))
                            || callee.is_some_and(|attrs| llrm_mir::memory::has(attrs, name))
                    };
                    unsigned += usize::from(has("zeroext"));
                    signed += usize::from(has("signext"));
                }
                _ => {}
            }
        }
        if signed > unsigned { ISD::SignExtend } else { ISD::AnyExtend }
    }

    /// `copy_value_to_register` of one scalar value.
    fn copy_leaf_to_register(
        &mut self,
        value: SDValue,
        reg: u32,
        extend: ISD,
    ) -> Result<(), Refused> {
        let entry = self.dag.entry_node();
        let chain = self.copy_to_reg_on(entry, value, reg, extend)?;
        self.pending_exports.push(chain);
        Ok(())
    }

    /// `RegsForValue::getCopyToRegs` on `chain`: `value` into `reg` (and its
    /// parts' registers), the copies' chain.
    pub(super) fn copy_to_reg_on(
        &mut self,
        chain: SDValue,
        value: SDValue,
        reg: u32,
        extend: ISD,
    ) -> Result<SDValue, Refused> {
        let mut vt = self.dag.value_type(value);
        let mut value = value;
        let image = self.is_f80_image(vt);
        if !image && let Some(int) = self.soft_float_integer(vt) {
            value = self.dag.get_node(ISD::BitCast, int, &[value]);
            vt = int;
        }
        let (reg_vt, parts) = self.register_parts(vt)?;
        if parts > 1 {
            let regs = self.info.part_regs(reg, parts);
            let halves =
                if image { self.split_for_calling(value, Ext::Any)? } else { self.split_parts(value, reg_vt, parts) };
            let copies: Vec<SDValue> =
                halves.iter().zip(&regs).map(|(half, reg)| self.dag.get_copy_to_reg(chain, *reg, *half)).collect();
            return Ok(self.dag.get_token_factor(&copies));
        }
        // `RegsForValue::getCopyToRegs`: "if (ExtendKind == ISD::ANY_EXTEND) if
        // (TLI.isZExtFree(peekThroughFreeze(Val), RegisterVT))".
        let mut peeled = value;
        while self.dag.opcode(peeled) == ISD::Freeze {
            peeled = self.dag.operand(peeled, 0);
        }
        let extend = if extend == ISD::AnyExtend && (self.target.is_zext_free)(&self.dag, peeled, reg_vt) {
            ISD::ZeroExtend
        } else {
            extend
        };
        let value = if reg_vt == vt {
            value
        } else if vt.is_vector() && vt.lanes() != reg_vt.lanes() {
            // `getCopyToPartsVector`: a vector the register holds more lanes
            // of is the low lanes of an undefined one.
            if reg_vt.lanes() % vt.lanes() != 0 {
                return Err(Refused("a vector the register holds a fraction of more lanes of"));
            }
            let rest = vec![self.dag.get_undef(vt); (reg_vt.lanes() / vt.lanes() - 1) as usize];
            let pieces: Vec<SDValue> = std::iter::once(value).chain(rest).collect();
            self.dag.get_node(ISD::ConcatVectors, reg_vt, &pieces)
        } else {
            self.dag.get_node(extend, reg_vt, &[value])
        };
        Ok(self.dag.get_copy_to_reg(chain, reg, value))
    }

    fn set_value(
        &mut self,
        value: ValueId,
        node: SDValue,
    ) {
        self.node_map.insert(value, node);
    }

    // ---- instructions

    fn visit(
        &mut self,
        inst: InstId,
    ) -> Result<(), Refused> {
        self.current = Some(inst);
        // `++SDNodeOrder`: what the nodes built for this instruction carry.
        self.dag.cur_order += 1;
        let at = self.dag.cur_order as usize;
        if self.dag.lines.len() <= at {
            self.dag.lines.resize(at + 1, None);
        }
        self.dag.lines[at] = crate::backend::isel::dbg_line(self.module, self.function, inst).filter(|at| at.line != 0);
        self.dag.inst_order.push((inst, self.dag.cur_order));
        for object in self.info.first_uses.get(&inst).cloned().unwrap_or_default() {
            if let Some(index) = self.info.static_allocas.get(&object).copied() {
                self.lifetime_node(index, true);
            }
        }
        if self.prelowered.contains(&inst)
            || self.info.prezeroed.contains(&inst)
            || self.info.elided_stores.contains(&inst)
        {
            // a compare settled with its call's flags is read in other blocks
            // through its register all the same
            if self.prelowered.contains(&inst)
                && let Some(result) = self.function.instruction(inst).result
                && let Some(reg) = self.info.value_regs.get(&result).copied()
            {
                self.copy_value_to_register(Operand::Value(result), reg, ISD::AnyExtend)?;
            }
            return Ok(());
        }
        let instruction = self.function.instruction(inst).clone();
        if instruction.opcode.is_terminator() {
            self.handle_phi_nodes_in_successor_blocks()?;
        }
        match &instruction.opcode {
            Opcode::Binary(op) => self.visit_binary(&instruction, *op)?,
            Opcode::Cast(op) => self.visit_cast(&instruction, *op)?,
            Opcode::ICmp(predicate) => self.visit_icmp(&instruction, *predicate)?,
            Opcode::FCmp(predicate) => self.visit_fcmp(&instruction, *predicate)?,
            Opcode::FNeg => self.visit_fneg(&instruction)?,
            Opcode::Select => self.visit_select(&instruction)?,
            Opcode::InsertElement => self.visit_insert_element(&instruction)?,
            Opcode::ExtractElement => self.visit_extract_element(&instruction)?,
            Opcode::ShuffleVector(mask) => self.visit_shuffle_vector(&instruction, mask)?,
            Opcode::Freeze => self.visit_freeze(&instruction)?,
            Opcode::VaArg => self.visit_va_arg(&instruction)?,
            Opcode::ExtractValue(indices) => self.visit_extract_value(&instruction, indices)?,
            Opcode::InsertValue(indices) => self.visit_insert_value(&instruction, indices)?,
            Opcode::Load { align, volatile } => self.visit_load(inst, &instruction, *align, *volatile)?,
            Opcode::Store { align, volatile } => self.visit_store(inst, &instruction, *align, *volatile)?,
            Opcode::GetElementPtr { source } => self.visit_gep(&instruction, *source)?,
            Opcode::Br => self.visit_br(&instruction)?,
            Opcode::Alloca { allocated, align, .. } => {
                // a dynamic one is masked into place by `DYNAMIC_STACKALLOC`,
                // whatever it asks; a static one no frame aligns, in its slot
                if instruction.result.is_some_and(|result| self.info.static_allocas.contains_key(&result)) {
                    self.refuse_unkeepable_alignment(*allocated, *align)?;
                } else if self.target.max_alloca_align.is_some()
                    && llrm_mir::instructioncost::is_static_alloca(self.function, inst)
                {
                    let stated = self.layout.pref_align(&self.module.context.types, *allocated);
                    self.visit_overaligned_alloca(inst, *allocated, stated.max(align.unwrap_or(1)))?;
                } else {
                    self.visit_alloca(&instruction, *allocated, *align)?
                }
            }
            Opcode::Unreachable => self.visit_unreachable(),
            Opcode::Ret => self.visit_ret(&instruction)?,
            Opcode::Switch => self.visit_switch(&instruction)?,
            Opcode::IndirectBr => self.visit_indirect_br(&instruction)?,
            Opcode::Call(info) => {
                self.tail_candidate = self.in_tail_position(inst).then_some(inst);
                self.visit_call(&instruction, info)?;
                self.tail_candidate = None;
            }
            Opcode::Invoke(info) => self.visit_invoke(&instruction, info)?,
            // QB's pad is entered by the runtime, which `ehprepare` set up
            // and whose selector it took out: nothing to build
            Opcode::LandingPad { .. } => {
                if instruction.result.is_some_and(|value| !self.function.users(value).is_empty()) {
                    return Err(Refused("a landing pad's value read after the backend prepared it"));
                }
            }
            Opcode::Atomic(info) if info.kind == llrm_mir::opcode::AtomicKind::Fence => {
                self.visit_atomic(&instruction, *info)?
            }
            other => return Err(Refused(Box::leak(format!("instruction {}", other.mnemonic()).into_boxed_str()))),
        }
        if !instruction.opcode.is_terminator() {
            if let Some(result) = instruction.result {
                if let Some(reg) = self.info.value_regs.get(&result).copied() {
                    self.copy_value_to_register(Operand::Value(result), reg, ISD::AnyExtend)?;
                }
            }
        }
        Ok(())
    }

    fn visit_binary(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
        op: BinaryOp,
    ) -> Result<(), Refused> {
        let opcode = match op {
            BinaryOp::Add => ISD::Add,
            BinaryOp::Sub => ISD::Sub,
            BinaryOp::Mul => ISD::Mul,
            BinaryOp::UDiv => ISD::UDiv,
            BinaryOp::SDiv => ISD::SDiv,
            BinaryOp::URem => ISD::URem,
            BinaryOp::SRem => ISD::SRem,
            BinaryOp::Shl => ISD::Shl,
            BinaryOp::LShr => ISD::Srl,
            BinaryOp::AShr => ISD::Sra,
            BinaryOp::And => ISD::And,
            BinaryOp::Or => ISD::Or,
            BinaryOp::Xor => ISD::Xor,
            BinaryOp::FAdd => ISD::FAdd,
            BinaryOp::FSub => ISD::FSub,
            BinaryOp::FMul => ISD::FMul,
            BinaryOp::FDiv => ISD::FDiv,
            BinaryOp::FRem => ISD::FRem,
        };
        let lhs = self.get_value(instruction.operands[0])?;
        let mut rhs = self.get_value(instruction.operands[1])?;
        let mut flags = flags_of(instruction.flags);
        if matches!(opcode, ISD::Shl | ISD::Srl | ISD::Sra) {
            // visitShift: the amount in the target's shift type (a scalar
            // shift's: "!I.getType()->isVectorTy()"), and only these flags
            if !self.dag.value_type(lhs).is_vector() {
                rhs = self.dag.get_zext_or_trunc(rhs, self.target.shift_amount_for(self.dag.value_type(lhs)));
            }
            flags = SDNodeFlags(
                flags.0 & (SDNodeFlags::NO_UNSIGNED_WRAP.0 | SDNodeFlags::NO_SIGNED_WRAP.0 | SDNodeFlags::EXACT.0),
            );
        } else if matches!(opcode, ISD::SDiv) {
            flags = SDNodeFlags(flags.0 & SDNodeFlags::EXACT.0);
        }
        let vt = self.dag.value_type(lhs);
        let node = self.dag.get_node_flags(opcode, vt, &[lhs, rhs], flags);
        if let Some(range) = self.current.and_then(|at| self.target.dividend_ranges.get(&at)) {
            self.dag.dividend_ranges.insert(node.node, *range);
        }
        self.set_value(instruction.result.expect("a binary operator has a result"), node);
        Ok(())
    }

    fn visit_cast(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
        op: CastOp,
    ) -> Result<(), Refused> {
        let operand = self.get_value(instruction.operands[0])?;
        let dest = self.type_of(instruction.ty)?;
        let result = if self.is_pointer_cast(op, instruction)? {
            self.pointer_cast(op, instruction.operands[0], operand, instruction.ty)?
        } else if op == CastOp::FPRound {
            // A store of the type rounds it: no slot first (the old selector's
            // single `fstp`).
            if self.read_only_by_stores(instruction) { operand } else { self.round_through_memory(operand, dest) }
        } else {
            let converted = self.cast_value(op, operand, dest, flags_of(instruction.flags))?;
            // an integer wider than the float's mantissa is rounded to its type
            let mantissa = match dest {
                EVT::Simple(MVT::F32) => 24,
                EVT::Simple(MVT::F64) => 53,
                _ => 64,
            };
            let wide = self.dag.value_type(operand).size_in_bits() > mantissa;
            // As the pin: a conversion that only feeds float arithmetic stays
            // exact, where `fimul`/`fiadd` fold it.
            if self.target.float_store
                && matches!(op, CastOp::SIToFP | CastOp::UIToFP)
                && wide
                && !self.read_only_by_float_arithmetic(instruction)
            {
                self.round_through_memory(converted, dest)
            } else {
                converted
            }
        };
        self.set_value(instruction.result.expect("a cast has a result"), result);
        Ok(())
    }

    /// Whether every reader of `instruction`'s value is a float `fadd`, `fsub`
    /// or `fmul`.
    fn read_only_by_float_arithmetic(
        &self,
        instruction: &llrm_mir::module::Instruction,
    ) -> bool {
        let Some(result) = instruction.result else { return false };
        let users = self.function.users(result);
        !users.is_empty()
            && users.iter().all(|one| {
                matches!(
                    self.function.instruction(one.user).opcode,
                    Opcode::Binary(BinaryOp::FAdd | BinaryOp::FSub | BinaryOp::FMul)
                )
            })
    }

    /// Whether every reader of `instruction`'s value stores it: a store's
    /// value, or a call's argument (passed on the stack, so stored, at the
    /// argument's own type).
    fn read_only_by_stores(
        &self,
        instruction: &llrm_mir::module::Instruction,
    ) -> bool {
        let Some(result) = instruction.result else { return false };
        let users = self.function.users(result);
        !users.is_empty()
            && users.iter().all(|one| {
                let user = self.function.instruction(one.user);
                match user.opcode {
                    Opcode::Store { .. } => one.index == 0,
                    Opcode::Call(_) => (one.index as usize) + 1 < user.operands.len(),
                    _ => false,
                }
            })
    }

    /// `fpround`: the value stored to a stack slot of its own type and loaded
    /// back, so an x87 register holding it wider is rounded to the type's
    /// precision (what the old selector does with `fstp`/`fld`). The pin never
    /// sees this cast: its same-type `FP_ROUND` is a no-op.
    fn round_through_memory(
        &mut self,
        operand: SDValue,
        vt: EVT,
    ) -> SDValue {
        let align = vt.size_in_bits().div_ceil(8);
        let index = self.info.new_stack_object(align, align);
        let slot = self.dag.get_frame_index(self.target.dag.pointer, index);
        let info = MemInfo {
            mem_vt: vt,
            align,
            volatile: false,
            base: MemBase::Stack(index),
            ext: None,
            space: 0,
            ordering: None,
        };
        let root = self.root();
        let store = self.dag.get_store(root, operand, slot, info);
        self.dag.set_root(store);
        let value = self.dag.get_load(vt, store, slot, info);
        self.pending_loads.push(SDValue { node: value.node, res: 1 });
        value
    }

    /// Whether a cast moves a pointer between address spaces or to or from
    /// a two-word pointer.
    fn is_pointer_cast(
        &self,
        op: CastOp,
        instruction: &llrm_mir::module::Instruction,
    ) -> Result<bool, Refused> {
        let far: EVT = MVT::Far.into();
        Ok(matches!(op, CastOp::AddrSpaceCast)
            || (matches!(op, CastOp::PtrToInt | CastOp::IntToPtr)
                && (self.operand_type(instruction.operands[0])? == far || self.type_of(instruction.ty)? == far)))
    }

    /// A cast between address spaces: a far and a huge pointer are the same
    /// two words, `(offset, selector)`; a near pointer's offset is the
    /// first, and its selector `SS` for a frame object; a bare segment is a
    /// selector with offset 0.
    fn pointer_cast(
        &mut self,
        op: CastOp,
        pointer: Operand,
        operand: SDValue,
        to: TypeId,
    ) -> Result<SDValue, Refused> {
        let types = &self.module.context.types;
        let roles = self.arch.roles();
        let from_ty = self.function.operand_type(&self.module.context, pointer).ok_or(Refused("block operand"))?;
        let far: EVT = MVT::Far.into();
        let word = self.target.dag.pointer;
        let (dest, from) = (self.type_of(to)?, self.dag.value_type(operand));
        let space_of = |ty: TypeId| match types.get(ty) {
            llrm_mir::types::Type::Pointer(space) => Some(*space),
            _ => None,
        };
        let (from_space, to_space) = (space_of(from_ty), space_of(to));
        if from == far && dest == far {
            return Ok(operand);
        }
        if from == far {
            let [offset, selector] = self.split_value(operand, word);
            return match (op, to_space) {
                (CastOp::AddrSpaceCast, Some(space)) if roles.segment == Some(space) => Ok(selector),
                (CastOp::AddrSpaceCast, Some(_)) => Ok(offset),
                (CastOp::PtrToInt, None) if dest == EVT::I32 => Ok(self.dag.get_node_flags(
                    ISD::BuildPair,
                    dest,
                    &[offset, selector],
                    super::dag::SDNodeFlags::PAIR_FAR,
                )),
                // truncated, as LLVM's is: segment:offset's low word
                (CastOp::PtrToInt, None) if dest == word => Ok(offset),
                _ => Err(Refused("cast of a far pointer")),
            };
        }
        if dest == far {
            return match (op, from_space) {
                (CastOp::IntToPtr, None) if from == EVT::I32 => {
                    let [offset, selector] = self.split_value(operand, word);
                    Ok(self.dag.get_node_flags(
                        ISD::BuildPair,
                        far,
                        &[offset, selector],
                        super::dag::SDNodeFlags::PAIR_FAR,
                    ))
                }
                (CastOp::AddrSpaceCast, Some(space)) if roles.segment == Some(space) => {
                    let zero = self.dag.get_constant(0, word);
                    Ok(self.dag.get_node_flags(
                        ISD::BuildPair,
                        far,
                        &[zero, operand],
                        super::dag::SDNodeFlags::PAIR_FAR,
                    ))
                }
                (CastOp::AddrSpaceCast, Some(space)) if space == roles.stack => {
                    let selector = self.stack_selector();
                    Ok(self.dag.get_node_flags(
                        ISD::BuildPair,
                        far,
                        &[operand, selector],
                        super::dag::SDNodeFlags::PAIR_FAR,
                    ))
                }
                (CastOp::AddrSpaceCast, Some(space)) if space == roles.near => {
                    let selector = self.near_selector(pointer);
                    Ok(self.dag.get_node_flags(
                        ISD::BuildPair,
                        far,
                        &[operand, selector],
                        super::dag::SDNodeFlags::PAIR_FAR,
                    ))
                }
                _ => Err(Refused("cast to a far pointer")),
            };
        }
        // a near pointer cast to the segment space (`VARSEG`) is the selector
        // of its segment, not its offset
        if op == CastOp::AddrSpaceCast
            && roles.segment.is_some()
            && to_space == roles.segment
            && from_space.is_some_and(|space| space == roles.near || space == roles.stack)
        {
            return Ok(self.near_selector(pointer));
        }
        // one word to one word: the near and stack spaces share their offsets
        match op {
            CastOp::AddrSpaceCast if from == dest => Ok(operand),
            _ => Err(Refused("cast between address spaces")),
        }
    }

    /// The selector of the segment the near pointer `pointer` points into: a
    /// frame object is in SS; a global is in its own segment; any other near
    /// pointer is into DGROUP.
    fn near_selector(
        &mut self,
        pointer: Operand,
    ) -> SDValue {
        let (base, _) = llrm_mir::valuetracking::underlying(&self.module.context, self.layout, self.function, pointer);
        match base {
            _ if super::stack_address::in_stack(self.module, self.function, self.layout, pointer) => {
                self.stack_selector()
            }
            Operand::Constant(id) => match self.module.context.get(id).kind {
                ConstantKind::Global(global) => self.segment_of(Some(global.0)),
                _ => self.segment_of(None),
            },
            _ => self.segment_of(None),
        }
    }

    /// The selector of the segment `global` lives in (`SEGMENT_OF`).
    fn segment_of(
        &mut self,
        global: Option<u32>,
    ) -> SDValue {
        self.dag.get_segment_of(self.target.dag.nodes.segment_of.expect("a target with segment selectors"), global)
    }

    /// `SS`, the stack's selector.
    fn stack_selector(&mut self) -> SDValue {
        let ss = self.arch.registers().stack_segment.expect("a target with a stack selector names its register");
        let ss = self.sized_register(ss, EVT::I16);
        let entry = self.dag.entry_node();
        self.dag.get_copy_from_phys_reg_plain(entry, ss, EVT::I16)
    }

    /// The node a cast makes of `operand` (`visitTrunc`, `visitZExt`, ...).
    fn cast_value(
        &mut self,
        op: CastOp,
        operand: SDValue,
        dest: EVT,
        flags: SDNodeFlags,
    ) -> Result<SDValue, Refused> {
        let far: EVT = MVT::Far.into();
        if self.dag.value_type(operand) == far || dest == far {
            return Err(Refused("cast of a far pointer constant"));
        }
        Ok(match op {
            CastOp::Trunc => self.dag.get_node_flags(ISD::Truncate, dest, &[operand], flags),
            CastOp::ZExt => self.dag.get_node_flags(ISD::ZeroExtend, dest, &[operand], flags),
            CastOp::SExt => self.dag.get_node(ISD::SignExtend, dest, &[operand]),
            CastOp::PtrToInt | CastOp::IntToPtr => self.dag.get_zext_or_trunc(operand, dest),
            CastOp::BitCast => {
                if dest != self.dag.value_type(operand) {
                    self.dag.get_node(ISD::BitCast, dest, &[operand])
                } else if let Some(bits) = self.dag.constant(operand) {
                    self.dag.get_constant_with(bits, dest, false, true)
                } else {
                    operand
                }
            }
            CastOp::FPExt => self.dag.get_node(ISD::FpExtend, dest, &[operand]),
            CastOp::FPTrunc => {
                let zero = self.dag.get_constant_with(0, self.target.dag.pointer, true, false);
                self.dag.get_node(ISD::FpRound, dest, &[operand, zero])
            }
            CastOp::FPToSI => self.dag.get_node(ISD::FpToSInt, dest, &[operand]),
            CastOp::FPToUI => self.dag.get_node(ISD::FpToUInt, dest, &[operand]),
            CastOp::SIToFP => self.dag.get_node(ISD::SIntToFp, dest, &[operand]),
            CastOp::UIToFP => self.dag.get_node_flags(ISD::UIntToFp, dest, &[operand], flags),
            other => return Err(Refused(Box::leak(format!("cast {other:?}").into_boxed_str()))),
        })
    }

    fn visit_icmp(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
        predicate: IntPredicate,
    ) -> Result<(), Refused> {
        let lhs = self.get_value(instruction.operands[0])?;
        let rhs = self.get_value(instruction.operands[1])?;
        let dest = self.type_of(instruction.ty)?;
        let cc = self.dag.get_cond_code(cond_code(predicate));
        let flags = flags_of(instruction.flags);
        let node =
            self.dag.get_node_flags(ISD::SetCC, dest, &[lhs, rhs, cc], SDNodeFlags(flags.0 & SDNodeFlags::SAME_SIGN.0));
        self.set_value(instruction.result.expect("a compare has a result"), node);
        Ok(())
    }

    fn visit_fcmp(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
        predicate: llrm_mir::opcode::FloatPredicate,
    ) -> Result<(), Refused> {
        let lhs = self.get_value(instruction.operands[0])?;
        let rhs = self.get_value(instruction.operands[1])?;
        let dest = self.type_of(instruction.ty)?;
        let cc = self.dag.get_cond_code(float_cond_code(predicate));
        let flags = flags_of(instruction.flags);
        let flags = SDNodeFlags(
            flags.0
                & (SDNodeFlags::NO_NANS.0
                    | SDNodeFlags::NO_INFS.0
                    | SDNodeFlags::NO_SIGNED_ZEROS.0
                    | SDNodeFlags::ALLOW_RECIPROCAL.0
                    | SDNodeFlags::ALLOW_CONTRACT.0
                    | SDNodeFlags::ALLOW_REASSOC.0),
        );
        let node = self.dag.get_node_flags(ISD::SetCC, dest, &[lhs, rhs, cc], flags);
        self.set_value(instruction.result.expect("a compare has a result"), node);
        Ok(())
    }

    fn visit_fneg(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
    ) -> Result<(), Refused> {
        let operand = self.get_value(instruction.operands[0])?;
        let vt = self.dag.value_type(operand);
        let node = self.dag.get_node_flags(ISD::FNeg, vt, &[operand], flags_of(instruction.flags));
        self.set_value(instruction.result.expect("an fneg has a result"), node);
        Ok(())
    }

    /// `visitExtractValue`: result `k` of the multi-result node the aggregate
    /// is. Only that is built; an aggregate in memory or registers is not.
    /// `visitAlloca` for a dynamic one: the size scaled by the element size,
    /// rounded up to the stack alignment, and `DYNAMIC_STACKALLOC` on the
    /// root.
    /// A target that cannot realign its stack (`max_alloca_align`) refuses an
    /// object aligned past what it keeps: the object would land misaligned
    /// and `ptr & (align - 1)` fold to zero. The pin realigns (`hasFP`).
    fn refuse_unkeepable_alignment(
        &self,
        allocated: TypeId,
        align: Option<u64>,
    ) -> Result<(), Refused> {
        let wanted = self.layout.pref_align(&self.module.context.types, allocated).max(align.unwrap_or(1));
        match self.target.max_alloca_align {
            Some(kept) if wanted > kept => Err(Refused(Box::leak(
                format!("an object aligned to {wanted} needs stack realignment, not supported yet (keeps {kept})")
                    .into_boxed_str(),
            ))),
            _ => Ok(()),
        }
    }

    /// The address of a new stack object aligned to `align`, of which `raised`
    /// is what a copy into it would like. Past what the frames keep
    /// (`max_alloca_align`) the object has room for the padding and the
    /// address is rounded up in it.
    ///
    /// DEVIATE ALIGNED-IN-SLOT (owner z80, exit 2027-03-31 or when the pin's
    /// form is no larger; row ALIGNED-IN-SLOT): the pin makes an `alloca` like
    /// that variable-sized (`FunctionLoweringInfo::set`), and
    /// `DYNAMIC_STACKALLOC` masks the stack pointer. A copy for a `byval`
    /// argument it leaves misaligned (`clampStackAlignment`).
    fn aligned_stack_object(
        &mut self,
        size: u64,
        align: u64,
        raised: u64,
    ) -> SDValue {
        let pointer = self.target.dag.pointer;
        let Some(kept) = self.target.max_alloca_align.filter(|kept| align > *kept) else {
            let index = self.info.new_stack_object(size as u32, raised as u32);
            return self.dag.get_frame_index(pointer, index);
        };
        let index = self.info.new_stack_object((size + align - kept) as u32, kept as u32);
        let object = self.dag.get_frame_index(pointer, index);
        let padding = self.dag.get_constant(u128::from(align - 1), pointer);
        let past = self.dag.get_node(ISD::Add, pointer, &[object, padding]);
        let mask = u128::from(align.wrapping_neg()) & self::mask(pointer.size_in_bits());
        let mask = self.dag.get_constant(mask, pointer);
        self.dag.get_node(ISD::And, pointer, &[past, mask])
    }

    /// An entry `alloca` of `size` bytes no frame gives its alignment.
    fn visit_overaligned_alloca(
        &mut self,
        inst: InstId,
        allocated: TypeId,
        align: u64,
    ) -> Result<(), Refused> {
        let instruction = self.function.instruction(inst);
        let count = match instruction.operands.first() {
            None => 1,
            Some(Operand::Constant(id)) => match self.module.context.get(*id).kind {
                ConstantKind::Int(count) => count as u64,
                _ => return Err(Refused("an alloca whose count is not a number")),
            },
            Some(_) => return Err(Refused("a static alloca of a variable size")),
        };
        let result = instruction.result.ok_or(Refused("an alloca without a result"))?;
        let size = self.layout.alloc_size(&self.module.context.types, allocated) * count;
        let address = self.aligned_stack_object(size, align, align);
        self.set_value(result, address);
        Ok(())
    }

    fn visit_alloca(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
        allocated: TypeId,
        align: Option<u64>,
    ) -> Result<(), Refused> {
        let types = &self.module.context.types;
        let pointer = self.target.dag.pointer;
        // no operand is the array size 1 of an `i32`
        let count = match instruction.operands.first() {
            Some(operand) => self.get_value(*operand)?,
            None => self.dag.get_constant(1, EVT::I32),
        };
        let element = self.layout.alloc_size(types, allocated);
        let element = self.dag.get_constant(u128::from(element), EVT::I64);
        let count = self.dag.get_zext_or_trunc(count, pointer);
        let element = self.dag.get_zext_or_trunc(element, pointer);
        let size = self.dag.get_node(ISD::Mul, pointer, &[count, element]);
        let stack_align = self.target.stack_align.unwrap_or_else(|| self.arch.stack_alignment().max(1) as u64);
        let mask = stack_align - 1;
        // an alignment no greater than the stack's is the stack's: operand 0
        let wanted = self.layout.pref_align(types, allocated).max(align.unwrap_or(1));
        let alignment = if wanted > stack_align { wanted } else { 0 };
        let mask_node = self.dag.get_constant(u128::from(mask), pointer);
        let size = self.dag.get_node_flags(ISD::Add, pointer, &[size, mask_node], SDNodeFlags::NO_UNSIGNED_WRAP);
        let high = self.dag.get_constant(u128::from(!mask) & self::mask(pointer.size_in_bits()), pointer);
        let size = self.dag.get_node(ISD::And, pointer, &[size, high]);
        // `visitAlloca`: `CreateVariableSizedObject`.
        self.info.has_var_sized_objects = true;
        self.info.var_sized_align = self.info.var_sized_align.max(alignment);
        let alignment = self.dag.get_constant(u128::from(alignment), pointer);
        let root = self.root();
        let node = self.dag.get_node_multi(ISD::DynamicStackAlloc, &[pointer, EVT::OTHER], &[root, size, alignment]);
        self.dag.set_root(SDValue { node: node.node, res: 1 });
        self.set_value(instruction.result.ok_or(Refused("an alloca without a result"))?, node);
        Ok(())
    }

    fn visit_freeze(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
    ) -> Result<(), Refused> {
        // `visitFreeze`: a `FREEZE` of each leaf, merged.
        let parts = self.value_parts(instruction.operands[0])?;
        let frozen: Vec<SDValue> = parts
            .into_iter()
            .map(|part| {
                let vt = self.dag.value_type(part);
                self.dag.get_node(ISD::Freeze, vt, &[part])
            })
            .collect();
        let node = self.merge(&frozen);
        self.set_value(instruction.result.expect("a freeze has a result"), node);
        Ok(())
    }

    /// `visitInsertElement`: `INSERT_VECTOR_ELT` of the vector, the element and
    /// the index (`getZExtOrTrunc` to `getVectorIdxTy`, the pointer-sized
    /// integer).
    fn visit_insert_element(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
    ) -> Result<(), Refused> {
        let vector = self.get_value(instruction.operands[0])?;
        let element = self.get_value(instruction.operands[1])?;
        let index = self.get_value(instruction.operands[2])?;
        // `getVectorIdxTy`: the pointer-sized integer.
        let index = match self.dag.constant(index) {
            Some(at) => self.dag.get_constant(at, self.target.dag.pointer),
            None => self.dag.get_zext_or_trunc(index, self.target.dag.pointer),
        };
        let vt = self.dag.value_type(vector);
        let node = self.dag.get_node(ISD::InsertVectorElt, vt, &[vector, element, index]);
        self.set_value(instruction.result.expect("an insertelement has a result"), node);
        Ok(())
    }

    /// `visitExtractElement`: `EXTRACT_VECTOR_ELT` of the vector and the index
    /// (`getZExtOrTrunc` to `getVectorIdxTy`).
    fn visit_extract_element(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
    ) -> Result<(), Refused> {
        let vector = self.get_value(instruction.operands[0])?;
        let index = self.get_value(instruction.operands[1])?;
        let index = match self.dag.constant(index) {
            Some(at) => self.dag.get_constant(at, self.target.dag.pointer),
            None => self.dag.get_zext_or_trunc(index, self.target.dag.pointer),
        };
        let element = self.dag.value_type(vector).element();
        let node = self.dag.get_node(ISD::ExtractElement, element, &[vector, index]);
        self.set_value(instruction.result.expect("an extractelement has a result"), node);
        Ok(())
    }

    /// `visitShuffleVector`
    /// ([L12199](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/SelectionDAGBuilder.cpp#L12199)):
    /// `getVectorShuffle` of the two inputs with the IR's mask (a lane of `-1`
    /// is undefined). A mask of another length than the inputs is made one of
    /// theirs by concatenating (a longer mask) or by extracting subvectors (a
    /// shorter one); what neither does is built lane by lane.
    fn visit_shuffle_vector(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
        mask: &[i32],
    ) -> Result<(), Refused> {
        let mut first = self.get_value(instruction.operands[0])?;
        let mut second = self.get_value(instruction.operands[1])?;
        let result = self.type_of(instruction.ty)?;
        let input = self.dag.value_type(first);
        let (mut sources, lanes) = (input.lanes() as usize, mask.len());
        let remapped: Vec<i32>;
        let mut mask = mask;
        let node = 'shuffled: {
            if sources == lanes {
                break 'shuffled self.dag.get_vector_shuffle(result, first, second, mask);
            }
            if sources < lanes {
                // A mask that is whole inputs one after another, or undefined
                // pieces, is `CONCAT_VECTORS`.
                if lanes % sources == 0 {
                    let mut pieces: Vec<Option<usize>> = vec![None; lanes / sources];
                    let concat = mask
                        .iter()
                        .enumerate()
                        .all(
                            |(at, &lane)| {
                                if lane < 0 {
                                    return true;
                                }
                                let lane = lane as usize;
                                let piece = &mut pieces[at / sources];
                                let sequential =
                                    lane % sources == at % sources && piece.is_none_or(|from| from == lane / sources);
                                *piece = Some(lane / sources);
                                sequential
                            },
                        );
                    if concat {
                        let undef = self.dag.get_undef(input);
                        let operands: Vec<SDValue> =
                            pieces.iter().map(|piece| piece.map_or(undef, |from| [first, second][from])).collect();
                        break 'shuffled self.dag.get_node(ISD::ConcatVectors, result, &operands);
                    }
                }
                // Both inputs padded with undefined lanes to the mask's length.
                let count = lanes.div_ceil(sources);
                let padded = match input.is_vector().then(|| input.element()) {
                    Some(EVT::Simple(lane)) => {
                        let lanes = (count * sources) as u32;
                        (MVT::vector(lane, lanes).is_some()
                            || !lanes.is_power_of_two() && MVT::vector(lane, lanes.next_power_of_two()).is_some())
                        .then(|| EVT::vector(lane, lanes))
                    }
                    _ => None,
                }
                .ok_or(Refused("a shufflevector padded to a vector with no register class"))?;
                // DEVIATE: no padding to an extended type past a register
                // (the pin widens `v18i8` to `v32i8` and splits it); the
                // lanes are built one at a time instead. Exit: splitting an
                // extended vector type; owner x87-cordic-2;
                // review 2026-11-27.
                if padded.size_in_bits() <= 128 || matches!(padded, EVT::Simple(_)) {
                    for operand in [&mut first, &mut second] {
                        if self.dag.is_undef(*operand) {
                            *operand = self.dag.get_undef(padded);
                        } else {
                            let undef = self.dag.get_undef(input);
                            let mut pieces = vec![undef; count];
                            pieces[0] = *operand;
                            *operand = self.dag.get_node(ISD::ConcatVectors, padded, &pieces);
                        }
                    }
                    // Readjust the mask for the padded inputs: the second
                    // input's lanes follow the first's padded length.
                    let padded_lanes = (count * sources) as i32;
                    remapped = mask
                        .iter()
                        .map(|&lane| if lane >= sources as i32 { lane - sources as i32 + padded_lanes } else { lane })
                        .collect();
                    mask = &remapped;
                    sources = count * sources;
                    if sources == lanes {
                        break 'shuffled self.dag.get_vector_shuffle(result, first, second, mask);
                    }
                }
            }
            if sources > lanes {
                // Each input a subvector of the mask's width, at one start.
                let mut start: [Option<usize>; 2] = [None, None];
                let extract = mask.iter().filter(|&&lane| lane >= 0).all(|&lane| {
                    let (which, lane) =
                        if lane as usize >= sources { (1, lane as usize - sources) } else { (0, lane as usize) };
                    let at = lane - lane % lanes;
                    let fits = at + lanes <= sources && start[which].is_none_or(|from| from == at);
                    start[which] = Some(at);
                    fits
                });
                if extract {
                    let mut inputs = [first, second];
                    for (which, operand) in inputs.iter_mut().enumerate() {
                        *operand = match start[which] {
                            None => self.dag.get_undef(result),
                            Some(at) => {
                                let index = self.dag.get_constant(at as u128, self.target.dag.pointer);
                                self.dag.get_node(ISD::ExtractSubvector, result, &[*operand, index])
                            }
                        };
                    }
                    let mapped: Vec<i32> = mask
                        .iter()
                        .map(|&lane| match lane {
                            lane if lane < 0 => lane,
                            lane if lane as usize >= sources => {
                                lane - sources as i32 - start[1].unwrap_or(0) as i32 + lanes as i32
                            }
                            lane => lane - start[0].unwrap_or(0) as i32,
                        })
                        .collect();
                    break 'shuffled self.dag.get_vector_shuffle(result, inputs[0], inputs[1], &mapped);
                }
            }
            // Neither concatenation nor subvectors: a lane at a time.
            let lane_vt = result.element();
            let mut operands = Vec::with_capacity(lanes);
            for &lane in mask {
                operands.push(if lane < 0 {
                    self.dag.get_undef(lane_vt)
                } else {
                    let (from, lane) = if lane as usize >= sources {
                        (second, lane as usize - sources)
                    } else {
                        (first, lane as usize)
                    };
                    let index = self.dag.get_constant(lane as u128, self.target.dag.pointer);
                    self.dag.get_node(ISD::ExtractElement, lane_vt, &[from, index])
                });
            }
            self.dag.get_build_vector(result, &operands)
        };
        self.set_value(instruction.result.expect("a shufflevector has a result"), node);
        Ok(())
    }

    fn visit_select(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
    ) -> Result<(), Refused> {
        if self.is_aggregate(instruction.ty) {
            return self.visit_aggregate_select(instruction);
        }
        let cond = self.get_value(instruction.operands[0])?;
        let then = self.get_value(instruction.operands[1])?;
        let other = self.get_value(instruction.operands[2])?;
        let vt = self.dag.value_type(then);
        // `visitSelect`: a vector condition picks lane by lane.
        let opcode = if self.dag.value_type(cond).is_vector() { ISD::VSelect } else { ISD::Select };
        let node = self.dag.get_node(opcode, vt, &[cond, then, other]);
        self.set_value(instruction.result.expect("a select has a result"), node);
        Ok(())
    }

    /// `Value::getPointerAlignment` of a global the DAG is about to address,
    /// for `InferPtrAlign`.
    fn note_global_alignment(
        &mut self,
        id: llrm_mir::context::ConstantId,
        symbol: u32,
    ) {
        let query = llrm_mir::valuetracking::Query {
            globals: &self.module.globals,
            ..llrm_mir::valuetracking::Query::bare(&self.module.context, self.function, self.layout)
        };
        let align = llrm_mir::valuetracking::known::pointer_alignment(&query, Operand::Constant(id));
        self.dag.global_alignments.insert(symbol, align);
    }

    fn mem_info(
        &self,
        ty: TypeId,
        align: Option<u64>,
        volatile: bool,
        pointer: Operand,
    ) -> Result<MemInfo, Refused> {
        let mem_vt = self.type_of(ty)?;
        let align = align.unwrap_or_else(|| self.layout.align(&self.module.context.types, ty)) as u32;
        let base = match pointer {
            Operand::Constant(id) => match self.module.context.get(id).kind {
                ConstantKind::Global(global) => MemBase::Global(global.0),
                _ => MemBase::Unknown,
            },
            Operand::Value(value) => {
                self.info.static_allocas.get(&value).map_or(MemBase::Unknown, |index| MemBase::Stack(*index))
            }
            Operand::Block(_) => MemBase::Unknown,
        };
        // a far access goes through the offset half after `LES`, so `ES`
        // (llrm's own space 259); the pin's 256..258 are `gs`, `fs`, `ss`
        // A near pointer into the stack segment, where it is not the data
        // segment's space, is read through `SS`.
        let roles = self.arch.roles();
        let space =
            match self.function.operand_type(&self.module.context, pointer).map(|ty| self.module.context.types.get(ty))
            {
                Some(Type::Pointer(_)) if self.operand_type(pointer)? == MVT::Far.into() => 259,
                Some(Type::Pointer(space)) if (256..259).contains(space) => *space,
                Some(Type::Pointer(space)) if *space == roles.stack && roles.stack != roles.near => 258,
                // A local's address where SS need not be DS.
                Some(Type::Pointer(space))
                    if *space == roles.near
                        && super::stack_address::apart(self.function, &roles)
                        && super::stack_address::in_stack(self.module, self.function, self.layout, pointer) =>
                {
                    258
                }
                _ => 0,
            };
        Ok(MemInfo { mem_vt, align, volatile, base, ext: None, space, ordering: None })
    }

    /// `MachinePointerInfo::V` and the `!tbaa` tag, for a target whose
    /// `useAA` is true: where the access has no better base.
    fn with_location(
        &mut self,
        info: MemInfo,
        inst: llrm_mir::module::InstId,
        pointer: Operand,
    ) -> MemInfo {
        // A global is recorded too: the pin's pointer info always carries `V`,
        // and alias analysis needs it to compare a global with a pointer
        // computed from another.
        if !self.dag.config().use_aa || !matches!(info.base, MemBase::Unknown | MemBase::Global(_)) {
            return info;
        }
        let location = super::dag::MemLocation {
            pointer,
            tbaa: llrm_mir::alias::tag(self.function, inst),
            bytes: info.mem_vt.size_in_bits().div_ceil(8),
        };
        self.dag.mem_locations.push(location);
        let id = std::num::NonZeroU32::new(self.dag.mem_locations.len() as u32).expect("one location pushed");
        MemInfo { base: MemBase::Value(id), ..info }
    }

    fn visit_load(
        &mut self,
        inst: llrm_mir::module::InstId,
        instruction: &llrm_mir::module::Instruction,
        align: Option<u64>,
        volatile: bool,
    ) -> Result<(), Refused> {
        if self.is_aggregate(instruction.ty) {
            return self.visit_aggregate_load(instruction, align, volatile);
        }
        let ptr = self.get_value(instruction.operands[0])?;
        let info = self.mem_info(instruction.ty, align, volatile, instruction.operands[0])?;
        let info = self.with_location(info, inst, instruction.operands[0]);
        // `DAG.getRoot()`, not the builder's: a non-volatile load leaves the
        // pending loads alone
        let root = if volatile { self.root() } else { self.dag.get_root() };
        let address = self.dag.get_object_ptr_offset(ptr, 0);
        let load = self.dag.get_load(info.mem_vt, root, address, info);
        if crate::backend::isel::reads_invariant_memory(self.module, self.function, self.layout, inst) {
            self.dag.invariant_loads.insert(load.node);
        }
        // `!range` on an integer load: one range's common high bits
        // (`computeKnownBitsFromRangeMetadata`)
        if let Some((_, node)) = instruction.metadata.iter().find(|(kind, _)| kind == "range")
            && let Some(node) = self.module.metadata.get(node.0 as usize)
            && node.operands.len() == 2
            && let llrm_mir::types::Type::Int(width) = self.module.context.types.get(instruction.ty)
            && let Some(range) =
                llrm_mir::lazyvalueinfo::constant_range_from_metadata(&self.module.context, node, *width)
        {
            let known = range.to_known_bits();
            self.dag.load_ranges.insert(load.node, (known.zero, known.one));
        }
        let chain = SDValue { node: load.node, res: 1 };
        let token = self.dag.get_token_factor(&[chain]);
        if volatile {
            self.dag.set_root(token);
        } else {
            self.pending_loads.push(token);
        }
        self.set_value(instruction.result.expect("a load has a result"), load);
        Ok(())
    }

    fn visit_store(
        &mut self,
        inst: llrm_mir::module::InstId,
        instruction: &llrm_mir::module::Instruction,
        align: Option<u64>,
        volatile: bool,
    ) -> Result<(), Refused> {
        if self
            .function
            .operand_type(&self.module.context, instruction.operands[0])
            .is_some_and(|ty| self.is_aggregate(ty))
        {
            return self.visit_aggregate_store(instruction, align, volatile);
        }
        let value_type = self
            .function
            .operand_type(&self.module.context, instruction.operands[0])
            .ok_or(Refused("block operand"))?;
        let src = self.get_value(instruction.operands[0])?;
        let ptr = self.get_value(instruction.operands[1])?;
        let info = self.mem_info(value_type, align, volatile, instruction.operands[1])?;
        let info = self.with_location(info, inst, instruction.operands[1]);
        let root = if volatile { self.root() } else { self.memory_root() };
        let address = self.dag.get_object_ptr_offset(ptr, 0);
        let store = self.dag.get_store(root, src, address, info);
        let node = self.dag.get_token_factor(&[store]);
        self.dag.set_root(node);
        Ok(())
    }

    /// `visitGetElementPtr`.
    fn visit_gep(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
        source: TypeId,
    ) -> Result<(), Refused> {
        use llrm_mir::opcode::Flags;
        let base = self.get_value(instruction.operands[0])?;
        let nuw = instruction.flags.contains(Flags::NUW);
        let inbounds = instruction.flags.contains(Flags::INBOUNDS);
        let nusw = instruction.flags.contains(Flags::NUSW) || inbounds;
        let n = if self.dag.value_type(base) == MVT::Far.into() {
            self.far_gep(instruction.operands[0], base, source, nuw, nusw, inbounds, &instruction.operands[1..])?
        } else {
            self.gep_value(base, source, nuw, nusw, inbounds, &instruction.operands[1..])?
        };
        self.set_value(instruction.result.expect("a gep has a result"), n);
        Ok(())
    }

    /// A GEP on a two-word pointer. A far one wraps in its offset word and
    /// keeps the selector; a huge one (a displacement that carries) is the
    /// whole byte displacement added by `HUGE_ADD`, whose stride the
    /// legalizer knows.
    fn far_gep(
        &mut self,
        pointer: Operand,
        base: SDValue,
        source: TypeId,
        nuw: bool,
        nusw: bool,
        inbounds: bool,
        indices: &[Operand],
    ) -> Result<SDValue, Refused> {
        let ty = self.function.operand_type(&self.module.context, pointer).ok_or(Refused("block operand"))?;
        let llrm_mir::types::Type::Pointer(space) = self.module.context.types.get(ty) else {
            return Err(Refused("far gep on a non-pointer"));
        };
        let pointer_vt = self.target.dag.pointer;
        if self.layout.carries(*space) {
            let zero = self.dag.get_constant(0, EVT::I32);
            let delta = self.gep_value(zero, source, nuw, nusw, inbounds, indices)?;
            return Ok(self.dag.get_node(
                LoweringNodes::need(self.target.dag.nodes.huge_add, "huge pointer add")?,
                MVT::Far.into(),
                &[base, delta],
            ));
        }
        let [offset, selector] = self.split_value(base, pointer_vt);
        let moved = self.gep_value(offset, source, nuw, nusw, inbounds, indices)?;
        Ok(self.dag.get_node_flags(
            ISD::BuildPair,
            MVT::Far.into(),
            &[moved, selector],
            super::dag::SDNodeFlags::PAIR_FAR,
        ))
    }

    /// `visitGetElementPtr`'s walk over the indices, for an instruction or a
    /// constant expression.
    fn gep_value(
        &mut self,
        base: SDValue,
        source: TypeId,
        nuw: bool,
        nusw: bool,
        inbounds: bool,
        indices: &[Operand],
    ) -> Result<SDValue, Refused> {
        let types = &self.module.context.types;
        let mut n = base;
        let ptr_vt = self.dag.value_type(n);
        let index_bits = ptr_vt.size_in_bits();
        let mut current = source;
        for (at, index) in indices.iter().enumerate() {
            let constant = match index {
                Operand::Constant(id) => match self.module.context.get(*id).kind {
                    ConstantKind::Int(bits) => Some(bits),
                    ConstantKind::Null | ConstantKind::Zero => Some(0),
                    _ => None,
                },
                _ => None,
            };
            let element = if at == 0 {
                self.layout.alloc_size(types, current)
            } else if let Type::Array { element, .. } | Type::Vector { element, .. } = types.get(current) {
                current = *element;
                self.layout.alloc_size(types, current)
            } else {
                let field = constant.ok_or(Refused("variable struct index"))? as usize;
                let offset = self.layout.struct_layout(types, current).1[field];
                current = types.member(current, field as u64).ok_or(Refused("bad struct field"))?;
                if field != 0 {
                    let flags = SDNodeFlags::default().with(SDNodeFlags::NO_UNSIGNED_WRAP, nuw || nusw);
                    let flags = flags.with(SDNodeFlags::IN_BOUNDS, inbounds);
                    let offset = self.dag.get_constant(u128::from(offset), ptr_vt);
                    n = self.dag.get_mem_base_plus_offset(n, offset, flags);
                }
                continue;
            };
            if constant == Some(0) {
                continue;
            }
            if let Some(bits) = constant {
                let idx_ty = self.index_operand_width(*index)?;
                let signed = ((bits << (128 - idx_ty)) as i128) >> (128 - idx_ty);
                let offs = (signed as u128).wrapping_mul(u128::from(element)) & mask(index_bits);
                let non_negative = offs >> (index_bits - 1) == 0;
                let flags = SDNodeFlags::default()
                    .with(SDNodeFlags::NO_UNSIGNED_WRAP, nuw || (non_negative && nusw))
                    .with(SDNodeFlags::IN_BOUNDS, inbounds);
                let offs = self.dag.get_constant(offs, ptr_vt);
                n = self.dag.get_mem_base_plus_offset(n, offs, flags);
                continue;
            }
            let idx = self.get_value(*index)?;
            let mut idx = self.dag.get_sext_or_trunc(idx, ptr_vt);
            let scale_flags =
                SDNodeFlags::default().with(SDNodeFlags::NO_SIGNED_WRAP, nusw).with(SDNodeFlags::NO_UNSIGNED_WRAP, nuw);
            if element != 1 {
                if element.is_power_of_two() {
                    let amount = self
                        .dag
                        .get_constant(u128::from(element.trailing_zeros()), self.target.shift_amount_for(ptr_vt));
                    idx = self.dag.get_node_flags(ISD::Shl, ptr_vt, &[idx, amount], scale_flags);
                } else {
                    let scale = self.dag.get_constant(u128::from(element), ptr_vt);
                    idx = self.dag.get_node_flags(ISD::Mul, ptr_vt, &[idx, scale], scale_flags);
                }
            }
            let add_flags =
                SDNodeFlags::default().with(SDNodeFlags::NO_UNSIGNED_WRAP, nuw).with(SDNodeFlags::IN_BOUNDS, inbounds);
            n = self.dag.get_mem_base_plus_offset(n, idx, add_flags);
        }
        Ok(n)
    }

    fn index_operand_width(
        &self,
        operand: Operand,
    ) -> Result<u32, Refused> {
        Ok(self.operand_type(operand)?.size_in_bits())
    }

    /// `visitUncondBr` and `visitCondBr` (through `visitSwitchCase`), with
    /// `FindMergedConditions` (`mergedcond.rs`).
    fn visit_br(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
    ) -> Result<(), Refused> {
        let next = self.next_block();
        let block_of = |operand: Operand| match operand {
            Operand::Block(block) => block,
            _ => unreachable!("a branch target is a block"),
        };
        if instruction.operands.len() == 1 {
            let target = block_of(instruction.operands[0]);
            if Some(target) != next {
                let root = self.control_root();
                let dest = self.dag.get_basic_block(target.0);
                let node = self.dag.get_node(ISD::Br, EVT::OTHER, &[root, dest]);
                self.dag.set_root(node);
            }
            return Ok(());
        }
        let (on_true, on_false) = (block_of(instruction.operands[1]), block_of(instruction.operands[2]));
        if self.visit_merged_branch(instruction, on_true, on_false)? {
            return Ok(());
        }
        let mut cond = self.get_value(instruction.operands[0])?;
        let (true_prob, false_prob) =
            (self.edge_probability(self.block, on_true), self.edge_probability(self.block, on_false));
        self.add_successor_with_prob(self.block, on_true, true_prob);
        self.add_successor_with_prob(self.block, on_false, false_prob);
        let (mut on_true, mut on_false) = (on_true, on_false);
        if Some(on_true) == next {
            std::mem::swap(&mut on_true, &mut on_false);
            let one = self.dag.get_constant(1, self.dag.value_type(cond));
            cond = self.dag.get_node(ISD::Xor, self.dag.value_type(cond), &[cond, one]);
        }
        let root = self.control_root();
        let dest = self.dag.get_basic_block(on_true.0);
        let brcond = self.dag.get_node(ISD::BrCond, EVT::OTHER, &[root, cond, dest]);
        let fall = self.dag.get_basic_block(on_false.0);
        let node = self.dag.get_node(ISD::Br, EVT::OTHER, &[brcond, fall]);
        self.dag.set_root(node);
        Ok(())
    }

    /// `visitIndirectBr`: `BRIND` of the address, the listed blocks being
    /// the successors.
    fn visit_indirect_br(
        &mut self,
        instruction: &llrm_mir::module::Instruction,
    ) -> Result<(), Refused> {
        let address = self.get_value(instruction.operands[0])?;
        let targets: Vec<BlockId> = instruction.operands[1..]
            .iter()
            .map(|operand| match operand {
                Operand::Block(block) => *block,
                _ => unreachable!("an indirectbr destination is a block"),
            })
            .collect();
        for &target in &targets {
            let probability = self.edge_probability(self.block, target);
            self.add_successor_with_prob(self.block, target, probability);
        }
        self.info.indirect_targets.push((self.block, targets));
        let root = self.control_root();
        let node = self.dag.get_node(ISD::BrInd, EVT::OTHER, &[root, address]);
        self.dag.set_root(node);
        Ok(())
    }

    /// `getEdgeProbability(Src, Dst)` of the IR's `BranchProbabilityInfo`.
    fn edge_probability(
        &mut self,
        from: BlockId,
        to: BlockId,
    ) -> super::switchcg::BranchProbability {
        let bpi = self
            .info
            .bpi
            .get_or_insert_with(
                || llrm_analysis::bpi::BranchProbabilityInfo::of(
                    llrm_analysis::bpi::Module {
                        context: &self.module.context,
                        declarations: &self.module.globals,
                        metadata: &self.module.metadata,
                        layout: self.layout,
                    },
                    self.function,
                ),
            );
        super::switchcg::BranchProbability(bpi.get_edge_probability_to(self.function, from, to).get_numerator())
    }

    /// `addSuccessorWithProb`: the edge `from` to `to` of the machine CFG.
    fn add_successor_with_prob(
        &mut self,
        from: BlockId,
        to: BlockId,
        probability: super::switchcg::BranchProbability,
    ) {
        self.info.edge_probs.push((from, to, probability.0));
    }

    fn next_block(&self) -> Option<BlockId> {
        let at = self.order.iter().position(|block| *block == self.block)?;
        self.order.get(at + 1).copied()
    }

    /// `HandlePHINodesInSuccessorBlocks`: the incoming value of each phi of
    /// each successor copied to a register, once per successor.
    fn handle_phi_nodes_in_successor_blocks(&mut self) -> Result<(), Refused> {
        let successors: Vec<BlockId> = self.function.successors(self.block).iter().copied().collect();
        for successor in successors {
            let phis: Vec<InstId> = self
                .function
                .iter_block(successor)
                .take_while(|inst| self.function.instruction(*inst).opcode == Opcode::Phi)
                .collect();
            for phi in phis {
                let instruction = self.function.instruction(phi).clone();
                let result = instruction.result.expect("a phi has a result");
                if self.function.users(result).is_empty() {
                    continue;
                }
                let incoming = instruction
                    .operands
                    .chunks(2)
                    .find(|pair| pair[1] == Operand::Block(self.block))
                    .map(|pair| pair[0])
                    .ok_or(Refused("phi without an input from a predecessor"))?;
                let reg = match incoming {
                    Operand::Constant(constant) => match self.constants_out.get(&constant) {
                        Some(reg) => *reg,
                        None => {
                            let reg = self.info.new_reg();
                            self.constants_out.insert(constant, reg);
                            let extend = match self.module.context.get(constant).kind {
                                ConstantKind::Int(_) => ISD::ZeroExtend,
                                _ => ISD::AnyExtend,
                            };
                            self.copy_value_to_register(incoming, reg, extend)?;
                            reg
                        }
                    },
                    Operand::Value(value) => match self.info.value_regs.get(&value) {
                        Some(reg) => *reg,
                        None => {
                            let reg = self.info.new_reg();
                            self.copy_value_to_register(incoming, reg, ISD::AnyExtend)?;
                            reg
                        }
                    },
                    Operand::Block(_) => return Err(Refused("block as a phi input")),
                };
                let parts = if self.is_aggregate(instruction.ty) {
                    self.aggregate_registers(instruction.ty)?.iter().map(|(_, parts)| parts).sum()
                } else {
                    let phi_type = self.type_of(instruction.ty)?;
                    self.register_parts(phi_type)?.1
                };
                for reg in self.info.part_regs(reg, parts) {
                    self.phi_updates.push((result, reg));
                }
            }
        }
        self.constants_out.clear();
        Ok(())
    }
}

/// The x87 extended encoding (sign, 15-bit exponent, explicit-integer 64-bit
/// mantissa) of the IEEE double with these bits.
pub(super) fn f80_from_double_bits(bits: u64) -> u128 {
    let sign = u128::from(bits >> 63) << 79;
    let exponent = ((bits >> 52) & 0x7FF) as i32;
    let fraction = bits & ((1 << 52) - 1);
    let (exponent, mantissa) = match (exponent, fraction) {
        (0, 0) => return sign,
        // infinity and NaN keep their payload below the integer bit
        (0x7FF, _) => (0x7FFF, 1u64 << 63 | fraction << 11),
        // a double denormal is a normal extended number
        (0, _) => {
            let top = 63 - fraction.leading_zeros() as i32;
            (16383 + top - 1074, fraction << (63 - top))
        }
        _ => (exponent - 1023 + 16383, 1u64 << 63 | fraction << 11),
    };
    sign | (exponent as u128) << 64 | u128::from(mantissa)
}

#[cfg(test)]
mod pointer_width_tests {
    use super::*;

    /// The legal integer widths follow the pointer: a 16-bit pointer still has
    /// `i32` in registers, a 64-bit one adds `i64`.
    #[test]
    fn test_legal_ints_follow_the_pointer_width() {
        let widths = |bits| BuilderTarget::for_pointer_bits(bits).legal_ints;
        assert_eq!(widths(16), [8, 16, 32]);
        assert_eq!(widths(32), [8, 16, 32]);
        assert_eq!(widths(64), [8, 16, 32, 64]);
    }
}

#[cfg(test)]
mod fresh_dag_tests {
    use super::super::function_lowering::FunctionLoweringInfo;
    use super::{BuilderTarget, fresh_dag};

    /// Each block's DAG parsed the module's datalayout again: 842 parses for
    /// the 181 functions one large module's -Os compile selects.
    #[test]
    fn the_blocks_of_a_function_share_one_parse_of_the_datalayout() {
        let text = "target datalayout = \"e-p:32:32-i64:32-n8:16:32\"\ndefine void @f() {\nb0:\n  br label %b1\nb1:\n  ret void\n}\n";
        let module = llrm_mir::parse::module(text).expect("parses");
        let (_, _, function) = module.functions().next().expect("f");
        let mut info = FunctionLoweringInfo::new(function);
        let before = llrm_mir::datalayout::parses();
        let layouts: Vec<_> = function
            .layout()
            .iter()
            .map(|&block| {
                fresh_dag(&module, function, &BuilderTarget::for_pointer_bits(32), &mut info, block, None)
                    .abi_layout
                    .expect("a datalayout")
            })
            .collect();
        assert_eq!(layouts.len(), 2);
        assert_eq!(llrm_mir::datalayout::parses() - before, 1);
    }
}

#[cfg(test)]
mod f80_tests {
    use llrm_lir::registers::RegId;
    use llrm_mir::datalayout::DataLayout;

    use super::super::dag::NodeData;
    use super::super::dag::{SDValue, SelectionDAG};
    use super::super::function_lowering::FunctionLoweringInfo;
    use super::super::isd::ISD;
    use super::super::mvt::EVT;
    use super::super::mvt::MVT;
    use super::super::target_calling::{FixedObject, In, LiveIn, Out, TargetCalling};
    use super::LoweringNodes;
    use super::{BuilderTarget, TargetNodes, build_block, f80_from_double_bits};

    /// A long double constant in a block is the x87 encoding in the DAG, for
    /// the pool and for `fldz`/`fld1`.
    #[test]
    fn a_long_double_constant_is_built_in_the_extended_encoding() {
        let text = "target datalayout = \"e-p:32:32-i64:32-f80:32-n8:16:32\"\ndefine void @f(ptr %p) {\n  store x86_fp80 3.5, ptr %p\n  ret void\n}\n";
        let module = llrm_mir::parse::module(text).expect("parses");
        let layout = DataLayout::parse(module.datalayout.as_deref().unwrap()).unwrap();
        let (id, _, function) = module.functions().find(|(_, _, function)| !function.is_declaration()).expect("f");
        let convention =
            crate::backend::isel::convention(&module, &layout, id, &llrm_x86_m32::M32).expect("a convention");
        let mut info = FunctionLoweringInfo::new(function);
        let dag = build_block(
            &module,
            function,
            &layout,
            &BuilderTarget::for_pointer_bits(32),
            &llrm_x86_m32::M32,
            &convention,
            &mut info,
            function.entry().unwrap(),
        )
        .unwrap_or_else(|why| panic!("{}", why.0))
        .dag;
        let bits: Vec<u128> = dag
            .nodes()
            .iter()
            .filter(|node| node.opcode == ISD::ConstantFP && node.values[0] == MVT::F80.into())
            .filter_map(|node| match node.data {
                NodeData::ConstFp { bits } => Some(bits),
                _ => None,
            })
            .collect();
        assert_eq!(bits, [0x4000_E000_0000_0000_0000]);
    }

    /// `long double a = 1.0l; b = 3.5l; c = -2.25l;` stored the double's bits
    /// as the extended encoding, so the pool held garbage and the program
    /// printed 0 for 126 (long_double_constant_store.c).
    #[test]
    fn a_double_is_re_encoded_as_x87_extended() {
        for (value, extended) in [
            (1.0f64, 0x3FFF_8000_0000_0000_0000u128),
            (3.5, 0x4000_E000_0000_0000_0000),
            (-2.25, 0xC000_9000_0000_0000_0000),
            (0.0, 0),
            (-0.0, 1 << 79),
            (0.5, 0x3FFE_8000_0000_0000_0000),
            (f64::INFINITY, 0x7FFF_8000_0000_0000_0000),
            (f64::MIN_POSITIVE / 2.0, 0x3C00_8000_0000_0000_0000),
        ] {
            assert_eq!(f80_from_double_bits(value.to_bits()), extended, "{value}");
        }
    }

    /// A target of 8-bit registers, which records what the builder hands it.
    #[derive(Debug, Default)]
    struct Bytes {
        outs: std::sync::Mutex<Vec<(usize, usize)>>,
        ins: std::sync::Mutex<Vec<EVT>>,
        /// The most result parts it returns in registers; none set, any.
        result_parts: usize,
    }

    impl TargetCalling for Bytes {
        fn can_lower_return(
            &self,
            parts: &[(EVT, bool)],
        ) -> bool {
            self.result_parts == 0 || parts.len() <= self.result_parts
        }

        fn lower_call(
            &self,
            dag: &mut SelectionDAG,
            chain: SDValue,
            callee: SDValue,
            outs: &[Out],
            ins: &[In],
        ) -> (SDValue, Vec<SDValue>) {
            self.outs
                .lock()
                .unwrap()
                .push((outs.len(), outs.iter().filter(|o| dag.value_type(o.value) == EVT::I8).count()));
            *self.ins.lock().unwrap() = ins.iter().map(|one| one.vt).collect();
            let call = dag.get_node_multi(
                LoweringNodes::installed().call.unwrap(),
                &[EVT::OTHER, EVT::GLUE],
                &[chain, callee],
            );
            let values = ins.iter().map(|one| dag.get_constant(0, one.vt)).collect();
            (SDValue { node: call.node, res: 0 }, values)
        }

        fn lower_formal_arguments(
            &self,
            dag: &mut SelectionDAG,
            chain: SDValue,
            ins: &[In],
            _fixed: FixedObject,
            live_in: LiveIn,
        ) -> Vec<SDValue> {
            ins.iter().map(|one| dag.get_copy_from_reg(chain, live_in(RegId::AL), one.vt)).collect()
        }

        fn lower_return(
            &self,
            dag: &mut SelectionDAG,
            chain: SDValue,
            outs: &[Out],
        ) -> SDValue {
            self.outs
                .lock()
                .unwrap()
                .push((outs.len(), outs.iter().filter(|o| dag.value_type(o.value) == EVT::I8).count()));
            dag.get_node(LoweringNodes::installed().ret.unwrap(), EVT::OTHER, &[chain])
        }
    }

    fn built_with_bytes(
        body: &str,
        stub: &'static Bytes,
    ) {
        let text = format!("target datalayout = \"e-p:32:32-n8:16:32\"\n{body}");
        let module = llrm_mir::parse::module(&text).expect("parses");
        let layout = DataLayout::parse(module.datalayout.as_deref().unwrap()).unwrap();
        let (id, _, function) = module.functions().find(|(_, _, function)| !function.is_declaration()).expect("f");
        let convention =
            crate::backend::isel::convention(&module, &layout, id, &llrm_x86_m32::M32).expect("a convention");
        let mut info = FunctionLoweringInfo::new(function);
        let target = BuilderTarget {
            legal_ints: vec![8],
            soft_float: false,
            target_nodes: Some(TargetNodes {
                call: LoweringNodes::installed().call.unwrap(),
                ret: LoweringNodes::installed().ret.unwrap(),
                stack_pointer: "esp",
                big_endian: false,
                calling: Some(stub),
            }),
            ..BuilderTarget::for_pointer_bits(32)
        };
        build_block(
            &module,
            function,
            &layout,
            &target,
            &llrm_x86_m32::M32,
            &convention,
            &mut info,
            function.entry().unwrap(),
        )
        .unwrap_or_else(|why| panic!("{}", why.0));
    }

    /// An `i32` returned on a target whose registers are 8 bits went to the
    /// builder's `parts_in`, which splits in two and refused ("integer wider
    /// than two registers"). The hook gets four `i8` parts, and so a formal
    /// `i32` is four live-in registers.
    #[test]
    fn an_i32_return_on_a_byte_register_target_is_four_parts() {
        let stub: &'static Bytes = Box::leak(Box::default());
        built_with_bytes("define i32 @f(i32 %a) {\n  ret i32 %a\n}", stub);
        assert_eq!(*stub.outs.lock().unwrap(), [(4, 4)]);
    }

    /// A result of more parts than the target returns in registers went to
    /// the hook as parts it could not place: the build stopped at "a result
    /// the convention has no registers for". It is returned through a hidden
    /// pointer, the first argument (`CanLowerReturn` false): the callee stores
    /// it, the caller reads it from a stack slot.
    #[test]
    fn a_result_the_target_cannot_return_in_registers_goes_through_a_hidden_pointer() {
        let stub: &'static Bytes = Box::leak(Box::new(Bytes { result_parts: 2, ..Bytes::default() }));
        built_with_bytes("define i32 @f(i32 %a) {\n  ret i32 %a\n}", stub);
        assert_eq!(*stub.outs.lock().unwrap(), [(0, 0)], "nothing returned in registers");
        let stub: &'static Bytes = Box::leak(Box::new(Bytes { result_parts: 2, ..Bytes::default() }));
        built_with_bytes(
            "declare i32 @g(i8)\ndefine i32 @f(i8 %a) {\n  %r = call i32 @g(i8 %a)\n  ret i32 %r\n}",
            stub,
        );
        // the hidden pointer is four byte parts, then the byte argument: five
        // bytes
        assert_eq!(stub.outs.lock().unwrap()[0], (5, 5));
        assert!(stub.ins.lock().unwrap().is_empty(), "the call has no register result");
    }

    /// Two byte arguments were both named for the one register x86 gives by
    /// root and size (`rc2` twice on 6502). The builder hands the target the
    /// parts and the result type, and names no register.
    #[test]
    fn a_call_hands_the_target_its_argument_and_result_parts() {
        let stub: &'static Bytes = Box::leak(Box::default());
        built_with_bytes(
            "declare i32 @g(i8, i8)\ndefine i32 @f(i8 %a, i8 %b) {\n  %r = call i32 @g(i8 %a, i8 %b)\n  ret i32 %r\n}",
            stub,
        );
        assert_eq!(*stub.outs.lock().unwrap(), [(2, 2), (4, 4)]);
        assert_eq!(*stub.ins.lock().unwrap(), [EVT::I8; 4]);
    }

    /// A target that records the result parts the builder asks it to place.
    #[derive(Debug, Default)]
    struct Results {
        calls: std::sync::Mutex<usize>,
        results: std::sync::Mutex<Vec<EVT>>,
    }

    impl TargetCalling for Results {
        fn lower_call(
            &self,
            dag: &mut SelectionDAG,
            chain: SDValue,
            callee: SDValue,
            _outs: &[Out],
            ins: &[In],
        ) -> (SDValue, Vec<SDValue>) {
            *self.calls.lock().unwrap() += 1;
            *self.results.lock().unwrap() = ins.iter().map(|one| one.vt).collect();
            let call = dag.get_node_multi(
                LoweringNodes::installed().call.unwrap(),
                &[EVT::OTHER, EVT::GLUE],
                &[chain, callee],
            );
            let values = ins.iter().map(|one| dag.get_constant(0, one.vt)).collect();
            (SDValue { node: call.node, res: 0 }, values)
        }

        fn lower_formal_arguments(
            &self,
            dag: &mut SelectionDAG,
            chain: SDValue,
            ins: &[In],
            _fixed: FixedObject,
            live_in: LiveIn,
        ) -> Vec<SDValue> {
            ins.iter().map(|one| dag.get_copy_from_reg(chain, live_in(RegId::AL), one.vt)).collect()
        }

        fn lower_return(
            &self,
            dag: &mut SelectionDAG,
            chain: SDValue,
            _outs: &[Out],
        ) -> SDValue {
            dag.get_node(LoweringNodes::installed().ret.unwrap(), EVT::OTHER, &[chain])
        }
    }

    fn built_with_results(
        body: &str,
        stub: &'static Results,
    ) {
        let text = format!("target datalayout = \"e-p:32:32-n8:16:32\"\n{body}");
        let module = llrm_mir::parse::module(&text).expect("parses");
        let layout = DataLayout::parse(module.datalayout.as_deref().unwrap()).unwrap();
        let (id, _, function) = module.functions().find(|(_, _, function)| !function.is_declaration()).expect("f");
        let convention =
            crate::backend::isel::convention(&module, &layout, id, &llrm_x86_m32::M32).expect("a convention");
        let mut info = FunctionLoweringInfo::new(function);
        let target = BuilderTarget {
            legal_ints: vec![8],
            soft_float: false,
            target_nodes: Some(TargetNodes {
                call: LoweringNodes::installed().call.unwrap(),
                ret: LoweringNodes::installed().ret.unwrap(),
                stack_pointer: "esp",
                big_endian: false,
                calling: Some(stub),
            }),
            ..BuilderTarget::for_pointer_bits(32)
        };
        build_block(
            &module,
            function,
            &layout,
            &target,
            &llrm_x86_m32::M32,
            &convention,
            &mut info,
            function.entry().unwrap(),
        )
        .unwrap_or_else(|why| panic!("{}", why.0));
    }

    /// A call returning `{ i8, i8 }` was refused ("an aggregate result with a
    /// target's calling hook"); the hook is asked for each leaf's parts.
    #[test]
    fn a_struct_result_is_answered_leaf_by_leaf() {
        let stub: &'static Results = Box::leak(Box::default());
        built_with_results(
            "declare { i8, i8 } @g(i8)\ndefine i8 @f(i8 %a) {\n  %r = call { i8, i8 } @g(i8 %a)\n  %v = extractvalue { i8, i8 } %r, 1\n  ret i8 %v\n}",
            stub,
        );
        assert_eq!(*stub.results.lock().unwrap(), [EVT::I8, EVT::I8]);
    }
    /// A target that takes a call in tail position as its own node, or answers
    /// none.
    #[derive(Debug, Default)]
    struct Tails {
        takes: bool,
        calls: std::sync::Mutex<usize>,
        tails: std::sync::Mutex<usize>,
        results: std::sync::Mutex<Vec<EVT>>,
    }

    impl TargetCalling for Tails {
        fn lower_call(
            &self,
            dag: &mut SelectionDAG,
            chain: SDValue,
            callee: SDValue,
            _outs: &[Out],
            ins: &[In],
        ) -> (SDValue, Vec<SDValue>) {
            *self.calls.lock().unwrap() += 1;
            *self.results.lock().unwrap() = ins.iter().map(|one| one.vt).collect();
            let call = dag.get_node_multi(
                LoweringNodes::installed().call.unwrap(),
                &[EVT::OTHER, EVT::GLUE],
                &[chain, callee],
            );
            let values = ins.iter().map(|one| dag.get_constant(0, one.vt)).collect();
            (SDValue { node: call.node, res: 0 }, values)
        }

        fn lower_tail_call(
            &self,
            dag: &mut SelectionDAG,
            chain: SDValue,
            callee: SDValue,
            _outs: &[Out],
        ) -> Option<SDValue> {
            self.takes.then(|| {
                *self.tails.lock().unwrap() += 1;
                dag.get_node(LoweringNodes::installed().ret.unwrap(), EVT::OTHER, &[chain, callee])
            })
        }

        fn lower_formal_arguments(
            &self,
            dag: &mut SelectionDAG,
            chain: SDValue,
            ins: &[In],
            _fixed: FixedObject,
            live_in: LiveIn,
        ) -> Vec<SDValue> {
            ins.iter().map(|one| dag.get_copy_from_reg(chain, live_in(RegId::AL), one.vt)).collect()
        }

        fn lower_return(
            &self,
            dag: &mut SelectionDAG,
            chain: SDValue,
            _outs: &[Out],
        ) -> SDValue {
            dag.get_node(LoweringNodes::installed().ret.unwrap(), EVT::OTHER, &[chain])
        }
    }

    fn built_with_tails(
        body: &str,
        stub: &'static Tails,
    ) {
        let text = format!("target datalayout = \"e-p:32:32-n8:16:32\"\n{body}");
        let module = llrm_mir::parse::module(&text).expect("parses");
        let layout = DataLayout::parse(module.datalayout.as_deref().unwrap()).unwrap();
        let (id, _, function) = module.functions().find(|(_, _, function)| !function.is_declaration()).expect("f");
        let convention =
            crate::backend::isel::convention(&module, &layout, id, &llrm_x86_m32::M32).expect("a convention");
        let mut info = FunctionLoweringInfo::new(function);
        let target = BuilderTarget {
            legal_ints: vec![8],
            soft_float: false,
            target_nodes: Some(TargetNodes {
                call: LoweringNodes::installed().call.unwrap(),
                ret: LoweringNodes::installed().ret.unwrap(),
                stack_pointer: "esp",
                big_endian: false,
                calling: Some(stub),
            }),
            ..BuilderTarget::for_pointer_bits(32)
        };
        build_block(
            &module,
            function,
            &layout,
            &target,
            &llrm_x86_m32::M32,
            &convention,
            &mut info,
            function.entry().unwrap(),
        )
        .unwrap_or_else(|why| panic!("{}", why.0));
    }

    /// A call in tail position on a target with a calling hook was refused
    /// ("tail call ... with a target's calling hook"); the target's
    /// `lower_tail_call` now ends the block.
    #[test]
    fn a_call_in_tail_position_is_the_targets_tail_call_where_it_takes_one() {
        let stub: &'static Tails = Box::leak(Box::new(Tails { takes: true, ..Tails::default() }));
        built_with_tails(
            "declare i8 @g(i8)\ndefine i8 @f(i8 %a) {\n  %r = tail call i8 @g(i8 %a)\n  ret i8 %r\n}",
            stub,
        );
        assert_eq!((*stub.tails.lock().unwrap(), *stub.calls.lock().unwrap()), (1, 0));
    }

    #[test]
    fn a_target_that_takes_no_tail_call_gets_an_ordinary_call() {
        let stub: &'static Tails = Box::leak(Box::default());
        built_with_tails(
            "declare i8 @g(i8)\ndefine i8 @f(i8 %a) {\n  %r = tail call i8 @g(i8 %a)\n  ret i8 %r\n}",
            stub,
        );
        assert_eq!((*stub.tails.lock().unwrap(), *stub.calls.lock().unwrap()), (0, 1));
    }
}

/// Whether `direct` names a `llrm.qb.` routine.
fn is_runtime_routine(
    builder: &Builder<'_>,
    direct: Option<llrm_mir::context::GlobalId>,
) -> bool {
    direct
        .and_then(|global| builder.module.global(global).name.owned())
        .is_some_and(|name| name.starts_with(llrm_hir::mir::RUNTIME))
}

/// The assertion `signext`/`zeroext` makes of a narrow value's register.
fn extension_assert(attrs: &[llrm_mir::Attribute]) -> Option<ISD> {
    if llrm_mir::memory::has(attrs, "signext") {
        Some(ISD::AssertSext)
    } else if llrm_mir::memory::has(attrs, "zeroext") {
        Some(ISD::AssertZext)
    } else {
        None
    }
}

/// The kind of a pair of registers (DEVIATE PAIR1): a far pointer returned or
/// passed in two registers, or a dword in `dx:ax`.
fn pair_kind(
    vt: EVT,
    pointer: bool,
) -> super::dag::SDNodeFlags {
    if pointer || vt == MVT::Far.into() {
        super::dag::SDNodeFlags::PAIR_FAR
    } else {
        super::dag::SDNodeFlags::PAIR_LONG
    }
}

/// `CCBitConvertToType` of `CC_AArch64_AAPCS`: a float vector travels as the
/// integer vector of its size.
fn calling_vector_type(vt: EVT) -> EVT {
    match vt {
        EVT::Simple(MVT::V2F32) => EVT::Simple(MVT::V2I32),
        EVT::Simple(MVT::V2F64 | MVT::V4F32) => EVT::Simple(MVT::V2I64),
        _ => vt,
    }
}

/// The vector of half the lanes.
fn vector_half(vt: EVT) -> EVT {
    match vt {
        EVT::Simple(mvt) => {
            MVT::vector(mvt.element().expect("a vector"), mvt.lanes().expect("a vector") / 2).map_or(vt, EVT::Simple)
        }
        EVT::Vector(element, lanes) => EVT::Vector(element, lanes / 2),
        _ => vt,
    }
}
