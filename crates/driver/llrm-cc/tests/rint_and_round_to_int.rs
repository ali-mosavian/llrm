//! `lrint`, `llrint`, `lround`, `llround` (`llvm.lrint` and the rest) were
//! refused: x86_64 could not select its `lrint` ("CannotSelect Target(587)",
//! an x87 `fist` of an SSE value); `lround` and `llround` had no intrinsic
//! ("intrinsic call llvm.lround.i32.f64") and a soft-float target had no
//! `lrint` ("Unsupported { op: LRint ... }").

#[path = "common/gcc_reference.rs"]
mod gcc_reference;
#[path = "common/libm_calls.rs"]
mod libm_calls;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "long r(double x) { return __builtin_lrint(x); }
long long rr(double x) { return __builtin_llrint(x); }
long rf(float x) { return __builtin_lrintf(x); }
long long rrf(float x) { return __builtin_llrintf(x); }
";

fn listing(target: &str) -> String {
    libm_calls::listing_of(target, &[], &[], SOURCE)
}

/// SSE converts in its own register, as the pin does (L22543).
#[test]
fn sse_rints_with_its_convert() {
    if !tools::needs("x86_64-linux") {
        return;
    }
    let text = listing("x86_64-linux");
    assert_eq!(text.matches("cvtsd2si").count(), 2, "{text}");
    assert_eq!(text.matches("cvtss2si").count(), 2, "{text}");
    assert!(!text.contains("call"), "{text}");
}

/// arm64 rounds in a register and converts (L994..L1010). A default of a call
/// for every target once made its `llrint` a call of the routine.
/// Its `lround` is a call: DEVIATE ARM64-LROUND (the pin: `fcvtas`).
#[test]
fn arm64_rints_with_its_instructions() {
    if !tools::needs("arm64-linux") {
        return;
    }
    let text = listing("arm64-linux");
    assert_eq!(text.matches("frintx").count(), 4, "{text}");
    assert_eq!(text.matches("fcvtzs").count(), 4, "{text}");
    assert!(!text.contains("bl "), "{text}");
}

const MAIN: &str = r#"
#include <stdio.h>
long r(double);
long long rr(double);
long rf(float);
long long rrf(float);
int main(void) {
    double xs[] = {0.5, 1.5, 2.5, -2.5, -0.0, 3.49, -7.51, 123456.5};
    for (unsigned i = 0; i < sizeof xs / sizeof xs[0]; i++)
        printf("%ld %lld %ld %lld\n", r(xs[i]), rr(xs[i]), rf((float)xs[i]), rrf((float)xs[i]));
    return 0;
}
"#;

/// Halves round to even, as gcc's build of the same functions does.
#[test]
fn rint_to_int_gives_what_gccs_build_gives() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    for flags in [&[][..], &["-fno-math-errno"][..]] {
        gcc_reference::runs_as_gccs_build("rint-run", SOURCE, MAIN, flags, &[]);
    }
}

const ROUND_SOURCE: &str = "long r(double x) { return __builtin_lround(x); }
long long rr(double x) { return __builtin_llround(x); }
long rf(float x) { return __builtin_lroundf(x); }
long long rrf(float x) { return __builtin_llroundf(x); }
";

const DECLARATIONS: &str =
    "long lround(double); long long llround(double); long lroundf(float); long long llroundf(float);
long lrint(double); long long llrint(double); long lrintf(float); long long llrintf(float);";

/// `lround` and `llround` of every precision compile to a call of the routine
/// a C call of it spells, on every target.
/// On arm64 that is DEVIATE ARM64-LROUND (the pin: `fcvtas`).
#[test]
fn lround_calls_the_routine_on_every_target() {
    for (target, flags) in libm_calls::TARGETS {
        if !tools::needs(target) {
            continue;
        }
        let text = libm_calls::listing_of(target, flags, &[], ROUND_SOURCE);
        let expected = libm_calls::reference(target, flags, ROUND_SOURCE, DECLARATIONS);
        let calls = libm_calls::called(&text, "round");
        assert_eq!(calls.len(), 4, "{target}:\n{text}");
        assert_eq!(calls, libm_calls::called(&expected, "round"), "{target}:\n{text}");
    }
}

/// `lrint` and `llrint` of a soft float are a call of the routine, as the pin
/// makes it, not a refusal.
#[test]
fn soft_float_lrint_calls_the_routine() {
    for (target, flags) in [("m68k-68000", &[][..]), ("6502-cc65", &[][..]), ("z80-sdcc", &[][..])] {
        if !tools::needs(target) {
            continue;
        }
        let text = libm_calls::listing_of(target, flags, &[], SOURCE);
        let expected = libm_calls::reference(target, flags, SOURCE, DECLARATIONS);
        let calls = libm_calls::called(&text, "rint");
        assert_eq!(calls.len(), 4, "{target}:\n{text}");
        assert_eq!(calls, libm_calls::called(&expected, "rint"), "{target}:\n{text}");
    }
}

const ROUND_MAIN: &str = r#"
#include <stdio.h>
long r(double);
long long rr(double);
long rf(float);
long long rrf(float);
int main(void) {
    double xs[] = {0.5, 1.5, 2.5, -2.5, -0.0, 3.49, -7.51, 123456.5, -0.5};
    for (unsigned i = 0; i < sizeof xs / sizeof xs[0]; i++)
        printf("%ld %lld %ld %lld\n", r(xs[i]), rr(xs[i]), rf((float)xs[i]), rrf((float)xs[i]));
    return 0;
}
"#;

/// Halves round away from zero, as gcc's build does (2.5 is 3, not 2).
#[test]
fn lround_gives_what_gccs_build_gives() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    for flags in [&[][..], &["-fno-math-errno"][..]] {
        gcc_reference::runs_as_gccs_build("round-run", ROUND_SOURCE, ROUND_MAIN, flags, &[]);
    }
}
