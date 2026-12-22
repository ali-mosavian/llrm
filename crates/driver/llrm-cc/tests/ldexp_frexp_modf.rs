//! `ldexp`, `frexp` and `modf` (`llvm.ldexp`, `llvm.frexp`, `llvm.modf`) were
//! refused on every target ("intrinsic call llvm.ldexp.f64.i32"). They are a
//! call of the C routine, `frexp` and `modf` with a stack slot for the result
//! the routine writes through its pointer. `ldexp` of a value the x87 holds is
//! `fscale` (DEVIATE FLDEXP-X87).

#[path = "common/gcc_reference.rs"]
mod gcc_reference;
#[path = "common/libm_calls.rs"]
mod libm_calls;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "double ld(double x, int n) { return __builtin_ldexp(x, n); }
float ldf(float x, int n) { return __builtin_ldexpf(x, n); }
double fr(double x, int *e) { return __builtin_frexp(x, e); }
float frf(float x, int *e) { return __builtin_frexpf(x, e); }
double mo(double x, double *i) { return __builtin_modf(x, i); }
float mof(float x, float *i) { return __builtin_modff(x, i); }
";

const DECLARATIONS: &str = "double ldexp(double, int); float ldexpf(float, int);
double frexp(double, int *); float frexpf(float, int *);
double modf(double, double *); float modff(float, float *);";

const ROUTINES: [&str; 3] = ["ldexp", "frexp", "modf"];

/// The targets whose `float` and `double` are in x87 registers.
const X87: [&str; 2] = ["x86_16-dos", "x86_32-linux"];

/// Each precision of the three is a call of the routine a C call of it spells
/// (the target's own decoration), on every target; `ldexp` only where the x87
/// does not hold the value.
#[test]
fn ldexp_frexp_modf_call_the_routine_on_every_target() {
    for (target, flags) in libm_calls::TARGETS {
        if !tools::needs(target) {
            continue;
        }
        let text = libm_calls::listing_of(target, flags, &[], SOURCE);
        let expected = libm_calls::reference(target, flags, SOURCE, DECLARATIONS);
        for routine in ROUTINES {
            let calls = libm_calls::called(&text, routine);
            if routine == "ldexp" && X87.contains(&target) {
                assert!(calls.is_empty(), "{target} {routine}:\n{text}");
                continue;
            }
            assert_eq!(calls.len(), 2, "{target} {routine}:\n{text}");
            assert_eq!(calls, libm_calls::called(&expected, routine), "{target} {routine}:\n{text}");
        }
    }
}

/// `ldexp` of a value in an x87 register was a call of the routine, 25 bytes
/// and a libm call where gcc -ffast-math has `fscale`. It is the same sequence
/// at 16 and 32 bits: the exponent through `fild`, `fscale`, the exponent
/// released. The exponent is loaded first, so no `fxch` is needed.
#[test]
fn ldexp_on_the_x87_is_one_sequence_at_every_width() {
    const LONG_SOURCE: &str = "long double ld(long double x, int n) { return __builtin_ldexpl(x, n); }";
    const SEQUENCE: [&str; 4] = ["fild", "fld", "fscale", "fstp"];
    let mut cases: Vec<(&str, &[&str], &str)> = Vec::new();
    for (target, flags) in libm_calls::TARGETS {
        if X87.contains(&target) {
            cases.push((target, flags, "double ld(double x, int n) { return __builtin_ldexp(x, n); }"));
        }
        if X87.contains(&target) || target == "x86_64-linux" {
            cases.push((target, flags, LONG_SOURCE));
        }
    }
    assert_eq!(cases.len(), 5);
    for (target, flags, source) in cases {
        if !tools::needs(target) {
            continue;
        }
        for level in ["-O1", "-O2", "-Os"] {
            let text = libm_calls::listing_of(target, flags, &[level], source);
            let x87: Vec<&str> = text
                .lines()
                .filter_map(|line| line.split_whitespace().next())
                .filter(|name| name.starts_with('f'))
                .collect();
            assert_eq!(x87, SEQUENCE, "{target} {level}:\n{text}");
            // The exponent is loaded from its own place on the stack.
            assert!(target != "x86_32-linux" || !text.contains("mov"), "{target} {level}:\n{text}");
        }
    }
}

/// The results are also stored in `sink`, so neither build ends in a tail call.
const OUT_SOURCE: &str = "volatile double sink;
double s(double x, int *e) { double r = __builtin_frexp(x, e); sink = r; return r; }
double t(double x, double *i) { double r = __builtin_modf(x, i); sink = r; return r; }
";

/// A store of the result the routine writes through its pointer goes to that
/// pointer, not through a stack slot and a copy: `frexp(x, e)` took 9 more
/// instructions than the same call of the C routine.
#[test]
fn a_result_stored_through_a_pointer_is_written_by_the_routine() {
    for (target, flags) in libm_calls::TARGETS {
        // The soft-float targets (m68k, 6502, z80) soften `frexp` and `modf`
        // into a call on a stack slot of their own, with no store fold, as the
        // pin.
        if ["m68k-68000", "6502-cc65", "z80-sdcc"].contains(&target) || !tools::needs(target) {
            continue;
        }
        let text = libm_calls::listing_of(target, flags, &[], OUT_SOURCE);
        let expected = libm_calls::reference(
            target,
            flags,
            OUT_SOURCE,
            "double frexp(double, int *); double modf(double, double *); extern volatile double sink;",
        );
        let (ours, direct) = (libm_calls::instruction_count(&text), libm_calls::instruction_count(&expected));
        assert!(ours <= direct, "{target}: {ours} instructions against the C call's {direct}:\n{text}");
    }
}

const MAIN: &str = r#"
#include <math.h>
#include <stdio.h>
double ld(double, int);
float ldf(float, int);
double fr(double, int *);
float frf(float, int *);
double mo(double, double *);
float mof(float, float *);
int main(void) {
    volatile double inf = INFINITY, nan = NAN;
    double xs[] = {0.0, -0.0, 1.0, -1.5, 3.0, 4.9e-324, -2.2250738585072014e-308, 1e300, -1e-300, 123456.789,
                   -2.5, 0.5, -0.25, 1e10, -7.0, inf, -inf, nan};
    int ns[] = {0, 1, -1, 10, -1074, 1023, -1100, 2000, -3000, 40000, -40000, 2147483647, -2147483647 - 1};
    for (unsigned i = 0; i < sizeof xs / sizeof xs[0]; i++) {
        double x = xs[i];
        for (unsigned j = 0; j < sizeof ns / sizeof ns[0]; j++) {
            // Stored first: a result in st(0) is rounded there, not before.
            volatile double d = ld(x, ns[j]);
            volatile float f = ldf((float)x, ns[j]);
            printf("ld %a %a\n", d, (double)f);
        }
        int e = 99, ef = 99;
        double m = fr(x, &e);
        double mf = frf((float)x, &ef);
        printf("fr %a %d %a %d\n", m, isfinite(x) ? e : 0, mf, isfinite((float)x) ? ef : 0);
        double ip = 99, ipf = 99;
        float ipff = 99;
        double f = mo(x, &ip);
        float ff = mof((float)x, &ipff);
        ipf = ipff;
        printf("mo %a %a %a %a\n", f, ip, (double)ff, ipf);
    }
    return 0;
}
"#;

/// The same values as gcc's build of the functions, over zeros, subnormals,
/// large exponents, infinities and NaN.
#[test]
fn ldexp_frexp_modf_give_what_gccs_build_gives() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    gcc_reference::runs_as_gccs_build("ldexp-run", SOURCE, MAIN, &["-fno-math-errno"], &[]);
}
