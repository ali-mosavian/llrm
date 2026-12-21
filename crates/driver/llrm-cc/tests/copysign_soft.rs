//! `copysign`, `copysignf` and `copysignl` were refused on the soft-float
//! targets ("soften a float result" of `FCopySign`). The softened node is an
//! and, a shift and an or of the integers, with no call. The runs of its
//! values are tests/run/c/copysign_soft_float.c and copysign_soft_double.c.

#[path = "common/libm_calls.rs"]
mod libm_calls;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "double cs(double a, double b) { return __builtin_copysign(a, b); }
float csf(float a, float b) { return __builtin_copysignf(a, b); }
double csm(double a, float b) { return __builtin_copysign(a, (double)b); }
long double csl(long double a, long double b) { return __builtin_copysignl(a, b); }
";

/// Each precision compiles and calls no `copysign` routine, on every soft-float
/// target.
#[test]
fn copysign_on_a_soft_float_target_is_integer_code_not_a_refusal() {
    for target in ["m68k-68000", "6502-cc65", "z80-sdcc"] {
        if !tools::needs(target) {
            continue;
        }
        let source = if target == "z80-sdcc" { SOURCE.replace("long double", "float") } else { SOURCE.to_owned() };
        let text = libm_calls::listing_of(target, &[], &[], &source);
        let calls = libm_calls::called(&text, "copysign");
        assert!(calls.is_empty(), "{target} calls {calls:?}:\n{text}");
    }
}
