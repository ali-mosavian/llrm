//! The floating-point arms of `LibCallSimplifier` but `pow`'s (`pow.rs`), at
//! d1106deb71cc: `optimizeFloatingPointLibCall` (:4146), `optimizeSymmetric`
//! (:3147), `optimizeSqrt` (:2915) and the floating-point intrinsics of
//! `optimizeCall` (:4346); and what the arms share: the intrinsic and library
//! calls they form, `isLibFuncEmittable` and `hasFloatFn`.
//!
//! `cos`/`cosh` of `-x`, `fabs(x)` or `copysign(x, y)` are of `x`; `sin`,
//! `sinh`, `tan`, `tanh` and `erf` of `-x` are the negated call of `x`.
//! `llvm.sqrt.f64` of an extended `float` read only as `float` is
//! `llvm.sqrt.f32`, and `sqrt(x * x)` and `sqrt(x * x * y)` of fast operations
//! are `fabs`. `exp2(itofp(n))` is `ldexp(1, n)`, `llvm.ldexp` for
//! `llvm.exp2`. The shrinks are `shrink.rs`'s.
//!
//! # Deviations
//! - D9: `mergeSqrtToExp`, `sin`/`cos` to `llvm.sin`/`llvm.cos`,
//!   `fabs`/`fmin`/`fmax`/`scalbn`/`fmod` to their intrinsics and every other
//!   math arm are untranslated. Vectors are left alone.
//! - D10: a call in `sysvcc` is a C call (`isCallingConvCCompatible` names
//!   `ccc` only): x86-32 Linux writes every call so, and no pin triple does.
//! - D11: `llvm.sqrt.f64` is `llvm.sqrt.f32` under `no-builtins` too. The pin
//!   asks its library for `sqrtf`, which has no function there.
//! - D12: DEVIATE LDEXP-IN-LINE (owner x87, exit 2027-03-13, with FLDEXP-X87):
//!   `llvm.ldexp` is formed too where the target computes it in line
//!   (`Tti::computes_ldexp_in_line`) and the compile states no `ldexp`: the
//!   pin's is a call of it.

use llrm_mir::edit::Position;
use llrm_mir::intrinsics::{FloatBinary, FloatFunction, Intrinsic, mangle};
use llrm_mir::libfunc::LibFunc;
use llrm_mir::memory::{self, Effects};
use llrm_mir::module::{InstId, Operand, ValueDef};
use llrm_mir::opcode::{Attribute, BinaryOp, CallInfo, CastOp, Flags, Opcode, Tail};
use llrm_mir::passes::{Outer, Unit};
use llrm_mir::types::{FloatKind, Type, TypeId};
use llrm_mir::valuetracking::{Query, pattern};

use super::shrink::{Callee, fast_shrink, float_version, optimize_double_fp};
use super::{Carried, NewCall, Rewrite, Site, emit_carrying};
use crate::floatfold::{float, float_constant};

/// What the call being simplified is, as the builder reads it.
pub(super) struct Call {
    pub(super) ty: TypeId,
    pub(super) kind: FloatKind,
    pub(super) flags: Flags,
    pub(super) tail: Tail,
    pub(super) convention: u32,
}

pub(super) fn call_of(
    unit: &Unit,
    site: &Site,
) -> Option<Call> {
    let call = unit.function.instruction(site.call);
    let Opcode::Call(info) = &call.opcode else { return None };
    let Type::Float(kind) = *unit.context.types.get(call.ty) else { return None };
    Some(Call { ty: call.ty, kind, flags: call.flags, tail: info.tail, convention: info.calling_convention })
}

pub(super) fn arguments(
    unit: &Unit,
    site: &Site,
) -> Vec<Operand> {
    let operands = &unit.function.instruction(site.call).operands;
    operands[..operands.len() - 1].to_vec()
}

pub(super) fn place(
    unit: &mut Unit,
    site: &Site,
    opcode: Opcode,
    ty: TypeId,
    operands: Vec<Operand>,
    flags: Flags,
) -> Operand {
    let made = unit.function.create_instruction(opcode, ty, operands, flags, None);
    unit.function.insert(made, llrm_mir::edit::Position::Before(site.call)).expect("a placed instruction");
    Operand::Value(unit.function.instruction(made).result.expect("a result"))
}

/// A call of `callee` before the site, in `convention`, with no attributes of
/// its own.
fn call_before(
    unit: &mut Unit,
    site: &Site,
    callee: Operand,
    function_type: TypeId,
    convention: u32,
    mut operands: Vec<Operand>,
    ty: TypeId,
    flags: Flags,
    tail: Tail,
) -> Operand {
    let info = CallInfo {
        function_type,
        calling_convention: convention,
        return_attrs: Vec::new(),
        argument_attrs: vec![Vec::new(); operands.len()],
        attrs: Vec::new(),
        tail,
    };
    operands.push(callee);
    place(unit, site, Opcode::Call(llrm_mir::opcode::Shared::new(info)), ty, operands, flags)
}

/// `B.CreateIntrinsic(name, overloads, args)` with the flags `flags`.
pub(super) fn intrinsic(
    unit: &mut Unit,
    site: &Site,
    name: &str,
    overloads: &[TypeId],
    args: Vec<Operand>,
    returns: TypeId,
    flags: Flags,
    tail: Tail,
) -> Operand {
    let parameters: Vec<TypeId> =
        args.iter().map(|arg| unit.function.operand_type(unit.context, *arg).expect("a typed argument")).collect();
    let function_type = unit.context.types.intern(Type::Function { returns, parameters, variadic: false });
    let suffix: Vec<String> = overloads.iter().map(|ty| mangle(&unit.context.types, *ty)).collect();
    let declared = unit.declared.declare(&format!("llvm.{name}.{}", suffix.join(".")), function_type);
    let pointer = unit.context.types.ptr(0);
    let callee = Operand::Constant(unit.context.constant(llrm_mir::context::Constant {
        ty: pointer,
        kind: llrm_mir::context::ConstantKind::Global(declared),
    }));
    call_before(unit, site, callee, function_type, 0, args, returns, flags, tail)
}

/// `B.CreateUnaryIntrinsic(name, x)` with the flags `flags`.
pub(super) fn unary_intrinsic(
    unit: &mut Unit,
    site: &Site,
    name: &str,
    x: Operand,
    ty: TypeId,
    flags: Flags,
    tail: Tail,
) -> Operand {
    intrinsic(unit, site, name, &[ty], vec![x], ty, flags, tail)
}

pub(super) fn one_use(
    unit: &Unit,
    operand: Operand,
) -> bool {
    matches!(
        operand,
        Operand::Value(value) if unit.function.users(value).iter().count() == 1
    )
}

/// Whether the call `inst` does not access memory (`doesNotAccessMemory`); an
/// `intrinsic` does not.
pub(super) fn no_memory(
    unit: &Unit,
    outer: &Outer,
    inst: InstId,
    intrinsic: bool,
) -> bool {
    intrinsic || memory::of(unit.context, outer.callees(), unit.function, inst) == Effects::NONE
}

/// What the rewrite of the call left unread: the operand the pin's worklist
/// would find dead.
pub(super) fn erase_dead(
    unit: &mut Unit,
    outer: &Outer,
    operands: &[Operand],
) {
    let mut pending = operands.to_vec();
    while let Some(operand) = pending.pop() {
        let Operand::Value(value) = operand else { continue };
        let llrm_mir::module::ValueDef::Instruction(inst) = unit.function.value(value).def else { continue };
        if unit.function.is_erased(inst) || !unit.function.users(value).is_empty() {
            continue;
        }
        let removable = match &unit.function.instruction(inst).opcode {
            Opcode::FNeg
            | Opcode::Binary(BinaryOp::FMul)
            | Opcode::Cast(CastOp::FPExt | CastOp::SIToFP | CastOp::UIToFP) => true,
            Opcode::Call(_) => {
                let global = memory::callee(unit.context, unit.function, inst);
                let intrinsic = global.and_then(|id| outer.globals.get(id.0 as usize)).and_then(|one| one.intrinsic());
                matches!(
                    intrinsic,
                    Some(Intrinsic::CopySign | Intrinsic::Unary(FloatFunction::Fabs))
                )
            }
            _ => false,
        };
        if removable {
            pending.extend(unit.function.instruction(inst).operands.iter().copied());
            unit.function.erase(inst).expect("no users");
        }
    }
}

/// `isCallingConvCCompatible`, for a call that returns and takes floats. The
/// pin's `ccc` is also `sysvcc` here: it is gcc's C convention on x86-32 Linux,
/// where every call is written so (D10).
fn c_convention(
    unit: &Unit,
    site: &Site,
) -> bool {
    matches!(
        &unit.function.instruction(site.call).opcode,
        Opcode::Call(info) if matches!(info.calling_convention, 0 | llrm_mir::opcode::SYSV)
    )
}

fn strict_fp(
    unit: &Unit,
    site: &Site,
    outer: &Outer,
) -> bool {
    let strict =
        |attrs: &[Attribute]| attrs.iter().any(|attr| matches!(attr, Attribute::Flag(name) if name == "strictfp"));
    let Opcode::Call(info) = &unit.function.instruction(site.call).opcode else { return false };
    strict(&info.attrs)
        || memory::callee(unit.context, unit.function, site.call)
            .and_then(|id| outer.globals.get(id.0 as usize))
            .and_then(|one| one.function())
            .is_some_and(|callee| strict(&callee.attrs))
}

/// `optimizeFloatingPointLibCall`, for a library call `func` of the C
/// convention.
pub(super) fn lib_call(
    unit: &mut Unit,
    site: &Site,
    outer: &Outer,
    func: LibFunc,
) -> Option<Rewrite> {
    use LibFunc::*;
    let handler: fn(&mut Unit, &Site, &Outer, LibFunc) -> Option<Rewrite> = match func {
        Cos | Cosf | Cosl | Cosh | Coshf | Coshl => {
            |unit, site, _, func| symmetric(unit, site, true).or_else(|| fast_shrink_of(unit, site, func, func == Cos))
        }
        Sin | Sinf | Sinl | Sinh | Sinhf | Sinhl | Tan | Tanf | Tanl | Tanh | Tanhf | Tanhl | Erf | Erff | Erfl => {
            |unit, site, _, func| {
                symmetric(unit, site, false).or_else(|| fast_shrink_of(unit, site, func, matches!(func, Sin | Tanh)))
            }
        }
        Pow | Powf | Powl => |unit, site, outer, _| super::pow::pow(unit, site, outer, false),
        Sqrt | Sqrtf | Sqrtl => |unit, site, _, func| sqrt(unit, site, Callee::Library(func)),
        Exp2 | Exp2f | Exp2l => |unit, site, _, _| exp2(unit, site, false),
        Acos | Acosh | Asin | Atan | Cbrt | Exp | Exp10 | Expm1 => {
            |unit, site, _, func| fast_shrink_of(unit, site, func, true)
        }
        Copysign => |unit, site, _, func| {
            // Not fast-gated, and not precise.
            float_version(unit, site, func)?;
            optimize_double_fp(unit, site, Callee::Library(func), true, false).map(Rewrite::Value)
        },
        _ => return None,
    };
    if !site.info.has(func) || !c_convention(unit, site) || strict_fp(unit, site, outer) {
        return None;
    }
    handler(unit, site, outer, func)
}

/// The fast shrink of the unary `double` function `func`, where `applies`.
fn fast_shrink_of(
    unit: &mut Unit,
    site: &Site,
    func: LibFunc,
    applies: bool,
) -> Option<Rewrite> {
    let call = call_of(unit, site)?;
    if !applies {
        return None;
    }
    fast_shrink(unit, site, &call, func, false).map(Rewrite::Value)
}

/// `llvm.sin` and `llvm.cos` of a fast call: the `float` intrinsic.
fn fast_intrinsic_shrink(
    unit: &mut Unit,
    site: &Site,
    name: &'static str,
) -> Option<Rewrite> {
    let call = call_of(unit, site)?;
    if !call.flags.contains(Flags::FAST) {
        return None;
    }
    optimize_double_fp(unit, site, Callee::Intrinsic(name), false, true).map(Rewrite::Value)
}

/// The floating-point intrinsics `optimizeCall` reads.
pub(super) fn intrinsic_call(
    unit: &mut Unit,
    site: &Site,
    outer: &Outer,
    intrinsic: Intrinsic,
) -> Option<Rewrite> {
    if !c_convention(unit, site) {
        return None;
    }
    match intrinsic {
        Intrinsic::Binary(FloatBinary::Pow) => super::pow::pow(unit, site, outer, true),
        Intrinsic::Unary(FloatFunction::Sqrt) => sqrt(unit, site, Callee::Intrinsic("sqrt")),
        Intrinsic::Unary(FloatFunction::Exp2) => exp2(unit, site, true),
        Intrinsic::Unary(FloatFunction::Sin) => fast_intrinsic_shrink(unit, site, "sin"),
        Intrinsic::Unary(FloatFunction::Cos) => fast_intrinsic_shrink(unit, site, "cos"),
        _ => None,
    }
}

/// `optimizeExp2`'s `ldexp` arm: `exp2(itofp(n))` is `ldexp(1, n)`,
/// `llvm.ldexp` for the `llvm.exp2` intrinsic.
fn exp2(
    unit: &mut Unit,
    site: &Site,
    intrinsic: bool,
) -> Option<Rewrite> {
    let call = call_of(unit, site)?;
    let argument = *arguments(unit, site).first()?;
    if !intrinsic {
        if let Some(shrunk) = fast_shrink(unit, site, &call, LibFunc::Exp2, false) {
            return Some(Rewrite::Value(shrunk));
        }
    }
    ldexp_of_int_to_fp(unit, site, &call, argument, intrinsic).map(Rewrite::Value)
}

/// `optimizeSymmetricCall`.
fn symmetric(
    unit: &mut Unit,
    site: &Site,
    even: bool,
) -> Option<Rewrite> {
    let call = call_of(unit, site)?;
    let argument = *arguments(unit, site).first()?;
    let query = Query { globals: site.env.globals, ..Query::bare(unit.context, unit.function, unit.layout) };
    let negated = pattern::fneg(&query, argument).filter(|_| one_use(unit, argument));
    let stripped = negated.or_else(|| {
        if !even {
            return None;
        }
        // f(abs(x)) = f(x), f(copysign(x, y)) = f(x)
        let of = |base| pattern::intrinsic_call(&query, argument, base).and_then(|(_, args)| args.first().copied());
        of("llvm.fabs").or_else(|| of("llvm.copysign"))
    })?;
    let operands = unit.function.instruction(site.call).operands.to_vec();
    let callee = *operands.last()?;
    let Opcode::Call(info) = &unit.function.instruction(site.call).opcode else { return None };
    let function_type = info.function_type;
    let made =
        call_before(unit, site, callee, function_type, call.convention, vec![stripped], call.ty, call.flags, call.tail);
    if even || negated.is_none() {
        return Some(Rewrite::Value(made));
    }
    Some(Rewrite::Value(place(unit, site, Opcode::FNeg, call.ty, vec![made], call.flags)))
}

/// `m_FPOne`, `m_SpecificFP` and `m_AnyZeroFP`: the constant's value.
pub(super) fn value_of(
    unit: &Unit,
    operand: Operand,
) -> Option<f64> {
    float(unit.context, operand).map(|(_, value)| value)
}

/// `optimizeSqrt`: the shrink of `sqrt` and `llvm.sqrt` and the fast `fabs`
/// folds.
fn sqrt(
    unit: &mut Unit,
    site: &Site,
    callee: Callee,
) -> Option<Rewrite> {
    let call = call_of(unit, site)?;
    let argument = *arguments(unit, site).first()?;
    if emittable(unit, site, LibFunc::Sqrtf) && matches!(callee, Callee::Intrinsic(_) | Callee::Library(LibFunc::Sqrt))
    {
        if let Some(shrunk) = optimize_double_fp(unit, site, callee, false, true) {
            return Some(Rewrite::Value(shrunk));
        }
    }
    if !call.flags.contains(Flags::FAST) {
        return None;
    }
    // sqrt(x * x) -> fabs(x); sqrt((x * x) * y) -> fabs(x) * sqrt(y).
    let multiply = |unit: &Unit, operand: Operand| -> Option<(Operand, Operand, Flags)> {
        let Operand::Value(value) = operand else { return None };
        let llrm_mir::module::ValueDef::Instruction(def) = unit.function.value(value).def else { return None };
        let one = unit.function.instruction(def);
        (one.opcode == Opcode::Binary(BinaryOp::FMul) && one.flags.contains(Flags::FAST))
            .then(|| (one.operands[0], one.operands[1], one.flags))
    };
    let (left, right, flags) = multiply(unit, argument)?;
    let (repeated, other) = if left == right {
        (left, None)
    } else if let Some((a, _, _)) = multiply(unit, left).filter(|(a, b, _)| a == b) {
        (a, Some(right))
    } else if let Some((a, _, _)) = multiply(unit, right).filter(|(a, b, _)| a == b) {
        (a, Some(left))
    } else {
        return None;
    };
    let ty = call.ty;
    let absolute_tail = if other.is_none() { call.tail } else { Tail::None };
    let absolute = unary_intrinsic(unit, site, "fabs", repeated, ty, flags, absolute_tail);
    let Some(other) = other else { return Some(Rewrite::Value(absolute)) };
    let root = unary_intrinsic(unit, site, "sqrt", other, ty, flags, Tail::None);
    Some(Rewrite::Value(place(unit, site, Opcode::Binary(BinaryOp::FMul), ty, vec![absolute, root], flags)))
}

/// `isLibFuncEmittable`: the runtime has `func`, and the module's global of
/// its symbol, if any, is a function of its prototype. A routine this pass
/// formed has one.
pub(super) fn emittable(
    unit: &mut Unit,
    site: &Site,
    func: LibFunc,
) -> bool {
    let Some(name) = site.info.name(func) else { return false };
    let stated = site.routines.iter().find(|one| one.standard == func.standard_name());
    let Some(id) = unit.declared.find(stated.map_or(name, |one| &one.symbol)) else { return true };
    match site.env.globals.get(id.0 as usize) {
        None => true,
        Some(global) => global
            .function()
            .is_some_and(|function| site.info.is_valid_proto_for_lib_func(&unit.context.types, function.ty, func)),
    }
}

/// A library function in its three precisions, as `hasFloatFn` takes them.
#[derive(Clone, Copy)]
pub(super) struct Family {
    double: LibFunc,
    float: LibFunc,
    long: LibFunc,
}

impl Family {
    pub(super) const EXP: Self = Self { double: LibFunc::Exp, float: LibFunc::Expf, long: LibFunc::Expl };
    pub(super) const SQRT: Self = Self { double: LibFunc::Sqrt, float: LibFunc::Sqrtf, long: LibFunc::Sqrtl };
    pub(super) const EXP2: Self = Self { double: LibFunc::Exp2, float: LibFunc::Exp2f, long: LibFunc::Exp2l };
    pub(super) const EXP10: Self = Self { double: LibFunc::Exp10, float: LibFunc::Exp10f, long: LibFunc::Exp10l };
    pub(super) const LDEXP: Self = Self { double: LibFunc::Ldexp, float: LibFunc::Ldexpf, long: LibFunc::Ldexpl };

    /// The function of the precision `kind`: `float`, `double`, or the rest as
    /// `long double`.
    pub(super) fn of(
        self,
        kind: FloatKind,
    ) -> LibFunc {
        match kind {
            FloatKind::Float => self.float,
            FloatKind::Double => self.double,
            _ => self.long,
        }
    }
}

/// Whether the compile states the routine `func`: what the program links. An
/// intrinsic whose lowering calls `func` needs it too.
pub(super) fn states(
    site: &Site,
    func: LibFunc,
) -> bool {
    site.routines.iter().any(|one| one.standard == func.standard_name())
}

/// `hasFloatFn`: the function of `family` at `kind`, where it is emittable and
/// the compile states it (D1); none under `no-builtins`, where the pin's TLI
/// has no function.
pub(super) fn float_fn(
    unit: &mut Unit,
    site: &Site,
    family: Family,
    kind: FloatKind,
) -> Option<LibFunc> {
    let func = family.of(kind);
    (!site.no_builtins && states(site, func) && emittable(unit, site, func)).then_some(func)
}

/// `emitUnaryFloatFnCall`: the call of `func` on `args`, from a `func` that
/// `float_fn` found for a formed call.
pub(super) fn float_call(
    unit: &mut Unit,
    site: &Site,
    func: LibFunc,
    args: Vec<Operand>,
    returns: TypeId,
    carried: Carried,
) -> Operand {
    let params =
        args.iter().map(|arg| unit.function.operand_type(unit.context, *arg).expect("a typed argument")).collect();
    let new = NewCall { standard: func.standard_name(), args, returns, params };
    let call =
        emit_carrying(unit, site.routines, site.info, site.env.globals, new, carried, Position::Before(site.call))
            .expect("a routine the compile states");
    Operand::Value(unit.function.instruction(call).result.expect("a result"))
}

/// `Carried` with the attributes of the call `inst`, but `speculatable`: a
/// library call is not.
pub(super) fn carried_attributes(
    unit: &Unit,
    inst: InstId,
    mut carried: Carried,
) -> Carried {
    if let Opcode::Call(info) = &unit.function.instruction(inst).opcode {
        carried.attrs = info
            .attrs
            .iter()
            .filter(|attr| !matches!(attr, Attribute::Flag(name) if name == "speculatable"))
            .cloned()
            .collect();
        carried.return_attrs = info.return_attrs.clone();
        carried.argument_attrs = info.argument_attrs.clone();
    }
    carried
}

/// `getIntToFPVal`: the integer `i2f` converts, widened to `int`; none for
/// what is no `sitofp` or `uitofp`, or an integer `int` does not hold (an
/// `int`-wide one through `uitofp`).
pub(super) fn int_to_fp_value(
    unit: &mut Unit,
    site: &Site,
    i2f: Operand,
) -> Option<Operand> {
    let Operand::Value(value) = i2f else { return None };
    let ValueDef::Instruction(def) = unit.function.value(value).def else { return None };
    let convert = unit.function.instruction(def);
    let signed = match convert.opcode {
        Opcode::Cast(CastOp::SIToFP) => true,
        Opcode::Cast(CastOp::UIToFP) => false,
        _ => return None,
    };
    let source = convert.operands[0];
    let bits = unit.context.types.int_bits(unit.function.operand_type(unit.context, source)?)?;
    let width = unit.context.types.int_bits(site.int)?;
    match bits.cmp(&width) {
        std::cmp::Ordering::Less => {
            let widen = if signed { CastOp::SExt } else { CastOp::ZExt };
            Some(place(unit, site, Opcode::Cast(widen), site.int, vec![source], Flags::default()))
        }
        std::cmp::Ordering::Equal if signed => Some(source),
        _ => None,
    }
}

/// `ldexp(1.0, n)` for `i2f` an `itofp(n)`: `llvm.ldexp` where `intrinsic`
/// (the call replaced does not access memory) and the target computes it in
/// line (D12) or the compile states the routine, else a call of the routine.
pub(super) fn ldexp_of_int_to_fp(
    unit: &mut Unit,
    site: &Site,
    call: &Call,
    i2f: Operand,
    intrinsic_form: bool,
) -> Option<Operand> {
    // The pin forms the intrinsic under `no-builtins` too.
    let routine = if intrinsic_form {
        let in_line = llrm_mir::tti::Ty::of(&unit.context.types, call.ty)
            .zip(site.tti)
            .is_some_and(|(ty, tti)| tti.computes_ldexp_in_line(ty));
        if !in_line && !states(site, Family::LDEXP.of(call.kind)) {
            return None;
        }
        None
    } else {
        Some(float_fn(unit, site, Family::LDEXP, call.kind)?)
    };
    let exponent = int_to_fp_value(unit, site, i2f)?;
    let one = float_constant(unit.context, call.ty, call.kind, 1.0);
    Some(match routine {
        None => {
            intrinsic(unit, site, "ldexp", &[call.ty, site.int], vec![one, exponent], call.ty, call.flags, call.tail)
        }
        Some(func) => {
            let carried = Carried { flags: call.flags, tail: call.tail, ..Carried::default() };
            float_call(unit, site, func, vec![one, exponent], call.ty, carried)
        }
    })
}

/// `B.CreateFMul`: its folder gives `x * 1.0` as `x`.
pub(super) fn fmul(
    unit: &mut Unit,
    site: &Site,
    call: &Call,
    left: Operand,
    right: Operand,
) -> Operand {
    if value_of(unit, right) == Some(1.0) {
        return left;
    }
    if value_of(unit, left) == Some(1.0) {
        return right;
    }
    place(unit, site, Opcode::Binary(BinaryOp::FMul), call.ty, vec![left, right], call.flags)
}

/// `exp2(operand)` with the call's flags and tail kind: `llvm.exp2`, or a call
/// of the stated `routine`.
pub(super) fn exp2_of(
    unit: &mut Unit,
    site: &Site,
    call: &Call,
    operand: Operand,
    routine: Option<LibFunc>,
) -> Operand {
    match routine {
        None => intrinsic(unit, site, "exp2", &[call.ty], vec![operand], call.ty, call.flags, call.tail),
        Some(func) => {
            let carried = Carried { flags: call.flags, tail: call.tail, ..Carried::default() };
            float_call(unit, site, func, vec![operand], call.ty, carried)
        }
    }
}
