//! `optimizeDoubleFP` (:2064) of `LibCallSimplifier` at d1106deb71cc: a
//! `double` math call of extended `float` operands (or constants a `float`
//! holds) is the `float` call, extended.
//!
//! `g((double) x)` is `(double) gf(x)`: `llvm.g.f32` for an intrinsic, else a
//! call of `gf` where the compile states it. A call that must be `isPrecise`
//! has only `fptrunc` to `float` users.
//!
//! # Deviations
//! - `optimizeLog`'s shrink and `llvm.sincos`' are untranslated.

use llrm_mir::libfunc::{LibFunc, TargetLibraryInfo};
use llrm_mir::module::{Operand, ValueDef};
use llrm_mir::opcode::{CastOp, Opcode, Tail};
use llrm_mir::passes::Unit;
use llrm_mir::types::{FloatKind, Type};

use super::math::{Call, arguments, call_of, carried_attributes, emittable, float_call, intrinsic, place, value_of};
use super::{Carried, Site};
use crate::floatfold::float_constant;

/// What the call being shrunk calls.
#[derive(Clone, Copy)]
pub(super) enum Callee {
    Library(LibFunc),
    /// `sin` of `llvm.sin.f64`.
    Intrinsic(&'static str),
}

/// `valueHasFloatPrecision`: `value` as a `float` operand, where it is an
/// extended `float` or a constant a `float` holds.
fn float_precision(
    unit: &mut Unit,
    value: Operand,
) -> Option<Operand> {
    let float = unit.context.types.intern(Type::Float(FloatKind::Float));
    if let Operand::Value(id) = value {
        let ValueDef::Instruction(def) = unit.function.value(id).def else { return None };
        let one = unit.function.instruction(def);
        if one.opcode != Opcode::Cast(CastOp::FPExt) {
            return None;
        }
        let source = one.operands[0];
        return (unit.function.operand_type(unit.context, source)? == float).then_some(source);
    }
    let number = value_of(unit, value)?;
    (f64::from(number as f32) == number).then(|| float_constant(unit.context, float, FloatKind::Float, number))
}

/// The `float` function of the library function `func`: `hasFloatVersion`
/// (`isLibFuncEmittable` of its name and `f`).
pub(super) fn float_version(
    unit: &mut Unit,
    site: &Site,
    func: LibFunc,
) -> Option<LibFunc> {
    let float = TargetLibraryInfo::get_lib_func_by_name(&format!("{}f", func.standard_name()))?;
    emittable(unit, site, float).then_some(float)
}

/// `optimizeDoubleFP` for the call being simplified: the extended call, or
/// none.
pub(super) fn optimize_double_fp(
    unit: &mut Unit,
    site: &Site,
    callee: Callee,
    binary: bool,
    precise: bool,
) -> Option<Operand> {
    let call = call_of(unit, site)?;
    if call.kind != FloatKind::Double {
        return None;
    }
    if precise && !only_truncated(unit, site) {
        return None;
    }
    let operands = arguments(unit, site);
    let wanted = if binary { 2 } else { 1 };
    if operands.len() != wanted {
        return None;
    }
    let narrow: Vec<Operand> = operands.iter().map(|one| float_precision(unit, *one)).collect::<Option<_>>()?;
    let float = unit.context.types.intern(Type::Float(FloatKind::Float));
    let shrunk = match callee {
        Callee::Library(func) => {
            // `float expf(float x) { return (float) exp((double) x); }` is not
            // an infinite loop.
            let name = site.info.name(func).unwrap_or_else(|| func.standard_name());
            let caller = unit.id.and_then(|id| site.env.globals.get(id.0 as usize)).and_then(|one| one.name.as_deref());
            if caller.is_some_and(|caller| caller.strip_suffix('f') == Some(name)) {
                return None;
            }
            let shrunk = float_version(unit, site, func)?;
            if !site.routines.iter().any(|one| one.standard == shrunk.standard_name()) {
                return None;
            }
            let carried = Carried { flags: call.flags, tail: Tail::None, ..Carried::default() };
            let carried = carried_attributes(unit, site.call, carried);
            float_call(unit, site, shrunk, narrow, float, carried)
        }
        Callee::Intrinsic(name) => intrinsic(unit, site, name, &[float], narrow, float, call.flags, Tail::None),
    };
    Some(place(unit, site, Opcode::Cast(CastOp::FPExt), call.ty, vec![shrunk], call.flags))
}

/// `isPrecise`: every use of the result is a `fptrunc` to `float`.
fn only_truncated(
    unit: &mut Unit,
    site: &Site,
) -> bool {
    let Some(result) = unit.function.instruction(site.call).result else { return false };
    let float = unit.context.types.intern(Type::Float(FloatKind::Float));
    unit.function
        .users(result)
        .iter()
        .all(
            |used| {
                let user = unit.function.instruction(used.user);
                user.opcode == Opcode::Cast(CastOp::FPTrunc) && user.ty == float
            },
        )
}

/// `UnsafeFPShrink` and `hasFloatVersion` of the library function `func`: the
/// fast call shrinks, precisely, where its `float` version is emittable.
pub(super) fn fast_shrink(
    unit: &mut Unit,
    site: &Site,
    call: &Call,
    func: LibFunc,
    binary: bool,
) -> Option<Operand> {
    if !call.flags.contains(llrm_mir::opcode::Flags::FAST) {
        return None;
    }
    float_version(unit, site, func)?;
    optimize_double_fp(unit, site, Callee::Library(func), binary, true)
}
