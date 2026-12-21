//! The floating-point arms of `LibCallSimplifier` that form no library
//! symbol, at d1106deb71cc: `optimizeFloatingPointLibCall` (:4146),
//! `optimizeSymmetric` (:3147), `optimizeSqrt` (:2915) and the `llvm.pow` and
//! `llvm.sqrt` cases of `optimizeCall` (:4346); `optimizePow` is `pow.rs`.
//!
//! `cos`/`cosh` of `-x`, `fabs(x)` or `copysign(x, y)` are of `x`; `sin`,
//! `sinh`, `tan`, `tanh` and `erf` of `-x` are the negated call of `x`.
//! `pow(1, x)` and `pow(x, +-0)` are 1, `pow(x, 1)` is `x`, `pow(x, -1)` is
//! `1 / x`; where the call does not access memory `pow(x, 2)` is `x * x` and
//! `pow(x, +-0.5)` is `llvm.sqrt`. `llvm.sqrt.f64` of an extended `float` read
//! only as `float` is `llvm.sqrt.f32`, and `sqrt(x * x)` and
//! `sqrt(x * x * y)` of fast operations are `fabs`.
//!
//! # Deviations
//! - D8: `replacePowWithExp`, `powi` and the `pow` to `powf` shrink form a
//!   library symbol or are `powi`: a `pow` with a constant base but 1, or a
//!   fast `pow` of a fast `exp` or `exp2`, is left as it is. A `pow` that
//!   accesses memory is left past `pow(x, +-1)`, `pow(x, +-0)` and `pow(x, 1)`
//!   (`getSqrtCall` emits the `sqrt` call).
//! - D9: the `sqrt` call to `sqrtf` shrink, `mergeSqrtToExp`, `sin`/`cos` to
//!   `llvm.sin`/`llvm.cos`, `fabs`/`fmin`/`fmax`/`scalbn`/`fmod` to their
//!   intrinsics and every other math arm are untranslated. Vectors are left
//!   alone.
//! - D10: a call in `sysvcc` is a C call (`isCallingConvCCompatible` names
//!   `ccc` only): x86-32 Linux writes every call so, and no pin triple does.

use llrm_mir::intrinsics::{FloatBinary, FloatFunction, Intrinsic, mangle};
use llrm_mir::libfunc::LibFunc;
use llrm_mir::memory::{self, Effects};
use llrm_mir::module::Operand;
use llrm_mir::opcode::{Attribute, BinaryOp, CallInfo, CastOp, Flags, Opcode, Tail};
use llrm_mir::passes::{Outer, Unit};
use llrm_mir::types::{FloatKind, Type, TypeId};
use llrm_mir::valuetracking::{Query, pattern};

use super::{Rewrite, Site};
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
    place(unit, site, Opcode::Call(Box::new(info)), ty, operands, flags)
}

/// `B.CreateUnaryIntrinsic(fabs | sqrt, x)` with the flags `flags`.
pub(super) fn unary_intrinsic(
    unit: &mut Unit,
    site: &Site,
    name: &str,
    x: Operand,
    ty: TypeId,
    flags: Flags,
    tail: Tail,
) -> Operand {
    let function_type =
        unit.context.types.intern(Type::Function { returns: ty, parameters: vec![ty], variadic: false });
    let declared = unit.declared.declare(&format!("llvm.{name}.{}", mangle(&unit.context.types, ty)), function_type);
    let pointer = unit.context.types.ptr(0);
    let callee = Operand::Constant(unit.context.constant(llrm_mir::context::Constant {
        ty: pointer,
        kind: llrm_mir::context::ConstantKind::Global(declared),
    }));
    call_before(unit, site, callee, function_type, 0, vec![x], ty, flags, tail)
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

/// Whether the call does not access memory (`doesNotAccessMemory`).
pub(super) fn no_memory(
    unit: &Unit,
    site: &Site,
    outer: &Outer,
    intrinsic: bool,
) -> bool {
    intrinsic || memory::of(unit.context, outer.callees(), unit.function, site.call) == Effects::NONE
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
            Opcode::FNeg | Opcode::Binary(BinaryOp::FMul) | Opcode::Cast(CastOp::FPExt) => true,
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

/// `optimizeFloatingPointLibCall`'s arms that form no symbol, for a library
/// call `func` of the C convention.
pub(super) fn lib_call(
    unit: &mut Unit,
    site: &Site,
    outer: &Outer,
    func: LibFunc,
) -> Option<Rewrite> {
    use LibFunc::*;
    let handler: fn(&mut Unit, &Site, &Outer) -> Option<Rewrite> = match func {
        Cos | Cosf | Cosl | Cosh | Coshf | Coshl => |unit, site, _| symmetric(unit, site, true),
        Sin | Sinf | Sinl | Sinh | Sinhf | Sinhl | Tan | Tanf | Tanl | Tanh | Tanhf | Tanhl | Erf | Erff | Erfl => {
            |unit, site, _| symmetric(unit, site, false)
        }
        Pow | Powf | Powl => |unit, site, outer| super::pow::pow(unit, site, outer, false),
        Sqrt | Sqrtf | Sqrtl => |unit, site, _| sqrt(unit, site, false),
        _ => return None,
    };
    if !site.info.has(func) || !c_convention(unit, site) || strict_fp(unit, site, outer) {
        return None;
    }
    handler(unit, site, outer)
}

/// The `llvm.pow` and `llvm.sqrt` cases of `optimizeCall`.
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
        Intrinsic::Unary(FloatFunction::Sqrt) => sqrt(unit, site, true),
        _ => None,
    }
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

/// `optimizeSqrt`: the shrink of the intrinsic and the fast `fabs` folds.
fn sqrt(
    unit: &mut Unit,
    site: &Site,
    intrinsic: bool,
) -> Option<Rewrite> {
    let call = call_of(unit, site)?;
    let argument = *arguments(unit, site).first()?;
    if intrinsic && call.kind == FloatKind::Double {
        if let Some(shrunk) = shrink(unit, site, &call, argument) {
            return Some(shrunk);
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

/// `optimizeUnaryDoubleFP` of `llvm.sqrt.f64`, `isPrecise`: every use of the
/// result is a `fptrunc` to `float`, and the argument an extended `float` or a
/// constant a `float` holds.
fn shrink(
    unit: &mut Unit,
    site: &Site,
    call: &Call,
    argument: Operand,
) -> Option<Rewrite> {
    let result = unit.function.instruction(site.call).result?;
    let float_type = unit.context.types.intern(Type::Float(FloatKind::Float));
    let only_truncated = unit
        .function
        .users(result)
        .iter()
        .all(
            |used| {
                let user = unit.function.instruction(used.user);
                user.opcode == Opcode::Cast(CastOp::FPTrunc) && user.ty == float_type
            },
        );
    if !only_truncated {
        return None;
    }
    let narrow = match argument {
        Operand::Value(value) => {
            let llrm_mir::module::ValueDef::Instruction(def) = unit.function.value(value).def else { return None };
            let one = unit.function.instruction(def);
            if one.opcode != Opcode::Cast(CastOp::FPExt) {
                return None;
            }
            let source = one.operands[0];
            (unit.function.operand_type(unit.context, source)? == float_type).then_some(source)?
        }
        constant => {
            let number = value_of(unit, constant)?;
            if f64::from(number as f32) != number {
                return None;
            }
            float_constant(unit.context, float_type, FloatKind::Float, number)
        }
    };
    if !emittable(unit, site, LibFunc::Sqrtf) {
        return None;
    }
    let root = unary_intrinsic(unit, site, "sqrt", narrow, float_type, call.flags, Tail::None);
    Some(Rewrite::Value(place(unit, site, Opcode::Cast(CastOp::FPExt), call.ty, vec![root], call.flags)))
}

/// `isLibFuncEmittable`: the runtime has `func`, and the module's global of
/// its name, if any, is a function of its prototype. A routine this pass
/// formed has one.
pub(super) fn emittable(
    unit: &mut Unit,
    site: &Site,
    func: LibFunc,
) -> bool {
    let Some(name) = site.info.name(func) else { return false };
    let Some(id) = unit.declared.find(name) else { return true };
    match site.env.globals.get(id.0 as usize) {
        None => true,
        Some(global) => global
            .function()
            .is_some_and(|function| site.info.is_valid_proto_for_lib_func(&unit.context.types, function.ty, func)),
    }
}
