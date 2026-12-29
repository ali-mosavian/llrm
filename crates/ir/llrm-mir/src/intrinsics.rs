//! The LLVM intrinsics MIR uses, as `Intrinsics.td` states them: each one's
//! name, signature and attributes. The parser gives a declaration its
//! attributes, as LLVM does on creating it; the verifier checks its
//! signature; the interpreter runs it.

use crate::Operand;
use crate::context::{ConstantKind, Context, mask};
use crate::intrinsic_attrs;
use crate::module::Function;
use crate::opcode::{Attribute, BinaryOp};
use crate::types::{FloatKind, Type, TypeId, Types};

/// The constant length (or cell count) operand of a memory intrinsic: a size,
/// so unsigned at the width of its own type. Every reader of the operand asks
/// this one, none sign-extends it: a 16-bit 40000 is not -25536.
pub fn length(
    context: &Context,
    operand: Operand,
) -> Option<u64> {
    let Operand::Constant(id) = operand else { return None };
    let constant = context.get(id);
    let ConstantKind::Int(bits) = constant.kind else { return None };
    u64::try_from(bits & mask(context.types.int_bits(constant.ty)?)).ok()
}

/// The operation of an `llvm.vector.reduce.*`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ReduceKind {
    Add,
    Mul,
    And,
    Or,
    Xor,
    SMax,
    SMin,
    UMax,
    UMin,
    FAdd,
    FMul,
}

impl ReduceKind {
    /// Whether the operation is on floats, and so has a start operand.
    pub fn is_float(self) -> bool {
        matches!(self, Self::FAdd | Self::FMul)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Intrinsic {
    /// `llvm.{s,u}{add,sub,mul}.with.overflow`: the wrapped result, and
    /// whether it overflowed.
    WithOverflow {
        op: BinaryOp,
        signed: bool,
    },
    /// `llvm.{s,u}{add,sub}.sat`: the result clamped to the type's range
    /// rather than wrapped.
    Saturating {
        op: BinaryOp,
        signed: bool,
    },
    /// `llvm.{s,u}{max,min}`.
    MinMax {
        signed: bool,
        max: bool,
    },
    /// `llvm.smul.fix` and `llvm.sdiv.fix`: signed fixed point with as many
    /// fraction bits as the third argument says.
    Fixed {
        divide: bool,
    },
    /// `llvm.umul.fix` and `llvm.{s,u}mul.fix.sat`: as `smul.fix`, unsigned
    /// or clamped to the range rather than wrapped.
    FixedMul {
        signed: bool,
        saturating: bool,
    },
    /// `llvm.{s,u}shl.sat`: the first argument shifted left by the second,
    /// clamped to the range rather than wrapped.
    ShiftSat {
        signed: bool,
    },
    /// `llvm.ctlz`, `llvm.cttz` and `llvm.ctpop`.
    BitCount(BitCount),
    /// `llvm.ptrmask`: the pointer with the bits the mask clears cleared.
    PtrMask,
    /// `llvm.bswap`: the bytes of its argument in the opposite order.
    ByteSwap,
    /// `llvm.bitreverse`: the bits of its argument in the opposite order.
    BitReverse,
    /// `llvm.fshl` and `llvm.fshr`: the concatenation of the first two
    /// arguments shifted by the third modulo the width, the high half
    /// (`fshl`) or the low half (`fshr`) kept. Both arguments the same value,
    /// a rotate.
    FunnelShift {
        left: bool,
    },
    /// `llvm.abs`: the absolute value; the second argument says whether the
    /// minimum value, which has none, is poison.
    Abs,
    /// `llvm.scmp` and `llvm.ucmp`: -1, 0 or 1 as the first argument is less
    /// than, equal to or greater than the second, in the result's integer type.
    Compare {
        signed: bool,
    },
    FMulAdd,
    /// `llvm.fma`: `x * y + z` with one rounding.
    Fma,
    /// `llvm.ldexp`: `x * 2^n`, `n` an integer of any width.
    Ldexp,
    /// `llvm.powi`: `x` to an integer power.
    Powi,
    /// `llvm.frexp`: `{ m, e }` with `x = m * 2^e` and `m` in `[0.5, 1)`.
    Frexp,
    /// `llvm.modf`: `{ fraction, integral }`, both with the sign of the input.
    Modf,
    /// `llvm.vector.reduce.*`: the lanes of its vector argument combined by
    /// one operation. The float forms (`fadd`, `fmul`) take the value the
    /// result starts from first, and add the lanes in order unless the call
    /// carries the `reassoc` fast-math flag.
    VectorReduce(ReduceKind),
    /// `llvm.copysign`: the first argument with the second's sign.
    CopySign,
    /// `llvm.is.fpclass`: whether the float is of one of the classes the
    /// constant second argument (an `FPClassTest` mask) names.
    IsFpClass,
    /// `llvm.fabs`, `llvm.sqrt` and their kin: a function of one float.
    Unary(FloatFunction),
    /// `llvm.pow`, `llvm.atan2`, `llvm.minnum` and `llvm.maxnum`: a function
    /// of two floats.
    Binary(FloatBinary),
    /// Rounds to an integer as the rounding mode says: by default, to
    /// nearest, ties to even.
    LRint,
    /// `llvm.lround`: rounds to the nearest integer, ties away from zero.
    LRound,
    /// `llvm.experimental.fp{to}{s,u}i.checked` (no LLVM counterpart; DEVIATE
    /// FPTOINT-CHECKED): the float toward zero as an integer of the
    /// result's width, and whether it fits that integer (NaN and a float
    /// past the range do not). The value is unspecified where it does not
    /// fit, and no instruction faults.
    FpToIntChecked {
        signed: bool,
    },
    /// `llvm.llrint`: `LRint` with a `long long` result, which a target
    /// without the instruction calls `llrint` for.
    LLRint,
    /// `llvm.llround`: `LRound` with a `long long` result.
    LLRound,
    MemSet,
    /// `llvm.experimental.memset.pattern`: its first argument's cells, as many
    /// as the third says and as wide as the second, each become the second.
    MemSetPattern,
    /// `llvm.memcpy`: as many bytes from its second argument to its first as
    /// its third says, byte for byte. A byte the source never wrote stays
    /// only that byte undefined; the two do not overlap.
    MemCpy,
    /// `llvm.memmove`: as `memcpy`, where the two may overlap: every byte
    /// read is as it was before the call.
    MemMove,
    LifetimeStart,
    LifetimeEnd,
    /// `llvm.invariant.start`: from here the memory its second argument
    /// reaches, as far as the constant first one says (-1: the whole object),
    /// is never written, until the `invariant.end` of its result or the end of
    /// the program. Returns the pointer-typed scope that ends it. A pass may
    /// use it and no code runs it.
    InvariantStart,
    /// `llvm.invariant.end`: ends the scope its first argument, an
    /// `invariant.start`'s result, began, over the same size and memory.
    InvariantEnd,
    /// `llvm.assume`: its condition holds here, which a pass may use and no
    /// code checks. Undefined where it does not.
    Assume,
    /// `llvm.is.constant`: whether its argument is a constant once the
    /// optimizer is done, which `lower-constant-intrinsics` decides and
    /// removes (LowerConstantIntrinsics.cpp); no code runs it. Only the
    /// integer overload is known here.
    IsConstant,
    /// `llvm.objectsize`: the bytes from a pointer to the end of its object,
    /// or the unknown answer (all ones, zero where the minimum is asked),
    /// which `lower-constant-intrinsics` decides and removes; no code runs it.
    ObjectSize,
    /// `llvm.prefetch`: a hint to bring an address into the cache; no code is
    /// needed where the target has no prefetch instruction.
    Prefetch,
    /// `llvm.trap`: the program stops here (`ud2` on x86); control does not
    /// continue.
    Trap,
    /// `llvm.debugtrap`: a breakpoint (`int3` on x86).
    DebugTrap,
    /// `llvm.ubsantrap`: stops with the sanitizer's check kind (`ud1
    /// kind(%eax), %eax` on x86, `X86MCInstLower.cpp` `UBSAN_UD1`); not
    /// translated.
    UbsanTrap,
    /// `llvm.fake.use`: keeps its operands live for a debugger at `-Og`; no
    /// code runs it.
    FakeUse,
    /// `llvm.experimental.noalias.scope.decl`: a scope of `!alias.scope` and
    /// `!noalias` starts here and lives for one run of the code around it; a
    /// pass that copies the code gives the copy its own. MIR has no metadata
    /// call operand, so the call has none and its scope list is the
    /// `!noalias.scope.decl` attachment. No code runs it.
    NoAliasScopeDecl,
    /// `llvm.experimental.constrained.*` (`ConstrainedFPIntrinsic`): the
    /// operation under the rounding mode and exception behaviour its
    /// `metadata` arguments name. Ordered with every other call that touches
    /// the floating-point environment (`memory(inaccessiblemem: readwrite)`);
    /// never folded, merged or moved by a pass.
    Constrained(ConstrainedOp),
    /// `llvm.expect`: its first argument, which the second says it is expected
    /// to be: a hint `lower-expect` turns into branch weights and removes
    /// (LowerExpectIntrinsic.cpp); no code runs it.
    Expect,
    /// `llvm.set.loop.iterations`: the loop that follows runs its argument's
    /// count of iterations (HardwareLoops.cpp); a target that has no counter
    /// register lowers it to nothing.
    SetLoopIterations,
    /// `llvm.test.set.loop.iterations`: as `set.loop.iterations`, and whether
    /// the count is not zero, which lets it guard a loop that may run no
    /// iteration.
    TestSetLoopIterations,
    /// `llvm.start.loop.iterations`: as `set.loop.iterations`, and its
    /// argument again, to be carried round the loop by a phi.
    StartLoopIterations,
    /// `llvm.loop.decrement.reg`: its first argument, the iterations still to
    /// run, less its second: the next value of the phi that carries them.
    LoopDecrementReg,
    /// `llvm.loop.decrement`: takes its argument off the loop counter and
    /// says whether the loop goes on. Only a target that opts in to hardware
    /// loops has one.
    LoopDecrement,
    /// `llrm.noalias`: its argument, which it, and what is based on it, is
    /// reached by no pointer that is not, while anything based on it is used:
    /// C's `restrict`, said of a loop's pointers by the pass that tested that
    /// the bytes they reach do not meet. A pass may use it and no code runs it.
    Restrict,
    /// An I/O port's value, read: a target intrinsic, as `llvm.x86.*` are.
    PortIn,
    /// A value written to an I/O port.
    PortOut,
    /// The bytes between two pointers into one object, as a wrapping integer:
    /// a target's own, where a pointer's integer form is not its address.
    PtrDiff,
    /// The far pointer naming the same byte as its huge argument, its offset
    /// as low as the selector allows: a target's own window over the bytes
    /// from there that no displacement carries out of (`Machine::huge_window`).
    Window,
    /// `llvm.va_start`: the list its argument points to made to point at
    /// the calling function's first variadic argument.
    VaStart,
    /// `llrm.vararg.address`: the address of the calling function's first
    /// variadic argument, the value `va_start` writes into a list that is one
    /// pointer (DEVIATE VASTART-PROMOTE).
    VarargAddress,
    /// `llvm.va_end`: the list its argument points to is no longer read. It
    /// does nothing where the list owns no resource.
    VaEnd,
    /// `llvm.va_copy`: the list the second argument points to, copied to the
    /// first.
    VaCopy,
    /// `llvm.stacksave`: the stack pointer, to give back to `stackrestore`.
    StackSave,
    /// `llvm.stackrestore`: the stack pointer `stacksave` returned made the
    /// stack pointer again, releasing what was allocated since.
    StackRestore,
    /// `llvm.frameaddress`: the frame register of the frame `depth` callers up.
    FrameAddress,
    /// Inline machine code, laid down where it is called: its name carries
    /// the bytes, and each argument is a frame place whose displacement it
    /// reads at a byte offset the name gives. It answers what it leaves in
    /// dx:ax, and may read, write or clobber anything.
    Code,
    /// Inline assembly that declares its registers: its name carries the
    /// bytes and the 16-bit registers it reads, answers and changes, each
    /// argument going in one and each result coming out of one, in order.
    /// It has side effects, and its bytes jump nowhere outside themselves.
    Asm,
}

/// Metadata on a `llvm.memmove` call saying which way its copy may run, as the
/// pass that made it proved: ascending addresses, or descending. Without
/// either, lowering compares the two pointers itself.
pub const FORWARD: &str = "llrm.forward";
pub const BACKWARD: &str = "llrm.backward";

/// What names inline code: `llrm.ia16.code.<hex bytes>` and, per argument,
/// `.<offset>` of the word that takes its displacement, `p<n>` or `m<n>`
/// added.
const CODE: &str = "llrm.ia16.code.";

/// Inline code's name: `bytes`, and each argument's word offset and addend.
pub fn code_name(
    bytes: &[u8],
    places: &[(usize, i64)],
) -> String {
    let hex: String = bytes.iter().map(|one| format!("{one:02x}")).collect();
    let places: String = places
        .iter()
        .map(|(at, addend)| format!(".{at}{}{}", if *addend < 0 { 'm' } else { 'p' }, addend.unsigned_abs()))
        .collect();
    format!("{CODE}{hex}{places}")
}

/// Inline code's bytes, and each argument's word offset and addend.
pub fn code(name: &str) -> Option<(Vec<u8>, Vec<(usize, i64)>)> {
    let mut parts = name.strip_prefix(CODE)?.split('.');
    let hex = parts.next()?;
    if hex.len() % 2 != 0 {
        return None;
    }
    let bytes = (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok())
        .collect::<Option<Vec<u8>>>()?;
    let places = parts
        .map(|part| {
            let split = part.find(['p', 'm'])?;
            let (at, addend) = (part[..split].parse::<usize>().ok()?, part[split + 1..].parse::<i64>().ok()?);
            (at + 2 <= bytes.len()).then_some((at, if part.as_bytes()[split] == b'm' { -addend } else { addend }))
        })
        .collect::<Option<Vec<_>>>()?;
    Some((bytes, places))
}

/// What names inline assembly with declared registers:
/// `llrm.ia16.asm.<hex bytes>.<in>.<out>.<clobbers>.<m|n>` and, per word naming
/// a symbol, `.f<at>_<kind>_<addend>`; each list its registers joined by `_`
/// (`-` for none), `m` where it reaches memory. The symbols' addresses are the
/// call's first arguments, in order, before the registers'.
const ASM: &str = "llrm.ia16.asm.";

/// The same block for flat 32-bit code: `llrm.ia32.asm.`, the grammar above,
/// the registers the 32-bit target names (`eax`, `st0`, `st1`: the x87 stack's
/// top and its next). One mechanism, the bitness the prefix.
const ASM32: &str = "llrm.ia32.asm.";

/// The same for flat 64-bit code: `llrm.ia64.asm.`, the registers the 64-bit
/// target names (`rax`, `r8`..`r15`, `eax`, `st0`...).
const ASM64: &str = "llrm.ia64.asm.";

/// The same for AArch64: `llrm.a64.asm.`, the registers it names (`x9`, `w9`,
/// `v16`...). Its `bits` is [`AARCH64`], a tag: 64 is the x86-64 one.
const ASMA64: &str = "llrm.a64.asm.";

/// The `bits` of an AArch64 block (no bitness of its own: x86-64 holds 64).
pub const AARCH64: u8 = 0xA6;

/// A block of no instruction set: only an empty one, on a target without
/// inline-assembly facts (`asm volatile("" ::: "memory")`). Its `bits` is
/// [`NO_ISA`].
const ASM_NONE: &str = "llrm.asm.";

/// The `bits` of a block of no instruction set.
pub const NO_ISA: u8 = 0;

/// The prefix of a block's name at `bits`, and the bitness a prefix states.
const ASM_PREFIXES: [(u8, &str); 5] = [(16, ASM), (32, ASM32), (64, ASM64), (AARCH64, ASMA64), (NO_ISA, ASM_NONE)];

/// A word of an inline block that names a symbol: where, as what (`offset`,
/// `segment`, `reloff`), and plus what.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AsmFixup {
    pub at: usize,
    pub kind: String,
    pub addend: i64,
}

/// An inline assembly block: registers by their names at `bits` (16, 32 or 64).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AsmBlock {
    pub bits: u8,
    pub code: Vec<u8>,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub clobbers: Vec<String>,
    pub memory: bool,
    pub fixups: Vec<AsmFixup>,
}

pub fn asm_name(block: &AsmBlock) -> String {
    let hex: String = block.code.iter().map(|one| format!("{one:02x}")).collect();
    let list = |names: &[String]| if names.is_empty() { "-".to_owned() } else { names.join("_") };
    let fixups: String = block.fixups.iter().map(|one| format!(".f{}_{}_{}", one.at, one.kind, one.addend)).collect();
    format!(
        "{}{hex}.{}.{}.{}.{}{fixups}",
        ASM_PREFIXES.iter().find(|(bits, _)| *bits == block.bits).map_or(ASM, |(_, prefix)| *prefix),
        list(&block.inputs),
        list(&block.outputs),
        list(&block.clobbers),
        if block.memory { "m" } else { "n" }
    )
}

pub fn asm(name: &str) -> Option<AsmBlock> {
    let (bits, rest) = ASM_PREFIXES.iter().find_map(|(bits, prefix)| Some((*bits, name.strip_prefix(prefix)?)))?;
    let parts = rest.split('.').collect::<Vec<_>>();
    let [hex, inputs, outputs, clobbers, memory, fixups @ ..] = &parts[..] else {
        return None;
    };
    // `.sN`: the Nth block alike in all else and unlike in operand types
    // (`llrm-cc`)
    let fixups: Vec<&str> = fixups.iter().copied().filter(|one| !one.starts_with('s')).collect();
    let (hex, inputs, outputs, clobbers, memory) = (*hex, *inputs, *outputs, *clobbers, *memory);
    if hex.len() % 2 != 0 {
        return None;
    }
    let code = (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok())
        .collect::<Option<Vec<u8>>>()?;
    let list = |names: &str| if names == "-" { Vec::new() } else { names.split('_').map(str::to_owned).collect() };
    let memory = match memory {
        "m" => true,
        "n" => false,
        _ => return None,
    };
    let fixups = fixups
        .iter()
        .map(|one| {
            let mut fields = one.strip_prefix('f')?.splitn(3, '_');
            Some(AsmFixup {
                at: fields.next()?.parse().ok()?,
                kind: fields.next()?.to_owned(),
                addend: fields.next()?.parse().ok()?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(AsmBlock {
        bits,
        code,
        inputs: list(inputs),
        outputs: list(outputs),
        clobbers: list(clobbers),
        memory,
        fixups,
    })
}

/// What `llvm.ctlz`, `llvm.cttz` and `llvm.ctpop` count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BitCount {
    LeadingZeros,
    TrailingZeros,
    Population,
}

impl BitCount {
    /// The count in the `width`-bit `bits`; a zero has `width` zeros.
    pub fn apply(
        self,
        bits: u128,
        width: u32,
    ) -> u128 {
        u128::from(match self {
            Self::LeadingZeros => crate::apint::countl_zero(bits, width),
            Self::TrailingZeros => crate::apint::countr_zero(bits, width),
            Self::Population => bits.count_ones(),
        })
    }

    /// Whether a zero argument is poison where the intrinsic's second
    /// argument says so: the two zero counts have one, `ctpop` has none.
    pub fn has_zero_poison_flag(self) -> bool {
        self != Self::Population
    }
}

/// The operation of an `llvm.experimental.constrained.*`: the ones
/// a QB module needs; the others are refused by name.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ConstrainedOp {
    FAdd,
    FSub,
    FMul,
    FDiv,
    FpExt,
    FpTrunc,
    SiToFp,
    UiToFp,
    FpToSi,
    FpToUi,
    Rint,
    /// `fcmp`: quiet.
    FCmp,
    /// `fcmps`: signaling.
    FCmps,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FloatFunction {
    Fabs,
    Sqrt,
    Sin,
    Cos,
    Atan,
    Log2,
    Exp2,
    Log,
    Exp,
    /// Rounds to an integral float as the rounding mode says.
    Rint,
    Floor,
    Ceil,
    Trunc,
    /// Halfway cases away from zero.
    Round,
    /// Halfway cases to even.
    RoundEven,
    /// As `Rint`, without raising inexact.
    NearbyInt,
    Tan,
    Asin,
    Acos,
    Sinh,
    Cosh,
    Tanh,
    Exp10,
    Log10,
}

/// A function of two floats (`llvm.pow`, `llvm.atan2`, `llvm.minnum`,
/// `llvm.maxnum`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FloatBinary {
    Pow,
    Atan2,
    /// IEEE 754-2008 `minNum`: a NaN operand gives the other; -0 is below +0.
    MinNum,
    /// IEEE 754-2008 `maxNum`: a NaN operand gives the other; +0 is above -0.
    MaxNum,
}

impl FloatBinary {
    pub fn apply(
        self,
        x: f64,
        y: f64,
    ) -> f64 {
        match self {
            Self::Pow => x.powf(y),
            Self::Atan2 => x.atan2(y),
            Self::MinNum | Self::MaxNum => min_num_or_max_num(self == Self::MaxNum, x, y),
        }
    }
}

/// APFloat's `minnum` and `maxnum`: a signalling NaN comes back quieted, a
/// quiet NaN gives the other operand, and of two zeros -0 is the lesser.
fn min_num_or_max_num(
    max: bool,
    x: f64,
    y: f64,
) -> f64 {
    const QUIET: u64 = 1 << 51;
    let signalling = |v: f64| v.is_nan() && v.to_bits() & QUIET == 0;
    if signalling(x) || signalling(y) {
        return f64::from_bits(if signalling(x) { x } else { y }.to_bits() | QUIET);
    }
    if x.is_nan() {
        return y;
    }
    if y.is_nan() {
        return x;
    }
    if x == 0.0 && y == 0.0 && x.is_sign_negative() != y.is_sign_negative() {
        return if x.is_sign_negative() != max { x } else { y };
    }
    match max {
        false if y < x => y,
        true if x < y => y,
        _ => x,
    }
}

impl FloatFunction {
    pub fn apply(
        self,
        x: f64,
    ) -> f64 {
        match self {
            Self::Fabs => x.abs(),
            Self::Sqrt => x.sqrt(),
            Self::Sin => x.sin(),
            Self::Cos => x.cos(),
            Self::Atan => x.atan(),
            Self::Log2 => x.log2(),
            Self::Exp2 => x.exp2(),
            Self::Log => x.ln(),
            Self::Exp => x.exp(),
            Self::Rint | Self::RoundEven | Self::NearbyInt => x.round_ties_even(),
            Self::Floor => x.floor(),
            Self::Ceil => x.ceil(),
            Self::Trunc => x.trunc(),
            Self::Round => x.round(),
            Self::Tan => x.tan(),
            Self::Asin => x.asin(),
            Self::Acos => x.acos(),
            Self::Sinh => x.sinh(),
            Self::Cosh => x.cosh(),
            Self::Tanh => x.tanh(),
            Self::Exp10 => 10f64.powf(x),
            Self::Log10 => x.log10(),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Int,
    Float,
    Pointer,
}

#[derive(Clone, Copy)]
enum Slot {
    /// The nth overloaded type.
    Any(usize),
    /// The nth overloaded type, a vector.
    VectorOf(usize),
    /// The element of the nth overloaded type, a vector: the result of a
    /// reduction.
    Lane(usize),
    /// `{ T, i1 }` of the nth overloaded type.
    WithFlag(usize),
    /// `{ A, B }` of two overloaded types, which may be one.
    Pair(usize, usize),
    Int(u32),
    /// A pointer in address space 0, whatever the overload is.
    Ptr,
    /// `metadata`.
    Metadata,
    Void,
}

struct Spec {
    name: &'static str,
    intrinsic: Intrinsic,
    overloads: &'static [Kind],
    returns: Slot,
    parameters: &'static [Slot],
    /// What MIR states itself: `Intrinsics.td` has no entry for the name,
    /// or MIR's signature is not its.
    own: Option<Own>,
}

#[derive(Clone, Copy)]
struct Own {
    attrs: &'static [&'static str],
    memory: &'static [(Option<&'static str>, &'static str)],
    parameters: &'static [&'static [&'static str]],
}

const PURE: &[&str] = &["nocallback", "nofree", "nosync", "nounwind", "speculatable", "willreturn"];
const NO_MEMORY: &[(Option<&str>, &str)] = &[(None, "none")];
/// Any memory: a device may start DMA. `Machine::port_touches_memory`
/// narrows a call to one that cannot.
const PORT_MEMORY: &[(Option<&str>, &str)] = &[(None, "readwrite")];
const PORT_ATTRS: &[&str] = &["nocallback", "nofree", "nounwind", "willreturn"];
const INTS: &[Slot] = &[Slot::Any(0), Slot::Any(0)];

const fn arithmetic(
    name: &'static str,
    intrinsic: Intrinsic,
    returns: Slot,
    parameters: &'static [Slot],
    kind: Kind,
) -> Spec {
    let overloads: &[Kind] = match kind {
        Kind::Float => &[Kind::Float],
        _ => &[Kind::Int],
    };
    Spec { name, intrinsic, overloads, returns, parameters, own: None }
}

const INT_REDUCE: &[Slot] = &[Slot::VectorOf(0)];
const FLOAT_REDUCE: &[Slot] = &[Slot::Lane(0), Slot::VectorOf(0)];

/// `llvm.vector.reduce.<op>.v<N><ty>`: a vector of integers to one integer;
/// the float operations take the start value first.
const fn reduce(
    name: &'static str,
    kind: ReduceKind,
) -> Spec {
    let float = matches!(kind, ReduceKind::FAdd | ReduceKind::FMul);
    Spec {
        name,
        intrinsic: Intrinsic::VectorReduce(kind),
        overloads: if float { &[Kind::Float] } else { &[Kind::Int] },
        returns: Slot::Lane(0),
        parameters: if float { FLOAT_REDUCE } else { INT_REDUCE },
        own: None,
    }
}

const fn overflow(
    name: &'static str,
    op: BinaryOp,
    signed: bool,
) -> Spec {
    arithmetic(name, Intrinsic::WithOverflow { op, signed }, Slot::WithFlag(0), INTS, Kind::Int)
}

const fn fixed_mul(
    name: &'static str,
    signed: bool,
    saturating: bool,
) -> Spec {
    arithmetic(name, Intrinsic::FixedMul { signed, saturating }, Slot::Any(0), FIXED, Kind::Int)
}

const fn shift_sat(
    name: &'static str,
    signed: bool,
) -> Spec {
    arithmetic(name, Intrinsic::ShiftSat { signed }, Slot::Any(0), INTS, Kind::Int)
}

const fn saturating(
    name: &'static str,
    op: BinaryOp,
    signed: bool,
) -> Spec {
    arithmetic(name, Intrinsic::Saturating { op, signed }, Slot::Any(0), INTS, Kind::Int)
}

const FLOAT: &[Slot] = &[Slot::Any(0)];

const fn unary(
    name: &'static str,
    function: FloatFunction,
) -> Spec {
    arithmetic(name, Intrinsic::Unary(function), Slot::Any(0), FLOAT, Kind::Float)
}

const fn min_max(
    name: &'static str,
    signed: bool,
    max: bool,
) -> Spec {
    arithmetic(name, Intrinsic::MinMax { signed, max }, Slot::Any(0), INTS, Kind::Int)
}

const fn bit_count(
    name: &'static str,
    count: BitCount,
) -> Spec {
    let parameters: &[Slot] =
        if matches!(count, BitCount::Population) { &[Slot::Any(0)] } else { &[Slot::Any(0), Slot::Int(1)] };
    arithmetic(name, Intrinsic::BitCount(count), Slot::Any(0), parameters, Kind::Int)
}

const UNARY: &[Slot] = &[Slot::Any(0)];
const TERNARY: &[Slot] = &[Slot::Any(0), Slot::Any(0), Slot::Any(0)];
const ABS: &[Slot] = &[Slot::Any(0), Slot::Int(1)];

const fn compare(
    name: &'static str,
    signed: bool,
) -> Spec {
    Spec {
        name,
        intrinsic: Intrinsic::Compare { signed },
        overloads: &[Kind::Int, Kind::Int],
        returns: Slot::Any(0),
        parameters: &[Slot::Any(1), Slot::Any(1)],
        own: None,
    }
}

const FIXED: &[Slot] = &[Slot::Any(0), Slot::Any(0), Slot::Int(32)];

const LIFETIME: &[Slot] = &[Slot::Int(64), Slot::Any(0)];
const LIFETIME_PARAMETERS: &[&[&str]] = &[&["immarg"], &["nocapture"]];
const LIFETIME_ATTRS: &[&str] = &["nocallback", "nofree", "nosync", "nounwind", "willreturn"];

/// `Intrinsics.td`'s constrained family: `DefaultAttrsIntrinsic` plus
/// `IntrInaccessibleMemOnly`, `IntrWillReturn` and `IntrStrictFP`.
const CONSTRAINED_ATTRS: &[&str] = &["nocallback", "nofree", "nosync", "nounwind", "strictfp", "willreturn"];
const FP_ENVIRONMENT: &[(Option<&str>, &str)] = &[(Some("inaccessiblemem"), "readwrite")];
const CONSTRAINED_OWN: Option<Own> = Some(Own { attrs: CONSTRAINED_ATTRS, memory: FP_ENVIRONMENT, parameters: &[] });

/// Rounding mode and exception behaviour.
const BINARY_ROUNDED: &[Slot] = &[Slot::Any(0), Slot::Any(0), Slot::Metadata, Slot::Metadata];
const UNARY_ROUNDED: &[Slot] = &[Slot::Any(0), Slot::Metadata, Slot::Metadata];
/// Predicate and exception behaviour.
const COMPARED: &[Slot] = &[Slot::Any(0), Slot::Any(0), Slot::Metadata, Slot::Metadata];
const FPEXT: &[Slot] = &[Slot::Any(1), Slot::Metadata];
const FPTRUNC: &[Slot] = &[Slot::Any(1), Slot::Metadata, Slot::Metadata];
const SITOFP: &[Slot] = &[Slot::Any(1), Slot::Metadata, Slot::Metadata];
const FPTOSI: &[Slot] = &[Slot::Any(1), Slot::Metadata];

const fn constrained(
    name: &'static str,
    op: ConstrainedOp,
    parameters: &'static [Slot],
) -> Spec {
    Spec {
        name,
        intrinsic: Intrinsic::Constrained(op),
        overloads: &[Kind::Float],
        returns: Slot::Any(0),
        parameters,
        own: CONSTRAINED_OWN,
    }
}

const fn compare_constrained(
    name: &'static str,
    op: ConstrainedOp,
) -> Spec {
    Spec {
        name,
        intrinsic: Intrinsic::Constrained(op),
        overloads: &[Kind::Float],
        returns: Slot::Int(1),
        parameters: COMPARED,
        own: CONSTRAINED_OWN,
    }
}

/// A conversion: the result type is the first overload, the operand's the
/// second (`fpext.f80.f64`, `fptosi.i32.f80`).
const fn conversion(
    name: &'static str,
    op: ConstrainedOp,
    overloads: [Kind; 2],
    parameters: &'static [Slot],
) -> Spec {
    Spec {
        name,
        intrinsic: Intrinsic::Constrained(op),
        overloads: match overloads {
            [Kind::Float, Kind::Float] => &[Kind::Float, Kind::Float],
            [Kind::Float, Kind::Int] => &[Kind::Float, Kind::Int],
            _ => &[Kind::Int, Kind::Float],
        },
        returns: Slot::Any(0),
        parameters,
        own: CONSTRAINED_OWN,
    }
}

static NAMES: std::sync::OnceLock<crate::hash::HashMap<&'static str, Intrinsic>> = std::sync::OnceLock::new();

thread_local! {
    static NAMED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many names this thread has looked up, for a test that a query about a
/// call does not name its callee again.
pub fn names_looked_up() -> usize {
    NAMED.with(std::cell::Cell::get)
}

#[cfg(test)]
thread_local! {
    /// Names looked up by `named`, for a test that a lookup does not scan the
    /// table.
    static PROBES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

const TABLE: [Spec; 133] = [
    overflow("llvm.sadd.with.overflow", BinaryOp::Add, true),
    overflow("llvm.uadd.with.overflow", BinaryOp::Add, false),
    overflow("llvm.ssub.with.overflow", BinaryOp::Sub, true),
    overflow("llvm.usub.with.overflow", BinaryOp::Sub, false),
    overflow("llvm.smul.with.overflow", BinaryOp::Mul, true),
    overflow("llvm.umul.with.overflow", BinaryOp::Mul, false),
    saturating("llvm.sadd.sat", BinaryOp::Add, true),
    saturating("llvm.uadd.sat", BinaryOp::Add, false),
    saturating("llvm.ssub.sat", BinaryOp::Sub, true),
    saturating("llvm.usub.sat", BinaryOp::Sub, false),
    min_max("llvm.smax", true, true),
    min_max("llvm.smin", true, false),
    min_max("llvm.umax", false, true),
    min_max("llvm.umin", false, false),
    bit_count("llvm.ctlz", BitCount::LeadingZeros),
    bit_count("llvm.cttz", BitCount::TrailingZeros),
    bit_count("llvm.ctpop", BitCount::Population),
    arithmetic("llvm.bswap", Intrinsic::ByteSwap, Slot::Any(0), UNARY, Kind::Int),
    arithmetic("llvm.bitreverse", Intrinsic::BitReverse, Slot::Any(0), UNARY, Kind::Int),
    arithmetic("llvm.fshl", Intrinsic::FunnelShift { left: true }, Slot::Any(0), TERNARY, Kind::Int),
    arithmetic("llvm.fshr", Intrinsic::FunnelShift { left: false }, Slot::Any(0), TERNARY, Kind::Int),
    arithmetic("llvm.abs", Intrinsic::Abs, Slot::Any(0), ABS, Kind::Int),
    compare("llvm.scmp", true),
    compare("llvm.ucmp", false),
    Spec {
        name: "llvm.ptrmask",
        intrinsic: Intrinsic::PtrMask,
        overloads: &[Kind::Pointer, Kind::Int],
        returns: Slot::Any(0),
        parameters: &[Slot::Any(0), Slot::Any(1)],
        own: None,
    },
    arithmetic("llvm.smul.fix", Intrinsic::Fixed { divide: false }, Slot::Any(0), FIXED, Kind::Int),
    fixed_mul("llvm.umul.fix", false, false),
    fixed_mul("llvm.smul.fix.sat", true, true),
    fixed_mul("llvm.umul.fix.sat", false, true),
    shift_sat("llvm.sshl.sat", true),
    shift_sat("llvm.ushl.sat", false),
    Spec {
        name: "llvm.sdiv.fix",
        intrinsic: Intrinsic::Fixed { divide: true },
        overloads: &[Kind::Int],
        returns: Slot::Any(0),
        parameters: FIXED,
        own: None,
    },
    arithmetic(
        "llvm.fmuladd",
        Intrinsic::FMulAdd,
        Slot::Any(0),
        &[Slot::Any(0), Slot::Any(0), Slot::Any(0)],
        Kind::Float,
    ),
    arithmetic("llvm.fma", Intrinsic::Fma, Slot::Any(0), &[Slot::Any(0), Slot::Any(0), Slot::Any(0)], Kind::Float),
    Spec {
        name: "llvm.ldexp",
        intrinsic: Intrinsic::Ldexp,
        overloads: &[Kind::Float, Kind::Int],
        returns: Slot::Any(0),
        parameters: &[Slot::Any(0), Slot::Any(1)],
        own: None,
    },
    Spec {
        name: "llvm.powi",
        intrinsic: Intrinsic::Powi,
        overloads: &[Kind::Float, Kind::Int],
        returns: Slot::Any(0),
        parameters: &[Slot::Any(0), Slot::Any(1)],
        own: None,
    },
    Spec {
        name: "llvm.frexp",
        intrinsic: Intrinsic::Frexp,
        overloads: &[Kind::Float, Kind::Int],
        returns: Slot::Pair(0, 1),
        parameters: &[Slot::Any(0)],
        own: None,
    },
    Spec {
        name: "llvm.modf",
        intrinsic: Intrinsic::Modf,
        overloads: &[Kind::Float],
        returns: Slot::Pair(0, 0),
        parameters: &[Slot::Any(0)],
        own: None,
    },
    reduce("llvm.vector.reduce.add", ReduceKind::Add),
    reduce("llvm.vector.reduce.mul", ReduceKind::Mul),
    reduce("llvm.vector.reduce.and", ReduceKind::And),
    reduce("llvm.vector.reduce.or", ReduceKind::Or),
    reduce("llvm.vector.reduce.xor", ReduceKind::Xor),
    reduce("llvm.vector.reduce.smax", ReduceKind::SMax),
    reduce("llvm.vector.reduce.smin", ReduceKind::SMin),
    reduce("llvm.vector.reduce.umax", ReduceKind::UMax),
    reduce("llvm.vector.reduce.umin", ReduceKind::UMin),
    reduce("llvm.vector.reduce.fadd", ReduceKind::FAdd),
    reduce("llvm.vector.reduce.fmul", ReduceKind::FMul),
    arithmetic("llvm.copysign", Intrinsic::CopySign, Slot::Any(0), &[Slot::Any(0), Slot::Any(0)], Kind::Float),
    Spec {
        name: "llvm.is.fpclass",
        intrinsic: Intrinsic::IsFpClass,
        overloads: &[Kind::Float],
        returns: Slot::Int(1),
        parameters: &[Slot::Any(0), Slot::Int(32)],
        own: None,
    },
    unary("llvm.fabs", FloatFunction::Fabs),
    unary("llvm.sqrt", FloatFunction::Sqrt),
    unary("llvm.sin", FloatFunction::Sin),
    unary("llvm.cos", FloatFunction::Cos),
    unary("llvm.atan", FloatFunction::Atan),
    unary("llvm.log2", FloatFunction::Log2),
    unary("llvm.exp2", FloatFunction::Exp2),
    unary("llvm.log", FloatFunction::Log),
    unary("llvm.exp", FloatFunction::Exp),
    unary("llvm.rint", FloatFunction::Rint),
    unary("llvm.floor", FloatFunction::Floor),
    unary("llvm.ceil", FloatFunction::Ceil),
    unary("llvm.trunc", FloatFunction::Trunc),
    unary("llvm.round", FloatFunction::Round),
    unary("llvm.roundeven", FloatFunction::RoundEven),
    unary("llvm.nearbyint", FloatFunction::NearbyInt),
    unary("llvm.tan", FloatFunction::Tan),
    unary("llvm.asin", FloatFunction::Asin),
    unary("llvm.acos", FloatFunction::Acos),
    unary("llvm.sinh", FloatFunction::Sinh),
    unary("llvm.cosh", FloatFunction::Cosh),
    unary("llvm.tanh", FloatFunction::Tanh),
    unary("llvm.exp10", FloatFunction::Exp10),
    unary("llvm.log10", FloatFunction::Log10),
    arithmetic(
        "llvm.pow",
        Intrinsic::Binary(FloatBinary::Pow),
        Slot::Any(0),
        &[Slot::Any(0), Slot::Any(0)],
        Kind::Float,
    ),
    arithmetic(
        "llvm.atan2",
        Intrinsic::Binary(FloatBinary::Atan2),
        Slot::Any(0),
        &[Slot::Any(0), Slot::Any(0)],
        Kind::Float,
    ),
    arithmetic(
        "llvm.minnum",
        Intrinsic::Binary(FloatBinary::MinNum),
        Slot::Any(0),
        &[Slot::Any(0), Slot::Any(0)],
        Kind::Float,
    ),
    arithmetic(
        "llvm.maxnum",
        Intrinsic::Binary(FloatBinary::MaxNum),
        Slot::Any(0),
        &[Slot::Any(0), Slot::Any(0)],
        Kind::Float,
    ),
    Spec {
        name: "llvm.lrint",
        intrinsic: Intrinsic::LRint,
        overloads: &[Kind::Int, Kind::Float],
        returns: Slot::Any(0),
        parameters: &[Slot::Any(1)],
        own: None,
    },
    Spec {
        name: "llvm.experimental.fptosi.checked",
        intrinsic: Intrinsic::FpToIntChecked { signed: true },
        overloads: &[Kind::Int, Kind::Float],
        returns: Slot::WithFlag(0),
        parameters: &[Slot::Any(1)],
        own: Some(Own { attrs: PURE, memory: NO_MEMORY, parameters: &[] }),
    },
    Spec {
        name: "llvm.experimental.fptoui.checked",
        intrinsic: Intrinsic::FpToIntChecked { signed: false },
        overloads: &[Kind::Int, Kind::Float],
        returns: Slot::WithFlag(0),
        parameters: &[Slot::Any(1)],
        own: Some(Own { attrs: PURE, memory: NO_MEMORY, parameters: &[] }),
    },
    Spec {
        name: "llvm.llrint",
        intrinsic: Intrinsic::LLRint,
        overloads: &[Kind::Int, Kind::Float],
        returns: Slot::Any(0),
        parameters: &[Slot::Any(1)],
        own: None,
    },
    Spec {
        name: "llvm.lround",
        intrinsic: Intrinsic::LRound,
        overloads: &[Kind::Int, Kind::Float],
        returns: Slot::Any(0),
        parameters: &[Slot::Any(1)],
        own: None,
    },
    Spec {
        name: "llvm.llround",
        intrinsic: Intrinsic::LLRound,
        overloads: &[Kind::Int, Kind::Float],
        returns: Slot::Any(0),
        parameters: &[Slot::Any(1)],
        own: None,
    },
    Spec {
        name: "llvm.memset",
        intrinsic: Intrinsic::MemSet,
        overloads: &[Kind::Pointer, Kind::Int],
        returns: Slot::Void,
        parameters: &[Slot::Any(0), Slot::Int(8), Slot::Any(1), Slot::Int(1)],
        own: None,
    },
    Spec {
        name: "llvm.experimental.memset.pattern",
        intrinsic: Intrinsic::MemSetPattern,
        overloads: &[Kind::Pointer, Kind::Int, Kind::Int],
        returns: Slot::Void,
        parameters: &[Slot::Any(0), Slot::Any(1), Slot::Any(2), Slot::Int(1)],
        own: None,
    },
    Spec {
        name: "llvm.memcpy",
        intrinsic: Intrinsic::MemCpy,
        overloads: &[Kind::Pointer, Kind::Pointer, Kind::Int],
        returns: Slot::Void,
        parameters: &[Slot::Any(0), Slot::Any(1), Slot::Any(2), Slot::Int(1)],
        own: None,
    },
    Spec {
        name: "llvm.memmove",
        intrinsic: Intrinsic::MemMove,
        overloads: &[Kind::Pointer, Kind::Pointer, Kind::Int],
        returns: Slot::Void,
        parameters: &[Slot::Any(0), Slot::Any(1), Slot::Any(2), Slot::Int(1)],
        own: None,
    },
    Spec {
        name: "llvm.expect",
        intrinsic: Intrinsic::Expect,
        overloads: &[Kind::Int],
        returns: Slot::Any(0),
        parameters: INTS,
        own: None,
    },
    Spec {
        name: "llvm.set.loop.iterations",
        intrinsic: Intrinsic::SetLoopIterations,
        overloads: &[Kind::Int],
        returns: Slot::Void,
        parameters: &[Slot::Any(0)],
        own: None,
    },
    Spec {
        name: "llvm.test.set.loop.iterations",
        intrinsic: Intrinsic::TestSetLoopIterations,
        overloads: &[Kind::Int],
        returns: Slot::Int(1),
        parameters: &[Slot::Any(0)],
        own: None,
    },
    Spec {
        name: "llvm.start.loop.iterations",
        intrinsic: Intrinsic::StartLoopIterations,
        overloads: &[Kind::Int],
        returns: Slot::Any(0),
        parameters: &[Slot::Any(0)],
        own: None,
    },
    Spec {
        name: "llvm.loop.decrement.reg",
        intrinsic: Intrinsic::LoopDecrementReg,
        overloads: &[Kind::Int],
        returns: Slot::Any(0),
        parameters: INTS,
        own: None,
    },
    Spec {
        name: "llvm.loop.decrement",
        intrinsic: Intrinsic::LoopDecrement,
        overloads: &[Kind::Int],
        returns: Slot::Int(1),
        parameters: &[Slot::Any(0)],
        own: None,
    },
    Spec {
        name: "llvm.is.constant",
        intrinsic: Intrinsic::IsConstant,
        overloads: &[Kind::Int],
        returns: Slot::Int(1),
        parameters: &[Slot::Any(0)],
        own: None,
    },
    Spec {
        name: "llvm.objectsize",
        intrinsic: Intrinsic::ObjectSize,
        overloads: &[Kind::Int, Kind::Pointer],
        returns: Slot::Any(0),
        parameters: &[Slot::Any(1), Slot::Int(1), Slot::Int(1), Slot::Int(1)],
        own: None,
    },
    Spec {
        name: "llvm.assume",
        intrinsic: Intrinsic::Assume,
        overloads: &[],
        returns: Slot::Void,
        parameters: &[Slot::Int(1)],
        own: None,
    },
    Spec {
        name: "llvm.trap",
        intrinsic: Intrinsic::Trap,
        overloads: &[],
        returns: Slot::Void,
        parameters: &[],
        own: None,
    },
    Spec {
        name: "llvm.debugtrap",
        intrinsic: Intrinsic::DebugTrap,
        overloads: &[],
        returns: Slot::Void,
        parameters: &[],
        own: None,
    },
    Spec {
        name: "llvm.ubsantrap",
        intrinsic: Intrinsic::UbsanTrap,
        overloads: &[],
        returns: Slot::Void,
        parameters: &[Slot::Int(8)],
        own: None,
    },
    Spec {
        name: "llvm.prefetch",
        intrinsic: Intrinsic::Prefetch,
        overloads: &[Kind::Pointer],
        returns: Slot::Void,
        parameters: &[Slot::Any(0), Slot::Int(32), Slot::Int(32), Slot::Int(32)],
        own: None,
    },
    Spec {
        name: "llvm.experimental.noalias.scope.decl",
        intrinsic: Intrinsic::NoAliasScopeDecl,
        overloads: &[],
        returns: Slot::Void,
        parameters: &[],
        own: None,
    },
    Spec {
        name: "llvm.fake.use",
        intrinsic: Intrinsic::FakeUse,
        overloads: &[],
        returns: Slot::Void,
        parameters: &[],
        own: None,
    },
    Spec {
        name: "llrm.noalias",
        intrinsic: Intrinsic::Restrict,
        overloads: &[Kind::Pointer],
        returns: Slot::Any(0),
        parameters: &[Slot::Any(0)],
        own: Some(Own { attrs: PURE, memory: NO_MEMORY, parameters: &[] }),
    },
    // Own attributes: MIR's markers still take the size, which `Intrinsics.td`
    // has dropped, so its parameter positions are not MIR's.
    Spec {
        name: "llvm.lifetime.start",
        intrinsic: Intrinsic::LifetimeStart,
        overloads: &[Kind::Pointer],
        returns: Slot::Void,
        parameters: LIFETIME,
        own: Some(Own { attrs: LIFETIME_ATTRS, memory: &[(Some("argmem"), "write")], parameters: LIFETIME_PARAMETERS }),
    },
    Spec {
        name: "llvm.lifetime.end",
        intrinsic: Intrinsic::LifetimeEnd,
        overloads: &[Kind::Pointer],
        returns: Slot::Void,
        parameters: LIFETIME,
        own: Some(Own { attrs: LIFETIME_ATTRS, memory: &[(Some("argmem"), "write")], parameters: LIFETIME_PARAMETERS }),
    },
    // `Intrinsics.td` states both: the size is `immarg`, the scope result and
    // argument are `ptr` whatever the overloaded pointer is.
    Spec {
        name: "llvm.invariant.start",
        intrinsic: Intrinsic::InvariantStart,
        overloads: &[Kind::Pointer],
        returns: Slot::Ptr,
        parameters: &[Slot::Int(64), Slot::Any(0)],
        own: None,
    },
    Spec {
        name: "llvm.invariant.end",
        intrinsic: Intrinsic::InvariantEnd,
        overloads: &[Kind::Pointer],
        returns: Slot::Void,
        parameters: &[Slot::Ptr, Slot::Int(64), Slot::Any(0)],
        own: None,
    },
    Spec {
        name: "llrm.ia16.in",
        intrinsic: Intrinsic::PortIn,
        overloads: &[Kind::Int],
        returns: Slot::Any(0),
        parameters: &[Slot::Int(16)],
        own: Some(Own { attrs: PORT_ATTRS, memory: PORT_MEMORY, parameters: &[] }),
    },
    Spec {
        name: "llvm.va_start",
        intrinsic: Intrinsic::VaStart,
        overloads: &[Kind::Pointer],
        returns: Slot::Void,
        parameters: &[Slot::Any(0)],
        own: None,
    },
    Spec {
        name: "llrm.vararg.address",
        intrinsic: Intrinsic::VarargAddress,
        overloads: &[Kind::Pointer],
        returns: Slot::Any(0),
        parameters: &[],
        own: Some(Own { attrs: PURE, memory: NO_MEMORY, parameters: &[] }),
    },
    Spec {
        name: "llvm.va_end",
        intrinsic: Intrinsic::VaEnd,
        overloads: &[Kind::Pointer],
        returns: Slot::Void,
        parameters: &[Slot::Any(0)],
        own: None,
    },
    Spec {
        name: "llvm.stacksave",
        intrinsic: Intrinsic::StackSave,
        overloads: &[Kind::Pointer],
        returns: Slot::Any(0),
        parameters: &[],
        own: None,
    },
    Spec {
        name: "llvm.frameaddress",
        intrinsic: Intrinsic::FrameAddress,
        overloads: &[Kind::Pointer],
        returns: Slot::Any(0),
        parameters: &[Slot::Int(32)],
        // `DefaultAttrsIntrinsic<[IntrNoMem, ImmArg<ArgIndex<0>>]>`: not
        // speculatable, unlike the pure ones.
        own: Some(Own {
            attrs: &["nocallback", "nofree", "nosync", "nounwind", "willreturn"],
            memory: NO_MEMORY,
            parameters: &[&["immarg"]],
        }),
    },
    Spec {
        name: "llvm.stackrestore",
        intrinsic: Intrinsic::StackRestore,
        overloads: &[Kind::Pointer],
        returns: Slot::Void,
        parameters: &[Slot::Any(0)],
        own: None,
    },
    Spec {
        name: "llvm.va_copy",
        intrinsic: Intrinsic::VaCopy,
        overloads: &[Kind::Pointer, Kind::Pointer],
        returns: Slot::Void,
        parameters: &[Slot::Any(0), Slot::Any(1)],
        own: None,
    },
    Spec {
        name: "llrm.ia16.ptrdiff",
        intrinsic: Intrinsic::PtrDiff,
        overloads: &[Kind::Int, Kind::Pointer],
        returns: Slot::Any(0),
        parameters: &[Slot::Any(1), Slot::Any(1)],
        own: Some(Own { attrs: PURE, memory: NO_MEMORY, parameters: &[] }),
    },
    Spec {
        name: "llrm.ia16.window",
        intrinsic: Intrinsic::Window,
        overloads: &[Kind::Pointer, Kind::Pointer],
        returns: Slot::Any(0),
        parameters: &[Slot::Any(1)],
        own: Some(Own { attrs: PURE, memory: NO_MEMORY, parameters: &[] }),
    },
    Spec {
        name: "llrm.ia16.out",
        intrinsic: Intrinsic::PortOut,
        overloads: &[Kind::Int],
        returns: Slot::Void,
        parameters: &[Slot::Int(16), Slot::Any(0)],
        own: Some(Own { attrs: PORT_ATTRS, memory: PORT_MEMORY, parameters: &[] }),
    },
    constrained("llvm.experimental.constrained.fadd", ConstrainedOp::FAdd, BINARY_ROUNDED),
    constrained("llvm.experimental.constrained.fsub", ConstrainedOp::FSub, BINARY_ROUNDED),
    constrained("llvm.experimental.constrained.fmul", ConstrainedOp::FMul, BINARY_ROUNDED),
    constrained("llvm.experimental.constrained.fdiv", ConstrainedOp::FDiv, BINARY_ROUNDED),
    constrained("llvm.experimental.constrained.rint", ConstrainedOp::Rint, UNARY_ROUNDED),
    compare_constrained("llvm.experimental.constrained.fcmp", ConstrainedOp::FCmp),
    compare_constrained("llvm.experimental.constrained.fcmps", ConstrainedOp::FCmps),
    conversion("llvm.experimental.constrained.fpext", ConstrainedOp::FpExt, [Kind::Float, Kind::Float], FPEXT),
    conversion("llvm.experimental.constrained.fptrunc", ConstrainedOp::FpTrunc, [Kind::Float, Kind::Float], FPTRUNC),
    conversion("llvm.experimental.constrained.sitofp", ConstrainedOp::SiToFp, [Kind::Float, Kind::Int], SITOFP),
    conversion("llvm.experimental.constrained.uitofp", ConstrainedOp::UiToFp, [Kind::Float, Kind::Int], SITOFP),
    conversion("llvm.experimental.constrained.fptosi", ConstrainedOp::FpToSi, [Kind::Int, Kind::Float], FPTOSI),
    conversion("llvm.experimental.constrained.fptoui", ConstrainedOp::FpToUi, [Kind::Int, Kind::Float], FPTOSI),
];

/// Gives a function named `name` its intrinsic's attributes, if it names
/// one; as in LLVM, whatever attributes it had are dropped.
pub(crate) fn declare(
    function: &mut Function,
    types: &Types,
    name: &str,
) {
    let Some((mut attrs, parameter_attrs)) = Intrinsic::named(name).and_then(Intrinsic::attributes) else {
        return from_intrinsics_td(function, types, name);
    };
    // Assembly that reaches no memory still has effects, kept in order with
    // the ports: its own state, as a port that reaches no memory has.
    if asm(name).is_some_and(|one| !one.memory) {
        attrs.push(Attribute::Memory(vec![(Some("inaccessiblemem".to_owned()), "readwrite".to_owned())]));
    }
    function.attrs = attrs;
    for (slot, attrs) in function.parameter_attrs.iter_mut().zip(parameter_attrs) {
        *slot = attrs;
    }
}

/// The attributes `Intrinsics.td` gives the intrinsic `name` names.
fn from_intrinsics_td(
    function: &mut Function,
    types: &Types,
    name: &str,
) {
    let Some(set) = table_set(name) else { return };
    let Type::Function { returns, parameters, .. } = types.get(function.ty).clone() else { return };
    // DEVIATE: the declaration does not carry `nocreateundeforpoison`; see
    // `never_creates_undef_or_poison`.
    function.attrs = set
        .function
        .iter()
        .filter(|&&one| one != "nocreateundeforpoison")
        .map(|one| Attribute::Flag((*one).into()))
        .collect();
    if !set.memory.is_empty() {
        function.attrs.push(Attribute::Memory(
            set.memory.iter().map(|&(location, access)| (location.map(str::to_owned), access.to_owned())).collect(),
        ));
    }
    function.return_attrs.clear();
    function.parameter_attrs.iter_mut().for_each(Vec::clear);
    for &(at, attrs) in set.arguments {
        let ty = if at == 0 { Some(returns) } else { parameters.get(at as usize - 1).copied() };
        let Some(ty) = ty else { continue };
        let attrs = attrs.iter().filter_map(|attr| match *attr {
            intrinsic_attrs::Attr::Flag(one) => Some(Attribute::Flag(one.into())),
            intrinsic_attrs::Attr::Int(one, value) => Some(Attribute::Int(one.into(), value)),
            // At the argument's own width; `lower == upper` is no range.
            intrinsic_attrs::Attr::Range(lower, upper) => {
                let bits = types.int_bits(ty)?;
                let wrap = |one: i64| (one as i128 as u128) & (u128::MAX >> (128 - bits));
                (wrap(lower) != wrap(upper)).then(|| Attribute::Range { ty, lower: wrap(lower), upper: wrap(upper) })
            }
        });
        let slot =
            if at == 0 { Some(&mut function.return_attrs) } else { function.parameter_attrs.get_mut(at as usize - 1) };
        if let Some(slot) = slot {
            slot.extend(attrs);
        }
    }
}

/// `Intrinsics.td`'s attributes of the intrinsic `name` names: the longest
/// name in the table that `name` is, or extends by a type suffix where the
/// intrinsic is overloaded.
pub(crate) fn table_set(name: &str) -> Option<&'static intrinsic_attrs::Set> {
    if !name.starts_with("llvm.") {
        return None;
    }
    let mut end = name.len();
    loop {
        if let Ok(at) = intrinsic_attrs::NAMES.binary_search_by_key(&&name[..end], |&(one, ..)| one) {
            let (_, set, overloaded) = intrinsic_attrs::NAMES[at];
            return (overloaded || end == name.len()).then(|| &intrinsic_attrs::SETS[set as usize]);
        }
        end = name[..end].rfind('.')?;
    }
}

/// `IntrNoCreateUndefOrPoison`: whether `Intrinsics.td` says the intrinsic
/// `name` names never creates undef or poison from defined operands.
pub fn never_creates_undef_or_poison(name: &str) -> bool {
    table_set(name).is_some_and(|set| set.function.contains(&"nocreateundeforpoison"))
}

/// Whether `name` is in LLVM's reserved namespace, or llrm's own for
/// its target's intrinsics.
/// `Intrinsic::Window`'s name, from `huge` pointers to `far` ones.
pub fn window_name(
    types: &Types,
    far: TypeId,
    huge: TypeId,
) -> String {
    format!("llrm.ia16.window.{}.{}", mangle(types, far), mangle(types, huge))
}

/// llrm's own builtins: the 64 by 32 bit unsigned divides a target lowers by
/// name (`unsigned long long f(unsigned hi, unsigned lo, unsigned d)`, the
/// remainder in the high half of the result, the quotient in the low half):
/// a plain declaration to every pass, a target's divide instruction in the
/// backend. One table: a target adds its name as data.
pub const WIDE_DIVIDES: &[&str] = &["llrm.x86.udiv64by32"];

/// Whether `name` is one of [`WIDE_DIVIDES`].
pub fn is_wide_divide(name: &str) -> bool {
    WIDE_DIVIDES.contains(&name)
}

/// A target's own intrinsic, which a pass of the target's IR slot may call
/// and the target's selector lowers: MIR keeps no table of its types.
pub fn is_target_intrinsic(name: &str) -> bool {
    name.starts_with("llvm.aarch64.neon.") || name.starts_with("llvm.wasm.memory.")
}

pub fn is_reserved(name: &str) -> bool {
    name.starts_with("llvm.")
        || name.starts_with("llrm.ia16.")
        || name.starts_with(ASM32)
        || name.starts_with(ASM64)
        || name.starts_with(ASMA64)
        || name.starts_with(ASM_NONE)
        || name.starts_with("llrm.noalias")
        || name.starts_with("llrm.vararg.")
}

/// The type suffix LLVM mangles an overloaded type into.
/// The suffix an overloaded intrinsic's name has for `ty` (`i32`, `v4f32`).
pub fn mangle(
    types: &Types,
    ty: TypeId,
) -> String {
    match types.get(ty) {
        Type::Int(bits) => format!("i{bits}"),
        Type::Float(FloatKind::Float) => "f32".to_owned(),
        Type::Float(FloatKind::Double) => "f64".to_owned(),
        Type::Float(FloatKind::X86Fp80) => "f80".to_owned(),
        Type::Float(FloatKind::F128) => "f128".to_owned(),
        Type::Pointer(space) => format!("p{space}"),
        Type::Vector { element, count } => format!("v{count}{}", mangle(types, *element)),
        _ => types.display(ty),
    }
}

impl Intrinsic {
    /// `llvm.smul.fix` or `llvm.sdiv.fix` of the signed `width`-bit `a` and
    /// `b` with `scale` fraction bits, signed: at twice the width, the
    /// product shifted down (toward negative infinity) or the dividend
    /// shifted up and divided (toward zero), then wrapped. `None` for a
    /// zero divisor, which is undefined.
    pub fn fixed(
        divide: bool,
        width: u32,
        a: i128,
        b: i128,
        scale: u32,
    ) -> Option<i128> {
        let wide = if divide { (a << scale).checked_div(b)? } else { (a * b) >> scale };
        let shift = 128 - width;
        Some((wide << shift) >> shift)
    }

    fn spec(self) -> &'static Spec {
        TABLE.iter().find(|spec| spec.intrinsic == self).expect("every intrinsic is in the table")
    }

    /// The intrinsic `name` declares, its type suffixes aside.
    pub fn named(name: &str) -> Option<Intrinsic> {
        NAMED.with(|made| made.set(made.get() + 1));
        if name.starts_with(CODE) {
            return Some(Intrinsic::Code);
        }
        if ASM_PREFIXES.iter().any(|(_, prefix)| name.starts_with(prefix)) {
            return Some(Intrinsic::Asm);
        }
        // The longest table name that is `name` or a `.`-cut prefix of it.
        let names = NAMES.get_or_init(|| TABLE.iter().map(|spec| (spec.name, spec.intrinsic)).collect());
        let mut cut = name;
        loop {
            #[cfg(test)]
            PROBES.with(|probes| probes.set(probes.get() + 1));
            if let Some(&found) = names.get(cut) {
                return Some(found);
            }
            cut = &cut[..cut.rfind('.')?];
        }
    }

    /// Whether `Intrinsics.td` gives the intrinsic `nocallback`, which
    /// `addNoRecurseAttrs` reads as `norecurse` on a declaration: all llrm
    /// models but the traps (`trap`, `debugtrap`, `ubsantrap`), which
    /// `opt -passes=function-attrs` leaves recursive; `Code` and `Asm` are
    /// not LLVM intrinsics.
    pub fn no_callback(self) -> bool {
        !matches!(
            self,
            Intrinsic::Code | Intrinsic::Asm | Intrinsic::Trap | Intrinsic::DebugTrap | Intrinsic::UbsanTrap
        )
    }

    /// The function's attributes and each parameter's, where MIR states them;
    /// none where `Intrinsics.td` does.
    pub fn attributes(self) -> Option<(Vec<Attribute>, Vec<Vec<Attribute>>)> {
        if matches!(self, Intrinsic::Code | Intrinsic::Asm) {
            return Some((vec![crate::facts::Fact::NoUnwind.carrier()], Vec::new()));
        }
        let own = self.spec().own?;
        let flags = |names: &[&str]| names.iter().map(|one| Attribute::Flag((*one).into())).collect::<Vec<_>>();
        let mut attrs = flags(own.attrs);
        attrs.push(Attribute::Memory(
            own.memory.iter().map(|&(location, access)| (location.map(str::to_owned), access.to_owned())).collect(),
        ));
        Some((attrs, own.parameters.iter().map(|one| flags(one)).collect()))
    }

    /// Checks that `function_type` is this intrinsic's, overloaded as
    /// `name` mangles it; the error is LLVM's.
    pub fn check(
        self,
        name: &str,
        types: &Types,
        function_type: TypeId,
    ) -> Result<(), String> {
        let Type::Function { returns, parameters, variadic } = types.get(function_type) else {
            unreachable!("a function's type")
        };
        if self == Intrinsic::Asm {
            let block = asm(name).ok_or("Inline assembly's name does not parse!")?;
            // Flat code also passes bytes, and the x87 stack's values (`st0`,
            // `st1`).
            let flat = block.bits >= 32;
            let word = |ty: &TypeId| {
                matches!(types.int_bits(*ty), Some(16 | 32))
                    || matches!(types.get(*ty), Type::Pointer(0))
                    || flat && (types.int_bits(*ty) == Some(8) || matches!(types.get(*ty), Type::Float(_)))
                    || matches!(block.bits, 64 | AARCH64) && types.int_bits(*ty) == Some(64)
                    || block.bits == AARCH64 && matches!(types.get(*ty), Type::Vector { .. })
                    // no instruction set: what a general register of the
                    // target holds, in as many as it takes
                    || block.bits == NO_ISA
                        && (types.int_bits(*ty).is_some()
                            || matches!(
                                types.get(*ty),
                                Type::Pointer(_) | Type::Float(FloatKind::Float | FloatKind::Double)
                            ))
            };
            let answers = match &block.outputs[..] {
                [] => types.is_void(*returns),
                [_] => word(returns),
                outputs => {
                    matches!(
                        types.get(*returns),
                        Type::Struct { fields, .. } if fields.len() == outputs.len() && fields.iter().all(word)
                    )
                }
            };
            if !answers {
                return Err("Intrinsic has incorrect return type!".to_owned());
            }
            // The symbols a block names come first, as addresses, then the
            // registers'.
            let (symbols, registers) = parameters.split_at(block.fixups.len().min(parameters.len()));
            if *variadic
                || symbols.len() != block.fixups.len()
                || registers.len() != block.inputs.len()
                || !symbols.iter().all(|ty| matches!(types.get(*ty), Type::Pointer(_)))
                || !registers.iter().all(word)
            {
                return Err("Intrinsic has incorrect argument type!".to_owned());
            }
            return Ok(());
        }
        // `void (...)`: any values, kept live for a debugger.
        if self == Intrinsic::FakeUse {
            return if types.is_void(*returns) {
                Ok(())
            } else {
                Err("Intrinsic has incorrect return type!".to_owned())
            };
        }
        if self == Intrinsic::Code {
            let (_, places) = code(name).ok_or("Inline code's name does not parse!")?;
            if types.int_bits(*returns) != Some(32) {
                return Err("Intrinsic has incorrect return type!".to_owned());
            }
            // The places' addresses first, then the arguments the code finds on
            // the stack.
            if *variadic
                || parameters.len() < places.len()
                || !parameters[..places.len()].iter().all(|one| matches!(types.get(*one), Type::Pointer(_)))
            {
                return Err("Intrinsic has incorrect argument type!".to_owned());
            }
            return Ok(());
        }
        let spec = self.spec();
        let mut bound: Vec<Option<TypeId>> = vec![None; spec.overloads.len()];
        let mut matches = |slot: Slot, ty: TypeId| -> bool {
            let mut overload = |at: usize, ty: TypeId| {
                // `llvm_anyint_ty` and its kin take a vector of the kind too.
                let lane = match types.get(ty) {
                    Type::Vector { element, .. } => *element,
                    _ => ty,
                };
                let kind = match types.get(lane) {
                    Type::Int(_) => Kind::Int,
                    Type::Float(_) => Kind::Float,
                    Type::Pointer(_) => Kind::Pointer,
                    _ => return false,
                };
                kind == spec.overloads[at] && *bound[at].get_or_insert(ty) == ty
            };
            match slot {
                Slot::Any(at) => overload(at, ty),
                Slot::VectorOf(at) => matches!(types.get(ty), Type::Vector { .. }) && overload(at, ty),
                Slot::Lane(at) => bound[at].is_some_and(|vector| {
                    matches!(
                        types.get(vector),
                        Type::Vector { element, .. } if *element == ty
                    )
                }),
                Slot::WithFlag(at) => match types.get(ty) {
                    Type::Struct { fields, packed: false } => {
                        matches!(
                            fields[..],
                            [value, flag] if types.int_bits(flag) == Some(1) && overload(at, value)
                        )
                    }
                    _ => false,
                },
                Slot::Pair(first, second) => match types.get(ty) {
                    Type::Struct { fields, packed: false } => {
                        matches!(
                            fields[..],
                            [a, b] if overload(first, a) && overload(second, b)
                        )
                    }
                    _ => false,
                },
                Slot::Int(bits) => types.int_bits(ty) == Some(bits),
                Slot::Ptr => matches!(types.get(ty), Type::Pointer(0)),
                Slot::Metadata => matches!(types.get(ty), Type::Metadata),
                Slot::Void => types.is_void(ty),
            }
        };
        // A lane of an overload is checked once the vector that binds it is
        // known: the vector parameters first, the lanes (result, start) after.
        let lane = |slot: &Slot| matches!(slot, Slot::Lane(_));
        let returns_ok = |matches: &mut dyn FnMut(Slot, TypeId) -> bool| matches(spec.returns, *returns);
        if !lane(&spec.returns) && !returns_ok(&mut matches) {
            return Err("Intrinsic has incorrect return type!".to_owned());
        }
        if *variadic
            || parameters.len() != spec.parameters.len()
            || !spec
                .parameters
                .iter()
                .zip(parameters)
                .filter(|(slot, _)| !lane(slot))
                .all(|(slot, ty)| matches(*slot, *ty))
        {
            return Err("Intrinsic has incorrect argument type!".to_owned());
        }
        if lane(&spec.returns) && !returns_ok(&mut matches) {
            return Err("Intrinsic has incorrect return type!".to_owned());
        }
        if !spec.parameters.iter().zip(parameters).filter(|(slot, _)| lane(slot)).all(|(slot, ty)| matches(*slot, *ty))
        {
            return Err("Intrinsic has incorrect argument type!".to_owned());
        }
        let mangled: String = std::iter::once(spec.name.to_owned())
            .chain(bound.iter().map(|ty| mangle(types, ty.expect("every overload appears"))))
            .collect::<Vec<_>>()
            .join(".");
        if name != mangled {
            return Err(format!("Intrinsic name not mangled correctly for type arguments! Should be: {mangled}"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `named` compared the name with every one of the 76 table entries on each
    /// call (2465 Ir a call, 211 M Ir in DSE of 600 memcpy/memset/store
    /// triples): a lookup probes a name per `.`-cut, however long the
    /// table.
    #[test]
    fn naming_an_intrinsic_does_not_scan_the_table() {
        let before = PROBES.with(std::cell::Cell::get);
        assert_eq!(Intrinsic::named("llvm.memcpy.p0.p0.i32"), Some(Intrinsic::MemCpy));
        assert_eq!(Intrinsic::named("llvm.memset"), Some(Intrinsic::MemSet));
        assert_eq!(Intrinsic::named("foo"), None);
        let probes = PROBES.with(std::cell::Cell::get) - before;
        assert!(probes <= 10, "{probes} names probed for 3 lookups");
    }

    /// Every table name, bare and with type suffixes, names its own intrinsic;
    /// a name that only shares a prefix without a `.` names none.
    #[test]
    fn every_table_name_names_its_intrinsic_with_or_without_suffixes() {
        for spec in TABLE.iter() {
            assert_eq!(Intrinsic::named(spec.name), Some(spec.intrinsic), "{}", spec.name);
            assert_eq!(Intrinsic::named(&format!("{}.p0.i32", spec.name)), Some(spec.intrinsic), "{}", spec.name);
            assert!(
                Intrinsic::named(&format!("{}x", spec.name)).is_none_or(|got| got != spec.intrinsic),
                "{}",
                spec.name
            );
        }
    }

    /// An enumerated `llvm.*` intrinsic with no entry would have no
    /// attributes at all; only the ones MIR states itself have none.
    #[test]
    fn every_enumerated_intrinsic_has_attributes_from_one_place() {
        for spec in TABLE.iter() {
            let from_table = table_set(spec.name).is_some();
            assert_ne!(from_table, spec.own.is_some(), "{}", spec.name);
        }
    }
}

#[cfg(test)]
mod length_tests {
    use super::length;
    use crate::Operand;
    use crate::context::Context;

    /// A 16-bit 40000 was read as -25536 by the selector, and a fill of it
    /// stored nothing. Every reader asks `length`, which is unsigned at the
    /// operand's own width.
    #[test]
    fn test_a_length_is_unsigned_at_the_width_of_its_type() {
        let context = Context::new();
        let (i16_, i32_) = (context.types.int(16), context.types.int(32));
        for (ty, value) in
            [(i16_, 32767), (i16_, 32768), (i16_, 40000), (i16_, 65535), (i32_, 65535), (i32_, 2_147_483_648)]
        {
            let constant = context.int(ty, value);
            assert_eq!(length(&context, Operand::Constant(constant)), Some(value as u64), "{value}");
        }
        let negative = context.int(i16_, -1);
        assert_eq!(length(&context, Operand::Constant(negative)), Some(65535), "-1 at i16 is 65535");
    }
}
