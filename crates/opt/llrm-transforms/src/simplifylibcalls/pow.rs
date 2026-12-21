//! `optimizePow` (:2499) of `LibCallSimplifier` at d1106deb71cc, and the
//! `replacePowWithExp` (:2248) and `replacePowWithSqrt` (:2441) it calls.
//!
//! The builders it shares with the other floating-point arms are `math.rs`'s.

use llrm_mir::libfunc::LibFunc;
use llrm_mir::memory;
use llrm_mir::module::Operand;
use llrm_mir::opcode::{BinaryOp, Flags, FloatPredicate, Opcode, Tail};
use llrm_mir::passes::{Outer, Unit};

use super::math::{Call, arguments, call_of, no_memory, one_use, place, unary_intrinsic, value_of};
use super::{Rewrite, Site};
use crate::floatfold::float_constant;

/// `optimizePow`.
pub(super) fn pow(
    unit: &mut Unit,
    site: &Site,
    outer: &Outer,
    intrinsic: bool,
) -> Option<Rewrite> {
    let call = call_of(unit, site)?;
    let [base, exponent] = arguments(unit, site)[..] else { return None };
    let constant = |unit: &Unit, number: f64| float_constant(unit.context, call.ty, call.kind, number);
    // pow(1.0, x) -> 1.0
    if value_of(unit, base) == Some(1.0) {
        return Some(Rewrite::Value(base));
    }
    if constant_base(unit, outer, base, &call) {
        return None;
    }
    let exponent_value = value_of(unit, exponent)?;
    // pow(x, -1.0) -> 1.0 / x
    if exponent_value == -1.0 {
        let one = constant(unit, 1.0);
        return Some(Rewrite::Value(place(
            unit,
            site,
            Opcode::Binary(BinaryOp::FDiv),
            call.ty,
            vec![one, base],
            call.flags,
        )));
    }
    // pow(x, +/-0.0) -> 1.0
    if exponent_value == 0.0 {
        return Some(Rewrite::Value(constant(unit, 1.0)));
    }
    // pow(x, 1.0) -> x
    if exponent_value == 1.0 {
        return Some(Rewrite::Value(base));
    }
    if !no_memory(unit, site, outer, intrinsic) {
        return None;
    }
    // pow(x, 2.0) -> x * x
    if exponent_value == 2.0 {
        return Some(Rewrite::Value(place(
            unit,
            site,
            Opcode::Binary(BinaryOp::FMul),
            call.ty,
            vec![base, base],
            call.flags,
        )));
    }
    pow_to_sqrt(unit, site, &call, base, exponent_value)
}

/// What `replacePowWithExp` may turn into a library call: a constant base, or
/// a fast `exp` or `exp2` of one use under a fast `pow`.
fn constant_base(
    unit: &Unit,
    outer: &Outer,
    base: Operand,
    call: &Call,
) -> bool {
    if value_of(unit, base).is_some() {
        return true;
    }
    let Operand::Value(value) = base else { return false };
    let llrm_mir::module::ValueDef::Instruction(def) = unit.function.value(value).def else { return false };
    if !call.flags.contains(Flags::FAST)
        || !one_use(unit, base)
        || !unit.function.instruction(def).flags.contains(Flags::FAST)
    {
        return false;
    }
    let func = memory::callee(unit.context, unit.function, def)
        .and_then(|id| outer.globals.get(id.0 as usize))
        .and_then(|one| llrm_mir::libfunc::TargetLibraryInfo::get_lib_func_by_name(one.name.as_deref()?));
    matches!(
        func,
        Some(LibFunc::Exp | LibFunc::Expf | LibFunc::Expl | LibFunc::Exp2 | LibFunc::Exp2f | LibFunc::Exp2l)
    )
}

/// `replacePowWithSqrt` of a call that does not access memory.
fn pow_to_sqrt(
    unit: &mut Unit,
    site: &Site,
    call: &Call,
    base: Operand,
    exponent: f64,
) -> Option<Rewrite> {
    if exponent != 0.5 && exponent != -0.5 {
        return None;
    }
    let negative = exponent < 0.0;
    // 1 / sqrt(x) rounds twice: it needs afn or reassoc.
    if negative && !call.flags.contains(Flags::AFN) && !call.flags.contains(Flags::REASSOC) {
        return None;
    }
    let (flags, ty) = (call.flags, call.ty);
    let signed_zero = !flags.contains(Flags::NSZ);
    // copyFlags lands on the outermost call.
    let mut result =
        unary_intrinsic(unit, site, "sqrt", base, ty, flags, if signed_zero { Tail::None } else { call.tail });
    if signed_zero {
        // The signed-zero base: fabs(sqrt(x)).
        result = unary_intrinsic(unit, site, "fabs", result, ty, flags, call.tail);
    }
    // The non-finite base: x == -inf ? +inf : sqrt(x).
    if !flags.contains(Flags::NINF) {
        let positive = float_constant(unit.context, ty, call.kind, f64::INFINITY);
        let negative_infinity = float_constant(unit.context, ty, call.kind, f64::NEG_INFINITY);
        let i1 = unit.context.types.int(1);
        let is_inf = place(unit, site, Opcode::FCmp(FloatPredicate::Oeq), i1, vec![base, negative_infinity], flags);
        result = place(unit, site, Opcode::Select, ty, vec![is_inf, positive, result], flags);
    }
    if negative {
        let one = float_constant(unit.context, ty, call.kind, 1.0);
        result = place(unit, site, Opcode::Binary(BinaryOp::FDiv), ty, vec![one, result], flags);
    }
    Some(Rewrite::Value(result))
}
