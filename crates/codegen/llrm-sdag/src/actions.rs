//! What the target does with each operation on each type: the pin's
//! `TargetLoweringBase` action tables and `X86TargetLowering`'s constructor,
//! for i486 and P5.
//!
//! # How it works
//! [`TargetLowering`] holds the type half ([`TargetLoweringInfo`]) and four
//! tables: (operation, type) to [`Action`], (extending load, type, memory
//! type), (type, memory type) for truncating stores, and (condition code,
//! type). Everything starts `Legal`; `init_actions` makes the pin's
//! `initActions` defaults and `x86_32` (or `aarch64`, the scalar integer arms
//! of `AArch64TargetLowering`, with the scalar float and atomic ones) the
//! constructor's calls, in the pin's order, because a later call overwrites an
//! earlier one. `operation_action` is `getOperationAction`: an integer with no
//! simple type is `Expand`. `type_to_promote_to` is `getTypeToPromoteTo`: the
//! recorded type, else the next wider legal type that handles the operation.
//!
//! # Runs
//! Built once per target; read by LegalizeDAG (B1) and the type legalizer.
//!
//! The constructor's arms are translated where a node of [`ISD`] exists and
//! the arm applies to i486/P5 (no SSE, no CMOV before P6, no BMI, POPCNT or
//! LZCNT, x87 on, 32-bit). Not yet translated because [`ISD`] has no such
//! node: `ABDS`/`ABDU`, the `STRICT_*` family, `FSIN`/`FCOS`/`FPOW`-style
//! math, `SHL_PARTS`/`SRA_PARTS`/`SRL_PARTS`, `SETCCCARRY`,
//! atomics, `VASTART`/`VAARG`, `JumpTable`/`BlockAddress`/`GlobalTLSAddress`,
//! `LRINT`, `ADDRSPACECAST`, `INTRINSIC_*`. Each is added with the piece
//! that needs it (B1), in the position the constructor sets it. Arms for
//! SSE, AVX, MMX, vectors, `f16`/`f128` and `is64Bit` are N/A.
//!
//! SD32 (structural, no cost): the tables are keyed by [`MVT`]; `Far` has no
//! entry and is always expanded by the type legalizer, because the pin has no
//! far pointer (SD2).
//!
//! # See also
//! LLVM's `initActions`
//! ([L764](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/TargetLoweringBase.cpp#L764))
//! and `X86TargetLowering::X86TargetLowering`
//! ([L131](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L131)).

use llrm_support::hash::HashMap;

use super::isd::{CondCode, ISD};
use super::libcalls::{self, Libcall};
use super::lowering::TargetLoweringInfo;
use super::mvt::{EVT, MVT};

/// `TargetLowering::LegalizeAction`.
/// When a target's fixed-point multiply skips `expandMUL_LOHI`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MulfixMaskedHalves {
    Never,
    AtOptsize,
    Always,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Legal,
    Promote,
    Expand,
    LibCall,
    Custom,
}

/// The CPU features the translated arms test.
#[derive(Clone, Copy, Debug, Default)]
pub struct Features {
    pub cmov: bool,
    pub bmi: bool,
    pub lzcnt: bool,
    pub popcnt: bool,
    pub movbe: bool,
    pub shld_slow: bool,
    /// `hasSSE2()`: f32 and f64 live in xmm registers (m64; D64-4).
    pub sse2: bool,
    /// `hasSSE2()` with the target's `movdqu` forms: `v16i8`, `v8i16`, `v4i32`
    /// and `v2i64` have the `VR128` register class (m64).
    pub vector128: bool,
    /// `useSoftFloat()`: `f32` and `f64` have no register class; their
    /// arithmetic is a call (m16).
    pub soft_float: bool,
    /// x87 compares read the status word as a value (DEVIATE X87-STATUS): `oeq`
    /// and `une` are one masked compare of it, so the target lowers them
    /// (`Custom`) instead of expanding them.
    pub fp_status: bool,
}

/// The CPU features the AArch64 constructor's scalar arms test.
#[derive(Clone, Copy, Debug, Default)]
pub struct Aarch64Features {
    /// `hasCSSC()`: scalar `ctpop`, `cttz`, `abs`, `smax` and the like are
    /// instructions.
    pub cssc: bool,
    /// `hasLSE()`: the atomic read-modify-writes are instructions.
    pub lse: bool,
    /// `outlineAtomics()`: without LSE they call the `__aarch64_*` helpers.
    pub outline_atomics: bool,
    /// `hasLSE2()`: a 128-bit atomic load or store is one access.
    pub lse2: bool,
}

/// `ISD::LoadExtType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LoadExt {
    ExtLoad,
    SExtLoad,
    ZExtLoad,
}

const INTS: [MVT; 6] = [MVT::I1, MVT::I8, MVT::I16, MVT::I32, MVT::I64, MVT::I128];
const FLOATS: [MVT; 3] = [MVT::F32, MVT::F64, MVT::F80];
/// Every scalar float type (`MVT::fp_valuetypes`), what the pin's defaults
/// cover.
const SCALAR_FLOATS: [MVT; 4] = [MVT::F32, MVT::F64, MVT::F80, MVT::F128];

/// The constrained nodes whose result is a float.
const STRICT_FP: [ISD; 10] = [
    ISD::StrictFAdd,
    ISD::StrictFSub,
    ISD::StrictFMul,
    ISD::StrictFDiv,
    ISD::StrictFRem,
    ISD::StrictFMA,
    ISD::StrictFSqrt,
    ISD::StrictFRint,
    ISD::StrictFpExtend,
    ISD::StrictFpRound,
];
/// The constrained conversions whose other side is an integer.
const STRICT_FP_CONVERT: [ISD; 4] =
    [ISD::StrictFpToSInt, ISD::StrictFpToUInt, ISD::StrictSIntToFp, ISD::StrictUIntToFp];
const ALL: [MVT; 10] =
    [MVT::I1, MVT::I8, MVT::I16, MVT::I32, MVT::I64, MVT::I128, MVT::F32, MVT::F64, MVT::F80, MVT::Other];

/// The action maps, shared by every copy of a table until one writes.
#[derive(Clone, Default)]
struct Maps {
    operations: HashMap<(ISD, MVT), Action>,
    promoted_to: HashMap<(ISD, MVT), MVT>,
    load_ext: HashMap<(LoadExt, MVT, MVT), Action>,
    trunc_store: HashMap<(MVT, MVT), Action>,
    cond_code: HashMap<(CondCode, MVT), Action>,
    /// `getLibcallName` of the integer operations (`RTLIB::MUL_I32` and the
    /// like): the runtime routine a `LibCall` action calls. Empty unless the
    /// target fills it.
    libcall_names: HashMap<(ISD, MVT), &'static str>,
    /// The routine a function tuned for size calls where it differs from
    /// `libcall_names`'.
    size_libcall_names: HashMap<(ISD, MVT), &'static str>,
    /// The `size_libcall_names` whose routine takes a variable amount only: a
    /// constant amount keeps the inline expansion (and, below the type, the
    /// shift routine of its halves).
    size_variable_only: HashMap<(ISD, MVT), ()>,
    /// The `size_libcall_names` called only in a function tuned for size: at
    /// speed the expansion stays inline.
    size_only: HashMap<(ISD, MVT), ()>,
    /// The routine names of both libcall tables that are the C library's.
    c_library: HashMap<&'static str, ()>,
}

/// Whose symbol a libcall's routine is: the C library's, which a target
/// spells as its ABI spells C symbols, or the compiler runtime's, called as
/// named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolOrigin {
    CLibrary,
    Runtime,
}

/// A target's spelling of a C symbol.
type CSymbol = std::sync::Arc<dyn Fn(&str) -> String + Send + Sync>;

#[derive(Clone)]
pub struct TargetLowering {
    pub types: TargetLoweringInfo,
    maps: std::sync::Arc<Maps>,
    /// `addLegalFPImmediate`: the float constants an instruction makes.
    legal_fp_immediates: Vec<(MVT, u128)>,
    /// `isFPImmLegal` as a function of the value, for a target whose answer is
    /// not a short list.
    fp_imm_predicate: Option<fn(MVT, u128, bool) -> bool>,
    /// The function is optimized for size (`ForCodeSize` of `isFPImmLegal`).
    opt_for_size: bool,
    /// `ShouldShrinkFPConstant` is false for `f64`: with SSE2 `cvtss2sd` costs
    /// more than a straight `movsd`.
    keeps_f64_constants: bool,
    /// `canUseCMOV`: the target has the conditional move.
    cmov: bool,
    /// `(granule, least)`: in a function tuned for size a shift by a constant
    /// is the routine's call where the granules left after the whole moves
    /// times the bits beyond them reach `least` (each is a shift instruction
    /// per granule).
    size_shift_call: Option<(u128, u128)>,
    /// The shift routines are used as a function tuned for size uses them, in a
    /// function that is not (the unsized form the caller prices against the
    /// inline one).
    force_shift_calls: bool,
    /// An `i64` shifted by an amount known below the half width is the
    /// routine's call, not the inline expansion the pin makes (SD241): a
    /// target whose inline policy is not priced yet keeps the call.
    libcall_for_small_variable_shift: bool,
    mulfix_masked_halves: MulfixMaskedHalves,
    /// A float constant is canonically positive (gcc's `negate_expr_p`): only a
    /// negative one is cheap to negate.
    positive_fp_constants: bool,
    /// DEVIATE SOFT-UITOFP-NONNEG (owner m68k, exit 2027-01-31, measured
    /// 2026-12-01 at 522b912cf1, QB 126 modules, off minus on: 68000 +42..+52
    /// B, 68020 +22..+30 B at every level; 68020 -O1 modeled clocks off/on
    /// geomean 0.99905 over 84 programs, inside the noise): a soft-float
    /// `uitofp` of a value known to be non-negative calls the signed
    /// routine (gcc's `floatunsisf` is a different, larger one), so a program
    /// that converts with both links one.
    signed_conversion_of_nonneg: bool,
    /// A constant factor the combiner turns into shifts and adds, so the
    /// multiply is not the library call outside functions tuned for size.
    inline_constant_mul: Option<fn(u128) -> bool>,
    /// The function is built for size: an `i64` divide calls the target's size
    /// routine.
    small_divide: bool,
    /// The function is built for size alone (-Os), not -O1 where clocks are
    /// strict too: an `i64` divide by a dword takes the size form that
    /// always does two `div`s.
    size_only: bool,
    /// DEVIATE CTPOP-LIBCALL-OS: a count the target's hook left is the
    /// routine's call (`Tuning::ctpop_libcall_at_size`).
    ctpop_libcall: bool,
    /// The object spelling of a routine's name where the convention decorates
    /// it (`___addsf3@3`).
    libcall_symbols: HashMap<String, (String, u32)>,
    /// [`Self::set_c_symbol`]'s; none: a C symbol is spelled as named.
    c_symbol: Option<CSymbol>,
    /// `isSExtCheaperThanZExt`: `i32` to `i64` where the target extends signed
    /// for free (AArch64's `sxtw` in an addressing mode); no x86 override.
    sext_cheaper_i32_i64: bool,
    /// The types whose signed divide by a power of two `BuildSDIVPow2` builds
    /// as `buildSDIVPow2WithCMov` (x86: `i16`, `i32`, and `i64` on 64 bits;
    /// AArch64: `i32`, `i64`).
    sdiv_pow2_cmov: Vec<MVT>,
    /// DEVIATE WIDE-EQ-BYTES (owner z80, exit 2027-01-14): equality of a wide
    /// integer with a constant is the or of its bytes' xors, not of its
    /// halves' xors. The pin (`IntegerExpandSetCCOperands`) xors the halves;
    /// on an 8-bit machine that is a byte write-back per xor, and the bytes
    /// accumulate in the accumulator without them. Two registers keep both
    /// operands' bytes live beside the accumulator and spilled (div_constants
    /// +155 B), so they keep the pin's form. Exit: when the allocator holds
    /// that pressure.
    /// Renewed 2026-12-15 on div_constants +155 B with the byte form (figure
    /// undated in the marker); re-measure by 2027-01-07, owner z80.
    byte_equality: bool,
    /// DEVIATE ASSERT-SEXT-HI (owner z80, exit 2027-01-14): an `AssertSext`
    /// inside the low half keeps the operand's high half when it is a copy
    /// from a register, where the pin (`ExpandIntRes_AssertSext`) makes it
    /// `sra(lo, bits-1)`. The value is the same; the register already holds it
    /// (a call's result, an argument), and the shift is seven instructions on
    /// an 8-bit machine.
    /// Renewed 2026-12-15 on row ASSERT-SEXT-HI
    /// (docs/working/z80-deviation-rows.md); re-measure by 2027-01-07, owner
    /// z80.
    assert_sext_keeps_high: bool,
    /// `getMinStackArgumentAlignment`: a `va_arg` rounds the list pointer
    /// only to an alignment above it. The pin's default is 1.
    min_stack_argument_alignment: u32,
}

/// The C library's float routines of `RuntimeLibcalls.def` that
/// [`TargetLowering::set_libm_libcall_names`] names: the node, its operand
/// count, and the routine by `float`, `double`, `long double`. The legalizer
/// calls one for a node the target does not have ([`libm_operands`]).
const LIBM: [(ISD, usize, [&str; 3]); 36] = [
    (ISD::FRem, 2, ["fmodf", "fmod", "fmodl"]),
    (ISD::FPow, 2, ["powf", "pow", "powl"]),
    (ISD::FAtan2, 2, ["atan2f", "atan2", "atan2l"]),
    (ISD::FMinNum, 2, ["fminf", "fmin", "fminl"]),
    (ISD::FMaxNum, 2, ["fmaxf", "fmax", "fmaxl"]),
    (ISD::FMA, 3, ["fmaf", "fma", "fmal"]),
    (ISD::FLdexp, 2, ["ldexpf", "ldexp", "ldexpl"]),
    (ISD::FFrexp, 1, ["frexpf", "frexp", "frexpl"]),
    (ISD::FModf, 1, ["modff", "modf", "modfl"]),
    (ISD::FRint, 1, ["rintf", "rint", "rintl"]),
    (ISD::LRint, 1, ["lrintf", "lrint", "lrintl"]),
    (ISD::LLRint, 1, ["llrintf", "llrint", "llrintl"]),
    (ISD::LRound, 1, ["lroundf", "lround", "lroundl"]),
    (ISD::LLRound, 1, ["llroundf", "llround", "llroundl"]),
    (ISD::FCeil, 1, ["ceilf", "ceil", "ceill"]),
    (ISD::FFloor, 1, ["floorf", "floor", "floorl"]),
    (ISD::FTrunc, 1, ["truncf", "trunc", "truncl"]),
    (ISD::FNearbyInt, 1, ["nearbyintf", "nearbyint", "nearbyintl"]),
    (ISD::FRoundEven, 1, ["roundevenf", "roundeven", "roundevenl"]),
    (ISD::FRound, 1, ["roundf", "round", "roundl"]),
    (ISD::FSqrt, 1, ["sqrtf", "sqrt", "sqrtl"]),
    (ISD::FSin, 1, ["sinf", "sin", "sinl"]),
    (ISD::FCos, 1, ["cosf", "cos", "cosl"]),
    (ISD::FTan, 1, ["tanf", "tan", "tanl"]),
    (ISD::FAsin, 1, ["asinf", "asin", "asinl"]),
    (ISD::FAcos, 1, ["acosf", "acos", "acosl"]),
    (ISD::FAtan, 1, ["atanf", "atan", "atanl"]),
    (ISD::FSinh, 1, ["sinhf", "sinh", "sinhl"]),
    (ISD::FCosh, 1, ["coshf", "cosh", "coshl"]),
    (ISD::FTanh, 1, ["tanhf", "tanh", "tanhl"]),
    (ISD::FExp, 1, ["expf", "exp", "expl"]),
    (ISD::FExp2, 1, ["exp2f", "exp2", "exp2l"]),
    (ISD::FExp10, 1, ["exp10f", "exp10", "exp10l"]),
    (ISD::FLog, 1, ["logf", "log", "logl"]),
    (ISD::FLog2, 1, ["log2f", "log2", "log2l"]),
    (ISD::FLog10, 1, ["log10f", "log10", "log10l"]),
];

/// How many operands `op` passes to its C library routine, when it is one of
/// [`LIBM`]'s nodes (`ExpandFPLibCall` and `SoftenFloatRes_Unary`/`_Binary`
/// call it on every operand).
pub fn libm_operands(op: ISD) -> Option<usize> {
    LIBM.iter().find(|(one, _, _)| *one == op).map(|(_, operands, _)| *operands)
}

/// The `long double` routine of each [`LIBM`] node, with the node and its
/// operand count.
pub fn libm_long_double_routines() -> impl Iterator<Item = (ISD, usize, &'static str)> {
    LIBM.iter().map(|(op, operands, names)| (*op, *operands, names[2]))
}

/// Every C library routine of [`LIBM`], in all three precisions.
pub fn libm_names() -> impl Iterator<Item = &'static str> {
    LIBM.iter().flat_map(|(_, _, names)| names.iter().copied())
}

impl TargetLowering {
    /// Every action `Legal`: a table nothing has been set in.
    pub fn empty(types: TargetLoweringInfo) -> TargetLowering {
        let mut table = TargetLowering {
            types,
            maps: Default::default(),
            legal_fp_immediates: Vec::new(),
            fp_imm_predicate: None,
            opt_for_size: false,
            keeps_f64_constants: false,
            cmov: false,
            size_shift_call: None,
            force_shift_calls: false,
            libcall_for_small_variable_shift: false,
            mulfix_masked_halves: MulfixMaskedHalves::Never,
            positive_fp_constants: false,
            signed_conversion_of_nonneg: false,
            inline_constant_mul: None,
            small_divide: false,
            size_only: false,
            ctpop_libcall: false,
            libcall_symbols: HashMap::default(),
            c_symbol: None,
            sext_cheaper_i32_i64: false,
            sdiv_pow2_cmov: Vec::new(),
            byte_equality: false,
            assert_sext_keeps_high: false,
            min_stack_argument_alignment: 1,
        };
        table.set_default_integer_libcalls();
        // `TargetLoweringBase`: `VAARG` is expanded unless the target says
        // otherwise.
        table.set_operation_action(ISD::VAArg, MVT::Other, Action::Expand);
        table
    }

    /// The pin's `RuntimeLibcalls` defaults for the wide integers: libgcc's
    /// names for `SHL_I64`, `MUL_I128` and the others, on every target; a
    /// target's own `set_libcall_name` replaces them.
    fn set_default_integer_libcalls(&mut self) {
        use ISD::*;
        let rows: [(MVT, [&'static str; 8]); 2] = [
            (
                MVT::I64,
                ["__ashldi3", "__lshrdi3", "__ashrdi3", "__muldi3", "__divdi3", "__udivdi3", "__moddi3", "__umoddi3"],
            ),
            (
                MVT::I128,
                ["__ashlti3", "__lshrti3", "__ashrti3", "__multi3", "__divti3", "__udivti3", "__modti3", "__umodti3"],
            ),
        ];
        for (vt, names) in rows {
            for (op, name) in [Shl, Srl, Sra, Mul, SDiv, UDiv, SRem, URem].into_iter().zip(names) {
                self.set_libcall_name(op, vt, name);
            }
        }
        // `RTLIB::CTLZ_I32` and the rest (RuntimeLibcalls.td): the pin names
        // clz and popcount at i32, i64 and i128, no cttz and no i16.
        // DEVIATE BC1 (owner m68k, exit 2027-01-31; see `legalize_types`):
        // `__ctz*2` for a zero-poison cttz, and libgcc's `__clzhi2`,
        // `__ctzhi2`, `__popcounthi2` for the 8-bit targets' i16. A
        // name is only called where the target's action for the op and
        // type is `LibCall`. Upstream check: at each pin bump, grep
        // RuntimeLibcalls.td for CTTZ and an i16 count; where the pin names
        // one, take its name and drop the row.
        let counts: [(MVT, [&'static str; 3]); 4] = [
            (MVT::I16, ["__clzhi2", "__popcounthi2", "__ctzhi2"]),
            (MVT::I32, ["__clzsi2", "__popcountsi2", "__ctzsi2"]),
            (MVT::I64, ["__clzdi2", "__popcountdi2", "__ctzdi2"]),
            (MVT::I128, ["__clzti2", "__popcountti2", "__ctzti2"]),
        ];
        for (vt, names) in counts {
            for (op, name) in [CtLzZeroPoison, CtPop, CtTzZeroPoison].into_iter().zip(names) {
                self.set_libcall_name(op, vt, name);
            }
        }
    }

    /// `RTLIB::ADD_F32` and the rest: compiler-rt's names for the `f32` and
    /// `f64` arithmetic a soft-float target calls.
    pub fn set_soft_float_libcall_names(&mut self) {
        let arithmetic: [(ISD, fn(MVT) -> Libcall); 4] = [
            (ISD::FAdd, Libcall::Add),
            (ISD::FSub, Libcall::Sub),
            (ISD::FMul, Libcall::Mul),
            (ISD::FDiv, Libcall::Div),
        ];
        for (op, call) in arithmetic {
            for vt in [MVT::F32, MVT::F64] {
                let name = libcalls::name(call(vt)).expect("the pin names f32 and f64 arithmetic");
                self.set_libcall_name(op, vt, name);
            }
        }
    }

    /// `RTLIB::ADD_F80` and the rest: libgcc's names for the `f80` arithmetic a
    /// target with no x87 calls (DEVIATE M68K-F80-SOFT-LIBCALLS, see
    /// `libcalls`).
    pub fn set_soft_f80_libcall_names(&mut self) {
        for (op, call) in [
            (ISD::FAdd, Libcall::Add(MVT::F80)),
            (ISD::FSub, Libcall::Sub(MVT::F80)),
            (ISD::FMul, Libcall::Mul(MVT::F80)),
            (ISD::FDiv, Libcall::Div(MVT::F80)),
        ] {
            let name = libcalls::name(call).expect("the table names f80 arithmetic");
            self.set_libcall_name(op, MVT::F80, name);
        }
    }

    /// `RTLIB::RINT_F32` and the other libm routines of `RuntimeLibcalls.def`:
    /// the C library's names, `f` for `float`, none for `double`, `l` for
    /// `long_double`, the type the target's `long double` is.
    pub fn set_libm_libcall_names(
        &mut self,
        long_double: MVT,
    ) {
        for (op, _, names) in LIBM {
            for (vt, name) in [MVT::F32, MVT::F64, long_double].into_iter().zip(names) {
                self.set_c_library_libcall_name(op, vt, name);
            }
        }
    }

    /// `RTLIB::POWI_F32`, `_F64` and `_F128`: libgcc's `__powi?f2`
    /// (the pin's x86 and AArch64 libraries have no `__powixf2`). A target
    /// that links libgcc states them; the others take `pow`. DEVIATE
    /// POWI-RUNTIME x87-parity 2027-03-13 (or when the runtime has
    /// `__powidf2`; review 2027-01-14): the pin states them for every library
    /// but MSVCRT (RuntimeLibcalls.td); the DOS, m68k, 6502 and z80 runtimes
    /// define neither, so a variable exponent calls `pow` there.
    pub fn set_libgcc_powi_libcall_names(&mut self) {
        self.set_libcall_name(ISD::FPowI, MVT::F32, "__powisf2");
        self.set_libcall_name(ISD::FPowI, MVT::F64, "__powidf2");
        self.set_libcall_name(ISD::FPowI, MVT::F128, "__powitf2");
    }

    /// Every routine the target may call after legalization (the names of
    /// both libcall tables): the symbols a whole-program link must keep a
    /// definition of (`InputFile::Symbol::isLibcall`).
    pub fn libcall_routines(&self) -> std::collections::BTreeSet<&'static str> {
        let tables = [&self.maps.libcall_names, &self.maps.size_libcall_names];
        tables.into_iter().flat_map(|one| one.values().copied()).collect()
    }

    /// [`Self::set_libcall_name`] for a routine of the C library.
    pub fn set_c_library_libcall_name(
        &mut self,
        op: ISD,
        vt: MVT,
        name: &'static str,
    ) {
        self.set_libcall_name(op, vt, name);
        std::sync::Arc::make_mut(&mut self.maps).c_library.insert(name, ());
    }

    pub fn libcall_origin(
        &self,
        name: &str,
    ) -> SymbolOrigin {
        if self.maps.c_library.contains_key(name) { SymbolOrigin::CLibrary } else { SymbolOrigin::Runtime }
    }

    /// How the target spells a C symbol in the object.
    pub fn set_c_symbol(
        &mut self,
        spell: impl Fn(&str) -> String + Send + Sync + 'static,
    ) {
        self.c_symbol = Some(std::sync::Arc::new(spell));
    }

    /// `setLibcallName` for the integer operation `op` of `vt`.
    pub fn set_libcall_name(
        &mut self,
        op: ISD,
        vt: MVT,
        name: &'static str,
    ) {
        std::sync::Arc::make_mut(&mut self.maps).libcall_names.insert((op, vt), name);
    }

    /// The routine `op` of `vt` calls in a function tuned for size, where a
    /// smaller one than [`Self::set_libcall_name`]'s exists.
    pub fn set_size_libcall_name(
        &mut self,
        op: ISD,
        vt: MVT,
        name: &'static str,
    ) {
        std::sync::Arc::make_mut(&mut self.maps).size_libcall_names.insert((op, vt), name);
    }

    /// [`Self::set_size_libcall_name`] for a call made in a function tuned for
    /// size only: the legalizer's [`Self::has_size_libcall_name`] is false
    /// at speed.
    pub fn set_size_only_libcall_name(
        &mut self,
        op: ISD,
        vt: MVT,
        name: &'static str,
    ) {
        self.set_size_libcall_name(op, vt, name);
        std::sync::Arc::make_mut(&mut self.maps).size_only.insert((op, vt), ());
    }

    /// [`Self::set_size_libcall_name`] for a shift by a variable amount only.
    pub fn set_size_variable_libcall_name(
        &mut self,
        op: ISD,
        vt: MVT,
        name: &'static str,
    ) {
        self.set_size_libcall_name(op, vt, name);
        std::sync::Arc::make_mut(&mut self.maps).size_variable_only.insert((op, vt), ());
    }

    /// A shift by a constant of a `bits`-wide value is a call to the shift
    /// routine in a function tuned for size where the granules still shifted
    /// times the bits beyond whole granules reach `least`.
    pub fn set_min_stack_argument_alignment(
        &mut self,
        align: u32,
    ) {
        self.min_stack_argument_alignment = align;
    }

    /// `getMinStackArgumentAlignment`, in bytes.
    pub fn min_stack_argument_alignment(&self) -> u32 {
        self.min_stack_argument_alignment
    }

    /// DEVIATE SD103-M16 (owner x86-m16, exit 2027-03-13, cost +48 B Os m16;
    /// row SD103-M16; m68k: M68K-MULFIX): the fixed-point
    /// multiply of a type twice the legal width takes its pieces from
    /// `forceExpandMultiply`'s masked halves, not `expandMUL_LOHI`'s half-width
    /// products and carry chain: the pin has no such rule.
    pub fn set_mulfix_masked_halves(
        &mut self,
        when: MulfixMaskedHalves,
    ) {
        self.mulfix_masked_halves = when;
    }

    /// SD241: keep the shift routine for a wide shift by a variable amount
    /// known below the half width.
    pub fn set_libcall_for_small_variable_shift(&mut self) {
        self.libcall_for_small_variable_shift = true;
    }

    /// DEVIATE FP3 (owner x86-m16, exit 2027-03-13; measured 2026-12-29, the
    /// pin's minus ours: m16 -Os +4 B in 2 of 248 programs, bench 0 B and -2
    /// clocks in 1 of 152 cells at -O2; goes when the pin's is no worse): gcc's
    /// `negate_expr_p` calls only a negative real constant cheap to negate,
    /// so `a + y * -K` is `a
    /// - y * K` and a pool keeps one cell for `K` and `-K`.
    pub fn set_positive_fp_constants(&mut self) {
        self.positive_fp_constants = true;
    }

    pub fn positive_fp_constants(&self) -> bool {
        self.positive_fp_constants
    }

    pub fn set_signed_conversion_of_nonneg(&mut self) {
        self.signed_conversion_of_nonneg = true;
    }

    pub fn signed_conversion_of_nonneg(&self) -> bool {
        self.signed_conversion_of_nonneg
    }

    pub fn libcall_for_small_variable_shift(&self) -> bool {
        self.libcall_for_small_variable_shift
    }

    /// Whether a fixed-point multiply of size-tuned (`opt_size`) code skips
    /// `expandMUL_LOHI` (`set_mulfix_masked_halves`).
    pub fn mulfix_masked_halves(
        &self,
        opt_size: bool,
    ) -> bool {
        match self.mulfix_masked_halves {
            MulfixMaskedHalves::Never => false,
            MulfixMaskedHalves::AtOptsize => opt_size,
            MulfixMaskedHalves::Always => true,
        }
    }

    pub fn set_size_shift_call(
        &mut self,
        granule: u128,
        least: u128,
    ) {
        self.size_shift_call = Some((granule, least));
    }

    /// Whether the shift of a `bits`-wide value by the constant `amount` is
    /// the routine's call here.
    pub fn calls_for_size_shift(
        &self,
        amount: u128,
        bits: u128,
    ) -> bool {
        (self.opt_for_size || self.force_shift_calls)
            && self.size_shift_call.is_some_and(|(granule, least)| {
                (bits / granule).saturating_sub(amount / granule) * (amount % granule) >= least
            })
    }

    /// Whether `op` of `vt` has a routine for functions tuned for size.
    pub fn has_size_libcall_name(
        &self,
        op: ISD,
        vt: EVT,
    ) -> bool {
        matches!(
            vt,
            EVT::Simple(vt) if self.maps.size_libcall_names.contains_key(&(op, vt))
                && !self.maps.size_variable_only.contains_key(&(op, vt))
                && (self.opt_for_size || !self.maps.size_only.contains_key(&(op, vt)))
        )
    }

    /// The routine `name` is spelled `symbol` in the object.
    /// Both tables are the same allocations: neither has been written since
    /// one was copied from the other.
    pub fn shares_maps_with(
        &self,
        other: &TargetLowering,
    ) -> bool {
        std::sync::Arc::ptr_eq(&self.maps, &other.maps)
    }

    pub fn set_libcall_symbol(
        &mut self,
        name: &str,
        symbol: String,
        convention: u32,
    ) {
        self.libcall_symbols.insert(name.to_owned(), (symbol, convention));
    }

    /// The calling convention number the routine `name` was defined under.
    pub fn libcall_convention(
        &self,
        name: &str,
    ) -> Option<u32> {
        self.libcall_symbols.get(name).map(|(_, number)| *number)
    }

    /// How a call to the routine `name` spells it: as the C compiler spelled
    /// the definition, else as the target spells a C symbol where the routine
    /// is the C library's, else the name.
    pub fn libcall_symbol(
        &self,
        name: &str,
    ) -> String {
        if let Some((symbol, _)) = self.libcall_symbols.get(name) {
            return symbol.clone();
        }
        match (self.libcall_origin(name), &self.c_symbol) {
            (SymbolOrigin::CLibrary, Some(spell)) => spell(name),
            _ => name.to_owned(),
        }
    }

    /// `getLibcallName` of the routine `op` of `vt` calls, if the target has
    /// one.
    pub fn libcall_name(
        &self,
        op: ISD,
        vt: EVT,
    ) -> Option<&'static str> {
        let EVT::Simple(vt) = vt else { return None };
        if vt == MVT::F128 {
            // `RTLIB::ADD_F128` and the rest: every target calls the
            // compiler-rt routine
            match op {
                ISD::FAdd => return libcalls::name(Libcall::Add(vt)),
                ISD::FSub => return libcalls::name(Libcall::Sub(vt)),
                ISD::FMul => return libcalls::name(Libcall::Mul(vt)),
                ISD::FDiv => return libcalls::name(Libcall::Div(vt)),
                _ => {}
            }
        }
        let shift = matches!(op, ISD::Shl | ISD::Srl | ISD::Sra);
        // a forced shift call (a module that links the shift routine anyway)
        // takes the size routine of a constant-or-variable amount, not
        // one that is slower for a size gain only a size-tuned function wants
        let forced = self.force_shift_calls && shift && !self.maps.size_variable_only.contains_key(&(op, vt));
        let sized =
            (self.opt_for_size || forced).then(|| self.maps.size_libcall_names.get(&(op, vt)).copied()).flatten();
        sized.or_else(|| self.maps.libcall_names.get(&(op, vt)).copied())
    }

    pub fn set_operation_action(
        &mut self,
        op: ISD,
        vt: MVT,
        action: Action,
    ) {
        std::sync::Arc::make_mut(&mut self.maps).operations.insert((op, vt), action);
    }

    fn set_ops(
        &mut self,
        ops: &[ISD],
        vts: &[MVT],
        action: Action,
    ) {
        for &op in ops {
            for &vt in vts {
                self.set_operation_action(op, vt, action);
            }
        }
    }

    /// `setOperationPromotedToType`.
    pub fn set_operation_promoted_to_type(
        &mut self,
        op: ISD,
        vt: MVT,
        to: MVT,
    ) {
        self.set_operation_action(op, vt, Action::Promote);
        std::sync::Arc::make_mut(&mut self.maps).promoted_to.insert((op, vt), to);
    }

    pub fn set_load_ext_action(
        &mut self,
        ext: LoadExt,
        vt: MVT,
        mem: MVT,
        action: Action,
    ) {
        std::sync::Arc::make_mut(&mut self.maps).load_ext.insert((ext, vt, mem), action);
    }

    pub fn set_trunc_store_action(
        &mut self,
        vt: MVT,
        mem: MVT,
        action: Action,
    ) {
        std::sync::Arc::make_mut(&mut self.maps).trunc_store.insert((vt, mem), action);
    }

    pub fn set_cond_code_action(
        &mut self,
        cc: CondCode,
        vt: MVT,
        action: Action,
    ) {
        std::sync::Arc::make_mut(&mut self.maps).cond_code.insert((cc, vt), action);
    }

    pub fn add_legal_fp_immediate(
        &mut self,
        vt: MVT,
        bits: u128,
    ) {
        self.legal_fp_immediates.push((vt, bits));
    }

    /// `ShouldShrinkFPConstant`.
    pub fn should_shrink_fp_constant(
        &self,
        vt: MVT,
    ) -> bool {
        vt == MVT::F80 || !self.keeps_f64_constants
    }

    /// `isFPImmLegal`.
    pub fn is_fp_imm_legal(
        &self,
        vt: MVT,
        bits: u128,
    ) -> bool {
        self.legal_fp_immediates.contains(&(vt, bits))
            || self.fp_imm_predicate.is_some_and(|legal| legal(vt, bits, self.opt_for_size))
    }

    pub fn set_fp_imm_predicate(
        &mut self,
        predicate: fn(MVT, u128, bool) -> bool,
    ) {
        self.fp_imm_predicate = Some(predicate);
    }

    /// The function selected next is built for size, so its `i64` divide is the
    /// size routine where the target has one.
    pub fn set_small_divide(
        &mut self,
        small: bool,
    ) {
        self.small_divide = small;
    }

    pub fn small_divide(&self) -> bool {
        self.small_divide
    }

    pub fn set_size_only(
        &mut self,
        size_only: bool,
    ) {
        self.size_only = size_only;
    }

    pub fn size_only(&self) -> bool {
        self.size_only
    }

    pub fn set_ctpop_libcall(
        &mut self,
        on: bool,
    ) {
        self.ctpop_libcall = on;
    }

    pub fn ctpop_libcall(&self) -> bool {
        self.ctpop_libcall
    }

    pub fn set_byte_equality(
        &mut self,
        on: bool,
    ) {
        self.byte_equality = on;
    }

    pub fn byte_equality(&self) -> bool {
        self.byte_equality
    }

    pub fn set_assert_sext_keeps_high(
        &mut self,
        on: bool,
    ) {
        self.assert_sext_keeps_high = on;
    }

    pub fn assert_sext_keeps_high(&self) -> bool {
        self.assert_sext_keeps_high
    }

    /// `shouldOptimizeForSize` of the function being selected.
    pub fn is_opt_for_size(&self) -> bool {
        self.opt_for_size
    }

    pub fn set_inline_constant_mul(
        &mut self,
        decomposes: fn(u128) -> bool,
    ) {
        self.inline_constant_mul = Some(decomposes);
    }

    /// Whether a multiply by `c` stays inline here (see `inline_constant_mul`).
    pub fn multiply_by_constant_stays_inline(
        &self,
        c: u128,
    ) -> bool {
        !self.opt_for_size && self.inline_constant_mul.is_some_and(|decomposes| decomposes(c))
    }

    /// Use the shift routines (`set_size_shift_call`) whether or not the
    /// function is tuned for size.
    pub fn set_force_shift_calls(
        &mut self,
        force: bool,
    ) {
        self.force_shift_calls = force;
    }

    /// `DAG.shouldOptForSize()` for the function selected next.
    pub fn set_opt_for_size(
        &mut self,
        size: bool,
    ) {
        self.opt_for_size = size;
    }

    /// `isMultiStoresCheaperThanBitsMerge`: the pin says so for a float and
    /// an integer half only.
    ///
    /// DEVIATE SD240 (owner x86-m16, exit 2027-03-13, re-measure by
    /// 2027-01-14, cost +440 B Os m16; row SD240): a target with the far
    /// pointer (m16) says so for two integer halves too. A far pointer or a
    /// `long` stored from its two words is two word stores, where merging
    /// them took `shl; movzx; add`. Measured 2026-12-28 at 3666dde7a6, off
    /// minus on. Stays while the DAG keeps `BUILD_PAIR`.
    pub fn is_multi_stores_cheaper_than_bits_merge(
        &self,
        lo: EVT,
        hi: EVT,
    ) -> bool {
        (lo.is_floating_point() && hi.is_integer())
            || (lo.is_integer() && hi.is_floating_point())
            || (self.types.has_far_pointer() && lo.is_integer() && hi.is_integer())
    }

    /// `getOperationAction`: a type with no simple form is expanded.
    pub fn operation_action(
        &self,
        op: ISD,
        vt: EVT,
    ) -> Action {
        match vt {
            EVT::Int(_) | EVT::Vector(..) => Action::Expand,
            EVT::Simple(vt) => self.maps.operations.get(&(op, vt)).copied().unwrap_or(Action::Legal),
        }
    }

    pub fn load_ext_action(
        &self,
        ext: LoadExt,
        vt: MVT,
        mem: MVT,
    ) -> Action {
        self.maps.load_ext.get(&(ext, vt, mem)).copied().unwrap_or(Action::Legal)
    }

    /// `isLoadLegalOrCustom` of an extending load: a result type the target
    /// holds in registers (a soft-float `f64` is no extending load's result),
    /// and a legal or custom action.
    pub fn is_load_ext_legal_or_custom(
        &self,
        ext: LoadExt,
        vt: MVT,
        mem: MVT,
    ) -> bool {
        self.types.is_type_legal(EVT::Simple(vt))
            && matches!(
                self.load_ext_action(ext, vt, mem),
                Action::Legal | Action::Custom
            )
    }

    pub fn trunc_store_action(
        &self,
        vt: MVT,
        mem: MVT,
    ) -> Action {
        self.maps.trunc_store.get(&(vt, mem)).copied().unwrap_or(Action::Legal)
    }

    /// `isTruncStoreLegal`
    /// ([TargetLowering.h](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/CodeGen/TargetLowering.h)):
    /// the value type is legal, and the truncating store is.
    pub fn is_trunc_store_legal(
        &self,
        vt: MVT,
        mem: MVT,
    ) -> bool {
        self.types.is_type_legal(EVT::Simple(vt)) && self.trunc_store_action(vt, mem) == Action::Legal
    }

    /// `isTruncStoreLegalOrCustom`.
    pub fn is_trunc_store_legal_or_custom(
        &self,
        vt: MVT,
        mem: MVT,
    ) -> bool {
        self.types.is_type_legal(EVT::Simple(vt))
            && matches!(
                self.trunc_store_action(vt, mem),
                Action::Legal | Action::Custom
            )
    }

    pub fn cond_code_action(
        &self,
        cc: CondCode,
        vt: MVT,
    ) -> Action {
        self.maps.cond_code.get(&(cc, vt)).copied().unwrap_or(Action::Legal)
    }

    /// `TargetLowering::isSExtCheaperThanZExt(FromTy, ToTy)`.
    pub fn is_sext_cheaper_than_zext(
        &self,
        from: EVT,
        to: EVT,
    ) -> bool {
        self.sext_cheaper_i32_i64 && from == EVT::Simple(MVT::I32) && to == EVT::Simple(MVT::I64)
    }

    /// `Subtarget.canUseCMOV()`.
    pub fn can_use_cmov(&self) -> bool {
        self.cmov
    }

    /// Whether the target's `BuildSDIVPow2` makes the `cmov` form for `vt`.
    /// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L24348>
    /// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L21097>
    pub fn sdiv_pow2_with_cmov(
        &self,
        vt: EVT,
    ) -> bool {
        matches!(vt, EVT::Simple(mvt) if self.sdiv_pow2_cmov.contains(&mvt))
    }

    /// `isOperationLegal`.
    pub fn is_operation_legal(
        &self,
        op: ISD,
        vt: EVT,
    ) -> bool {
        self.types.is_type_legal(vt) && self.operation_action(op, vt) == Action::Legal
    }

    pub fn is_operation_legal_or_custom(
        &self,
        op: ISD,
        vt: EVT,
    ) -> bool {
        self.types.is_type_legal(vt) && matches!(self.operation_action(op, vt), Action::Legal | Action::Custom)
    }

    /// `isOperationLegalOrCustomOrPromote`.
    pub fn is_operation_legal_or_custom_or_promote(
        &self,
        op: ISD,
        vt: EVT,
    ) -> bool {
        self.types.is_type_legal(vt)
            && matches!(
                self.operation_action(op, vt),
                Action::Legal | Action::Custom | Action::Promote
            )
    }

    /// `getTypeToPromoteTo`: the recorded type, else the next wider integer
    /// (or float) type that is legal and handles `op`.
    pub fn type_to_promote_to(
        &self,
        op: ISD,
        vt: MVT,
    ) -> MVT {
        if let Some(&to) = self.maps.promoted_to.get(&(op, vt)) {
            return to;
        }
        let ladder: &[MVT] = if INTS.contains(&vt) { &INTS } else { &FLOATS };
        let at = ladder.iter().position(|&candidate| candidate == vt).expect("promoting a non-numeric type");
        ladder[at + 1..]
            .iter()
            .copied()
            .find(|&wider| self.is_operation_legal_or_custom(op, wider.into()))
            .expect("no wider type handles the operation")
    }

    /// `TargetLoweringBase::initActions`, for the opcodes [`ISD`] has.
    pub fn init_actions(&mut self) {
        use ISD::*;
        for vt in ALL {
            self.set_ops(
                &[
                    SMin,
                    SMax,
                    UMin,
                    UMax,
                    Abs,
                    AbsMinPoison,
                    FShl,
                    FShr,
                    SAddSat,
                    AvgFloorS,
                    AvgFloorU,
                    AvgCeilS,
                    AvgCeilU,
                    UAddSat,
                    SSubSat,
                    USubSat,
                    SMulFix,
                    UMulFix,
                    SMulFixSat,
                    UMulFixSat,
                    SShlSat,
                    UShlSat,
                    SCmp,
                    UCmp,
                ],
                &[vt],
                Action::Expand,
            );
            self.set_ops(&[SAddO, SSubO, UAddO, USubO, SMulO, UMulO], &[vt], Action::Expand);
            self.set_ops(
                &[UAddOCarry, USubOCarry, SAddOCarry, SSubOCarry, SetCCCarry, AddC, AddE, SubC, SubE],
                &[vt],
                Action::Expand,
            );
            self.set_ops(&[CtLzZeroPoison, CtTzZeroPoison, CtLs, BitReverse, Parity], &[vt], Action::Expand);
            // A pair that is a legal register type (an i32 at m16) is built by
            // shifts and an or.
            self.set_ops(&[BuildPair], &[vt], Action::Expand);
        }
        // "These operations default to expand for vector types".
        self.set_ops(&[SignExtendInReg], &MVT::vectors().collect::<Vec<_>>(), Action::Expand);
        self.set_operation_action(Trap, MVT::Other, Action::Expand);
        self.set_operation_action(DebugTrap, MVT::Other, Action::Expand);
        self.set_ops(&[ConstantFP], &SCALAR_FLOATS, Action::Expand);
        // TargetLoweringBase.cpp#L851: a class test of a float is expanded.
        self.set_ops(&[IsFpClass], &SCALAR_FLOATS, Action::Expand);
        // TargetLoweringBase.cpp#L864: a target without minss/maxss has no
        // pseudo min/max node, so `combineSelectToPseudoMinMax`
        // (legal-or-custom only) leaves the select alone. Every value type
        // defaults to Expand there, the vectors too.
        self.set_ops(&[PseudoFMin, PseudoFMax], &SCALAR_FLOATS, Action::Expand);
        self.set_ops(&[PseudoFMin, PseudoFMax], &MVT::vectors().collect::<Vec<_>>(), Action::Expand);
        // TargetLoweringBase.cpp#L842: the C library's functions without an
        // instruction are expanded (a call of the routine, [`LIBM`]); the
        // nodes the table had before keep the targets' own actions.
        self.set_ops(
            &[FTan, FAsin, FAcos, FAtan2, FSinh, FCosh, FTanh, FExp10, FLog10],
            &SCALAR_FLOATS,
            Action::Expand,
        );
        // The rest of L842's and `FROUND`, which the targets state for their
        // other types: none has an `f128` instruction.
        let rounding = [FFloor, FCeil, FTrunc, FRint, FNearbyInt, FRound, FRoundEven];
        self.set_ops(&rounding, &[MVT::F128], Action::Expand);
        self.set_ops(&[FExp, FExp2, FLog, FLog2, FAtan], &[MVT::F128], Action::Expand);
        // L915: the exponent operations are Expand; a routine is preferred
        // to the expansion (`LegalizeDAG.cpp` L3941..L3985).
        self.set_ops(&[FLdexp, FPowI, FFrexp, FModf], &SCALAR_FLOATS, Action::Expand);
        // TargetLoweringBase.cpp#L1004: the integer roundings are a call of
        // the routine; the x87's f80 follows at X86ISelLowering.cpp#L848.
        self.set_ops(&[LRint, LLRint, LRound, LLRound], &[MVT::F32, MVT::F64, MVT::F128], Action::LibCall);
        // TargetLoweringBase.cpp#L842: no target here has minNum/maxNum as an
        // instruction (`expandFMINNUM_FMAXNUM`, else the routine).
        self.set_ops(&[FMinNum, FMaxNum], &SCALAR_FLOATS, Action::Expand);
        // TargetLoweringBase.cpp#L930: constrained operations default to
        // expand (ConstrainedOps.def's DAG_INSTRUCTION list).
        // The default covers every type (a conversion is keyed by either side).
        self.set_ops(&STRICT_FP, &SCALAR_FLOATS, Action::Expand);
        self.set_ops(&STRICT_FP_CONVERT, &SCALAR_FLOATS, Action::Expand);
        self.set_ops(&STRICT_FP_CONVERT, &[MVT::I8, MVT::I16, MVT::I32, MVT::I64], Action::Expand);
    }

    /// m32 for i486/P5 with the x87 and no SSE: `initActions`, then the
    /// constructor's calls in the pin's order (L179 to L2830, scalar arms).
    /// `ptr` is the pointer type (`PtrVT`).
    pub fn x86_32(
        features: Features,
        ptr: MVT,
    ) -> TargetLowering {
        Self::x86(TargetLoweringInfo::x86_32(), features, ptr, false)
    }

    /// m64: the constructor's `is64Bit()` arms (L183..L533, the scalar integer
    /// ones); the x87 and SSE conversions stay as m32 until D64-4.
    pub fn x86_64(
        features: Features,
        ptr: MVT,
    ) -> TargetLowering {
        Self::x86(TargetLoweringInfo::x86_64(), features, ptr, true)
    }

    /// m64 with `hasSSE2()` and the vector forms: the same constructor over the
    /// register file that adds `addRegisterClass(MVT::v16i8,
    /// &X86::VR128RegClass)` and the other three.
    pub fn x86_64_vectors(
        features: Features,
        ptr: MVT,
    ) -> TargetLowering {
        let mut t = Self::x86(TargetLoweringInfo::x86_64_sse2(), features, ptr, true);
        // "First set operation action for all vector types to either promote
        // (for widening) or expand (for scalarization). Then we will
        // selectively turn on ones that can be effectively codegen'd": SSE2
        // has no vector divide or remainder, so each is done a lane at a time
        // (`UnrollVectorOp`).
        let vectors: Vec<MVT> = MVT::vectors().collect();
        t.set_ops(&[ISD::SDiv, ISD::UDiv, ISD::SRem, ISD::URem, ISD::SDivRem, ISD::UDivRem], &vectors, Action::Expand);
        // The same default block expands the counts, the byte swap and the
        // rotates of every vector type, and SSE2 has no vector `ABS` and
        // `BITREVERSE` (the pin's `LowerABS`, `LowerBITREVERSE` and
        // `LowerVectorCTPOP` are not translated, so the legalizer does each
        // lane as a scalar: correct, longer than the pin's `psadbw`/`pshufb`
        // sequences).
        t.set_ops(
            &[
                ISD::CtPop,
                ISD::CtLz,
                ISD::CtLzZeroPoison,
                ISD::CtTz,
                ISD::CtTzZeroPoison,
                ISD::BSwap,
                ISD::BitReverse,
                ISD::Abs,
                ISD::AbsMinPoison,
                ISD::Rotl,
                ISD::Rotr,
            ],
            &vectors,
            Action::Expand,
        );
        // SSE2's `pminub`/`pmaxub` (bytes) and `pminsw`/`pmaxsw` (words) are
        // the only vector minima and maxima; the rest are `LowerMINMAX`, which
        // is `expandIntMINMAX`: a compare and a select.
        t.set_ops(&[ISD::SMin, ISD::SMax, ISD::UMin, ISD::UMax], &vectors, Action::Expand);
        t.set_ops(&[ISD::SMin, ISD::SMax], &[MVT::V8I16], Action::Legal);
        t.set_ops(&[ISD::UMin, ISD::UMax], &[MVT::V16I8], Action::Legal);
        // `paddusb`, `paddsb`, `psubusb`, `psubsb` and the word forms are the
        // only vector saturating arithmetic; the rest is `LowerADDSAT`'s
        // `expandAddSubSat`.
        let saturating = [ISD::SAddSat, ISD::UAddSat, ISD::SSubSat, ISD::USubSat];
        t.set_ops(&saturating, &vectors, Action::Expand);
        t.set_ops(&saturating, &[MVT::V16I8, MVT::V8I16], Action::Legal);
        // `initActions`: the add and subtract with overflow default to expand
        // for every type, vectors too (the expansion above makes them).
        t.set_ops(
            &[
                ISD::SAddO,
                ISD::SSubO,
                ISD::UAddO,
                ISD::USubO,
                ISD::UAddOCarry,
                ISD::USubOCarry,
                ISD::SAddOCarry,
                ISD::SSubOCarry,
            ],
            &vectors,
            Action::Expand,
        );
        // A `BUILD_VECTOR` is selected by no pattern: the legalizer expands a
        // constant one to a pool load (`ExpandBUILD_VECTOR`) and any other
        // through the stack (`ExpandVectorBuildThroughStack`). DEVIATE X86V3
        // (owner x86-m64, exit 2027-03-31):
        // `X86TargetLowering::LowerBUILD_VECTOR`
        // and `lowerVECTOR_SHUFFLE` are ported for the forms the cells needed;
        // the rest (`LowerBuildVectorv16i8`, `LowerBuildVectorAsInsert`, the
        // other shuffle masks) take the stack expansion. No consumer measured
        // 2026-12-10 (row X86V3): matmul, tile and recchop are at or below the
        // pin, and a scan of the 124 QB modules finds 0 stack-built vectors at
        // Os and 5 sites in 3 modules at O2/O3 (+7 B on indent against the
        // pin's llc). Exit: the marker goes to a documented gap unless
        // a cell needs a port.
        t.set_ops(&[ISD::BuildVector], &[MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64], Action::Expand);
        // `LowerBUILD_VECTOR`: a splat of a scalar is `movd` + `pshufd`; the
        // other builds (and the constant ones, a pool load) stay the
        // expansion. DEVIATE X86V3 now covers only the 8- and 16-bit
        // lanes and the non-splat builds.
        t.set_ops(&[ISD::BuildVector], &[MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64], Action::Custom);
        // `LowerEXTEND_VECTOR_INREG`, `LowerTRUNCATE`: a vector widened to more
        // than one register (`punpck`, `psra`), or narrowed from more
        // than one (`pand` + `packuswb`). No vector has an extending load or a
        // truncating store of another vector's memory type without
        // `pmovzx` (SSE4.1).
        let wide = [MVT::V16I16, MVT::V8I32, MVT::V16I32, MVT::V4I64, MVT::V8I64, MVT::V16I64];
        t.set_ops(&[ISD::ZeroExtend, ISD::SignExtend], &[MVT::V8I16, MVT::V4I32, MVT::V2I64], Action::Custom);
        t.set_ops(&[ISD::ZeroExtend, ISD::SignExtend], &wide, Action::Custom);
        t.set_ops(&[ISD::Truncate], &wide, Action::Custom);
        // `ReplaceNodeResults`, a result narrower than a register.
        let narrow = [MVT::V2I8, MVT::V4I8, MVT::V8I8, MVT::V2I16, MVT::V4I16, MVT::V2I32];
        t.set_ops(&[ISD::Truncate], &narrow, Action::Custom);
        for vt in MVT::vectors() {
            for mem in MVT::vectors() {
                for ext in [LoadExt::SExtLoad, LoadExt::ZExtLoad, LoadExt::ExtLoad] {
                    t.set_load_ext_action(ext, vt, mem, Action::Expand);
                }
                t.set_trunc_store_action(vt, mem, Action::Expand);
            }
        }
        // `LowerSELECT`: a scalar condition over a vector is a `CMOV` of the
        // register.
        t.set_ops(
            &[ISD::Select],
            &[MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64, MVT::V4F32, MVT::V2F64],
            Action::Custom,
        );
        // `LowerVSETCC`: the integer compares SSE2 has (`pcmpeq*`, `pcmpgt*`),
        // the others made from them; `v2i64` from the compares of its halves.
        t.set_ops(&[ISD::SetCC], &[MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64], Action::Custom);
        // `LowerVSETCC` of float lanes: `cmpps`, `cmppd`.
        t.set_ops(&[ISD::SetCC], &[MVT::V4F32, MVT::V2F64], Action::Custom);
        // `LowerVSELECT` without SSE4.1's `pblendvb`: the arms masked by the
        // lanes' sign masks, `pand`, `pandn`, `por` (`ExpandVSELECT`).
        t.set_ops(
            &[ISD::VSelect],
            &[MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64, MVT::V4F32, MVT::V2F64],
            Action::Expand,
        );
        // `LowerINSERT_VECTOR_ELT`: lane 0 of an undefined or zero vector is a
        // `movd`; another position is `ExpandINSERT_VECTOR_ELT` (the stack).
        // DEVIATE X86V3 (owner x86-m64): the pin shuffles (`movss`, `punpck`)
        // or uses
        // `pinsrw`/`pinsrb`.
        t.set_ops(&[ISD::InsertVectorElt], &[MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64], Action::Custom);
        // `LowerEXTRACT_VECTOR_ELT`: a constant lane is a shuffle and a `movd`;
        // a variable one is the stack.
        t.set_ops(&[ISD::ExtractElement], &[MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64], Action::Custom);
        // No shuffle is selected by pattern: `LegalizeDAG` builds the vector of
        // the lanes the mask picks. `lowerVECTOR_SHUFFLE` is ported for the
        // compaction masks of bytes and words and the unpack masks of two
        // inputs (`x86_shuffle`); the others return nothing from it and take
        // the same expansion. DEVIATE X86V3.
        t.set_ops(&[ISD::VectorShuffle], &[MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64], Action::Custom);
        // `LowerEXTRACT_VECTOR_ELT` of the float lanes (a lane other than 0 is
        // a `pshufd` first).
        t.set_ops(&[ISD::ExtractElement], &[MVT::V4F32, MVT::V2F64], Action::Custom);
        // The SSE2 float vectors (`v4f32`, `v2f64`): `addps`..`divpd` are
        // patterns; builds, shuffles, lane inserts and extracts take
        // the expansions (a constant is a pool load, the rest goes through the
        // stack). DEVIATE X86V3 (owner x86-m64): the pin shuffles (`shufps`,
        // `unpcklpd`, `movss`); `v4f32` is narrowed below.
        let float_vectors = [MVT::V4F32, MVT::V2F64];
        // L1058, L1120: `andps`/`xorps` with a sign mask (`LowerFABSorFNEG`).
        t.set_ops(&[ISD::FAbs, ISD::FNeg], &float_vectors, Action::Custom);
        // L1038: `SetFPMinMaxAction` of `v4f32` and `v2f64`.
        t.set_ops(&[ISD::PseudoFMin, ISD::PseudoFMax], &float_vectors, Action::Legal);
        t.set_ops(
            &[ISD::BuildVector, ISD::VectorShuffle, ISD::InsertVectorElt, ISD::ScalarToVector],
            &float_vectors,
            Action::Expand,
        );
        // `lowerV4F32Shuffle`, `lowerV2F64Shuffle` and a splat of a float
        // (`x86_shuffle`, `x86_lowering`); the other builds of `v4f32` and of
        // `v2f64` stay the expansions.
        t.set_ops(&[ISD::BuildVector, ISD::VectorShuffle], &[MVT::V4F32], Action::Custom);
        t.set_ops(&[ISD::BuildVector, ISD::VectorShuffle, ISD::InsertVectorElt], &[MVT::V2F64], Action::Custom);
        t.set_ops(&[ISD::ScalarToVector], &[MVT::V4F32, MVT::V2F64], Action::Legal);
        // `LowerSINT_TO_FP`: `v2i32` to `v2f64`; `v4i32` to `v4f32` is a
        // pattern.
        t.set_ops(&[ISD::SIntToFp], &[MVT::V2I32], Action::Custom);
        // L1236: `v4f32` to `v4i32` is `LowerFP_TO_INT`, which keeps it for
        // `cvttps2dq`.
        t.set_ops(&[ISD::FpToSInt], &[MVT::V4I32], Action::Custom);
        // `LowerUINT_TO_FP`: `v4i32` to `v4f32` is `cvtdq2ps` when the sign bit
        // is clear, else the mantissa-halves sequence.
        t.set_ops(&[ISD::UIntToFp], &[MVT::V4I32, MVT::V2I32], Action::Custom);
        // `LowerSCALAR_TO_VECTOR`: a byte or a word is widened to a dword for
        // `movd`.
        t.set_ops(&[ISD::ScalarToVector], &[MVT::V16I8, MVT::V8I16], Action::Custom);
        // `LowerMUL`: `v4i32` without `pmulld` is `pmuludq` on the even and the
        // odd lanes; `v2i64` without `pmullq` is three `pmuludq`.
        t.set_ops(&[ISD::Mul], &[MVT::V4I32, MVT::V16I8, MVT::V2I64], Action::Custom);
        // The pin's default for every vector type, then `LowerMULH`'s: the
        // high multiply is `pmulhw` for `v8i16` and a sequence for `v4i32`;
        // the rest is expanded (no node, so no divide by a constant of
        // `v2i64` is a multiply).
        let mulh = [ISD::MulHU, ISD::MulHS, ISD::UMulLoHi, ISD::SMulLoHi];
        t.set_ops(&mulh, &[MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64], Action::Expand);
        t.set_ops(&[ISD::MulHU, ISD::MulHS], &[MVT::V4I32, MVT::V16I8], Action::Custom);
        t.set_ops(&[ISD::MulHU, ISD::MulHS], &[MVT::V8I16], Action::Legal);
        // `LowerShift`: every 128-bit integer shift (`psllw`... by a constant
        // or a register, and the sequences for the rest; the 64-bit arithmetic
        // shift, `psraq` being AVX-512, is `srl`/`xor`/`sub`).
        t.set_ops(&[ISD::Shl, ISD::Srl, ISD::Sra], &[MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64], Action::Custom);
        // `ExpandReductions` (`getShuffleReduction`) makes a sum, `and`, `or`
        // or `xor` a shuffle and an operation a step, then
        // `extractelement`.
        t.set_ops(
            &[ISD::VecReduceAdd, ISD::VecReduceAnd, ISD::VecReduceOr, ISD::VecReduceXor],
            &[MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64],
            Action::Custom,
        );
        // The product and the wide minima and maxima stay `expandVecReduce`:
        // the spilled lanes folded as scalars. DEVIATE X86V4 (owner x86-m64,
        // exit 2027-03-31 or when the port of `ExpandReductions`'s
        // `getShuffleReduction` for them lands; measured 2026-12-01: no
        // kernel in the 31 native programs at O2/O3): the pin shuffles those
        // too (a vector multiply, `pcmpgt` and blend steps).
        t.set_ops(
            &[ISD::VecReduceMul, ISD::VecReduceSMax, ISD::VecReduceSMin, ISD::VecReduceUMax, ISD::VecReduceUMin],
            &[MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64],
            Action::Expand,
        );
        // The ones with a vector instruction (`pminub`, `pmaxub` on bytes,
        // `pminsw`, `pmaxsw` on words) are the shuffle ladder too.
        t.set_ops(&[ISD::VecReduceUMax, ISD::VecReduceUMin], &[MVT::V16I8], Action::Custom);
        t.set_ops(&[ISD::VecReduceSMax, ISD::VecReduceSMin], &[MVT::V8I16], Action::Custom);
        t
    }

    /// m16: the same constructor calls over the 386 register file, with `i16`
    /// pointers and the far pointer's type action.
    ///
    /// SD307 (structural, no cost): the pin has no 16-bit x86, so this table
    /// is the 32-bit one with `i16` pointers, not derived from a pin table;
    /// `tests/m16_coverage.rs` lists the functions that must stay selectable.
    pub fn x86_16(
        features: Features,
        ptr: MVT,
    ) -> TargetLowering {
        use ISD::*;
        let info = TargetLoweringInfo::x86_16();
        let mut t = if features.soft_float {
            Self::x86(info.with_soft_float(), features, ptr, false)
        } else {
            Self::x86(info, features, ptr, false)
        };
        t.set_positive_fp_constants();
        t.set_mulfix_masked_halves(MulfixMaskedHalves::AtOptsize);
        // DEVIATE SD542 (owner m16, exit 2027-03-31): the pin promotes an `i16`
        // trailing count to `i32` to avoid the 0x66 prefix; at m16 `i16` is the
        // native width and the promoted form is a dword scan plus a
        // dword spill. Measured 2026-12-29, promoted: 8 of 152 m16
        // bench cells larger and slower at every level (+32 to +36 B,
        // clocks to +0.7%), none better; the 244 -Os programs +16 B.
        if !features.bmi {
            t.set_ops(&[CtTz], &[MVT::I16], Action::Custom);
            t.set_ops(&[CtTzZeroPoison], &[MVT::I16], Action::Legal);
        }
        if !features.soft_float {
            return t;
        }
        // The x87 lowerings of a compare, a select and an extension have no
        // registers to work in: the type legalizer softens them first.
        t.set_ops(&[Select, SetCC, FpExtend], &[MVT::F32, MVT::F64], Action::Expand);
        t.set_ops(&[FpToSInt, FpToUInt, SIntToFp, UIntToFp], &[MVT::I8, MVT::I16, MVT::I32, MVT::I64], Action::Expand);
        // `RTLIB::ADD_F32` and the rest: compiler-rt's names.
        t.set_soft_float_libcall_names();
        t
    }

    /// AArch64: `initActions`, then the scalar integer arms of
    /// `AArch64TargetLowering::AArch64TargetLowering`
    /// ([L481](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L481)),
    /// in the pin's order. Floats, vectors, atomics, `i128` and the arms whose
    /// [`ISD`] node does not exist yet are not translated.
    ///
    /// A `Custom` arm names an operation the pin's `LowerOperation` handles;
    /// the legalizer must refuse it until that is translated, not expand it.
    pub fn aarch64(features: Aarch64Features) -> TargetLowering {
        use Action::*;
        use ISD::*;
        let mut t = TargetLowering::empty(TargetLoweringInfo::aarch64());
        t.sext_cheaper_i32_i64 = true;
        t.sdiv_pow2_cmov = vec![MVT::I32, MVT::I64];
        t.init_actions();
        let words = [MVT::I32, MVT::I64];
        // Custom lowerings (`LowerOperation`).
        t.set_ops(&[GlobalAddress, ConstantPool, JumpTable, DynamicStackAlloc], &[MVT::I64], Custom);
        // `setOperationAction(ISD::FRAMEADDR, MVT::i64, Custom)`.
        t.set_operation_action(FrameAddr, MVT::I64, Custom);
        t.set_ops(&[SetCC, BrCC, Select, SelectCC, Xor], &words, Custom);
        t.set_ops(&[BrCond, BrJT, BrInd], &[MVT::Other], Custom);
        t.set_ops(&[SetCCCarry], &[MVT::I64], Custom);
        // `AArch64InstrInfo.td`: `(trap)` is `BRK 1`, `(debugtrap)` is `BRK
        // 0xF000`.
        t.set_ops(&[Trap, DebugTrap], &[MVT::Other], Legal);
        t.set_ops(&[ShlParts, SraParts, SrlParts], &[MVT::I64], Custom);
        t.set_ops(&[BitReverse, CtLs], &words, Legal);
        t.set_ops(&[BuildPair], &[MVT::I64], Expand);
        // The 128-bit integer vectors (`LowerBUILD_VECTOR`,
        // `LowerVECTOR_SHUFFLE`, `LowerINSERT_VECTOR_ELT`); a node of a
        // type the target does not take never exists.
        let vectors = [MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64];
        let float_vectors = [MVT::V4F32, MVT::V2F64, MVT::V2F32];
        t.set_ops(&[BuildVector, VectorShuffle, InsertVectorElt], &vectors, Custom);
        t.set_ops(&[BuildVector, VectorShuffle, InsertVectorElt], &float_vectors, Custom);
        // `addTypeForNEON`: the shifts are lowered to `VSHL`/`VLSHR`/`VASHR`
        // (`LowerVectorSRA_SRL_SHL`).
        t.set_ops(&[Shl, Srl, Sra], &vectors, Custom);
        // `addTypeForNEON` does the same for the 64-bit vectors.
        t.set_ops(
            &[Shl, Srl, Sra, BuildVector, VectorShuffle, InsertVectorElt],
            &[MVT::V8I8, MVT::V4I16, MVT::V2I32],
            Custom,
        );
        // `addTypeForNEON`: `EXTRACT_VECTOR_ELT` is `Custom` for every NEON
        // vector (`LowerEXTRACT_VECTOR_ELT`: the 128-bit types as they are, a
        // 64-bit one widened first).
        t.set_ops(
            &[ExtractElement],
            &[
                MVT::V16I8,
                MVT::V8I16,
                MVT::V4I32,
                MVT::V2I64,
                MVT::V4F32,
                MVT::V2F64,
                MVT::V8I8,
                MVT::V4I16,
                MVT::V2I32,
                MVT::V2F32,
            ],
            Custom,
        );
        // `LowerMUL`: the widening multiplies (`SMULL`, `UMULL`); `v2i64` has
        // no multiply of its own.
        t.set_ops(&[Mul], &[MVT::V8I16, MVT::V4I32, MVT::V2I64, MVT::V4I16, MVT::V2I32], Custom);
        t.set_ops(&[FpToSInt, FpToUInt, SIntToFp, UIntToFp], &words, Custom);
        // L673..L687: the constrained forms of the scalar conversions are
        // `Custom` too, and so are `STRICT_FP_ROUND` (L704) and the `f64`
        // `STRICT_FP_EXTEND` (L876); the `f32` one is `Legal` (L872).
        t.set_ops(&[StrictFpToSInt, StrictFpToUInt, StrictSIntToFp, StrictUIntToFp], &words, Custom);
        // `AArch64TargetLowering` (L1637): no vector has an extending load or a
        // truncating store of another vector's memory type.
        for vt in MVT::vectors() {
            for mem in MVT::vectors() {
                for ext in [LoadExt::SExtLoad, LoadExt::ZExtLoad, LoadExt::ExtLoad] {
                    t.set_load_ext_action(ext, vt, mem, Expand);
                }
                t.set_trunc_store_action(vt, mem, Expand);
            }
        }
        // `AArch64TargetLowering` (L1515, L1526): the small vectors a D
        // register does not hold are loaded as a scalar and widened in
        // registers (`tryLowerSmallVectorExtLoad`), and `v4i8` is
        // stored by narrowing `v4i16` (`LowerTruncateVectorStore`).
        for (vt, mem) in [
            (MVT::V2I32, MVT::V2I8),
            (MVT::V2I64, MVT::V2I8),
            (MVT::V4I16, MVT::V4I8),
            (MVT::V4I32, MVT::V4I8),
            (MVT::V2I32, MVT::V2I16),
            (MVT::V2I64, MVT::V2I16),
        ] {
            for ext in [LoadExt::SExtLoad, LoadExt::ZExtLoad, LoadExt::ExtLoad] {
                t.set_load_ext_action(ext, vt, mem, Custom);
            }
        }
        t.set_trunc_store_action(MVT::V4I16, MVT::V4I8, Custom);
        // `initActions`: "Vector reduction default to expand". The float
        // kinds have no node here.
        let reductions = [
            VecReduceAdd,
            VecReduceMul,
            VecReduceAnd,
            VecReduceOr,
            VecReduceXor,
            VecReduceSMax,
            VecReduceSMin,
            VecReduceUMax,
            VecReduceUMin,
        ];
        t.set_ops(&reductions, &MVT::vectors().collect::<Vec<_>>(), Expand);
        // L1439: the NEON reductions are `LowerVECREDUCE`
        // ([L18443](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L18443)),
        // for the 128-bit types (the 64-bit ones are not types here); `v2i64`
        // has no min or max across lanes.
        t.set_ops(&[VecReduceAdd, VecReduceAnd, VecReduceOr, VecReduceXor], &vectors, Custom);
        t.set_ops(&[VecReduceSMax, VecReduceSMin, VecReduceUMax, VecReduceUMin], &vectors[..3], Custom);
        // `addDRType`'s `addTypeForNEON`: the 64-bit types reduce by `addv`,
        // `smaxv`... as well (`v2i32` has no across-lanes form).
        t.set_ops(
            &[VecReduceAdd, VecReduceSMax, VecReduceSMin, VecReduceUMax, VecReduceUMin],
            &[MVT::V8I8, MVT::V4I16],
            Custom,
        );
        // `v2i32` has no across-lanes form: `pair_reduce` (DEVIATE VEC10).
        t.set_ops(&[VecReduceAdd, VecReduceSMax, VecReduceSMin, VecReduceUMax, VecReduceUMin], &[MVT::V2I32], Custom);
        t.set_ops(&[VecReduceAnd, VecReduceOr, VecReduceXor], &[MVT::V8I8, MVT::V4I16, MVT::V2I32], Custom);
        // `addTypeForNEON`: the conversions of a vector are
        // `LowerVectorINT_TO_FP` and `LowerVectorFP_TO_INT`, by the
        // operand's type.
        // The 64-bit types are `addDRType`'s, each through `addTypeForNEON`:
        // their conversions are custom too (`v2i32` to `v2f64`:
        // `ushll`, `ucvtf`).
        let converted: Vec<MVT> = [MVT::V8I8, MVT::V4I16, MVT::V2I32].into_iter().chain(vectors).collect();
        t.set_ops(&[SIntToFp, UIntToFp], &converted, Custom);
        t.set_ops(&[FpToSInt, FpToUInt], &[MVT::V4F32, MVT::V2F64, MVT::V2F32], Custom);
        // `addTypeForNEON`: a compare is `LowerVSETCC`, a select a mask
        // expression (`ExpandVSELECT`), and the integer codes the compares
        // lack are made by swapping or inverting ("Let common code emit
        // inverted variants of compares we do support").
        let neon = [
            MVT::V16I8,
            MVT::V8I16,
            MVT::V4I32,
            MVT::V2I64,
            MVT::V4F32,
            MVT::V2F64,
            MVT::V2F32,
            MVT::V8I8,
            MVT::V4I16,
            MVT::V2I32,
        ];
        t.set_ops(&[SetCC], &neon, Custom);
        // `addTypeForNEON` (L2458): NEON has no divide or remainder.
        t.set_ops(&[UDiv, SDiv, URem, SRem], &neon, Expand);
        // `addTypeForNEON`'s `v1i64`/`v2i64`: "SMAX, SMIN, UMAX, UMIN" are
        // `LowerMinMax`.
        t.set_ops(&[SMax, SMin, UMax, UMin], &[MVT::V2I64], Custom);
        t.set_ops(&[Select, SelectCC, VSelect], &neon, Expand);
        for vt in neon.into_iter().filter(|vt| vt.element().is_some_and(|lane| !matches!(lane, MVT::F32 | MVT::F64))) {
            for cc in [CondCode::SetNe, CondCode::SetLe, CondCode::SetLt, CondCode::SetULe, CondCode::SetULt] {
                t.set_cond_code_action(cc, vt, Expand);
            }
        }
        t.set_ops(&[VAStart, VACopy, VAArg], &[MVT::Other], Custom);
        t.set_ops(&[VAEnd, StackSave, StackRestore], &[MVT::Other], Expand);
        // The pin asks for `STACKSAVE` at `MVT::Other`; here the node's value
        // type is asked.
        t.set_ops(&[StackSave], &[MVT::I64], Expand);
        t.set_ops(&[FShr, FShl], &words, Custom);
        t.set_ops(&[Rotl], &words, Expand);
        t.set_ops(&[MulHU, MulHS], &[MVT::I32], Expand);
        // `addTypeForNEON`'s loop ([L1465][pin]): the 128-bit vectors of 8 to
        // 32-bit lanes multiply high by `umull`/`umull2` and `uzp2`.
        //
        // [pin]:
        // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L1465
        t.set_ops(&[MulHU, MulHS], &[MVT::V16I8, MVT::V8I16, MVT::V4I32], Legal);
        t.set_ops(&[MulHU, MulHS], &[MVT::V2I64, MVT::V8I8, MVT::V4I16, MVT::V2I32], Expand);
        t.set_ops(
            &[UMulLoHi, SMulLoHi],
            &[MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64, MVT::V8I8, MVT::V4I16, MVT::V2I32],
            Expand,
        );
        t.set_ops(&[UMulLoHi, SMulLoHi], &words, Expand);
        if features.cssc {
            t.set_ops(&[CtPop, CtTz, Abs, SMax, UMax, SMin, UMin], &words, Legal);
            t.set_ops(&[CtPop, Parity], &[MVT::I128], Expand);
            t.set_ops(&[CtTz], &[MVT::I128], Expand);
        } else {
            // DEVIATE SD533 (exit: NEON `cnt` + `addv` when vector MIR lands):
            // the pin's `LowerCTPOP` is `Custom` (v8i8 `cnt`, `uaddlv`); with
            // no vector MIR the population count is the scalar
            // bit-twiddle (`expandCTPOP`), so that the node is
            // expanded, not refused.
            t.set_ops(&[CtPop], &words, Expand);
            t.set_ops(&[Abs], &words, Custom);
            t.set_ops(&[CtPop, Parity], &[MVT::I128], Custom);
            t.set_ops(&[Parity], &[MVT::I64], Custom);
        }
        t.set_ops(&[SDivRem, SRem, UDivRem, URem], &words, Expand);
        t.set_ops(&[SAddO, UAddO, SSubO, USubO, SMulO, UMulO], &words, Custom);
        t.set_ops(&[UAddOCarry, USubOCarry, SAddOCarry, SSubOCarry], &words, Custom);
        for vt in INTS {
            t.set_load_ext_action(LoadExt::SExtLoad, vt, MVT::I1, Expand);
        }

        // Scalar floats (`hasFPARMv8()`; `f16`, `bf16` and `f128` are not types
        // here).
        let floats = [MVT::F32, MVT::F64];
        // `setOperationAction({SETCC, BR_CC, SELECT, SELECT_CC}, {f32, f64},
        // Custom)`
        t.set_ops(&[SetCC, BrCC, Select, SelectCC], &floats, Custom);
        t.set_ops(&[StrictFSetCC, StrictFSetCCS], &floats, Custom);
        t.set_ops(&[FRem], &floats, LibCall);
        t.set_ops(&[FSin, FCos], &floats, Expand);
        // L829..L830
        t.set_ops(&[FPow], &floats, Expand);
        // TargetLoweringBase.cpp#L851: no instruction, so a call of libm's.
        t.set_ops(&[FExp, FExp2, FLog, FLog2, FAtan], &floats, Expand);
        // `isLongDoubleF128`: AAPCS64's `long double`.
        t.set_libm_libcall_names(MVT::F128);
        t.set_ops(&[FCopySign], &floats, Custom);
        t.set_ops(&[FpExtend], &[MVT::F32], Legal);
        t.set_ops(&[FpExtend], &[MVT::F64], Custom);
        t.set_ops(&[FpRound], &floats, Custom);
        t.set_ops(&[StrictFpExtend], &[MVT::F32], Legal);
        t.set_ops(&[StrictFpExtend], &[MVT::F64], Custom);
        t.set_ops(&[StrictFpRound], &floats, Custom);
        // AArch64ISelLowering.cpp L1015: "Basic strict FP operations are
        // legal" for f32 and f64 (f16 only with FullFP16), and the strict
        // rounding of L1000.
        t.set_ops(
            &[StrictFAdd, StrictFSub, StrictFMul, StrictFDiv, StrictFMA, StrictFSqrt, StrictFRint],
            &floats,
            Legal,
        );
        // L994..L1010: the roundings to an integer are instructions too.
        // DEVIATE ARM64-LROUND arm64-deviate 2027-03-13 (or when the dagisel
        // ids are regenerated with LROUND and LLROUND; review 2027-01-14):
        // the pin selects `fcvtas` for `lround`/`llround`; ours calls the
        // routine (before: a refusal), as the shared ids name no `LROUND`.
        // A call against one instruction; no counted cell moves.
        t.set_ops(&[FRint, LRint, LLRint], &floats, Legal);
        t.set_ops(&[BitCast], &[MVT::I16], Custom);
        for vt in floats {
            for mem in floats {
                t.set_load_ext_action(LoadExt::ExtLoad, vt, mem, Expand);
            }
        }
        t.set_trunc_store_action(MVT::F64, MVT::F32, Expand);

        // `f128` is a legal type (`FPR128`) without arithmetic: the operations
        // are RTLIB calls, the compares and selects and the conversions to and
        // from it are `Custom` (`LowerF128Call`).
        let quad = [MVT::F128];
        t.set_ops(&[FAdd, FSub, FMul, FDiv, FRem], &quad, LibCall);
        // The sign-bit operations are Expand, a rewrite of the bits
        // (`ExpandFNEG`); the others' expansion is libm's routine.
        // <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L641>
        t.set_ops(&[FAbs, FCopySign, FNeg], &quad, Expand);
        t.set_ops(&[FCos, FMA, FPow, FSin, FSqrt], &quad, Expand);
        t.set_ops(&[SetCC, BrCC, Select, SelectCC], &quad, Custom);
        t.set_ops(&[FpExtend], &quad, Custom);
        // `LowerSETCC` softens a strict compare on its own chain.
        t.set_ops(&[StrictFSetCC, StrictFSetCCS], &quad, Custom);

        // Atomics.
        let narrow = [MVT::I8, MVT::I16, MVT::I32, MVT::I64];
        // `TargetLoweringBase`: the success flag is a compare of the old value.
        t.set_ops(&[AtomicCmpSwapWithSuccess], &narrow, Expand);
        t.set_ops(&[AtomicCmpSwap], &[MVT::I128], Custom);
        let sub = if !features.lse && !features.outline_atomics { LibCall } else { Expand };
        t.set_ops(&[AtomicLoadSub], &words, sub);
        t.set_ops(&[AtomicLoadAnd], &words, Custom);
        if features.outline_atomics && !features.lse {
            t.set_ops(&[AtomicCmpSwap], &[MVT::I8, MVT::I16, MVT::I32, MVT::I64, MVT::I128], LibCall);
            t.set_ops(&[AtomicSwap, AtomicLoadAdd, AtomicLoadOr, AtomicLoadClr, AtomicLoadXor], &narrow, LibCall);
        }
        t.set_ops(&[Load, Store], &[MVT::I128], Custom);
        if features.lse2 {
            t.set_ops(&[AtomicLoad, AtomicStore], &[MVT::I128], Custom);
        }
        t
    }

    fn x86(
        types: TargetLoweringInfo,
        features: Features,
        ptr: MVT,
        is64: bool,
    ) -> TargetLowering {
        use Action::*;
        use ISD::*;
        let mut t = TargetLowering::empty(types);
        t.cmov = features.cmov;
        if features.cmov {
            t.sdiv_pow2_cmov = if is64 { vec![MVT::I16, MVT::I32, MVT::I64] } else { vec![MVT::I16, MVT::I32] };
        }
        t.init_actions();
        let ints = [MVT::I8, MVT::I16, MVT::I32];
        // `if (VT == MVT::i64 && !Subtarget.is64Bit()) continue;`
        let native: &[MVT] = if is64 { &[MVT::I8, MVT::I16, MVT::I32, MVT::I64] } else { &ints };
        let words: &[MVT] = if is64 { &[MVT::I32, MVT::I64] } else { &[MVT::I32] };
        let ints64 = [MVT::I8, MVT::I16, MVT::I32, MVT::I64];

        // The atomic read-modify-writes and the compare-exchange are Custom at
        // the widths the target has (`X86TargetLowering`:
        // `lowerAtomicArith`, `LowerCMP_SWAP`).
        t.set_ops(&[AtomicLoadAdd, AtomicLoadSub, AtomicLoadAnd, AtomicLoadOr, AtomicLoadXor], native, Custom);
        t.set_ops(&[AtomicCmpSwapWithSuccess], native, Custom);
        // `LowerATOMIC_FENCE`.
        t.set_ops(&[AtomicFence], &[MVT::Other], Custom);

        // L186..L203
        for vt in INTS {
            t.set_load_ext_action(LoadExt::SExtLoad, vt, MVT::I1, Promote);
        }
        for (vt, mem) in [
            (MVT::I64, MVT::I32),
            (MVT::I64, MVT::I16),
            (MVT::I64, MVT::I8),
            (MVT::I32, MVT::I16),
            (MVT::I32, MVT::I8),
            (MVT::I16, MVT::I8),
            (MVT::F64, MVT::F32),
        ] {
            t.set_trunc_store_action(vt, mem, Expand);
        }
        for vt in FLOATS {
            let action = if features.fp_status { Custom } else { Expand };
            t.set_cond_code_action(CondCode::SetOEq, vt, action);
            t.set_cond_code_action(CondCode::SetUNe, vt, action);
        }
        // L205..L240
        if features.cmov {
            t.set_ops(&[Abs], &native[1..], Custom);
        }
        t.set_ops(&[SSubSat], native, Custom);
        let shld = if features.shld_slow { Custom } else { Legal };
        t.set_ops(&[FShl, FShr], &[MVT::I8, MVT::I16], Custom);
        t.set_ops(&[FShl, FShr], words, shld);
        // L508: the double-width shifts (i64 at 32 bits)
        t.set_ops(&[ShlParts, SraParts, SrlParts], words, Custom);
        // L241..L300: the x87 conversions
        t.set_ops(&[UIntToFp], &[MVT::I8, MVT::I16], Promote);
        t.set_ops(&[UIntToFp], &[MVT::I32, MVT::I64], Custom);
        t.set_ops(&[SIntToFp], &[MVT::I8], Promote);
        t.set_ops(&[SIntToFp], &[MVT::I16, MVT::I32, MVT::I64], Custom);
        t.set_ops(&[FpToSInt], &[MVT::I8], Promote);
        t.set_ops(&[FpToSInt], &[MVT::I16, MVT::I32, MVT::I64], Custom);
        t.set_ops(&[FpToUInt], &[MVT::I8, MVT::I16], Promote);
        t.set_ops(&[FpToUInt], &[MVT::I32, MVT::I64], Custom);
        // The same arms for the constrained forms (L254..L299).
        t.set_ops(&[StrictUIntToFp], &[MVT::I8, MVT::I16], Promote);
        t.set_ops(&[StrictUIntToFp], &[MVT::I32, MVT::I64], Custom);
        t.set_ops(&[StrictSIntToFp], &[MVT::I8], Promote);
        t.set_ops(&[StrictSIntToFp], &[MVT::I16, MVT::I32, MVT::I64], Custom);
        t.set_ops(&[StrictFpToSInt], &[MVT::I8], Promote);
        t.set_ops(&[StrictFpToSInt], &[MVT::I16, MVT::I32, MVT::I64], Custom);
        t.set_ops(&[StrictFpToUInt], &[MVT::I8, MVT::I16], Promote);
        t.set_ops(&[StrictFpToUInt], &[MVT::I32, MVT::I64], Custom);
        // L473: a constrained compare is lowered by the target.
        t.set_ops(&[StrictFSetCC, StrictFSetCCS], &FLOATS, Custom);
        // L575, L789..L798, L854..L868: the constrained arithmetic and
        // conversions the x87 does itself.
        t.set_ops(&[StrictFpExtend], &[MVT::F64, MVT::F80], Legal);
        t.set_ops(&[StrictFAdd, StrictFSub, StrictFMul, StrictFDiv, StrictFpRound, StrictFSqrt], &FLOATS, Legal);
        // DEVIATE CFP3 (owner x87, exit 2027-01-31): `rint` is `frndint`, as
        // the plain one is (SD214); the pin expands both to a `rint` call.
        // Open: a target with a libm would take the call.
        t.set_ops(&[StrictFRint], &FLOATS, Legal);
        // L802..L804, L847: no FMA instruction (no FMA3 feature here)
        t.set_ops(&[FMA], &FLOATS, Expand);
        t.set_ops(&[LRound, LLRound], &[MVT::F80], LibCall);
        // L300-L303, L850: `lrint` of an x87 value is `fist`
        t.set_ops(&[LRint, LLRint], &[MVT::F32, MVT::F64, MVT::F80], Custom);
        // an i64 result at 32 bits is expanded after the same `fist`, as
        // FpToSInt's is
        t.set_ops(&[LRint, LLRint], &[MVT::I64], Custom);
        // L316
        if !features.sse2 {
            t.set_ops(&[BitCast], &[MVT::F32, MVT::I32], Expand);
            if is64 {
                t.set_ops(&[BitCast], &[MVT::F64, MVT::I64], Expand);
            }
        } else if !is64 {
            t.set_operation_action(BitCast, MVT::I64, Custom);
        }
        // L337..L370
        t.set_ops(&[MulHS, MulHU, SDiv, UDiv, SRem, URem], &ints64, Expand);
        // The pin divides an i8 or i16 by a constant with a widened multiply
        // (BuildSDIV finds neither MULHS nor SMUL_LOHI there); only i32
        // has the two-result multiply (`MUL32r`).
        t.set_ops(&[SMulLoHi, UMulLoHi], &[MVT::I8, MVT::I16], Expand);
        // At 64 bits BuildSDIV/BuildUDIV find no two-result multiply for an
        // `i32` either and widen it (`imul rax, rcx, 0xCCCCCCCD; shr rax,
        // 35`), where ours took the one-operand `mul ecx` (edx:eax).
        if is64 {
            t.set_ops(&[SMulLoHi, UMulLoHi], &[MVT::I32], Expand);
        }
        // fixed-point multiply is expanded by `expandFixedPointMul` (the base
        // default)
        t.set_ops(&[SMulFix], &[MVT::I8, MVT::I16, MVT::I32], Expand);
        t.set_operation_action(BrJT, MVT::Other, Expand);
        t.set_operation_action(BrCond, MVT::Other, Custom);
        t.set_ops(&[BrCC, SelectCC], &[MVT::F32, MVT::F64, MVT::F80, MVT::I8, MVT::I16, MVT::I32, MVT::I64], Expand);
        if is64 {
            t.set_operation_action(SignExtendInReg, MVT::I32, Legal);
        }
        t.set_ops(&[SignExtendInReg], &[MVT::I16, MVT::I8], Legal);
        t.set_operation_action(SignExtendInReg, MVT::I1, Expand);
        t.set_ops(&[FRem], &FLOATS, LibCall);
        // L372..L468: bit counts
        for op in [CtTz, CtTzZeroPoison] {
            t.set_operation_promoted_to_type(op, MVT::I8, MVT::I32);
            t.set_operation_promoted_to_type(op, MVT::I16, MVT::I32);
        }
        if !features.bmi {
            t.set_ops(&[CtTz], words, Custom);
            t.set_ops(&[CtTzZeroPoison], words, Legal);
        }
        if features.lzcnt {
            t.set_operation_promoted_to_type(CtLz, MVT::I8, MVT::I32);
            t.set_operation_promoted_to_type(CtLzZeroPoison, MVT::I8, MVT::I32);
        } else {
            t.set_ops(&[CtLz, CtLzZeroPoison], native, Custom);
        }
        t.set_ops(&[Parity], native, Custom);
        if features.popcnt {
            t.set_operation_promoted_to_type(CtPop, MVT::I8, MVT::I32);
            t.set_operation_promoted_to_type(CtPop, MVT::I16, MVT::I32);
        } else {
            t.set_ops(&[CtPop], &ints64, Custom);
        }
        // L469..L520
        if !features.movbe {
            t.set_operation_action(BSwap, MVT::I16, Expand);
        }
        t.set_ops(&[Select, SetCC], &FLOATS, Custom);
        t.set_ops(&[Select, SetCC], native, Custom);
        t.set_ops(&[ConstantPool, GlobalAddress, ExternalSymbol, JumpTable], &[ptr], Custom);
        if is64 {
            t.set_ops(&[ConstantPool, GlobalAddress, ExternalSymbol, JumpTable], words, Custom);
        }
        t.set_operation_action(Trap, MVT::Other, Legal);
        t.set_operation_action(DebugTrap, MVT::Other, Legal);
        t.set_operation_action(DynamicStackAlloc, ptr, Custom);
        // The pin expands these to a stack pointer copy; the same, as Custom.
        t.set_operation_action(StackSave, ptr, Custom);
        t.set_operation_action(StackRestore, MVT::Other, Custom);
        // L559..L566: 32-bit va_list is a pointer
        t.set_operation_action(VAStart, MVT::Other, Custom);
        t.set_ops(&[VAEnd, VACopy], &[MVT::Other], Expand);
        if features.sse2 {
            // L618..L674: f32 and f64 use SSE
            t.set_load_ext_action(LoadExt::ExtLoad, MVT::F64, MVT::F32, Expand);
            for vt in [MVT::F32, MVT::F64] {
                // ANDPD simulates FABS, XORP FNEG, ANDPD and ORPD FCOPYSIGN
                t.set_ops(&[FAbs, FNeg, FCopySign], &[vt], Custom);
                t.set_ops(&[FAdd, FSub], &[vt], Custom);
                // L1041: `SetFPMinMaxAction`
                t.set_ops(&[PseudoFMin, PseudoFMax], &[vt], Legal);
                // (no FSINCOS node here: nothing builds one)
                t.set_ops(&[FSin, FCos], &[vt], Expand);
                // The x87 sequences (`LN_Fp80` and its kin) take an x87
                // operand, not an XMM one: they run in `f80` and round back.
                // `log`, `exp` and `atan` are libm's, as in the pin (SSE2 is
                // x86-64 only here).
                t.set_ops(&[FLog, FLog2, FExp, FExp2, FAtan], &[vt], Expand);
                // The pin's `rint` of an SSE value, strict or not, is the
                // routine `rint`/`rintf` (`roundsd` needs SSE4.1); `frndint`
                // is the x87's, and this type is not in an x87 register.
                t.set_ops(&[FRint, StrictFRint], &[vt], Expand);
            }
            t.set_ops(&[FpExtend], &[MVT::F32, MVT::F64], Custom);
        } else {
            // L720..L760: x87 float classes (no SSE)
            for vt in [MVT::F32, MVT::F64] {
                t.set_ops(&[Undef, Poison], &[vt], Expand);
                t.set_operation_action(FCopySign, vt, Expand);
                t.set_operation_action(FLdexp, vt, Custom);
            }
        }
        // L806..L870: f80
        t.set_ops(&[Undef, Poison], &[MVT::F80], Expand);
        t.set_operation_action(FCopySign, MVT::F80, Expand);
        // `fscale` (FLDEXP-X87) wherever the x87 holds the value.
        t.set_operation_action(FLdexp, MVT::F80, Custom);
        // L936..L938: `pow` is the C library's
        t.set_ops(&[FPow], &[MVT::F32, MVT::F64, MVT::F80], Expand);
        t.keeps_f64_constants = features.sse2;
        t.set_libm_libcall_names(MVT::F80);
        // L764..L860: the x87 loads of 0.0 and 1.0 (`fldz`, `fld1`, and `fchs`)
        // L690..L706: SSE has only +0.0 (`xorps`, `xorpd`)
        for (vt, one, sign) in [
            (MVT::F32, 0x3F80_0000u128, 1u128 << 31),
            (MVT::F64, 0x3FF0_0000_0000_0000, 1u128 << 63),
            (MVT::F80, (0x3FFFu128 << 64) | (1u128 << 63), 1u128 << 79),
        ] {
            if features.sse2 && vt != MVT::F80 {
                t.add_legal_fp_immediate(vt, 0);
                continue;
            }
            for bits in [0, sign, one, one | sign] {
                t.add_legal_fp_immediate(vt, bits);
            }
        }
        // L2757..L2776
        t.set_ops(
            &[SAddO, UAddO, SSubO, USubO, SMulO, UMulO, UAddOCarry, USubOCarry, SAddOCarry, SSubOCarry, SetCCCarry],
            native,
            Custom,
        );
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lowering::TypeAction;

    fn a64() -> TargetLowering {
        TargetLowering::aarch64(Aarch64Features::default())
    }

    /// `initActions` expands every constrained node: a selector that finds a
    /// `STRICT_FADD` legal by default would emit it unchained. Before the
    /// default, a target that sets nothing read `Legal`. arm64 customizes the
    /// scalar conversions and `STRICT_FP_ROUND` and leaves the rest expanded
    /// (`AArch64ISelLowering.cpp` L673..L705).
    #[test]
    fn a_constrained_node_is_expanded_until_a_target_makes_it_legal() {
        let t = a64();
        for op in [ISD::StrictFAdd, ISD::StrictFSqrt, ISD::StrictFMA] {
            for vt in [MVT::F32, MVT::F64] {
                assert_eq!(t.operation_action(op, EVT::Simple(vt)), Action::Legal, "{op:?} {vt:?}");
            }
            assert_eq!(t.operation_action(op, EVT::Simple(MVT::F80)), Action::Expand, "{op:?}");
        }
        assert_eq!(t.operation_action(ISD::StrictFpRound, EVT::Simple(MVT::F80)), Action::Expand);
        for op in [ISD::StrictFpToSInt, ISD::StrictUIntToFp] {
            assert_eq!(t.operation_action(op, EVT::Simple(MVT::I32)), Action::Custom, "{op:?}");
            assert_eq!(t.operation_action(op, EVT::Simple(MVT::I8)), Action::Expand, "{op:?}");
        }
        for vt in [MVT::F32, MVT::F64] {
            assert_eq!(t.operation_action(ISD::StrictFpRound, EVT::Simple(vt)), Action::Custom, "{vt:?}");
        }
    }

    /// `initActions` expands the in-register sign extension of every vector
    /// type. x86 set none, so a `<16 x i1>` phi (a mask live across blocks,
    /// promoted to `v16i8`) stopped the compile with
    /// `CannotSelect("SignExtendInReg")`, as an unrolled early-exit byte
    /// compare did.
    #[test]
    fn a_vector_sign_extend_in_reg_is_expanded_on_every_target() {
        let x86 = TargetLowering::x86_64_vectors(Features::default(), MVT::I64);
        for t in [&x86, &a64()] {
            for vt in [MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64] {
                assert_eq!(t.operation_action(ISD::SignExtendInReg, EVT::Simple(vt)), Action::Expand, "{vt:?}");
            }
        }
    }

    /// x86 expands the divide and remainder of every vector type (SSE2 has
    /// none). It set no action, so `a / b` of a `<4 x i32>` stopped the compile
    /// with `CannotSelect("SDiv")`.
    #[test]
    fn x86_expands_the_division_of_every_vector() {
        let x86 = TargetLowering::x86_64_vectors(Features::default(), MVT::I64);
        for vt in [MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64, MVT::V4I16, MVT::V2I32, MVT::V8I32] {
            for op in [ISD::SDiv, ISD::UDiv, ISD::SRem, ISD::URem] {
                assert_eq!(x86.operation_action(op, EVT::Simple(vt)), Action::Expand, "{op:?} {vt:?}");
            }
        }
    }

    /// x86 expands the counts, the byte swap, the bit reversal and the
    /// absolute value of every vector type (no SSE2 form is translated); they
    /// were `CannotSelect("CtPop")` and the like.
    #[test]
    fn x86_expands_the_counts_swap_reversal_and_abs_of_every_vector() {
        let x86 = TargetLowering::x86_64_vectors(Features::default(), MVT::I64);
        for vt in [MVT::V16I8, MVT::V8I16, MVT::V4I32, MVT::V2I64, MVT::V4I16, MVT::V8I32] {
            for op in [ISD::CtPop, ISD::CtLz, ISD::CtTz, ISD::BSwap, ISD::BitReverse, ISD::Abs] {
                assert_eq!(x86.operation_action(op, EVT::Simple(vt)), Action::Expand, "{op:?} {vt:?}");
            }
        }
    }

    /// SSE2 has the saturating byte and word arithmetic; the rest of the
    /// vector types are expanded. They were `Emit(Unmapped("PADDUSWrm"))`,
    /// `CannotSelect("UAddSat")` and the like.
    #[test]
    fn x86_expands_the_vector_saturating_arithmetic_it_has_no_instruction_for() {
        let x86 = TargetLowering::x86_64_vectors(Features::default(), MVT::I64);
        for op in [ISD::SAddSat, ISD::UAddSat, ISD::SSubSat, ISD::USubSat] {
            for vt in [MVT::V16I8, MVT::V8I16] {
                assert_eq!(x86.operation_action(op, EVT::Simple(vt)), Action::Legal, "{op:?} {vt:?}");
            }
            for vt in [MVT::V4I32, MVT::V2I64, MVT::V4I16, MVT::V8I8, MVT::V8I32] {
                assert_eq!(x86.operation_action(op, EVT::Simple(vt)), Action::Expand, "{op:?} {vt:?}");
            }
        }
    }

    /// SSE2 has the byte minimum and maximum unsigned and the word ones
    /// signed; every other vector one is a compare and a select. They were
    /// `CannotSelect("SMin")` and the like.
    #[test]
    fn x86_expands_the_vector_minima_and_maxima_it_has_no_instruction_for() {
        let x86 = TargetLowering::x86_64_vectors(Features::default(), MVT::I64);
        let action = |op, vt| x86.operation_action(op, EVT::Simple(vt));
        for op in [ISD::SMin, ISD::SMax] {
            assert_eq!(action(op, MVT::V8I16), Action::Legal);
            for vt in [MVT::V16I8, MVT::V4I32, MVT::V2I64, MVT::V4I16, MVT::V8I32] {
                assert_eq!(action(op, vt), Action::Expand, "{op:?} {vt:?}");
            }
        }
        for op in [ISD::UMin, ISD::UMax] {
            assert_eq!(action(op, MVT::V16I8), Action::Legal);
            for vt in [MVT::V8I16, MVT::V4I32, MVT::V2I64, MVT::V8I8, MVT::V16I16] {
                assert_eq!(action(op, vt), Action::Expand, "{op:?} {vt:?}");
            }
        }
    }

    /// The x87 does constrained arithmetic and the widening itself; the
    /// integer conversions and the compares are the target's own code, and a
    /// remainder or a fused multiply-add stays expanded (`X86ISelLowering.cpp`
    /// L254..L299, L473, L789..L868).
    #[test]
    fn the_x87_target_legalizes_constrained_arithmetic_and_customizes_the_rest() {
        let t = TargetLowering::x86_32(Features::default(), MVT::I32);
        let at = |op, vt| t.operation_action(op, EVT::Simple(vt));
        for vt in [MVT::F32, MVT::F64, MVT::F80] {
            assert_eq!(at(ISD::StrictFAdd, vt), Action::Legal, "{vt:?}");
            assert_eq!(at(ISD::StrictFDiv, vt), Action::Legal, "{vt:?}");
            assert_eq!(at(ISD::StrictFpRound, vt), Action::Legal, "{vt:?}");
            assert_eq!(at(ISD::StrictFSetCCS, vt), Action::Custom, "{vt:?}");
            assert_eq!(at(ISD::StrictFRem, vt), Action::Expand, "{vt:?}");
            assert_eq!(at(ISD::StrictFMA, vt), Action::Expand, "{vt:?}");
        }
        assert_eq!(at(ISD::StrictFpExtend, MVT::F80), Action::Legal);
        assert_eq!(at(ISD::StrictSIntToFp, MVT::I32), Action::Custom);
        assert_eq!(at(ISD::StrictSIntToFp, MVT::I8), Action::Promote);
        assert_eq!(at(ISD::StrictFpToSInt, MVT::I16), Action::Custom);
    }

    #[test]
    fn a_function_tuned_for_size_calls_the_size_routine() {
        let mut t = TargetLowering::empty(TargetLoweringInfo::aarch64());
        t.set_libcall_name(ISD::UDiv, MVT::I64, "__fast");
        t.set_size_libcall_name(ISD::UDiv, MVT::I64, "__small");
        t.set_libcall_name(ISD::SDiv, MVT::I64, "__only");
        assert_eq!(t.libcall_name(ISD::UDiv, EVT::I64), Some("__fast"));
        t.set_opt_for_size(true);
        assert_eq!(t.libcall_name(ISD::UDiv, EVT::I64), Some("__small"));
        assert_eq!(t.libcall_name(ISD::SDiv, EVT::I64), Some("__only"), "no size routine: the one routine");
    }

    /// z80 prices the shift routines against the inline shifts in a function
    /// that is not tuned for size (`set_force_shift_calls`): -O1 call_keeps
    /// 1876 B -> 1473 B. The switch is off for every other target and
    /// for z80 outside that form; on, it makes shifts (not other ops) take the
    /// size routine and the size threshold, as a function tuned for size
    /// does.
    #[test]
    fn forced_shift_calls_move_shifts_only_and_default_off_changes_nothing() {
        let build = |force: bool| {
            let mut t = TargetLowering::empty(TargetLoweringInfo::aarch64());
            t.set_size_shift_call(8, 10);
            t.set_libcall_name(ISD::Shl, MVT::I32, "__fast_shl");
            t.set_size_libcall_name(ISD::Shl, MVT::I32, "__small_shl");
            t.set_libcall_name(ISD::Mul, MVT::I32, "__fast_mul");
            t.set_size_libcall_name(ISD::Mul, MVT::I32, "__small_mul");
            t.set_force_shift_calls(force);
            t
        };
        let (off, on) = (build(false), build(true));
        // by 13 bits of 32 with 8-bit granules: (4 - 1) * 5 = 15 >= 10
        assert!(!off.calls_for_size_shift(13, 32) && on.calls_for_size_shift(13, 32));
        assert_eq!(off.libcall_name(ISD::Shl, EVT::I32), Some("__fast_shl"));
        assert_eq!(on.libcall_name(ISD::Shl, EVT::I32), Some("__small_shl"));
        for t in [&off, &on] {
            assert_eq!(t.libcall_name(ISD::Mul, EVT::I32), Some("__fast_mul"), "a multiply keeps the speed routine");
        }
        // sized functions are unchanged by the switch
        let mut sized = build(false);
        sized.set_opt_for_size(true);
        assert!(sized.calls_for_size_shift(13, 32));
        assert_eq!(sized.libcall_name(ISD::Mul, EVT::I32), Some("__small_mul"));
    }

    /// z80's 64-bit size shift routine takes a variable amount
    /// (`set_size_variable_libcall_name`) and is slower than the speed one
    /// by a factor of 3: a forced shift call at -O1 (`set_force_shift_calls`)
    /// took it, so call_cleanup_keeps_pair was 88 B smaller and 523k T
    /// slower. Only a function tuned for size takes it, and a constant
    /// amount never does.
    #[test]
    fn a_variable_only_size_routine_is_for_size_tuned_functions_alone() {
        let build = |force: bool, size: bool| {
            let mut t = TargetLowering::empty(TargetLoweringInfo::aarch64());
            t.set_libcall_name(ISD::Shl, MVT::I64, "__fast_shl");
            t.set_size_variable_libcall_name(ISD::Shl, MVT::I64, "__small_shl");
            t.set_force_shift_calls(force);
            t.set_opt_for_size(size);
            t
        };
        assert_eq!(
            build(true, false).libcall_name(ISD::Shl, EVT::I64),
            Some("__fast_shl"),
            "forced: the speed routine"
        );
        assert_eq!(build(false, true).libcall_name(ISD::Shl, EVT::I64), Some("__small_shl"), "sized: the size routine");
        assert!(!build(false, true).has_size_libcall_name(ISD::Shl, EVT::I64), "a constant amount has no size call");
    }

    /// `PSEUDO_FMIN`/`FMAX` are Expand unless the target says otherwise
    /// (TargetLoweringBase.cpp#L864). They defaulted to Legal, so
    /// `combineSelectToPseudoMinMax` made a node wasm32 could not select
    /// (jpeg_single, stft_single: `CannotSelect("PseudoFMin")`). Only x86 with
    /// SSE has `minss`/`maxss`.
    #[test]
    fn the_pseudo_min_max_is_expand_except_on_x86_sse() {
        let sse = Features { sse2: true, ..Features::default() };
        let tables = [
            ("aarch64", a64(), Action::Expand),
            ("x86_32 x87", TargetLowering::x86_32(Features::default(), MVT::I32), Action::Expand),
            ("x86_64 sse2", TargetLowering::x86_64(sse, MVT::I64), Action::Legal),
            ("x86_64 vectors", TargetLowering::x86_64_vectors(sse, MVT::I64), Action::Legal),
        ];
        for (name, t, want) in tables {
            for op in [ISD::PseudoFMin, ISD::PseudoFMax] {
                // `x86_64` has no vector registers, so only the scalars read.
                let vectors: &[MVT] = if name == "x86_64 sse2" { &[] } else { &[MVT::V4F32, MVT::V2F64] };
                for &vt in [MVT::F32, MVT::F64].iter().chain(vectors) {
                    assert_eq!(t.operation_action(op, EVT::from(vt)), want, "{name} {op:?} {vt:?}");
                }
            }
        }
    }

    /// An x86 table's `i8` set-cc result and `i8` register class were the
    /// only ones: AArch64 compares into an `i32` and has no `i8` register.
    #[test]
    fn aarch64_has_only_word_registers_and_an_i32_compare() {
        let t = a64();
        assert_eq!(t.types.type_conversion(EVT::I8), (TypeAction::PromoteInteger, EVT::I32));
        assert_eq!(t.types.type_conversion(EVT::I16), (TypeAction::PromoteInteger, EVT::I32));
        assert_eq!(t.types.type_conversion(EVT::I64).0, TypeAction::Legal);
        assert_eq!(t.types.type_conversion(EVT::Simple(MVT::I128)).0, TypeAction::ExpandInteger);
        assert_eq!(t.types.set_cc_result_type(EVT::I64), EVT::I32);
    }

    /// The pin marks SETCC, BR_CC and SELECT_CC `Custom` for `i32` and `i64`.
    /// A table that left them `Legal` would let the legalizer pass them on
    /// to a selector that has no pattern for them.
    #[test]
    fn aarch64_compares_are_custom_and_division_remainders_expand() {
        let t = a64();
        for op in [ISD::SetCC, ISD::BrCC, ISD::SelectCC, ISD::Select] {
            assert_eq!(t.operation_action(op, EVT::I32), Action::Custom, "{op:?}");
        }
        for op in [ISD::SetCC, ISD::BrCC, ISD::SelectCC, ISD::Select] {
            assert_eq!(t.operation_action(op, EVT::Simple(MVT::F64)), Action::Custom, "{op:?} f64");
        }
        assert_eq!(t.operation_action(ISD::SRem, EVT::I32), Action::Expand);
        assert_eq!(t.operation_action(ISD::SDiv, EVT::I32), Action::Legal);
        assert_eq!(t.operation_action(ISD::Add, EVT::I64), Action::Legal);
        assert_eq!(t.operation_action(ISD::MulHU, EVT::I32), Action::Expand);
        assert_eq!(t.operation_action(ISD::MulHU, EVT::I64), Action::Legal);
    }

    /// Without LSE the read-modify-writes are helper calls (or an LL/SC loop
    /// when outlining is off); with it they are instructions.
    #[test]
    fn aarch64_atomics_follow_lse_and_outlining() {
        let plain = a64();
        assert_eq!(plain.operation_action(ISD::AtomicLoadSub, EVT::I32), Action::LibCall);
        assert_eq!(plain.operation_action(ISD::AtomicLoadAnd, EVT::I64), Action::Custom);
        let lse = TargetLowering::aarch64(Aarch64Features { lse: true, ..Default::default() });
        assert_eq!(lse.operation_action(ISD::AtomicLoadSub, EVT::I32), Action::Expand);
        let outlined = TargetLowering::aarch64(Aarch64Features { outline_atomics: true, ..Default::default() });
        assert_eq!(outlined.operation_action(ISD::AtomicCmpSwap, EVT::I8), Action::LibCall);
        assert_eq!(outlined.operation_action(ISD::AtomicSwap, EVT::I64), Action::LibCall);
    }

    /// Scalar float arms: `frem` is a libcall, `fsin` expands, a double
    /// extends by hand and a single is free.
    #[test]
    fn aarch64_float_arms() {
        let t = a64();
        assert_eq!(t.operation_action(ISD::FRem, EVT::Simple(MVT::F64)), Action::LibCall);
        assert_eq!(t.operation_action(ISD::FSin, EVT::Simple(MVT::F32)), Action::Expand);
        assert_eq!(t.operation_action(ISD::FpExtend, EVT::Simple(MVT::F32)), Action::Legal);
        assert_eq!(t.operation_action(ISD::FpExtend, EVT::Simple(MVT::F64)), Action::Custom);
    }

    /// CSSC turns scalar `ctpop` into one instruction; without it the node
    /// is expanded until vector MIR lands (DEVIATE SD533), not `Custom`.
    #[test]
    fn aarch64_ctpop_follows_cssc() {
        assert_eq!(a64().operation_action(ISD::CtPop, EVT::I32), Action::Expand);
        let cssc = TargetLowering::aarch64(Aarch64Features { cssc: true, ..Default::default() });
        assert_eq!(cssc.operation_action(ISD::CtPop, EVT::I32), Action::Legal);
    }

    /// The action tables were std maps: SipHash on every `(op, type)` asked.
    /// Does not compile for any other hasher.
    #[test]
    fn test_action_tables_are_keyed_with_the_fixed_key_hasher() {
        let table = TargetLowering::empty(TargetLoweringInfo::new(&[MVT::I32], false));
        let _: &llrm_support::hash::HashMap<(ISD, MVT), Action> = &table.maps.operations;
    }

    /// A per-function copy of the cached table deep-copied eight hash maps
    /// (10.8 M of tiny600's 1 644 M instructions at -O0). The copy shares them
    /// until it sets an action, and then leaves the original alone.
    #[test]
    fn test_a_table_copy_shares_its_maps_until_written() {
        let base = TargetLowering::x86_32(Features::default(), MVT::I32);
        let mut copy = base.clone();
        assert!(copy.shares_maps_with(&base), "clone deep-copied the action maps");
        let before = base.operation_action(ISD::Add, EVT::I32);
        copy.set_operation_action(ISD::Add, MVT::I32, Action::Expand);
        assert!(!copy.shares_maps_with(&base));
        assert_eq!(copy.operation_action(ISD::Add, EVT::I32), Action::Expand);
        assert_eq!(base.operation_action(ISD::Add, EVT::I32), before, "write reached the original");
    }
}
