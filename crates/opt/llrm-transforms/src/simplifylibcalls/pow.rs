//! `optimizePow` (:2499) of `LibCallSimplifier` at d1106deb71cc, and the
//! `replacePowWithExp` (:2248) and `replacePowWithSqrt` (:2441) it calls.
//!
//! The builders it shares with the other floating-point arms are `math.rs`'s.
//!
//! `pow(1, x)` and `pow(x, +-0)` are 1, `pow(x, 1)` is `x`, `pow(x, -1)` is
//! `1 / x`; where the call does not access memory `pow(x, 2)` is `x * x` and
//! `pow(x, +-0.5)` is `llvm.sqrt`. `pow(exp(x), y)` and `pow(exp2(x), y)` of
//! fast calls, the inner one used once, are `exp(x * y)` and `exp2(x * y)`:
//! `llvm.exp` or `llvm.exp2` where the inner call does not access memory, else
//! a call of the routine the compile states. `pow(2, itofp(n))` is
//! `ldexp(1, n)`, `llvm.ldexp` where the call does not access memory;
//! `pow(2 ** n, x)` is `exp2(n * x)`, `llvm.exp2` or the stated routine;
//! `pow(10, x)` is `exp10(x)` where the runtime has it (Darwin's alone);
//! `pow(c, x)` is `exp2(log2(c) * x)` under `afn` and `nnan`. `pow(x, +-0.5)`
//! of a call that reads memory is the `sqrt` call, where the base is not an
//! infinity. Under `afn` a constant integer exponent, or one and a half more,
//! and an `itofp(n)` one are `llvm.powi` (and `* sqrt`).
//!
//! # Deviations
//! - D8: the constant-exponent `powi` arm is for `float` and `double` alone.

use llrm_mir::apfloat::{ApFloat, IEEE_DOUBLE, semantics_of};
use llrm_mir::fpclass::FC_INF;
use llrm_mir::fpclass::RoundingMode;
use llrm_mir::libfunc::{LibFunc, TargetLibraryInfo};
use llrm_mir::memory;
use llrm_mir::module::{Operand, ValueDef};
use llrm_mir::opcode::{BinaryOp, Flags, FloatPredicate, Opcode, Tail};
use llrm_mir::passes::{Outer, Unit};
use llrm_mir::types::FloatKind;
use llrm_mir::valuetracking::Query;
use llrm_mir::valuetracking::fp::compute_known_fp_class;

use super::math::{
    Call, Family, arguments, call_of, carried_attributes, emittable, exp2_of, float_call, float_fn, fmul,
    int_to_fp_value, intrinsic, ldexp_of_int_to_fp, no_memory, one_use, place, states, unary_intrinsic, value_of,
};
use super::shrink::{Callee, float_version, optimize_double_fp};
use super::{Carried, Rewrite, Site};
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
    let memory_free = no_memory(unit, outer, site.call, intrinsic);
    let constant = |unit: &Unit, number: f64| float_constant(unit.context, call.ty, call.kind, number);
    // pow(1.0, x) -> 1.0
    if value_of(unit, base) == Some(1.0) {
        return Some(Rewrite::Value(base));
    }
    if let Some(made) = replace_with_exp(unit, site, outer, &call, base, exponent, memory_free) {
        return Some(Rewrite::Value(made));
    }
    let approximate = call.flags.contains(Flags::AFN);
    if let Some(value) = value_of(unit, exponent) {
        // pow(x, -1.0) -> 1.0 / x
        if value == -1.0 {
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
        if value == 0.0 {
            return Some(Rewrite::Value(constant(unit, 1.0)));
        }
        // pow(x, 1.0) -> x
        if value == 1.0 {
            return Some(Rewrite::Value(base));
        }
        // pow(x, 2.0) -> x * x
        if value == 2.0 && memory_free {
            return Some(Rewrite::Value(place(
                unit,
                site,
                Opcode::Binary(BinaryOp::FMul),
                call.ty,
                vec![base, base],
                call.flags,
            )));
        }
        if let Some(made) = pow_to_sqrt(unit, site, &call, base, value, memory_free) {
            return Some(made);
        }
        if approximate {
            match powi_of_constant(unit, site, &call, base, value, memory_free) {
                Powi::Made(made) => return Some(Rewrite::Value(made)),
                Powi::Stop => return None,
                Powi::Next => {}
            }
        }
    }
    // powf(x, itofp(y)) -> powi(x, y)
    if approximate && let Some(int) = int_to_fp_value(unit, site, exponent) {
        let made = powi(unit, site, &call, base, int);
        return Some(Rewrite::Value(made));
    }
    // pow(extended float, extended float) -> extended powf: for `pow` alone.
    if !intrinsic && call.flags.contains(Flags::FAST) {
        float_version(unit, site, LibFunc::Pow)?;
        return optimize_double_fp(unit, site, Callee::Library(LibFunc::Pow), true, true).map(Rewrite::Value);
    }
    None
}

/// What `optimizePow`'s constant-exponent `powi` arm decided.
enum Powi {
    Made(Operand),
    /// `return nullptr`: the exponent is neither an integer nor one and a half.
    Stop,
    /// Fall through to the arms after it.
    Next,
}

/// `llvm.powi(base, n)` with the call's flags and tail kind.
fn powi(
    unit: &mut Unit,
    site: &Site,
    call: &Call,
    base: Operand,
    exponent: Operand,
) -> Operand {
    let int = unit.function.operand_type(unit.context, exponent).expect("a typed exponent");
    intrinsic(unit, site, "powi", &[call.ty, int], vec![base, exponent], call.ty, call.flags, call.tail)
}

/// `pow(x, n)` is `powi(x, n)` for a constant integer `n` that fits `int`, and
/// `powi(x, n - 1/2) * sqrt(x)` for one and a half more (rounded toward
/// negative infinity, as the pin does); under `afn`.
fn powi_of_constant(
    unit: &mut Unit,
    site: &Site,
    call: &Call,
    base: Operand,
    exponent: f64,
    memory_free: bool,
) -> Powi {
    if exponent == 0.5 || exponent == -0.5 || !matches!(call.kind, FloatKind::Float | FloatKind::Double) {
        return Powi::Next;
    }
    let is_integer = |number: f64| number.is_finite() && number.fract() == 0.0;
    let half = !is_integer(exponent.abs());
    let integer = if half {
        // `ExpoA + ExpoA` is an integer only for an integer plus one half.
        let doubled = exponent.abs() + exponent.abs();
        if !is_integer(doubled) {
            return Powi::Stop;
        }
        exponent.floor()
    } else {
        exponent
    };
    let bits = unit.context.types.int_bits(site.int).expect("an integer `int`");
    let limit = (bits - 1).min(62);
    let fits = integer >= -(2f64.powi(limit as i32)) && integer < 2f64.powi(limit as i32);
    let square_root = if half {
        // `getSqrtCall` needs a routine to call where the pow reads memory.
        if !memory_free && float_fn(unit, site, Family::SQRT, call.kind).is_none() {
            return Powi::Stop;
        }
        true
    } else {
        false
    };
    if !fits {
        return Powi::Next;
    }
    let sqrt = square_root.then(|| {
        if memory_free {
            unary_intrinsic(unit, site, "sqrt", base, call.ty, call.flags, Tail::None)
        } else {
            let func = float_fn(unit, site, Family::SQRT, call.kind).expect("checked");
            float_call(unit, site, func, vec![base], call.ty, Carried { flags: call.flags, ..Carried::default() })
        }
    });
    let constant = Operand::Constant(unit.context.int(site.int, integer as i128));
    let power = powi(unit, site, call, base, constant);
    match sqrt {
        Some(root) => {
            Powi::Made(place(unit, site, Opcode::Binary(BinaryOp::FMul), call.ty, vec![power, root], call.flags))
        }
        None => Powi::Made(power),
    }
}

/// `replacePowWithExp`.
fn replace_with_exp(
    unit: &mut Unit,
    site: &Site,
    outer: &Outer,
    call: &Call,
    base: Operand,
    exponent: Operand,
    memory_free: bool,
) -> Option<Operand> {
    if let Some(made) = pow_of_exp(unit, site, outer, call, base, exponent) {
        return Some(made);
    }
    let base_value = value_of(unit, base)?;
    // pow(2.0, itofp(x)) is ldexp(1.0, x)
    if base_value == 2.0 {
        if let Some(made) = ldexp_of_int_to_fp(unit, site, call, exponent, memory_free) {
            return Some(made);
        }
    }
    // pow(2.0 ** n, x) is exp2(n * x)
    if let Some(made) = pow_of_power_of_two(unit, site, call, base_value, exponent, memory_free) {
        return Some(made);
    }
    // pow(10.0, x) is exp10(x)
    if base_value == 10.0 {
        if let Some(made) = pow_of_ten(unit, site, call, exponent, memory_free) {
            return Some(made);
        }
    }
    pow_of_constant_log(unit, site, call, base_value, exponent, memory_free)
}

/// `pow(c, x)` is `exp2(log2(c) * x)` under `afn` and `nnan`, for a finite
/// positive `c` of `float` or `double`: `llvm.exp2` where the call does not
/// access memory, else the stated routine.
fn pow_of_constant_log(
    unit: &mut Unit,
    site: &Site,
    call: &Call,
    base: f64,
    exponent: Operand,
    memory_free: bool,
) -> Option<Operand> {
    if !(call.flags.contains(Flags::AFN) && call.flags.contains(Flags::NNAN) && base.is_finite() && base > 0.0) {
        return None;
    }
    let log = match call.kind {
        FloatKind::Float => f64::from((base as f32).log2()),
        FloatKind::Double => base.log2(),
        _ => return None,
    };
    // The pin forms the intrinsic under `no-builtins` too.
    let available = if memory_free {
        if !states(site, Family::EXP2.of(call.kind)) {
            return None;
        }
        None
    } else {
        Some(float_fn(unit, site, Family::EXP2, call.kind)?)
    };
    let scale = float_constant(unit.context, call.ty, call.kind, log);
    let product = fmul(unit, site, call, scale, exponent);
    Some(exp2_of(unit, site, call, product, available))
}

/// `n` of a base `2 ** n` or `2 ** -n`, the integer 2 to 2 ** 62
/// `convertToInteger` holds: the base or its reciprocal, rounded to nearest, is
/// that integer.
fn power_of_two_exponent(
    call: &Call,
    base: f64,
) -> Option<f64> {
    let semantics = semantics_of(call.kind);
    let in_semantics = |number: f64| {
        let mut value = ApFloat::from_bits(IEEE_DOUBLE, u128::from(number.to_bits()));
        value.convert(semantics, RoundingMode::NearestTiesToEven);
        value
    };
    let base = in_semantics(base);
    let mut reciprocal = in_semantics(1.0);
    reciprocal.divide(&base, RoundingMode::NearestTiesToEven);
    let is_reciprocal = reciprocal.is_integer();
    if !base.is_integer() && !is_reciprocal {
        return None;
    }
    let integer = if is_reciprocal { reciprocal } else { base };
    // `NI > 1 && NI.isPowerOf2()`, `NI` a signed 64-bit integer.
    let log = integer.get_exact_log2();
    (1..=62).contains(&log).then(|| f64::from(log) * if is_reciprocal { -1.0 } else { 1.0 })
}

/// `pow(2.0 ** n, x)` is `exp2(n * x)`: `llvm.exp2` where the call does not
/// access memory, else the stated routine; both need the compile to state it.
fn pow_of_power_of_two(
    unit: &mut Unit,
    site: &Site,
    call: &Call,
    base: f64,
    exponent: Operand,
    memory_free: bool,
) -> Option<Operand> {
    let available = float_fn(unit, site, Family::EXP2, call.kind)?;
    let scale = float_constant(unit.context, call.ty, call.kind, power_of_two_exponent(call, base)?);
    let product = fmul(unit, site, call, exponent, scale);
    Some(exp2_of(unit, site, call, product, (!memory_free).then_some(available)))
}

/// `pow(10.0, x)` is `exp10(x)`: `llvm.exp10` where the call does not access
/// memory, else the stated routine; both need the runtime to have it (Darwin's
/// alone does).
fn pow_of_ten(
    unit: &mut Unit,
    site: &Site,
    call: &Call,
    exponent: Operand,
    memory_free: bool,
) -> Option<Operand> {
    let available = float_fn(unit, site, Family::EXP10, call.kind)?;
    if memory_free {
        // `copyIRFlags`: the flags, not the tail kind.
        return Some(intrinsic(unit, site, "exp10", &[call.ty], vec![exponent], call.ty, call.flags, Tail::None));
    }
    let carried = Carried { flags: call.flags, tail: call.tail, ..Carried::default() };
    Some(float_call(unit, site, available, vec![exponent], call.ty, carried))
}

/// `pow(exp(x), y)` is `exp(x * y)`, and `pow(exp2(x), y)` is `exp2(x * y)`:
/// the one transcendental call is cheaper, and it takes the place of the
/// inner one, which goes (it may set `errno`, so nothing else would remove it).
/// Only fast calls, and an inner one the `pow` alone reads.
fn pow_of_exp(
    unit: &mut Unit,
    site: &Site,
    outer: &Outer,
    call: &Call,
    base: Operand,
    exponent: Operand,
) -> Option<Operand> {
    let Operand::Value(inner_result) = base else { return None };
    let ValueDef::Instruction(inner) = unit.function.value(inner_result).def else { return None };
    if !call.flags.contains(Flags::FAST) || !one_use(unit, base) {
        return None;
    }
    let inner_call = unit.function.instruction(inner);
    if !matches!(inner_call.opcode, Opcode::Call(_)) || !inner_call.flags.contains(Flags::FAST) {
        return None;
    }
    let argument = inner_call.operands[0];
    let func = memory::callee(unit.context, unit.function, inner)
        .and_then(|id| outer.globals.get(id.0 as usize))
        .and_then(|one| TargetLibraryInfo::get_lib_func_by_name(one.name.as_deref()?))?;
    let (family, name) = match func {
        LibFunc::Exp | LibFunc::Expf | LibFunc::Expl => (Family::EXP, "exp"),
        LibFunc::Exp2 | LibFunc::Exp2f | LibFunc::Exp2l => (Family::EXP2, "exp2"),
        _ => return None,
    };
    if !emittable(unit, site, func) {
        return None;
    }
    // The inner call decides: an intrinsic where it does not access memory,
    // else the routine the compile states.
    let formed =
        if no_memory(unit, outer, inner, false) { None } else { Some(float_fn(unit, site, family, call.kind)?) };
    let product = fmul(unit, site, call, argument, exponent);
    let made = match formed {
        None => intrinsic(unit, site, name, &[call.ty], vec![product], call.ty, call.flags, Tail::None),
        Some(func) => {
            let carried = carried_attributes(unit, inner, Carried { flags: call.flags, ..Carried::default() });
            float_call(unit, site, func, vec![product], call.ty, carried)
        }
    };
    unit.function.replace_value(inner_result, made);
    unit.function.erase(inner).expect("nothing reads the inner call");
    Some(made)
}

/// `replacePowWithSqrt`: `llvm.sqrt` where the call does not access memory,
/// else a call of the routine the compile states.
fn pow_to_sqrt(
    unit: &mut Unit,
    site: &Site,
    call: &Call,
    base: Operand,
    exponent: f64,
    memory_free: bool,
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
    // pow(-inf, 0.5) is +inf and sets no errno, sqrt(-inf) sets it: a pow that
    // reads memory needs a base that is not an infinity.
    if !memory_free && !flags.contains(Flags::NINF) && !never_infinite(unit, site, base) {
        return None;
    }
    let signed_zero = !flags.contains(Flags::NSZ);
    // copyFlags lands on the outermost call.
    let inner_tail = if signed_zero { Tail::None } else { call.tail };
    let mut result = if memory_free {
        unary_intrinsic(unit, site, "sqrt", base, ty, flags, inner_tail)
    } else {
        // getSqrtCall: the call of the stated routine, with no attributes of
        // the pow's own.
        let func = float_fn(unit, site, Family::SQRT, call.kind)?;
        float_call(unit, site, func, vec![base], ty, Carried { flags, tail: inner_tail, ..Carried::default() })
    };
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

/// `isKnownNeverInfinity` of `base`, asked at the call.
fn never_infinite(
    unit: &Unit,
    site: &Site,
    base: Operand,
) -> bool {
    let query = Query {
        globals: site.env.globals,
        cxt: Some(site.call),
        ..Query::bare(unit.context, unit.function, unit.layout)
    };
    compute_known_fp_class(&query, base, FC_INF, 0).is_known_never_infinity()
}
